//! Checked seven-kind state and read-to-EOF asset lookup (Cop 2, Ast 1–3, Opn 7).

#[test] // Ast 2
fn verified_asset_stream_detects_changes_after_lookup() -> io::Result<()> {
    let mut table = Table::default();
    for damage in [
        None,
        Some(io::ErrorKind::InvalidData),
        Some(io::ErrorKind::UnexpectedEof),
    ] {
        table.check(format!("asset damage {damage:?}"), || {
            check_stream(damage).expect("stream from original asset");
        });
    }
    table.finish().map_err(io::Error::other)
}

fn check_stream(damage: Option<io::ErrorKind>) -> io::Result<()> {
    use crate::cases::{ATLAS, Folder, part};
    use std::{
        fs,
        io::{Seek, SeekFrom, Write},
    };
    const CHANGED_AT: usize = ATLAS.len() + 21 + 8_300;
    let folder = Folder::new("live-asset");
    let path = folder.path();
    let bytes: Vec<u8> = (0..=254).cycle().take(20_007).collect();
    let hash = verity_record::fingerprint(&bytes);
    let asset = part(3, &bytes, hash);
    let original = [ATLAS, asset.as_slice()].concat();
    fs::write(&path, &original)?;
    let mut opened = checked(&path)?;
    let mut stream = opened
        .asset_bytes(hash)
        .map_err(|f| io::Error::other(format!("{f:?}")))?;
    let mut seen = vec![0; 17];
    stream.read_exact(&mut seen)?;
    let changed_at = u64::try_from(CHANGED_AT).expect("test offset");
    let mut disk = fs::OpenOptions::new().write(true).open(&path)?;
    match damage {
        Some(io::ErrorKind::UnexpectedEof) => disk.set_len(changed_at)?,
        Some(_) => {
            disk.seek(SeekFrom::Start(changed_at))?;
            disk.write_all(&[bytes[8_300] ^ 1])?;
        }
        None => (),
    }
    let result = stream.read_to_end(&mut seen);
    if let Some(error) = damage {
        assert_eq!(result.expect_err("changed asset must fail").kind(), error);
        assert!(bytes.starts_with(&seen));
        assert!(seen.len() < bytes.len());
    } else {
        result?;
        assert_eq!(seen, bytes);
    }
    Ok(())
}

use std::io::{self, Read};
use verity_record::{ActorKind, Coverage, Inspection, Report};

use super::diagnostic::{evidence, refusal};
use super::expected::{ORIGINAL, TIDAL_PROJECT, populated};
use super::support::InTheWay;
use super::support::{check_fixture, checked, digest, refused, unexpected, with_fixture};
use crate::cases::table::Table;

const SNAPSHOT_SEAL: &str = "789e00e08db71d117945aefd79c4072fa2e68b8ea6372caab0512c6f312c6a51";

