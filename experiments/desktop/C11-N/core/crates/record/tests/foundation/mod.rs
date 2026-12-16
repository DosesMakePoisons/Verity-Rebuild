//! Rule-linked public checks from the independently frozen Record foundation suite.
//! Used by: the normal workspace test gate and changed-line fault planting.
#![allow(
    clippy::indexing_slicing,
    reason = "Fixture indices select explicitly numbered fields and bytes."
)]
#![allow(
    clippy::panic,
    reason = "An unexpected public outcome or malformed test fixture fails its case."
)]
#![allow(
    clippy::expect_used,
    reason = "Checked construction in a test must report a broken fixture."
)]
#[path = "examples.rs"]
mod examples;
use crate::cases::table::Table;
use FieldValue::{Bytes, Group, List, Nothing, Whole};
use examples::{PRINT, TOP, fields, list, minimal, replace, row, text, typed};
use verity_document::Document;
use verity_record::{
    DocumentFields, FieldGroup, FieldValue, InTheWay, document_fields, fingerprint, open_document,
};

fn from_hex(spelling: &str) -> Vec<u8> {
    let compact: String = spelling.split_whitespace().collect();
    (0..compact.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&compact[i..i.checked_add(2).expect("hex pair")], 16)
                .expect("the frozen fixture is well formed")
        })
        .collect()
}

#[test] // Sea 4
fn sea_four_digest_padding_boundaries() -> Result<(), String> {
    let mut table = Table::default();
    let cases = [
        (
            0,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        ),
        (
            55,
            "463eb28e72f82e0a96c0a4cc53690c571281131f672aa229e0d45ae59b598b59",
        ),
        (
            56,
            "da2ae4d6b36748f2a318f23e7ab1dfdf45acdc9d049bd80e59de82a60895f562",
        ),
        (
            63,
            "29af2686fd53374a36b0846694cc342177e428d1647515f078784d69cdb9e488",
        ),
        (
            64,
            "fdeab9acf3710362bd2658cdc9a29e8f9c757fcf9811603a8c447cd1d9151108",
        ),
        (
            65,
            "4bfd2c8b6f1eec7a2afeb48b934ee4b2694182027e6d0fc075074f2fabb31781",
        ),
    ];
    for (length, expected) in cases {
        table.check(format!("padding length {length}"), || {
            let input: Vec<u8> = (0..length).collect();
            assert_eq!(
                fingerprint(&input).as_slice(),
                from_hex(expected),
                "length {length}"
            );
        });
    }
    table.finish()
}

#[test] // Sea 10
fn sea_ten_complete_record_body_and_one_bit_neighbor() {
    let body = from_hex(
        "
        06 000000000000000a
        01 0000000000000001
        04 0000000000000020 0001020304050607 08090a0b0c0d0e0f
                            1011121314151617 18191a1b1c1d1e1f
        01 0000000000000001
        04 0000000000000020 af8a904b46240452 b0f299a999743c00
                            2c5b6a401bedcb82 bc4064aed917cccc
        01 0000000000000001
        01 0000000000000001
        01 000000006b1a9440
        05 0000000000000000
        05 0000000000000000
        06 0000000000000004
        01 0000000000000001
        01 0000000000000001
        00
        03 0000000000000003 416461
    ",
    );
    assert_eq!(body.len(), 194);
    let seal = from_hex("1ff48510383a9b464f4fdfc6bb43ed0fbb12bdc9a62c010b090a1dc1f560a294");
    assert_eq!(fingerprint(&body).as_slice(), seal);
    let mut changed = body;
    changed[193] ^= 1;
    assert_eq!(
        fingerprint(&changed).as_slice(),
        from_hex("f1cbb68ed33d537a5784673e7d4e752f9badfb5727ad4323ceb2d1407494f708")
    );
}

#[test] // Snp 1
fn exports_an_independently_constructed_document() {
    let expected = fields();
    let doc = Document::open(typed()).expect("the frozen fixture is well formed");
    assert_eq!(document_fields(&doc), expected);
}

#[test] // Snp 1
fn imports_all_supported_rows_and_retains_the_ceiling() {
    let expected = typed();
    let doc = open_document(fields()).expect("the frozen fixture is well formed");
    assert_eq!(doc.snapshot(), expected);
    assert_eq!(document_fields(&doc), fields());
}

