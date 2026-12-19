//! One placement cursor for composition and structural replay.
//! Used by: Flow and the independent answer checks.
use crate::{End, Engine, Failure, Flow, Layout, Length, Question, Row, Run, Slot, Stop};
use verity_document::story::Position;
use verity_numbers::rounding::Cause;

/// The next unfilled strip. A missing previous baseline means room start.
#[derive(Clone, Copy, Default)]
struct Cursor {
    room: usize,
    last: Option<Length>,
    after: Option<Length>,
    skipped: u32,
}

impl Cursor {
    fn next(&self, source: &Question<'_>) -> Option<Length> {
        let f = source.formats();
        let mut baseline = self.last.unwrap_or(Length::ZERO).plus(f.leading).ok()?;
        if let Some(after) = self.after {
            baseline = baseline.plus(after).ok()?.plus(f.space_before).ok()?;
        }
        Some(baseline)
    }
}
fn slot(
    cursor: &mut Cursor,
    flow: &Flow<'_>,
    source: &Question<'_>,
    byte: usize,
) -> Result<Option<Slot>, Failure> {
    while let Some(room) = flow.rooms.get(cursor.room) {
        let Some(baseline) = cursor.next(source).filter(|&y| y <= room.height) else {
            cursor.room = cursor.room.checked_add(1).ok_or(Failure::Rooms)?;
            cursor.last = None;
            cursor.after = None;
            continue;
        };
        let request = crate::StripRequest {
            room: cursor.room,
            top: baseline.minus(source.formats().leading)?,
            bottom: baseline,
            direction: flow.direction,
            width: room.width,
        };
        match available(flow, source, request, byte)? {
            Some(band) => {
                return Ok(Some(Slot {
                    top: request.top,
                    room: cursor.room,
                    baseline,
                    band,
                }));
            }
            None => cursor.skip(baseline)?,
        }
    }
    Ok(None)
}
impl Cursor {
    fn advance(&mut self, source: &Question<'_>, slot: Slot, end: End) {
        self.last = Some(slot.baseline);
        self.after = (end == End::Paragraph).then_some(source.formats().space_after);
    }
}

