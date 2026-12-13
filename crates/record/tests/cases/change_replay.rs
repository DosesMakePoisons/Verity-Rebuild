//! End-to-end Change histories. Each record is sealed independently of the reader.
//! Used by: Record's public file tests.
#[path = "asset_neighbors.rs"]
mod asset_neighbors;
use super::{ATLAS, Folder, field, part, project};
use std::fs;
use verity_document::{Document, Identity, Own};
use verity_record::FieldValue::{self, Bytes, Group, List, Nothing, Text, Whole};
use verity_record::{Coverage, FieldGroup, InTheWay, Report, fingerprint, open_file};

fn change(base: &[u8], number: i64, writes: Vec<FieldValue>, names: Vec<FieldValue>) -> Vec<u8> {
    change_with_metadata(base, number, writes, (vec![], names))
}

fn change_with_metadata(
    base: &[u8],
    number: i64,
    writes: Vec<FieldValue>,
    (given, names): (Vec<FieldValue>, Vec<FieldValue>),
) -> Vec<u8> {
    let seal = base.last_chunk::<32>().expect("predecessor");
    let body = field(&Group(vec![
        Whole(1),
        Bytes(project().into()),
        Whole(number),
        Bytes(seal.to_vec()),
        Whole(3),
        Whole(1),
        Nothing,
        List(given),
        List(names),
        Group(vec![List(writes)]),
    ]));
    [base, &part(2, &body, fingerprint(&body))].concat()
}

struct Observed {
    document: Document,
    report: Report,
    unsupported: Option<u64>,
}

fn read(bytes: &[u8], (state, joined, ceiling): (u64, u64, u64), issue: Option<&str>) -> Observed {
    let dir = Folder::new("change-history");
    let path = dir.path();
    fs::write(&path, bytes).expect("closed native file");
    let view = open_file(&path).expect("initial Document");
    assert_eq!(fs::read(&path).expect("unchanged file"), bytes);
    let report = &view.report;
    assert_eq!(view.starting_snapshot.number, 2);
    assert_eq!(
        report.state_at.expect("applied").number,
        state,
        "{report:?}"
    );
    assert_eq!(report.last_joined.expect("joined").number, joined);
    assert_eq!(view.document.snapshot().counter, ceiling);
    assert_eq!(report.findings.first().map(|f| f.refusal.name), issue);
    assert_eq!(report.findings.len(), usize::from(issue.is_some()));
    if let Some(warning) = &report.warning {
        assert!(warning.contains("unverified"));
        assert!(warning.contains(&format!("record {state}.")));
    }
    assert_eq!(report.warning.is_some(), issue.is_some());
    if issue != Some("unsound_run") && view.unsupported.is_none() {
        assert_eq!(usize::try_from(report.verified_end), Ok(bytes.len()));
    }
    let coverage = if state == joined && view.unsupported.is_none() && issue.is_none() {
        Coverage::Current
    } else {
        Coverage::Prefix
    };
    assert_eq!(view.coverage, coverage);
    Observed {
        document: view.document,
        report: view.report,
        unsupported: view.unsupported.map(|marker| marker.head.number),
    }
}

fn own(id: i64, from: FieldValue, to: FieldValue) -> FieldValue {
    Group(vec![Whole(3), Whole(id), from, to])
}

fn title(value: &str) -> FieldValue {
    Group(vec![
        Text(value.into()),
        Text("Ada".into()),
        Text("en".into()),
        List(vec![]),
    ])
}

fn page(width: i64) -> FieldValue {
    Group(vec![
        Whole(width),
        Whole(8_000_000),
        Nothing,
        Nothing,
        List(vec![]),
        Nothing,
        Text(String::new()),
        List(vec![]),
    ])
}

fn row(id: i64, kind: i64, facts: FieldValue) -> FieldValue {
    let lists = if kind == 4 {
        vec![List(vec![])]
    } else {
        vec![]
    };
    Group(vec![Whole(id), Whole(kind), facts, List(lists)])
}

fn made(id: i64) -> FieldValue {
    Group(vec![Whole(1), row(id, 4, page(6_000_000))])
}

fn splice(place: i64, from: &[i64], to: &[i64]) -> FieldValue {
    let ids = |s: &[i64]| List(s.iter().copied().map(Whole).collect());
    Group(vec![
        Whole(4),
        Whole(1),
        Whole(1),
        Whole(place),
        ids(from),
        ids(to),
    ])
}

