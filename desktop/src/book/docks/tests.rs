use super::*;

#[test]
fn assets_previous_layout_upgrade() {
    let mut layout = preset(0);
    layout.take(Assets);
    let old = layout.clone();
    upgrade(&mut layout);
    upgrade(&mut layout);
    assert!(layout.valid());
    layout.take(Assets);
    assert_eq!(layout, old);
}
#[test]
fn dock_validates_and_reorders() {
    let mut layout = preset(0);
    layout.dock(Inspect, Right, Some(Output));
    assert_eq!(layout.groups[1].tabs, vec![Type, Arrange, Inspect, Output]);
    assert!(layout.valid());
    layout.groups[0].tabs.push(Inspect);
    assert!(!layout.valid());
    let mut layout = preset(1);
    layout.groups[0].open = Some(Output);
    assert!(!layout.valid());
}

#[test]
fn stored_dockets_are_read_only_after_magazine_reopen() -> R<()> {
    use verity_document::{DocketFacts, Facing, Outcome};
    use verity_studio::pages::{self, dockets::DocketEdit};
    let cap = capture()?;
    let (mut book, editor) = Book::load(&cap, None)?;
    let file = std::env::temp_dir().join(format!("docket-{}.v11", uid()));
    book.write(&editor, &file)?;
    // Supply a prepared Document as a fixture, without enabling a desktop edit.
    let doc = &book.work.live.document;
    let view = pages::rows(doc, &Default::default()).map_err(|r| r.sentence())?;
    let facts = DocketFacts {
        name: "B10 Appendix".into(),
        pagination: verity_document::DocketPagination::legacy(Facing::FirstRight, 37),
    };
    let Outcome::Done(next, _, _) = DocketEdit::AddAfter(facts)
        .apply(view.first().ok_or("header")?, doc)
        .map_err(|e| format!("{e:?}"))?
    else {
        return Err("Missing docket insertion".into());
    };
    let expected = next.snapshot();
    book.work.live.document = next;
    book.write(&editor, &file)?;
    drop(book);
    let (reopened, editor) = Book::load(&cap, Some(file.clone()))?;
    assert_eq!(reopened.work.live.document.snapshot(), expected);
    let area = Area {
        x: 0,
        y: 0,
        w: 244,
        h: 4096,
    };
    let Body::Rows(grid) = reopened.body(Output, (&editor, &Workspace::default()), area)? else {
        return Err("Missing Output rows".into());
    };
    let (rect, _, cmd) = grid
        .visible()
        .find(|(_, name, _)| *name == "B10 Appendix")
        .ok_or("Missing docket")?;
    assert!(cmd.is_none());
    assert!(grid.hit((rect[0], rect[1])).is_none());
    assert!(!reopened.changes.dirty);
    assert_eq!(reopened.work.live.document.snapshot(), expected);
    drop(reopened);
    ok(fs::remove_file(file))?;
    Ok(())
}
