//! Slice 23. Start each independent route from the same saved issue.
use super::*;
use crate::editing::interruption::{Point::BeforeVisit, failure};
use insert::controls::{
    self,
    Reply::{Apply, Cancel},
};
use workspace::button_action;
mod proofs;
pub(in crate::book::regression::page_baseline::acceptance::trial) mod recovery;

pub(in crate::book::regression::page_baseline::acceptance::trial) fn seed(
    path: &Path,
) -> R<(usize, usize)> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    ownership::prepare(b)?;
    let mut photo = b
        .work
        .doc
        .pages
        .iter()
        .flat_map(|p| &p.objects)
        .find(|o| o.picture())
        .unwrap()
        .clone();
    photo.id = uid();
    b.work.doc.pages[6].objects.push(photo);
    let mut drag = overflow::frame(0, [40, 60, 48, 60], "Hello Hello Hello", 14);
    drag.frames.push(Room {
        id: uid(),
        page: 1,
        rect: [72, 96, 48, 28],
        anchor: None,
    });
    let i = b.work.doc.stories.len();
    b.editors.push(Some(b.work.live.editor(b.cap, &drag)?));
    b.work.doc.stories.push(drag);
    let typed = linked_ready(&mut a, path, 1)?;
    Ok((typed, i))
}
pub(in crate::book::regression::page_baseline::acceptance::trial) fn appendix(
    b: &Book,
) -> R<Vec<u8>> {
    let doc = &b.work.live.document;
    let id = doc.dockets().last().unwrap();
    let order = doc.row(id).unwrap().order().collect::<Vec<_>>();
    assert_eq!(order, b.work.live.slots[5..8]);
    let texts = b
        .work
        .doc
        .stories
        .iter()
        .filter(|s| (5..8).contains(&s.frames[0].page))
        .collect::<Vec<_>>();
    assert!(!texts.is_empty());
    let photo = b.work.doc.pages[6]
        .objects
        .last()
        .unwrap()
        .asset
        .as_ref()
        .unwrap();
    ok(serde_json::to_vec(&(
        &b.work.doc.pages[5..8],
        texts,
        &b.work.doc.assets[photo],
    )))
}

fn add(a: &mut App, story: usize, fault: bool) -> R<()> {
    let b = a.book.as_mut().unwrap();
    b.focus(&mut a.editor, 1, story)?;
    a.set_mode(Mode::Text);
    a.book.as_mut().unwrap().prepare_flow(&mut a.editor)?;
    a.editor.place_test_caret(0, 11)?;
    a.editor.edit(Command::Text(" Hello"))?;
    if fault {
        failure(BeforeVisit, || a.execute(Do::Page(Add)));
        let b = a.book.as_ref().unwrap();
        assert_eq!(history(b)?, [2, 0]);
        let stale = button_action(a, "Undo page addition")?;
        let caret = a.editor.locations();
        let mut prior = parts(b, &a.editor)?;
        // The new blank has a single frame. The linked caret belongs to the page we left.
        assert!(prior.remove("linked-selection").is_some());
        a.execute(button_action(a, "Visit page again")?)?;
        // A successful visit retires all missed-visit actions.
        assert!(button_action(a, "Undo page addition").is_err());
        a.execute(stale)?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.editors[story].as_ref().unwrap().locations(), caret);
        assert!(parts(b, &a.editor)? == prior);
    } else {
        a.execute(Do::Page(Add))?;
    }
    let b = a.book.as_ref().unwrap();
    assert_eq!((b.page, b.visible_page()), (9, 9));
    assert_eq!(
        b.work.doc.stories[story].paragraphs[0].text,
        "Hello Hello Hello"
    );
    assert_eq!(b.work.doc.stories[story].frames.last().unwrap().page, 8);
    assert_eq!(history(b)?, [2, 0]);
    check_page(b, &a.editor, 9, 1)
}

fn apply(a: &mut App, group: &str, fault: bool) -> R<()> {
    let m = table();
    if fault {
        controls::script([Apply(m.clone()), Cancel]);
        controls::collide(group);
        let (result, trial) = record(Some(EditorAt(11, 1)), || {
            a.execute(Do::Insert(insert::Kind::Table))
        })?;
        result?;
        let seen = controls::seen();
        assert!(seen[1].0 == m && seen[1].1.contains("EditorAt(11, 1)"));
        trial.before.check(a.book.as_ref().unwrap(), &a.editor)?;
        assert!(button_action(a, "Undo page addition").is_err());
    }
    controls::script([Apply(m)]);
    controls::collide(group);
    a.execute(Do::Insert(insert::Kind::Table))?;
    assert_eq!(controls::seen().len(), 1);
    assert_eq!(controls::composed(), 1);
    assert!(button_action(a, "Undo page addition").is_err());
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.insert_parts(group), [(0, 9), (1, 10), (2, 11)]);
    assert_eq!(history(b)?, [3, 0]);
    check_page(b, &a.editor, 10, 9)?;
    check_page(b, &a.editor, 11, 10)
}

struct ResultPages {
    pixels: Vec<Vec<u32>>,
    appendix: Vec<u8>,
}
fn run(path: &Path, stories: (usize, usize), fault: bool) -> R<ResultPages> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    reopen(&mut a, path)?;
    assert_eq!(history(a.book.as_ref().unwrap())?, [1, 0]); // Appendix photograph.
    let other = appendix(a.book.as_ref().unwrap())?;
    let group = uid();
    add(&mut a, stories.0, fault)?;
    apply(&mut a, &group, fault)?;
    if fault {
        proofs::retry(&mut a)?;
    }
    let pixels = proofs::render(&a)?;
    let b = a.book.as_ref().unwrap();
    let prior = Before::read(b, &a.editor)?;
    let images = b.pictures.images.clone();
    let info = b.pictures.metadata.clone();
    assert_eq!(prior.orders.display, [0, 1, 9, 10, 11, 8, 2, 3, 4, 5, 6, 7]);
    assert_eq!(prior.orders.display, prior.orders.manual);
    assert_eq!(prior.orders.display, prior.orders.native);
    recovery::cancel(&mut a, stories.1, path, fault)?;
    recovery::replay(&mut a, path, (stories, fault), &prior)?;
    let b = a.book.as_ref().unwrap();
    assert!(appendix(b)? == other);
    assert!(b.pictures.images == images && b.pictures.metadata == info);
    assert!(pixels == proofs::render(&a)?);
    assert_eq!(b.work.insert_parts(&group), [(0, 9), (1, 10), (2, 11)]);
    println!(
        "Joint faults={fault} {:?} identical appendix, history {:?}",
        orders(b),
        history(b)?
    );
    Ok(ResultPages {
        pixels,
        appendix: other,
    })
}
#[test]
fn joint23_issue() -> R<()> {
    let dir = Trial::new()?;
    let original = dir.path();
    let stories = seed(&original)?;
    let bytes = ok(fs::read(&original))?;
    let copy = |fault| {
        let trial = Trial::new()?;
        ok(fs::write(trial.path(), &bytes))?;
        run(&trial.path(), stories, fault)
    };
    let control = copy(false)?;
    let interrupted = copy(true)?;
    assert!(control.pixels == interrupted.pixels && control.appendix == interrupted.appendix);
    assert!(ok(fs::read(original))? == bytes);
    Ok(())
}
