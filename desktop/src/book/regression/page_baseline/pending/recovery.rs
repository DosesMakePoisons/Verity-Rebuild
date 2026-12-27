//! Project an interruption onto one disposable publication. No live writer
//! creates this evidence and it never grants a refusal receipt.
use super::*;
mod boundary;
mod callers;
use crate::editing::pending::Scope;
use crate::editing::permission::{Decision, Request};

pub(super) fn during<'a>(
    a: &mut App<'a>,
    scope: Scope,
    run: impl FnOnce(&mut App<'a>) -> R<()>,
) -> R<()> {
    let b = a.book.as_mut().unwrap();
    assert!(!b.recovery_active());
    b.simulate_interruption(scope, &a.editor);
    let result = without_storage(|| run(a));
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.refused.interrupted.take().unwrap().scope, scope);
    assert!(!b.recovery_active());
    result
}

const SCOPES: [Scope; 3] = [Scope::Unadopted, Scope::Partial, Scope::Uncertain];

fn refused<T>(result: R<T>, expected: &str) {
    assert_eq!(result.err().as_deref(), Some(expected));
}

fn blocked(a: &mut App, target: &Path, expected: &str) {
    let b = a.book.as_mut().unwrap();
    let original = b.disk.path.clone().unwrap();
    assert_eq!(
        b.retry_available(),
        b.refused.resume.is_some() && b.recovery_scope() != Some(Scope::Uncertain)
    );
    refused(b.save(&a.editor, false), expected);
    refused(b.save(&a.editor, true), expected);
    refused(b.write(&a.editor, &original), expected);
    refused(b.write_mode(&a.editor, target, true), expected);
    b.disk.recovering = true;
    refused(b.write(&a.editor, target), expected);
    b.disk.recovering = false;
    refused(b.finish_backup(&a.editor), expected);
    refused(b.close(&a.editor), expected);
    refused(
        dialogs::open_dialog(b, &mut a.editor, (&mut a.view, &a.docks)),
        expected,
    );
    for cmd in [Do::Save, Do::SaveAs, Do::Open] {
        refused(a.execute(cmd), expected);
    }
    refused(shortcut(a, "s"), expected);
    refused(shortcut(a, "o"), expected);
    assert!(!target.exists());
}

#[test]
fn a03_synthetic_file_guard_without_a_receipt() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    save(&mut a, &path)?;
    let before = ok(fs::read(&path))?;
    let doc = a.book.as_ref().unwrap().work.live.document.clone();
    for scope in SCOPES {
        during(&mut a, scope, |a| {
            assert_eq!(status(a), "Edit pending");
            check_display(a, &path);
            // The two previous bypasses are preserved in the baseline archive.
            let b = a.book.as_ref().unwrap();
            assert!(b.guard_publication().is_err());
            assert_eq!(
                b.request(Request::Page, &a.editor) == Ok(Decision::CheckRetry),
                scope == Scope::Unadopted
            );
            assert_eq!(
                b.request(Request::Retry, &a.editor),
                match scope {
                    Scope::Unadopted => Ok(Decision::CheckRetry),
                    Scope::Partial => Ok(Decision::CheckResume),
                    Scope::Uncertain => Err(b.pending_error()),
                }
            );
            assert_eq!(b.work.live.document, doc);
            Ok(())
        })?;
        assert_eq!(status(&a), "Saved");
        assert_eq!(ok(fs::read(&path))?, before);
        assert!(!path.with_extension("v11.bak").exists());
    }
    permitted(&mut a, &path)
}

