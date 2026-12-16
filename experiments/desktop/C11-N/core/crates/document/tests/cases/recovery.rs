//! Recovery boundaries for Gen 5, Gen 12 and the saved fields of decision 39.

use super::pages::{done, id, length, start};
use verity_document::{
    Broken, Change, Direction, Document, Finding, Own, PageFormat, Refusal, ReplayError, Row,
    Snapshot, Write,
};

fn has_finding(snapshot: Snapshot, kind: Broken, number: u64) -> Result<(), String> {
    let findings = Document::open(snapshot)
        .err()
        .ok_or("accepted invalid snapshot")?;
    assert!(
        findings.contains(&Finding {
            part: "document",
            kind,
            things: vec![id(number)?]
        }),
        "{findings:?}"
    );
    Ok(())
}

#[test]
fn a_removed_reference_keeps_the_binding_first_made_in_the_group() -> Result<(), String> {
    let (document, _) = done(&start()?, Change::AddAsset([1; 32], String::new()))?;
    let (document, _) = done(&document, Change::AddAsset([2; 32], String::new()))?;
    let before = document.snapshot();
    let reference = Row {
        id: id(5)?,
        own: Own::Original {
            asset: id(3)?,
            hidden: false,
        },
        order: vec![],
    };
    let unrelated = Row {
        id: reference.id,
        own: Own::Format {
            original: None,
            definition: PageFormat {
                border_width: length(1)?,
            },
        },
        order: vec![],
    };
    let mut after = before.clone();
    after.counter = reference.id.value();
    for (asset, expected) in [
        (id(3)?, Ok(after)),
        (
            id(4)?,
            Err(ReplayError::Refused(Refusal::DoesNotFit(reference.id))),
        ),
    ] {
        let restored = Row {
            id: reference.id,
            own: Own::Original {
                asset,
                hidden: true,
            },
            order: vec![],
        };
        let writes = [
            Write::Made(reference.clone()),
            Write::Removed(reference.clone()),
            Write::Made(unrelated.clone()),
            Write::Removed(unrelated.clone()),
            Write::Made(restored.clone()),
            Write::Removed(restored),
        ];
        for direction in [Direction::Forward, Direction::Backward] {
            let result = document.replay(&writes, direction);
            assert_eq!(result.map(|trial| trial.snapshot()), expected);
            assert_eq!(document.snapshot(), before);
        }
    }
    Ok(())
}

#[test]
fn making_into_a_vacancy_can_change_kind_but_an_own_write_cannot() -> Result<(), String> {
    let (document, _) = done(&start()?, Change::AddAsset([1; 32], String::new()))?;
    let asset = document.row(id(3)?).ok_or("asset")?.to_row();
    let working = Row {
        id: asset.id,
        own: Own::Format {
            original: None,
            definition: PageFormat {
                border_width: length(2)?,
            },
        },
        order: vec![],
    };
    let mut saved = document.snapshot();
    let row = saved
        .rows
        .iter_mut()
        .find(|row| row.id == asset.id)
        .ok_or("asset")?;
    row.clone_from(&working);
    let changed = Document::open(saved).map_err(|error| format!("{error:?}"))?;
    let writes = [Write::Removed(asset.clone()), Write::Made(working.clone())];
    assert_eq!(
        document.replay(&writes, Direction::Forward),
        Ok(changed.clone())
    );
    assert_eq!(
        changed.replay(&writes, Direction::Backward),
        Ok(document.clone())
    );
    let own = [Write::Own {
        id: asset.id,
        earlier: asset.own,
        new: working.own,
    }];
    let refusal = Err(ReplayError::Refused(Refusal::DoesNotFit(asset.id)));
    assert_eq!(document.replay(&own, Direction::Forward), refusal);
    assert_eq!(changed.replay(&own, Direction::Backward), refusal);
    Ok(())
}