#[test] // Rec 11, Opn 11
fn unordered_allocations_spliced_and_retired_do_not_free_their_numbers() {
    let pair = change(
        ATLAS,
        3,
        vec![made(4), made(3), splice(0, &[], &[3, 4])],
        vec![],
    );
    let reordered = change(
        &pair,
        4,
        vec![splice(1, &[4], &[]), splice(0, &[], &[4])],
        vec![],
    );
    let view = read(&reordered, (4, 4, 4), None);
    let docket = view
        .document
        .row(Identity::STARTING_DOCKET)
        .expect("docket");
    let ids: Vec<_> = docket.order().map(Identity::value).collect();
    assert_eq!(ids, [4, 3]);
    let remove = Group(vec![Whole(2), row(4, 4, page(6_000_000))]);
    let retire = change(&reordered, 5, vec![splice(0, &[4], &[]), remove], vec![]);
    let retired = read(&retire, (5, 5, 4), None);
    for (write, issue) in [
        (made(4), "not_by_the_rules"),
        (own(4, page(6_000_000), page(5_000_000)), "does_not_fit"),
    ] {
        let later = change(&retire, 6, vec![write], vec![]);
        let result = read(&later, (5, 6, 4), Some(issue));
        assert_eq!(result.document, retired.document);
    }
}

#[test] // Rec 5, Opn 11
fn touching_edits_empty_effect_and_repeated_fresh_identity_stop_atomically() {
    let edited = own(0, title("Atlas"), title("Revised"));
    let remove = Group(vec![Whole(2), row(3, 4, page(6_000_000))]);
    let link = splice(0, &[], &[3]);
    for writes in [
        vec![made(3), remove.clone()],
        vec![made(3), remove, made(3), link.clone()],
        vec![made(3), made(4), link, splice(1, &[], &[4])],
        vec![edited.clone(), own(0, title("Revised"), title("Final"))],
        vec![edited.clone(), splice(0, &[], &[])],
        vec![
            own(0, title("Atlas"), title("Atlas")),
            made(3),
            splice(0, &[], &[3]),
        ],
    ] {
        let data = change(ATLAS, 3, writes, vec![]);
        let view = read(&data, (2, 3, 2), Some("not_by_the_rules"));
        assert_eq!(view.document.snapshot().rows.len(), 3);
    }
    let two = change(
        ATLAS,
        3,
        vec![made(3), made(4), splice(0, &[], &[3, 4])],
        vec![],
    );
    let successive = change(
        &two,
        4,
        vec![
            splice(1, &[4], &[]),
            splice(0, &[3], &[]),
            Group(vec![Whole(2), row(4, 4, page(6_000_000))]),
            Group(vec![Whole(2), row(3, 4, page(6_000_000))]),
        ],
        vec![],
    );
    read(&successive, (3, 4, 4), Some("not_by_the_rules"));
}

#[test] // Rec 4, Opn 11
fn source_evidence_and_a_late_write_failure_preserve_the_starting_state() {
    let writes = vec![
        made(3),
        own(3, page(6_000_000), page(1_000_000)),
        splice(0, &[], &[3]),
    ];
    for (id, list, accepted) in [
        (0, Whole(0), true),
        (0, Nothing, true),
        (1, Whole(1), true),
        (2, Whole(1), false),
        (3, Nothing, false),
        (99, Nothing, false),
    ] {
        let data = change(ATLAS, 3, writes.clone(), vec![Group(vec![Whole(id), list])]);
        if accepted {
            read(&data, (3, 3, 3), None);
        } else {
            read(&data, (2, 3, 2), Some("not_by_the_rules"));
        }
    }
    let data = change(ATLAS, 3, writes, vec![]);
    let remove = Group(vec![Whole(2), row(3, 4, page(1_000_000))]);
    let invalid_source = change(
        &data,
        4,
        vec![splice(0, &[3], &[]), remove],
        vec![Group(vec![Whole(3), Nothing])],
    );
    read(&invalid_source, (3, 4, 3), Some("not_by_the_rules"));
    let bad = change(&data, 4, vec![made(4), splice(2, &[], &[4])], vec![]);
    let later = change(&bad, 5, vec![own(0, title("Atlas"), title("Late"))], vec![]);
    let view = read(&later, (3, 5, 3), Some("does_not_fit"));
    let finding = &view.report.findings[0];
    assert_eq!((finding.before, finding.after), (Some(3), Some(5)));
    assert_eq!(usize::try_from(finding.offset), Ok(data.len()));
    assert_eq!(view.document, read(&data, (3, 3, 3), None).document);
}

#[test] // Rec 3, Rec 4
fn duplicate_names_bad_types_and_empty_unknown_owners_are_distinguished() {
    let source = Group(vec![Whole(2), Nothing]);
    let rename = own(0, title("Atlas"), title("Other"));
    let double = change(ATLAS, 3, vec![rename], vec![source.clone(), source]);
    read(&double, (2, 2, 2), Some("unsound_run"));
    for (earlier, new) in [(title("Atlas"), title("Next")), (page(9), page(8))] {
        let missing = change(ATLAS, 3, vec![own(99, earlier, new)], vec![]);
        // Ruling 3 (Rec 4): allocated shapes join, but the missing owner cannot fit.
        let stop = read(&missing, (2, 3, 2), Some("does_not_fit"));
        assert!(stop.unsupported.is_none());
    }
    let reserved = Group(vec![
        Whole(4),
        Whole(1),
        Whole(2),
        Whole(0),
        List(vec![]),
        List(vec![Group(vec![Whole(3), Nothing])]),
    ]);
    let data = change(ATLAS, 3, vec![made(3), reserved], vec![]);
    let view = read(&data, (2, 3, 2), Some("field_not_supported"));
    assert_eq!(
        view.report.findings[0].refusal.cause,
        InTheWay::Field {
            row: 1,
            kind: 2,
            group: FieldGroup::Lists,
            slot: 2
        }
    );
    let mixed = change(ATLAS, 3, vec![own(99, title("Atlas"), page(8))], vec![]);
    read(&mixed, (2, 2, 2), Some("unsound_run"));
}

