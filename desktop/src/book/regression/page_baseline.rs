//! R1.01–04. Observe the old page command without settling the editor in the test.
use super::*;
use journal_retry::Trial;
use pages::Action::{self, Add, Delete, Move};
use std::cell::Cell;
use workspace::Do;

pub(in crate::book) mod acceptance;
pub(in crate::book) mod pending;
mod stale;
mod visits;

// The command has no private installation phase yet. These one-shot, thread-local
// probes run after publication and at the last point before live mutation.
type Probe = fn(&mut Book, &Editor) -> R<()>;
thread_local! {
    static INPUT: Cell<Option<Probe>> = const { Cell::new(None) };
    static CHANGE: Cell<Option<Probe>> = const { Cell::new(None) };
}

pub(in crate::book) fn after_input(b: &mut Book, e: &Editor) -> R<()> {
    INPUT.take().map_or(Ok(()), |probe| probe(b, e))
}
pub(in crate::book) fn before_change(b: &mut Book, e: &Editor) -> R<()> {
    CHANGE.take().map_or(Ok(()), |probe| probe(b, e))
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Orders {
    native: Vec<usize>,
    manual: Vec<usize>,
    display: Vec<usize>,
}

fn orders(b: &Book) -> Orders {
    Orders {
        native: b
            .work
            .live
            .document
            .pages()
            .map(|p| b.work.live.slots.iter().position(|&s| s == p).unwrap())
            .collect(),
        manual: b.work.sequence().pages,
        display: b.work.paging.order.clone(),
    }
}

fn after(list: &mut Vec<usize>, source: usize, new: usize) {
    list.insert(list.iter().position(|&p| p == source).unwrap() + 1, new);
}

fn history(b: &Book) -> R<[usize; 2]> {
    let mut parts = magazine::Parts::default();
    b.work.art.store(&mut parts)?;
    Ok(["art/0/", "art/1/"]
        .map(|prefix| parts.keys().filter(|key| key.starts_with(prefix)).count()))
}

fn save(a: &mut App, path: &Path) -> R<()> {
    let b = a.book.as_mut().unwrap();
    b.write(&a.editor, path)?;
    assert!(!b.changes.dirty && !b.changes.history_dirty);
    Ok(())
}

fn reopen(a: &mut App, path: &Path) -> R<()> {
    let cap = a.book.take().unwrap().cap;
    let (b, e) = Book::load(cap, Some(path.into()))?;
    a.book = Some(b);
    a.editor = e;
    Ok(())
}

// Capture the actual state after pending input, never by calling publish ourselves.
thread_local! {
    static CHECKPOINT: Cell<Option<Checkpoint>> = const { Cell::new(None) };
}
struct Checkpoint {
    orders: Orders,
    history: [usize; 2],
    slots: Vec<verity_document::Identity>,
    stories: Vec<u8>,
    pages: Vec<Page>,
    assets: BTreeMap<String, String>,
    explicit: bool,
    source: usize,
}

fn checkpoint(b: &mut Book, _: &Editor) -> R<()> {
    CHECKPOINT.set(Some(Checkpoint {
        orders: orders(b),
        history: history(b)?,
        slots: b.work.live.slots.clone(),
        stories: ok(serde_json::to_vec(&b.work.doc.stories))?,
        pages: b.work.doc.pages.clone(),
        assets: b.work.doc.assets.clone(),
        explicit: b.work.doc.pages[0].sequence.is_some(),
        source: b.visible_page(),
    }));
    Ok(())
}

fn add(a: &mut App, path: &Path, panel: bool, siblings: bool) -> R<Checkpoint> {
    let source = a.book.as_ref().unwrap().visible_page();
    INPUT.set(Some(checkpoint));
    if panel {
        dock_drag(a, (82, 56), (82, 56))?;
    } else {
        a.execute(Do::Page(Add))?;
    }
    let before = CHECKPOINT
        .take()
        .ok_or("Add never reached the checkpoint")?;
    assert_eq!(source, before.source);
    let n = before.slots.len();
    let mut expected = before.orders.clone();
    after(&mut expected.native, source, n);
    after(&mut expected.manual, if siblings { 1 } else { source }, n);
    after(&mut expected.display, if siblings { 9 } else { source }, n);
    let b = a.book.as_ref().unwrap();
    println!(
        "Add from {source}, select={}, history {:?} -> {:?}, {:?} -> {:?}",
        a.transforming(),
        before.history,
        history(b)?,
        before.orders,
        orders(b)
    );
    assert!(a.transforming());
    assert_eq!(b.visible_page(), n);
    assert!(b.changes.dirty && b.changes.history_dirty);
    assert_eq!(b.work.live.slots.len(), n + 1);
    let id = b.work.live.slots[n];
    let key = b.work.doc.pages[n].id.clone();
    let doc = &b.work.live.document;
    assert_eq!(
        doc.page_place(id).unwrap().docket,
        doc.page_place(before.slots[source]).unwrap().docket
    );
    let check = |b: &Book, added: bool| -> R<()> {
        assert_eq!(&orders(b), if added { &expected } else { &before.orders });
        assert_eq!(&b.work.live.slots[..n], &before.slots);
        assert_eq!(b.work.live.slots[n], id);
        assert_eq!(b.work.doc.pages[n].id, key);
        assert!(b.work.doc.pages[n].objects.is_empty() && b.work.doc.pages[n].auto.is_none());
        let mut pages = b.work.doc.pages[..n].to_vec();
        if added {
            pages[0].sequence = before.pages[0].sequence.clone();
        }
        assert!(
            pages == before.pages,
            "Existing page, link or artwork changed"
        );
        assert_eq!(
            b.work.sequence().removed,
            before.pages[0].sequence.clone().unwrap_or_default().removed
        );
        assert!(b.work.doc.assets == before.assets);
        library::validate(&b.work.doc)?;
        assert_eq!(
            b.work.doc.pages[0].sequence.is_some(),
            added || before.explicit
        );
        assert_eq!(
            history(b)?,
            [before.history[0] + usize::from(added), usize::from(!added)]
        );
        let old = ok(serde_json::to_vec(
            &b.work
                .doc
                .stories
                .iter()
                .filter(|t| !t.frames.iter().any(|f| f.page == n))
                .collect::<Vec<_>>(),
        ))?;
        assert!(
            old == before.stories,
            "An existing story or frame chain changed"
        );
        Ok(())
    };
    check(b, true)?;
    // Immediate contextual Undo, then repeat across both saved states.
    shortcut(a, "z")?;
    check(a.book.as_ref().unwrap(), false)?;
    shortcut(a, "y")?;
    check(a.book.as_ref().unwrap(), true)?;
    save(a, path)?;
    reopen(a, path)?;
    check(a.book.as_ref().unwrap(), true)?;
    a.enter_select();
    shortcut(a, "z")?;
    check(a.book.as_ref().unwrap(), false)?;
    save(a, path)?;
    reopen(a, path)?;
    check(a.book.as_ref().unwrap(), false)?;
    a.enter_select();
    shortcut(a, "y")?;
    check(a.book.as_ref().unwrap(), true)?;
    Ok(before)
}

fn ordinary(select: bool, siblings: bool) -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    if siblings {
        ownership::prepare(a.book.as_mut().unwrap())?;
        a.asset_action(assets::Action::Jump(2, 1))?;
        a.library_action(library::Action::Create(false))?;
        a.visit(4)?;
        a.library_action(library::Action::Place(0))?;
        a.visit(2)?;
        a.set_mode(Mode::Text);
        for j in 0..36 {
            a.execute(Do::AddText)?;
            type_in(&mut a, &format!("Section {j}"))?;
            a.assign(fields::Action::Heading(2))?;
        }
        a.jump_heading(10)?;
        a.assign(fields::Action::Contents(3))?;
        let b = a.book.as_mut().unwrap();
        b.work.doc.pages[0].sequence = Some(b.work.sequence());
        b.publish(&a.editor)?;
        a.page_action(Add)?;
        shortcut(&mut a, "z")?;
        a.visit(8)?;
    }
    let legacy = path.with_file_name("legacy.v11");
    let body = include_bytes!("../../../tideline.json");
    let original = [OLD_MAGIC, &fingerprint(body), body].concat();
    if siblings {
        save(&mut a, &path)?;
        reopen(&mut a, &path)?;
        a.visit(8)?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.work.paging.order, [0, 1, 8, 9, 2, 3, 4, 5, 6, 7]);
        assert_eq!(b.work.sequence().pages, (0..8).collect::<Vec<_>>());
        assert!(b.work.doc.pages[8].auto.is_some() && b.work.doc.pages[9].auto.is_some());
        assert!(b.work.art.available(true));
        assert!(b.work.live.document.dockets().count() >= 2);
        assert!(b.work.doc.pages[2].defines() && !b.work.doc.pages[4].shared.is_empty());
    } else {
        ok(fs::write(&legacy, &original))?;
        reopen(&mut a, &legacy)?;
        a.visit(2)?;
        assert!(
            a.book.as_ref().unwrap().work.doc.pages[0]
                .sequence
                .is_none()
        );
    }
    if select {
        a.enter_select()
    } else {
        a.set_mode(Mode::Text)
    }
    assert_eq!(a.transforming(), select);
    add(&mut a, &path, !siblings, siblings)?;
    if !siblings {
        assert!(ok(fs::read(&legacy))? == original);
    }
    Ok(())
}

