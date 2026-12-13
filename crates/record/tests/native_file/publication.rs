//! First file publication and refusal provenance (Wri 3–5, Fil 1–5, Opn 1/7).

use std::fs;
use std::io;
use verity_document::Document;
use verity_record::{ActorKind, Coverage, create_new, open_file};

use super::diagnostic::refusal;
use super::expected::{
    ATLAS_HEAD, ATLAS_PROJECT, ATLAS_TIME, TIDAL_PROJECT, atlas_start, tidal_start,
};
use super::support::InTheWay;
use super::support::{checked, digest, refused, unexpected, with_fixture, with_target};

#[test] // Snp 3, Wri 3
fn created_atlas_matches_the_frozen_file_and_opens_at_its_snapshot() -> io::Result<()> {
    with_target("create-atlas", |path| {
        let project = digest(ATLAS_PROJECT)?;
        let start = atlas_start()?;
        let expected = Document::new(start.clone()).map_err(unexpected)?.snapshot();
        let made = create_new(
            path,
            project,
            ActorKind::Person,
            "Ada",
            Some(ATLAS_TIME),
            start,
        )
        .map_err(unexpected)?;
        assert_eq!(made.project, project);
        assert_eq!(made.byte_len, 1337);
        assert_eq!((made.head.number, made.head.seal), (2, digest(ATLAS_HEAD)?));
        let bytes = include_bytes!("../fixtures/atlas.bin");
        assert_eq!(fs::read(path)?.as_slice(), bytes);
        let file = checked(path)?;
        assert_eq!(file.project, project);
        assert_eq!(file.coverage, Coverage::Current);
        assert_eq!(file.snapshot_time, Some(ATLAS_TIME));
        assert_eq!(file.document.snapshot(), expected);
        let actors = file
            .roll
            .iter()
            .map(|a| (a.identity, a.kind, a.name.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(actors, [(1, ActorKind::Person, "Ada")]);
        assert_eq!(file.report.captured_len, 1337);
        assert_eq!(file.report.verified_end, 1337);
        assert_eq!(file.report.last_joined, Some(made.head));
        assert_eq!(file.report.state_at.map(|head| head.number), Some(2));
        assert!(file.report.first_unapplied.is_none());
        assert!(file.report.findings.is_empty());
        assert!(file.report.warning.is_none());
        drop(file);
        assert_eq!(fs::read(path)?.as_slice(), bytes);
        Ok(())
    })
}

#[test] // Wri 3
fn publication_preserves_existing_target_bytes() -> io::Result<()> {
    with_fixture("winning-sentinel", |path| {
        let failure = refused(create_new(
            path,
            digest(ATLAS_PROJECT)?,
            ActorKind::Person,
            "Ada",
            Some(ATLAS_TIME),
            atlas_start()?,
        ))?;
        let note = refusal(&failure.refusal);
        assert_eq!(note.part, "record");
        assert_eq!(note.name, "file_exists");
        assert_eq!(note.sentence, "There is already a file of that name.");
        Ok(())
    })
}

#[test] // Snp 3
fn invalid_start_preserves_the_document_refusal_and_absent_target() -> io::Result<()> {
    with_target("invalid-start", |path| {
        let mut start = tidal_start()?;
        start.docket.name = " bad".into();
        let origin = Document::new(start.clone())
            .err()
            .ok_or_else(|| io::Error::other("Invalid start was accepted by Document"))?;
        assert_eq!(origin.name(), "name_not_allowed");
        let failure = refused(create_new(
            path,
            digest(TIDAL_PROJECT)?,
            ActorKind::Importer,
            "Case\u{301}",
            None,
            start,
        ))?;
        let note = refusal(&failure.refusal);
        assert_eq!(
            failure.refusal.kind(),
            verity_record::RefusalKind::Document(origin)
        );
        assert_eq!(note.part, origin.part());
        assert_eq!(note.name, origin.name());
        assert_eq!(note.sentence, origin.sentence());
        assert_eq!(note.cause, InTheWay::Document(origin));
        assert!(!path.try_exists()?);
        Ok(())
    })
}

#[test] // Opn 1, Gen 3
fn missing_file_reports_the_system_cause() -> io::Result<()> {
    with_target("missing-source-path", |path| {
        let failure = refused(open_file(path))?;
        let note = refusal(&failure.refusal);
        assert_eq!(note.part, "record");
        assert_eq!(note.name, "file_not_read");
        assert_eq!(note.sentence, "That file could not be read.");
        assert!(matches!(note.cause, InTheWay::System(words) if !words.trim().is_empty()));
        assert!(!path.try_exists()?);
        Ok(())
    })
}
