//! Synthetic contracts only. No editor, window, navigation or file operations.
use super::pending::{Composition, Draft, Refusal};
use super::permission::{Decision, Private, Reason, Request};
use super::recovery_model::{Checkpoint::*, *};

#[test]
fn each_interruption_twice_then_a_different_failure_and_completion() {
    let mut run = Run::linked();
    let mut control = run.clone();
    assert_eq!(control.resume(None), Ok(Some(Advice::Eligible)));
    let steps = [
        Flow,
        First,
        Positions,
        Shared,
        Drain,
        Capture,
        Destinations,
        Paginate,
        Final,
        SecondDrain,
        Fields,
        Dirty,
        Review,
    ];
    assert_eq!(control.effects, steps);
    for (index, step) in steps.into_iter().enumerate() {
        assert_eq!(run.resume(Some(step)), Err(Halt::Interrupted(step)));
        assert_eq!(run.effects, &steps[..index]);
        assert_eq!(
            run.scope(),
            Some(if index == 0 {
                Scope::Unadopted
            } else {
                Scope::Partial
            })
        );
        assert!(run.history_dirty || index == 0);
        let stopped = run.clone();
        assert_eq!(run.resume(Some(step)), Err(Halt::Interrupted(step)));
        assert_eq!(run, stopped);
    }
    assert_eq!(run.resume(None), Ok(Some(Advice::Eligible)));
    assert_eq!(run, control);
    assert_eq!(run.resume(None), Err(Halt::Finished));
    assert_eq!(run, control);
}

#[test]
fn verify_the_result_of_each_effect_even_when_revision_is_unchanged() {
    let mut run = Run::linked();
    let old = Refusal::new(run.current.clone(), Vec::<Draft<()>>::new(), "old");
    assert_eq!(run.resume(Some(First)), Err(Halt::Interrupted(First)));
    assert_eq!(old.retry(&run.current, |_| true), Err(Reason::Changed));
    assert!(run.resume(Some(Fields)).is_err());
    assert_eq!(run.next, Fields);
    let valid = run.current.clone();
    for change in 0..6 {
        run.current = valid.clone();
        match change {
            0 => run.current.stamp += 1,
            1 => run.current.pages[0].slot += 1,
            2 => run.current.pages[0].key += 1,
            3 => run.current.owner += 1,
            4 => {
                run.current.history.pop().unwrap();
            }
            _ => run.current.parked += 1,
        }
        let before = run.effects.clone();
        assert_eq!(run.resume(None), Err(Halt::Conflict));
        assert_eq!(run.scope(), Some(Scope::Uncertain));
        assert_eq!(run.effects, before);
    }
    run.current = valid;
    assert!(run.resume(None).is_ok());
}

#[test]
fn false_flow_and_matching_revisions_do_not_clear_outstanding_work() {
    let mut run = Run::linked();
    run.flow = Plan::Ambiguous;
    assert_eq!(run.resume(None), Err(Halt::Conflict));
    assert!(run.effects.is_empty());
    assert_eq!(run.scope(), Some(Scope::Uncertain));
    run.flow = Plan::Staged;
    run.sync = Change::None;
    assert_eq!(run.resume(Some(First)), Err(Halt::Interrupted(First)));
    assert!(run.history_dirty);
    assert_eq!(run.flow, Plan::Installed);
    assert_eq!(
        run.resume(Some(Positions)),
        Err(Halt::Interrupted(Positions))
    );
    assert_eq!(run.scope(), Some(Scope::Partial));
    assert_eq!(run.effects, [Flow, First]);
    assert_eq!(run.resume(None), Ok(Some(Advice::Eligible)));
    assert!(run.effects.contains(&Fields));
}

#[test]
fn first_success_protects_redo_even_without_new_rows() {
    let mut run = Run::ordinary();
    run.sync = Change::History;
    let original = run.current.clone();
    assert_eq!(run.resume(Some(First)), Err(Halt::Interrupted(First)));
    assert_eq!(run.scope(), Some(Scope::Unadopted));
    assert_eq!(
        run.resume(Some(Positions)),
        Err(Halt::Interrupted(Positions))
    );
    assert_eq!(run.current.rows, original.rows);
    assert_ne!(run.current.history, original.history);
    assert!(run.history_dirty);
    assert_eq!(run.scope(), Some(Scope::Partial));
    assert_eq!(run.resume(None), Ok(None));
    assert!(run.effects.contains(&Fields));
    assert!(!run.effects.contains(&SecondDrain));
}

#[test]
fn quiet_and_artwork_paths_keep_their_skip_rules() {
    let mut run = Run::ordinary();
    run.sync = Change::None;
    run.pending.push(run.current.pages[0]);
    run.held = true;
    run.art = true;
    let mut released = run.clone();
    assert_eq!(run.resume(None), Ok(None));
    assert_eq!(run.effects, [Flow, First, Drain, Dirty]);
    assert!(!run.history_dirty && run.pending.is_empty());
    released.held = false;
    assert!(released.resume(Some(Destinations)).is_err());
    assert!(released.history_dirty);
    assert_eq!(released.resume(None), Ok(None));
    assert_eq!(
        released.effects,
        [
            Flow,
            First,
            Drain,
            Capture,
            Destinations,
            Paginate,
            Final,
            Fields,
            Dirty
        ]
    );
}

