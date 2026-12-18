//! Docket policy transport through existing readers, journals and backups.
use super::{ATLAS, Folder};
use crate::{
    AppendOutcome, EditBasis, FieldValue, GroupEdit, RecordSession, SourceName, document_fields,
    fingerprint, magazine, open_document, open_file,
};
use std::fs;
use verity_document::{
    Change, Contraction, Direction, DocketPagination, Document, Facing, Identity, NumberStyle,
    Numbering, Opening, Outcome, Overflow, PageFormat, Visibility,
};
use verity_numbers::length::Length;

const FRONT: Identity = Identity::STARTING_DOCKET;
fn commands() -> Vec<Change> {
    let target = Identity::new(3).expect("format");
    let policy = DocketPagination {
        facing: Facing::FirstLeft,
        numbering: Numbering::Continue,
        number_style: NumberStyle::LowerRoman,
        opening_page: Opening::Right,
        folio_visibility: Visibility::SuppressOpening,
        overflow: Overflow::Automatic,
        contraction: Contraction::Remove,
        opening_format: Some(target),
        continuation_format: Some(target),
    };
    vec![
        Change::MakeFormat(PageFormat {
            border_width: Length::new(6).expect("width"),
        }),
        Change::SetPagination(FRONT, policy),
    ]
}

fn changed(doc: &Document) -> Result<Document, String> {
    let Outcome::Done(next, _, _) = doc.apply_group(commands()).map_err(|e| format!("{e:?}"))?
    else {
        return Err("missing edit".into());
    };
    Ok(next)
}

#[test]
fn folios_append_reopens_and_replays_native_record() -> Result<(), String> {
    let folder = Folder::new("docket-record");
    let path = folder.path();
    fs::write(&path, ATLAS).expect("original");
    let opening = open_file(&path).expect("read legacy");
    let basis = EditBasis {
        project: opening.project,
        report: &opening.report,
    };
    let edit = GroupEdit {
        expected: crate::SealedRecord {
            number: 2,
            seal: ATLAS.last_chunk().copied().expect("seal"),
        },
        actor: 1,
        time: Some(123),
        commands: commands(),
        worked_from: vec![SourceName::Thing(FRONT)],
    };
    let AppendOutcome::Accepted { writes, .. } = basis.append_group(&path, edit).expect("append")
    else {
        return Err("append refused".into());
    };
    let saved = open_file(&path).expect("reopen").document;
    assert_eq!(saved, changed(&opening.document)?);
    let old = saved.replay(&writes, Direction::Backward).expect("undo");
    assert_eq!(old.snapshot().rows, opening.document.snapshot().rows);
    assert_eq!(old.replay(&writes, Direction::Forward), Ok(saved));
    Ok(())
}

#[test]
fn folios_magazine_save_as_and_byte_exact_backup() -> Result<(), String> {
    let folder = Folder::new("docket-magazine");
    let path = folder.path();
    let original = Document::new(super::start()).expect("legacy");
    let parts = magazine::Parts::from([("artwork".into(), vec![7, 9])]);
    let bytes = magazine::base(&original, &parts).expect("base");
    fs::write(&path, &bytes).expect("write");
    let next = changed(&original)?;
    let mut writer = RecordSession::open_magazine(&path, fingerprint(&bytes)).expect("writer");
    writer.save_magazine(&next, parts.clone()).expect("save");
    drop(writer);
    let stored = fs::read(&path).expect("read");
    assert_eq!(
        magazine::read(&stored).expect("journal"),
        (next.clone(), parts.clone())
    );
    assert_eq!(
        fs::read(folder.0.join("project.verity.bak")).expect("backup"),
        bytes
    );
    let copy = magazine::base(&next, &parts).expect("Save As");
    assert_eq!(magazine::read(&copy).expect("new base"), (next, parts));
    Ok(())
}

#[test]
fn folios_legacy_scalar_and_unknown_policy_version() -> Result<(), String> {
    use FieldValue::{Group, Whole};
    let original = Document::new(super::start()).expect("legacy");
    let fields = document_fields(&original);
    let Group(row) = &fields.rows[1] else {
        return Err("docket".into());
    };
    let Group(own) = &row[2] else {
        return Err("fields".into());
    };
    assert_eq!(own[2], Whole(1));
    assert_eq!(open_document(fields).expect("legacy fields"), original);
    let mut extended = document_fields(&changed(&original)?);
    let Group(row) = &mut extended.rows[1] else {
        return Err("docket".into());
    };
    let Group(own) = &mut row[2] else {
        return Err("fields".into());
    };
    let Group(policy) = &mut own[2] else {
        return Err("missing settings".into());
    };
    policy[0] = Whole(99);
    assert!(open_document(extended).is_err());
    Ok(())
}
