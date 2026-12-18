//! Record file and disk checks using the frozen 1,337-byte Atlas example.
//! Used by: cargo test and the Record acceptance gate.
#![allow(
    clippy::expect_used,
    reason = "A missing fixture value must fail its test at that assertion."
)]
#![allow(
    clippy::indexing_slicing,
    reason = "Offsets below pin published Atlas byte positions and fail on changed output."
)]
use crate::cases::table::Table;
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};
use verity_document::{
    Alignment, BaseStyle, DocketFacts, Facing, Formats, ProjectFacts, ProjectStart, Slant,
};
use verity_numbers::length::Length;
use verity_record::FieldValue::{self, Bytes, Group, List, Nothing, Text, Whole};
use verity_record::{
    ActorKind, Coverage, FieldGroup, InTheWay, create_new, document_fields, fingerprint,
    open_document, open_file,
};
const ATLAS: &[u8] = include_bytes!("fixtures/atlas.bin");
#[path = "cases/folder.rs"]
mod folder;
#[path = "cases/manifest.rs"]
mod manifest;
#[path = "cases/table.rs"]
pub(crate) mod table;
pub(crate) use folder::Folder;

pub(crate) fn start() -> ProjectStart {
    let length = |n| Length::new(n).expect("fixture length");
    ProjectStart {
        project: ProjectFacts {
            title: "Atlas".into(),
            author: "Ada".into(),
            language: "en".into(),
        },
        docket: DocketFacts {
            name: "Main".into(),
            pagination: verity_document::DocketPagination::legacy(Facing::Single, 1),
        },
        style: BaseStyle {
            name: "Body".into(),
            formats: Formats {
                family: "Serif".into(),
                size: length(609_600),
                weight: 400,
                slant: Slant::Upright,
                language: "en".into(),
                alignment: Alignment::Start,
                leading: length(711_200),
                start_indent: length(0),
                end_indent: length(0),
                first_indent: length(0),
                space_before: length(0),
                space_after: length(0),
                hyphenation: false,
            },
        },
    }
}
fn project() -> [u8; 32] {
    std::array::from_fn(|n| u8::try_from(n).expect("project byte"))
}
fn write_atlas(path: &Path) {
    fs::write(path, ATLAS).expect("write public example");
}
fn part(kind: u8, body: &[u8], seal: [u8; 32]) -> Vec<u8> {
    let mut part = vec![0x89, 0x56, 0x45, 0x52, 0x49, 0x54, 0x59, 0x0a, kind];
    part.extend(
        u64::try_from(body.len())
            .expect("fixture size")
            .to_be_bytes(),
    );
    let head = fingerprint(&part);
    part.extend(&head[..4]);
    part.extend(body);
    part.extend(seal);
    part
}
fn field(value: &FieldValue) -> Vec<u8> {
    let (tag, count, data) = match value {
        Nothing => return vec![0],
        Whole(n) => return [vec![1], n.to_be_bytes().to_vec()].concat(),
        Text(v) => (3, v.len(), v.as_bytes().to_vec()),
        Bytes(v) => (4, v.len(), v.clone()),
        List(items) | Group(items) => (
            if matches!(value, List(_)) { 5 } else { 6 },
            items.len(),
            items.iter().flat_map(field).collect(),
        ),
    };
    [
        vec![tag],
        u64::try_from(count)
            .expect("fixture count")
            .to_be_bytes()
            .to_vec(),
        data,
    ]
    .concat()
}
fn edit_record(form: i64) -> Vec<u8> {
    let own = |title: &str| {
        Group(vec![
            Text(title.into()),
            Text("Ada".into()),
            Text("en".into()),
            List(vec![]),
        ])
    };
    let write = Group(vec![Whole(3), Whole(0), own("Atlas"), own("New Atlas")]);
    let body = field(&Group(vec![
        Whole(form),
        Bytes(project().into()),
        Whole(3),
        Bytes(ATLAS[1305..].into()),
        Whole(3),
        Whole(1),
        Nothing,
        List(vec![]),
        List(vec![]),
        Group(vec![List(vec![write])]),
    ]));
    part(2, &body, fingerprint(&body))
}
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut result = String::new();
    for b in bytes {
        write!(result, "{b:02x}").expect("string accepts bytes");
    }
    result
}
#[test] // Sea 4
fn published_sha_vectors() -> Result<(), String> {
    let mut table = Table::default();
    let bytes: Vec<u8> = (0..65).collect();
    for (n, hash) in [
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
    ] {
        table.check(format!("SHA input {n} bytes"), || {
            assert_eq!(hex(&fingerprint(&bytes[..n])), hash);
        });
    }
    table.check("Atlas roll seal", || {
        assert_eq!(fingerprint(&ATLAS[153..347]).as_slice(), &ATLAS[347..379]);
    });
    table.finish()
}
#[test] // Snp 3, Wri 3
fn create_matches_every_byte_and_preserves_other_names() {
    let dir = Folder::new("publish");
    let path = dir.path();
    let collision = dir.0.join(format!(".verity-{}-0.tmp", std::process::id()));
    fs::write(&collision, b"unrelated").expect("seed collision");
    let save = create_new(
        &path,
        project(),
        ActorKind::Person,
        "Ada",
        Some(1_796_904_000),
        start(),
    )
    .expect("publish");
    let bytes = fs::read(&path).expect("read published");
    assert_eq!(&bytes[153..347], &ATLAS[153..347]);
    assert_eq!(bytes, ATLAS);
    assert_eq!(
        fs::read_dir(&dir.0)
            .expect("target and original sentinel only")
            .count(),
        2
    );
    assert_eq!(save.byte_len, 1337);
    assert_eq!(save.head.number, 2);
    let refusal = create_new(&path, [9; 32], ActorKind::Importer, "Bee", None, start())
        .expect_err("taken path");
    assert_eq!(refusal.refusal.name, "file_exists");
    assert_eq!(fs::read(&path).expect("existing"), ATLAS);
    assert_eq!(
        fs::read(&collision).expect("other temporary name"),
        b"unrelated"
    );
    let other = dir.0.join("absent-time");
    create_new(&other, project(), ActorKind::Ai, "A", None, start()).expect("untimed");
    assert_eq!(open_file(&other).expect("untimed open").snapshot_time, None);
}
#[test] // Opn 4, Opn 6
fn joined_edit_replays_before_a_future_form() {
    let dir = Folder::new("chain");
    let path = dir.path();
    let mut bytes = ATLAS.to_vec();
    bytes.extend(edit_record(1));
    fs::write(&path, &bytes).expect("append joined edit");
    let view = open_file(&path).expect("checked prefix");
    // Ruling 6: the common reader applies the joined edit.
    assert_eq!(view.coverage, Coverage::Current);
    assert_eq!(view.report.state_at.expect("edit").number, 3);
    assert_eq!(
        view.report
            .last_joined
            .expect("physically joined edit")
            .number,
        3
    );
    assert_eq!(view.report.verified_end, view.report.captured_len);
    assert!(view.report.first_unapplied.is_none());
    drop(view);
    bytes.extend(edit_record(8));
    fs::write(&path, &bytes).expect("add future form");
    let error = open_file(&path).expect_err("later form beyond replay");
    assert_eq!(
        error.refusal.cause,
        InTheWay::Version {
            found: 8,
            supported: 1
        }
    );
    assert_eq!(fs::read(path).expect("unchanged"), bytes);
}
#[test] // Opn 7, Opn 8
fn rejected_candidate_retains_join_and_findings() {
    let dir = Folder::new("broken");
    let path = dir.path();
    let mut bytes = ATLAS.to_vec();
    bytes[628] = 1;
    let seal = fingerprint(&bytes[400..1305]);
    bytes[1305..].copy_from_slice(&seal);
    fs::write(&path, &bytes).expect("write verified broken candidate");
    let failure = open_file(&path).expect_err("invalid counter");
    assert_eq!(failure.refusal.name, "no_snapshot_readable");
    let report = failure.report.expect("candidate evidence");
    assert_eq!(report.last_joined.expect("joined candidate").number, 2);
    assert_eq!(report.verified_end, 1337);
    assert!(report.state_at.is_none());
    let finding = &report.findings[0];
    assert_eq!(
        (finding.refusal.name, finding.offset, finding.byte_count),
        ("snapshot_unreadable", 379, 958)
    );
    assert!(matches!(&finding.refusal.cause,InTheWay::Findings(v) if !v.is_empty()));
}
#[test] // Ast 2
fn asset_lookup_uses_captured_extent_and_verified_bytes() {
    let dir = Folder::new("assets");
    let path = dir.path();
    let original = vec![42; 16_433];
    let hash = fingerprint(&original);
    let good = part(3, &original, hash);
    let bad = part(3, b"bad", hash);
    fs::write(&path, [ATLAS, &good, &bad].concat()).expect("write candidates");
    let mut view = open_file(&path).expect("open");
    let mut read = Vec::new();
    view.asset_bytes(hash)
        .expect("fallback")
        .read_to_end(&mut read)
        .expect("payload");
    assert_eq!(read, original);
    let other = fingerprint(b"later");
    fs::OpenOptions::new()
        .append(true)
        .open(&path)
        .expect("append")
        .write_all(&part(3, b"later", other))
        .expect("append part");
    let missing = view
        .asset_bytes(other)
        .expect_err("append outside captured extent");
    assert_eq!(missing.refusal.cause, InTheWay::Fingerprint(other));
    assert_eq!(
        view.report.findings.last().expect("missing").refusal.name,
        "asset_bytes_missing"
    );
    drop(view);
    fs::write(&path, [ATLAS, &bad].concat()).expect("only corrupt");
    let mut view = open_file(&path).expect("defer body check");
    assert!(view.report.findings.is_empty());
    assert!(view.asset_bytes(hash).is_err());
}
#[test] // Snp 1, Rec 11
fn seven_kinds_keep_links_members_and_spent_holes() {
    let dir = Folder::new("fields");
    let path = dir.path();
    write_atlas(&path);
    let view = open_file(&path).expect("open");
    let mut fields = document_fields(&view.document);
    let Group(docket) = &mut fields.rows[1] else {
        unreachable!("docket row")
    };
    docket[3] = List(vec![List(vec![Whole(7)]), List(vec![])]);
    let row = |id, kind, mut own: Vec<FieldValue>, lists| {
        own.extend([Nothing, Text(String::new()), List(vec![])]);
        Group(vec![Whole(id), Whole(kind), Group(own), List(lists)])
    };
    fields.rows.extend([
        row(
            4,
            5,
            vec![Bytes(vec![3; 32]), Text("Sample".into())],
            vec![],
        ),
        row(5, 6, vec![Whole(4), Whole(1)], vec![]),
        row(6, 7, vec![Whole(5), Whole(62)], vec![]),
        row(
            7,
            4,
            vec![Whole(100), Whole(200), Nothing, Whole(6), List(vec![])],
            vec![List(vec![])],
        ),
    ]);
    fields.counter = 10;
    let doc = open_document(fields.clone()).expect("populated");
    assert_eq!(document_fields(&doc), fields);
    let Group(page) = &mut fields.rows[6] else {
        unreachable!("page row")
    };
    let Group(own) = &mut page[2] else {
        unreachable!("own")
    };
    own[2] = Whole(0);
    assert!(matches!(
        open_document(fields).map_err(|error| error.refusal.cause),
        Err(InTheWay::Field {
            row: 6,
            kind: 4,
            group: FieldGroup::Own,
            slot: 3
        })
    ));
}

#[path = "cases/chain.rs"]
mod chain;
#[path = "cases/change_replay.rs"]
mod change_replay;
mod deep_cases;
#[path = "cases/eof_regression.rs"]
mod eof_regression;
mod folios;
mod foundation;
#[path = "cases/grouped.rs"]
mod grouped;
#[path = "cases/header_gap.rs"]
mod header_gap;
#[path = "cases/journal_read.rs"]
mod journal_read;
#[cfg(windows)]
#[path = "cases/moved_folder.rs"]
mod moved_folder;
mod native_file;
#[path = "cases/open_scan.rs"]
mod open_scan;
#[path = "cases/physical.rs"]
mod physical;
#[path = "cases/post_coverage.rs"]
mod post_coverage;
#[path = "cases/read_disk.rs"]
mod read_disk;
#[path = "cases/record_spelling.rs"]
mod record_spelling;
#[path = "cases/refusals.rs"]
mod refusals;
#[path = "cases/review_cases.rs"]
mod review_cases;
mod roles;
#[path = "cases/snapshot_domain.rs"]
mod snapshot_domain;
#[path = "cases/storage_faults.rs"]
mod storage_faults;
#[path = "cases/title_append.rs"]
mod title_append;
