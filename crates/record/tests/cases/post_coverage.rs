//! Native own and list grammar after a valid Change stops at nonempty given metadata.
use super::{ATLAS, Folder, field, part, project, start};
use std::fs;
use verity_document::Document;
use verity_record::FieldValue::{self, Bytes, Group, List, Nothing, Text, Whole};
use verity_record::{Coverage, Position, document_fields, fingerprint, inspect_changes};

#[derive(Clone)]
struct File {
    bytes: Vec<u8>,
    number: u64,
}
impl File {
    fn atlas() -> Self {
        Self {
            bytes: ATLAS.to_vec(),
            number: 2,
        }
    }
    fn append(&mut self, kind: i64, given: Vec<FieldValue>, content: Vec<FieldValue>) {
        let previous = self
            .bytes
            .last_chunk::<32>()
            .expect("complete preceding record");
        self.number = self.number.saturating_add(1);
        let body = field(&Group(vec![
            Whole(1),
            Bytes(project().into()),
            Whole(i64::try_from(self.number).expect("small case number")),
            Bytes(previous.to_vec()),
            Whole(kind),
            Whole(i64::from(kind != 2)),
            Nothing,
            List(given),
            List(vec![]),
            Group(content),
        ]));
        self.bytes.extend(part(2, &body, fingerprint(&body)));
    }
    fn given() -> Self {
        let mut file = Self::atlas();
        let writes = vec![whole(1, page(3)), splice(1, 1, Whole(3))];
        file.append(
            3,
            vec![Group(vec![Text("inputs".into()), Bytes(vec![b'x'])])],
            vec![List(writes)],
        );
        file
    }
}

fn page_own(height: i64) -> FieldValue {
    Group(vec![
        Whole(6),
        Whole(height),
        Nothing,
        Nothing,
        List(vec![]),
        Nothing,
        Text(String::new()),
        List(vec![]),
    ])
}
fn page(id: i64) -> FieldValue {
    Group(vec![
        Whole(id),
        Whole(4),
        page_own(8),
        List(vec![List(vec![])]),
    ])
}
fn whole(shape: i64, row: FieldValue) -> FieldValue {
    Group(vec![Whole(shape), row])
}
fn own(id: i64, before: FieldValue, after: FieldValue) -> FieldValue {
    Group(vec![Whole(3), Whole(id), before, after])
}
fn splice(id: i64, list: i64, item: FieldValue) -> FieldValue {
    Group(vec![
        Whole(4),
        Whole(id),
        Whole(list),
        Whole(0),
        List(vec![]),
        List(vec![item]),
    ])
}
fn project_own(title: &str) -> FieldValue {
    Group(vec![
        Text(title.into()),
        Text("Ada".into()),
        Text("en".into()),
        List(vec![]),
    ])
}

#[test]
fn a_gap_names_the_record_immediately_after_it_even_when_another_follows() {
    let dir = Folder::new("number-gap");
    let mut file = File::atlas();
    file.number = 3;
    for (old, new) in [("Atlas", "B"), ("B", "C")] {
        let edit = own(0, project_own(old), project_own(new));
        file.append(3, vec![], vec![List(vec![edit])]);
        fs::write(dir.path(), &file.bytes).expect("closed case");
        let view = inspect_changes(&dir.path()).expect("checked Atlas");
        let report = &view.inspection.report;
        let [gap] = report.findings.as_slice() else {
            unreachable!("one missing record")
        };
        assert_eq!((gap.name, gap.byte_count), ("record_missing", 0));
        assert_eq!((gap.before, gap.after), (Some(2), Some(4)));
        assert_eq!(gap.offset, 1337);
        assert_eq!(report.last_joined, Some(view.starting_snapshot));
    }
}

#[derive(Copy, Clone)]
enum Tail {
    Joined,
    Malformed,
    Unproved,
}

