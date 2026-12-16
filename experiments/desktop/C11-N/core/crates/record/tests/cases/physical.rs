//! Physical header presence and form-one grammar checks through the read-only API.
use super::{ATLAS, Folder, edit_record, field, part, project};
use crate::cases::table::Table;
use FieldValue::{Bytes, Group, List, Nothing, Text, Whole};
use std::fs;
use verity_record::{Coverage, FieldValue, Position, fingerprint, open_file};

fn third(kind: i64, content: FieldValue, given: FieldValue, worked: FieldValue) -> Vec<u8> {
    let bytes = field(&Group(vec![
        Whole(1),
        Bytes(project().into()),
        Whole(3),
        Bytes(ATLAS[1305..].into()),
        Whole(kind),
        Whole(1),
        Nothing,
        given,
        worked,
        content,
    ]));
    part(2, &bytes, fingerprint(&bytes))
}
fn writes(items: Vec<FieldValue>) -> FieldValue {
    Group(vec![List(items)])
}
#[test] // Opn 3, Opn 8
fn missing_header_reopens_joined_records_with_a_warning() {
    let dir = Folder::new("missing-header");
    let path = dir.path();
    let records = &ATLAS[132..];
    fs::write(&path, records).expect("headerless records");
    let view = open_file(&path).expect("reopen from record project");
    assert_eq!(view.project, project());
    assert_eq!(view.report.state_at.expect("snapshot").number, 2);
    assert_eq!(view.report.last_joined.expect("joined").number, 2);
    assert_eq!(view.coverage, Coverage::Current);
    assert!(view.report.warning.is_some());
    let [finding] = view.report.findings.as_slice() else {
        unreachable!("one missing header")
    };
    assert_eq!(
        (
            finding.refusal.name,
            finding.offset,
            finding.byte_count,
            finding.before,
            finding.after
        ),
        ("header_unsound", 0, 0, None, Some(1))
    );
    assert_eq!(fs::read(&path).expect("unchanged"), records);
}
#[test] // Fil 3, Opn 2
fn opaque_first_part_and_damaged_header_have_distinct_extents() -> Result<(), String> {
    let mut table = Table::default();
    let dir = Folder::new("opaque-header");
    let path = dir.path();
    let opaque = part(99, b"opaque", fingerprint(b"opaque"));
    table.numbered(
        "opaque prefix",
        [(opaque, 0), (vec![0xaa, 0xbb], 2), (vec![], 0)],
        |(file, length)| {
            fs::write(&path, &file).expect("write fixture");
            let failure = open_file(&path).expect_err("no project");
            assert_eq!(failure.refusal.name, "not_a_save");
            let report = failure.report.expect("report");
            let [f] = report.findings.as_slice() else {
                unreachable!("one header finding")
            };
            assert_eq!(
                (f.refusal.name, f.offset, f.byte_count),
                ("header_unsound", 0, length)
            );
            assert!(report.warning.is_some());
        },
    );
    table.finish()
}
fn check_unsound(tail: &[u8]) {
    let dir = Folder::new("grammar");
    let path = dir.path();
    let bytes = [ATLAS, tail].concat();
    fs::write(&path, &bytes).expect("write malformed record");
    let view = open_file(&path).expect("read-only prefix");
    assert_eq!(view.coverage, Coverage::Prefix);
    assert_eq!(view.report.state_at.expect("snapshot").number, 2);
    assert_eq!(view.report.verified_end, 1337);
    assert_eq!(view.report.last_joined.expect("chain").number, 2);
    assert_eq!(
        view.report.first_unapplied,
        Some(Position {
            offset: 1337,
            number: None
        })
    );
    let [f] = view.report.findings.as_slice() else {
        unreachable!("one bad extent")
    };
    assert_eq!(
        (f.refusal.name, f.offset, f.byte_count),
        (
            "unsound_run",
            1337,
            u64::try_from(tail.len()).expect("size")
        )
    );
    assert_eq!(fs::read(path).expect("unchanged"), bytes);
}
#[test] // Rec 3
fn a_list_cannot_stand_for_a_write() {
    let tail = third(3, writes(vec![List(vec![])]), List(vec![]), List(vec![]));
    check_unsound(&tail);
    let dir = Folder::new("future-after-malformed");
    let path = dir.path();
    fs::write(&path, [ATLAS, &tail, &edit_record(5)].concat()).expect("future record");
    assert_eq!(
        open_file(&path)
            .expect_err("verified newer form")
            .refusal
            .name,
        "newer_form"
    );
}
fn malformed_write(write: FieldValue) -> Vec<u8> {
    third(3, writes(vec![write]), List(vec![]), List(vec![]))
}
#[test] // Rec 1, Opn 5
fn later_records_check_content_before_joining() -> Result<(), String> {
    let mut table = Table::default();
    let blank = || List(vec![]);
    let malformed = [
        third(
            1,
            Group(vec![Whole(1), Whole(1), Nothing, Whole(3)]),
            blank(),
            blank(),
        ),
        third(
            2,
            Group(vec![Whole(2), List(vec![Nothing]), Whole(2), blank()]),
            blank(),
            blank(),
        ),
        malformed_write(Group(vec![Whole(1), Group(vec![])])),
        malformed_write(Group(vec![Whole(2), Nothing])),
        malformed_write(Group(vec![Whole(3), Whole(0), blank(), blank()])),
        malformed_write(Group(vec![
            Whole(4),
            Whole(0),
            Whole(0),
            Whole(0),
            blank(),
            blank(),
        ])),
        third(
            3,
            writes(vec![]),
            List(vec![Text("bad label and bytes".into())]),
            blank(),
        ),
        third(
            3,
            writes(vec![]),
            blank(),
            List(vec![Group(vec![Whole(1), Whole(0)])]),
        ),
        third(4, Group(vec![Whole(3), blank()]), blank(), blank()),
        third(
            5,
            Group(vec![Whole(2), List(vec![Whole(1)])]),
            blank(),
            blank(),
        ),
    ];
    table.numbered("malformed tail", malformed, |tail| {
        check_unsound(&tail);
    });
    table.finish()
}

