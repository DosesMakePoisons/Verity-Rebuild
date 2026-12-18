//! R3, R7. Compare every saved revision with its source through grouped undo and redo.
//! Used by the Record publication cases.
use super::{
    Backward, Change, Document, Folder, Forward, Own, Paragraph, RecordSession, change,
    fingerprint, fs, graph, id, magazine,
};
use verity_document::{
    publication::{ColorSpec, FormatSpan, ProvenanceSpan},
    story::ParagraphRules,
};

fn styled(offset: usize) -> Paragraph {
    Paragraph {
        text: "λ🙂".into(),
        style: [2, -1, 14, 18, -1, 2, 0, 3, 4],
        rules: ParagraphRules::read([2, 1, 1, 3, 2]).expect("rules"),
        advances: vec![(2, 96)],
        heights: vec![(0, 25), (2, 250)],
        formats: vec![
            FormatSpan {
                end: 2,
                face: [1, 14, 2],
                tracking: -5,
                color: ColorSpec::Lab(7200, -50, 75),
            },
            FormatSpan {
                end: 6,
                face: [2, 21, 0],
                tracking: 7,
                color: ColorSpec::DeviceCmyk([1, 2, 3, 4]),
            },
        ],
        provenance: vec![
            ProvenanceSpan {
                end: 2,
                origin: u64::MAX,
                offset,
            },
            ProvenanceSpan {
                end: 6,
                origin: 9,
                offset: 11,
            },
        ],
    }
}

fn replace(offset: usize) -> Change {
    Change::SetParagraph(id(102), Box::new(styled(offset)))
}

fn save(folder: &Folder, before: &Document, after: &Document) -> std::io::Result<Document> {
    let path = folder.path();
    let parts = magazine::Parts::new();
    let prior = fs::read(&path)?;
    let old = fingerprint(&prior);
    assert_eq!(&magazine::read(&prior)?.0, before);
    let mut writer = RecordSession::open_magazine(&path, old)?;
    let (seal, size) = writer.save_magazine(after, parts.clone())?;
    assert_eq!(writer.save_magazine(after, parts.clone())?, (seal, 0));
    drop(writer);
    assert!(RecordSession::open_magazine(&path, old).is_err());
    let bytes = fs::read(&path)?;
    assert_eq!(fingerprint(&bytes), seal);
    assert_eq!(
        bytes.strip_prefix(prior.as_slice()).expect("append").len(),
        size
    );
    let backup = fs::read(folder.0.join("project.verity.bak"))?;
    assert_eq!(backup, prior);
    assert_eq!(&magazine::read(&backup)?.0, before);
    for cut in [1, 39, 40, size.saturating_sub(1)] {
        assert!(magazine::read(&bytes[..prior.len().saturating_add(cut)]).is_err());
    }
    let (doc, stored) = magazine::read(&bytes)?;
    assert_eq!(stored, parts);
    assert_eq!(&doc, after);
    Ok(doc)
}

#[test]
fn grouped_paragraph_revisions_survive_reopen_and_replay() -> std::io::Result<()> {
    let folder = Folder::new("paragraph-history");
    let (mut doc, _) = graph();
    fs::write(
        folder.path(),
        magazine::base(&doc, &magazine::Parts::new())?,
    )?;
    for n in 1..=8 {
        let (mid, mut writes) = change(&doc, replace(n));
        let (after, title) = change(&mid, Change::SetTitle(format!("Edition {n}")));
        writes.extend(title);
        let opened = save(&folder, &doc, &after)?;
        assert_eq!(
            opened.row(id(102)).expect("paragraph").own,
            Own::Paragraph(styled(n))
        );
        for key in [101, 103, 3, 4] {
            assert_eq!(opened.row(id(key)), doc.row(id(key)));
        }
        let undone = opened.replay(&writes, Backward).expect("undo group");
        assert_eq!(undone, doc);
        let prior = save(&folder, &opened, &undone)?;
        let redone = prior.replay(&writes, Forward).expect("redo group");
        assert_eq!(redone, after);
        doc = save(&folder, &prior, &redone)?;
    }
    Ok(())
}