#[test]
fn r1_01_normal_text() -> R<()> {
    ordinary(false, false)
}
#[test]
fn r1_01_normal_select() -> R<()> {
    ordinary(true, false)
}
#[test]
fn r1_01_siblings_text() -> R<()> {
    ordinary(false, true)
}
#[test]
fn r1_01_siblings_select() -> R<()> {
    ordinary(true, true)
}

fn paragraph(a: &mut App) -> R<()> {
    a.set_mode(Mode::Text);
    a.editor.place_test_caret(0, 0)?;
    a.editor.paste("A paragraph before Add.\r\n")?;
    assert_eq!(current(a)?.paragraphs[0].text, "A paragraph before Add.");
    Ok(())
}

#[test]
fn r1_02_pending_paragraph() -> R<()> {
    typing(false)
}
#[test]
fn r1_02_failed_sync_then_retry() -> R<()> {
    typing(true)
}

fn typing(fail: bool) -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    save(&mut a, &path)?;
    paragraph(&mut a)?;
    let text = bytes(&mut a)?;
    let b = a.book.as_mut().unwrap();
    let story = b.active;
    let mut status = None;
    assert!(ok(serde_json::to_vec(&b.work.doc.stories[story]))? != text);
    if fail {
        let doc = b.work.live.document.clone();
        let pages = b.work.doc.pages.clone();
        let before = (history(b)?, b.work.paging.order.clone());
        let disk = ok(fs::read(&path))?;
        // Withhold the frame-to-page mapping from the first native story sync.
        let slots = std::mem::take(&mut b.work.live.slots);
        let result = a.execute(Do::Page(Add));
        let b = a.book.as_mut().unwrap();
        b.work.live.slots = slots;
        status = Some(b.save_status(&a.editor).label());
        println!(
            "Sync refusal {result:?}, dirty={}, history_dirty={}, status={status:?}",
            b.changes.dirty, b.changes.history_dirty
        );
        assert!(result.unwrap_err().contains("No page was added"));
        assert_eq!(b.refused.failed_input.as_ref().unwrap().cause, "Page");
        assert!(b.work.live.document == doc && b.work.doc.pages == pages);
        assert!(ok(fs::read(&path))? == disk);
        assert_eq!(before, (history(b)?, b.work.paging.order.clone()));
        assert!(bytes(&mut a)? == text);
    }
    add(&mut a, &path, false, false)?;
    assert!(
        ok(serde_json::to_vec(
            &a.book.as_ref().unwrap().work.doc.stories[story]
        ))? == text
    );
    assert_ne!(
        status,
        Some("Saved"),
        "Pending paragraph remained recoverable and retry succeeded, but the failed sync reported Saved"
    );
    Ok(())
}

