//! Captured scan regressions for Opn 2-5 and 8, exercised through the public opening calls.
use super::{ATLAS, Folder, edit_record, field, part, project};
use std::{fs, path::Path};
use verity_record::FieldValue::{Bytes, Group, Whole};
use verity_record::{FileFailure, InTheWay, Report, fingerprint, inspect_first_file};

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

/// The row's result when the file opens at its snapshot with one `header_unsound` finding.
const OPENS: &str = "opens at record 2";

fn check_damaged_header(report: &Report) {
    assert_eq!(report.verified_end, 0);
    assert!(report.first_unapplied.is_none());
    assert_eq!(report.state_at.map(|h| h.number), Some(2), "{report:?}");
    assert_eq!(report.last_joined.map(|h| h.number), Some(2));
    let found: Vec<_> = report.findings.iter().map(|f| (f.name, f.offset)).collect();
    assert_eq!(found, [("header_unsound", 0)]);
}

/// Checks one opening of a row: either it opens at its snapshot behind a damaged header,
/// or it is refused under `name`, with the newer form found where one was confirmed.
fn check_row(result: Result<Report, FileFailure>, name: &str, found: Option<i64>) {
    if name == OPENS {
        check_damaged_header(&result.expect("records 1 and 2 join a damaged header"));
        return;
    }
    let failure = result.expect_err("no usable state or confirmed newer form");
    assert_eq!(failure.refusal.name, name);
    assert_eq!(
        failure.refusal.cause,
        found.map_or(InTheWay::None, |found| InTheWay::Version {
            found,
            supported: 1
        })
    );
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
        // Nothing sound stands where the header should be, and records 1 and 2 still join
        // the header's fingerprint as worked from the project (Opn 3, Opn 5; R9).
        (vec![&foreign[..], &hidden, missing], OPENS, None),
        (
            vec![&corrupt[..], &incomplete, &short, missing],
            OPENS,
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
            check_row(result, name, found);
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
            InTheWay::Version {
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
        let report = result.expect("records 1 and 2 join the reconstructed header seal");
        check_damaged_header(&report);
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
    let third = u64::try_from(data.len()).expect("start of record 3");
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
        // Ruling 1 (Opn 6): gaps do not break the join. This edit is outside both readers' scope.
        assert_eq!(report.last_joined.map(|head| head.number), Some(3));
        assert_eq!(report.state_at.map(|head| head.number), Some(2));
        assert_eq!(report.first_unapplied.map(|p| p.offset), Some(third));
    }
    assert_eq!(fs::read(&path).expect("read-only calls"), data);
}

/// Ruling 1, Opn 2/6/8. Damage can precede either base record or the joined title.
#[test]
fn replay_can_pass_damage_without_verifying_the_gap() {
    use verity_record::{Coverage, inspect_changes, inspect_journal};
    let original = include_bytes!("../journal_fixtures/complete-append.verity");
    let folder = Folder::new("replay-after-gap");
    let path = folder.path();
    let mut asset = part(3, b"picture", fingerprint(b"picture"));
    asset[0] ^= 1;
    let length = u64::try_from(asset.len()).expect("asset length");
    let mut expected = super::start();
    "Atlas revised".clone_into(&mut expected.project.title);
    let document = verity_document::Document::new(expected).expect("revised project");
    for (at, before, after) in [(132, None, 1), (379, Some(1), 2), (1337, Some(2), 3)] {
        let bytes = [&original[..at], &asset, &original[at..]].concat();
        fs::write(&path, &bytes).expect("write damaged asset");
        let offset = u64::try_from(at).expect("small fixture");
        for view in [
            inspect_journal(&path).expect("title").inspection,
            inspect_changes(&path).expect("changes").inspection,
        ] {
            assert_eq!(view.document, document, "gap at {at}");
            assert_eq!(view.coverage, Coverage::Current);
            let r = view.report;
            assert_eq!(r.verified_end, offset);
            assert_eq!(r.state_at, r.last_joined);
            assert_eq!(r.state_at.expect("joined title").number, 3);
            assert!(r.first_unapplied.is_none());
            assert_eq!(r.findings.len(), 1);
            let gap = &r.findings[0];
            assert_eq!(
                (gap.name, gap.offset, gap.byte_count),
                ("unsound_run", offset, length)
            );
            assert_eq!((gap.before, gap.after), (before, Some(after)));
            assert!(
                r.warning
                    .expect("damage warning")
                    .contains("Showing record 3.")
            );
        }
        assert_eq!(fs::read(&path).expect("unchanged"), bytes);
    }
}

/// Ruling 5 (Dmg 5, Opn 3). A complete Roll separates an absent save from a lost snapshot.
#[test]
fn cuts_on_each_side_of_the_first_seal() {
    let folder = Folder::new("cut-first-record");
    let path = folder.path();
    for end in [131, 132, 133, 152, 153, 346, 347, 378, 379, 380, 1336] {
        fs::write(&path, &ATLAS[..end]).expect("write prefix");
        let expected = if end < 379 {
            "not_a_save"
        } else {
            "no_snapshot_readable"
        };
        for result in opens(&path)
            .into_iter()
            .chain([verity_record::inspect_changes(&path).map(|v| v.inspection.report)])
        {
            let failure = result.expect_err("incomplete project");
            assert_eq!(failure.refusal.name, expected, "end {end}");
            let report = failure.report.expect("captured evidence");
            assert_eq!(
                report.last_joined.map(|r| r.number),
                (end >= 379).then_some(1)
            );
        }
    }
}

/// Opn 2 and 4: a bad metadata part can contain a sound record. An opaque part hides it.
#[test]
fn only_rejected_parts_are_searched_for_nested_records() {
    let original = include_bytes!("../journal_fixtures/complete-append.verity");
    let title = &original[ATLAS.len()..];
    let folder = Folder::new("nested-record");
    let path = folder.path();
    for (kind, seal, number) in [
        (2, [0; 32], 3),
        (2, fingerprint(title), 3),
        (39, fingerprint(title), 2),
    ] {
        let wrapper = part(kind, title, seal);
        fs::write(&path, [ATLAS, &wrapper].concat()).expect("write nested record");
        let view = verity_record::inspect_changes(&path).expect("base opens");
        let r = view.inspection.report;
        assert_eq!(r.state_at.expect("revision").number, number, "kind {kind}");
        if number == 3 {
            assert_eq!(r.verified_end, 1337);
            let spans: Vec<_> = r
                .findings
                .iter()
                .map(|f| (f.offset, f.byte_count, f.after))
                .collect();
            assert_eq!(spans, [(1337, 21, Some(3)), (1747, 32, None)]);
            assert_eq!(r.first_unapplied.expect("trailer").offset, 1747);
        } else {
            assert_eq!(r.verified_end, r.captured_len);
            assert!(r.findings.is_empty());
        }
    }
}

/// Ruling 1 preserves Opn 5 and Opn 6 stops. A damaged stretch cannot excuse a wrong seal.
#[test]
fn a_gap_before_a_break_does_not_hide_the_break() {
    let broken = include_bytes!("../native_file/fixtures/wrong-predecessor.bin");
    let folder = Folder::new("gap-then-break");
    let path = folder.path();
    fs::write(&path, [ATLAS, b"gap", &broken[ATLAS.len()..]].concat()).expect("write wrong seal");
    let r = verity_record::inspect_changes(&path)
        .expect("snapshot")
        .inspection
        .report;
    assert_eq!(r.verified_end, 1337);
    assert_eq!(r.last_joined.expect("snapshot").number, 2);
    let stop = r.first_unapplied.expect("break");
    assert_eq!((stop.offset, stop.number), (1340, Some(3)));
    let names: Vec<_> = r.findings.iter().map(|f| f.name).collect();
    assert_eq!(names, ["unsound_run", "does_not_join"]);
}

/// Opn 8: a recovered revision can be shown, but damage still needs the author's word.
#[test]
fn replay_after_a_gap_does_not_authorize_append() {
    use verity_record::{TitleEdit, append_title};
    let original = include_bytes!("../journal_fixtures/complete-append.verity");
    let bytes = [ATLAS, b"gap", &original[ATLAS.len()..]].concat();
    let folder = Folder::new("gap-before-append");
    let path = folder.path();
    fs::write(&path, &bytes).expect("write recoverable project");
    let request = TitleEdit {
        title: "Another title".into(),
        time: None,
        actor: 1,
        given: vec![],
        worked_from: vec![],
    };
    let failure = append_title(&path, request).expect_err("word needed");
    assert_eq!(failure.refusal.name, "word_needed");
    let report = failure.report.expect("recovered state");
    assert_eq!(report.state_at.expect("title").number, 3);
    assert_eq!(report.verified_end, 1337);
    assert_eq!(fs::read(&path).expect("unchanged"), bytes);
}
