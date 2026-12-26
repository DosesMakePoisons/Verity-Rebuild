//! Run with rustc --test on the editing module, independently of the desktop.
use super::{pending::*, permission::*};

#[test]
fn permission_depends_on_work_and_intent() {
    use Decision::*;
    use Request::*;
    use Work::*;
    for request in [File, Page] {
        assert_eq!(decide(request, Clean, Private::None), Proceed);
        assert_eq!(decide(request, Ordinary, Private::None), Settle);
    }
    assert_eq!(
        decide(File, Stopped(Scope::Unadopted), Private::None),
        Block(Reason::Pending)
    );
    assert_eq!(publication(Some(Scope::Unadopted)), Block(Reason::Pending));
    assert_eq!(
        decide(Page, Stopped(Scope::Unadopted), Private::None),
        CheckRetry
    );
    assert_eq!(
        decide(Retry, Stopped(Scope::Unadopted), Private::None),
        CheckRetry
    );
    assert_eq!(
        decide(Retry, Ordinary, Private::None),
        Block(Reason::NoRetry)
    );
    assert_eq!(publication(None), Proceed);
    assert_eq!(dispatch(Command::Other, None, true), Block(Reason::Preview));
    assert_eq!(
        dispatch(Command::Other, Some(Scope::Unadopted), true),
        Block(Reason::Pending)
    );
    for class in [Command::Page, Command::File, Command::Retry] {
        assert_eq!(dispatch(class, Some(Scope::Unadopted), true), Proceed);
    }
    assert_eq!(
        dispatch(Command::Other, Some(Scope::Unadopted), false),
        Block(Reason::Pending)
    );
}

#[test]
fn private_precedence_is_request_specific() {
    use Decision::*;
    use Request::*;
    use Work::*;
    for private in [
        Private::Rotation,
        Private::Drag,
        Private::Field,
        Private::LinkedResize,
    ] {
        assert!(
            matches!(decide(File, Stopped(Scope::Unadopted), private),Block(r) if r!=Reason::Pending)
        );
        assert!(matches!(
            decide(Page, Stopped(Scope::Unadopted), private),
            Block(_)
        ));
        assert_eq!(decide(Page, Ordinary, private), Settle);
    }
    assert_eq!(
        decide(Retry, Stopped(Scope::Unadopted), Private::Drag),
        CheckRetry
    );
    assert_eq!(
        decide(Retry, Stopped(Scope::Unadopted), Private::LinkedResize),
        Block(Reason::LinkedResize)
    );
    assert_eq!(
        decide(Retry, Stopped(Scope::Unadopted), Private::Docket),
        Block(Reason::CancelDocket)
    );
    assert_eq!(
        decide(File, Ordinary, Private::Docket),
        Block(Reason::Docket)
    );
}

#[test]
fn refusal_is_record_local_and_copy_acknowledges_only_success() {
    let mut f = Refusal::new(1, vec![Draft::new("one", Ok("text".into()))], "reason");
    assert_eq!(f.retry(&1, |drafts| drafts.len() == 1), Ok(()));
    f.update(Composition::Commit("A"));
    f.update(Composition::Preedit("B"));
    let mut checked = false;
    assert_eq!(
        f.retry(&1, |_| {
            checked = true;
            true
        }),
        Err(Reason::Composition)
    );
    assert!(!checked);
    assert!(
        f.retrieve(|s| {
            assert_eq!(s, "AB");
            Err("busy".into())
        })
        .is_err()
    );
    f.retrieve(|s| {
        assert_eq!(s, "AB");
        Ok(())
    })
    .unwrap();
    f.retrieve(|s| {
        assert_eq!(s, "text");
        Ok(())
    })
    .unwrap();
    assert_eq!(f.retry(&2, |_| true), Err(Reason::Changed));
    assert_eq!(f.retry(&1, |_| false), Err(Reason::Changed));
    assert_eq!(f.retry(&1, |_| true), Ok(()));
    assert_eq!(
        work(Some(Scope::Unadopted), false),
        Work::Stopped(Scope::Unadopted)
    );
    assert_eq!(work(None, true), Work::Ordinary);
    assert_eq!(work(None, false), Work::Clean);
}
