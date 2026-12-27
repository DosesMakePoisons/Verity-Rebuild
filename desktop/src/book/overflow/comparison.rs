//! Compare a private proposal with the original publication path.
use super::*;
use verity_document::{Change, Outcome, PageFormat, PageRole};
use verity_numbers::length::Length;
#[test]
fn contents_parity() -> R<()> {
    let cap = capture()?;
    let (mut b, e) = Book::load(&cap, None)?;
    let story = 10;
    let key = b.doc.stories[story].id.clone();
    let lead = b.doc.stories[story].frames[0].page;
    let host = b.live.slots[lead];
    let Outcome::Done(doc, ..) = b
        .live
        .document
        .apply(Change::MakeFormat(PageFormat {
            border_width: Length::new(8).unwrap(),
        }))
        .unwrap()
    else {
        unreachable!()
    };
    let format = verity_document::Identity::new(doc.snapshot().counter).unwrap();
    let Outcome::Done(doc, ..) = doc
        .apply(Change::LinkFormat(vec![host], Some(format)))
        .unwrap()
    else {
        unreachable!()
    };
    b.live.document = doc;
    b.doc.pages[lead]
        .fields
        .insert(key.clone(), Role::Contents(3));
    let (mut other, active) = Book::load(&cap, None)?;
    other.live.document = b.live.document.clone();
    other.doc.pages[lead]
        .fields
        .insert(key.clone(), Role::Contents(3));
    let before = b.live.document.clone();
    let initial = b.flow(&b.doc.stories[story])?;
    let (planned, bodies) = proposal(&b, story, &initial)?;
    assert_eq!(b.live.document, before);
    assert!(!bodies.is_empty());
    let legacy = fill_chain(&mut b, story)?;
    assert_eq!(planned.slots, b.live.slots);
    assert!(planned.document.pages().eq(b.live.document.pages()));
    for body in bodies {
        let slot = body.frames[0].page;
        let page = planned.slots[slot];
        let facts = planned.document.page_facts(page).unwrap();
        let old = b.live.document.page_facts(page).unwrap();
        assert_eq!(facts.size, old.size);
        assert_eq!(facts.working, Some(format));
        assert_eq!(facts.working, old.working);
        assert_eq!(old.role, PageRole::Authored);
        let PageRole::Continuation { owner } = facts.role else {
            return Err("Missing generator".into());
        };
        assert!(
            matches!(&planned.document.row(owner).unwrap().own,verity_document::Own::Story(s) if s.key==key)
        );
        let pos = b
            .doc
            .stories
            .iter()
            .position(|t| t.frames[0].page == slot && matches!(b.role(t), Some(Role::Continue(_))))
            .unwrap();
        let range = legacy.ranges[&pos].clone();
        assert_eq!(
            b.capacity(&body, &initial.lines[range.start..])?,
            range.len()
        );
        assert_eq!(b.doc.stories[pos].frames[0].rect, body.frames[0].rect);
    }
    assert_eq!(legacy.lines, initial.lines);
    assert!(legacy.dests == initial.dests);
    let shared = fill_shared(&mut other, story)?;
    assert_eq!(legacy.ranges, shared.ranges);
    assert_eq!(legacy.lines, shared.lines);
    assert!(legacy.dests == shared.dests);
    b.publish(&e)?;
    other.publish(&active)?;
    assert_eq!(b.paging.order, other.paging.order);
    let path = std::env::temp_dir().join(format!("contents-{}.v11", uid()));
    other.write(&active, &path)?;
    let (restored, _) = Book::load(&cap, Some(path.clone()))?;
    assert_eq!(restored.live.document, other.live.document);
    assert_eq!(restored.paging.order, b.paging.order);
    let reopened = restored.flow(&restored.doc.stories[story])?;
    let final_flow = b.flow(&b.doc.stories[story])?;
    assert_eq!(reopened.lines, final_flow.lines);
    assert_eq!(reopened.ranges, final_flow.ranges);
    assert!(reopened.dests == final_flow.dests);
    drop((restored, other));
    ok(fs::remove_file(path))?;
    Ok(())
}