#[test]
fn a03_synthetic_legacy_conversion_stops_before_storage() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let old = trial.path().with_file_name("legacy.v11");
    let body = include_bytes!("../../../../../tideline.json");
    let legacy = [OLD_MAGIC, &fingerprint(body), body].concat();
    ok(fs::write(&old, &legacy))?;
    let mut a = issue(&cap)?;
    reopen(&mut a, &old)?;
    for scope in SCOPES {
        during(&mut a, scope, |a| {
            let reason = a.book.as_ref().unwrap().pending_error();
            blocked(a, &trial.path(), &reason);
            Ok(())
        })?;
        assert_eq!(ok(fs::read(&old))?, legacy);
    }
    let b = a.book.as_mut().unwrap();
    enters(|| b.write_mode(&a.editor, &trial.path(), true))?;
    assert!(trial.path().exists());
    assert_eq!(ok(fs::read(&old))?, legacy);
    Ok(())
}

#[cfg(feature = "journal-tests")]
#[test]
fn a04_synthetic_work_plus_real_storage_attempts() -> R<()> {
    use crate::book::journal::State::*;
    use magazine::trials::{Fault, sequence};
    let cap = capture()?;
    for (fault, next, state) in [
        (Fault::Before, None, Retry),
        (Fault::Before, Some(Fault::Inspect), Inspect),
        (Fault::Created, None, Incomplete),
        (Fault::Partial, None, Frozen),
    ] {
        let mut a = issue(&cap)?;
        let trial = Trial::new()?;
        let path = trial.path();
        save(&mut a, &path)?;
        let b = a.book.as_mut().unwrap();
        b.work.optional.insert("optional/trial".into(), vec![2]);
        assert!(sequence(fault, next, || b.save(&a.editor, false)).is_err());
        assert!(b.disk.storage.attempt_state() == Some(state));
        let disk = ok(fs::read(&path))?;
        let backup = path.with_extension("v11.bak");
        let prior = fs::read(&backup).ok();
        for scope in SCOPES {
            during(&mut a, scope, |a| check_attempt(a, &path))?;
            assert_eq!(ok(fs::read(&path))?, disk);
            assert_eq!(fs::read(&backup).ok(), prior);
            assert!(a.book.as_ref().unwrap().disk.storage.attempt_state() == Some(state));
        }
        if state == Incomplete {
            let b = a.book.as_mut().unwrap();
            enters(|| b.finish_backup(&a.editor))?;
            assert!(!b.disk.storage.incomplete());
        }
    }
    Ok(())
}
#[cfg(feature = "journal-tests")]
fn check_attempt(a: &mut App, path: &Path) -> R<()> {
    assert_eq!(status(a), "Check save");
    let old = workspace_pixels(a)?;
    a.bar.report = "Saved a new copy. Earlier result".into();
    assert!(old == workspace_pixels(a)?);
    a.bar.report.clear();
    let b = a.book.as_ref().unwrap();
    let reason = b.pending_message().unwrap();
    let warning = match b.disk.storage.attempt_state().unwrap() {
        crate::book::journal::State::Retry => "needs a retry",
        crate::book::journal::State::Inspect => "needs checking",
        crate::book::journal::State::Incomplete => "still incomplete",
        crate::book::journal::State::Frozen => "original file is blocked",
    };
    assert!(reason.starts_with("Edit pending") && reason.contains(warning));
    blocked(a, &path.with_file_name("copy.v11"), &reason);
    Ok(())
}

fn check_display(a: &mut App, path: &Path) {
    for display in [None, Some("Édition en attente")] {
        workspace::edit_status::with_display(display, || {
            blocked(
                a,
                &path.with_file_name("copy.v11"),
                display.unwrap_or("Edit pending"),
            )
        });
    }
}

