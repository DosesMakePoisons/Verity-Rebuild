//! Native own and list grammar after a valid Change stops at nonempty given metadata.
use super::{ATLAS, Folder, field, part, project, start};
use std::fs;
use verity_document::Document;
use verity_record::FieldValue::{self, Bytes, Group, List, Nothing, Text, Whole};
use verity_record::{Coverage, Position, document_fields, fingerprint, open_file};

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

#[test] // Opn 8
fn a_gap_names_the_record_immediately_after_it_even_when_another_follows() {
    let dir = Folder::new("number-gap");
    let mut file = File::atlas();
    file.number = 3;
    for (old, new) in [("Atlas", "B"), ("B", "C")] {
        let edit = own(0, project_own(old), project_own(new));
        file.append(3, vec![], vec![List(vec![edit])]);
        fs::write(dir.path(), &file.bytes).expect("closed case");
        let view = open_file(&dir.path()).expect("checked Atlas");
        let report = &view.report;
        let [gap] = report.findings.as_slice() else {
            unreachable!("one missing record")
        };
        assert_eq!((gap.refusal.name, gap.byte_count), ("record_missing", 0));
        assert_eq!((gap.before, gap.after), (Some(2), Some(4)));
        assert_eq!(gap.offset, 1337);
        assert_eq!(report.last_joined, Some(view.starting_snapshot));
    }
}

// Ruling 3, Opn 5 and Rec 4. Physical joins after a stop do not depend on trial kinds.
fn inspect_tail(prefix: &File, tail: FieldValue) {
    inspect_after(prefix, tail, 3);
}
fn inspect_after(prefix: &File, tail: FieldValue, boundary_kind: u8) {
    let dir = Folder::new("post-coverage");
    let mut file = prefix.clone();
    file.append(3, vec![], vec![List(vec![tail])]);
    fs::write(dir.path(), &file.bytes).expect("write the closed case");
    let view = open_file(&dir.path()).expect("checked Atlas base");
    assert_eq!(
        view.document,
        Document::new(start()).expect("initial Document")
    );
    assert_eq!(view.coverage, Coverage::Prefix);
    let r = &view.report;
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
    assert_eq!(r.captured_len, eof);
    assert_eq!(r.verified_end, eof);
    let head = r.last_joined.expect("physical head");
    assert_eq!(head.number, file.number);
    assert_eq!(&head.seal, file.bytes.last_chunk::<32>().expect("seal"));
    assert!(r.findings.is_empty() && r.warning.is_none());
    assert_eq!(fs::read(dir.path()).expect("unchanged input"), file.bytes);
}

#[test] // Rec 3, Opn 5
fn own_and_list_shapes_join_after_a_given_item() {
    let prefix = File::given();
    for tail in [
        own(3, page_own(8), page_own(9)),
        own(3, project_own("A"), project_own("B")),
        splice(3, 1, Whole(7)),
        splice(3, 2, Group(vec![Whole(7), Nothing])),
    ] {
        inspect_tail(&prefix, tail);
    }
}

#[test] // Rec 3, Opn 5
fn allocated_shapes_join_after_whole_rows_and_snapshots() {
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
        inspect_tail(&prefix, own(7, page_own(8), page_own(9)));
        inspect_tail(&prefix, splice(7, 2, Group(vec![Whole(3), Nothing])));
    }
}

#[test] // Opn 5
fn contradictory_later_declarations_do_not_change_physical_joins() {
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
    inspect_tail(&prefix, own(3, project_own("A"), project_own("B")));
    inspect_tail(&prefix, own(7, page_own(8), page_own(9)));
}

#[test] // Opn 5
fn agreeing_later_declarations_do_not_change_physical_joins() {
    let mut prefix = File::given();
    prefix.append(3, vec![], vec![List(vec![whole(1, page(7))])]);
    prefix.append(3, vec![], vec![List(vec![whole(2, page(7))])]);
    inspect_tail(&prefix, own(7, page_own(8), page_own(9)));
    inspect_tail(&prefix, own(7, project_own("A"), project_own("B")));
}

#[test] // Rec 3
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
        let view = open_file(&dir.path()).expect("checked Atlas");
        assert!(view.unsupported.is_none());
        assert_eq!(view.document, Document::new(start()).expect("base"));
        let report = &view.report;
        assert_eq!(report.last_joined.expect("physical head").number, 3);
        assert_eq!(usize::try_from(report.verified_end), Ok(file.bytes.len()));
        let [finding] = report.findings.as_slice() else {
            unreachable!("one rejection")
        };
        assert_eq!(
            (finding.refusal.name, &finding.refusal.cause, finding.offset),
            (name, &cause, 1337)
        );
        assert_eq!(fs::read(dir.path()).expect("unchanged file"), file.bytes);
    }
}

