use super::*;
use crate::{View, capture};
#[test]
fn drag_replace_history() -> Result<(), String> {
    let cap = capture()?;
    let mut e = sample(&cap)?;
    let original = e.image()?;
    e.history(false)?;
    assert_eq!(original, e.image()?);
    assert!(!e.point((0, 0), false)?);
    let hit = |word: &str, extra: usize| -> Result<(u32, u32), String> {
        let ui = e.current()?;
        let at = ok(ui
            .layout()
            .carets(P(1, STORY.find(word).ok_or("word")? + extra)))?
        .last()
        .copied()
        .ok_or("caret")?;
        Ok((at.point.x.count() as u32, at.point.y.count() as u32 - 6))
    };
    let a = hit("a light", 0)?;
    let b = hit("water.", 5)?;
    assert!(e.point(a, false)?);
    assert!(e.point(b, true)?);
    assert_eq!(
        ok(e.current()?.fragments())?,
        [["a light move across the water"]]
    );
    let before = e.image()?;
    e.edit(Command::Text("a lantern drift toward the pier"))?;
    let after = e.image()?;
    assert_ne!(after, before);
    e.history(false)?;
    assert_eq!(e.image()?, before);
    e.history(true)?;
    assert_eq!(e.image()?, after);
    e.history(false)?;
    e.edit(Command::Text("a boat"))?;
    let branch = e.image()?;
    e.history(true)?;
    assert_eq!(e.image()?, branch);
    Ok(())
}
#[test]
fn refusal_is_atomic() -> Result<(), String> {
    let cap = capture()?;
    let mut e = sample(&cap)?;
    e.key(Key::Next, true)?;
    let before = e.image()?;
    assert!(
        e.edit(Command::Text(&"x".repeat(1000)))
            .unwrap_err()
            .contains("Overset")
    );
    assert!(e.edit(Command::Text("猫")).is_err());
    assert_eq!(before, e.image()?);
    assert_eq!(ok(e.current()?.fragments())?, [["T"]]);
    assert!(e.undo.is_empty());
    Ok(())
}
#[test]
fn keys_and_boundaries() -> Result<(), String> {
    let cap = capture()?;
    let mut e = sample(&cap)?;
    e.edit(Command::Backspace)?;
    assert!(e.undo.is_empty());
    e.key(Key::End, false)?;
    e.key(Key::Home, true)?;
    assert_eq!(ok(e.current()?.fragments())?, [[TITLE]]);
    e.edit(Command::Text("Ferry"))?;
    assert_eq!(e.selection.1.source, P(0, 5));
    e.edit(Command::Backspace)?;
    e.key(Key::Home, false)?;
    e.edit(Command::Delete)?;
    e.key(Key::End, true)?;
    assert_eq!(ok(e.current()?.fragments())?, [["err"]]);
    Ok(())
}
#[test]
fn surface_and_pointer_agree() -> Result<(), String> {
    let cap = capture()?;
    let e = sample(&cap)?;
    let mut view = View::fit((940, 540));
    assert!(e.paint((view, &mut [0; 2]), true, false).is_err());
    let mut out = vec![0; 940 * 540];
    for _ in 0..8 {
        e.paint((view, &mut out), true, true)?;
        let page_x = e.selection.0.point.x.count();
        let (x, y) = view.screen(page_x, 90);
        assert_eq!(view.pixel((x, y)), Some((page_x as u32, 90)));
        assert_eq!(out[y as usize * 940 + x as usize], 0x0039b8);
        assert!(
            out.iter()
                .any(|&c| c != 0xffffff && c > 0x303030 && c < 0xb00000)
        );
        view.zoom((x, y), true);
    }
    Ok(())
}
#[test]
fn words_and_paragraphs() -> Result<(), String> {
    let cap = capture()?;
    let mut e = sample(&cap)?;
    for x in [48, 51, 55, 60] {
        assert!(e.click((x, 175), false, 2)?);
        assert_eq!(ok(e.current()?.fragments())?, [["By"]]);
    }
    e.key(Key::Previous, false)?;
    assert_eq!(e.selection.1.source, P(1, 0));
    e.click((51, 175), false, 3)?;
    assert_eq!(ok(e.current()?.fragments())?, [[STORY]]);
    e.key(Key::Next, false)?;
    assert_eq!(e.selection.1.source, P(1, STORY.len()));
    assert!(e.collapsed());
    e.click((60, 70), false, 3)?;
    assert_eq!(ok(e.current()?.fragments())?, [[TITLE]]);
    Ok(())
}
#[test]
fn column_drag_both_directions() -> Result<(), String> {
    let cap = capture()?;
    let mut e = sample(&cap)?;
    let (a, b) = ((51, 175), (460, 180));
    assert!(e.point(a, false)?);
    assert!(e.point(e.drag_target((390, 200)), true)?);
    assert!(e.point(b, true)?);
    let forward = e.image()?;
    let (first, last) = e.selection;
    assert!(last.source.0 > first.source.0);
    assert!(e.point(b, false)?);
    assert!(e.point(a, true)?);
    assert_eq!(e.selection, (last, first));
    assert_eq!(forward, e.image()?);
    Ok(())
}
#[test]
fn focus_and_blink() -> Result<(), String> {
    let cap = capture()?;
    let mut e = sample(&cap)?;
    let v = View::fit((816, 560));
    let mut out = vec![0; 816 * 560];
    e.paint((v, &mut out), true, true)?;
    assert!(out.contains(&0x0039b8));
    e.paint((v, &mut out), false, false)?;
    assert!(!out.contains(&0x0039b8));
    e.key(Key::Next, true)?;
    assert!(!e.collapsed());
    for (active, color) in [(true, 0x88baff), (false, 0xcdd3dc)] {
        e.paint((v, &mut out), active, true)?;
        assert!(out.contains(&color));
        assert!(!out.contains(&0x0039b8));
    }
    Ok(())
}
#[test]
fn zoom_pin_round_trip() {
    for p in [(0, 0), (815, 559), (259, 151), (100, 79)] {
        let mut v = View::fit((816, 560));
        let target = v.pixel(p);
        for up in (0..102).map(|i| i < 51) {
            v.zoom(p, up);
            assert_eq!(v.pixel(p), target);
        }
    }
}
#[test]
fn input_to_buffer() -> Result<(), String> {
    let cap = capture()?;
    let mut e = sample(&cap)?;
    let mut samples = Vec::new();
    let view = View::fit((1024, 600));
    let mut out = vec![0; 1024 * 600];
    for _ in 0..32 {
        let t = std::time::Instant::now();
        e.edit(Command::Text("X"))?;
        e.paint((view, &mut out), true, true)?;
        std::hint::black_box(&out);
        samples.push(t.elapsed());
        e.history(false)?;
    }
    samples.sort();
    println!(
        "32 edits to CPU buffer, median {:?}, p95 {:?}",
        samples[16], samples[30]
    );
    Ok(())
}
#[test]
fn live_carets_follow_shaped_positions() -> Result<(), String> {
    let cap = capture()?;
    let e = sample(&cap)?;
    let ui = e.current()?;
    let mut checked = 0;
    for line in ui.layout().page_lines(e.page) {
        let l = ok(line)?;
        for stop in &l.row.run.stops {
            let pos = P(l.first.source.0, stop.byte);
            let x = l.first.point.x.count() + stop.advance.result().count();
            let y = l.first.point.y.count() - 5;
            let hits = ok(ui.targets(&e.camera, e.page, (x as u32, y as u32)))?;
            let hit = hits.first().and_then(|h| h.caret).ok_or("no target")?;
            assert_eq!(hit.source, pos);
            assert_eq!(hit.line, l.first.line);
            checked += 1;
        }
    }
    assert!(checked > 400);
    Ok(())
}
#[test]
fn fixed_column_starts_across_edits() -> Result<(), String> {
    let cap = capture()?;
    let mut e = sample(&cap)?;
    check(&e)?;
    assert!(e.point((48, 170), false)?);
    e.edit(Command::Text("Wide "))?;
    check(&e)?;
    e.history(false)?;
    check(&e)?;
    e.history(true)?;
    check(&e)
}
fn check(e: &Editor<'_>) -> Result<(), String> {
    let ui = e.current()?;
    let mut seen = [false; 2];
    for row in ui.layout().page_lines(e.page) {
        let row = ok(row)?;
        let x = row.first.point.x.count();
        match row.first.frame.get() {
            1 => assert!((x + row.last.point.x.count() - 816).abs() <= 1),
            2 => {
                seen[0] = true;
                assert_eq!(x, 48)
            }
            3 => {
                seen[1] = true;
                assert_eq!(x, 432)
            }
            _ => return Err("unexpected column".into()),
        }
    }
    assert_eq!(seen, [true, true]);
    Ok(())
}
