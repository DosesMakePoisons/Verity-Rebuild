//! Opn 2, Opn 5 and R9. Check the recovered state against an independent Atlas document.
//! Used by: the public Record file tests.
use super::read_disk::ReadDisk;
use super::{ATLAS, Folder, part, project, start};
use std::fs;
use verity_document::Document;
use verity_record::{Coverage, fingerprint, open_file};

#[derive(Debug, Copy, Clone)]
enum Damage {
    Header,
    Tail(u64),
}

/// Return a mismatch to the sweep so that every failing position is reported (X2).
fn has_expected_state(folder: &Folder, bytes: &[u8], expected: &Document, damage: Damage) -> bool {
    let path = folder.path();
    fs::write(&path, bytes).expect("write the case file");
    let Ok(view) = open_file(&path) else {
        return false;
    };
    matches_state(view, bytes, expected, damage)
}

fn matches_state(
    view: verity_record::Inspection,
    bytes: &[u8],
    expected: &Document,
    damage: Damage,
) -> bool {
    let (name, offset, length, coverage, neighbors) = match damage {
        Damage::Header => ("header_unsound", 0, 132, Coverage::Current, (None, Some(1))),
        Damage::Tail(count) => (
            "unsound_run",
            1337,
            count,
            Coverage::Prefix,
            (Some(2), None),
        ),
    };
    let report = view.report;
    let [finding] = report.findings.as_slice() else {
        return false;
    };
    view.project == project()
        && view.document == *expected
        && view.coverage == coverage
        && report.verified_end == offset
        && report.captured_len == u64::try_from(bytes.len()).expect("small file")
        && report
            .state_at
            .is_some_and(|head| head.number == 2 && head.seal == ATLAS[1305..])
        && report.last_joined == report.state_at
        && report.first_unapplied.map(|stop| stop.offset)
            == (coverage == Coverage::Prefix).then_some(offset)
        && report
            .warning
            .is_some_and(|warning| warning.contains("Showing record 2."))
        && (finding.refusal.name, finding.offset, finding.byte_count) == (name, offset, length)
        && (finding.before, finding.after) == neighbors
}

/// Flips each bit of the header bytes in `places` and names every bit that stranded the file.
/// Opn 5: record 1 joins the header's fingerprint whether or not the header's own part is
/// sound. R9: a document is never stranded. The four cases below take 33 bytes each, which
/// together are the header's 132, so that each ends far inside the gate's limit of three
/// seconds: one case over all 1,056 bits ran past it on a busy machine.
fn check_header_bits(places: std::ops::Range<usize>) {
    let folder = Folder::new("header-bits");
    let expected = Document::new(start()).expect("Atlas document");
    let every_bit = places.flat_map(|place| (0..8_u8).map(move |bit| (place, bit)));
    let mut failed = Vec::new();
    for (place, bit) in every_bit {
        let mut bytes = ATLAS.to_vec();
        bytes[place] ^= 1 << bit;
        if !has_expected_state(&folder, &bytes, &expected, Damage::Header) {
            failed.push((place, bit));
        }
    }
    assert!(
        failed.is_empty(),
        "header bits that stranded the file: {failed:?}"
    );
}

#[test]
fn one_wrong_bit_in_header_bytes_0_to_32_still_opens_the_document() {
    check_header_bits(0..33);
}

#[test]
fn one_wrong_bit_in_header_bytes_33_to_65_still_opens_the_document() {
    check_header_bits(33..66);
}

#[test]
fn one_wrong_bit_in_header_bytes_66_to_98_still_opens_the_document() {
    check_header_bits(66..99);
}

#[test]
fn one_wrong_bit_in_header_bytes_99_to_131_still_opens_the_document() {
    check_header_bits(99..132);
}

#[test]
fn a_megabyte_of_marker_first_bytes_is_one_unsound_run() {
    // Opn 2: the bytes passed over are one unsound run, whatever they hold. The byte 0x89
    // begins a marker. The budget allows two scans, including the seven-byte overlaps.
    let folder = Folder::new("marker-bytes");
    let bytes = [ATLAS, &vec![0x89_u8; 1_048_576][..]].concat();
    let expected = Document::new(start()).expect("Atlas document");
    let path = folder.path();
    fs::write(&path, &bytes).expect("write the case file");
    let check = |limit| {
        let mut disk = ReadDisk::Budget(limit, "scan exceeded its byte budget");
        crate::inspect::open_on(&mut disk, &path)
            .is_ok_and(|view| matches_state(view, &bytes, &expected, Damage::Tail(1_048_576)))
    };
    assert!(!check(1));
    assert!(check(2_120_000));
    assert!(has_expected_state(
        &folder,
        &bytes,
        &expected,
        Damage::Tail(1_048_576)
    ));
}

