//! Cancel a resize with the table on Redo. Retry display without Apply.
use super::*;
use crate::editing::interruption::{Point::BeforeVisit, failure};
use insert::controls::{self, Reply::Apply};
use workspace::button_action;

pub(super) fn blank(a: &mut App, path: &Path) -> R<()> {
    ownership::prepare(a.book.as_mut().unwrap())?;
    linked_ready(a, path, 1)?;
    a.visit(6)?;
    a.execute(Do::Page(Add))?;
    save(a, path)?;
    reopen(a, path)?;
    a.visit(8)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!((b.page, b.visible_page()), (8, 8));
    assert!(b.work.live.document.dockets().count() >= 2);
    assert_ne!(
        b.work
            .live
            .document
            .page_place(b.work.live.slots[8])
            .unwrap()
            .docket,
        b.work
            .live
            .document
            .page_place(b.work.live.slots[2])
            .unwrap()
            .docket
    );
    assert_eq!(history(b)?, [1, 0]);
    Ok(())
}

pub(super) fn cancel_then_redo(a: &mut App) -> R<()> {
    let b = a.book.as_mut().unwrap();
    let i = b
        .work
        .doc
        .stories
        .iter()
        .position(|t| t.frames.len() == 2 && t.frames[0].page == 2)
        .unwrap();
    b.focus(&mut a.editor, 2, i)?;
    a.set_mode(Mode::Text);
    let b = a.book.as_ref().unwrap();
    assert_eq!(history(b)?, [1, 1]);
    let before = Before::read(b, &a.editor)?;
    pending::controls::cancel_table_resize(a)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(before.history, history(b)?);
    assert!(b.work.doc.pages == before.pages && b.work.doc.assets == before.assets);
    assert_eq!(b.work.live.document, before.doc);
    assert!(before.parts == parts(b, &a.editor)?);
    a.enter_select();
    shortcut(a, "y")
}

pub(super) fn check(b: &Book, prior: &Before) -> R<()> {
    assert_eq!(orders(b), prior.orders);
    assert_eq!(b.work.live.document, prior.doc);
    assert_eq!(b.work.live.slots, prior.slots);
    assert!(b.work.doc.pages == prior.pages && b.work.art.observed == prior.observed);
    assert!(b.work.doc.assets == prior.assets);
    assert!(ok(serde_json::to_vec(&b.work.doc.stories))? == prior.stories);
    assert_eq!(history(b)?, prior.history);
    Ok(())
}

#[test]
fn table20_saved_undo_cancel_then_redo() -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let path = file.path();
    let mut a = issue(&cap)?;
    blank(&mut a, &path)?;
    let group = uid();
    install(&mut a, &group)?;
    let b = a.book.as_ref().unwrap();
    let prior = Before::read(b, &a.editor)?;
    let images = b.pictures.images.clone();
    let info = b.pictures.metadata.clone();
    save(&mut a, &path)?;
    reopen(&mut a, &path)?;
    a.enter_select();
    shortcut(&mut a, "z")?;
    save(&mut a, &path)?;
    reopen(&mut a, &path)?;
    cancel_then_redo(&mut a)?;
    let b = a.book.as_ref().unwrap();
    check(b, &prior)?;
    assert!(images == b.pictures.images && info == b.pictures.metadata);
    assert_eq!(b.selected_id(), prior.focus.3);
    assert_eq!(b.work.insert_parts(&group), [(0, 8), (1, 9), (2, 10)]);
    Ok(())
}

fn apply(a: &mut App) -> R<()> {
    controls::script([Apply(table())]);
    a.execute(Do::Insert(insert::Kind::Table))?;
    assert_eq!(controls::seen().len(), 1);
    Ok(())
}

#[test]
fn table20_visit_retry_then_insert() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    failure(BeforeVisit, || a.execute(Do::Page(Add)));
    let again = button_action(&a, "Visit page again")?;
    let undo = button_action(&a, "Undo page addition")?;
    let prior = Before::read(a.book.as_ref().unwrap(), &a.editor)?;
    a.execute(again)?;
    let b = a.book.as_ref().unwrap();
    check(b, &prior)?;
    assert_eq!((b.page, b.visible_page()), (8, 8));
    apply(&mut a)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(history(b)?, [2, 0]);
    assert!(button_action(&a, "Undo page addition").is_err());
    let prior = Before::read(b, &a.editor)?;
    a.execute(undo)?;
    prior.check(a.book.as_ref().unwrap(), &a.editor)?;
    shortcut(&mut a, "z")?;
    assert_eq!(a.book.as_ref().unwrap().work.total(), 9);
    Ok(())
}

fn paint(a: &App) -> R<Vec<u32>> {
    let v = a.view;
    let b = a.book.as_ref().unwrap();
    let mut out = vec![0; (v.size.0 * (v.size.1 + bar::MAGAZINE_HEIGHT + bar::FOOT)) as usize];
    b.workspace(
        (&a.editor, &a.bar, &a.docks),
        (v, &mut out),
        (true, true, None),
    )?;
    Ok(out)
}

#[test]
fn table20_refresh_after_apply() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.page_action(Add)?;
    apply(&mut a)?;
    let b = a.book.as_ref().unwrap();
    let before = Before::read(b, &a.editor)?;
    let k = b.work.doc.pages[8].objects[0].asset.clone().unwrap();
    let image = a.book.as_mut().unwrap().pictures.images.remove(&k).unwrap();
    for _ in 0..2 {
        let failed = paint(&a).map(drop);
        assert!(failed.is_err());
        assert!(
            !a.exit_after_paint(failed),
            "display failure exits with unsaved table"
        );
        assert!(a.error.is_none());
    }
    a.book.as_mut().unwrap().pictures.images.insert(k, image);
    let pixels = paint(&a)?;
    assert!(!a.exit_after_paint(Ok(())));
    assert_eq!(pixels, paint(&a)?);
    before.check(a.book.as_ref().unwrap(), &a.editor)?;
    assert_eq!(controls::composed(), 1);
    assert!(a.exit_after_paint(Err("Unrelated draw".into())));
    Ok(())
}
