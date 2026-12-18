use super::*;
use crate::book::{ParagraphData, Room, Text};
use std::time::Instant;
type R<T> = Result<T, String>;
fn view() -> View {
    View {
        size: (640, 840),
        paper_size: (640, 840),
        scale: 100,
        offset: (0, 0),
    }
}
fn issue(n: usize, rooms: usize) -> Text {
    let paragraphs = (0..n)
        .map(|i| {
            let samples = [STORY, SECOND, THIRD, FOURTH, FIFTH];
            let text = format!(
                "Log {}. {} {}{}",
                i + 1,
                samples[i % 5],
                samples[(i / 5 + 2) % 5],
                if i % 3 == 1 {
                    " By evening, the café at the quay was full."
                } else {
                    ""
                }
            );
            let family = [0, 0, 1, 2, 0, 1, 0][i % 7];
            let style = [2, 3, 18, 23, 0, 0, if i % 4 == 0 { 24 } else { 0 }, 0, 8];
            ParagraphData {
                rules: None,
                serial: 0,
                origins: vec![],
                text: text.clone(),
                style,
                runs: vec![
                    (3, family, 0, 1, 10, 0),
                    (
                        text.len(),
                        family,
                        0,
                        if i % 13 == 0 { 2 } else { 0 },
                        10,
                        0,
                    ),
                ],
                heights: vec![],
                advance: vec![],
            }
        })
        .collect();
    let frames = (0..rooms)
        .map(|i| Room {
            id: format!("frame{i}"),
            page: i,
            rect: [48, 60, 544, 720],
            anchor: None,
        })
        .collect();
    Text {
        id: "coast".into(),
        frames,
        paragraphs,
    }
}
fn state(e: &Editor, t: &Text) -> R<Vec<u8>> {
    let mut copy = t.clone();
    e.snapshot(&mut copy)?;
    ok(serde_json::to_vec(&copy))
}
fn boundaries(e: &Editor) -> R<Vec<P>> {
    let ui = e.current()?;
    assert!(ui.layout().remainder().is_none());
    Ok(ui
        .layout()
        .rows()
        .iter()
        .filter(|r| r.slot.top.count() == 0)
        .map(|r| r.start)
        .collect())
}
fn check(e: &Editor, f: &Editor, t: &Text) -> R<()> {
    e.compare_layout(f)?;
    assert_eq!(e.page, f.page);
    assert!(state(e, t)? == state(f, t)?);
    Ok(())
}
fn paint<'a>(e: &mut Editor<'a>, f: &mut Editor<'a>, at: usize) -> R<()> {
    let mut a = vec![0xfff8e9; 640 * 840];
    let mut b = a.clone();
    for (editor, pixels) in [(e, &mut a), (f, &mut b)] {
        let old = editor.page;
        editor.page = editor.plan.frames()[at].page;
        editor.paint((view(), pixels), false, false)?;
        editor.page = old;
    }
    assert!(a == b, "pixel mismatch page {}", at + 1);
    assert!(a.iter().any(|&c| c != 0xfff8e9));
    Ok(())
}
fn apply(e: &mut Editor, step: usize, index: usize) -> R<()> {
    match step {
        0 => e.edit(Command::Text("é"))?,
        1 => e.edit(Command::Backspace)?,
        2 => e.edit(Command::Delete)?,
        3 => e.history(false)?,
        4 => e.edit(Command::Break)?,
        5 => {
            let indent = e.state()?.1.first.unwrap_or(Length::ZERO) != Length::ZERO;
            if indent {
                let at = e.selection.1.source;
                e.edit(Command::Backspace)?;
                assert_eq!(e.selection.1.source, at);
                assert_eq!(e.state()?.1.first.unwrap_or(Length::ZERO), Length::ZERO);
                e.edit(Command::Backspace)?;
                assert_eq!(e.selection.1.source.0 + 1, at.0);
            } else {
                e.edit(Command::Backspace)?;
            }
        }
        6 => e.edit(Command::Text(
            "The lighthouse stood against the fading light. ",
        ))?,
        7 => e.history(false)?,
        8 => {
            e.begin_transform(index, (1, 0), (592, 420))?;
            e.preview_resize(view(), (440, 420))?;
            e.finish_resize(true);
        }
        9 => e.history(false)?,
        10 => e.history(true)?,
        11 => e.history(false)?,
        _ => unreachable!(),
    }
    e.page = e.selection.1.page;
    Ok(())
}
fn timed(e: &mut Editor, step: usize, index: usize) -> R<(u128, usize)> {
    e.font.calls.set(0);
    let start = Instant::now();
    apply(e, step, index)?;
    // Resize preview already places the new plan once. Time only that request.
    if step != 8 {
        std::hint::black_box(e.current()?.layout().rows().len());
    }
    Ok((start.elapsed().as_micros(), e.font.calls.get()))
}
#[test]
#[ignore]
fn long_comparison() -> R<()> {
    let n = std::env::var("PARAS")
        .unwrap_or("900".into())
        .parse::<usize>()
        .unwrap();
    let rooms = n / 7 + 6;
    let (cap, ids) = fixture(rooms)?;
    let t = issue(n, rooms);
    let make = || Editor::restore_for(&cap, &t, |i| Ok(ids[i]));
    let mut hot = make()?;
    let mut full = make()?;
    full.font.cold = true;
    let original = state(&hot, &t)?;
    let before = boundaries(&hot)?;
    let used = before.len();
    let words: usize = t
        .paragraphs
        .iter()
        .map(|p| p.text.split_whitespace().count())
        .sum();
    println!(
        "fixture paragraphs={n} words={words} frames={rooms} occupied={used} lines={}",
        hot.current()?.layout().rows().len()
    );
    assert_eq!(
        used,
        hot.current()?.layout().rows().last().unwrap().slot.room + 1
    );
    check(&hot, &full, &t)?;
    for (round, index) in [1, used / 2, used - 3].into_iter().enumerate() {
        println!(
            "boundary frame={} paragraph={} byte={} indent={}",
            index + 1,
            before[index].0,
            before[index].1,
            t.paragraphs[before[index].0].style[6]
        );
        for e in [&mut hot, &mut full] {
            e.show_slot(index)?;
            assert_eq!(e.slot_index(), index);
        }
        compare_round(&mut hot, &mut full, (&t, &before), (round, index))?;
        assert!(boundaries(&hot)? == before);
        assert!(state(&hot, &t)? == original, "story or formatting changed");
    }
    println!("sweep start");
    for i in 0..used {
        paint(&mut hot, &mut full, i)?;
    }
    println!("sweep {used} page pairs identical");
    Ok(())
}
#[test]
#[ignore]
fn long_single_request() -> R<()> {
    let (cap, ids) = fixture(134)?;
    let t = issue(900, 134);
    let mut e = Editor::restore_for(&cap, &t, |i| Ok(ids[i]))?;
    let mut cold = Fonts::load()?;
    cold.cold = true;
    let baseline = state(&e, &t)?;
    let starts = boundaries(&e)?;
    for index in [1, 64, 126] {
        type_boundary(&mut e, &cold, (&t, &starts), index)?;
        assert!(state(&e, &t)? == baseline);
        assert!(boundaries(&e)? == starts);
    }
    Ok(())
}
fn fixture(n: usize) -> R<(Capture, Vec<Identity>)> {
    use verity_document::{Change, Own, PageSize, ProjectStart};
    use verity_record::{ActorKind, AppendOutcome, GroupEdit, RecordSession};
    let doc = crate::capture()?.publication_base();
    let get = |id| doc.row(id).unwrap().own.clone();
    let Own::Project(project) = get(Identity::PROJECT) else {
        unreachable!()
    };
    let Own::Docket(docket) = get(Identity::STARTING_DOCKET) else {
        unreachable!()
    };
    let Own::Style(style) = get(Identity::BASE_STYLE) else {
        unreachable!()
    };
    let path = std::env::temp_dir().join(format!(
        "verity-long-{}-{}.verity",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    ok(verity_record::create_new(
        &path,
        [37; 32],
        ActorKind::Person,
        "Test",
        None,
        ProjectStart {
            project,
            docket,
            style,
        },
    ))?;
    let mut session = ok(RecordSession::open(&path))?;
    let size = PageSize {
        width: len(640)?,
        height: len(840)?,
    };
    let commands = (0..n)
        .map(|i| Change::AddPage(Identity::STARTING_DOCKET, i, size))
        .collect();
    let result = ok(session.append_group(GroupEdit {
        expected: session.head().unwrap(),
        actor: 1,
        time: None,
        commands,
        worked_from: vec![],
    }))?;
    assert!(
        matches!(result, AppendOutcome::Accepted { .. }),
        "{result:?}"
    );
    let ids = session.document().pages().collect::<Vec<_>>();
    drop(session);
    let cap = ok(Capture::open(&path))?.with_page_links();
    assert_eq!(cap.publication_base().pages().collect::<Vec<_>>(), ids);
    ok(std::fs::remove_file(path))?;
    Ok((cap, ids))
}
fn compare_round<'a>(
    hot: &mut Editor<'a>,
    full: &mut Editor<'a>,
    (t, before): (&Text, &[P]),
    (round, index): (usize, usize),
) -> R<()> {
    let used = before.len();
    let labels = [
        "type",
        "backspace",
        "delete",
        "undo_delete",
        "split",
        "join",
        "insert",
        "undo_insert",
        "resize",
        "undo_size",
        "redo_size",
        "restore_size",
    ];
    for (step, label) in labels.iter().enumerate() {
        let prefix: Vec<_> = if step == 8 {
            hot.current()?
                .layout()
                .rows()
                .iter()
                .take_while(|r| r.slot.room < index)
                .map(|r| r.run.clone())
                .collect()
        } else {
            vec![]
        };
        let (a, b) = if (round + step) % 2 == 0 {
            (timed(hot, step, index)?, timed(full, step, index)?)
        } else {
            let b = timed(full, step, index)?;
            (timed(hot, step, index)?, b)
        };
        check(hot, full, t)?;
        let now = boundaries(hot)?;
        let moved =
            now.iter().zip(before).filter(|(x, y)| x != y).count() + now.len().abs_diff(used);
        println!(
            "measure,{index},{label},{},{},{},{},{moved}",
            a.0, b.0, a.1, b.1
        );
        if step == 8 {
            assert!(moved > 0);
            let ui = hot.current()?;
            let rows = ui.layout().rows();
            assert!(
                prefix
                    .iter()
                    .zip(rows)
                    .all(|(run, r)| std::sync::Arc::ptr_eq(run, &r.run))
            );
            assert!(a.1 <= rows.len() - prefix.len());
            assert_eq!(b.1, rows.len());
            println!(
                "page {} preserved {} earlier lines",
                index + 1,
                prefix.len()
            );
        }
        if step == 8 && round == 0 {
            sweep(hot, full, now.len())?;
        }
        paint(hot, full, index)?;
        paint(hot, full, index + 1)?;
        if step == 5 && t.paragraphs[before[index].0].style[6] > 0 {
            println!("indent removed and paragraphs joined on page {}", index + 1);
        }
    }
    Ok(())
}
fn sweep<'a>(hot: &mut Editor<'a>, full: &mut Editor<'a>, n: usize) -> R<()> {
    for page in 0..n {
        paint(hot, full, page)?;
    }
    println!("narrowed sweep {} page pairs identical", n);
    Ok(())
}
fn type_boundary(
    e: &mut Editor<'_>,
    cold: &Fonts,
    (t, starts): (&Text, &[P]),
    index: usize,
) -> R<()> {
    let phrase = "Café by the sea, ";
    let P(i, byte) = starts[index];
    let mut expected = t.paragraphs[i].text.clone();
    let mut at = byte;
    let mut shifted = false;
    for (k, ch) in phrase.chars().chain(phrase.chars().rev()).enumerate() {
        let typing = k < phrase.chars().count();
        let next = if typing {
            at + ch.len_utf8()
        } else {
            at - ch.len_utf8()
        };
        let (from, to, replacement) = if typing {
            expected.insert(at, ch);
            (at, at, ch.to_string())
        } else {
            assert_eq!(expected.remove(next), ch);
            (next, at, String::new())
        };
        let trial = ok(e.story.preview(
            &e.story.stamp(),
            [Action::Replace(P(i, from), P(i, to), &replacement)],
        ))?;
        let measure = |font: &Fonts| {
            font.calls.set(0);
            let start = Instant::now();
            let layout = e.story.trial_place(&trial, &e.plan, font).unwrap();
            (start.elapsed().as_micros(), font.calls.get(), layout)
        };
        let (a, b) = if k % 2 == 0 {
            (measure(&e.font), measure(cold))
        } else {
            let b = measure(cold);
            (measure(&e.font), b)
        };
        assert!(a.2.rows() == b.2.rows());
        assert!(a.2.remainder().is_none() && b.2.remainder().is_none());
        let moved =
            a.2.rows()
                .iter()
                .filter(|r| r.slot.top.count() == 0)
                .zip(starts)
                .filter(|(r, p)| r.start != **p)
                .count();
        shifted |= moved > 0;
        println!(
            "single,{index},{},{},{},{},{},{moved}",
            if typing { "type" } else { "erase" },
            a.0,
            b.0,
            a.1,
            b.1
        );
        drop((a, b));
        assert!(ok(e.story.accept(trial))?);
        let read = ok(e.story.read(&e.story.stamp()))?;
        assert_eq!(ok(read.paragraph(i))?.text(), expected);
        at = next;
    }
    println!("frame {} boundary moved={shifted}", index + 1);
    assert_eq!(at, byte);
    Ok(())
}
