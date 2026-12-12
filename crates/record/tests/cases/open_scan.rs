//! Captured scan regressions for Opn 2-5 and 8, exercised through the public opening calls.
use super::{ATLAS, Folder, edit_record, field, part, project};
use std::{fs, path::Path};
use verity_record::FieldValue::{Bytes, Group, Whole};
use verity_record::{Cause, FileFailure, Report, fingerprint, inspect_first_file};

fn opens(path: &Path) -> Vec<Result<Report, FileFailure>> {
    vec![
        inspect_first_file(path).map(|view| view.report),
        verity_record::inspect_journal(path).map(|view| view.inspection.report),
    ]
}

fn version(form: i64, project: [u8; 32], (number, seal, kind): (i64, &[u8], i64)) -> Vec<u8> {
    let bytes = field(&Group(vec![
        Whole(form),
        Bytes(project.into()),
        Whole(number),
        Bytes(seal.into()),
        Whole(kind),
    ]));
    part(2, &bytes, fingerprint(&bytes))
}

#[test]
fn late_project_uses_earliest_matching_authenticated_version() {
    let folder = Folder::new("late-project");
    let path = folder.path();
    let missing = &ATLAS[132..];
    let future = |form, id| version(form, id, (3, &ATLAS[1305..], 3));
    let matched = future(17, project());
    let foreign = future(9, [65; 32]);
    let second = future(23, project());
    let hidden = part(37, &second, fingerprint(&second));
    let mut short = matched.clone();
    short.pop();
    let mut corrupt = matched.clone();
    *corrupt.last_mut().expect("seal") ^= 1;
    let invalid = field(&Group(vec![
        Whole(8),
        Bytes(project().into()),
        Whole(3),
        Bytes(vec![0; 32]),
    ]));
    let incomplete = part(2, &invalid, fingerprint(&invalid));
    for (fragments, name, found) in [
        (
            vec![&foreign[..], &hidden, &matched, &second, missing],
            "newer_form",
            Some(17),
        ),
        (
            vec![&foreign[..], &hidden, missing],
            "no_snapshot_readable",
            None,
        ),
        (
            vec![&corrupt[..], &incomplete, &short, missing],
            "no_snapshot_readable",
            None,
        ),
        (vec![&matched[..]], "not_a_save", None),
        (
            vec![&ATLAS[132..379], &matched[..], &ATLAS[379..]],
            "newer_form",
            Some(17),
        ),
    ] {
        let data = fragments.concat();
        fs::write(&path, &data).expect("create private input");
        for result in opens(&path) {
            let failure = result.expect_err("no usable state or confirmed newer form");
            assert_eq!(failure.refusal.name, name);
            assert_eq!(
                failure.refusal.cause,
                found.map_or(Cause::None, |found| Cause::Version {
                    found,
                    supported: 1
                })
            );
        }
        assert_eq!(fs::read(&path).expect("read-only calls"), data);
    }
}

#[test]
fn every_authenticated_form_prefix_field_must_be_in_range() {
    let folder = Folder::new("form-domains");
    let path = folder.path();
    let maximum = 9_007_199_254_740_991;
    for (number, seal_length, kind, valid) in [
        (0, 32, 3, false),
        (maximum + 1, 32, 3, false),
        (3, 31, 3, false),
        (3, 33, 3, false),
        (3, 32, 0, false),
        (3, 32, 6, false),
        (1, 32, 1, true),
        (maximum, 32, 5, true),
    ] {
        let suffix = version(8, project(), (number, &vec![0x12; seal_length], kind));
        let data = [ATLAS, &suffix].concat();
        fs::write(&path, &data).expect("write fingerprinted form evidence");
        for result in opens(&path) {
            check_form_evidence(result, valid);
        }
        assert_eq!(fs::read(&path).expect("read-only open"), data);
    }
}

fn check_form_evidence(result: Result<Report, FileFailure>, valid: bool) {
    if valid {
        let failure = result.expect_err("recognized authenticated newer form");
        assert_eq!(failure.refusal.name, "newer_form");
        assert_eq!(
            failure.refusal.cause,
            Cause::Version {
                found: 8,
                supported: 1
            }
        );
    } else {
        let report = result.expect("invalid version prefix leaves the prior snapshot readable");
        assert_eq!(report.state_at.map(|h| h.number), Some(2));
        assert_eq!(report.verified_end, 1337);
    }
}

#[test]
fn rescanning_foreign_version_keeps_the_reconstructed_header_seal() {
    let folder = Folder::new("rescan-predecessor");
    let path = folder.path();
    let foreign = version(9, [65; 32], (3, &ATLAS[1305..], 3));
    let data = [&foreign[..], &ATLAS[132..]].concat();
    fs::write(&path, &data).expect("write foreign prefix and headerless ordinary records");
    for result in opens(&path) {
        let failure = result.expect_err("damage before the first record prevents replay");
        assert_eq!(failure.refusal.name, "no_snapshot_readable");
        let report = failure.report.expect("physical findings");
        let findings = report
            .findings
            .iter()
            .map(|f| (f.name, f.offset, f.byte_count, f.after))
            .collect::<Vec<_>>();
        assert_eq!(
            findings,
            [(
                "header_unsound",
                0,
                u64::try_from(foreign.len()).expect("small part"),
                Some(1)
            )]
        );
    }
    assert_eq!(fs::read(&path).expect("read-only open"), data);
}

#[test]
fn non_records_end_ranges_but_allow_later_record_neighbors() {
    let folder = Folder::new("following-record");
    let path = folder.path();
    let asset = part(3, b"abc", fingerprint(b"abc"));
    let opaque = part(39, b"xyz", fingerprint(b"xyz"));
    let record = edit_record(1);
    let mut data = ATLAS.to_vec();
    data.extend([0x7f]);
    data.extend(&asset);
    data.extend([0x7e, 0x7e]);
    data.extend(&opaque);
    data.extend(&record);
    let last = u64::try_from(data.len()).expect("small case");
    data.extend([0x7d]);
    data.extend(&opaque);
    fs::write(&path, &data).expect("create private input");
    for result in opens(&path) {
        let report = result.expect("checked prefix");
        let gaps = report
            .findings
            .iter()
            .map(|f| (f.name, f.offset, f.byte_count, f.before, f.after))
            .collect::<Vec<_>>();
        assert_eq!(
            gaps,
            [
                ("unsound_run", 1337, 1, Some(2), Some(3)),
                ("unsound_run", 1394, 2, Some(2), Some(3)),
                ("unsound_run", last, 1, Some(3), None)
            ]
        );
        assert_eq!(report.verified_end, 1337);
        assert_eq!(report.last_joined.map(|head| head.number), Some(2));
        assert_eq!(report.state_at, report.last_joined);
        assert_eq!(report.first_unapplied.map(|p| p.offset), Some(1337));
    }
    assert_eq!(fs::read(&path).expect("read-only calls"), data);
}
