use super::*;

#[test]
fn durable_echo_and_history() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    shortcut(&mut a, "a")?;
    type_in(&mut a, "alpha echo echo")?;
    let t = current(&mut a)?;
    let original = t.paragraphs[0].origins[0].origin;
    a.editor.place_test_caret(0, 11)?;
    key(&mut a, N::Enter)?;
    let split = current(&mut a)?;
    assert_eq!(split.paragraphs[1].text, "echo");
    assert_eq!(split.paragraphs[1].origins[0].origin, original);
    assert_eq!(split.paragraphs[1].origins[0].offset, 11);
    a.editor.place_test_caret(0, 0)?;
    type_in(&mut a, "é ")?;
    shortcut(&mut a, "a")?;
    a.tool(Tool::Set(Format::Color(13)))?;
    let colored = bytes(&mut a)?;
    a.tool(Tool::Undo)?;
    let prior = bytes(&mut a)?;
    assert_ne!(prior, colored);
    let file = std::env::temp_dir().join(format!("{}.v11", uid()));
    let b = a.book.as_mut().unwrap();
    let active = b.active;
    b.write(&a.editor, &file)?;
    let (mut opened, mut ed) = Book::load(&cap, Some(file.clone()))?;
    opened.focus(&mut ed, 2, active)?;
    let snap = |e: &Editor| -> R<Text> {
        let mut t = opened.work.doc.stories[active].clone();
        e.snapshot(&mut t)?;
        Ok(t)
    };
    assert_eq!(ok(serde_json::to_vec(&snap(&ed)?))?, prior);
    assert_eq!(snap(&ed)?.paragraphs[1].serial, split.paragraphs[1].serial);
    assert_eq!(
        snap(&ed)?.paragraphs[1].origins,
        split.paragraphs[1].origins
    );
    ed.history(true)?;
    assert_eq!(ok(serde_json::to_vec(&snap(&ed)?))?, colored);
    ed.history(false)?;
    ed.history(false)?;
    assert_eq!(snap(&ed)?.paragraphs[0].text, "alpha echo ");
    ed.history(false)?;
    assert_eq!(snap(&ed)?.paragraphs[0].text, "alpha echo echo");
    ed.history(true)?;
    assert_eq!(snap(&ed)?.paragraphs[1].origins[0].offset, 11);
    drop((opened, a));
    ok(fs::remove_file(file))
}
#[test]
fn envelope_version_and_extensions() -> R<()> {
    let cap = capture()?;
    let (mut book, editor) = Book::load(&cap, None)?;
    let body = book.serialize(&editor)?;
    assert!(body.starts_with(b"VPUB\x01\x00"));
    for tag in [128, 255, 3, 0, 1] {
        let mut data = body.clone();
        data[5] = 1;
        data.push(tag);
        data.extend_from_slice(&2u64.to_be_bytes());
        data.extend_from_slice(&[9, 8]);
        assert_eq!(native::decode(&data).is_ok(), tag >= 128);
        data.pop();
        assert!(native::decode(&data).is_err());
    }
    let mut newer = body;
    newer[4] = 2;
    assert!(native::decode(&newer).is_err());
    Ok(())
}
#[test]
fn typed_row_replay_rejects_broken_references_and_bad_utf8_offsets() -> R<()> {
    use verity_document::{Direction, Document, Own, Write};
    let cap = capture()?;
    let (mut book, e) = Book::load(&cap, None)?;
    let bytes = book.serialize(&e)?;
    let (doc, _) = verity_record::publication::decode(&bytes).unwrap();
    let rows = doc.snapshot().rows;
    let frame = rows
        .iter()
        .find(|r| matches!(r.own, Own::Frame(_)))
        .unwrap();
    let paragraph = rows
        .iter()
        .find(|r| matches!(&r.own,Own::Paragraph(p) if !p.formats.is_empty()))
        .unwrap();
    let replace = |r: &verity_document::Row, new: Own| {
        doc.replay(
            &[Write::Own {
                id: r.id,
                earlier: r.own.clone(),
                new,
            }],
            Direction::Forward,
        )
    };
    let Own::Frame(mut f) = frame.own.clone() else {
        unreachable!()
    };
    f.page = paragraph.id;
    assert!(replace(frame, Own::Frame(f)).is_err());
    let Own::Paragraph(mut p) = paragraph.own.clone() else {
        unreachable!()
    };
    p.text = "é".into();
    p.formats.truncate(1);
    p.provenance.truncate(1);
    p.formats[0].end = 1;
    p.provenance[0].end = 2;
    assert!(replace(paragraph, Own::Paragraph(p.clone())).is_err());
    p.formats[0].end = 2;
    p.advances.clear();
    let edited = replace(paragraph, Own::Paragraph(p)).unwrap();
    assert_eq!(Document::open(edited.snapshot()).unwrap(), edited);
    assert!(
        doc.replay(&[Write::Removed(paragraph.clone())], Direction::Forward)
            .is_err()
    );
    Ok(())
}
#[test]
fn live_rows_and_incremental_publication() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let folder = std::env::temp_dir().join(format!("verity-live-{}", uid()));
    ok(fs::create_dir(&folder))?;
    let file = folder.join("issue.v11");
    let save = |a: &mut App| a.book.as_mut().unwrap().write(&a.editor, &file);
    let bytes = || ok(fs::read(&file));
    save(&mut a)?;
    let base = bytes()?;
    let (mut rival, other) = Book::load(&cap, Some(file.clone()))?;
    let original = a.book.as_ref().unwrap().work.live.document.clone();
    a.editor.place_test_caret(0, 0)?;
    type_in(&mut a, "Écho ")?;
    let b = a.book.as_ref().unwrap();
    assert!(b.changes.dirty);
    assert_ne!(original, b.work.live.document);
    assert!(b.work.live.document.snapshot().rows.iter().any(
        |r| matches!(&r.own,verity_document::Own::Paragraph(p) if p.text.starts_with("Écho "))
    ));
    save(&mut a)?;
    let first = bytes()?;
    assert!(first.starts_with(&base));
    assert!(first.len() > base.len() && first.len() < base.len() * 2);
    assert_eq!(ok(fs::read(folder.join("issue.v11.bak")))?, base);
    assert!(rival.write(&other, &file).is_err());
    save(&mut a)?;
    assert_eq!(bytes()?, first);
    key(&mut a, N::Enter)?;
    save(&mut a)?;
    let second = bytes()?;
    assert!(second.starts_with(&first));
    assert_eq!(ok(fs::read(folder.join("issue.v11.bak")))?, first);
    for cut in [first.len() + 1, first.len() + 40, second.len() - 1] {
        assert!(magazine::read(&second[..cut]).is_err());
    }
    let mut damaged = second.clone();
    damaged[base.len() + 44] ^= 1;
    assert!(magazine::read(&damaged).is_err());
    let split = current(&mut a)?;
    a.tool(Tool::Undo)?;
    save(&mut a)?;
    let (mut reopened, mut e) = Book::load(&cap, Some(file.clone()))?;
    reopened.focus(&mut e, 2, a.book.as_ref().unwrap().active)?;
    e.history(true)?;
    reopened.publish(&e)?;
    let t = &reopened.work.doc.stories[reopened.active];
    assert_eq!(split.paragraphs.len(), t.paragraphs.len());
    assert_eq!(split.paragraphs[1].origins, t.paragraphs[1].origins);
    drop(a);
    assert!(rival.write(&other, &file).is_err());
    reopened.write(&e, &file)?;
    let (doc, _) = ok(magazine::read(&bytes()?))?;
    assert_eq!(doc, reopened.work.live.document);
    println!(
        "Live saves in bytes: base {}, typing {}, split {}, no-op 0",
        base.len(),
        first.len() - base.len(),
        second.len() - first.len()
    );
    drop(reopened);
    ok(fs::remove_file(&file))?;
    ok(fs::remove_file(folder.join("issue.v11.bak")))?;
    ok(fs::remove_dir(folder))
}
