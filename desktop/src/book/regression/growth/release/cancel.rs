//! Compare the accepted linked story with the private frame and its return.
use super::*;
use crate::editor::resize_fault::{
    Fault::{self, *},
    arm, hits,
};
use winit::event::{
    DeviceId,
    ElementState::{Pressed, Released},
};

fn narrow<'a>(cap: &'a Capture) -> R<App<'a>> {
    arm(None);
    let mut a = issue(cap)?;
    let b = a.book.as_mut().unwrap();
    let mut t = overflow::frame(0, [40, 60, 48, 60], "Hello Hello Hello", 14);
    t.frames.push(Room {
        id: uid(),
        page: 1,
        rect: [72, 96, 48, 28],
        anchor: None,
    });
    let ed = b.work.live.editor(b.cap, &t)?;
    b.work.doc.stories.push(t);
    b.editors.push(Some(ed));
    b.focus(&mut a.editor, 0, b.editors.len() - 1)?;
    b.publish(&a.editor)?;
    automatic(b)?;
    b.prepare_flow(&mut a.editor)?;
    a.editor.place_test_caret(0, 0)?;
    a.view = View {
        size: (1280, 880),
        offset: (320, 20),
        scale: 100,
        paper_size: (640, 840),
    };
    Ok(a)
}

fn prior(a: &mut App) -> R<()> {
    let b = a.book.as_mut().unwrap();
    let e = &mut a.editor;
    e.edit(Command::Text("a"))?;
    e.history(false)?;
    b.publish(e)?;
    b.prepare_flow(e)?;
    assert_eq!(e.state21().3[1], 1);
    Ok(())
}

fn recover(f: Fault, dy: i64, reverse: bool) -> R<()> {
    let cap = capture()?;
    let mut a = narrow(&cap)?;
    prior(&mut a)?;
    let b = a.book.as_ref().unwrap();
    let e = &mut a.editor;
    e.range21(reverse)?;
    let initial = e.state21();
    let old = e.binding();
    let slots = e.slots.clone();
    let text = e.draft_words()?;
    let revision = e.revision;
    let doc = b.work.live.document.clone();
    let history = e.entire_history(&b.work.doc.stories[b.active])?;
    e.drag21()?;
    e.move21(dy)?;
    let trial = e.binding();
    let state = e.state21();
    assert_eq!(trial.1.len(), if dy == -32 { 3 } else { 2 });
    arm(Some(f));
    for n in 1..=2 {
        let result = e.finish_resize(false);
        println!("{dy} {f:?} cancel {n} {result:?}");
        assert!(result.unwrap_err().contains("Retry Cancel"));
        assert_eq!(hits(), n);
        assert!(e.active_frame().is_some());
        assert!(e.finish_resize(true).is_err());
        assert!(e.move21(4).is_err());
        assert_eq!(e.state21(), state);
        assert_eq!(e.binding(), trial);
        assert_eq!(b.work.live.document, doc);
        assert_eq!(e.revision, revision);
        e.check_geometry()?;
    }
    arm(None);
    e.finish_resize(false)?;
    e.finish_resize(false)?;
    assert_eq!(e.binding(), old);
    assert_eq!(e.slots, slots);
    assert_eq!(e.state21(), initial);
    assert_eq!(e.draft_words()?, text);
    assert_eq!(e.revision, revision);
    assert!(history == e.entire_history(&b.work.doc.stories[b.active])?);
    e.check_geometry()?;
    e.history(true)?;
    assert_ne!(e.draft_words()?, text);
    Ok(())
}
#[test]
fn resize21_rebuild() -> R<()> {
    recover(Rebuild, -32, false)
}
#[test]
fn resize21_adopt() -> R<()> {
    recover(Adopt, -32, true)
}
#[test]
fn resize21_without_growth() -> R<()> {
    recover(Adopt, 2, false)
}

#[test]
fn resize21_preparation() -> R<()> {
    let cap = capture()?;
    let mut a = narrow(&cap)?;
    arm(Some(Prepare));
    assert!(a.editor.drag21().is_err());
    assert!(a.editor.active_frame().is_none());
    arm(None);
    a.editor.drag21()?;
    arm(Some(Rebuild));
    a.editor.finish_resize(false)?;
    assert_eq!(hits(), 0);
    arm(None);
    Ok(())
}

fn preview(f: Fault, valid: bool, accept: bool) -> R<()> {
    let cap = capture()?;
    let mut a = narrow(&cap)?;
    let e = &mut a.editor;
    let b = a.book.as_mut().unwrap();
    let original = b.work.live.document.clone();
    let rev = e.revision;
    let old = e.binding();
    e.drag21()?;
    if valid {
        e.move21(-32)?;
    }
    let state = e.state21();
    let trial = e.binding();
    let slots = e.slots.clone();
    arm(Some(f));
    assert!(e.move21(2).is_err());
    assert_eq!(hits(), 1);
    arm(None);
    assert_eq!(e.flow.as_ref().unwrap().growth().len(), usize::from(valid));
    assert_eq!(e.state21(), state);
    assert_eq!(e.binding(), trial);
    assert_eq!(e.slots, slots);
    e.check_geometry()?;
    e.finish_resize(accept)?;
    b.publish(e)?;
    assert_eq!(e.revision, rev + u64::from(valid && accept));
    if valid && accept {
        assert_eq!(e.binding(), trial);
        assert_eq!(b.work.doc.stories[b.active].frames.len(), 3);
    } else {
        assert_eq!(e.binding(), old);
        assert_eq!(b.work.live.document, original);
    }
    Ok(())
}
#[test]
fn resize21_preview() -> R<()> {
    for f in [Measure, Project, Preview] {
        for valid in [false, true] {
            preview(f, valid, false)?;
            preview(f, valid, true)?;
        }
    }
    Ok(())
}

#[test]
fn resize21_roomy() -> R<()> {
    let cap = capture()?;
    for (protected, photo_page) in [(false, false), (false, true), (true, false)] {
        let (mut b, mut e) = grown(&cap)?;
        update_policy(&mut b, |p| {
            p.contraction = verity_document::Contraction::Remove
        })?;
        if protected {
            let key = transform::key(&b.work.doc.stories[b.active].frames[2].id, true);
            b.work.doc.pages[8].angles.insert(key, 300);
            b.publish(&e)?;
        }
        if photo_page {
            let mut photo = b.work.doc.pages[2].objects[1].clone();
            photo.id = uid();
            b.work.doc.pages[8].objects.push(photo);
            b.publish(&e)?;
        }
        b.prepare_flow(&mut e)?;
        e.range21(protected)?;
        let initial = e.state21();
        let doc = b.work.live.document.clone();
        let pages = b.work.doc.pages.clone();
        e.drag21()?;
        e.move21(60)?;
        println!(
            "protected={protected} photo={photo_page} frames={}",
            e.binding().1.len()
        );
        assert_eq!(e.binding().1.len(), if protected { 3 } else { 2 });
        e.finish_resize(false)?;
        assert_eq!(e.state21(), initial);
        assert_eq!(e.binding().1.len(), 3);
        assert_eq!(b.work.live.document, doc);
        assert!(b.work.doc.pages == pages);
        e.check_geometry()?;
    }
    Ok(())
}
mod events;
mod restored;
