//! Document 39(d), P5 and X6. Compare the same page edits in two sizes of docket.
//! Used by the Document cases. Only replay is timed, including dropping its result.

use super::pages::{done, id, page, start};
use std::time::{Duration, Instant};
use verity_document::{Change, Direction, Document, Identity, Own, PageFacts, Row, Write};

fn with_pages(count: usize) -> Result<Document, String> {
    let mut saved = start()?.snapshot();
    let size = page()?;
    let mut order = Vec::new();
    for number in (3..).take(count) {
        let identity = id(number)?;
        order.push(identity);
        saved.counter = number;
        saved.rows.push(Row {
            id: identity,
            own: Own::Page(PageFacts {
                role: verity_document::PageRole::Authored,
                size,
                working: None,
            }),
            order: Vec::new(),
        });
    }
    let docket = saved.rows.get_mut(1).ok_or("missing starting docket")?;
    docket.order = order;
    Document::open(saved).map_err(|error| format!("{error:?}"))
}

fn median(document: &Document, writes: &[Write]) -> Result<Duration, String> {
    let mut samples = [Duration::ZERO; 7];
    for elapsed in &mut samples {
        let start = Instant::now();
        drop(
            document
                .replay(writes, Direction::Forward)
                .map_err(|error| format!("{error:?}"))?,
        );
        *elapsed = start.elapsed();
    }
    samples.sort_unstable();
    let [_, _, _, middle, _, _, _] = samples;
    Ok(middle)
}

fn page_edits(count: usize) -> Result<(Duration, Duration), String> {
    let document = with_pages(count)?;
    let add = Change::AddPage(Identity::STARTING_DOCKET, 0, page()?);
    let (_, addition) = done(&document, add)?;
    let (_, deletion) = done(&document, Change::DeletePage(id(3)?))?;
    Ok((median(&document, &addition)?, median(&document, &deletion)?))
}

#[test]
fn replaying_one_page_edit_stays_cheap_as_the_docket_grows() -> Result<(), String> {
    // A 64-fold increase allows room for longer tree paths and scheduling noise.
    // Check both directions of change because they use different write kinds.
    let (add, delete) = page_edits(128)?;
    let (large_add, large_delete) = page_edits(8_192)?;
    let limit = 16;
    assert!(
        large_add <= add.saturating_mul(limit) && large_delete <= delete.saturating_mul(limit),
        "39(d) replay medians for 128 and 8192 pages, add {add:?} to {large_add:?}, delete {delete:?} to {large_delete:?}"
    );
    Ok(())
}

#[test]
fn indexed_replay_matches_full_reopen_for_add_remove_and_reverse() -> Result<(), String> {
    let mut current = with_pages(64)?;
    for step in 0..128 {
        let at = step * 31 % 64;
        let change = if step % 2 == 0 {
            Change::AddPage(Identity::STARTING_DOCKET, at, page()?)
        } else {
            Change::DeletePage(current.pages().nth(at).ok_or("missing page")?)
        };
        let (expected, writes) = done(&current, change)?;
        let next = current
            .replay(&writes, Direction::Forward)
            .map_err(|e| format!("{e:?}"))?;
        let fresh = Document::open(next.snapshot()).map_err(|e| format!("{e:?}"))?;
        assert_eq!(fresh, expected);
        assert_eq!(next, fresh);
        let previous = next
            .replay(&writes, Direction::Backward)
            .map_err(|e| format!("{e:?}"))?;
        assert_eq!(previous.snapshot().rows, current.snapshot().rows);
        assert_eq!(
            Document::open(previous.snapshot()).map_err(|e| format!("{e:?}"))?,
            previous
        );
        current = next;
    }
    Ok(())
}
