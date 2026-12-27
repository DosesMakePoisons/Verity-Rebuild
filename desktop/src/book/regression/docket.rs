//! Native editor, native renderer, persisted artwork history. No browser.
mod history;
mod save_guard;
mod series;
use super::*;
use verity_studio::code::bindings::Draft;

fn panel(a: &mut App, x: i64, y: i64) -> R<()> {
    studio_press(
        a,
        i64::from(a.view.size.0) - 346 + x,
        i64::from(bar::MAGAZINE_HEIGHT) + y,
    )
}
fn row(a: &mut App, i: i64, x: i64) -> R<()> {
    panel(a, x, 116 + i * 43)
}
fn replace(a: &mut App, i: i64, s: &str) -> R<()> {
    row(a, i, 130)?;
    type_in(a, s)?;
    key(a, N::Enter)
}
fn source(a: &App) -> R<String> {
    a.book.as_ref().unwrap().docket_source()
}
fn result(a: &App, name: &str) -> R<String> {
    let d =
        Draft::read(&source(a)?, verity_document::IdentityCounter::START).map_err(|e| e.reason)?;
    let id = d.id(name).ok_or("missing name")?;
    Ok(d.trial().get(id).ok_or("missing result")?.amount.spelling())
}
fn start(a: &mut App) -> R<()> {
    key(a, N::F6)?;
    pick(a, 230, 300, false)?;
    assert_eq!(a.book.as_ref().unwrap().single_art(), Some(1));
    assert_eq!(page_art(a).rect, [44, 231, 552, 248]);
    Ok(())
}
fn drag(a: &mut App) -> R<()> {
    let (x, y) = a.view.screen(230, 300);
    move_pointer(a, (x, y))?;
    hold(a, true)?;
    for dx in 1..=13 {
        move_pointer(a, (x + dx, y))?
    }
    Ok(())
}

#[test]
fn live_drag_and_entry_use_one_history_and_the_same_object() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let dir = transform_dir()?;
    start(&mut a)?;
    let other = a.book.as_ref().unwrap().work.doc.pages[2].objects[0].clone();
    let before = caption(&a).rect;
    let initial = full_page(&a, 2)?;
    drag(&mut a)?;
    let x = result(&a, "@left")?;
    assert_ne!(x, "44");
    assert_eq!(page_art(&a).rect[0], 44);
    let pixels = workspace_pixels(&a)?;
    assert!(pixels.contains(&0xe5f3ed) && pixels.contains(&0x657776));
    a.preview_screen(&dir.join("drag.png"))?;
    hold(&mut a, false)?;
    assert_eq!(page_art(&a).rect[0].to_string(), x);
    assert_eq!(caption(&a).rect[0] - before[0], page_art(&a).rect[0] - 44);
    assert!(!workspace_pixels(&a)?.contains(&0x657776));
    row(&mut a, 2, 112)?;
    type_in(&mut a, "510")?;
    assert_eq!(result(&a, "@width")?, "510");
    assert_eq!(page_art(&a).rect[2], 552);
    assert!(workspace_pixels(&a)?.contains(&0x0b987b));
    a.preview_screen(&dir.join("entry.png"))?;
    key(&mut a, N::Enter)?;
    assert_eq!(page_art(&a).rect[2], 510);
    assert!(initial != full_page(&a, 2)?);
    shortcut(&mut a, "z")?;
    assert_eq!(result(&a, "@width")?, "552");
    assert_eq!(result(&a, "@left")?, x);
    shortcut(&mut a, "z")?;
    assert_eq!(page_art(&a).rect, [44, 231, 552, 248]);
    assert_eq!(caption(&a).rect, before);
    assert!(initial == full_page(&a, 2)?);
    shortcut(&mut a, "y")?;
    shortcut(&mut a, "y")?;
    assert_eq!(result(&a, "@width")?, "510");
    assert!(other == a.book.as_ref().unwrap().work.doc.pages[2].objects[0]);
    Ok(())
}
#[test]
fn reject_stale_invalid_inexact_and_no_op_without_writing() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    start(&mut a)?;
    let path = transform_dir()?.join("reject.v11");
    a.book.as_mut().unwrap().write(&a.editor, &path)?;
    let old = ok(fs::read(&path))?;
    for (i, value) in [
        (2, "-"),
        (3, "0"),
        (2, "999"),
        (1, "12.34"),
        (4, "-12.01"),
        (0, "99"),
    ] {
        row(&mut a, i, 120)?;
        type_in(&mut a, value)?;
        assert!(key(&mut a, N::Enter).is_err(), "{value}");
        assert!(shortcut(&mut a, "s").is_err());
        assert!(a.book.as_mut().unwrap().close(&a.editor).is_err());
        key(&mut a, N::Escape)?;
    }
    key(&mut a, N::F7)?;
    type_in(&mut a, "50")?;
    a.book.as_mut().unwrap().select_art(Some(0));
    assert!(key(&mut a, N::Enter).is_err());
    key(&mut a, N::Escape)?;
    a.book.as_mut().unwrap().select_art(Some(1));
    replace(&mut a, 0, "44")?;
    let b = a.book.as_mut().unwrap();
    assert!(!b.work.art.available(false) && !b.changes.dirty);
    assert!(old == ok(fs::read(&path))?);
    Ok(())
}
#[test]
fn calculations_and_visual_controls_stay_in_scope() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    start(&mut a)?;
    panel(&mut a, 302, 62)?;
    assert_eq!(result(&a, "@pressure")?, "4500");
    row(&mut a, 6, 328)?;
    assert_eq!(result(&a, "@pressure")?, "8000");
    row(&mut a, 6, 125)?;
    type_in(&mut a, "3.5")?;
    assert_eq!(result(&a, "@pressure")?, "6125");
    a.preview_screen(&transform_dir()?.join("flow.png"))?;
    key(&mut a, N::Escape)?;
    assert_eq!(result(&a, "@pressure")?, "8000");
    shortcut(&mut a, "z")?;
    assert_eq!(result(&a, "@pressure")?, "4500");
    key(&mut a, N::F6)?;
    number(&mut a, 2, "500")?;
    assert!(!a.book.as_ref().unwrap().work.art.available(true));
    key(&mut a, N::F6)?;
    assert_eq!(result(&a, "@width")?, "500");
    replace(&mut a, 4, "-12.3")?;
    assert_eq!(result(&a, "@angle")?, "-12.3");
    number(&mut a, 4, "3.5")?;
    assert_eq!(result(&a, "@angle")?, "3.5");
    panel(&mut a, 61, 61)?;
    assert!(!source(&a)?.contains("@pressure"));
    panel(&mut a, 20, 61)?;
    assert_eq!(result(&a, "@pressure")?, "4500");
    Ok(())
}
fn formula(a: &mut App) -> R<()> {
    panel(a, 236, 60)?;
    key(a, N::Enter)?;
    row(a, 0, 261)?;
    type_in(a, "formula @left = @gap * 3")?;
    key(a, N::Enter)?;
    assert_eq!(page_art(a).rect[0], 15);
    replace(a, 5, "7")?;
    assert_eq!(page_art(a).rect[0], 21);
    assert!(source(a)?.contains("formula @left = @gap * 3"));
    assert!(key(a, N::ArrowRight).is_err());
    assert_eq!(page_art(a).rect[0], 21);
    Ok(())
}

