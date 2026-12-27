//! Replay gestures through the trial and a separately saved ordinary issue.
use super::*;
use crate::editor::history::Location;
use durable::{advance, append, reopen, write_trial};
use native::combined::resume;
use verity_document::{Contraction, Document};

type Snapshot = (Document, magazine::Parts);
type Selection = (String, [Location; 2]);

#[derive(Clone, Copy, Debug)]
enum Gesture {
    Write(usize, &'static str),
    MovePhoto,
}

struct Recorded {
    gesture: Gesture,
    before: Selection,
    after: Selection,
}

fn base(doc: &Document, story: &Selection) -> u64 {
    doc.snapshot()
        .rows
        .into_iter()
        .find_map(|row| match row.own {
            Own::Story(s) if s.key == story.0 => Some(row.id.value()),
            _ => None,
        })
        .expect("Missing test story")
}

fn selection(b: &Book, e: &Editor) -> Selection {
    (b.work.doc.stories[b.active].id.clone(), e.locations())
}

fn set_focus<'a>(b: &mut Book<'a>, e: &mut Editor<'a>, at: &Selection) -> R<()> {
    let i = b.work.destination(&at.0).ok_or("Missing test story")?;
    let page = b.work.doc.stories[i].frames[0].page;
    b.focus(e, page, i)?;
    e.resume(at.1)?;
    b.follow(e)
}

fn apply<'a>(b: &mut Book<'a>, e: &mut Editor<'a>, gesture: Gesture) -> R<Recorded> {
    let before = match gesture {
        Gesture::Write(page, words) => {
            let i = b
                .work
                .doc
                .stories
                .iter()
                .position(|t| {
                    t.frames.len() >= 2
                        && t.frames[0].page == page
                        && t.frames[0].rect == [40, 60, 48, 28]
                })
                .ok_or("Missing linked story")?;
            b.focus(e, page, i)?;
            b.prepare_flow(e)?;
            e.select_all()?;
            let from = selection(b, e);
            e.paste(words)?;
            from
        }
        Gesture::MovePhoto => {
            b.work.doc.pages[8].objects[0].rect[0] += 12;
            selection(b, e)
        }
    };
    b.publish(e)?;
    b.follow(e)?;
    Ok(Recorded {
        gesture,
        before,
        after: selection(b, e),
    })
}

fn start(cap: &Capture, path: &Path) -> R<Recorded> {
    let (mut b, mut e, _) = archive::example_with_photo(cap, 8)?;
    b.prepare_flow(&mut e)?;
    e.place_test_caret(0, 23)?;
    e.edit(Command::Text(" Hello"))?;
    b.publish(&e)?;
    b.follow(&mut e)?;
    // The second story starts in a different docket with its own policy.
    add_story_on(&mut b, &mut e, (2, 3))?;
    update_policy(&mut b, |p| p.contraction = Contraction::Remove)?;
    b.prepare_flow(&mut e)?;
    e.place_test_caret(0, 11)?;
    e.edit(Command::Text(" Hello Hello"))
        .map_err(|s| format!("Second growth: {s}"))?;
    b.publish(&e)?;
    b.follow(&mut e)?;
    assert_eq!(
        b.work.paging.order,
        [0, 1, 8, 9, 10, 2, 3, 11, 12, 4, 5, 6, 7]
    );
    let first = apply(&mut b, &mut e, Gesture::Write(0, "Hello Hello Hello Hello"))?;
    write_trial(&mut b, &e, path).map_err(|s| format!("Initial save: {s}"))?;
    Ok(first)
}

fn extend(cap: &Capture, path: &Path, gesture: Gesture) -> R<Recorded> {
    let prior = ok(fs::read(path))?;
    let (mut trial, mut editor) = resume(cap, &prior)?;
    apply(&mut trial, &mut editor, gesture)?;
    let (doc, parts) = trial
        .next_trial(&editor, &prior)
        .map_err(|s| format!("{gesture:?} append: {s}"))?;
    append(path, &prior, &doc, parts)?;
    let live = path.with_extension("live.v11");
    let (mut b, mut e) = Book::load(cap, Some(live.clone()))?;
    let record = apply(&mut b, &mut e, gesture)?;
    saved(&mut b, &e, &live)?;
    Ok(record)
}

