//! Saved form-one field boundaries through the public physical inspector.
use super::super::{ATLAS, Folder, edit_record, field, part, project};
use super::{check_unsound, malformed_write, third, writes};
use crate::cases::table::Table;
use std::fs;
use verity_record::FieldValue::{self, Bytes, Group, List, Nothing, Text, Whole};
use verity_record::{Coverage, Position, fingerprint, open_file};

fn empty() -> FieldValue {
    List(vec![])
}
// Ruling 6: physical joins also carry the replay result.
fn check_joined(tail: &[u8], applied: bool, findings: &[&str]) {
    let folder = Folder::new("physical-valid");
    let path = folder.path();
    let bytes = [ATLAS, tail].concat();
    fs::write(&path, &bytes).expect("write record");
    let view = open_file(&path).expect("read checked prefix");
    assert_eq!(
        view.coverage,
        if applied {
            Coverage::Current
        } else {
            Coverage::Prefix
        }
    );
    assert_eq!(view.report.last_joined.expect("physical record").number, 3);
    assert_eq!(view.report.verified_end, view.report.captured_len);
    assert_eq!(
        view.report.state_at.expect("checked revision").number,
        if applied { 3 } else { 2 }
    );
    assert_eq!(
        view.report.first_unapplied,
        (!applied).then_some(Position {
            offset: 1337,
            number: Some(3)
        })
    );
    assert_eq!(
        view.report
            .findings
            .iter()
            .map(|f| f.refusal.name)
            .collect::<Vec<_>>(),
        findings
    );
    assert_eq!(fs::read(path).expect("source preserved"), bytes);
}
fn project_own(title: &str) -> FieldValue {
    Group(vec![
        Text(title.into()),
        Text("Ada".into()),
        Text("en".into()),
        empty(),
    ])
}
fn title_write(before: &str, after: &str) -> FieldValue {
    Group(vec![
        Whole(3),
        Whole(0),
        project_own(before),
        project_own(after),
    ])
}
fn with_reads(worked: Vec<FieldValue>) -> Vec<u8> {
    third(
        3,
        writes(vec![title_write("Atlas", "Civil atlas")]),
        empty(),
        List(worked),
    )
}
#[test] // Rec 2
fn worked_from_positive_list_sentinel_and_thing() -> Result<(), String> {
    let mut table = Table::default();
    let name = |id, slot| Group(vec![Whole(id), slot]);
    table.check("list and thing", || {
        check_joined(
            &with_reads(vec![name(0, Whole(1)), name(1, Nothing)]),
            true,
            &[],
        );
    });
    table.check("sentinel", || {
        check_joined(&with_reads(vec![name(0, Whole(0))]), true, &[]);
    });
    table.numbered(
        "source",
        [
            name(1, Whole(0)),
            name(0, Whole(-1)),
            name(1, Whole(-1)),
            name(-1, Nothing),
        ],
        |wrong| {
            check_unsound(&with_reads(vec![wrong]));
        },
    );
    table.check("duplicate sources", || {
        check_unsound(&with_reads(vec![name(0, Whole(1)), name(0, Whole(1))]));
    });
    table.check("barred label", || {
        let wrong_given = List(vec![Group(vec![Text(" barred".into()), Bytes(vec![])])]);
        check_unsound(&third(
            3,
            writes(vec![title_write("Atlas", "World")]),
            wrong_given,
            empty(),
        ));
    });
    table.finish()
}
fn splice(owner: i64, slot: i64, place: i64, new: FieldValue) -> FieldValue {
    Group(vec![
        Whole(4),
        Whole(owner),
        Whole(slot),
        Whole(place),
        empty(),
        List(vec![new]),
    ])
}
#[test] // Rec 3
fn splice_owner_places_and_items_have_separate_shapes() -> Result<(), String> {
    let mut table = Table::default();
    let reading = Group(vec![Whole(7), Nothing]);
    check_joined(
        &malformed_write(splice(1, 2, 0, reading.clone())),
        false,
        &["field_not_supported"],
    );
    check_joined(
        &malformed_write(splice(0, 1, 1, Whole(1))),
        false,
        &["state_broken"],
    );
    table.numbered(
        "list edit",
        [
            splice(-1, 1, 0, Whole(1)),
            splice(0, 1, -1, Whole(1)),
            splice(0, 1, 0, reading),
            splice(1, 2, 0, Whole(7)),
            splice(0, 1, 0, Whole(9_007_199_254_740_992)),
        ],
        |wrong| {
            check_unsound(&malformed_write(wrong));
        },
    );
    table.finish()
}
fn asset_own(label: &str) -> FieldValue {
    Group(vec![
        Bytes(vec![12; 32]),
        Text(label.into()),
        Nothing,
        Text(String::new()),
        empty(),
    ])
}
#[test] // Rec 3
fn own_requires_one_kind_and_both_typed_sides() {
    let own = |id, earlier, new| Group(vec![Whole(3), Whole(id), earlier, new]);
    check_joined(
        &malformed_write(own(5, asset_own("Old"), asset_own("New"))),
        false,
        &["does_not_fit"],
    );
    check_unsound(&malformed_write(own(
        -1,
        asset_own("Old"),
        asset_own("New"),
    )));
    check_unsound(&malformed_write(own(
        5,
        project_own("Atlas"),
        asset_own("New"),
    )));
    let wrong_slot = Group(vec![
        Text("title".into()),
        Text("Ada".into()),
        Text("en".into()),
        Nothing,
    ]);
    check_unsound(&malformed_write(own(0, wrong_slot, project_own("New"))));
    let wrong_type = Group(vec![
        Whole(5),
        Text("Ada".into()),
        Text("en".into()),
        empty(),
    ]);
    check_unsound(&malformed_write(own(0, project_own("Atlas"), wrong_type)));
}
fn snapshot(actors: FieldValue, counter: i64, rows: Vec<FieldValue>) -> Vec<u8> {
    third(
        2,
        Group(vec![Whole(2), actors, Whole(counter), List(rows)]),
        empty(),
        empty(),
    )
}
#[test] // Snp 1, Sea 9
fn snapshot_counter_row_and_actor_have_distinct_wire_shapes() {
    let actor = List(vec![Group(vec![Whole(1), Whole(1), Text("Ada".into())])]);
    let row = Group(vec![Whole(7), Whole(5), asset_own("scan"), empty()]);
    // Zero is physically representable. Document judges the whole state when used as a snapshot.
    check_joined(
        &snapshot(actor.clone(), 0, vec![]),
        false,
        &["not_by_the_rules"],
    );
    check_joined(
        &snapshot(actor.clone(), 7, vec![row.clone()]),
        false,
        &["not_by_the_rules"],
    );
    check_unsound(&snapshot(actor.clone(), -1, vec![row.clone()]));
    check_unsound(&snapshot(
        actor,
        7,
        vec![Group(vec![Whole(7), Whole(5), asset_own("scan"), Nothing])],
    ));
    check_unsound(&snapshot(
        List(vec![Group(vec![Whole(1), Whole(1), Whole(1)])]),
        7,
        vec![row],
    ));
}
#[test] // Rol 2, Rol 3
fn added_actor_and_rename_check_each_field() -> Result<(), String> {
    let mut table = Table::default();
    let roll = |id, kind, earlier, new| {
        third(
            1,
            Group(vec![Whole(id), Whole(kind), earlier, Text(new)]),
            empty(),
            empty(),
        )
    };
    check_joined(&roll(2, 6, Nothing, "Importer".into()), false, &[]);
    check_joined(&roll(1, 1, Text("Ada".into()), "Ada L.".into()), false, &[]);
    table.numbered(
        "actor",
        [
            roll(0, 1, Nothing, "A".into()),
            roll(-1, 1, Nothing, "A".into()),
            roll(1, 7, Nothing, "A".into()),
            roll(1, 1, Whole(1), "A".into()),
            roll(1, 1, Text(String::new()), "A".into()),
            roll(1, 1, Nothing, String::new()),
        ],
        |wrong| {
            check_unsound(&wrong);
        },
    );
    table.finish()
}
fn fourth_undo(first_edit: &[u8], target: i64) -> Vec<u8> {
    let (seal, _) = first_edit
        .last_chunk::<32>()
        .expect("change trailer")
        .split_at(32);
    let body = field(&Group(vec![
        Whole(1),
        Bytes(project().to_vec()),
        Whole(4),
        Bytes(seal.into()),
        Whole(4),
        Whole(1),
        Nothing,
        empty(),
        empty(),
        Group(vec![
            Whole(target),
            List(vec![title_write("New Atlas", "Atlas")]),
        ]),
    ]));
    part(2, &body, fingerprint(&body))
}
#[test] // Sea 9
fn undo_target_is_positive_and_strictly_before_its_record() -> Result<(), String> {
    let mut table = Table::default();
    let edit = edit_record(1);
    let folder = Folder::new("undo-domain");
    let path = folder.path();
    let before = u64::try_from(ATLAS.len().saturating_add(edit.len())).expect("fixture length");
    table.each(
        [(3, 4), (0, 3), (4, 3), (5, 3), (-1, 3)],
        |(target, _)| format!("undo target {target}"),
        |(target, expected)| {
            let undo = fourth_undo(&edit, target);
            let bytes = [ATLAS, &edit, &undo].concat();
            fs::write(&path, &bytes).expect("write undo");
            let view = open_file(&path).expect("prefix");
            assert_eq!(
                view.report.last_joined.expect("physical head").number,
                expected
            );
            // Ruling 6: apply the edit before testing the undo.
            assert_eq!(view.report.state_at.expect("applied head").number, 3);
            assert_eq!(
                view.report.first_unapplied,
                Some(Position {
                    offset: before,
                    number: (target == 3).then_some(4)
                })
            );
            let end = if target == 3 {
                view.report.captured_len
            } else {
                before
            };
            assert_eq!(view.report.verified_end, end);
            let extents: Vec<_> = view
                .report
                .findings
                .iter()
                .map(|f| (f.refusal.name, f.offset, f.byte_count))
                .collect();
            let bad = vec![(
                "unsound_run",
                before,
                u64::try_from(undo.len()).expect("undo size"),
            )];
            assert_eq!(extents, if target == 3 { vec![] } else { bad });
            assert_eq!(fs::read(&path).expect("unchanged"), bytes);
        },
    );
    table.finish()
}

