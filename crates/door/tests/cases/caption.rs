//! Exchange captions over the checked magazine journal.
//! Used by: cargo test.
use verity_document::{
    Change, Document, Identity, Own, fixtures,
    publication::{ColorSpec, FormatSpan, ProvenanceSpan},
};
use verity_record::magazine::{self, Parts};

fn example() -> Result<Document, String> {
    let page = Change::AddPage(Identity::STARTING_DOCKET, 0, fixtures::page()?);
    let book = fixtures::done(&fixtures::start()?, page)?.0;
    let doc = fixtures::with_story(&book, 4, &[super::id(3)?])?;
    let id = super::id(5)?;
    let Own::Paragraph(mut row) = doc.row(id).ok_or("missing")?.own.clone() else {
        return Err("wrong kind".into());
    };
    row.text = "Harbour".into();
    row.formats.push(FormatSpan {
        end: 7,
        face: [0; 3],
        tracking: 2,
        color: ColorSpec::DeviceCmyk([0, 0, 0, 65535]),
    });
    row.provenance.push(ProvenanceSpan {
        end: 7,
        origin: 8,
        offset: 3,
    });
    Ok(fixtures::done(&doc, Change::SetParagraph(id, Box::new(row)))?.0)
}

fn parts() -> Parts {
    Parts::from([
        ("optional/exchange/caption/5".into(), vec![]),
        ("optional/other".into(), vec![42]),
    ])
}

use std::{fs, io};
use verity_door::caption::{Edit, preview, read, seal};

const BASE: &[u8] = include_bytes!("../fixtures/caption.bin");
const EDIT: Edit<'static> = Edit {
    id: 5,
    text: " Calm ~ water ",
    actor: "Exchange v1",
};

#[test]
fn accepts_once_and_replays_actor_with_the_group() -> io::Result<()> {
    let path = std::env::temp_dir().join(format!(
        "door-caption-{}-{}.bin",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(std::io::Error::other)?
            .as_nanos()
    ));
    fs::File::create_new(&path)?;
    fs::write(&path, BASE)?;
    let expected = seal(BASE);
    assert_eq!(
        expected,
        "66685f369c1a642dfbbe94b544f00b7c6c8f1deffa38fddfcd82d4a6455cbcab"
    );
    assert_eq!(read(BASE, 5)?, "Harbour");
    reject_bad_suggestions(&path, &expected);
    drop(preview(&path, &expected, EDIT)?);
    let first = preview(&path, &expected, EDIT)?;
    let stale = preview(&path, &expected, EDIT)?;
    assert_eq!(first.before(), "Harbour");
    assert_eq!(fs::read(&path)?, BASE);
    let receipt = first.accept()?;
    let bytes = fs::read(&path)?;
    assert!(stale.accept().is_err());
    assert!(preview(&path, &expected, EDIT).is_err());
    assert_eq!(fs::read(&path)?, bytes);
    assert!(bytes.starts_with(BASE));
    assert_eq!(receipt, verity_record::fingerprint(&bytes));
    assert_eq!(read(&bytes, 5)?, EDIT.text);
    let (doc, entries) = magazine::read(&bytes)?;
    let mut expected_parts = parts();
    expected_parts.insert(
        format!("optional/exchange/actor/5/{expected}"),
        EDIT.actor.as_bytes().into(),
    );
    assert_eq!(entries, expected_parts);
    let (_, original) = original()?;
    let mut next = original;
    next.text = EDIT.text.into();
    next.formats
        .first_mut()
        .ok_or_else(|| io::Error::other("format"))?
        .end = EDIT.text.len();
    next.provenance = vec![ProvenanceSpan {
        end: EDIT.text.len(),
        origin: 9,
        offset: 0,
    }];
    assert_eq!(doc, changed(next)?);
    let backup = path.with_extension("bin.bak");
    assert_eq!(fs::read(&backup)?, BASE);
    fs::remove_file(backup)?;
    fs::remove_file(path)
}

use verity_document::publication::Paragraph;

fn original() -> io::Result<(Identity, Paragraph)> {
    let id = super::id(5).map_err(io::Error::other)?;
    let (doc, _) = magazine::read(BASE)?;
    let Some(Own::Paragraph(row)) = doc.row(id).map(|row| &row.own) else {
        return Err(io::Error::other("missing"));
    };
    Ok((id, row.clone()))
}

fn changed(row: Paragraph) -> io::Result<Document> {
    let (doc, _) = magazine::read(BASE)?;
    let command = Change::SetParagraph(original()?.0, Box::new(row));
    Ok(fixtures::done(&doc, command).map_err(io::Error::other)?.0)
}

