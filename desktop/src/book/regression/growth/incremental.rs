//! Compare automatic publication gestures with the same editor forced cold.
use super::*;

fn linked(cap: &Capture, cold: bool, keep: bool) -> R<(Book<'_>, Editor<'_>)> {
    fixture_with_break(cap, cold, keep, false)
}

fn fixture_with_break(
    cap: &Capture,
    cold: bool,
    keep: bool,
    hard: bool,
) -> R<(Book<'_>, Editor<'_>)> {
    let (mut b, mut e) = Book::load(cap, None)?;
    let mut t = overflow::frame(0, [30, 30, 160, 170], "Small river", 14);
    t.paragraphs.resize(26, t.paragraphs[0].clone());
    if hard {
        t.paragraphs.truncate(10);
        t.paragraphs[3].rules = Some([2, 0, 0, 1, 1]);
    }
    if keep {
        for i in [6, 7] {
            t.paragraphs[i].rules = Some([0, 1, 0, 1, 1]);
        }
    }
    for (page, x) in [(0, 220), (1, 30), (1, 220)] {
        t.frames.push(Room {
            id: uid(),
            page,
            rect: [x, 30, 160, 170],
            anchor: None,
        });
    }
    let item = b.work.live.editor(cap, &t)?;
    b.work.doc.stories.push(t);
    b.editors.push(Some(item));
    b.focus(&mut e, 0, b.editors.len() - 1)?;
    b.publish(&e)?;
    automatic(&mut b)?;
    e.font.cold = cold;
    Ok((b, e))
}

#[test]
fn automatic_local_and_cascading_work() -> R<()> {
    let cap = capture()?;
    let mut hot = linked(&cap, false, false)?;
    let mut full = linked(&cap, true, false)?;
    let mut local = 0;
    for (label, text) in [
        ("local", "é"),
        (
            "cascade",
            "Over the old stone bridge and down to the river ",
        ),
        ("growth", &"water ".repeat(55)),
    ] {
        for (b, e) in [&mut hot, &mut full] {
            b.prepare_flow(e)?;
            assert!(e.flow.is_some());
            e.place_test_caret(3, 0)?;
            e.font.calls.set(0);
            e.edit(Command::Text(text))?;
            b.publish(e)?;
        }
        let n = hot.1.font.calls.get();
        let m = full.1.font.calls.get();
        println!("Automatic {label}: {n} incremental line calls, {m} cold");
        assert!(n > 0 && n < m);
        if label == "local" {
            assert_eq!(n, 1);
            local = n;
        } else {
            assert!(n > local);
        }
        if label == "growth" {
            assert!(n < m / 2, "Earlier frames were remeasured on growth");
        }
        hot.1.compare_layout(&full.1)?;
        hot.1.compare_frames(&full.1)?;
        assert_eq!(hot.0.work.paging.order, full.0.work.paging.order);
        let current = &hot.0.work.doc.stories[hot.0.active];
        let restored = hot.0.work.live.editor(&cap, current)?;
        hot.1.compare_frames(&restored)?;
    }
    assert!(hot.0.work.doc.stories[hot.0.active].frames.len() > 4);
    Ok(())
}

#[test]
fn automatic_keep_resize_and_cancel_match_fresh() -> R<()> {
    let cap = capture()?;
    let mut hot = linked(&cap, false, true)?;
    let mut full = linked(&cap, true, true)?;
    for accept in [false, true] {
        for (b, e) in [&mut hot, &mut full] {
            b.prepare_flow(e)?;
            e.place_test_caret(2, 0)?;
            e.try_frame_height(accept)?;
            b.publish(e)?;
        }
        hot.1.compare_layout(&full.1)?;
        hot.1.compare_frames(&full.1)?;
        for (b, e) in [&mut hot, &mut full] {
            b.prepare_flow(e)?;
            e.edit(Command::Text("Near the river "))?;
            b.publish(e)?;
        }
        hot.1.compare_layout(&full.1)?;
        hot.1.compare_frames(&full.1)?;
        hot.1.compare_frames(
            &hot.0
                .work
                .live
                .editor(&cap, &hot.0.work.doc.stories[hot.0.active])?,
        )?;
    }
    Ok(())
}

#[test]
fn automatic_page_break_skips_the_second_frame_on_the_first_page() -> R<()> {
    let cap = capture()?;
    let mut hot = fixture_with_break(&cap, false, false, true)?;
    let mut full = fixture_with_break(&cap, true, false, true)?;
    for (b, e) in [&mut hot, &mut full] {
        b.prepare_flow(e)?;
        e.show_slot(2)?;
        e.place_test_caret(3, 0)?;
        assert_eq!(e.slot_index(), 2);
        e.edit(Command::Text("Earlier "))?;
        b.publish(e)?;
        assert_eq!(e.slot_index(), 2);
    }
    hot.1.compare_frames(&full.1)?;
    hot.1.compare_layout(&full.1)?;
    Ok(())
}