#[test]
fn fresh_process_docket_journal() -> R<()> {
    let Some(directory) = std::env::var_os("VERITY_D11_RESTART") else {
        let root = transform_dir()?;
        for step in 0..=6 {
            let status = ok(std::process::Command::new(ok(std::env::current_exe())?)
                .args([
                    "--exact",
                    "book::regression::docket::fresh_process_docket_journal",
                    "--nocapture",
                ])
                .env("VERITY_D11_RESTART", &root)
                .env("VERITY_D11_STAGE", step.to_string())
                .status())?;
            assert!(
                status.success() && root.join(step.to_string()).is_file(),
                "step {step}"
            );
        }
        return Ok(());
    };
    let dir = PathBuf::from(directory);
    let step = ok(ok(std::env::var("VERITY_D11_STAGE"))?.parse::<usize>())?;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let file = dir.join("docket.v11");
    let before = if step == 0 {
        vec![]
    } else {
        ok(fs::read(&file))?
    };
    if step == 0 {
        start(&mut a)?;
        formula(&mut a)?;
        a.book.as_mut().unwrap().write(&a.editor, &file)?;
    } else {
        let (mut b, mut e) = Book::load(&cap, Some(file.clone()))?;
        assert!(!b.changes.dirty);
        b.go(&mut e, 2)?;
        a.book = Some(b);
        a.editor = e;
        assert_eq!(page_art(&a).rect[0], [0, 21, 15, 21, 21, 21, 21][step]);
        key(&mut a, N::F6)?;
        if step == 1 || step == 4 {
            panel(&mut a, 172, 22)?
        }
        if step == 2 || step == 5 {
            panel(&mut a, 249, 22)?
        }
        a.book.as_mut().unwrap().select_art(Some(1));
        assert!(source(&a)?.contains("formula @left = @gap * 3"));
        if step == 3 {
            row(&mut a, 2, 125)?;
            type_in(&mut a, "503")?;
            assert!(shortcut(&mut a, "s").is_err());
            assert!(a.book.as_ref().unwrap().pending_docket());
            assert_eq!(page_art(&a).rect[2], 552);
            assert!(ok(fs::read(&file))? == before);
            key(&mut a, N::Enter)?;
        }
        shortcut(&mut a, "s")?;
        assert_eq!(page_art(&a).rect[0], if step == 1 { 15 } else { 21 });
        assert_eq!(
            page_art(&a).rect[2],
            if matches!(step, 3 | 5 | 6) { 503 } else { 552 }
        );
        assert!(!a.book.as_ref().unwrap().changes.dirty);
        let after = ok(fs::read(&file))?;
        if step < 6 {
            assert!(after.starts_with(&before) && after.len() > before.len());
            assert!(ok(fs::read(file.with_extension("v11.bak")))? == before);
        } else {
            assert!(after == before);
            replace(&mut a, 5, "9")?;
            assert_eq!(page_art(&a).rect[0], 27);
        }
    }
    println!("Docket reopen step {step} pid {}", std::process::id());
    ok(fs::write(dir.join(step.to_string()), b"ok"))
}