#[test] // Add 4, Add 5
fn saved_metadata_obeys_given_limits_and_worked_from_reductions() {
    let rename = own(0, title("Atlas"), title("Revised"));
    let item = |name: &str| Group(vec![Text(name.into()), Bytes(vec![])]);
    let thing = |id| Group(vec![Whole(id), Nothing]);
    let list = |id, slot| Group(vec![Whole(id), Whole(slot)]);
    let many = (0..65).map(|n| item(&format!("input {n}"))).collect();
    for metadata in [
        (vec![item("same"), item("same")], vec![]),
        (many, vec![]),
        (vec![], vec![thing(2), thing(1)]),
        (vec![], vec![thing(1), list(1, 1)]),
        (vec![], vec![list(0, 0), thing(1)]),
    ] {
        let bytes = change_with_metadata(ATLAS, 3, vec![rename.clone()], metadata);
        let stopped = read(&bytes, (2, 3, 2), Some("not_by_the_rules"));
        assert!(stopped.unsupported.is_none());
    }
    let valid = change_with_metadata(
        ATLAS,
        3,
        vec![rename],
        (vec![item("a"), item("b")], vec![thing(1)]),
    );
    assert_eq!(read(&valid, (2, 3, 2), None).unsupported, Some(3));
}

fn padded(a: FieldValue, b: FieldValue) -> FieldValue {
    Group(vec![a, b, Nothing, Text(String::new()), List(vec![])])
}
fn labelled(bytes: &[u8], label: &str) -> FieldValue {
    padded(Bytes(fingerprint(bytes).into()), Text(label.into()))
}
fn asset(bytes: &[u8]) -> FieldValue {
    labelled(bytes, "Art")
}
fn check_asset_updates(base: &[u8], data: &[u8], payload: &[u8]) {
    let renamed = change(
        data,
        4,
        vec![own(3, asset(payload), labelled(payload, "Renamed"))],
        vec![],
    );
    assert_eq!(
        read(&renamed, (4, 4, 5), None)
            .document
            .row(Identity::new(3).expect("asset id"))
            .expect("live asset")
            .own,
        Own::Asset {
            fingerprint: fingerprint(payload),
            label: "Renamed".into()
        }
    );
    let fresh_rebind = change(
        base,
        3,
        vec![
            Group(vec![Whole(1), row(3, 5, asset(payload))]),
            own(3, asset(payload), asset(b"other")),
        ],
        vec![],
    );
    read(&fresh_rebind, (2, 3, 2), Some("not_by_the_rules"));
}

#[test] // Opn 11
fn binding_changes_are_checked_on_the_published_revision() {
    let original = |hidden| padded(Whole(3), Whole(hidden));
    let format = |reference| padded(reference, Whole(2));
    let attach = |n, k, data| Group(vec![Whole(1), row(n, k, data)]);
    let payload = b"origin";
    let base = [
        &ATLAS[..132],
        &part(3, payload, fingerprint(payload)),
        &ATLAS[132..],
    ]
    .concat();
    let data = change(
        &base,
        3,
        vec![
            attach(3, 5, asset(payload)),
            attach(4, 6, original(0)),
            attach(5, 7, format(Whole(4))),
        ],
        vec![],
    );
    let imported = read(&data, (3, 3, 5), None);
    check_asset_updates(&base, &data, payload);
    let detach = own(5, format(Whole(4)), format(Nothing));
    let show = own(4, original(0), original(1));
    for writes in [
        vec![detach.clone()],
        vec![own(3, asset(payload), asset(b"other"))],
        vec![
            attach(6, 6, original(0)),
            own(5, format(Whole(4)), format(Whole(6))),
        ],
    ] {
        let invalid = change(&data, 4, writes, vec![]);
        let view = read(&invalid, (3, 4, 5), Some("not_by_the_rules"));
        assert_eq!(view.document, imported.document);
    }
    let restored = change(
        &data,
        4,
        vec![detach, show, own(5, format(Nothing), format(Whole(4)))],
        vec![],
    );
    let view = read(&restored, (4, 4, 5), None);
    let reference = view
        .document
        .row(Identity::new(4).expect("original"))
        .expect("retained");
    assert!(matches!(reference.own, Own::Original { .. }));
    assert_ne!(view.document, imported.document);
}
