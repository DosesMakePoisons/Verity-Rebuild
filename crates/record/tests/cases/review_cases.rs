//! Opn 2, Opn 5 and R9. Check both readers against an independent Atlas document.
//! Used by: the public Record file tests.
use super::{ATLAS, Folder, part, project, start};
use std::fs;
use verity_document::Document;
use verity_record::{Coverage, fingerprint, inspect_first_file, inspect_journal};

#[derive(Debug, Copy, Clone)]
enum Damage {
    Header,
    Tail(u64),
}

/// Return a mismatch to the sweep so that every failing position is reported (X2).
fn has_expected_state(folder: &Folder, bytes: &[u8], expected: &Document, damage: Damage) -> bool {
    let path = folder.path();
    fs::write(&path, bytes).expect("write the case file");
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
    let views = [
        inspect_first_file(&path),
        inspect_journal(&path).map(|journal| journal.inspection),
    ];
    views.into_iter().all(|result| {
        let Ok(view) = result else { return false };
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
            && (finding.name, finding.offset, finding.byte_count) == (name, offset, length)
            && (finding.before, finding.after) == neighbors
    })
}

#[test]
fn one_wrong_bit_anywhere_in_the_header_still_opens_the_document() {
    // Opn 5: record 1 joins the header's fingerprint whether or not the header's own part
    // is sound. R9: a document is never stranded. Every bit of the 132-byte header is tried.
    let folder = Folder::new("header-bits");
    let expected = Document::new(start()).expect("Atlas document");
    let every_bit = (0..132_usize).flat_map(|place| (0..8_u8).map(move |bit| (place, bit)));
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
fn a_megabyte_of_marker_first_bytes_is_one_unsound_run() {
    // Opn 2: the bytes passed over are one unsound run, whatever they hold. The byte 0x89
    // begins a marker. The budget allows two scans, including the seven-byte overlaps.
    let folder = Folder::new("marker-bytes");
    let bytes = [ATLAS, &vec![0x89_u8; 1_048_576][..]].concat();
    let expected = Document::new(start()).expect("Atlas document");
    let check = || has_expected_state(&folder, &bytes, &expected, Damage::Tail(1_048_576));
    #[cfg(feature = "io-fault-tests")]
    {
        use verity_record::test_support::{IoFault, IoPoint, with_io_faults};
        let budget = |limit| IoFault {
            point: IoPoint::ReadBudget(limit),
            message: "scan exceeded its byte budget".into(),
        };
        assert!(!with_io_faults(vec![budget(1)], check));
        assert!(with_io_faults(vec![budget(2_120_000)], check));
    }
    #[cfg(not(feature = "io-fault-tests"))]
    assert!(check());
}

#[test]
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

#[test]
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