fn inspect_tail(prefix: &File, tail: FieldValue, expected: Tail) {
    inspect_after(prefix, tail, expected, 3);
}
fn inspect_after(prefix: &File, tail: FieldValue, expected: Tail, boundary_kind: u8) {
    let dir = Folder::new("post-coverage");
    let mut file = prefix.clone();
    file.append(3, vec![], vec![List(vec![tail])]);
    fs::write(dir.path(), &file.bytes).expect("write the closed case");
    let view = inspect_changes(&dir.path()).expect("checked Atlas base");
    assert_eq!(
        view.inspection.document,
        Document::new(start()).expect("initial Document")
    );
    assert_eq!(view.inspection.coverage, Coverage::Prefix);
    let r = &view.inspection.report;
    assert_eq!(r.state_at, Some(view.starting_snapshot));
    assert_eq!(r.state_at.expect("base").number, 2);
    assert_eq!(
        r.first_unapplied,
        Some(Position {
            offset: 1337,
            number: Some(3)
        })
    );
    let boundary = view.unsupported.expect("first operation outside coverage");
    assert_eq!(
        (boundary.offset, boundary.head.number, boundary.kind),
        (1337, 3, boundary_kind)
    );
    let eof = u64::try_from(file.bytes.len()).expect("case size");
    let start = u64::try_from(prefix.bytes.len()).expect("prefix size");
    assert_eq!(r.captured_len, eof);
    let joined = matches!(expected, Tail::Joined);
    assert_eq!(r.verified_end, if joined { eof } else { start });
    let proved = if joined { &file } else { prefix };
    let head = r.last_joined.expect("known physical head");
    assert_eq!(head.number, proved.number);
    assert_eq!(&head.seal, proved.bytes.last_chunk::<32>().expect("seal"));
    if matches!(expected, Tail::Malformed) {
        let [finding] = r.findings.as_slice() else {
            unreachable!("one unsound part")
        };
        assert_eq!(
            (finding.name, finding.offset, finding.byte_count),
            ("unsound_run", start, eof.saturating_sub(start))
        );
        assert!(r.warning.is_some());
    } else {
        assert!(r.findings.is_empty() && r.warning.is_none());
    }
    assert_eq!(fs::read(dir.path()).expect("unchanged input"), file.bytes);
}

#[test]
fn validated_given_made_page_proves_own_and_list_grammar() {
    let prefix = File::given();
    for (tail, outcome) in [
        (own(3, page_own(8), page_own(9)), Tail::Joined),
        (own(3, project_own("A"), project_own("B")), Tail::Malformed),
        (splice(3, 1, Whole(7)), Tail::Joined),
        (
            splice(3, 2, Group(vec![Whole(7), Nothing])),
            Tail::Malformed,
        ),
    ] {
        inspect_tail(&prefix, tail, outcome);
    }
}

#[test]
fn later_joined_whole_rows_and_snapshots_supply_field_grammar() {
    let mut rows = document_fields(&Document::new(start()).expect("base")).rows;
    let Group(docket) = &mut rows[1] else {
        unreachable!("Atlas docket")
    };
    docket[3] = List(vec![List(vec![Whole(3), Whole(7)]), List(vec![])]);
    rows.extend([page(3), page(7)]);
    let snapshot = vec![
        Whole(2),
        List(vec![Group(vec![Whole(1), Whole(1), Text("Ada".into())])]),
        Whole(7),
        List(rows),
    ];
    for (kind, content) in [
        (2, snapshot),
        (3, vec![List(vec![whole(1, page(7))])]),
        (3, vec![List(vec![whole(2, page(7))])]),
        (4, vec![Whole(3), List(vec![whole(2, page(7))])]),
        (5, vec![Whole(3), List(vec![whole(1, page(7))])]),
    ] {
        let mut prefix = File::given();
        prefix.append(kind, vec![], content);
        inspect_tail(&prefix, own(7, page_own(8), page_own(9)), Tail::Joined);
        inspect_tail(
            &prefix,
            splice(7, 2, Group(vec![Whole(3), Nothing])),
            Tail::Malformed,
        );
    }
}

#[test]
fn contradictory_later_declarations_preserve_only_proved_kinds() {
    let mut prefix = File::given();
    let project_row = |id| {
        Group(vec![
            Whole(id),
            Whole(1),
            project_own("Another"),
            List(vec![List(vec![])]),
        ])
    };
    prefix.append(
        3,
        vec![],
        vec![List(vec![whole(1, project_row(3)), whole(1, page(7))])],
    );
    prefix.append(3, vec![], vec![List(vec![whole(1, project_row(7))])]);
    inspect_tail(
        &prefix,
        own(3, project_own("A"), project_own("B")),
        Tail::Malformed,
    );
    inspect_tail(&prefix, own(7, page_own(8), page_own(9)), Tail::Unproved);
}

#[test]
fn agreeing_later_declarations_preserve_the_known_former_kind() {
    let mut prefix = File::given();
    prefix.append(3, vec![], vec![List(vec![whole(1, page(7))])]);
    prefix.append(3, vec![], vec![List(vec![whole(2, page(7))])]);
    inspect_tail(&prefix, own(7, page_own(8), page_own(9)), Tail::Joined);
    inspect_tail(
        &prefix,
        own(7, project_own("A"), project_own("B")),
        Tail::Malformed,
    );
}