impl Flow<'_> {
    /// Supply successive bands to the selected engine and check every returned run.
    /// # Errors
    /// Rejects unsupported input even beyond the visible rooms, invalid runs and overflow.
    pub fn compose(&self, engine: &impl Engine) -> Result<Layout<'_>, Failure> {
        let mut cursor = Cursor::default();
        let mut layout = Layout {
            source: self,
            engine: engine.identity(),
            rows: vec![],
            remainder: None,
        };
        for i in 0..self.draft.paragraphs().len() {
            let source = self.question(i)?;
            engine.supports(&source, self.direction)?;
            layout.remainder = match layout.remainder {
                Some(p) => Some(p),
                None => fill(&mut cursor, &mut layout, engine, (i, &source))?,
            };
        }
        Ok(layout)
    }

    /// Incrementally compose against a previous valid layout from the same engine, rooms,
    /// direction, and clearance — reusing unchanged prefix rows and halting via exact
    /// early-cutoff as soon as a trailing unchanged paragraph lands on its previous `Slot` (CF-06).
    /// # Errors
    /// Produces the exact same errors and bit-identical layout as `Flow::compose`.
    pub fn compose_incremental(
        &self,
        engine: &impl Engine,
        prev_draft: &verity_document::story::Draft<'_>,
        prev_rows: &[Row],
        prev_remainder: Option<Position>,
        prev_engine: (&'static str, u32),
    ) -> Result<Layout<'_>, Failure> {
        if prev_engine != engine.identity() || !self.draft.same_styles(prev_draft) {
            return self.compose(engine);
        }
        let prev_paras = prev_draft.paragraphs();
        let new_paras = self.draft.paragraphs();
        let prev_len = prev_paras.len();
        let new_len = new_paras.len();

        let mut first_diff = 0_usize;
        while first_diff < prev_len
            && first_diff < new_len
            && std::sync::Arc::ptr_eq(&prev_paras[first_diff], &new_paras[first_diff])
        {
            first_diff = first_diff.saturating_add(1);
        }
        let mut tail_match = 0_usize;
        let max_tail = prev_len
            .saturating_sub(first_diff)
            .min(new_len.saturating_sub(first_diff));
        while tail_match < max_tail
            && std::sync::Arc::ptr_eq(
                &prev_paras[prev_len - 1 - tail_match],
                &new_paras[new_len - 1 - tail_match],
            )
        {
            tail_match = tail_match.saturating_add(1);
        }
        let new_tail_start = new_len.saturating_sub(tail_match);
        let prev_tail_start = prev_len.saturating_sub(tail_match);

        // If nothing changed at all, clone the prior answer directly.
        if first_diff == prev_len && first_diff == new_len {
            return Ok(Layout {
                source: self,
                engine: engine.identity(),
                rows: prev_rows.to_vec(),
                remainder: prev_remainder,
            });
        }

        // Reuse all placed rows strictly before `first_diff`.
        let prefix_end = prev_rows.partition_point(|r| r.start.0 < first_diff);
        let mut layout = Layout {
            source: self,
            engine: engine.identity(),
            rows: Vec::with_capacity(prev_rows.len().saturating_add(4)),
            remainder: None,
        };
        layout.rows.extend_from_slice(&prev_rows[..prefix_end]);

        // If the previous layout already ran out of room strictly before `first_diff`,
        // only validate `supports` on the newly edited paragraphs in the overset tail.
        if let Some(rem) = prev_remainder
            && rem.0 < first_diff
        {
            layout.remainder = Some(rem);
            for i in first_diff..new_tail_start {
                let source = self.question(i)?;
                engine.supports(&source, self.direction)?;
            }
            return Ok(layout);
        }

        let mut cursor = Cursor::default();
        if let Some(last_row) = layout.rows.last() {
            cursor.room = last_row.slot.room;
            cursor.last = Some(last_row.slot.baseline);
            if last_row.run.end == End::Paragraph {
                let prev_source = self.question(last_row.start.0)?;
                cursor.after = Some(prev_source.formats().space_after);
            }
        }

        for i in first_diff..new_len {
            if i >= new_tail_start {
                if layout.remainder.is_some() {
                    // Remaining unchanged tail paragraphs were already validated in `prev_draft`.
                    break;
                }
                let old_i = prev_tail_start.saturating_add(i.saturating_sub(new_tail_start));
                let old_row_idx = prev_rows.partition_point(|r| r.start.0 < old_i);
                if let Some(old_first) = prev_rows.get(old_row_idx)
                    && old_first.start == Position(old_i, 0)
                {
                    let source = self.question(i)?;
                    let mut probe = cursor;
                    if slot(&mut probe, self, &source, 0)? == Some(old_first.slot) {
                        // Exact early-cutoff: every trailing row and remainder matches identically.
                        if new_tail_start == prev_tail_start {
                            layout.rows.extend_from_slice(&prev_rows[old_row_idx..]);
                            layout.remainder = prev_remainder;
                        } else {
                            let shift = |old_p: usize| -> usize {
                                new_tail_start.saturating_add(old_p.saturating_sub(prev_tail_start))
                            };
                            layout.rows.extend(prev_rows[old_row_idx..].iter().map(|r| {
                                let mut cloned = r.clone();
                                cloned.start.0 = shift(cloned.start.0);
                                cloned
                            }));
                            layout.remainder =
                                prev_remainder.map(|p| Position(shift(p.0), p.1));
                        }
                        break;
                    }
                }
            }
            let source = self.question(i)?;
            engine.supports(&source, self.direction)?;
            layout.remainder = match layout.remainder {
                Some(p) => Some(p),
                None => fill(&mut cursor, &mut layout, engine, (i, &source))?,
            };
        }
        Ok(layout)
    }

    /// Check source order, progress, spacing, bands, carets and exact remainder without
    /// asking the engine to compose again. This cannot certify the engine's font metrics.
    /// # Errors
    /// Refuses invented, missing or out-of-order lines and invalid source coverage.
    pub fn check(&self, rows: &[Row], remainder: Option<Position>) -> Result<(), Failure> {
        let mut cursor = Cursor::default();
        let mut current = Position(0, 0);
        for row in rows {
            let Position(i, byte) = current;
            let source = self.question(i)?;
            verify_slot(row, current, slot(&mut cursor, self, &source, byte)?)?;
            let end = validate(&source, byte, row.slot, &row.run)?;
            verify_alignment(&source, row, self.direction)?;
            cursor.advance(&source, row.slot, row.run.end);
            current = match row.run.end {
                End::Paragraph => Position(i.checked_add(1).ok_or(Failure::Invalid("index"))?, 0),
                End::Cut | End::Hyphen | End::Space => Position(i, end),
            };
        }
        if current.0 == self.draft.paragraphs().len() {
            return equal_remainder(None, remainder);
        }
        let source = self.question(current.0)?;
        if slot(&mut cursor, self, &source, current.1)?.is_some() {
            return Err(Failure::Invalid("missing line"));
        }
        equal_remainder(Some(current), remainder)
    }
}

fn equal_remainder(expected: Option<Position>, actual: Option<Position>) -> Result<(), Failure> {
    if expected != actual {
        return Err(Failure::Invalid("remainder"));
    }
    Ok(())
}

