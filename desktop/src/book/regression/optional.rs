//! Optional magazine parts cross normal Save, Save As and history changes.
use super::*;

mod cl11;
mod cl12;

const KEY: &str = "optional/example.invalid/raw";

fn seed(cap: &Capture, path: &Path, key: &str, value: &[u8]) -> R<usize> {
    let mut app = issue(cap)?;
    shortcut(&mut app, "a")?;
    type_in(&mut app, "first revision")?;
    let book = app.book.as_mut().ok_or("Missing book")?;
    book.write(&app.editor, path)?;
    let (doc, mut parts) = ok(magazine::read(&ok(fs::read(path))?))?;
    parts.insert(key.into(), value.to_vec());
    ok(fs::write(path, ok(magazine::base(&doc, &parts))?))?;
    Ok(book.active)
}

#[test]
fn required_and_broken_history_still_refused() -> R<()> {
    let cap = capture()?;
    for key in [
        "required/vendor",
        "optional/",
        "inline/2",
        "art/1/2",
        "step/0/1/3",
    ] {
        let path = std::env::temp_dir().join(format!("{}.v11", uid()));
        seed(&cap, &path, key, &[0xff])?;
        assert!(Book::load(&cap, Some(path.clone())).is_err(), "{key}");
        ok(fs::remove_file(path))?;
    }
    Ok(())
}

#[test]
fn optional_parts_survive_save_as_and_redo() -> R<()> {
    let cap = capture()?;
    let path = std::env::temp_dir().join(format!("{}.v11", uid()));
    let copy = path.with_extension("copy.v11");
    let payload = vec![0xff; 1024 * 1024];
    let active = seed(&cap, &path, KEY, &payload)?;
    let (mut book, mut editor) = Book::load(&cap, Some(path.clone()))?;
    book.focus(&mut editor, 2, active)?;
    editor.history(false)?;
    assert!(book.save(&editor, false)?);
    assert!(book.disk.last_bytes > 0 && book.disk.last_bytes < payload.len());
    assert!(book.save(&editor, false)?);
    assert_eq!(book.disk.last_bytes, 0);
    book.write(&editor, &copy)?;
    drop(book);
    for file in [&path, &copy] {
        let (_, parts) = ok(magazine::read(&ok(fs::read(file))?))?;
        assert_eq!(parts.get(KEY).map(Vec::len), Some(payload.len()));
        assert!(parts[KEY] == payload);
        let (mut opened, mut edit) = Book::load(&cap, Some(file.clone()))?;
        opened.focus(&mut edit, 2, active)?;
        edit.history(true)?;
        let mut story = opened.work.doc.stories[active].clone();
        edit.snapshot(&mut story)?;
        assert_eq!(story.paragraphs[0].text, "first revision");
        opened.write(&edit, file)?;
        drop(opened);
        let (_, parts) = ok(magazine::read(&ok(fs::read(file))?))?;
        assert!(parts[KEY] == payload);
        assert!(
            !parts
                .keys()
                .any(|k| k.starts_with("step/") && k.ends_with("/1/0"))
        );
        ok(fs::remove_file(file))?;
        let backup = file.with_extension("v11.bak");
        let (_, parts) = ok(magazine::read(&ok(fs::read(&backup))?))?;
        assert!(parts[KEY] == payload);
        ok(fs::remove_file(backup))?;
    }
    Ok(())
}
