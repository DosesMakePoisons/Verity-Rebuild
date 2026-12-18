//! Hard starts and bounded forward repairs of soft paragraph boundaries.
use super::{
    Cursor, End, Engine, Failure, Flow, Layout, Position, Question, Row, Slot, compose_row, slot,
};
use verity_document::story::{BreakBefore, ParagraphRules};

pub(super) fn forced(cursor: &mut Cursor, flow: &Flow<'_>, before: BreakBefore) {
    if before == BreakBefore::Natural {
        return;
    }
    let from = cursor.room;
    let next = from.saturating_add(1);
    cursor.room = match (before, flow.clearance) {
        (BreakBefore::Page, Some(pages)) => (next..flow.rooms.len())
            .find(|&room| !pages.same_page(from, room))
            .unwrap_or(flow.rooms.len()),
        _ => next,
    };
    cursor.last = None;
    cursor.after = None;
}

pub(super) fn replay(
    flow: &Flow<'_>,
    source: &Question<'_>,
    row: &Row,
    (natural, cursor): (Option<Slot>, &mut Cursor),
) -> Result<Option<Slot>, Failure> {
    let Some((pos, from)) = row.advance else {
        return Ok(natural);
    };
    if (row.start, natural.map(|s| s.room)) != (pos, Some(from))
        || source.paragraph().rules() == ParagraphRules::default()
    {
        return Err(Failure::Invalid("frame advance"));
    }
    forced(cursor, flow, BreakBefore::Frame);
    slot(cursor, flow, source, pos)
}

fn rules(flow: &Flow<'_>, row: &Row) -> Result<ParagraphRules, Failure> {
    Ok(flow.question(row.start.0)?.paragraph().rules())
}

struct Repair {
    start: usize,
    // The first line of the next paragraph, or the end of an intact paragraph.
    through: Position,
    complete: bool,
    widow_limit: Option<usize>,
    minimum: usize,
}

fn repair(
    flow: &Flow<'_>,
    left: &[Row],
    right: &[Row],
    allow_together: bool,
) -> Result<Option<Repair>, Failure> {
    let (Some(last), Some(next)) = (left.last(), right.first()) else {
        return Ok(None);
    };
    let mut rule = rules(flow, last)?;
    rule.together &= allow_together;
    let i = last.start.0;
    let first = left.partition_point(|r| r.start.0 < i);
    if next.start.0 != i {
        if !rule.keep_next || rules(flow, next)?.before != BreakBefore::Natural {
            return Ok(None);
        }
        return Ok(Some(Repair {
            start: first,
            through: next.start,
            complete: false,
            widow_limit: None,
            minimum: 1,
        }));
    }
    let count = left.len().saturating_sub(first);
    let following = right
        .iter()
        .take_while(|r| r.start.0 == i && r.slot.room == next.slot.room)
        .count();
    let orphans = usize::from(rule.orphans.get());
    let widows = usize::from(rule.widows.get());
    let missing = widows.saturating_sub(following);
    if rule.together || count.saturating_sub(missing) < orphans {
        return Ok(Some(Repair {
            start: first,
            through: next.start,
            complete: rule.together,
            widow_limit: None,
            minimum: orphans,
        }));
    }
    if missing > 0 {
        return Ok(Some(Repair {
            start: left.len().saturating_sub(missing),
            through: next.start,
            complete: false,
            widow_limit: Some(first.saturating_add(orphans)),
            minimum: widows,
        }));
    }
    Ok(None)
}

// Include preceding keeps without crossing a forced start or an earlier frame.
fn chain(flow: &Flow<'_>, rows: &[Row], mut start: usize) -> Result<usize, Failure> {
    while let Some(i) = start.checked_sub(1) {
        let prior = rows.get(i).ok_or(Failure::Rooms)?;
        let here = rows.get(start).ok_or(Failure::Rooms)?;
        if prior.start.0 == here.start.0
            || !rules(flow, prior)?.keep_next
            || rules(flow, here)?.before != BreakBefore::Natural
        {
            break;
        }
        start = rows
            .split_at(i)
            .0
            .partition_point(|r| r.start.0 < prior.start.0);
    }
    Ok(start)
}