#[test]
#[cfg(target_pointer_width = "64")]
fn unrepresentable_source_offset_cannot_poison_the_journal() -> std::io::Result<()> {
    let folder = Folder::new("paragraph-offset");
    let (doc, _) = graph();
    let parts = magazine::Parts::new();
    let bytes = magazine::base(&doc, &parts)?;
    let path = folder.path();
    fs::write(&path, &bytes)?;
    let boundary = 1_usize << 63;
    assert_eq!(
        doc.apply(replace(boundary)),
        Err(verity_document::Refusal::FormatOutOfRange(Some(id(102))))
    );
    let (last, _) = change(&doc, replace(boundary.saturating_sub(1)));
    save(&folder, &doc, &last)?;
    Ok(())
}

#[test] // R7. Empty heights are a placeholder only when followed by rules.
fn heights_and_rules_have_one_canonical_spelling() {
    use crate::FieldValue::{Group, List};
    use crate::publication::{paragraph, read_paragraph};

    let mut input = styled(1);
    let custom = input.rules;
    let plain = ParagraphRules::default();
    for (rules, heights, count) in [
        (plain, vec![], 5),
        (plain, vec![(2, 25)], 6),
        (custom, vec![], 7),
        (custom, vec![(2, 25)], 7),
    ] {
        input.rules = rules;
        input.heights = heights;
        let value = paragraph(input.clone());
        assert_eq!(read_paragraph(&value).as_ref(), Some(&input));
        let Group(mut fields) = value else {
            unreachable!("paragraph group")
        };
        assert_eq!(fields.len(), count);
        fields.push(List(vec![]));
        assert_eq!(read_paragraph(&Group(fields)), None);
    }
}

// D8, X14. A writer that knows only the cover must retain every other attachment.
#[test]
fn magazine_parts_survive_partial_saves_and_backup_recovery() -> std::io::Result<()> {
    let folder = Folder::new("partial");
    let path = folder.path();
    let backup = folder.0.join("project.verity.bak");
    let (doc, _) = graph();
    let mut expected = magazine::Parts::from([
        ("cover".into(), vec![1]),
        ("cover/λ".into(), vec![0, 255, 0, 128]),
        ("future".into(), vec![]),
    ]);
    let original = magazine::base(&doc, &expected)?;
    fs::write(&path, &original)?;
    let old = fingerprint(&original);
    let mut writer = RecordSession::open_magazine(&path, old)?;
    assert_eq!(
        writer.save_magazine(&doc, magazine::Parts::new())?,
        (old, 0)
    );
    assert!(!backup.exists());
    let update = magazine::Parts::from([("cover".into(), vec![2]), ("art".into(), vec![3])]);
    expected.extend(update.clone());
    let (seal, size) = writer.save_magazine(&doc, update.clone())?;
    assert!(size > 0);
    assert_eq!(writer.save_magazine(&doc, update)?, (seal, 0));
    assert_eq!(writer.save_magazine(&doc, expected.clone())?, (seal, 0));
    assert_eq!(fs::read(&backup)?, original);
    let first = fs::read(&path)?;
    assert_eq!(fingerprint(&first), seal);
    assert_eq!(magazine::read(&first)?, (doc.clone(), expected.clone()));
    let (next, _) = change(&doc, replace(8));
    writer.save_magazine(&next, magazine::Parts::new())?;
    drop(writer);
    assert_eq!(
        magazine::read(&fs::read(&path)?)?,
        (next.clone(), expected.clone())
    );
    assert_eq!(fs::read(&backup)?, first);
    fs::copy(&backup, &path)?;
    assert!(RecordSession::open_magazine(&path, old).is_err());
    let mut recovered = RecordSession::open_magazine(&path, seal)?;
    recovered.save_magazine(&next, magazine::Parts::new())?;
    drop(recovered);
    assert_eq!(magazine::read(&fs::read(path)?)?, (next, expected));
    Ok(())
}