fn extension() -> FieldValue {
    List(vec![Group(vec![
        text("Chart"),
        text("units"),
        Bytes(vec![0, 254, 3]),
    ])])
}

#[test] // Sea 2
fn each_populated_unsupported_slot_is_located_before_projection() -> Result<(), String> {
    let mut table = Table::default();
    let mut cases = vec![
        (0, 1, false, 4, extension()),
        (1, 2, false, 4, text("")),
        (1, 2, false, 5, text("Earlier")),
        (1, 2, false, 6, extension()),
        (1, 2, true, 2, List(vec![Group(vec![Whole(8), Nothing])])),
        (2, 3, false, 2, Whole(0)),
        (2, 3, false, 4, text("")),
        (2, 3, false, 5, text("Later")),
        (2, 3, false, 6, extension()),
        (3, 4, false, 3, Whole(0)),
        (3, 4, false, 5, List(vec![Whole(5)])),
        (3, 4, false, 6, text("")),
        (3, 4, false, 7, text("draft")),
        (3, 4, false, 8, extension()),
        (3, 4, true, 1, List(vec![Whole(5)])),
    ];
    for (occurrence, kind) in [(4, 5), (5, 6), (6, 7)] {
        cases.extend([
            (occurrence, kind, false, 3, text("")),
            (occurrence, kind, false, 4, text("kept")),
            (occurrence, kind, false, 5, extension()),
        ]);
    }
    assert_eq!(cases.len(), 24);
    table.each(
        cases,
        |(occurrence, _, lists, slot, _)| format!("row {occurrence}, list {lists}, slot {slot}"),
        |(occurrence, kind, lists, slot, populated)| {
            let mut bad = fields();
            replace(&mut bad.rows[occurrence], lists, slot, populated);
            let Err(InTheWay::Field {
                row,
                kind: found,
                group,
                slot: found_slot,
            }) = open_document(bad).map_err(|error| error.refusal.cause)
            else {
                panic!("expected unsupported field for kind {kind}, lists={lists}, slot {slot}")
            };
            assert_eq!((row, found, found_slot), (occurrence, kind, slot));
            assert_eq!(
                group,
                if lists {
                    FieldGroup::Lists
                } else {
                    FieldGroup::Own
                }
            );
        },
    );
    table.finish()
}

fn expect_malformed(v: DocumentFields, index: usize) {
    let Err(error) = open_document(v) else {
        panic!("expected malformed field on occurrence {index}");
    };
    assert_eq!(error.refusal.part, "record");
    assert_eq!(error.refusal.name, "malformed_field");
    assert_eq!(
        error.refusal.kind(),
        verity_record::RefusalKind::Record(verity_record::RecordRefusal::MalformedField)
    );
    assert_eq!(
        error.refusal.sentence,
        "A field in the document is malformed."
    );
    assert_eq!(error.refusal.cause, InTheWay::MalformedField { row: index });
}

#[test] // Sea 2, Sea 3
fn malformed_item_shape_and_outside_typed_domains() -> Result<(), String> {
    let mut table = Table::default();
    table.numbered(
        "field domain",
        [
            (0, false, 1, Whole(3)),
            (1, false, 2, Whole(0)),
            (1, false, 3, Whole(-1)),
            (2, false, 3, List(vec![Group(vec![Whole(1)])])),
            (3, false, 1, Whole(1_i64 << 53)),
            (4, false, 1, Bytes(vec![0; 31])),
            (5, false, 2, Whole(2)),
            (6, false, 1, text("6")),
            (0, true, 1, Whole(1)),
        ],
        |(occurrence, lists, slot, bad_value)| {
            let mut bad = fields();
            replace(&mut bad.rows[occurrence], lists, slot, bad_value);
            expect_malformed(bad, occurrence);
        },
    );
    table.numbered(
        "malformed row",
        [
            List(vec![]),
            Group(vec![Whole(4), Whole(4), Group(vec![])]),
            row(4, 8, vec![], vec![]),
            row(-1, 4, vec![], vec![]),
        ],
        |bad_row| {
            let mut bad = fields();
            bad.rows[3] = bad_row;
            expect_malformed(bad, 3);
        },
    );
    table.finish()
}