#[test]
fn working_original_is_checked_against_the_preceding_write_in_each_direction() -> Result<(), String>
{
    let (document, _) = done(&start()?, Change::AddAsset([4; 32], String::new()))?;
    let definition = PageFormat {
        border_width: length(2)?,
    };
    let (document, _) = done(&document, Change::ImportFormat(id(3)?, definition))?;
    let working = document.row(id(5)?).ok_or("working format")?;
    let detached = Own::Format {
        original: None,
        definition,
    };
    let detach = Write::Own {
        id: working.id,
        earlier: working.own.clone(),
        new: detached.clone(),
    };
    let restore = Write::Own {
        id: working.id,
        earlier: detached,
        new: working.own.clone(),
    };
    let group = [detach.clone(), restore.clone()];
    let before = document.snapshot();
    let missing = Row {
        id: id(90)?,
        own: working.own.clone(),
        order: vec![],
    };
    for direction in [Direction::Forward, Direction::Backward] {
        assert_eq!(document.replay(&group, direction), Ok(document.clone()));
        let wrong = match direction {
            Direction::Forward => vec![
                detach.clone(),
                restore.clone(),
                Write::Removed(missing.clone()),
                detach.clone(),
            ],
            Direction::Backward => vec![
                restore.clone(),
                Write::Made(missing.clone()),
                detach.clone(),
                restore.clone(),
            ],
        };
        assert_eq!(
            document.replay(&wrong, direction),
            Err(ReplayError::Refused(Refusal::DoesNotFit(missing.id)))
        );
        assert_eq!(document.snapshot(), before);
    }
    Ok(())
}

#[test]
fn reject_individual_reserved_row_and_counter_faults() -> Result<(), String> {
    let saved = start()?.snapshot();
    let mut trial = saved.clone();
    trial.counter = u64::MAX;
    has_finding(trial, Broken::IdentityOutOfRange, 0)?;
    let mut trial = saved.clone();
    trial.rows.retain(|row| row.id.value() != 0);
    has_finding(trial, Broken::IdentityOutOfRange, 0)?;
    let asset = Own::Asset {
        fingerprint: [1; 32],
        label: String::new(),
    };
    let mut trial = saved.clone();
    trial
        .rows
        .iter_mut()
        .find(|row| row.id.value() == 1)
        .ok_or("docket")?
        .own = asset.clone();
    has_finding(trial, Broken::IdentityOutOfRange, 1)?;
    let mut trial = saved.clone();
    trial.rows.push(Row {
        id: id(3)?,
        own: asset,
        order: vec![],
    });
    has_finding(trial, Broken::IdentityOutOfRange, 3)?;
    let mut trial = saved;
    trial
        .rows
        .iter_mut()
        .find(|row| row.id.value() == 2)
        .ok_or("base style")?
        .order
        .push(id(1)?);
    has_finding(trial, Broken::DataNotOfType, 2)
}

#[test]
fn replay_refuses_an_unknown_list_or_a_list_on_a_style() -> Result<(), String> {
    let document = start()?;
    for (number, list) in [(0, 2), (2, 1)] {
        let splice = Write::List {
            id: id(number)?,
            list,
            place: 0,
            earlier: vec![],
            new: vec![],
        };
        assert_eq!(
            document.replay(&[splice], Direction::Forward),
            Err(ReplayError::Refused(Refusal::DoesNotFit(id(number)?)))
        );
    }
    Ok(())
}

#[test]
fn negative_saved_format_is_reported_after_the_last_write() -> Result<(), String> {
    let document = start()?;
    let write = Write::Made(Row {
        id: id(4)?,
        own: Own::Format {
            original: None,
            definition: PageFormat {
                border_width: length(-1)?,
            },
        },
        order: vec![],
    });
    assert_eq!(
        document.replay(&[write], Direction::Forward),
        Err(ReplayError::Broken(vec![Finding {
            part: "document",
            kind: Broken::OutOfRange,
            things: vec![id(4)?]
        }]))
    );
    assert_eq!(document.snapshot().counter, 2);
    Ok(())
}