#[test]
fn reading_order_splices_distinguish_two_empty_and_two_populated_runs() {
    let item = |id| Group(vec![Whole(id), Nothing]);
    let location = verity_record::InTheWay::Field {
        row: 0,
        kind: 2,
        group: verity_record::FieldGroup::Lists,
        slot: 2,
    };
    for (earlier, new, name, cause) in [
        (
            vec![],
            vec![],
            "not_by_the_rules",
            verity_record::InTheWay::None,
        ),
        (
            vec![item(1)],
            vec![item(2)],
            "field_not_supported",
            location,
        ),
    ] {
        let mut file = File::atlas();
        let write = Group(vec![
            Whole(4),
            Whole(1),
            Whole(2),
            Whole(0),
            List(earlier),
            List(new),
        ]);
        file.append(3, vec![], vec![List(vec![write])]);
        let dir = Folder::new("reading-order");
        fs::write(dir.path(), &file.bytes).expect("closed case");
        let view = inspect_changes(&dir.path()).expect("checked Atlas");
        assert!(view.unsupported.is_none());
        assert_eq!(
            view.inspection.document,
            Document::new(start()).expect("base")
        );
        let report = &view.inspection.report;
        assert_eq!(report.last_joined.expect("physical head").number, 3);
        assert_eq!(usize::try_from(report.verified_end), Ok(file.bytes.len()));
        let [finding] = report.findings.as_slice() else {
            unreachable!("one rejection")
        };
        assert_eq!(
            (finding.name, &finding.cause, finding.offset),
            (name, &cause, 1337)
        );
        assert_eq!(fs::read(dir.path()).expect("unchanged file"), file.bytes);
    }
}

#[test]
fn the_first_unsupported_undo_supplies_its_declared_kind() {
    let mut prefix = File::atlas();
    prefix.append(4, vec![], vec![Whole(2), List(vec![whole(1, page(7))])]);
    inspect_after(&prefix, own(7, page_own(8), page_own(9)), Tail::Joined, 4);
    inspect_after(
        &prefix,
        own(7, project_own("A"), project_own("B")),
        Tail::Malformed,
        4,
    );
}

#[test]
fn a_joined_declaration_after_a_semantic_failure_can_prove_a_later_write() {
    let mut file = File::atlas();
    file.append(3, vec![], vec![List(vec![whole(1, page(3))])]);
    file.append(3, vec![], vec![List(vec![whole(1, page(7))])]);
    file.append(
        3,
        vec![],
        vec![List(vec![own(7, page_own(8), page_own(9))])],
    );
    let dir = Folder::new("joined-after-failure");
    fs::write(dir.path(), &file.bytes).expect("closed case");
    let view = inspect_changes(&dir.path()).expect("checked base");
    assert!(view.unsupported.is_none());
    assert_eq!(
        view.inspection.document,
        Document::new(start()).expect("base")
    );
    let report = &view.inspection.report;
    assert_eq!(report.last_joined.expect("physical head").number, 5);
    assert_eq!(usize::try_from(report.verified_end), Ok(file.bytes.len()));
    assert_eq!(
        report.findings.iter().map(|f| f.name).collect::<Vec<_>>(),
        ["state_broken"]
    );
    assert_eq!(
        report.first_unapplied,
        Some(Position {
            offset: 1337,
            number: Some(3)
        })
    );
    assert_eq!(fs::read(dir.path()).expect("unchanged file"), file.bytes);
}

#[test]
fn a_rejected_group_does_not_install_its_trial_kind() {
    let mut file = File::atlas();
    file.append(3, vec![], vec![List(vec![whole(1, page(3))])]);
    let start = u64::try_from(file.bytes.len()).expect("record size");
    file.append(
        3,
        vec![],
        vec![List(vec![own(3, project_own("A"), project_own("B"))])],
    );
    let dir = Folder::new("rejected-declaration");
    fs::write(dir.path(), &file.bytes).expect("closed case");
    let view = inspect_changes(&dir.path()).expect("checked base");
    assert!(view.unsupported.is_none());
    assert_eq!(
        view.inspection.document,
        Document::new(super::start()).expect("initial Document")
    );
    let report = &view.inspection.report;
    assert_eq!(report.last_joined.expect("physical head").number, 3);
    assert_eq!(report.verified_end, start);
    assert_eq!(
        report.findings.iter().map(|f| f.name).collect::<Vec<_>>(),
        ["state_broken"]
    );
    assert_eq!(fs::read(dir.path()).expect("unchanged file"), file.bytes);
}

#[test]
fn rec_3_unproved_owner_still_admits_reading_order_items() {
    let write = splice(77, 2, Group(vec![Whole(3), Nothing]));
    inspect_tail(&File::given(), write, Tail::Unproved);
}
