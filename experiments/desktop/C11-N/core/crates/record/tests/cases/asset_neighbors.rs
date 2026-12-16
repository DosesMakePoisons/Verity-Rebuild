//! Record numbers around missing asset bytes, both at open and on demand (Opn 8, Ast 2).
//! Used by: the public Change replay tests.
use super::{ATLAS, Folder, Group, Whole, asset, change, fingerprint, part, row};
use crate::cases::table::Table;
use std::{fs, io::Read};
use verity_record::{Coverage, FileFinding, FileRefusal, InTheWay, Inspection, open_file};

const ORIGINAL: &[u8] = b"other file";

fn with_asset_row() -> Vec<u8> {
    let write = Group(vec![Whole(1), row(3, 5, asset(ORIGINAL))]);
    change(ATLAS, 3, vec![write], vec![])
}

fn corrupt_copy() -> Vec<u8> {
    part(3, b"other tile", fingerprint(ORIGINAL))
}

fn missing(
    offset: usize,
    bytes: usize,
    (before, after): (Option<u64>, Option<u64>),
) -> FileFinding {
    FileFinding {
        refusal: FileRefusal {
            kind: verity_record::RefusalKind::Record(
                verity_record::RecordRefusal::AssetBytesMissing,
            ),
            cause: InTheWay::Fingerprint(fingerprint(ORIGINAL)),
            part: "record",
            name: "asset_bytes_missing",
            sentence: "The bytes of a picture or font are lost or wrong.",
        },
        offset: u64::try_from(offset).expect("asset offset"),
        byte_count: u64::try_from(bytes).expect("asset extent"),
        before,
        after,
    }
}

fn check_failed_lookup(view: &mut Inspection, expected: &FileFinding) {
    let failure = view
        .asset_bytes(fingerprint(ORIGINAL))
        .expect_err("no intact copy");
    assert_eq!(failure.refusal.part, expected.refusal.part);
    assert_eq!(failure.refusal.name, expected.refusal.name);
    assert_eq!(failure.refusal.sentence, expected.refusal.sentence);
    assert_eq!(failure.refusal.cause, expected.refusal.cause);
    assert_eq!(view.report.findings, std::slice::from_ref(expected));
    assert_eq!(failure.report.as_deref(), Some(&view.report));
    assert!(view.report.warning.is_none());
}

fn check_change(bytes: &[u8], expected: &FileFinding) {
    let dir = Folder::new("asset-neighbors");
    let path = dir.path();
    fs::write(&path, bytes).expect("closed native file");
    let result = open_file(&path).expect("Change inspection");
    assert!(result.unsupported.is_none());
    let mut view = result;
    if expected.byte_count == 0 {
        assert_eq!(view.report.findings, std::slice::from_ref(expected));
    } else {
        assert!(view.report.findings.is_empty());
    }
    let snapshot = view.document.snapshot();
    assert_eq!(snapshot.counter, 3);
    check_failed_lookup(&mut view, expected);
    check_failed_lookup(&mut view, expected);
    assert_eq!(view.document.snapshot(), snapshot);
    assert_eq!(view.coverage, Coverage::Current);
    assert_eq!(view.report.state_at.expect("accepted Change").number, 3);
    assert_eq!(view.report.last_joined, view.report.state_at);
    assert_eq!(usize::try_from(view.report.verified_end), Ok(bytes.len()));
    assert!(view.report.first_unapplied.is_none());
    assert_eq!(fs::read(&path).expect("unchanged input"), bytes);
}

#[test] // Ast 2, Opn 8
fn absent_payload_at_eof_names_the_last_record_at_open_and_lookup() {
    let bytes = with_asset_row();
    check_change(&bytes, &missing(bytes.len(), 0, (Some(3), None)));
}

#[test] // Ast 2, Opn 8
fn corrupt_payload_uses_the_records_on_either_side_of_the_asset_run() -> Result<(), String> {
    let mut table = Table::default();
    let history = with_asset_row();
    let corrupt = corrupt_copy();
    let other = part(3, b"verified picture", fingerprint(b"verified picture"));
    for (offset, neighbors) in [
        (132, (None, Some(1))),
        (379, (Some(1), Some(2))),
        (1337, (Some(2), Some(3))),
        (history.len(), (Some(3), None)),
    ] {
        table.check(format!("asset offset {offset}"), || {
            let (prefix, suffix) = history.split_at(offset);
            let bytes = [prefix, &corrupt, &other, suffix].concat();
            check_change(&bytes, &missing(offset, corrupt.len(), neighbors));
        });
    }
    table.finish()
}

#[test] // Ast 2
fn only_the_latest_corrupt_extent_is_reported_when_all_copies_fail() {
    let history = with_asset_row();
    let (header, records) = history.split_at(132);
    let bad = corrupt_copy();
    let earlier = [header, &bad, records].concat();
    let all_bad = [earlier.as_slice(), &bad].concat();
    check_change(
        &all_bad,
        &missing(earlier.len(), bad.len(), (Some(3), None)),
    );
}

#[test] // Ast 2
fn an_earlier_good_copy_prevents_a_missing_finding() {
    let history = with_asset_row();
    let (header, records) = history.split_at(132);
    let bad = corrupt_copy();
    let good = part(3, ORIGINAL, fingerprint(ORIGINAL));
    let bytes = [header, &good, records, &bad].concat();
    let dir = Folder::new("asset-fallback");
    let path = dir.path();
    fs::write(&path, &bytes).expect("closed native file");
    let mut view = open_file(&path).expect("Change inspection");
    let mut retrieved = Vec::new();
    view.asset_bytes(fingerprint(ORIGINAL))
        .expect("earlier intact copy")
        .read_to_end(&mut retrieved)
        .expect("complete original");
    assert_eq!(retrieved, ORIGINAL);
    assert!(view.report.findings.is_empty() && view.report.warning.is_none());
    assert_eq!(fs::read(&path).expect("unchanged input"), bytes);
}

#[test] // Opn 8
// Ruling 6: asset evidence includes both neighbors on every open.
fn asset_lookup_reports_both_neighbors() {
    let dir = Folder::new("earlier-asset-reports");
    let path = dir.path();
    let bad = corrupt_copy();
    let bytes = [&ATLAS[..379], &bad, &ATLAS[379..]].concat();
    fs::write(&path, &bytes).expect("closed native file");
    {
        let mut view = open_file(&path).expect("checked file");
        assert!(view.report.findings.is_empty());
        check_failed_lookup(&mut view, &missing(379, bad.len(), (Some(1), Some(2))));
        assert_eq!(view.coverage, Coverage::Current);
        assert_eq!(view.report.state_at.expect("base").number, 2);
    }
    assert_eq!(fs::read(&path).expect("unchanged input"), bytes);
}