#[test]
fn requires_marked_plain_caption_and_no_desktop_history() -> io::Result<()> {
    let doc = example().map_err(io::Error::other)?;
    assert_eq!(magazine::base(&doc, &parts())?, BASE);
    assert!(read(b"broken", 5).is_err());
    assert!(read(&magazine::base(&doc, &Parts::new())?, 5).is_err());
    for id in [0, 3, 999] {
        let marker = Parts::from([(format!("optional/exchange/caption/{id}"), vec![])]);
        assert!(read(&magazine::base(&doc, &marker)?, id).is_err());
    }
    for name in [
        "optional/exchange/caption/5",
        "history",
        "optional/",
        "required/object-extensions",
    ] {
        let mut entries = parts();
        entries.insert(name.into(), vec![1]);
        assert!(read(&magazine::base(&doc, &entries)?, 5).is_err());
    }
    let (_, mut row) = original()?;
    let mut run = row
        .formats
        .first()
        .ok_or_else(|| io::Error::other("run"))?
        .clone();
    run.end = 1;
    row.formats.insert(0, run);
    let (_, mut split) = original()?;
    split.provenance.insert(
        0,
        ProvenanceSpan {
            end: 2,
            origin: 7,
            offset: 0,
        },
    );
    let (_, mut height) = original()?;
    height.heights.push((0, 110));
    let (_, mut advance) = original()?;
    advance.advances.push((0, 20));
    let (_, mut control) = original()?;
    control.text = "Harbou\t".into();
    for unsupported in [row, split, height, advance, control] {
        assert!(read(&magazine::base(&changed(unsupported)?, &parts())?, 5).is_err());
    }
    Ok(())
}

fn reject_bad_suggestions(path: &std::path::Path, expected: &str) {
    for bad in ["", " ", "bad\n", "\0", "é", "\u{7f}"] {
        assert!(preview(path, expected, Edit { actor: bad, ..EDIT }).is_err());
        assert!(preview(path, expected, Edit { text: bad, ..EDIT }).is_err());
    }
    assert!(
        preview(
            path,
            expected,
            Edit {
                text: "Harbour",
                ..EDIT
            }
        )
        .is_err()
    );
    assert!(preview(path, expected, Edit { id: 4, ..EDIT }).is_err());
    assert!(preview(path, &expected.to_uppercase(), EDIT).is_err());
}

#[test]
fn named_lengths_retain_every_unrelated_part() -> io::Result<()> {
    use verity_door::measure::{Change as Length, PREFIX, read as length, review};
    let path = std::env::temp_dir().join(format!(
        "length-{}-{}.bin",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(std::io::Error::other)?
            .as_nanos()
    ));
    fs::File::create_new(&path)?;
    fs::write(&path, BASE)?;
    let edit = Length {
        name: "span_mm2",
        value: "2400",
        actor: "Meter",
    };
    invalid_lengths(&path, edit);
    let display = review(&path, edit, None)?;
    let token = display
        .strip_prefix("actor\tMeter\nmm.span_mm2\tabsent\t2400\nconfirm\t")
        .and_then(|s| s.strip_suffix('\n'))
        .ok_or_else(|| io::Error::other("token"))?;
    assert!(
        review(
            &path,
            Length {
                value: "2401",
                ..edit
            },
            Some(token)
        )
        .is_err()
    );
    assert_eq!(fs::read(&path)?, BASE);
    assert_eq!(
        review(&path, edit, Some(token))?,
        "accepted\tmm.span_mm2\t2400\n"
    );
    assert!(review(&path, edit, None).is_err());
    let (doc, mut stored) = magazine::read(&fs::read(&path)?)?;
    assert_eq!(doc, example().map_err(io::Error::other)?);
    assert_eq!(length(&stored, edit.name)?, Some(2400));
    let updated = Length {
        value: "2200",
        ..edit
    };
    assert!(review(&path, updated, None)?.contains("2400\t2200"));
    assert!(review(&path, updated, Some(token)).is_err());
    let mut expected = parts();
    expected.insert(format!("{PREFIX}span_mm2"), b"2400".to_vec());
    expected.insert(
        format!("optional/exchange/mm-actor/span_mm2/{}", seal(BASE)),
        b"Meter".to_vec(),
    );
    assert_eq!(stored, expected);
    stored.insert(format!("{PREFIX}span_mm2"), b"0007".to_vec());
    assert!(length(&stored, edit.name).is_err());
    fs::remove_file(path.with_extension("bin.bak"))?;
    fs::remove_file(path)
}

fn invalid_lengths(path: &std::path::Path, edit: verity_door::measure::Change<'_>) {
    use verity_door::measure::{Change as Length, review};
    for name in ["", "bad/name", "A-1", "λ", "z".repeat(49).as_str()] {
        assert!(review(path, Length { name, ..edit }, None).is_err());
    }
    for value in ["0", "-1", "01", "1.0", "+1", "4294967296"] {
        assert!(review(path, Length { value, ..edit }, None).is_err());
    }
    assert!(
        review(
            path,
            Length {
                actor: "bad\t",
                ..edit
            },
            None
        )
        .is_err()
    );
}

#[path = "caption/recovery.rs"]
mod recovery;
