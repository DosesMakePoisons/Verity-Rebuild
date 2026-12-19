//! Compose and verify a flow from a cursor.
//! Used by the flow cache and callers composing fresh layouts.
use super::{
    Cursor, End, Engine, Failure, Flow, Layout, Position, Row, equal_remainder, fill, recompose,
    refill, rules, slot, validate, verify_alignment, verify_slot,
};

impl Flow<'_> {
    /// Supply successive bands to the selected engine and check every returned run.
    /// # Errors
    /// Rejects unsupported input even beyond the visible rooms, invalid runs and overflow.
    pub fn compose(&self, engine: &impl Engine) -> Result<Layout<'_>, Failure> {
        let mut layout = self.natural(engine)?;
        layout.balance(engine)?;
        Ok(layout)
    }

    pub(crate) fn natural(&self, engine: &impl Engine) -> Result<Layout<'_>, Failure> {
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

    /// The cache supplies compatible geometry and natural rows. The caller
    /// balances soft breaks after the join, including earlier keep chains.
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

    pub(super) fn resume(&self, prefix: &[Row]) -> Result<Cursor, Failure> {
        let mut cursor = Cursor::default();
        let Some(last) = prefix.last() else {
            return Ok(cursor);
        };
        cursor.skipped = last.skipped;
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
        // An appended frame can only take the old remainder. A removed
        // tail starts at the first line from the missing room. Neither
        // permits a join into the previous suffix.
        let (first, last) = if rooms.len() == self.rooms.len() {
            let first = changes.next().ok_or(Failure::Rooms)?;
            (first, changes.next_back().unwrap_or(first))
        } else {
            (
                changes.next().unwrap_or(rooms.len().min(self.rooms.len())),
                usize::MAX,
            )
        };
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
            let natural = slot(&mut cursor, self, &source, current)?;
            let expected = rules::replay(self, &source, row, (natural, &mut cursor))?;
            verify_slot(row, current, expected, cursor.skipped)?;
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
            return verify_slot(
                join,
                current,
                slot(&mut cursor, self, &source, current)?,
                cursor.skipped,
            );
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

impl Layout<'_> {
    pub(crate) fn balance(&mut self, engine: &impl Engine) -> Result<(), Failure> {
        rules::balance(self, engine)
    }
}