fn compare(cap: &Capture, path: &Path, absent: &[usize]) -> R<Snapshot> {
    let live = path.with_extension("live.v11");
    let (ordinary, editor) = Book::load(cap, Some(live.clone()))?;
    let (mut full, restored) = resume(cap, &ok(fs::read(path))?)?;
    let (doc, expected) = ok(magazine::read(&ok(fs::read(live))?))?;
    assert_eq!(full.work.live.document, doc);
    assert_eq!(ordinary.work.paging.order.len(), 13);
    assert_eq!(full.work.paging.order, ordinary.work.paging.order);
    assert_eq!(full.work.live.slots, ordinary.work.live.slots);
    assert_eq!(selection(&full, &restored), selection(&ordinary, &editor));
    let actual = full.magazine_parts(&restored)?;
    assert_eq!(actual.len(), expected.len());
    for (key, data) in expected {
        assert!(
            actual.get(&key) == Some(&data),
            "Changed native record {key}"
        );
    }
    let (b, e) = reopen(cap, path)?;
    let order: Vec<_> = ordinary
        .work
        .paging
        .order
        .iter()
        .copied()
        .filter(|i| !absent.contains(i))
        .collect();
    assert_eq!(b.work.paging.order, order);
    assert_eq!(b.work.live.slots, full.work.live.slots);
    assert_eq!(selection(&b, &e), selection(&ordinary, &editor));
    assert!(b.inline_at(&b.work.doc.stories[26], (0, 13)) == Some(threads::Dest(32, None)));
    let first = b
        .work
        .doc
        .stories
        .iter()
        .position(|s| s.frames[0].rect == [40, 60, 48, 28] && s.frames[0].page == 0)
        .unwrap();
    assert!(b.field_dest(&b.work.doc.stories[11]) == Some(threads::Dest(first, Some(0))));
    assert!(b.work.doc.pages[8] == ordinary.work.doc.pages[8]);
    let photo = b.work.doc.pages[8].objects[0]
        .asset
        .as_ref()
        .ok_or("Missing photo")?;
    assert!(b.pictures.images.contains_key(photo));
    let snapshot = ok(magazine::read(&ok(fs::read(path))?))?;
    assert_eq!(b.work.live.document, snapshot.0);
    Ok(snapshot)
}

fn walk(cap: &Capture, path: &Path, step: &Recorded, next: Option<&Selection>) -> R<()> {
    let redo = next.is_some();
    advance(cap, path, redo).map_err(|s| format!("{:?} redo={redo}: {s}", step.gesture))?;
    let live = path.with_extension("live.v11");
    let (mut b, mut e) = Book::load(cap, Some(live.clone()))?;
    match step.gesture {
        Gesture::MovePhoto => {
            b.object_history(&mut e, redo)?;
            set_focus(&mut b, &mut e, next.unwrap_or(&step.before))?;
        }
        Gesture::Write(..) => {
            if !redo && b.work.doc.stories[b.active].id != step.after.0 {
                set_focus(&mut b, &mut e, &step.after)?;
            }
            b.story_history(&mut e, redo)?;
            b.publish(&e)?;
            b.follow(&mut e)?;
            if let Some(target) = next
                && target.0 != step.before.0
            {
                set_focus(&mut b, &mut e, target)?;
            }
        }
    }
    assert_eq!(selection(&b, &e), *next.unwrap_or(&step.before));
    saved(&mut b, &e, &live)?;
    Ok(())
}

#[test]
fn stories_reopen_every_intervening_step() -> R<()> {
    use Gesture::*;
    let cap = capture()?;
    let path = transform_dir()?.join("stories.v11");
    let mut steps = vec![start(&cap, &path)?];
    let missing: &[&[usize]] = &[
        &[],
        &[10],
        &[10],
        &[10],
        &[10, 12],
        &[10, 12],
        &[9, 10, 12],
        &[9, 10, 11, 12],
    ];
    compare(&cap, &path, missing[1])?;
    for gesture in [
        Write(0, "Hullo Hello Hello Hello"),
        MovePhoto,
        Write(2, "Hello Hello Hello"),
        Write(2, "Hello Hello Hullo"),
        Write(0, "Hello Hello"),
        Write(2, "Hello Hello"),
    ] {
        steps.push(extend(&cap, &path, gesture)?);
        compare(&cap, &path, missing[steps.len()])?;
    }
    let mut states = vec![compare(&cap, &path, missing[steps.len()])?];
    for (index, step) in steps.iter().enumerate().rev() {
        walk(&cap, &path, step, None)?;
        states.push(compare(&cap, &path, missing[index])?);
    }
    states.pop();
    for (index, step) in steps.iter().enumerate() {
        let target = steps.get(index + 1).map_or(&step.after, |s| &s.before);
        walk(&cap, &path, step, Some(target))?;
        assert!(Some(compare(&cap, &path, missing[index + 1])?) == states.pop());
    }
    Ok(())
}