#[test] // Opn 5
fn an_unsupported_undo_does_not_change_physical_joins() {
    let mut prefix = File::atlas();
    prefix.append(4, vec![], vec![Whole(2), List(vec![whole(1, page(7))])]);
    inspect_after(&prefix, own(7, page_own(8), page_own(9)), 4);
    inspect_after(&prefix, own(7, project_own("A"), project_own("B")), 4);
}

#[test] // Opn 5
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
    let view = open_file(&dir.path()).expect("checked base");
    assert!(view.unsupported.is_none());
    assert_eq!(view.document, Document::new(start()).expect("base"));
    let report = &view.report;
    assert_eq!(report.last_joined.expect("physical head").number, 5);
    assert_eq!(usize::try_from(report.verified_end), Ok(file.bytes.len()));
    let names: Vec<_> = report.findings.iter().map(|f| f.refusal.name).collect();
    assert_eq!(names, ["state_broken"]);
    assert_eq!(
        report.first_unapplied,
        Some(Position {
            offset: 1337,
            number: Some(3)
        })
    );
    assert_eq!(fs::read(dir.path()).expect("unchanged file"), file.bytes);
}

#[test] // Opn 5
fn a_rejected_group_does_not_install_its_trial_kind() {
    let mut file = File::atlas();
    file.append(3, vec![], vec![List(vec![whole(1, page(3))])]);
    file.append(
        3,
        vec![],
        vec![List(vec![own(3, project_own("A"), project_own("B"))])],
    );
    let dir = Folder::new("rejected-declaration");
    fs::write(dir.path(), &file.bytes).expect("closed case");
    let view = open_file(&dir.path()).expect("checked base");
    assert!(view.unsupported.is_none());
    assert_eq!(
        view.document,
        Document::new(super::start()).expect("initial Document")
    );
    let report = &view.report;
    // Ruling 3: the failed trial cannot invalidate a later, structurally sound record.
    assert_eq!(report.last_joined.expect("physical head").number, 4);
    assert_eq!(report.verified_end, report.captured_len);
    let names: Vec<_> = report.findings.iter().map(|f| f.refusal.name).collect();
    assert_eq!(names, ["state_broken"]);
    assert_eq!(fs::read(dir.path()).expect("unchanged file"), file.bytes);
}

#[test] // Rec 3
fn rec_3_unproved_owner_still_admits_reading_order_items() {
    let write = splice(77, 2, Group(vec![Whole(3), Nothing]));
    inspect_tail(&File::given(), write);
}

/// Rulings 3 and 4. The shape joins before fit, and a broken rule precedes a misfit.
#[test]
fn a_wrong_kind_is_a_joined_misfit_unless_a_rule_already_failed() {
    let folder = Folder::new("wrong-kind");
    let path = folder.path();
    let bad = own(99, page_own(8), page_own(9));
    let rules = "not_by_the_rules";
    let misfit = "does_not_fit";
    let list = splice(99, 1, Whole(1));
    for (row, (writes, given, expected)) in [
        (vec![own(0, page_own(8), page_own(9))], vec![], misfit),
        (vec![bad.clone()], vec![], misfit),
        (vec![own(99, page_own(8), page_own(8))], vec![], rules),
        (vec![bad.clone(), bad.clone()], vec![], rules),
        (vec![list.clone(), list], vec![], rules),
        (vec![bad.clone(), whole(1, page(2))], vec![], rules),
        (
            vec![bad],
            vec![Group(vec![Text("input".into()), Bytes(vec![])]); 2],
            rules,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut file = File::atlas();
        file.append(3, given, vec![List(writes)]);
        fs::write(&path, &file.bytes).expect("write wrong owner kind");
        let view = open_file(&path).expect("base revision");
        let report = view.report;
        assert_eq!(report.state_at, Some(view.starting_snapshot));
        assert_eq!(report.last_joined.expect("joined").number, 3);
        assert_eq!(report.verified_end, report.captured_len);
        assert_eq!(report.findings.len(), 1);
        let finding = &report.findings[0];
        assert_eq!(finding.refusal.name, expected, "row {row}");
        assert_eq!(finding.offset, 1337);
        assert_eq!(finding.byte_count, report.captured_len - 1337);
        assert!(view.unsupported.is_none());
    }
}
