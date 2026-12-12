//! Physical header presence and form-one grammar checks through the read-only API.
use super::{ATLAS, Folder, edit_record, field, part, project};
use FieldValue::{Bytes, Group, List, Nothing, Text, Whole};
use std::fs;
use verity_record::{Coverage, FieldValue, Position, fingerprint, inspect_first_file};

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
#[test]
fn missing_header_reopens_joined_records_with_a_warning() {
    let dir = Folder::new("missing-header");
    let path = dir.path();
    let records = &ATLAS[132..];
    fs::write(&path, records).expect("headerless records");
    let view = inspect_first_file(&path).expect("reopen from record project");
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
            finding.name,
            finding.offset,
            finding.byte_count,
            finding.before,
            finding.after
        ),
        ("header_unsound", 0, 0, None, Some(1))
    );
    assert_eq!(fs::read(&path).expect("unchanged"), records);
}
#[test]
fn opaque_first_part_and_damaged_header_have_distinct_extents() {
    let dir = Folder::new("opaque-header");
    let path = dir.path();
    let opaque = part(99, b"opaque", fingerprint(b"opaque"));
    for (file, length) in [(opaque, 0), (vec![0xaa, 0xbb], 2), (vec![], 0)] {
        fs::write(&path, &file).expect("write fixture");
        let failure = inspect_first_file(&path).expect_err("no project");
        assert_eq!(failure.refusal.name, "not_a_save");
        let report = failure.report.expect("report");
        let [f] = report.findings.as_slice() else {
            unreachable!("one header finding")
        };
        assert_eq!(
            (f.name, f.offset, f.byte_count),
            ("header_unsound", 0, length)
        );
        assert!(report.warning.is_some());
    }
}
fn check_unsound(tail: &[u8]) {
    let dir = Folder::new("grammar");
    let path = dir.path();
    let bytes = [ATLAS, tail].concat();
    fs::write(&path, &bytes).expect("write malformed record");
    let view = inspect_first_file(&path).expect("read-only prefix");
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
        (f.name, f.offset, f.byte_count),
        (
            "unsound_run",
            1337,
            u64::try_from(tail.len()).expect("size")
        )
    );
    assert_eq!(fs::read(path).expect("unchanged"), bytes);
}
#[test]
fn a_list_cannot_stand_for_a_write() {
    let tail = third(3, writes(vec![List(vec![])]), List(vec![]), List(vec![]));
    check_unsound(&tail);
    let dir = Folder::new("future-after-malformed");
    let path = dir.path();
    fs::write(&path, [ATLAS, &tail, &edit_record(5)].concat()).expect("future record");
    assert_eq!(
        inspect_first_file(&path)
            .expect_err("verified newer form")
            .refusal
            .name,
        "newer_form"
    );
}
fn malformed_write(write: FieldValue) -> Vec<u8> {
    third(3, writes(vec![write]), List(vec![]), List(vec![]))
}
#[test]
fn later_records_check_content_before_joining() {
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
    for tail in malformed {
        check_unsound(&tail);
    }
}

#[test]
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
    let view = inspect_first_file(&path).expect("join without replay");
    assert_eq!(view.report.last_joined.expect("joined").number, 3);
    assert_eq!(view.report.state_at.expect("applied state").number, 2);
    assert_eq!(view.report.verified_end, view.report.captured_len);
    // Ruling 6: check admission after the physical join.
    assert_eq!(
        view.report
            .findings
            .iter()
            .map(|f| f.name)
            .collect::<Vec<_>>(),
        ["state_broken"]
    );
}

#[path = "grammar_edges.rs"]
mod grammar_edges;

#[test]
fn fil_1_empty_opaque_part_fits_exactly_at_end_of_file() {
    let dir = Folder::new("empty-opaque");
    let mut file = ATLAS.to_vec();
    file.extend(part(99, &[], fingerprint(&[])));
    fs::write(dir.path(), &file).expect("closed case");
    let view = inspect_first_file(&dir.path()).expect("Atlas with an opaque part");
    assert_eq!(view.report.verified_end, 1_337 + 53);
    assert!(view.report.findings.is_empty());
}