#[test] // Rec 3, Opn 5
fn all_write_shapes_and_metadata_can_join_without_applying() {
    let blank = || List(vec![]);
    let row = Group(vec![
        Whole(3),
        Whole(5),
        Group(vec![
            Bytes(vec![8; 32]),
            Text("label".into()),
            Nothing,
            Text(String::new()),
            blank(),
        ]),
        blank(),
    ]);
    let own = |title: &str| {
        Group(vec![
            Text(title.into()),
            Text("Ada".into()),
            Text("en".into()),
            blank(),
        ])
    };
    let changes = vec![
        Group(vec![Whole(1), row.clone()]),
        Group(vec![Whole(2), row]),
        Group(vec![Whole(3), Whole(0), own("Atlas"), own("World")]),
        Group(vec![
            Whole(4),
            Whole(0),
            Whole(1),
            Whole(0),
            List(vec![Whole(1)]),
            blank(),
        ]),
    ];
    let given = List(vec![Group(vec![Text("sample".into()), Bytes(vec![1])])]);
    let worked = List(vec![Group(vec![Whole(0), Whole(0)])]);
    let tail = third(3, writes(changes), given, worked);
    let dir = Folder::new("valid-write-shapes");
    let path = dir.path();
    fs::write(&path, [ATLAS, &tail].concat()).expect("fixture");
    let view = open_file(&path).expect("join without replay");
    assert_eq!(view.report.last_joined.expect("joined").number, 3);
    assert_eq!(view.report.state_at.expect("applied state").number, 2);
    assert_eq!(view.report.verified_end, view.report.captured_len);
    // Ruling 6: check admission after the physical join.
    assert_eq!(
        view.report
            .findings
            .iter()
            .map(|f| f.refusal.name)
            .collect::<Vec<_>>(),
        ["state_broken"]
    );
}

#[path = "grammar_edges.rs"]
mod grammar_edges;

#[test] // Fil 1
fn fil_1_empty_opaque_part_fits_exactly_at_end_of_file() {
    let dir = Folder::new("empty-opaque");
    let mut file = ATLAS.to_vec();
    file.extend(part(99, &[], fingerprint(&[])));
    fs::write(dir.path(), &file).expect("closed case");
    let view = open_file(&dir.path()).expect("Atlas with an opaque part");
    assert_eq!(view.report.verified_end, 1_337 + 53);
    assert!(view.report.findings.is_empty());
}

/// Rec 5 and ruling 4. A non-normal pair fails before the missing owner is consulted.
#[test]
fn list_neighbors_touch_at_both_endpoints_before_owner_fit() -> Result<(), String> {
    let mut table = Table::default();
    let dir = Folder::new("splice-bounds");
    let path = dir.path();
    let edit = |id, list, place, old, new| {
        Group(vec![
            Whole(4),
            Whole(id),
            Whole(list),
            Whole(place),
            List(old),
            List(new),
        ])
    };
    let first = edit(99, 1, 3, vec![], vec![Whole(1), Whole(2)]);
    let remove = |id, place| edit(id, 1, place, vec![Whole(1), Whole(2)], vec![]);
    let rules = "not_by_the_rules";
    let fit = "does_not_fit";
    let other = edit(99, 2, 3, vec![], vec![Group(vec![Whole(1), Nothing])]);
    for (label, second, worked, expected) in [
        ("other owner", remove(98, 3), vec![], fit),
        ("other list", other, vec![], fit),
        ("right edge", remove(99, 5), vec![], rules),
        ("past right", remove(99, 6), vec![], fit),
        ("left edge", remove(99, 1), vec![], rules),
        ("past left", remove(99, 0), vec![], fit),
        (
            "invalid source",
            remove(99, 6),
            vec![Group(vec![Whole(98), Nothing])],
            rules,
        ),
    ] {
        table.check(label, || {
            let tail = third(
                3,
                writes(vec![first.clone(), second]),
                List(vec![]),
                List(worked),
            );
            let bytes = [ATLAS, &tail].concat();
            fs::write(&path, &bytes).expect("write saved pair");
            let view = open_file(&path).expect("initial snapshot");
            let r = view.report;
            assert_eq!(r.last_joined.expect("joined").number, 3, "{label}");
            assert_eq!(r.state_at, Some(view.starting_snapshot), "{label}");
            assert_eq!(r.verified_end, r.captured_len, "{label}");
            assert_eq!(
                r.findings
                    .iter()
                    .map(|f| f.refusal.name)
                    .collect::<Vec<_>>(),
                [expected],
                "{label}"
            );
            assert_eq!(fs::read(&path).expect("unchanged"), bytes, "{label}");
        });
    }
    table.finish()
}