fn linked<'a>(a: &mut App<'a>, path: &Path) -> R<usize> {
    linked_on(a, path, 1)
}

fn linked_ready(a: &mut App, path: &Path, host: usize) -> R<usize> {
    let b = a.book.as_mut().unwrap();
    let mut t = overflow::frame(host, [40, 60, 48, 28], "Hello Hello", 14);
    t.frames.push(Room {
        id: uid(),
        page: host,
        rect: [72, 96, 48, 28],
        anchor: None,
    });
    let e = b.work.live.editor(b.cap, &t)?;
    let i = b.work.doc.stories.len();
    b.work.doc.stories.push(t);
    b.editors.push(Some(e));
    b.focus(&mut a.editor, host, i)?;
    b.publish(&a.editor)?;
    growth::automatic(b)?;
    save(a, path)?;
    Ok(i)
}

fn linked_on(a: &mut App, path: &Path, host: usize) -> R<usize> {
    let i = linked_ready(a, path, host)?;
    let b = a.book.as_mut().unwrap();
    b.prepare_flow(&mut a.editor)?;
    a.editor.place_test_caret(0, 11)?;
    a.editor.edit(Command::Text(" Hello"))?;
    assert_eq!(b.work.doc.pages.len(), 8);
    Ok(i)
}

fn continuation(follow: bool) -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    let story = linked(&mut a, &path)?;
    let b = a.book.as_mut().unwrap();
    let steps = history(b)?;
    if follow {
        b.publish(&a.editor)?;
        b.follow(&mut a.editor)?;
    }
    assert_eq!(b.visible_page(), if follow { 8 } else { 1 });
    let c = add(&mut a, &path, false, false)?;
    assert_eq!(c.history, steps);
    assert_eq!(c.orders.display, [0, 1, 8, 2, 3, 4, 5, 6, 7]);
    assert_eq!(c.orders.native, c.orders.display);
    assert_eq!(c.orders.manual, c.orders.display);
    let t = &a.book.as_ref().unwrap().work.doc.stories[story];
    assert_eq!(t.paragraphs[0].text, "Hello Hello Hello");
    assert_eq!(
        t.frames.iter().map(|f| f.page).collect::<Vec<_>>(),
        [1, 1, 8]
    );
    Ok(())
}
#[test]
fn r1_03_from_host() -> R<()> {
    continuation(false)
}
#[test]
fn r1_03_from_continuation() -> R<()> {
    continuation(true)
}

// Negative control for the three independent order checks. Corrupt only
// disposable state after a real Add, one projection at a time.
#[test]
fn detects_wrong_order_even_when_page_count_matches() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.execute(Do::Page(Add))?;
    let b = a.book.as_mut().unwrap();
    let expected = orders(b);
    b.work.paging.order.swap(2, 3);
    assert_ne!(orders(b), expected);
    b.work.paging.order.swap(2, 3);
    b.work.doc.pages[0]
        .sequence
        .as_mut()
        .unwrap()
        .pages
        .swap(2, 3);
    assert_ne!(orders(b), expected);
    b.work.doc.pages[0]
        .sequence
        .as_mut()
        .unwrap()
        .pages
        .swap(2, 3);
    b.work.live.slots.swap(2, 8);
    assert_ne!(orders(b), expected);
    Ok(())
}
