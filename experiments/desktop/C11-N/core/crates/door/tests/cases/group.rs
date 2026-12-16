//! Check private group evidence against independent Document execution.
//! Used by: the Door integration cases.
use super::{
    Check, DraftError, Edit, Facts, FailedMember, Identity, Question, ReadError, Refusal, docket,
    fixture, format, id, length, ok, open, page, project,
};
use verity_document::{Change, Direction, Document, Outcome, PageFormat, Write};
use verity_door::{Group, Input, ReadSource};

#[test]
fn new_group_preserves_every_effect_in_order_including_removal() -> Check {
    let group = ok(Group::new(project()?))?;
    let group = ok(group.apply(Edit::SetTitle("Menu".into())))?;
    let group = ok(group.apply(Edit::SetAuthor("Anne".into())))?;
    let group = ok(group.apply(Edit::SetLanguage("fr".into())))?;
    let group = ok(group.apply(Edit::AddDocket(docket("Drinks"), 1)))?;
    let d = ok(group.draft().made(4, 1))?;
    let group = ok(group.apply(Edit::RenameDocket(&d, "Wine".into())))?;
    let group = ok(group.apply(Edit::MoveDocket(&d, 0)))?;
    let group = ok(group.apply(Edit::AddPage(&d, 0, page()?)))?;
    let p = ok(group.draft().made(7, 1))?;
    let group = ok(group.apply(Edit::DeletePage(&p)))?;
    let group = ok(group.apply(Edit::DeleteDocket(&d)))?;
    let last = group.draft().state();
    assert_eq!(group.members().len(), 9);
    let preview = group.finish();
    assert_eq!(preview.start(), Some(&project()?));
    assert_eq!(preview.report(), None);
    assert_eq!(preview.inputs(), &[]);
    assert_eq!(preview.state(), &last);
    assert_eq!(last.done(), 8);
    let commands = [
        Change::SetTitle("Menu".into()),
        Change::SetAuthor("Anne".into()),
        Change::SetLanguage("fr".into()),
        Change::AddDocket(docket("Drinks"), 1),
        Change::RenameDocket(id(3)?, "Wine".into()),
        Change::MoveDocket(id(3)?, 0),
        Change::AddPage(id(3)?, 0, page()?),
        Change::DeletePage(id(4)?),
        Change::DeleteDocket(id(3)?),
    ];
    assert_eq!(preview.members().len(), commands.len());
    let start = ok(Document::new(project()?))?;
    let mut doc = start.clone();
    let mut all = Vec::new();
    for (member, command) in preview.members().iter().zip(commands) {
        assert_eq!(member.command(), &command);
        assert!(member.reads().is_empty());
        match ok(doc.apply(command))? {
            Outcome::NothingToDo => assert!(member.writes().is_empty()),
            Outcome::Done(next, writes, _) => {
                assert_eq!(member.writes(), writes);
                all.extend(writes);
                doc = next;
            }
        }
    }
    assert!(preview.writes().eq(&all));
    assert_eq!(ok(start.replay(&all, Direction::Forward))?, doc);
    assert_eq!(
        ok(doc.replay(&all, Direction::Backward))?.snapshot().rows,
        start.snapshot().rows
    );
    Ok(())
}

#[test]
fn separate_explicit_decisions_from_saved_and_created_format_reads() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let mut decision = ok(capture.decision(base))?;
    decision.use_outside(b"photo");
    let group = ok(capture.group(decision))?;
    let pages = [ok(group.draft().original(id(4)?))?];
    let style = ok(group.draft().original(id(8)?))?;
    let original = ok(group.draft().original(id(7)?))?;
    let group = ok(group.apply(Edit::HideOriginal(&original, true)))?;
    let group = ok(group.apply(Edit::VaryFormat(&style, &pages, format()?)))?;
    let first = ok(group.draft().made(2, 1))?;
    let width = PageFormat {
        border_width: length(89)?,
    };
    let group = ok(group.apply(Edit::SetFormat(&first, width)))?;
    let group = ok(group.apply(Edit::VaryFormat(&first, &pages, format()?)))?;
    let second = ok(group.draft().made(4, 1))?;
    let ids = [ok(group.draft().resolve(&second))?];
    let now = group.draft().state();
    assert_eq!(
        group.draft().ask(&now, Question::FormatUsers(&ids)),
        Ok(Facts::Users(vec![(id(4)?, id(26)?)]))
    );
    let preview = group.finish();
    assert_eq!(preview.state().base(), Some(base));
    assert_eq!(preview.start(), None);
    assert_eq!(preview.report(), Some(capture.report()));
    assert_eq!(
        preview.inputs(),
        &[Input::Outside(verity_record::fingerprint(b"photo"))]
    );
    let [hide, vary, edit, again] = preview.members() else {
        return Err("member count".into());
    };
    assert_eq!(hide.command(), &Change::HideOriginal(id(7)?, true));
    assert_eq!(vary.reads(), &[ReadSource::Opening(id(8)?)]);
    assert_eq!(edit.command(), &Change::SetFormat(id(25)?, width));
    assert_eq!(again.reads(), &[ReadSource::Created(id(25)?)]);
    assert_eq!(
        preview
            .writes()
            .filter(|w| matches!(w, Write::Made(_)))
            .count(),
        2
    );
    Ok(())
}

#[test]
fn refused_late_member_ends_the_group_without_spending_a_number() -> Check {
    let (capture, base) = open(&fixture("shared"))?;
    let begin = || ok(capture.group(ok(capture.decision(base))?));
    let group = ok(begin()?.apply(Edit::MakeFormat(format()?)))?;
    let group = ok(group.apply(Edit::SetTitle("Food".into())))?;
    let group = ok(group.apply(Edit::SetTitle("Food".into())))?;
    let d = ok(group.draft().original(Identity::STARTING_DOCKET))?;
    assert_eq!(
        group.apply(Edit::DeleteDocket(&d)).err(),
        Some(FailedMember {
            number: 4,
            cause: DraftError::Document(Refusal::DocketNotEmpty(Identity::STARTING_DOCKET))
        })
    );
    let fresh = ok(begin()?.apply(Edit::MakeFormat(format()?)))?;
    assert_eq!(
        fresh.draft().resolve(&ok(fresh.draft().made(1, 1))?),
        Ok(id(25)?)
    );
    let (other, _) = open(&fixture("reordered"))?;
    assert_eq!(
        other.group(ok(capture.decision(base))?).err(),
        Some(ReadError::DifferentRevision)
    );
    Ok(())
}

#[test]
fn no_op_and_cancelled_sequences_remain_distinct_for_record() -> Check {
    let group = ok(Group::new(project()?))?;
    let blank = group.finish();
    assert_eq!(blank.members().len(), 0);
    assert_eq!(blank.writes().count(), 0);
    let group = ok(Group::new(project()?))?;
    let group = ok(group.apply(Edit::SetTitle("Menu".into())))?;
    assert_eq!(group.draft().state().done(), 0);
    let group = ok(group.apply(Edit::SetTitle("Drinks".into())))?;
    let group = ok(group.apply(Edit::SetTitle("Menu".into())))?;
    let preview = group.finish();
    assert_eq!(preview.members().len(), 3);
    assert_eq!(preview.state().done(), 2);
    assert_eq!(preview.writes().count(), 2);
    let doc = ok(Document::new(project()?))?;
    let writes = preview.writes().cloned().collect::<Vec<_>>();
    assert_eq!(ok(doc.replay(&writes, Direction::Forward))?, doc);
    Ok(())
}
