//! F04, F05 and F13. Keep reserved names and generations out of whole saves.
use super::*;

#[test]
fn reserved_and_ambiguous_names_never_become_the_publication() -> R<()> {
    let cap = capture()?;
    let (mut book, editor) = Book::load(&cap, None)?;
    let dir = std::env::temp_dir().join(uid());
    ok(fs::create_dir(&dir))?;
    for name in [
        "old.BaK",
        "edition.bak. ",
        "copy.v11.",
        "copy.v11 ",
        "a.v11:notes",
    ] {
        assert!(book.write(&editor, &dir.join(name)).is_err(), "{name}");
        assert!(book.disk.path.is_none());
        assert_eq!(ok(fs::read_dir(&dir))?.count(), 0);
    }
    ok(fs::remove_dir(dir))
}

#[test]
fn late_backup_blocks_adoption_and_keeps_the_original_pair() -> R<()> {
    let cap = capture()?;
    let dir = std::env::temp_dir().join(uid());
    ok(fs::create_dir(&dir))?;
    let source = dir.join("original.v11");
    let target = dir.join("new.v11");
    let sibling = target.with_extension("v11.bak");
    let mut app = issue(&cap)?;
    app.book.as_mut().unwrap().write(&app.editor, &source)?;
    let before = ok(fs::read(&source))?;
    type_in(&mut app, "changes")?;
    let b = app.book.as_mut().unwrap();
    b.publish(&app.editor)?;
    let hash = b.disk.hash;
    recovery::at_install(|file| {
        fs::File::create_new(file.with_extension("v11.bak"))
            .unwrap()
            .write_all(b"earlier issue")
            .unwrap();
    });
    assert!(b.write(&app.editor, &target).is_err());
    assert!(
        b.changes.dirty
            && b.changes.history_dirty
            && b.disk.hash == hash
            && b.disk.path.as_ref() == Some(&source)
    );
    assert!(ok(fs::read(&source))? == before);
    assert_eq!(ok(fs::read(&sibling))?, b"earlier issue");
    let observed = ok(magazine::read(&ok(fs::read(&target))?))?;
    assert!(observed.0 == b.work.live.document && observed.1 == b.magazine_parts(&app.editor)?);
    ok(fs::remove_file(target))?;
    drop(app);
    ok(fs::remove_file(source))?;
    ok(fs::remove_file(sibling))?;
    ok(fs::remove_dir(dir))
}

#[test]
fn changed_legacy_source_refuses_conversion() -> R<()> {
    let cap = capture()?;
    let dir = std::env::temp_dir().join(uid());
    ok(fs::create_dir(&dir))?;
    let source = dir.join("archive.v11");
    let data = include_bytes!("../../../tideline.json");
    ok(fs::write(
        &source,
        [OLD_MAGIC, &fingerprint(data), data].concat(),
    ))?;
    let (mut book, editor) = Book::load(&cap, Some(source.clone()))?;
    ok(fs::write(&source, b"changed elsewhere"))?;
    assert!(book.write(&editor, &dir.join("new.v11")).is_err());
    assert_eq!(ok(fs::read(&source))?, b"changed elsewhere");
    assert_eq!(book.disk.path, Some(source.clone()));
    ok(fs::remove_file(source))?;
    ok(fs::remove_dir(dir))
}
