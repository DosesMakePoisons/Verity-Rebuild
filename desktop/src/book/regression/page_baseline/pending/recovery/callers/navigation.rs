//! Keep the original publisher's view through failures on the way out.
use super::*;
use crate::editing::interruption::{Point, stop};

#[test]
fn g2_navigation_and_history_wait_for_acceptance() -> R<()> {
    let cap = capture()?;
    for route in 0..11 {
        let mut a = issue(&cap)?;
        paragraph(&mut a)?;
        if route > 8 {
            a.editor.history(false)?;
        }
        if matches!(route, 5 | 7 | 10) {
            a.book.as_mut().unwrap().viewing.browse = Some(1);
        }
        let prior = view(&a);
        let stamp = a.editor.draft_stamp();
        let selection = a.editor.locations();
        stop(Point::AfterFlow, || match route {
            0 => key(&mut a, N::PageUp),
            1 => key(&mut a, N::PageDown),
            2 => a.asset_action(assets::Action::Jump(3, 0)),
            3 => a.jump_slot(1),
            4 => a.jump_heading(10),
            5 => a.activate_center(),
            6 => a.tool(Tool::Undo),
            7 => shortcut(&mut a, "z"),
            8 => a.execute(Do::Story(1)),
            9 => a.tool(Tool::Redo),
            _ => shortcut(&mut a, "y"),
        });
        assert_eq!(prior, view(&a), "Route {route}");
        assert!(a.editor.matches_draft(&stamp), "Route {route}");
        assert_eq!(selection, a.editor.locations());
    }
    Ok(())
}

#[test]
fn g2_rejected_linked_plan_survives_the_next_event() -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let mut a = issue(&cap)?;
    let i = linked(&mut a, &file.path())?;
    let prior = view(&a);
    let stamp = a.editor.draft_stamp();
    a.book.as_mut().unwrap().work.live.slots.swap(0, 1);
    for attempt in 0..4 {
        let result = match attempt {
            0 => a.visit(3),
            1 => a.history(false),
            2 => key(&mut a, N::PageDown),
            _ => a.input(Event::Ime(winit::event::Ime::Enabled)),
        };
        if attempt == 3 {
            result?;
        } else {
            assert!(result.unwrap_err().contains("Linked story changed"));
        }
        assert_eq!(view(&a), prior);
        assert!(a.editor.matches_draft(&stamp));
    }
    assert_eq!(status(&a), "Edit pending");
    assert!(
        hold(&mut a, true)
            .unwrap_err()
            .contains("Linked story changed")
    );
    let b = a.book.as_mut().unwrap();
    assert!(b.retry_available() && b.recovery_active());
    b.copy_pending(|words| {
        assert_eq!(words, "Hello Hello Hello");
        Ok(())
    })?;
    assert!(
        without_storage(|| b.close(&a.editor))
            .unwrap_err()
            .contains("Linked story changed")
    );
    assert_eq!(view(&a), prior);
    assert!(a.editor.matches_draft(&stamp));
    a.book.as_mut().unwrap().work.live.slots.swap(0, 1);
    assert!(a.visit(3).is_err());
    retry(&mut a)?;
    a.visit(3)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(
        b.work.doc.stories[i].paragraphs[0].text,
        "Hello Hello Hello"
    );
    assert_eq!(b.work.total(), 9);
    Ok(())
}

#[test]
fn g2_no_exchange_over_a_docket_entry() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    docket::draft_width(&mut a)?;
    let prior = view(&a);
    let stamp = a.editor.draft_stamp();
    assert!(a.visit(1).is_err());
    assert!(a.jump_heading(10).is_err());
    assert!(a.jump_slot(1).is_err());
    assert!(
        a.book
            .as_mut()
            .unwrap()
            .story_history(&mut a.editor, false)
            .is_err()
    );
    assert!(a.book.as_ref().unwrap().docket_source()?.contains("510"));
    assert_eq!(view(&a), prior);
    assert!(a.editor.matches_draft(&stamp));
    Ok(())
}

#[test]
fn g2_hidden_return_keeps_old_editor_on_failure() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    a.visit(8)?;
    let prior = view(&a);
    let stamp = a.editor.draft_stamp();
    let b = a.book.as_mut().unwrap();
    b.work.doc.pages[1]
        .fields
        .remove(&b.work.doc.stories[10].id);
    stop(Point::BeforeVisit, || a.sync_page(a.editor.slot_index()));
    assert_eq!(view(&a), prior);
    assert!(a.editor.matches_draft(&stamp));
    assert_eq!(a.book.as_ref().unwrap().parent_if_hidden(), Some(1));
    a.visit(1)?;
    assert_eq!(a.book.as_ref().unwrap().page, 1);
    Ok(())
}

#[test]
fn g2_open_cancel_and_bad_file_keep_the_original_editor() -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let path = file.path();
    let mut a = issue(&cap)?;
    save(&mut a, &path)?;
    let original = view(&a);
    let stamp = a.editor.draft_stamp();
    let bad = path.with_extension("bad");
    ok(fs::write(&bad, b"broken"))?;
    for name in ["", bad.to_str().unwrap()] {
        dialogs::replies([("open", name)]);
        assert_eq!(a.execute(Do::Open).is_ok(), name.is_empty());
        assert_eq!(view(&a), original);
        assert!(a.editor.matches_draft(&stamp));
    }
    a.visit(1)?;
    dialogs::replies([("open", path.to_str().unwrap())]);
    a.execute(Do::Open)?;
    assert_eq!(a.book.as_ref().unwrap().page, 0);
    assert_eq!(status(&a), "Saved");
    Ok(())
}

#[test]
fn g2_missing_target_frame_leaves_the_original_view() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let prior = view(&a);
    let stamp = a.editor.draft_stamp();
    let b = a.book.as_mut().unwrap();
    let t = b
        .work
        .doc
        .stories
        .iter_mut()
        .find(|t| t.frames.iter().any(|f| f.page == 1))
        .unwrap();
    let mut missing = t.frames[0].clone();
    for f in &mut t.frames {
        f.page = 0;
    }
    missing.page = 1;
    t.frames.push(missing);
    assert!(b.go(&mut a.editor, 1).is_err());
    assert_eq!(view(&a), prior);
    assert!(a.editor.matches_draft(&stamp));
    Ok(())
}

#[test]
fn g2_no_fallback_when_contents_hides_the_requested_page() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    let prior = view(&a);
    let b = a.book.as_mut().unwrap();
    assert!(b.work.paging.order.contains(&8));
    b.work.doc.pages[1]
        .fields
        .remove(&b.work.doc.stories[10].id);
    assert!(a.visit(8).is_err());
    assert!(!a.book.as_ref().unwrap().work.paging.order.contains(&8));
    assert_eq!(view(&a), prior);
    Ok(())
}

#[test]
fn g2_asset_jump_checks_picture_before_selecting() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let prior = view(&a);
    assert!(a.asset_action(assets::Action::Jump(3, usize::MAX)).is_err());
    assert_eq!(view(&a), prior);
    a.asset_action(assets::Action::Jump(3, 0))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!((b.page, b.single_art()), (3, Some(0)));
    Ok(())
}
