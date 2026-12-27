//! Slice 12. Observe the two real callers without running publication for them.
use super::*;
use Stop::*;
pub(super) mod workflow;

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub(in crate::book) enum Stop {
    Native(usize),
    Allocated(usize),
    EditorAt(usize, usize),
    Snapshot(usize, usize),
    Ready(usize),
    SequenceWritten,
    OrderRebuilt,
}

struct Attempt {
    stop: Option<Stop>,
    before: Before,
    live: native::Live,
    steps: Vec<Stop>,
    counts: Vec<usize>,
}
thread_local! {
    static RECORD: Cell<bool> = const { Cell::new(false) };
    static ATTEMPT: Cell<Option<Attempt>> = const { Cell::new(None) };
    static FAULT: Cell<Option<Stop>> = const { Cell::new(None) };
}

pub(in crate::book) fn begin<'a>(b: &Book<'a>, e: &Editor<'a>) -> R<()> {
    if RECORD.replace(false) {
        ATTEMPT.set(Some(Attempt {
            stop: FAULT.take(),
            before: Before::read(b, e)?,
            live: b.work.live.clone(),
            steps: vec![],
            counts: vec![],
        }));
    }
    Ok(())
}

pub(in crate::book) fn at(b: &Book, step: Stop) -> R<()> {
    if let Some(mut trial) = ATTEMPT.take() {
        trial.steps.push(step);
        if matches!(step, Native(_)) {
            trial.counts.push(b.work.doc.pages.len());
        }
        let fail = trial.stop == Some(step);
        ATTEMPT.set(Some(trial));
        if fail {
            return Err(format!("Preparation interrupted at {step:?}"));
        }
    }
    Ok(())
}

fn record(stop: Option<Stop>, run: impl FnOnce() -> R<()>) -> R<(R<()>, Attempt)> {
    FAULT.set(stop);
    RECORD.set(true);
    let result = run();
    let trial = ATTEMPT
        .take()
        .ok_or_else(|| format!("No preparation: {result:?}"))?;
    println!(
        "Preparation {stop:?}, counts {:?}, steps {:?}",
        trial.counts, trial.steps
    );
    Ok((result, trial))
}

fn page(n: usize) -> [Stop; 7] {
    [
        Native(n),
        Allocated(n),
        EditorAt(n, 0),
        Snapshot(n, 0),
        EditorAt(n, 1),
        Snapshot(n, 1),
        Ready(n),
    ]
}

fn check_page<'a>(b: &Book<'a>, e: &Editor<'a>, n: usize, source: usize) -> R<()> {
    let doc = &b.work.live.document;
    let id = b.work.live.slots[n];
    let prior = b.work.live.slots[source];
    let place = doc.page_place(id).unwrap();
    let original = doc.page_place(prior).unwrap();
    assert_eq!(place.docket, original.docket);
    assert_eq!(place.position, original.position + 1);
    assert_eq!(
        doc.page_format(id).unwrap(),
        doc.page_format(prior).unwrap()
    );
    let mut ids = vec![];
    for (i, t) in b
        .work
        .doc
        .stories
        .iter()
        .enumerate()
        .filter(|(_, t)| t.frames[0].page == n)
    {
        assert_eq!(t.frames.len(), 1);
        let ed = b.editors[i].as_ref().unwrap_or(e);
        assert_eq!(ed.binding(), (place.docket, vec![id]));
        let mut actual = t.clone();
        ed.snapshot(&mut actual)?;
        assert_eq!(ok(serde_json::to_vec(t))?, ok(serde_json::to_vec(&actual))?);
        ids.push(&t.id);
    }
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);
    assert!(b.work.doc.pages[n].fields.contains_key(ids[1]));
    assert!(b.work.art.observed[n] == b.work.doc.pages[n]);
    assert_eq!(b.viewing.previews.borrow().len(), b.work.doc.pages.len());
    Ok(())
}