#[test]
fn validate_entire_queue_before_dropping_any_preview() {
    for change_slot in [false, true] {
        let mut run = Run::linked();
        let cold = run.current.pages[1];
        let warm = run.current.pages[0];
        let mut wrong = cold;
        if change_slot {
            wrong.slot += 1;
        } else {
            wrong.key += 1;
        }
        run.final_queue = vec![warm, cold, wrong];
        assert_eq!(run.resume(None), Err(Halt::Conflict));
        assert_eq!(run.pending, [warm, cold, wrong]);
        assert_eq!(run.cached, [warm]);
        assert_eq!(run.next, SecondDrain);
        assert_eq!(run.scope(), Some(Scope::Uncertain));
        assert_eq!(run.resume(None), Err(Halt::Conflict));
    }
}

#[test]
fn cold_and_duplicate_preview_entries_need_no_rebuild_or_second_sync() {
    let mut run = Run::linked();
    let warm = run.current.pages[0];
    let cold = run.current.pages[1];
    run.final_queue = vec![cold, cold];
    assert!(run.resume(Some(SecondDrain)).is_err());
    assert_eq!(run.pending, [cold, cold]);
    assert!(run.resume(Some(Fields)).is_err());
    assert!(run.pending.is_empty());
    assert_eq!(run.cached, [warm]);
    assert!(run.resume(None).is_ok());
    for op in [Final, SecondDrain] {
        assert_eq!(run.effects.iter().filter(|&&p| p == op).count(), 1);
    }
}

#[test]
fn returned_diagnostic_survives_and_undelivered_advice_expires() {
    for fresh in [Advice::Retain, Advice::Unresolved] {
        let mut run = Run::linked();
        run.diagnostic = Some("overflow");
        assert_eq!(
            run.resume(Some(Undelivered)),
            Err(Halt::Interrupted(Undelivered))
        );
        assert_eq!(run.next, Review);
        assert_eq!(run.rehearsals, 1);
        run.advice = fresh;
        assert_eq!(run.resume(None), Ok(Some(fresh)));
        assert_eq!(run.rehearsals, 2);
        assert_eq!(run.diagnostic, Some("overflow"));
        assert_eq!(run.effects.iter().filter(|&&op| op == Paginate).count(), 1);
    }
}

#[test]
fn recovery_does_not_grant_a_file_or_repeat_a_page_command() {
    use super::pending::{Work, work};
    use super::permission::{Command, decide, dispatch, publication};
    use Decision::*;
    for owner in [
        Private::None,
        Private::Docket,
        Private::Rotation,
        Private::Drag,
        Private::LinkedResize,
        Private::Field,
    ] {
        for scope in [Scope::Unadopted, Scope::Partial, Scope::Uncertain] {
            let pending = work(Some(scope), false);
            assert_eq!(pending, Work::Stopped(scope));
            assert_eq!(pending, work(Some(scope), true));
            assert_eq!(publication(Some(scope)), Block(Reason::Pending));
            assert_eq!(
                dispatch(Command::Other, Some(scope), false),
                Block(Reason::Pending)
            );
            assert!(matches!(decide(Request::File, pending, owner), Block(_)));
            assert_eq!(
                decide(Request::Page, pending, owner) == CheckRetry,
                scope == Scope::Unadopted && owner == Private::None
            );
            let expected = match (owner, scope) {
                (Private::Docket, _) => Block(Reason::CancelDocket),
                (Private::LinkedResize, _) => Block(Reason::LinkedResize),
                (_, Scope::Unadopted) => CheckRetry,
                (_, Scope::Partial) => CheckResume,
                (_, Scope::Uncertain) => Block(Reason::Pending),
            };
            assert_eq!(decide(Request::Retry, pending, owner), expected);
        }
    }
}

#[test]
fn copy_separates_uninserted_input_and_never_consumes_a_failed_delivery() {
    let mut run = Run::linked();
    assert!(run.resume(Some(First)).is_err());
    let drafts = vec![
        Draft::new(1, Ok("overset".into())),
        Draft::new(2, Ok("parked".into())),
    ];
    let mut copy = Refusal::new(run.current.clone(), drafts, "interrupted");
    copy.update(Composition::Commit("字"));
    copy.update(Composition::Preedit("é"));
    assert!(copy.retrieve(|_| Err("busy".into())).is_err());
    assert_eq!(copy.retry(&run.current, |_| true), Err(Reason::Composition));
    for expected in ["字é", "overset\r\n\r\nparked"] {
        copy.retrieve(|s| {
            assert_eq!(s, expected);
            Ok(())
        })
        .unwrap();
    }
    assert_eq!(run.scope(), Some(Scope::Partial));
}
