//! The original traces are archived with 01. Live text must finish the suffix.
use super::*;
use crate::editing::interruption::{Point, stop};

#[test]
fn a04_contents_growth_queues_previews_after_the_drain() -> R<()> {
    let cap = capture()?;
    let mut control = issue(&cap)?;
    control.jump_heading(10)?;
    let (result, trace) = observe(Some(Final), || control.assign(fields::Action::Start(3)));
    assert_eq!(result.unwrap_err(), "E06/E07 interrupted at Final");
    assert!(trace.ends_with(&[Paginate, Final]));
    let after_call = control.book.as_ref().unwrap();
    assert_eq!(after_call.work.total(), 9);
    assert!(after_call.work.live.invalidated.is_empty());
    for point in [None, Some(Point::Paginate), Some(Point::Fields)] {
        let mut a = issue(&cap)?;
        a.jump_heading(10)?;
        let before = a.book.as_ref().unwrap().work.live.slots.clone();
        let mut assign = || a.assign(fields::Action::Start(3));
        match point {
            None => assign()?,
            Some(p) => stop(p, assign),
        }
        let b = a.book.as_mut().unwrap();
        let pending = &b.work.live.invalidated;
        eprintln!(
            "{point:?} slots {} pending {pending:?}",
            b.work.live.slots.len()
        );
        if point == Some(Point::Paginate) {
            assert_eq!(b.work.live.slots, before);
            assert!(pending.is_empty());
            continue;
        }
        assert_eq!(b.work.total(), 9);
        assert_eq!(&b.work.live.slots[..8], &before);
        assert_eq!(pending, &[8, 8, 8]);
        let queued: Vec<_> = pending
            .iter()
            .map(|&i| (i, b.work.live.slots[i], b.work.doc.pages[i].id.clone()))
            .collect();
        assert!(b.viewing.previews.borrow()[8].is_none());
        let pages = b.work.doc.pages.clone();
        let art = history(b)?;
        let (result, trace) = observe(None, || b.publish(&a.editor));
        result?;
        assert_eq!(trace, QUIET);
        assert!(b.work.live.invalidated.is_empty());
        for (i, slot, key) in queued {
            assert_eq!(b.work.live.slots[i], slot);
            assert_eq!(b.work.doc.pages[i].id, key);
            assert!(b.viewing.previews.borrow()[i].is_none());
        }
        assert_eq!(history(b)?, art);
        assert!(pages == b.work.doc.pages);
        unchanged(b, &a.editor)?;
    }
    Ok(())
}

#[test]
fn a04_native_success_loses_remaining_steps_on_quiet_completion() -> R<()> {
    let cap = capture()?;
    for (point, count) in [
        (Point::AfterFirst, 4),
        (Point::Positions, 4),
        (Point::Shared, 5),
        (Point::Drain, 6),
        (Point::Capture, 7),
        (Point::Destinations, 8),
        (Point::Paginate, 9),
        (Point::Fields, 11),
        (Point::Dirty, 12),
    ] {
        let mut a = issue(&cap)?;
        let file = Trial::new()?;
        save(&mut a, &file.path())?;
        let disk = ok(fs::read(file.path()))?;
        paragraph(&mut a)?;
        let b = a.book.as_mut().unwrap();
        let before = b.work.live.document.clone();
        let art = history(b)?;
        let (result, trace) = observe(None, || {
            stop(point, || b.publish(&a.editor));
            Ok(())
        });
        result?;
        assert_eq!(trace, &TEXT[..count]);
        assert_ne!(before, b.work.live.document);
        assert!(b.changes.history_dirty && b.changes.dirty && b.retry_available());
        assert_eq!(b.save_status(&a.editor).label(), "Edit pending");
        assert_eq!(b.work.live.invalidated.is_empty(), count >= 7);
        assert!(b.publish(&a.editor).is_err());
        let accepted = b.work.live.document.clone();
        let (result, trace) = observe(None, || b.retry_edit(&mut a.editor));
        result?;
        assert_eq!(trace, &TEXT[count..]);
        assert_eq!(accepted, b.work.live.document);
        assert_eq!(art, history(b)?);
        assert!(b.work.live.invalidated.is_empty());
        assert_eq!(disk, ok(fs::read(file.path()))?);
        unchanged(b, &a.editor)?;
    }
    Ok(())
}

#[test]
fn a04_propagation_and_history_cross_the_same_boundary() -> R<()> {
    use library::Action::*;
    let cap = capture()?;
    for point in [Point::Capture, Point::Destinations] {
        let mut a = issue(&cap)?;
        for pos in [(194, 17), (140, 493), (155, 61), (145, 91)] {
            dock_drag(&mut a, pos, pos)?;
        }
        a.visit(4)?;
        a.library_action(Place(0))?;
        a.library_action(Source(0))?;
        let b = a.book.as_mut().unwrap();
        let before = history(b)?;
        let j = b.work.doc.pages[4].objects.len() - 1;
        let old = b.work.doc.pages[4].objects[j].asset.clone();
        let new = Some("2".to_owned());
        assert_ne!(old, new);
        b.work.doc.pages[2].objects[1].asset = new.clone();
        stop(point, || b.publish(&a.editor));
        let captured = point == Point::Destinations;
        assert_eq!(history(b)?[0], before[0] + usize::from(captured));
        assert_eq!(
            &b.work.doc.pages[4].objects[j].asset,
            if captured { &new } else { &old }
        );
        b.publish(&a.editor)?;
        assert_eq!(b.work.doc.pages[4].objects[j].asset, new);
        assert_eq!(history(b)?, [before[0] + 1, 0]);
        unchanged(b, &a.editor)?;
        b.object_history(&mut a.editor, false)?;
        assert_eq!(b.work.doc.pages[4].objects[j].asset, old);
        assert_eq!(history(b)?[1], 1);
        unchanged(b, &a.editor)?;
    }
    Ok(())
}