/// Dmg 1. A joined reserved field can never be discarded by acknowledging damage.
#[test]
fn unsupported_history_stays_read_only_even_with_later_damage() {
    use crate::{AppendOutcome, NotYetBuilt, TitleEdit, append_title};
    let folder = Folder::new("unsupported-history");
    let path = folder.path();
    let tail = malformed_write(splice(1, 2, 0, Group(vec![Whole(7), Nothing])));
    for extra in [&[][..], &[0x89][..]] {
        let bytes = [ATLAS, &tail, extra].concat();
        fs::write(&path, &bytes).expect("reserved field");
        let edit = TitleEdit {
            expected: crate::open_file(&path)
                .expect("author revision")
                .report
                .state_at
                .expect("applied"),
            actor: 1,
            title: "Other".into(),
            time: None,
            given: vec![],
            worked_from: vec![],
        };
        let outcome = append_title(&path, edit).expect("inspection only");
        let AppendOutcome::InspectionOnly { reason, state } = outcome else {
            unreachable!("unsupported change")
        };
        assert_eq!(
            reason,
            NotYetBuilt::UnprovedHistory {
                first: Position {
                    offset: 1337,
                    number: Some(3)
                }
            }
        );
        assert_eq!(state.report.word_needed(), !extra.is_empty());
        assert_eq!(state.report.state_at, Some(state.starting_snapshot));
        assert_eq!(state.report.findings[0].refusal.name, "field_not_supported");
        assert_eq!(fs::read(&path).expect("preserved"), bytes);
    }
}
