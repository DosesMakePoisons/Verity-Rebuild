//! Ask Record about the exact selected edits on an existing project.
//! Used by: Door proposal trials.
use super::super::files;
use super::{Check, ok, open, project, proposal::menu_on};
use verity_document::Direction;
use verity_door::{Group, GroupTrialError as Error, Question, Replay};
use verity_record::TrialOutcome;

#[test]
fn grouped_saved_menu_rebinds_creations_and_keeps_only_selected_effects() -> Check {
    let path = files("atlas");
    let bytes = ok(std::fs::read(&path))?;
    let (book, base) = open(&path)?;
    let mut decision = ok(book.decision(base))?;
    let title = ok(book.ask(base, Replay::Complete, Question::Title))?;
    ok(decision.use_answer(&title))?;
    let proposal = menu_on(ok(book.group(decision))?)?;
    let mut accepted = 0usize;
    for mask in 0_u8..32 {
        let picks = [1, 2, 4, 8, 16].map(|bit| mask & bit != 0);
        let [_, soups, style, link, name] = picks;
        let picked = proposal.select(Some(&book), &[], &picks);
        if (link && (!soups || !style)) || (name && !soups) {
            assert!(picked.is_err());
            continue;
        }
        let preview = ok(picked)?.finish();
        assert_eq!(preview.inputs(), proposal.preview().inputs());
        let trial = ok(preview.trial_group(&path, 1, Some(512)))?;
        assert_eq!(trial.state.report, *book.report());
        accepted = accepted.saturating_add(1);
        if mask == 0 {
            assert_eq!(trial.outcome, TrialOutcome::NothingToAdd);
            continue;
        }
        let TrialOutcome::Ready(saved) = trial.outcome else {
            return Err("not admitted".into());
        };
        let expected = apply_members(trial.state.document.clone(), preview.members())?;
        assert_eq!(
            ok(trial.state.document.replay(&saved, Direction::Forward))?,
            expected
        );
    }
    assert_eq!(accepted, 16);
    assert_eq!(ok(std::fs::read(&path))?, bytes);
    Ok(())
}

#[test]
fn grouped_trial_does_not_lose_external_or_empty_result_dependencies() -> Check {
    let path = files("atlas");
    let unsaved = menu_on(ok(Group::new(project()?))?)?;
    assert!(matches!(
        unsaved.preview().trial_group(&path, 1, None),
        Err(Error::Unsaved)
    ));
    let (book, base) = open(&path)?;
    let mut decision = ok(book.decision(base))?;
    let title = ok(book.ask(base, Replay::Complete, Question::Title))?;
    ok(decision.use_answer(&title))?;
    let mut external = ok(book.group(decision.clone()))?;
    external.use_outside(b"image");
    let proposal = menu_on(external)?;
    let picked =
        ok(proposal.select(Some(&book), &[b"image"], &[false, true, true, true, false]))?.finish();
    assert!(matches!(
        picked.trial_group(&path, 1, None),
        Err(Error::UnsupportedInput(2))
    ));
    let count = ok(book.ask(base, Replay::Complete, Question::CountFormatUsers(&[])))?;
    ok(decision.use_answer(&count))?;
    let preview = menu_on(ok(book.group(decision))?)?;
    assert!(matches!(
        preview.preview().trial_group(&path, 1, None),
        Err(Error::UnsupportedInput(2))
    ));
    Ok(())
}

fn apply_members(
    mut document: verity_document::Document,
    members: &[verity_door::Member],
) -> Result<verity_document::Document, String> {
    for member in members {
        if let verity_document::Outcome::Done(next, _, _) =
            ok(document.apply(member.command().clone()))?
        {
            document = next;
        }
    }
    Ok(document)
}