fn assert_checked_state(file: &Inspection, length: u64) -> io::Result<()> {
    assert_eq!(file.coverage, Coverage::Current);
    assert_eq!(file.project, digest(TIDAL_PROJECT)?);
    assert_eq!(file.snapshot_time, None);
    assert_eq!(file.document.snapshot(), populated()?);
    let actors = file
        .roll
        .iter()
        .map(|a| (a.identity, a.kind, a.name.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(actors, [(1, ActorKind::Importer, "Case\u{301}")]);
    assert_eq!(file.report.captured_len, length);
    assert_eq!(file.report.verified_end, length);
    assert_eq!(
        file.report.last_joined.map(|h| (h.number, h.seal)),
        Some((2, digest(SNAPSHOT_SEAL)?))
    );
    assert_eq!(file.report.state_at.map(|h| h.number), Some(2));
    assert!(file.report.first_unapplied.is_none());
    Ok(())
}

fn read_asset(file: &mut Inspection, fingerprint: &str) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    file.asset_bytes(digest(fingerprint)?)
        .map_err(unexpected)?
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

#[test] // Ast 2
fn corrupt_latest_copy_falls_back_to_the_complete_earlier_payload() -> io::Result<()> {
    with_fixture("copy-fallback", |path| {
        let mut file = checked(path)?;
        assert_checked_state(&file, 2695)?;
        assert!(file.report.findings.is_empty());
        assert!(file.report.warning.is_none());
        assert_eq!(
            read_asset(&mut file, ORIGINAL)?.as_slice(),
            include_bytes!("../fixtures/original-payload.bin")
        );
        Ok(())
    })
}

#[test] // Ast 3
fn unreferenced_original_remains_available_to_the_caller() -> io::Result<()> {
    with_fixture("copy-unreferenced", |path| {
        let mut file = checked(path)?;
        assert_checked_state(&file, 2435)?;
        let unreferenced = "7248af5304328a4d1be5f600edc03f5bdb8763edc60e9d2a6d3f6d4f3bb0a7a1";
        assert_eq!(
            read_asset(&mut file, unreferenced)?,
            b"retained original without a live row\0\xff"
        );
        Ok(())
    })
}

fn has_missing_finding(report: &Report, fingerprint: [u8; 32]) -> bool {
    report.findings.iter().any(|finding| {
        let finding = evidence(finding).0;
        finding.part == "record"
            && finding.name == "asset_bytes_missing"
            && finding.sentence == "The bytes of a picture or font are lost or wrong."
            && finding.cause == InTheWay::Fingerprint(fingerprint)
    })
}

#[test] // Ast 2, Opn 8
fn changes_order_lazy_asset_damage_before_an_already_reported_cut() -> io::Result<()> {
    super::support::with_target("ordered-lookup", |path| {
        let bytes = [
            include_bytes!("../fixtures/copy-all-corrupt.bin").as_slice(),
            &[0],
        ]
        .concat();
        std::fs::write(path, &bytes)?;
        let mut view = verity_record::open_file(path).map_err(unexpected)?;
        assert_eq!(
            view.report
                .findings
                .iter()
                .map(|f| f.refusal.name)
                .collect::<Vec<_>>(),
            ["unsound_run"]
        );
        let failure = refused(view.asset_bytes(digest(ORIGINAL)?))?;
        assert_eq!(failure.refusal.name, "asset_bytes_missing");
        let ordered: Vec<_> = view
            .report
            .findings
            .iter()
            .map(|f| (f.offset, f.refusal.name))
            .collect();
        assert_eq!(
            ordered,
            [(2344, "asset_bytes_missing"), (2695, "unsound_run")]
        );
        assert!(view.report.word_needed());
        assert_eq!(std::fs::read(path)?, bytes);
        Ok(())
    })
}

#[test] // Ast 2, Gen 3
fn absent_or_unverifiable_asset_reports_the_requested_fingerprint() -> io::Result<()> {
    let fingerprint = digest(ORIGINAL)?;
    let mut table = Table::default();
    for (name, length, missing_at_open) in [
        ("copy-missing", 1993, true),
        ("copy-all-corrupt", 2695, false),
    ] {
        check_fixture(&mut table, name, |path| {
            let mut file = checked(path)?;
            assert_checked_state(&file, length)?;
            assert_eq!(
                has_missing_finding(&file.report, fingerprint),
                missing_at_open,
                "{name}"
            );
            let failure = refused(file.asset_bytes(fingerprint))?;
            let note = refusal(&failure.refusal);
            assert_eq!(note.part, "record", "{name}");
            assert_eq!(note.name, "asset_bytes_missing", "{name}");
            assert_eq!(
                note.sentence, "The bytes of a picture or font are lost or wrong.",
                "{name}"
            );
            assert_eq!(note.cause, InTheWay::Fingerprint(fingerprint), "{name}");
            assert!(has_missing_finding(&file.report, fingerprint), "{name}");
            assert!(!file.report.word_needed(), "{name}");
            assert_checked_state(&file, length)
        });
    }
    table.finish().map_err(io::Error::other)
}