// R3. Explicit replacement deletes omitted names, including the last one.
#[test]
fn magazine_parts_require_explicit_deletion() -> std::io::Result<()> {
    let folder = Folder::new("replacement");
    let path = folder.path();
    let (doc, _) = graph();
    let parts = magazine::Parts::from([("art".into(), vec![0]), ("selection".into(), vec![1])]);
    let original = magazine::base(&doc, &parts)?;
    fs::write(&path, &original)?;
    let mut writer = RecordSession::open_magazine(&path, fingerprint(&original))?;
    let keep = magazine::Parts::from([("art".into(), vec![0])]);
    let (seal, size) = writer.replace_magazine_parts(&doc, keep.clone())?;
    assert!(size > 0);
    assert_eq!(
        writer.replace_magazine_parts(&doc, keep.clone())?,
        (seal, 0)
    );
    assert_eq!(magazine::read(&fs::read(&path)?)?, (doc.clone(), keep));
    let empty = magazine::Parts::new();
    let (last, count) = writer.replace_magazine_parts(&doc, empty.clone())?;
    assert!(count > 0);
    assert_eq!(writer.save_magazine(&doc, empty.clone())?, (last, 0));
    drop(writer);
    let bytes = fs::read(path)?;
    assert_eq!(fingerprint(&bytes), last);
    assert_eq!(magazine::read(&bytes)?, (doc, empty));
    Ok(())
}

#[test]
fn existing_unrelated_or_partial_backup_is_never_reseeded() -> std::io::Result<()> {
    let folder = Folder::new("foreign");
    let path = folder.path();
    let backup = folder.0.join("project.verity.bak");
    let (doc, _) = graph();
    let parts = magazine::Parts::from([("settings".into(), vec![42])]);
    let base = magazine::base(&doc, &magazine::Parts::new())?;
    let other = magazine::base(&doc, &parts)?;
    fs::write(&path, &base)?;
    let mut writer = RecordSession::open_magazine(&path, fingerprint(&base))?;
    for input in [other.as_slice(), magazine::MAGIC, b""] {
        fs::write(&backup, input)?;
        assert!(writer.save_magazine(&doc, parts.clone()).is_err());
        assert_eq!(fs::read(&path)?, base);
        assert_eq!(fs::read(&backup)?, input);
    }
    fs::remove_file(&backup)?;
    writer.save_magazine(&doc, parts.clone())?;
    assert_eq!(fs::read(backup)?, base);
    assert_eq!(magazine::read(&fs::read(path)?)?, (doc, parts));
    Ok(())
}

#[test]
fn linked_names_never_receive_a_magazine_append() -> std::io::Result<()> {
    let folder = Folder::new("aliases");
    let path = folder.path();
    let backup = folder.0.join("project.verity.bak");
    let alias = folder.0.join("retained version");
    let (doc, _) = graph();
    let base = magazine::base(&doc, &magazine::Parts::new())?;
    fs::write(&path, &base)?;
    let mut writer = RecordSession::open_magazine(&path, fingerprint(&base))?;
    let update = |n| magazine::Parts::from([("art".into(), vec![n])]);
    fs::hard_link(&path, &alias)?;
    assert!(writer.save_magazine(&doc, update(1)).is_err());
    assert_eq!(fs::read(&alias)?, base);
    assert!(!backup.try_exists()?);
    fs::remove_file(&alias)?;
    writer.save_magazine(&doc, update(1))?;
    let saved = fs::read(&path)?;
    fs::hard_link(&backup, &alias)?;
    assert!(writer.save_magazine(&doc, update(2)).is_err());
    assert_eq!(fs::read(&alias)?, base);
    assert_eq!(fs::read(&path)?, saved);
    fs::remove_file(&alias)?;
    writer.save_magazine(&doc, update(2))?;
    assert_eq!(fs::read(&backup)?, saved);
    Ok(())
}