#[test]
fn each_diagnostic_name_has_one_nonempty_sentence() -> Result<(), String> {
    use std::collections::BTreeMap;
    let one = id(1)?;
    let refusals = [
        Refusal::NoSuchThing(one),
        Refusal::WrongKind(one),
        Refusal::IdentitiesUsedUp,
        Refusal::LimitPassed("name"),
        Refusal::CharacterNotAllowed(None),
        Refusal::NameNotAllowed(None),
        Refusal::SizeNotPositive(None),
        Refusal::FormatOutOfRange(None),
        Refusal::PlaceOutOfRange(one),
        Refusal::NameTaken(one),
        Refusal::BytesAlreadyHeld(one),
        Refusal::AlwaysKept(one),
        Refusal::DocketNotEmpty(one),
        Refusal::DoesNotFit(one),
        Refusal::FormatNotUsed(one),
        Refusal::WorkingFault,
    ];
    let findings = [
        Broken::IdentityTwice,
        Broken::IdentityOutOfRange,
        Broken::InNoList,
        Broken::PointsToNothing,
        Broken::PointsToWrongKind,
        Broken::InTwoLists,
        Broken::NameTwice,
        Broken::NameNotAllowed,
        Broken::BytesAlreadyHeld,
        Broken::CharacterNotAllowed,
        Broken::SizeNotPositive,
        Broken::NoDocket,
        Broken::NoBaseStyle,
        Broken::BasisNotAllowed,
        Broken::OutOfRange,
        Broken::DataNotOfType,
    ];
    let mut by_name = BTreeMap::new();
    let mut by_sentence = BTreeMap::new();
    let values = refusals
        .into_iter()
        .map(|row| (row.name(), row.sentence()))
        .chain(
            findings
                .into_iter()
                .map(|broken| (broken.name(), broken.sentence())),
        );
    for (name, sentence) in values {
        assert!(!sentence.is_empty(), "{name}");
        assert_eq!(*by_name.entry(name).or_insert(sentence), sentence);
        assert_eq!(*by_sentence.entry(sentence).or_insert(name), name);
    }
    assert_eq!(
        Refusal::LimitPassed("plain_text").limit(),
        Some("plain_text")
    );
    assert_eq!(Refusal::NoSuchThing(one).limit(), None);
    Ok(())
}

#[test]
fn row_removal_matches_its_own_fields_and_order_in_both_directions() -> Result<(), String> {
    let document = start()?;
    let project = document.row(id(0)?).ok_or("project")?.to_row();
    let mut changed_order = project.clone();
    changed_order.order.clear();
    let mut changed_own = project;
    let Own::Project(facts) = &mut changed_own.own else {
        return Err("project facts".into());
    };
    facts.author = "Different".into();
    for row in [changed_order, changed_own] {
        let expected = Err(ReplayError::Refused(Refusal::DoesNotFit(row.id)));
        assert_eq!(
            document.replay(&[Write::Removed(row.clone())], Direction::Forward),
            expected
        );
        assert_eq!(
            document.replay(&[Write::Made(row)], Direction::Backward),
            expected
        );
    }
    Ok(())
}

#[test]
fn the_project_docket_and_base_style_require_their_reserved_kinds_at_their_reserved_ids()
-> Result<(), String> {
    let original = start()?.snapshot();
    let mut wrong_style = original.clone();
    let base = wrong_style
        .rows
        .iter_mut()
        .find(|row| row.id.value() == 2)
        .ok_or("base")?;
    base.own = Own::Asset {
        fingerprint: [3; 32],
        label: String::new(),
    };
    has_finding(wrong_style, Broken::NoBaseStyle, 0)?;
    let mut misplaced = original;
    let project = misplaced.rows.first_mut().ok_or("project")?;
    project.id = id(4)?;
    misplaced.counter = 4;
    has_finding(misplaced, Broken::NoDocket, 0)?;
    Ok(())
}