fn rollback(a: &App, trial: &Attempt, stop: Stop, result: R<()>) -> R<()> {
    let b = a.book.as_ref().unwrap();
    assert_eq!(
        result.unwrap_err(),
        format!("Preparation interrupted at {stop:?}")
    );
    assert_eq!(trial.steps.last(), Some(&stop));
    assert!(b.work.live == trial.live);
    assert!(trial.before.dirty.0 && trial.before.dirty.1);
    assert!(trial.before.history[1] > 0);
    trial.before.check(b, &a.editor)
}

fn with_redo<'a>(cap: &'a verity_door::Capture, path: &Path) -> R<App<'a>> {
    let mut a = issue(cap)?;
    let b = a.book.as_mut().unwrap();
    b.publish(&a.editor)?;
    b.work.doc.pages[b.page].objects[1].rect[0] += 7;
    b.publish(&a.editor)?;
    b.object_history(&mut a.editor, false)?;
    save(&mut a, path)?;
    paragraph(&mut a)?;
    Ok(a)
}

#[test]
fn prepare12_add_second_editor_snapshot_and_native_stops() -> R<()> {
    let cap = capture()?;
    for stop in [
        Native(8),
        Allocated(8),
        EditorAt(8, 1),
        Snapshot(8, 1),
        Ready(8),
    ] {
        let file = Trial::new()?;
        let mut a = with_redo(&cap, &file.path())?;
        let disk = ok(fs::read(file.path()))?;
        let (result, trial) = record(Some(stop), || a.execute(Do::Page(Add)))?;
        rollback(&a, &trial, stop, result)?;
        assert!(disk == ok(fs::read(file.path()))?);
        let (result, retry) = record(None, || a.execute(Do::Page(Add)))?;
        result?;
        assert_eq!(retry.steps, page(8));
        let b = a.book.as_ref().unwrap();
        assert_eq!(history(b)?, [trial.before.history[0] + 1, 0]);
        assert_eq!(b.work.doc.pages.len(), 9);
        check_page(b, &a.editor, 8, 2)?;
    }
    Ok(())
}

fn install(a: &mut App, group: &str) -> R<()> {
    a.book
        .as_mut()
        .unwrap()
        .install(&a.editor, table(), group.to_owned())
}

#[test]
fn prepare12_table_second_page_and_order_rollback() -> R<()> {
    let cap = capture()?;
    for stop in [
        Native(9),
        Allocated(9),
        EditorAt(9, 1),
        Snapshot(9, 1),
        Ready(9),
        SequenceWritten,
        OrderRebuilt,
    ] {
        let file = Trial::new()?;
        let mut a = with_redo(&cap, &file.path())?;
        let disk = ok(fs::read(file.path()))?;
        a.book.as_mut().unwrap().select_art(Some(1));
        let group = uid();
        let (result, trial) = record(Some(stop), || install(&mut a, &group))?;
        rollback(&a, &trial, stop, result)?;
        assert!(disk == ok(fs::read(file.path()))?);
        let (result, retry) = record(None, || install(&mut a, &group))?;
        result?;
        let expected = [
            page(8).as_slice(),
            &page(9),
            &[SequenceWritten, OrderRebuilt],
        ]
        .concat();
        assert_eq!(retry.steps, expected);
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.work.insert_parts(&group), [(0, 2), (1, 8), (2, 9)]);
        assert_eq!(history(b)?, [trial.before.history[0] + 1, 0]);
        check_page(b, &a.editor, 8, 2)?;
        check_page(b, &a.editor, 9, 8)?;
    }
    Ok(())
}

#[test]
fn prepare12_keeps_both_new_pages_private_until_ready() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let (result, trial) = record(None, || install(&mut a, &uid()))?;
    result?;
    assert_eq!(trial.counts, [8, 8]);
    Ok(())
}