#[test]
fn visual_drag_persists_with_undo_and_a_new_branch() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    start(&mut a)?;
    panel(&mut a, 302, 62)?;
    let file = transform_dir()?.join("canvas.v11");
    let before = source(&a)?;
    let old = caption(&a).rect;
    drag(&mut a)?;
    hold(&mut a, false)?;
    let moved = source(&a)?;
    let moved_caption = caption(&a).rect;
    assert_ne!(before, moved);
    replace(&mut a, 2, "500")?;
    replace(&mut a, 6, "4")?;
    let latest = source(&a)?;
    assert_eq!(result(&a, "@pressure")?, "8000");
    a.book.as_mut().unwrap().write(&a.editor, &file)?;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(file.clone()))?;
    b.go(&mut e, 2)?;
    b.select_art(Some(1));
    let mut a = issue(&cap)?;
    a.book = Some(b);
    a.editor = e;
    key(&mut a, N::F6)?;
    assert_eq!(source(&a)?, latest);
    for _ in 0..2 {
        shortcut(&mut a, "z")?;
    }
    assert_eq!(source(&a)?, moved);
    assert_eq!(caption(&a).rect, moved_caption);
    shortcut(&mut a, "z")?;
    assert_eq!(source(&a)?, before);
    assert_eq!(caption(&a).rect, old);
    for _ in 0..3 {
        shortcut(&mut a, "y")?;
    }
    assert_eq!(source(&a)?, latest);
    shortcut(&mut a, "z")?;
    replace(&mut a, 6, "6")?;
    shortcut(&mut a, "y")?;
    assert_eq!(result(&a, "@pressure")?, "18000");
    assert!(!a.book.as_ref().unwrap().work.art.available(true));
    Ok(())
}

#[test]
fn malformed_saved_source_and_late_anchor_failure_do_not_apply() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    start(&mut a)?;
    panel(&mut a, 302, 62)?;
    let mut invalid = page_art(&a).clone();
    invalid.rect[0] += 1;
    assert!(transform::docket::validate(&invalid, 0).is_err());
    let before = source(&a)?;
    replace(&mut a, 2, "50")?;
    let narrowed = source(&a)?;
    assert!(replace(&mut a, 0, "589").is_err());
    key(&mut a, N::Escape)?;
    assert_eq!(source(&a)?, narrowed);
    shortcut(&mut a, "z")?;
    assert_eq!(source(&a)?, before);
    Ok(())
}

#[test]
fn pending_history_does_not_clear_redo() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    start(&mut a)?;
    replace(&mut a, 0, "54")?;
    shortcut(&mut a, "z")?;
    row(&mut a, 1, 125)?;
    type_in(&mut a, "238")?;
    panel(&mut a, 241, 22)?;
    assert_eq!(page_art(&a).rect, [44, 231, 552, 248]);
    assert!(a.book.as_ref().unwrap().work.art.available(true));
    assert!(a.book.as_ref().unwrap().pending_docket());
    key(&mut a, N::Escape)?;
    panel(&mut a, 241, 22)?;
    assert_eq!(page_art(&a).rect[0], 54);
    Ok(())
}
#[test]
fn pending_deletion_cannot_target_the_next_row() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    start(&mut a)?;
    panel(&mut a, 235, 61)?;
    key(&mut a, N::Enter)?;
    panel(&mut a, 304, 61)?;
    row(&mut a, 5, 261)?;
    key(&mut a, N::Delete)?;
    row(&mut a, 6, 328)?;
    assert_eq!(result(&a, "@speed")?, "3");
    assert_eq!(result(&a, "@density")?, "1000");
    assert!(a.book.as_ref().unwrap().pending_docket());
    key(&mut a, N::Enter)?;
    assert!(!source(&a)?.contains("@gap"));
    Ok(())
}

#[test]
fn dependent_outline_matches_release_and_refuses_a_calculated_drag() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    start(&mut a)?;
    row(&mut a, 2, 261)?;
    type_in(&mut a, "formula @width = @left + 250")?;
    key(&mut a, N::Enter)?;
    drag(&mut a)?;
    let preview = a.book.as_ref().unwrap().shown_rect();
    assert_eq!(preview[2], preview[0] + 250);
    assert_eq!(result(&a, "@width")?, preview[2].to_string());
    hold(&mut a, false)?;
    assert_eq!(page_art(&a).rect, preview);
    row(&mut a, 0, 261)?;
    type_in(&mut a, "formula @left = 1/3*3 + 49")?;
    key(&mut a, N::Enter)?;
    drag(&mut a)?;
    assert_eq!(a.book.as_ref().unwrap().shown_rect(), page_art(&a).rect);
    assert!(hold(&mut a, false).is_err());
    assert_eq!(page_art(&a).rect[0], 50);
    Ok(())
}
