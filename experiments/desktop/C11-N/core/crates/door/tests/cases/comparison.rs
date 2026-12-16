//! Verify consumed sources and raw trial evidence before normalization.
//! Used by: Door's test program through the private trial module.
use super::{Identity, Input, SourceName, project_sources};

#[test]
fn grouped_sources_keep_only_consumed_answers_and_refuse_unknowns() {
    assert_eq!(project_sources(&[]), Ok(vec![]));
    assert_eq!(
        project_sources(&[Input::Title, Input::Title]),
        Ok(vec![SourceName::Thing(Identity::PROJECT)])
    );
    assert_eq!(
        project_sources(&[Input::Title, Input::Outside([0; 32]), Input::Title]),
        Err(2)
    );
}

#[test]
fn grouped_comparison_names_first_missing_extra_or_changed_member() -> Result<(), String> {
    use super::{Comparison, GroupTrialError::DifferentMember, TrialOutcome};
    use crate::{Capture, DraftChange};
    let book = Capture::open(std::path::Path::new("../record/tests/fixtures/atlas.bin"))
        .map_err(|e| format!("{e:?}"))?;
    let decision = book
        .decision(book.revision().ok_or("revision")?)
        .map_err(|e| format!("{e:?}"))?;
    let group = book.group(decision).map_err(|e| format!("{e:?}"))?;
    let group = group
        .apply(DraftChange::SetTitle("Atlas".into()))
        .map_err(|e| format!("{e:?}"))?;
    let group = group
        .apply(DraftChange::SetTitle("Menu".into()))
        .map_err(|e| format!("{e:?}"))?;
    let members = group.members();
    let writes = members.last().ok_or("member")?.writes();
    let ready = TrialOutcome::Ready(writes.to_vec());
    let start = || {
        let mut check = Comparison::default();
        check.observe(members, &[], &[]);
        check
    };
    let missing = start();
    assert!(matches!(
        missing.finish(members, &ready),
        Err(DifferentMember(2))
    ));
    let mut wrong_write = start();
    wrong_write.observe(members, &[], &[]);
    wrong_write.observe(members, &[], &[]);
    assert!(matches!(
        wrong_write.finish(members, &ready),
        Err(DifferentMember(2))
    ));
    let mut wrong_read = start();
    wrong_read.observe(members, writes, &[Identity::PROJECT]);
    assert!(matches!(
        wrong_read.finish(members, &ready),
        Err(DifferentMember(2))
    ));
    let mut extra = start();
    extra.observe(members, writes, &[]);
    extra.observe(members, &[], &[]);
    assert!(matches!(
        extra.finish(members, &ready),
        Err(DifferentMember(3))
    ));
    Ok(())
}