#[test]
fn stories_branch_preserves_the_other_story_and_artwork_redo() -> R<()> {
    use Gesture::*;
    let cap = capture()?;
    let path = transform_dir()?.join("independent.v11");
    let first = start(&cap, &path)?;
    let second = extend(&cap, &path, Write(2, "Hello Hello Hello"))?;
    let photo = extend(&cap, &path, MovePhoto)?;
    walk(&cap, &path, &photo, None)?;
    walk(&cap, &path, &second, None)?;
    let before = compare(&cap, &path, &[10])?;
    let changed = extend(&cap, &path, Write(0, "Hello Hello"))?;
    let tip = compare(&cap, &path, &[9, 10])?;
    let (mut b, mut e) = resume(&cap, &ok(fs::read(&path))?)?;
    let owner = base(&b.work.live.document, &second.before);
    for key in [format!("step/{owner}/1/0"), "art/1/0".into()] {
        assert!(before.1.contains_key(&key) && tip.1.get(&key) == before.1.get(&key));
    }
    // Those independent native steps still work in a separate copy.
    set_focus(&mut b, &mut e, &second.before)?;
    b.story_history(&mut e, true)?;
    b.publish(&e)?;
    assert_eq!(selection(&b, &e), second.after);
    let x = b.work.doc.pages[8].objects[0].rect[0];
    let active = selection(&b, &e);
    for redo in [true, false, true] {
        b.object_history(&mut e, redo)?;
        assert_eq!(
            b.work.doc.pages[8].objects[0].rect[0],
            x + if redo { 12 } else { 0 }
        );
        assert_eq!(b.visible_page(), 8);
        assert_eq!(selection(&b, &e), active);
        assert_eq!(b.selected_id(), None);
    }
    drop((b, e));
    assert!(advance(&cap, &path, true).is_err());
    walk(&cap, &path, &changed, None)?;
    let middle = compare(&cap, &path, &[10])?;
    walk(&cap, &path, &first, None)?;
    compare(&cap, &path, &[])?;
    walk(&cap, &path, &first, Some(&changed.before))?;
    assert!(compare(&cap, &path, &[10])? == middle);
    walk(&cap, &path, &changed, Some(&changed.after))?;
    assert!(compare(&cap, &path, &[9, 10])? == tip);
    Ok(())
}

#[test]
fn stories_refuse_crossed_records_and_unrecorded_changes() -> R<()> {
    use Gesture::*;
    let cap = capture()?;
    let dir = transform_dir()?;
    let path = dir.join("mixed.v11");
    let first = start(&cap, &path)?;
    let second = extend(&cap, &path, Write(2, "Hello Hello Hello"))?;
    let photo = extend(&cap, &path, MovePhoto)?;
    walk(&cap, &path, &photo, None)?;
    let (doc, parts) = compare(&cap, &path, &[10, 12])?;
    let original = ok(fs::read(&path))?;
    let (mut b, mut e) = resume(&cap, &original)?;
    let key = |s: &Selection| format!("step/{}/0/0", base(&doc, s));
    let a = key(&first.before);
    let other = key(&second.before);
    let mut crossed = parts.clone();
    crossed.insert(a.clone(), parts[&other].clone());
    crossed.insert(other, parts[&a].clone());
    let mut incomplete = parts.clone();
    incomplete.remove("art/1/0").ok_or("Missing picture Redo")?;
    let damaged = dir.join("damaged.v11");
    for redo in [false, true] {
        durable::refuse(&cap, &damaged, &doc, (crossed.clone(), redo))?;
        durable::refuse(&cap, &damaged, &doc, (incomplete.clone(), redo))?;
    }
    // Neither a batch of two story changes nor an edit on an archived
    // page can be submitted as one intervening step.
    apply(&mut b, &mut e, Write(2, "Hullo Hello Hello"))?;
    apply(&mut b, &mut e, Write(0, "Hello Hello"))?;
    assert!(b.next_trial(&e, &original).is_err());
    let (mut b, e) = resume(&cap, &original)?;
    place_photo(&mut b, 10)?;
    b.publish(&e)?;
    assert!(b.next_trial(&e, &original).is_err());
    assert_eq!(ok(fs::read(&path))?, original);
    walk(&cap, &path, &photo, Some(&photo.after))?;
    compare(&cap, &path, &[10, 12])?;
    Ok(())
}
