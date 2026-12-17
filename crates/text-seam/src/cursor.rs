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
    fn next(&self, source: &Question<'_>, leading: Length) -> Option<Length> {
        let f = source.formats();
        let mut baseline = self.last.unwrap_or(Length::ZERO).plus(leading).ok()?;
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
    pos: Position,
) -> Result<Option<Slot>, Failure> {
    let Position(index, byte) = pos;
    if flow.dedicated_first && index > 0 && cursor.room == 0 {
        cursor.room = 1;
        cursor.last = None;
        cursor.after = None;
    }
    while let Some(room) = flow.rooms.get(cursor.room) {
        if flow.dedicated_first && index == 0 && cursor.room > 0 {
            return Ok(None);
        }
        let leading = if let Some(n) = source.paragraph().advance_at(byte) {
            Length::new(i64::from(n))?
        } else {
            source.formats().leading
        };
        let size = source.formats().size.count();
        let height = verity_document::story::Paragraph::guide_height;
        let extra =
            height(size, source.paragraph().height_at(byte)).saturating_sub(height(size, 100));
        let leading = Length::new(leading.count().saturating_add(extra).max(1))?;
        let Some(baseline) = cursor.next(source, leading).filter(|&y| y <= room.height) else {
            cursor.room = cursor.room.checked_add(1).ok_or(Failure::Rooms)?;
            cursor.last = None;
            cursor.after = None;
            continue;
        };
        let request = crate::StripRequest {
            room: cursor.room,
            top: baseline.minus(leading)?,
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

    /// Called only after Cache has established identical geometry, fonts and styles.
    pub(crate) fn compose_incremental(
        &self,
        engine: &impl Engine,
        prev_draft: &verity_document::story::Draft<'_>,
        prior: &crate::Checked,
    ) -> Result<Layout<'_>, Failure> {
        let prev_rows = &prior.rows;
        let prev_remainder = prior.remainder;
        let prev_paras = prev_draft.paragraphs();
        let new_paras = self.draft.paragraphs();
        let prev_len = prev_paras.len();
        let new_len = new_paras.len();

        let first_diff = prev_paras
            .iter()
            .zip(new_paras)
            .take_while(|(a, b)| std::sync::Arc::ptr_eq(a, b))
            .count();
        let max_tail = prev_len.min(new_len).saturating_sub(first_diff);
        let tail_match = prev_paras
            .iter()
            .rev()
            .zip(new_paras.iter().rev())
            .take(max_tail)
            .take_while(|(a, b)| std::sync::Arc::ptr_eq(a, b))
            .count();
        let new_tail_start = new_len.saturating_sub(tail_match);
        let prev_tail_start = prev_len.saturating_sub(tail_match);

        // Reuse all placed rows strictly before `first_diff`.
        let prefix_end = prev_rows.partition_point(|r| r.start.0 < first_diff);
        let mut layout = Layout {
            source: self,
            engine: engine.identity(),
            rows: Vec::with_capacity(prev_rows.len().saturating_add(4)),
            remainder: None,
        };
        layout
            .rows
            .extend_from_slice(prev_rows.split_at(prefix_end).0);

        // If the previous layout already ran out of room strictly before `first_diff`,
        // only validate `supports` on the newly edited paragraphs in the overset tail.
        if let Some(rem) = prev_remainder
            && rem.0 < first_diff
        {
            layout.remainder = Some(rem);
            (first_diff..new_tail_start)
                .try_for_each(|i| engine.supports(&self.question(i)?, self.direction))?;
            return Ok(layout);
        }

        recompose(
            &mut layout,
            engine,
            prior,
            (first_diff..new_len, new_tail_start, prev_tail_start),
        )?;
        Ok(layout)
    }

    fn resume(&self, prefix: &[Row]) -> Result<Cursor, Failure> {
        let mut cursor = Cursor::default();
        let Some(last) = prefix.last() else {
            return Ok(cursor);
        };
        cursor.room = last.slot.room;
        cursor.last = Some(last.slot.baseline);
        if last.run.end == End::Paragraph {
            cursor.after = Some(self.question(last.start.0)?.formats().space_after);
        }

        Ok(cursor)
    }

    // With identical text and no exclusions each row depends only on the
    // source position, incoming cursor and its own room. A previous frame
    // can end mid-paragraph. Resume at that byte, never at paragraph zero.
    pub(crate) fn resize(
        &self,
        engine: &impl Engine,
        rooms: &[crate::Room],
        prior: &crate::Checked,
    ) -> Result<Layout<'_>, Failure> {
        let mut changes = rooms
            .iter()
            .zip(self.rooms)
            .enumerate()
            .filter(|(_, (a, b))| a != b)
            .map(|(i, _)| i);
        let first = changes.next().ok_or(Failure::Rooms)?;
        let last = changes.next_back().unwrap_or(first);
        let rows = &prior.rows;
        let keep = rows.partition_point(|r| r.slot.room < first);
        let mut layout = Layout {
            source: self,
            engine: engine.identity(),
            rows: Vec::with_capacity(rows.len()),
            remainder: None,
        };
        layout.rows.extend_from_slice(rows.split_at(keep).0);
        let Some(pos) = rows.get(keep).map(|r| r.start).or(prior.remainder) else {
            return Ok(layout);
        };
        refill(&mut layout, engine, prior, (pos, last))?;
        Ok(layout)
    }

    /// Check source order, progress, spacing, bands, carets and exact remainder without
    /// asking the engine to compose again. This cannot certify the engine's font metrics.
    /// # Errors
    /// Refuses invented, missing or out-of-order lines and invalid source coverage.
    pub fn check(&self, rows: &[Row], remainder: Option<Position>) -> Result<(), Failure> {
        self.check_slice(rows, remainder, 0..rows.len())
    }

    // Only immutable rows from the immediately preceding verified answer are
    // eligible. Recheck both joins. Shifted paragraph indices are replayed.
    pub(crate) fn check_delta(
        &self,
        rows: &[Row],
        remainder: Option<Position>,
        prior: &crate::Checked,
    ) -> Result<(), Failure> {
        let same = |a: &Row, b: &Row| {
            std::sync::Arc::ptr_eq(&a.run, &b.run)
                && a.start == b.start
                && a.slot == b.slot
                && a.offset == b.offset
        };
        let prefix = rows
            .iter()
            .zip(prior.rows.iter())
            .take_while(|(a, b)| same(a, b))
            .count();
        let tail = if remainder == prior.remainder {
            rows.iter()
                .rev()
                .zip(prior.rows.iter().rev())
                .take(rows.len().saturating_sub(prefix))
                .take_while(|(a, b)| same(a, b))
                .count()
        } else {
            0
        };
        let start = prefix.saturating_sub(1);
        let end = rows.len().saturating_sub(tail.saturating_sub(1));
        self.check_slice(rows, remainder, start..end)
    }

    fn check_slice(
        &self,
        rows: &[Row],
        remainder: Option<Position>,
        std::ops::Range { start, end }: std::ops::Range<usize>,
    ) -> Result<(), Failure> {
        let (prefix, rest) = rows.split_at(start);
        let mut cursor = self.resume(prefix)?;
        let mut current = match prefix.last() {
            None => Position(0, 0),
            Some(row) if row.run.end == End::Paragraph => Position(
                row.start
                    .0
                    .checked_add(1)
                    .ok_or(Failure::Invalid("index"))?,
                0,
            ),
            Some(row) => Position(
                row.start.0,
                row.run
                    .stops
                    .last()
                    .ok_or(Failure::Invalid("empty stops"))?
                    .byte,
            ),
        };
        for row in rest.iter().take(end.saturating_sub(start)) {
            let Position(i, byte) = current;
            let source = self.question(i)?;
            verify_slot(row, current, slot(&mut cursor, self, &source, current)?)?;
            let end = validate(&source, byte, row.slot, &row.run)?;
            verify_alignment(&source, row, self.direction)?;
            cursor.advance(&source, row.slot, row.run.end);
            current = match row.run.end {
                End::Paragraph => Position(i.checked_add(1).ok_or(Failure::Invalid("index"))?, 0),
                End::Cut | End::Hyphen | End::Space => Position(i, end),
            };
        }
        if let Some(join) = rows.get(end) {
            let source = self.question(current.0)?;
            return verify_slot(join, current, slot(&mut cursor, self, &source, current)?);
        }
        if current.0 == self.draft.paragraphs().len() {
            return equal_remainder(None, remainder);
        }
        let source = self.question(current.0)?;
        if slot(&mut cursor, self, &source, current)?.is_some() {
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
    while let Some(slot) = slot(cursor, layout.source, source, Position(i, byte))? {
        let next = compose_row(cursor, layout, engine, (source, Position(i, byte), slot))?;
        byte = next.1;
        if next.0 != i {
            return Ok(None);
        }
    }
    Ok(Some(Position(i, byte)))
}

fn compose_row(
    cursor: &mut Cursor,
    layout: &mut Layout<'_>,
    engine: &impl Engine,
    (source, start, slot): (&Question<'_>, Position, Slot),
) -> Result<Position, Failure> {
    let Position(i, byte) = start;
    let width = slot.band.right.minus(slot.band.left)?;
    let run = engine.line(source, byte, width)?;

    let next = validate(source, byte, slot, &run)?;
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
        Ok(Position(
            i.checked_add(1).ok_or(Failure::Invalid("index"))?,
            0,
        ))
    } else {
        Ok(Position(i, next))
    }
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

fn rejoin(
    layout: &mut Layout<'_>,
    prior: &crate::Checked,
    mut probe: Cursor,
    (i, new, old): (usize, usize, usize),
) -> Result<bool, Failure> {
    let prev = old.saturating_add(i.saturating_sub(new));
    let at = prior.rows.partition_point(|r| r.start.0 < prev);
    let tail = prior.rows.split_at(at).1;
    let Some(first) = tail.first() else {
        return Ok(false);
    };
    if first.start != Position(prev, 0) {
        return Ok(false);
    }
    let source = layout.source.question(i)?;
    if slot(&mut probe, layout.source, &source, Position(i, 0))? != Some(first.slot) {
        return Ok(false);
    }
    let shift = |p: usize| new.saturating_add(p.saturating_sub(old));
    layout.rows.extend(tail.iter().cloned().map(|mut r| {
        r.start.0 = shift(r.start.0);
        r
    }));
    layout.remainder = prior.remainder.map(|p| Position(shift(p.0), p.1));
    Ok(true)
}

fn recompose(
    layout: &mut Layout<'_>,
    engine: &impl Engine,
    prior: &crate::Checked,
    (range, new_tail_start, prev_tail_start): (std::ops::Range<usize>, usize, usize),
) -> Result<(), Failure> {
    let mut cursor = layout.source.resume(&layout.rows)?;
    for i in range {
        if i >= new_tail_start
            && (layout.remainder.is_some()
                || rejoin(layout, prior, cursor, (i, new_tail_start, prev_tail_start))?)
        {
            break;
        }
        let source = layout.source.question(i)?;
        engine.supports(&source, layout.source.direction)?;
        layout.remainder = match layout.remainder {
            Some(p) => Some(p),
            None => fill(&mut cursor, layout, engine, (i, &source))?,
        };
    }
    Ok(())
}

fn refill(
    layout: &mut Layout<'_>,
    engine: &impl Engine,
    prior: &crate::Checked,
    (mut pos, last): (Position, usize),
) -> Result<(), Failure> {
    let rows = &prior.rows;
    let mut cursor = layout.source.resume(&layout.rows)?;
    // Old and new answers advance in source order. Rejoin only beyond
    // the last changed room, with identical slot AND source byte.
    let mut tail = rows.partition_point(|r| r.slot.room <= last);
    while pos.0 < layout.source.draft.paragraphs().len() {
        let source = layout.source.question(pos.0)?;
        let Some(strip) = slot(&mut cursor, layout.source, &source, pos)? else {
            layout.remainder = Some(pos);
            break;
        };
        tail = tail.saturating_add(rows.split_at(tail).1.partition_point(|r| r.start < pos));
        if strip.room > last
            && rows
                .get(tail)
                .is_some_and(|r| r.start == pos && r.slot == strip)
        {
            layout.rows.extend_from_slice(rows.split_at(tail).1);
            layout.remainder = prior.remainder;
            break;
        }
        pos = compose_row(&mut cursor, layout, engine, (&source, pos, strip))?;
    }
    Ok(())
}
