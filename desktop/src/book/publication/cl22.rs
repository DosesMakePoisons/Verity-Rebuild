//! CL22: a reading edition reads only the saved file. Its seal and text ignore live work.
use super::*;
use std::io::Read;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn type_text(a: &mut App, s: &str) -> R<()> {
    a.press(K::Character(s.into()), Some(s))
}

fn entry(zip: &mut zip::ZipArchive<Cursor<Vec<u8>>>, name: &str) -> R<String> {
    let mut text = String::new();
    ok(ok(zip.by_name(name))?.read_to_string(&mut text))?;
    Ok(text)
}

// Escaped text of the first plain paragraph in a story drawn only on `sheet`.
fn marker(b: &Book, sheet: usize) -> R<String> {
    let text = b
        .work
        .doc
        .stories
        .iter()
        .filter(|t| t.frames.iter().all(|f| f.page == sheet) && b.work.role(t).is_none())
        .flat_map(|t| &t.paragraphs)
        .map(|p| p.text.trim())
        .find(|s| s.len() > 8)
        .ok_or("No plain text on the moved sheet")?;
    reading::escape(text)
}

#[test]
fn cl22_export_seals_the_saved_body_and_omits_later_typing() -> R<()> {
    let cap = capture()?;
    let mut a = regression::issue(&cap)?;
    type_text(&mut a, "Quillwort ")?;
    a.page_action(pages::Action::Move(5, 0, false))?;
    let folder = std::env::temp_dir().join(format!("verity-cl22-{}", uid()));
    ok(fs::create_dir(&folder))?;
    let path = folder.join("saved.v11");
    let b = a.book.as_mut().unwrap();
    b.write(&a.editor, &path)?;
    b.focus(&mut a.editor, 2, b.active)?;
    type_text(&mut a, "Zephyr ")?;
    let saved = ok(fs::read(&path))?;
    let out = folder.join("edition");
    export(path.clone(), &out, None)?;
    assert!(ok(fs::read(&path))? == saved);
    // Positive control: the unsaved word is real live work.
    let b = a.book.as_mut().unwrap();
    assert!(b.reading_xhtml(&a.editor, false)?.contains("Zephyr"));
    assert!(b.changes.dirty);
    let epub = ok(fs::read(out.join("book.epub")))?;
    let mut zip = ok(zip::ZipArchive::new(Cursor::new(epub)))?;
    let page = entry(&mut zip, "reading.xhtml")?;
    let opf = entry(&mut zip, "book.opf")?;
    let browser = ok(fs::read_to_string(out.join("reader.xhtml")))?;
    let seal = fingerprint(opening::reader::file_body(&saved)?);
    let id = format!(
        "urn:verity:reading:{}:sha256:{}",
        hex(&fingerprint(page.as_bytes())),
        hex(&seal)
    );
    assert!(opf.contains(&id), "{opf}");
    let (mut l, e) = Book::load(&cap, Some(path.clone()))?;
    assert_eq!(l.work.paging.order, [5, 0, 1, 2, 3, 4, 6, 7]);
    assert!(page == l.reading_xhtml(&e, false)?);
    assert!(browser == l.reading_xhtml(&e, true)?);
    let moved = marker(&l, 5)?;
    for text in [&page, &browser] {
        assert!(!text.contains("Zephyr"));
        let typed = text.find("Quillwort").ok_or("Missing saved text")?;
        assert!(text.find(&moved).ok_or("Missing moved sheet")? < typed);
    }
    let range = folder.join("range");
    let refused = export(path.clone(), &range, Some((0, 9, "Excerpt".into())));
    assert_eq!(refused.unwrap_err(), "Invalid page range");
    let mut bad = saved.clone();
    let middle = bad.len() / 2;
    bad[middle] ^= 1;
    let damaged = folder.join("damaged.v11");
    ok(fs::write(&damaged, &bad))?;
    let broken = folder.join("broken");
    assert!(export(damaged, &broken, None).is_err());
    assert!(!range.exists() && !broken.exists());
    assert!(ok(fs::read(&path))? == saved);
    drop((a, l, e));
    ok(fs::remove_dir_all(folder))
}