// Positive controls on the very same publication after the projection ends.
// Test answers are consumed by real prompts. A leftover answer fails the next
// replies() or without_prompts() call.
fn enters<T>(run: impl FnOnce() -> R<T>) -> R<T> {
    let before = STORAGE_ENTRIES.get();
    let result = run()?;
    assert!(STORAGE_ENTRIES.get() > before);
    Ok(result)
}
fn permitted(a: &mut App, path: &Path) -> R<()> {
    let b = a.book.as_mut().unwrap();
    assert!(enters(|| b.save(&a.editor, false))?);
    enters(|| b.write(&a.editor, path))?;
    let copy = path.with_file_name("copy.v11");
    enters(|| b.write_mode(&a.editor, &copy, true))?;
    let rescue = path.with_file_name("rescue.v11");
    b.disk.recovering = true;
    enters(|| b.write(&a.editor, &rescue))?;
    let first = path.with_file_name("first.v11");
    dialogs::replies([("save", first.to_str().unwrap())]);
    assert!(enters(|| b.save(&a.editor, true))?);
    assert_eq!(b.disk.path.as_ref(), Some(&first));
    assert!(b.close(&a.editor)?);
    dialogs::replies([("open", path.to_str().unwrap())]);
    dialogs::open_dialog(b, &mut a.editor, (&mut a.view, &a.docks))?;
    assert_eq!(b.disk.path.as_deref(), Some(path));
    enters(|| a.execute(Do::Save))?;
    enters(|| shortcut(a, "s"))?;
    let second = path.with_file_name("second.v11");
    dialogs::replies([("save", second.to_str().unwrap())]);
    enters(|| a.execute(Do::SaveAs))?;
    assert_eq!(a.book.as_ref().unwrap().disk.path.as_ref(), Some(&second));
    dialogs::replies([("open", copy.to_str().unwrap())]);
    a.execute(Do::Open)?;
    assert_eq!(a.book.as_ref().unwrap().disk.path.as_ref(), Some(&copy));
    dialogs::replies([("open", rescue.to_str().unwrap())]);
    shortcut(a, "o")?;
    assert_eq!(a.book.as_ref().unwrap().disk.path.as_ref(), Some(&rescue));
    dialogs::without_prompts(|| ());
    Ok(())
}

#[cfg(feature = "journal-tests")]
#[test]
fn live05_two_warnings_and_all_storage_guards() -> R<()> {
    use magazine::trials::Fault;
    let cap = capture()?;
    for faults in [
        (Fault::Before, None),
        (Fault::Before, Some(Fault::Inspect)),
        (Fault::Created, None),
        (Fault::Partial, None),
    ] {
        for scope in SCOPES {
            live_storage(&cap, scope, faults)?;
        }
    }
    Ok(())
}

#[cfg(feature = "journal-tests")]
fn live_storage(
    cap: &Capture,
    scope: Scope,
    faults: (magazine::trials::Fault, Option<magazine::trials::Fault>),
) -> R<()> {
    use crate::editing::interruption::{Point, stop};
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(cap)?;
    linked(&mut a, &path)?;
    let b = a.book.as_mut().unwrap();
    // Settle this edit, then interrupt a separate write before the next one.
    b.publish(&a.editor)?;
    b.work.optional.insert("optional/trial".into(), vec![2]);
    assert!(magazine::trials::sequence(faults.0, faults.1, || b.save(&a.editor, false)).is_err());
    let state = b.disk.storage.attempt_state();
    let disk = ok(fs::read(&path))?;
    let backup = path.with_extension("v11.bak");
    let prior = fs::read(&backup).ok();
    b.prepare_flow(&mut a.editor)?;
    a.editor.show_slot(0)?;
    a.editor.select_all()?;
    a.editor.paste("Hello")?;
    match scope {
        Scope::Unadopted => crate::editing::interruption::refuse_release(|| b.publish(&a.editor)),
        Scope::Partial => stop(Point::AfterFlow, || b.publish(&a.editor)),
        Scope::Uncertain => stop(Point::ConfirmBatch, || b.publish(&a.editor)),
    }
    assert_eq!(b.recovery_scope(), Some(scope));
    without_storage(|| check_attempt(&mut a, &path))
        .map_err(|err| format!("warning {scope:?} {err}"))?;
    without_storage(|| check_display(&mut a, &path));
    if scope != Scope::Uncertain {
        without_storage(|| retry(&mut a))?;
    }
    assert_eq!(ok(fs::read(&path))?, disk);
    assert_eq!(fs::read(&backup).ok(), prior);
    assert!(a.book.as_ref().unwrap().disk.storage.attempt_state() == state);
    Ok(())
}