#[test]
fn prepare12_table_on_sequence_sheet_selected_photo_and_fresh_blank() -> R<()> {
    let cap = capture()?;
    for source in [0, 2, 8] {
        let mut a = issue(&cap)?;
        ownership::prepare(a.book.as_mut().unwrap())?;
        if source == 8 {
            a.page_action(Add)?;
            check_page(a.book.as_ref().unwrap(), &a.editor, 8, 2)?;
        } else {
            a.visit(source)?;
        }
        let b = a.book.as_mut().unwrap();
        assert_eq!((b.page, b.visible_page()), (source, source));
        if source == 2 {
            b.select_art(Some(1));
            assert!(b.selected_id().is_some());
        }
        let before = b.selected_id();
        let prior = orders(b);
        let first = b.work.doc.pages.len();
        let h = history(b)?;
        let group = uid();
        install(&mut a, &group)?;
        let b = a.book.as_mut().unwrap();
        let second = first + 1;
        let mut expected = prior.clone();
        for order in [
            &mut expected.manual,
            &mut expected.native,
            &mut expected.display,
        ] {
            after(order, source, first);
            after(order, first, second);
        }
        assert_eq!(orders(b), expected);
        assert_eq!(history(b)?, [h[0] + 1, 0]);
        assert_eq!(
            b.work.insert_parts(&group),
            [(0, source), (1, first), (2, second)]
        );
        check_page(b, &a.editor, first, source)?;
        check_page(b, &a.editor, second, first)?;
        let slots = b.work.live.slots.clone();
        let drawn = b.work.doc.pages.clone();
        let selected = b.selected_id().ok_or("No selection after table")?;
        assert_ne!(before.as_ref(), Some(&selected));
        b.object_history(&mut a.editor, false)?;
        assert_eq!(orders(b), prior);
        assert_eq!(b.selected_id(), before);
        assert!(b.work.insert_parts(&group).is_empty());
        for &id in &slots[first..] {
            assert!(b.work.live.document.row(id).is_none());
        }
        b.object_history(&mut a.editor, true)?;
        assert_eq!(orders(b), expected);
        assert_eq!(b.work.live.slots, slots);
        assert!(b.work.doc.pages == drawn);
        assert_eq!(b.selected_id(), Some(selected));
    }
    Ok(())
}

#[test]
fn install19_typed_continuation_then_add_then_table() -> R<()> {
    let cap = capture()?;
    for stop in [None, Some(EditorAt(11, 1))] {
        let file = Trial::new()?;
        let mut a = issue(&cap)?;
        let story = linked(&mut a, &file.path())?;
        a.execute(Do::Page(Add))?;
        let b = a.book.as_ref().unwrap();
        assert_eq!(b.page, 9);
        let text = b.work.doc.stories[story].clone();
        assert_eq!(text.paragraphs[0].text, "Hello Hello Hello");
        assert_eq!(text.frames.last().unwrap().page, 8);
        let prior = history(b)?[0];
        let group = uid();
        if let Some(f) = stop {
            let (result, trial) = record(Some(f), || install(&mut a, &group))?;
            assert_eq!(
                result.unwrap_err(),
                format!("Preparation interrupted at {f:?}")
            );
            trial.before.check(a.book.as_ref().unwrap(), &a.editor)?;
        }
        install(&mut a, &group)?;
        a.enter_select();
        let inserted = vec![0, 1, 9, 10, 11, 8, 2, 3, 4, 5, 6, 7];
        let blank = vec![0, 1, 9, 8, 2, 3, 4, 5, 6, 7];
        let typed = vec![0, 1, 8, 2, 3, 4, 5, 6, 7];
        for (key, order, count) in [
            ("", &inserted, prior + 1),
            ("z", &blank, prior),
            ("z", &typed, prior - 1),
            ("y", &blank, prior),
            ("y", &inserted, prior + 1),
        ] {
            (!key.is_empty())
                .then(|| shortcut(&mut a, key))
                .transpose()?;
            let b = a.book.as_ref().unwrap();
            let state = orders(b);
            assert_eq!(&state.display, order);
            assert_eq!(&state.manual, order);
            assert_eq!(&state.native, order);
            assert!(text == b.work.doc.stories[story]);
            assert_eq!(history(b)?[0], count);
            assert_eq!(
                b.work.insert_parts(&group).len(),
                if count > prior { 3 } else { 0 }
            );
        }
    }
    Ok(())
}