fn retry<'a>(
    source: &'a Flow<'a>,
    engine: &impl Engine,
    first: &Row,
) -> Result<Option<Layout<'a>>, Failure> {
    let start = first.start;
    let room = first.slot.room;
    // Replay first finds the original slot before applying a voluntary break.
    let mut cursor = Cursor {
        skipped: first.skipped,
        room: room.saturating_add(1),
        ..Cursor::default()
    };
    let mut result = Layout {
        source,
        engine: engine.identity(),
        rows: vec![],
        remainder: None,
    };
    let mut pos = start;
    while pos.0 < source.draft.paragraphs().len() {
        let q = source.question(pos.0)?;
        let candidate = match slot(&mut cursor, source, &q, pos) {
            Err(Failure::SearchLimit | Failure::Band(crate::Error::NoRoom)) => return Ok(None),
            answer => answer?,
        };
        let Some(strip) = candidate else {
            result.remainder = Some(pos);
            break;
        };
        pos = compose_row(&mut cursor, &mut result, engine, (&q, pos, strip))?;
    }
    if let Some(row) = result.rows.first_mut() {
        row.advance = Some((start, room));
    }
    Ok(Some(result))
}

fn fits(rows: &[Row], wanted: &Repair) -> bool {
    let Some(first) = rows.first() else {
        return false;
    };
    let lines = rows
        .iter()
        .take_while(|r| r.slot.room == first.slot.room)
        .filter(|r| r.start.0 == wanted.through.0);
    let Some(last) = lines.clone().last() else {
        return false;
    };
    if wanted.complete {
        return last.run.end == End::Paragraph;
    }
    if wanted.widow_limit.is_some() {
        return lines.count() >= wanted.minimum
            && last
                .run
                .stops
                .last()
                .is_some_and(|stop| stop.byte > wanted.through.1);
    }
    last.run.end == End::Paragraph || lines.count() >= wanted.minimum
}

pub(super) fn balance(layout: &mut Layout<'_>, engine: &impl Engine) -> Result<(), Failure> {
    if !layout
        .source
        .draft
        .paragraphs()
        .iter()
        .any(|p| p.rules() != ParagraphRules::default())
    {
        return Ok(());
    }
    let mut begin = 0;
    while let Some(row) = layout.rows.get(begin) {
        let room = row.slot.room;
        let next = begin.saturating_add(1);
        let rest = layout.rows.split_at(next).1;
        let end = next.saturating_add(rest.partition_point(|r| r.slot.room == room));
        let (prefix, right) = layout.rows.split_at(end);
        let left = prefix.get(begin..).ok_or(Failure::Rooms)?;
        if let Some((at, trial)) = resolve(layout.source, engine, left, right)? {
            begin = begin.saturating_add(at);
            layout.rows.truncate(begin);
            layout.rows.extend(trial.rows);
            layout.remainder = trial.remainder;
        } else {
            begin = end;
        }
    }
    Ok(())
}

// An oversized paragraph can still respect both line minima.
fn resolve<'a>(
    flow: &'a Flow<'a>,
    engine: &impl Engine,
    left: &[Row],
    right: &[Row],
) -> Result<Option<(usize, Layout<'a>)>, Failure> {
    for allow_together in [true, false] {
        let Some(wanted) = repair(flow, left, right, allow_together)? else {
            break;
        };
        let trial = retry_at(flow, engine, left, &wanted)?;
        if trial.is_some() || !wanted.complete {
            return Ok(trial);
        }
    }
    Ok(None)
}

fn retry_at<'a>(
    flow: &'a Flow<'a>,
    engine: &impl Engine,
    left: &[Row],
    wanted: &Repair,
) -> Result<Option<(usize, Layout<'a>)>, Failure> {
    // A chain too long for a frame may break before its final linked pair.
    let start = chain(flow, left, wanted.start)?;
    let last = left.last().ok_or(Failure::Rooms)?;
    let rule = rules(flow, last)?;
    let widows = usize::from(rule.widows.get());
    let tail = left.len().saturating_sub(widows);
    let limit = wanted.start.saturating_add(usize::from(rule.orphans.get()));
    let keep = wanted.through.0 != last.start.0;
    let mut attempts = vec![start, wanted.start];
    if keep && tail >= limit {
        attempts.extend([tail, limit]);
    }
    if let Some(earliest) = wanted.widow_limit {
        attempts.push(earliest);
    }
    for (i, &at) in attempts.iter().enumerate() {
        if at == 0 || attempts.split_at(i).0.contains(&at) {
            continue;
        }
        let first = left.get(at).ok_or(Failure::Rooms)?;
        let Some(trial) = retry(flow, engine, first)? else {
            continue;
        };
        if !fits(&trial.rows, wanted) {
            continue;
        }
        // Moving only the end of a kept paragraph can collapse several
        // narrow lines into one. Count lines after the width change.
        if keep
            && at > wanted.start
            && trial
                .rows
                .iter()
                .take_while(|r| r.start.0 == last.start.0)
                .count()
                < widows
        {
            continue;
        }
        return Ok(Some((at, trial)));
    }
    Ok(None)
}
