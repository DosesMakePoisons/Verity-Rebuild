//! An interruption belongs to one open publication. Simulations never grant a live resume.
use super::*;
use crate::book::regression::page_baseline::acceptance::observe;
use winit::event::Ime;

#[test]
fn a03_scope_blocks_publication_and_trial_before_any_effect() -> R<()> {
    let cap = capture()?;
    for scope in SCOPES {
        let mut a = issue(&cap)?;
        paragraph(&mut a)?;
        let text = bytes(&mut a)?;
        let before = orders(a.book.as_ref().unwrap());
        let old = a.book.as_ref().unwrap().work.live.document.clone();
        during(&mut a, scope, |a| {
            publication_routes(a);
            assert!(a.visit(1).is_err());
            assert!(a.execute(Do::AddText).is_err());
            assert_eq!(orders(a.book.as_ref().unwrap()), before);
            assert_eq!(a.book.as_ref().unwrap().work.live.document, old);
            assert_eq!(bytes(a)?, text);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn a03_scope_never_restarts_acceptance_without_verified_evidence() -> R<()> {
    let cap = capture()?;
    for scope in SCOPES {
        let mut a = issue(&cap)?;
        paragraph(&mut a)?;
        let before = orders(a.book.as_ref().unwrap());
        during(&mut a, scope, |a| {
            let (result, trace) = observe(None, || a.execute(Do::Page(Add)));
            assert!(result.is_err() && trace.is_empty(), "{scope:?} {trace:?}");
            let (result, trace) = observe(None, || retry(a));
            assert!(result.is_err() && trace.is_empty());
            assert!(a.execute(Do::RetryEdit).is_err());
            assert!(a.book.as_mut().unwrap().retry_input(&a.editor).is_err());
            assert_eq!(orders(a.book.as_ref().unwrap()), before);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn a03_scope_is_local_without_a_retry_button() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let mut other = issue(&cap)?;
    let prior = status(&other);
    for scope in SCOPES {
        during(&mut a, scope, |a| {
            assert_eq!(status(a), "Edit pending");
            assert_eq!(status(&other), prior);
            other.book.as_mut().unwrap().publish(&other.editor)?;
            let b = a.book.as_ref().unwrap();
            let message = b.pending_message().unwrap();
            let expected = match scope {
                Scope::Unadopted => "has not entered",
                Scope::Partial => "already in",
                Scope::Uncertain => "cannot verify",
            };
            assert!(message.contains(expected) && !message.contains("F5"));
            assert!(!b.retry_available());
            assert!(type_in(a, "x").is_err());
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn a04_scope_holds_input_and_composition_through_failed_copy() -> R<()> {
    let cap = capture()?;
    for scope in SCOPES {
        let mut a = issue(&cap)?;
        paragraph(&mut a)?;
        let draft = bytes(&mut a)?;
        let stamp = a.editor.draft_stamp();
        during(&mut a, scope, |a| {
            assert!(type_in(a, "x").is_err());
            assert!(shortcut(a, "z").is_err());
            assert!(shortcut(a, "y").is_err());
            assert!(a.press_pointer(true).is_err());
            a.input(Event::Focused(false))?;
            a.input(Event::Focused(true))?;
            a.input(Event::Ime(Ime::Commit("漢".into())))?;
            a.input(Event::Ime(Ime::Preedit("é".into(), None)))?;
            let b = a.book.as_mut().unwrap();
            assert!(b.copy_pending(|_| Err("busy".into())).is_err());
            assert!(b.pending_error().contains("漢é"));
            b.copy_pending(|s| copied(s, "漢é"))?;
            let expected = a.editor.draft_words()?;
            b.copy_pending(|s| copied(s, &expected))?;
            assert!(!b.pending_error().contains("漢é"));
            assert!(a.editor.matches_draft(&stamp));
            assert_eq!(bytes(a)?, draft);
            assert_eq!(status(a), "Edit pending");
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn a03_scope_preserves_host_and_active_editor() -> R<()> {
    let cap = capture()?;
    for scope in SCOPES {
        let mut a = issue(&cap)?;
        let trial = Trial::new()?;
        let active = linked(&mut a, &trial.path())?;
        let stamp = a.editor.draft_stamp();
        assert_eq!(a.editor.flow.as_ref().unwrap().growth(), [(8, 1)]);
        during(&mut a, scope, |a| {
            move_pointer(a, (101, 104))?;
            a.input(Event::Focused(true))?;
            a.input(Event::Ime(Ime::Enabled))?;
            let b = a.book.as_mut().unwrap();
            assert!(b.prepare_flow(&mut a.editor).is_err());
            assert!(b.focus(&mut a.editor, 1, 10).is_err());
            assert_eq!(b.active, active);
            assert_eq!(a.editor.flow.as_ref().unwrap().growth(), [(8, 1)]);
            assert!(a.editor.matches_draft(&stamp));
            assert_eq!(b.work.total(), 8);
            Ok(())
        })?;
    }
    Ok(())
}

fn copied(text: &str, expected: &str) -> R<()> {
    (text == expected)
        .then_some(())
        .ok_or_else(|| "Wrong recovery text".into())
}
fn publication_routes(a: &mut App) {
    let b = a.book.as_mut().unwrap();
    let reason = b.pending_error();
    let (result, trace) = observe(None, || b.publish(&a.editor));
    refused(result, &reason);
    assert!(trace.is_empty());
    let (result, trace) = observe(None, || b.check_trial_entry(&a.editor));
    refused(result, &reason);
    assert!(trace.is_empty());
    let (result, trace) = observe(None, || {
        b.install(&a.editor, insert::Model::new("Table"), uid())
    });
    refused(result, &reason);
    assert!(trace.is_empty());
}

#[test]
fn a03_scope_keeps_active_and_parked_words_after_partial_acceptance() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    use crate::editing::interruption::{Point, stop};
    let trial = Trial::new()?;
    linked(&mut a, &trial.path())?;
    let b = a.book.as_mut().unwrap();
    let first = a.editor.draft_words()?;
    let other = b.editors[10].as_mut().unwrap();
    other.place_test_caret(0, 0)?;
    other.paste("Lantern")?;
    let second = other.draft_words()?;
    let expected = format!("{first}\r\n\r\n{second}");
    stop(Point::AfterFlow, || b.publish(&a.editor));
    assert_eq!(b.work.total(), 9);
    let old = b.work.live.document.clone();
    assert_eq!(b.recovery_scope(), Some(Scope::Partial));
    {
        assert!(b.copy_pending(|_| Err("busy".into())).is_err());
        b.copy_pending(|s| copied(s, &expected))?;
        assert_eq!(b.work.live.document, old);
        Ok(())
    }
}

#[test]
fn a03_existing_refusal_guards_direct_preparation_and_exchange_then_retries() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    paragraph(&mut a)?;
    let draft = bytes(&mut a)?;
    interrupt(&mut a, |a| a.execute(Do::Save));
    let b = a.book.as_mut().unwrap();
    let prior = b.active;
    let reason = b.pending_error();
    assert!(b.recovery_active() && b.retry_available());
    refused(b.prepare_flow(&mut a.editor), &reason);
    refused(b.focus(&mut a.editor, 1, 10), &reason);
    assert_eq!(b.active, prior);
    assert_eq!(bytes(&mut a)?, draft);
    without_storage(|| retry(&mut a))?;
    let b = a.book.as_mut().unwrap();
    assert!(!b.recovery_active());
    assert_eq!(ok(serde_json::to_vec(&b.work.doc.stories[prior]))?, draft);
    b.prepare_flow(&mut a.editor)?;
    b.focus(&mut a.editor, 1, 10)?;
    assert_eq!(b.active, 10);
    Ok(())
}
