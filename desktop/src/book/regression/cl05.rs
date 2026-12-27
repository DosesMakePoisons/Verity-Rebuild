//! Acceptance and bindings. An ordinary and a bound restore place the same text,
//! and only a completed sync moves the revision the publication holds.
use super::*;
use verity_document::Identity;

const TEXT: &str = "Hello Hello";
const NARROW: [i64; 4] = [40, 60, 48, 28];

fn linked() -> Text {
    let mut t = overflow::frame(0, NARROW, TEXT, 14);
    for y in [60, 160] {
        t.frames.push(Room {
            id: uid(),
            page: 1,
            rect: [40, y, 48, 28],
            anchor: None,
        });
    }
    t
}

// Each line as the frame host it landed on and the source offset it ends at.
fn placement(e: &Editor, t: &Text) -> R<Vec<(usize, usize)>> {
    let pages = e.binding().1;
    let mut out = vec![];
    for (page, end) in e.line_breaks(t)? {
        let host = pages.iter().position(|p| *p == page);
        out.push((host.ok_or("Line outside the binding")?, end));
    }
    Ok(out)
}

fn shot(e: &Editor, t: &Text) -> R<Vec<u8>> {
    let mut copy = t.clone();
    e.snapshot(&mut copy)?;
    ok(serde_json::to_vec(&copy))
}

fn stored(a: &App, story: usize) -> R<Vec<u8>> {
    ok(serde_json::to_vec(
        &a.book.as_ref().unwrap().work.doc.stories[story],
    ))
}

fn sync(a: &mut App) -> R<bool> {
    let b = a.book.as_mut().unwrap();
    b.work.live.sync(&mut b.work.doc, &b.editors, &a.editor)
}

fn edited(a: &App, story: usize, revision: u64) -> bool {
    let b = a.book.as_ref().unwrap();
    b.work.live.edited(&b.work.doc.stories[story].id, revision)
}

#[test]
fn cl05_ordinary_and_bound_restore_place_the_same_text() -> R<()> {
    let cap = capture()?;
    let (b, _) = Book::load(&cap, None)?;
    let t = linked();
    let before = b.work.live.clone();
    let ordinary = Editor::restore(&cap, &t)?;
    let bound = b.work.live.editor(&cap, &t)?;
    assert!(!ordinary.overset()? && !bound.overset()?);
    let lines = placement(&bound, &t)?;
    assert_eq!(placement(&ordinary, &t)?, lines);
    // Every byte and its separator is placed, and the text reaches the second page.
    assert_eq!(lines.last(), Some(&(1, TEXT.len() + 1)), "{lines:?}");
    assert!(shot(&ordinary, &t)? == shot(&bound, &t)?);
    assert_eq!((ordinary.revision, bound.revision), (0, 0));
    // The bound editor uses the publication's pages. The ordinary one invents hosts.
    let slots = &b.work.live.slots;
    let owner = b.work.live.document.page_place(slots[0]).unwrap().docket;
    assert_eq!(bound.binding(), (owner, vec![slots[0], slots[1], slots[1]]));
    assert_eq!(&bound.slots, slots);
    let (docket, pages) = ordinary.binding();
    assert_eq!(docket, Identity::STARTING_DOCKET);
    assert!(pages[0] != pages[1] && pages[1] == pages[2], "{pages:?}");
    assert!(pages.iter().all(|p| ordinary.slots.contains(p)));
    // Restoring reads the publication. It adopts nothing.
    assert!(b.work.live == before);
    assert!(b.work.live.edited(&t.id, bound.revision));
    Ok(())
}

