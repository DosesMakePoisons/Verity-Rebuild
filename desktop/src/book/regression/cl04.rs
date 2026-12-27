//! Editing permission through the real Book entries. Dispatch admits a route,
//! decide rules on the request, and neither display nor a preview stands in for it.
use super::*;
use crate::editing::gesture::Settlement;
use crate::editing::pending::Scope;
use crate::editing::permission::{Command, Decision, Private, Request, decide};
use pages::Action::Add;
use workspace::Do;

const STOPS: [(Scope, &str); 3] = [
    (Scope::Unadopted, "has not entered the publication"),
    (Scope::Partial, "already in the publication"),
    (Scope::Uncertain, "cannot verify"),
];
const ADMITTED: [Command; 3] = [Command::Page, Command::File, Command::Retry];
const FIELD: &str = "Confirm or cancel the field first";
const PREVIEW: &str = "Confirm or cancel the preview first";
const LINKED: &str = "Cancel the linked frame preview with Escape before retrying.";

#[test]
fn cl04_dispatch_admits_routes_that_decide_and_publication_refuse() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let e = &a.editor;
    let b = a.book.as_mut().unwrap();
    for (scope, wording) in STOPS {
        b.simulate_interruption(scope, e);
        let pending = b.pending_error();
        assert!(pending.contains(wording), "{scope:?} {pending}");
        for class in ADMITTED {
            assert_eq!(b.guard_dispatch(class), Ok(()), "{scope:?} {class:?}");
        }
        assert_eq!(b.guard_dispatch(Command::Other), Err(pending.clone()));
        assert_eq!(b.guard_publication(), Err(pending.clone()));
        assert_eq!(b.request(Request::File, e), Err(pending.clone()));
        assert_eq!(b.check_edit_boundary(e), Err(pending.clone()));
        assert_eq!(b.settle_before_change(e), Err(pending.clone()));
        let asked = (b.request(Request::Page, e), b.request(Request::Retry, e));
        let expected = match scope {
            Scope::Unadopted => (Ok(Decision::CheckRetry), Ok(Decision::CheckRetry)),
            Scope::Partial => (Err(pending.clone()), Ok(Decision::CheckResume)),
            Scope::Uncertain => (Err(pending.clone()), Err(pending)),
        };
        assert_eq!(asked, expected, "{scope:?} work {:?}", b.input_work(e));
        // A decision names a check to run. It is never the receipt itself.
        assert!(!b.retry_available(), "{scope:?}");
        b.refused.interrupted = None;
    }
    assert_eq!(b.recovery_scope(), None);
    assert_eq!(b.guard_publication(), Ok(()));
    let open = decide(Request::File, b.input_work(e), Private::None);
    assert!(!matches!(open, Decision::Block(_)), "{open:?}");
    assert_eq!(b.request(Request::File, e), Ok(open));
    Ok(())
}

#[test]
fn cl04_private_owner_is_request_specific_and_preview_is_not_pending() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let e = &a.editor;
    let b = a.book.as_mut().unwrap();
    // No stopped work. Dispatch blocks ordinary commands while the preview is held.
    b.transform.settlement = Settlement::ConfirmSeparately;
    assert_eq!(b.guard_dispatch(Command::Other), Err(PREVIEW.into()));
    for class in ADMITTED {
        assert_eq!(b.guard_dispatch(class), Ok(()), "{class:?}");
    }
    assert_eq!(b.guard_publication(), Ok(()));
    let free = b.request(Request::File, e);
    assert!(
        matches!(free, Ok(Decision::Proceed | Decision::Settle)),
        "{free:?}"
    );
    // The same preview with an open field owns File. Page asks only when stopped.
    b.transform.field = Some((0, String::new(), false));
    assert_eq!(b.request(Request::File, e), Err(FIELD.into()));
    assert_eq!(b.request(Request::Page, e), free);
    assert_eq!(
        b.request(Request::Retry, e),
        Err("No pending edit to retry".into())
    );
    // Stopped work. The field outranks Pending for File and Page, never for Retry.
    b.simulate_interruption(Scope::Partial, e);
    b.transform.settlement = Settlement::Free;
    assert!(
        !b.pending_error()
            .contains("Escape cancels only the preview.")
    );
    assert_eq!(b.request(Request::File, e), Err(FIELD.into()));
    assert_eq!(b.request(Request::Page, e), Err(FIELD.into()));
    assert_eq!(b.request(Request::Retry, e), Ok(Decision::CheckResume));
    // A linked resize preview owns Retry alone, ahead of the field.
    b.transform.settlement = Settlement::CancelFirst;
    assert_eq!(b.request(Request::Retry, e), Err(LINKED.into()));
    assert_eq!(b.request(Request::File, e), Err(FIELD.into()));
    b.transform.field = None;
    let pending = b.pending_error();
    assert!(pending.contains("Escape cancels only the preview."));
    assert_eq!(b.request(Request::Retry, e), Err(LINKED.into()));
    for request in [Request::File, Request::Page] {
        assert_eq!(
            b.request(request, e),
            Err(pending.clone()),
            "{request:?} held {} field {}",
            b.preview_held(),
            b.field_active()
        );
    }
    // Dispatch reports Pending ahead of Preview once work is stopped.
    assert_eq!(b.guard_dispatch(Command::Other), Err(pending));
    Ok(())
}

