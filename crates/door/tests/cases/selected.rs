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

#[test]
fn memory_partial_selections_derive_each_project_write_from_the_selected_prefix() -> Check {
    use verity_door::{Choice, DraftChange as Edit};
    let path = files("atlas");
    let (book, base) = open(&path)?;
    let mut group = ok(book.group(ok(book.decision(base))?))?;
    let heading = "Soup ".repeat(300);
    for edit in [
        Edit::SetTitle(heading.clone()),
        Edit::SetLanguage("de".into()),
        Edit::SetTitle(heading),
        Edit::SetAuthor("Ada".into()),
        Edit::SetTitle("Atlas".into()),
    ] {
        group = ok(group.apply(edit))?;
    }
    let choices = (1..=5)
        .map(|through| Choice {
            label: format!("Step {through}"),
            through,
            requires: vec![],
        })
        .collect();
    let proposal = ok(group.finish().propose(choices))?;
    let opening = ok(verity_record::open_file(&path))?.document;
    for mask in 0_u8..32 {
        let picks = [1, 2, 4, 8, 16].map(|bit| mask & bit != 0);
        let picked = ok(proposal.select(Some(&book), &[], &picks))?.finish();
        let (expected, raw) = selected_effects(&opening, proposal.preview().members(), picks)?;
        let mut seen = Vec::new();
        picked.visit_writes(|write| seen.push(write.clone()));
        assert_eq!(seen, raw, "mask {mask}");
        let outcome = ok(picked.trial_group(&path, 1, None))?.outcome;
        let actual = match outcome {
            TrialOutcome::NothingToAdd => opening.clone(),
            TrialOutcome::Ready(writes) => ok(opening.replay(&writes, Direction::Forward))?,
            TrialOutcome::InspectionOnly(reason) => return Err(format!("mask {mask} {reason:?}")),
        };
        assert_eq!(actual, expected, "mask {mask}");
    }
    Ok(())
}

fn selected_effects(
    opening: &verity_document::Document,
    members: &[verity_door::Member],
    picks: [bool; 5],
) -> Result<(verity_document::Document, Vec<verity_document::Write>), String> {
    let mut expected = opening.clone();
    let mut raw = Vec::new();
    for (member, _) in members.iter().zip(picks).filter(|(_, take)| *take) {
        let outcome = ok(expected.apply(member.command().clone()))?;
        if let verity_document::Outcome::Done(next, writes, _) = outcome {
            expected = next;
            raw.extend(writes);
        }
    }
    Ok((expected, raw))
}

#[test]
fn confirmation_publishes_only_the_rebound_menu_and_reopens_its_relationship() -> Check {
    use super::super::confirmation::CopyOfAtlas;
    use super::id;
    use verity_door::{Facts, GroupReview};
    use verity_record::{AppendOutcome, open_file};
    let copy = CopyOfAtlas::new("selected")?;
    let path = &copy.0;
    let (book, base) = open(path)?;
    let proposal = menu_on(ok(book.group(ok(book.decision(base))?))?)?;
    let picks = [false, true, true, true, true];
    let preview = ok(proposal.select(Some(&book), &[], &picks))?.finish();
    let before = ok(open_file(path))?;
    let expected = apply_members(before.document, preview.members())?;
    let GroupReview::Ready(review) = ok(preview.review_group(path, 1, None))? else {
        return Err("expected menu review".into());
    };
    let effects = review.writes().to_vec();
    let AppendOutcome::Accepted { change, writes, .. } = ok(review.confirm())? else {
        return Err("expected menu save".into());
    };
    assert_eq!(writes, effects);
    assert_eq!(change.number, 3);
    assert_eq!(ok(open_file(path))?.document, expected);
    let (saved, head) = open(path)?;
    assert_eq!(head.applied, change);
    assert_eq!(
        ok(saved.ask(head, Replay::Complete, Question::Title))?.facts(),
        &Facts::Title("Soup menu")
    );
    assert_eq!(
        ok(saved.ask(head, Replay::Complete, Question::FormatUsers(&[id(5)?])))?.facts(),
        &Facts::Users(vec![(id(4)?, id(5)?)])
    );
    Ok(())
}