#[test]
fn cl05_incomplete_placement_refuses_without_an_editor_or_adoption() -> R<()> {
    let cap = capture()?;
    let (b, _) = Book::load(&cap, None)?;
    let mut t = overflow::frame(0, NARROW, "Hello Hello Hello Hello", 14);
    let before = b.work.live.clone();
    let stories = (b.work.doc.stories.len(), b.editors.len());
    let ordinary = Editor::restore(&cap, &t).err();
    let bound = b.work.live.editor(&cap, &t).err();
    for cause in [&ordinary, &bound] {
        let cause = cause.as_deref().ok_or("Overset text was installed")?;
        assert!(cause.starts_with("Overflow at"), "{ordinary:?} {bound:?}");
    }
    assert!(b.work.live == before);
    assert_eq!((b.work.doc.stories.len(), b.editors.len()), stories);
    assert_eq!(b.work.live.story_count(), stories.0);
    assert!(
        b.work.live.edited(&t.id, 0),
        "Refused text gained a revision"
    );
    // A missing host is an invalid plan. It must not read as overflow.
    let mut wrong = t.clone();
    wrong.frames[0].page = b.work.live.slots.len();
    let cause = b
        .work
        .live
        .editor(&cap, &wrong)
        .err()
        .ok_or("Missing host")?;
    assert!(!cause.contains("Overflow"), "{cause}");
    // Control. The same words in a taller frame are placed by both routes.
    t.frames[0].rect[3] = 280;
    let bound = b.work.live.editor(&cap, &t)?;
    assert_eq!(
        placement(&Editor::restore(&cap, &t)?, &t)?,
        placement(&bound, &t)?
    );
    assert!(b.work.live == before);
    Ok(())
}

#[test]
fn cl05_refused_first_sync_leaves_the_accepted_revision_alone() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let story = a.book.as_ref().unwrap().active;
    let clean = a.editor.revision;
    assert!(!edited(&a, story, clean), "Opening left work unaccepted");
    a.editor.place_test_caret(0, 0)?;
    a.editor.paste("Before the first sync.\r\n")?;
    let (draft, revision) = (bytes(&mut a)?, a.editor.revision);
    assert_ne!(revision, clean);
    let (before, saved) = (
        a.book.as_ref().unwrap().work.live.clone(),
        stored(&a, story)?,
    );
    assert!(edited(&a, story, revision) && saved != draft);
    let slots = std::mem::take(&mut a.book.as_mut().unwrap().work.live.slots);
    let refused = sync(&mut a);
    a.book.as_mut().unwrap().work.live.slots = slots;
    let cause = refused.err().ok_or("First sync accepted without pages")?;
    assert!(cause.contains("Page"), "{cause}");
    assert!(a.book.as_ref().unwrap().work.live == before, "{cause}");
    assert!(stored(&a, story)? == saved, "{cause}");
    assert!(edited(&a, story, revision), "Refusal claimed {revision}");
    assert!(!edited(&a, story, clean), "Refusal dropped {clean}");
    assert_eq!(a.editor.revision, revision);
    assert!(bytes(&mut a)? == draft);
    // Control. The same draft is adopted once the pages are back.
    assert!(sync(&mut a)?);
    assert!(!edited(&a, story, revision) && edited(&a, story, clean));
    assert!(stored(&a, story)? == draft);
    assert!(a.book.as_ref().unwrap().work.live.document != before.document);
    assert_eq!(a.editor.revision, revision);
    assert!(!sync(&mut a)?);
    Ok(())
}

#[test]
fn cl05_parked_draft_is_adopted_at_its_own_revision() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let story = a.book.as_ref().unwrap().active;
    a.editor.place_test_caret(0, 0)?;
    a.editor.paste("Parked before adoption.\r\n")?;
    let (draft, parked) = (bytes(&mut a)?, a.editor.revision);
    let b = a.book.as_mut().unwrap();
    b.focus(&mut a.editor, 1, 10)?;
    let (other, active) = (b.active, a.editor.revision);
    assert_ne!(story, other);
    let held = b.editors[story].as_ref().map(|e| e.revision);
    assert_eq!(held, Some(parked), "Parking changed the draft revision");
    let (before, untouched) = (b.work.live.document.clone(), stored(&a, other)?);
    // Before. Only the parked draft is ahead of the publication.
    assert!(edited(&a, story, parked) && !edited(&a, other, active));
    assert!(stored(&a, story)? != draft);
    assert!(sync(&mut a)?);
    // After. Each story is held at its own editor's revision.
    assert!(!edited(&a, story, parked) && !edited(&a, other, active));
    assert_ne!(parked, active);
    assert!(edited(&a, story, active));
    assert!(stored(&a, story)? == draft);
    assert!(stored(&a, other)? == untouched);
    let b = a.book.as_ref().unwrap();
    assert!(b.work.live.document != before);
    // Acceptance moved the publication. It left both editors as they were.
    assert_eq!(b.editors[story].as_ref().map(|e| e.revision), held);
    assert_eq!((b.active, a.editor.revision), (other, active));
    assert!(!sync(&mut a)?);
    Ok(())
}