#[test] // Opn 2
fn a_sound_part_is_found_where_its_marker_lies_across_two_reads() {
    // The scan reads 8,192 bytes at a time from the byte after the run's first. A part is
    // placed at each of the eleven places around the end of the first read, so its
    // eight-byte marker lies before, across and after that edge.
    let folder = Folder::new("marker-edge");
    let document = Document::new(start()).expect("Atlas document");
    let opaque = part(9, b"kept", fingerprint(b"kept"));
    let mut failed = Vec::new();
    for gap in 8_185..=8_195_usize {
        let bytes = [ATLAS, &vec![0_u8; gap][..], &opaque].concat();
        let expected = u64::try_from(gap).expect("small gap");
        if !has_expected_state(&folder, &bytes, &document, Damage::Tail(expected)) {
            failed.push(gap);
        }
    }
    assert!(
        failed.is_empty(),
        "gaps whose following part was missed: {failed:?}"
    );
}

#[test] // Wri 4
fn a_rejected_name_cannot_leave_a_temporary_file() {
    let folder = Folder::new("invalid-name");
    let target = folder.0.join("invalid\0name");
    let failure = verity_record::create_new(
        &target,
        project(),
        verity_record::ActorKind::Person,
        "Ada",
        None,
        start(),
    )
    .expect_err("embedded NUL");
    assert_eq!(failure.refusal.name, "disk_refused");
    assert_eq!(fs::read_dir(&folder.0).expect("no leftover").count(), 0);
}

#[test] // Wri 3
fn invalid_name_is_rejected_before_staging() {
    use crate::write::{NewProject, create_on, staging::Temporary};
    struct NoStaging;
    impl crate::disk::Disk for NoStaging {
        fn stage(&mut self, _: &std::path::Path) -> std::io::Result<Temporary> {
            unreachable!("Wri 3 must reject the target before staging")
        }
    }
    let input = NewProject {
        project: project(),
        actor_kind: verity_record::ActorKind::Person,
        actor_name: "Ada",
        time: None,
        start: start(),
    };
    let error = create_on(&mut NoStaging, std::path::Path::new("invalid\0name"), input)
        .expect_err("invalid name");
    assert_eq!(error.refusal.name, "disk_refused");
}

/// Wri 6. A failed publication must inspect the target through the same disk.
#[test]
fn uncertain_save_keeps_the_reopen_error_and_original_bytes() {
    use crate::write::{NewProject, create_on, staging::Temporary};
    use std::{io, path::Path};
    struct Uncertain;
    impl crate::disk::Disk for Uncertain {
        fn link(&mut self, _: &Temporary, _: &Path) -> io::Result<()> {
            Err(io::Error::other("link interrupted"))
        }
        fn open_read(&mut self, _: &Path) -> io::Result<fs::File> {
            Err(io::Error::other("reopen interrupted"))
        }
    }
    let folder = Folder::new("save-reopen");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("original");
    let input = NewProject {
        project: project(),
        actor_kind: verity_record::ActorKind::Person,
        actor_name: "Ada",
        time: Some(1_796_904_000),
        start: start(),
    };
    let error = create_on(&mut Uncertain, &path, input).expect_err("uncertain");
    assert_eq!(error.refusal.name, "write_outcome_unknown");
    assert_eq!(
        error.refusal.cause,
        verity_record::InTheWay::System("link interrupted".into())
    );
    assert!(error.report.is_none());
    let Some(crate::Recovery::Publication {
        observed: crate::PublicationCheck::Unreadable(refusal),
        ..
    }) = error.recovery.as_deref()
    else {
        unreachable!("missing fresh refusal")
    };
    assert_eq!(refusal.name, "file_not_read");
    assert_eq!(
        refusal.cause,
        crate::InTheWay::System("reopen interrupted".into())
    );
    assert_eq!(fs::read(path).expect("preserved"), ATLAS);
}

/// Opn 2. Ignore a marker before the start and a marker cut by the captured end.
#[test]
fn marker_search_respects_the_offset_and_extent() {
    use crate::wire::{MARKER, search_markers};
    let mut bytes = MARKER.to_vec();
    bytes.extend([0; 3]);
    let second = u64::try_from(bytes.len()).expect("second marker");
    bytes.extend(MARKER);
    let end = u64::try_from(bytes.len()).expect("captured end");
    let mut file = std::io::Cursor::new(bytes);
    let cut = end.checked_sub(1).expect("partial marker");
    assert_eq!(
        search_markers(&mut file, 1, end, |_, at| Ok(Some(at))).expect("second marker"),
        Some(second)
    );
    assert_eq!(
        search_markers(&mut file, 1, cut, |_, at| Ok(Some(at))).expect("cut marker"),
        None
    );
}