fn add_with_display(a: &mut App, scope: Scope, display: Option<&'static str>) -> R<()> {
    workspace::edit_status::with_display(display, || {
        let b = a.book.as_ref().unwrap();
        // The display words the refusal. It does not choose the decision.
        assert_eq!(
            b.request(Request::File, &a.editor).err().as_deref(),
            Some(display.unwrap_or("Edit pending"))
        );
        assert_eq!(
            b.request(Request::Page, &a.editor).ok(),
            (scope == Scope::Unadopted).then_some(Decision::CheckRetry)
        );
        assert_eq!(b.guard_dispatch(Command::Page), Ok(()));
        a.execute(Do::Page(Add))
    })
}

#[test]
fn cl04_admitted_page_route_cannot_add_over_stopped_work() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let (pages, order, doc) = {
        let b = a.book.as_ref().unwrap();
        (
            b.work.doc.pages.len(),
            b.work.paging.order.clone(),
            b.work.live.document.clone(),
        )
    };
    for (scope, _) in STOPS {
        for display in [None, Some("Saved")] {
            let b = a.book.as_mut().unwrap();
            b.simulate_interruption(scope, &a.editor);
            let result = add_with_display(&mut a, scope, display);
            let b = a.book.as_mut().unwrap();
            assert!(result.is_err(), "{scope:?} {display:?} added a page");
            assert_eq!(
                b.work.doc.pages.len(),
                pages,
                "{scope:?} {display:?} {result:?}"
            );
            assert_eq!(b.work.paging.order, order, "{scope:?} {display:?}");
            assert!(b.work.live.document == doc, "{scope:?} {display:?}");
            assert_eq!(b.recovery_scope(), Some(scope));
            b.refused.interrupted = None;
        }
    }
    // Control. The same route adds a page once nothing is stopped.
    a.execute(Do::Page(Add))?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.doc.pages.len(), pages + 1);
    assert_eq!(b.recovery_scope(), None);
    Ok(())
}

#[test]
fn cl04_boundary_checks_without_settling_ordinary_typing() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    let story = b.active;
    let original = b.work.live.document.clone();
    a.editor.place_test_caret(0, 0)?;
    a.editor.paste("Before changing pages.\r\n")?;
    let draft = bytes(&mut a)?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.request(Request::File, &a.editor), Ok(Decision::Settle));
    b.check_edit_boundary(&a.editor)?;
    assert!(b.has_input(&a.editor) && b.work.live.document == original);
    assert!(ok(serde_json::to_vec(&b.work.doc.stories[story]))? != draft);
    b.settle_before_change(&a.editor)?;
    assert!(ok(serde_json::to_vec(&b.work.doc.stories[story]))? == draft);
    assert!(!b.has_input(&a.editor));
    assert_eq!(b.request(Request::File, &a.editor), Ok(Decision::Proceed));
    Ok(())
}