fn diagnoses(fields: DocumentFields) -> Vec<(&'static str, Vec<u64>)> {
    match open_document(fields).map_err(|error| error.refusal.cause) {
        Err(InTheWay::Findings(findings)) => findings
            .into_iter()
            .map(|finding| {
                assert_eq!(finding.part, "document");
                assert!(!finding.kind.sentence().is_empty());
                (
                    finding.kind.name(),
                    finding
                        .things
                        .into_iter()
                        .map(verity_document::Identity::value)
                        .collect(),
                )
            })
            .collect(),
        result => panic!("expected complete Document findings, received {result:?}"),
    }
}

#[test] // Sea 9
fn raw_counter_boundaries() -> Result<(), String> {
    let mut table = Table::default();
    for (counter, bad_ids) in [(0, vec![0, 1, 2]), (1, vec![0, 2]), (TOP + 1, vec![0])] {
        table.check(format!("invalid counter {counter}"), || {
            let mut input = minimal();
            input.counter = counter;
            let expected: Vec<_> = bad_ids
                .into_iter()
                .map(|i| ("identity_out_of_range", vec![i]))
                .collect();
            assert_eq!(diagnoses(input), expected, "raw ceiling {counter}");
        });
    }
    for counter in [2, TOP] {
        table.check(format!("valid counter {counter}"), || {
            let mut input = minimal();
            input.counter = counter;
            assert_eq!(
                open_document(input.clone())
                    .expect("the frozen fixture is well formed")
                    .snapshot()
                    .counter,
                counter
            );
            assert_eq!(
                document_fields(
                    &open_document(input.clone()).expect("the frozen fixture is well formed")
                ),
                input
            );
        });
    }
    table.finish()
}

#[test] // Opn 7
fn diagnostics_survive_permutation_and_keep_every_duplicate() {
    let mut input = minimal();
    let docket = input.rows[1].clone();
    let mut style = input.rows[2].clone();
    let Group(style_fields) = &mut style else {
        panic!("bad example style")
    };
    style_fields[0] = Whole(12);
    let asset = |i, bytes| {
        row(
            i,
            5,
            vec![Bytes(bytes), text("Image"), Nothing, text(""), list()],
            vec![],
        )
    };
    input.counter = 12;
    input.rows.extend([
        docket.clone(),
        docket,
        style,
        // Distinct fingerprints with identical holders must survive as two equal findings.
        asset(11, vec![7; 32]),
        asset(8, vec![7; 32]),
        asset(6, vec![7; 32]),
        asset(11, PRINT.to_vec()),
        asset(6, PRINT.to_vec()),
        asset(8, PRINT.to_vec()),
        asset(6, PRINT.to_vec()),
    ]);
    let expected = vec![
        ("identity_twice", vec![1]),
        ("identity_twice", vec![6]),
        ("identity_twice", vec![8]),
        ("identity_twice", vec![11]),
        ("name_twice", vec![1, 1, 1]),
        ("name_twice", vec![2, 12]),
        ("bytes_already_held", vec![6, 8, 11]),
        ("bytes_already_held", vec![6, 8, 11]),
        ("basis_not_allowed", vec![12]),
    ];
    assert_eq!(diagnoses(input.clone()), expected);
    input.rows.reverse();
    assert_eq!(diagnoses(input), expected);
}

#[test] // Opn 7
fn representable_broken_values_reach_document_together() {
    let before = open_document(fields()).expect("the frozen fixture is well formed");
    let previous = before.snapshot();
    let mut bad = fields();
    replace(&mut bad.rows[1], false, 1, text(" Bad"));
    replace(&mut bad.rows[3], false, 1, Whole(-5));
    replace(&mut bad.rows[1], false, 3, Whole(1_000_000));
    let expected = vec![
        ("name_not_allowed", vec![1]),
        ("size_not_positive", vec![4]),
        ("out_of_range", vec![1]),
    ];
    assert_eq!(diagnoses(bad), expected);
    assert_eq!(before.snapshot(), previous);
}

/// Gen 3 (owner ruling 2026-12-13). No file is involved in a raw row refusal.
#[test] // Gen 3
fn an_empty_list_is_not_a_document_row() {
    expect_malformed(
        DocumentFields {
            counter: 1,
            rows: vec![List(vec![])],
        },
        0,
    );
}
