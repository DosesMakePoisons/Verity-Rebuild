// Append this test to Record's append/tests.rs only in a disposable copy.
// It enters the existing private judge, without invoking any disk writer.
#[test]
fn draft_r1_probe() -> Result<(), String> {
    use super::{Judgment, judge, split};
    use crate::{NotYetBuilt, SourceName, TitleEdit, append_wire, open_file};
    use std::path::Path;
    use verity_document::{Change, Direction, DocketFacts, Facing, Identity, Outcome};

    let open = |path: &str| {
        open_file(Path::new(path))
            .map(|inspection| split(inspection).1)
            .map_err(|e| format!("{e:?}"))
    };
    let start = open("tests/fixtures/atlas.bin")?;
    let ordinary = TitleEdit {
        expected: start.report.state_at.ok_or("head")?,
        actor: 1,
        time: None,
        title: "New".into(),
        worked_from: vec![SourceName::Thing(Identity::PROJECT)],
        given: vec![],
    };
    assert!(matches!(
        judge(&start, ordinary.clone()),
        Ok(Judgment::Append { .. })
    ));
    let mut without_source = ordinary.clone();
    without_source.worked_from.clear();
    assert!(matches!(
        judge(&start, without_source),
        Ok(Judgment::Inspect(NotYetBuilt::MetadataOutsideReader))
    ));
    let mut supplied = ordinary.clone();
    supplied.given.push(("menu".into(), vec![1, 2, 3]));
    assert!(matches!(
        judge(&start, supplied),
        Ok(Judgment::Inspect(NotYetBuilt::MetadataOutsideReader))
    ));
    let mut unchanged = ordinary.clone();
    unchanged.title = "Atlas".into();
    assert!(matches!(judge(&start, unchanged), Ok(Judgment::Nothing)));
    let next = open("../door/tests/fixtures/applied.bin")?;
    let mut edit = ordinary.clone();
    edit.expected = next.report.state_at.ok_or("second head")?;
    edit.title = "Third".into();
    assert!(matches!(
        judge(&next, edit),
        Ok(Judgment::Inspect(NotYetBuilt::StartingFileRequired))
    ));
    let prefix = open("../door/tests/fixtures/after-edit.bin")?;
    let mut edit = ordinary.clone();
    edit.expected = prefix.report.state_at.ok_or("prefix")?;
    assert!(matches!(
        judge(&prefix, edit),
        Ok(Judgment::Inspect(NotYetBuilt::UnprovedHistory { .. }))
    ));
    let damaged = open("../door/tests/fixtures/damaged.bin")?;
    let mut edit = ordinary.clone();
    edit.expected = damaged.report.state_at.ok_or("recovered")?;
    assert!(matches!(
        judge(&damaged, edit),
        Err((RecordRefusal::WordNeeded, _))
    ));
    println!(
        "R1: ordinary title accepted for append, no-op, two metadata limits, second save, prefix and damage checked."
    );

    let create = Change::AddDocket(
        DocketFacts {
            name: "Second".into(),
            facing: Facing::Single,
            first_number: 1,
        },
        1,
    );
    let original = &start.document;
    let Ok(Outcome::Done(after, writes, _)) = original.apply(create.clone()) else {
        return Err("cannot add docket".into());
    };
    assert!(append_wire::change(&start, 1, None, &writes, vec![], vec![]).is_none());
    assert!(append_wire::title_size(Some(905), &writes).is_none());
    let prior = after
        .replay(&writes, Direction::Backward)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(prior.snapshot().rows, original.snapshot().rows);
    assert_eq!(original.snapshot().counter, 2);
    assert_eq!(prior.snapshot().counter, 3);
    assert_ne!(&prior, original);
    let Ok(Outcome::Done(later, _, _)) = prior.apply(create) else {
        return Err("cannot add after undo".into());
    };
    assert_eq!(later.snapshot().counter, 4);
    let again = prior
        .replay(&writes, Direction::Forward)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(again, after);
    println!(
        "R1: add docket is valid, title encoder and size estimator decline. Undo restores rows with ceiling 3, next allocation 4. Forward replay restores exact document."
    );
    Ok(())
}