fn fill(
    cursor: &mut Cursor,
    layout: &mut Layout<'_>,
    engine: &impl Engine,
    (i, source): (usize, &Question<'_>),
) -> Result<Option<Position>, Failure> {
    let mut byte = 0;
    while let Some(slot) = slot(cursor, layout.source, source, byte)? {
        let width = slot.band.right.minus(slot.band.left)?;
        let run = engine.line(source, byte, width)?;
        let start = Position(i, byte);
        byte = validate(source, byte, slot, &run)?;
        cursor.advance(source, slot, run.end);
        let end = run.end;
        let offset = alignment(source, slot, &run, layout.source.direction)?;
        layout.rows.push(Row {
            start,
            slot,
            offset,
            run: std::sync::Arc::new(run),
        });
        if end == End::Paragraph {
            return Ok(None);
        }
    }
    Ok(Some(Position(i, byte)))
}

fn validate(source: &Question<'_>, byte: usize, slot: Slot, run: &Run) -> Result<usize, Failure> {
    let text = source.paragraph().text();
    let (first, rest) = run
        .stops
        .split_first()
        .ok_or(Failure::Invalid("empty stops"))?;
    if first.byte != byte || first.advance.result() != Length::ZERO {
        return Err(Failure::Invalid("origin"));
    }
    let mut last = first;
    for stop in rest {
        ordered(text, last, stop)?;
        last = stop;
    }
    if run
        .stops
        .iter()
        .any(|s| s.advance.cause() != Cause::LinePlace)
    {
        return Err(Failure::Invalid("rounding"));
    }
    let span = text.get(byte..last.byte).ok_or(Failure::Invalid("span"))?;
    if span.is_empty() && !text.is_empty() {
        return Err(Failure::Invalid("progress"));
    }
    if (run.end == End::Paragraph) != (last.byte == text.len()) {
        return Err(Failure::Invalid("end"));
    }
    if run.end == End::Space && !span.ends_with(' ') {
        return Err(Failure::Invalid("space"));
    }
    if run.overrun.is_some() && rest.len() != 1 {
        return Err(Failure::Invalid("multiple groups overrun"));
    }
    let excess = last
        .advance
        .result()
        .minus(slot.band.right.minus(slot.band.left)?)?;
    if run.overrun != (excess > Length::ZERO).then_some(excess) {
        return Err(Failure::Invalid("overrun"));
    }
    slot.band.left.plus(last.advance.result())?;
    Ok(last.byte)
}

fn ordered(text: &str, a: &Stop, b: &Stop) -> Result<(), Failure> {
    if b.byte <= a.byte || !text.is_char_boundary(b.byte) || b.advance.result() < a.advance.result()
    {
        return Err(Failure::Invalid("stop"));
    }
    Ok(())
}

fn verify_slot(row: &Row, current: Position, expected: Option<Slot>) -> Result<(), Failure> {
    if row.start != current || expected != Some(row.slot) {
        return Err(Failure::Invalid("slot"));
    }
    Ok(())
}

impl Cursor {
    fn skip(&mut self, baseline: Length) -> Result<(), Failure> {
        if self.skipped >= 65_536 {
            return Err(Failure::SearchLimit);
        }
        self.skipped = self.skipped.checked_add(1).ok_or(Failure::SearchLimit)?;
        self.last = Some(baseline);
        self.after = None;
        Ok(())
    }
}

fn available(
    flow: &Flow<'_>,
    source: &Question<'_>,
    request: crate::StripRequest,
    byte: usize,
) -> Result<Option<crate::Band>, Failure> {
    let full = source
        .band(request.width, request.direction, byte)
        .map_err(Failure::Band)?;
    let Some(provider) = flow.clearance else {
        return Ok(Some(full));
    };
    let Some(span) = provider.clear(request)? else {
        return Ok(None);
    };
    if span.left < Length::ZERO || span.right > request.width || span.left >= span.right {
        return Err(Failure::Clearance);
    }
    let width = span.right.minus(span.left)?;
    let insets = full.left.plus(request.width.minus(full.right)?)?;
    if width <= insets {
        return Ok(None);
    }
    Ok(Some(crate::Band {
        left: span.left.plus(full.left)?,
        right: span.right.minus(request.width.minus(full.right)?)?,
    }))
}

use crate::Direction;
use verity_document::Alignment;
use verity_numbers::{
    ratio::Ratio,
    rounding::{Direction as Round, Rounded, Rounding},
};

fn alignment(
    source: &Question<'_>,
    slot: Slot,
    run: &Run,
    direction: Direction,
) -> Result<Rounded<Length>, Failure> {
    let used = run
        .stops
        .last()
        .ok_or(Failure::Invalid("empty stops"))?
        .advance
        .result();
    let free = slot
        .band
        .right
        .minus(slot.band.left)?
        .minus(used)?
        .max(Length::ZERO);
    let ratio = match (source.formats().alignment, direction) {
        (Alignment::Centre, _) => Ratio::new(1, 2)?,
        (Alignment::Start, Direction::RightToLeft) | (Alignment::End, Direction::LeftToRight) => {
            Ratio::new(1, 1)?
        }
        (Alignment::Start, Direction::LeftToRight)
        | (Alignment::End, Direction::RightToLeft)
        | (Alignment::Justified, _) => Ratio::new(0, 1)?,
    };
    Ok(free.scale(
        ratio,
        Rounding {
            direction: Round::Down,
            cause: Cause::LinePlace,
        },
    )?)
}

fn verify_alignment(source: &Question<'_>, row: &Row, direction: Direction) -> Result<(), Failure> {
    if row.offset != alignment(source, row.slot, &row.run, direction)? {
        return Err(Failure::Invalid("alignment"));
    }
    Ok(())
}
