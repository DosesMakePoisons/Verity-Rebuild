//! X15 exercises the same argument dispatch and editor history used by desktop.
use super::*;
mod cl19;

#[test]
fn x15_desktop_history() -> R<()> {
    let cap = capture()?;
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(uid());
    ok(fs::create_dir_all(&dir))?;
    let path = dir.join("native.v11");
    let mut app = crate::book::regression::issue(&cap)?;
    let book = app.book.as_mut().unwrap();
    let (p, i) = book.work.placements()[0];
    let initial = book.work.doc.pages.clone();
    book.work.doc.pages[p].objects[i].photo.caption = Caption::Title;
    book.work
        .optional
        .insert("optional/sample".into(), vec![42]);
    book.write(&app.editor, &path)?;
    let before = book.work.doc.pages.clone();
    let original = ok(fs::read(&path))?;
    drop(app);

    check_recovery_refusal(&dir, &original)?;
    let view = dir.join("original.tsv");
    let proposal = dir.join("proposal.tsv");
    let preview = dir.join("report.txt");
    let file = path.clone().into_os_string();
    execute(&[
        "--caption-view".into(),
        file.clone(),
        "1".into(),
        view.clone().into(),
    ])?;
    let source = ok(fs::read_to_string(view))?;
    let changed = source.replace(
        &format!("\t{}\n", before[p].objects[i].title()),
        "\tNew coast\n",
    );
    let review = |mode: &str, actor: &str, last: OsString| {
        execute(&[
            mode.into(),
            file.clone(),
            proposal.clone().into(),
            actor.into(),
            last,
        ])
    };
    let offer = || review("--caption-preview", "Editor", preview.clone().into());
    ok(fs::write(&proposal, changed.replace("bytes.1", "bytes.2")))?;
    assert!(offer().is_err());
    ok(fs::write(&proposal, changed))?;
    offer()?;
    let report = ok(fs::read_to_string(preview))?;
    assert!(report.contains("after\tNew coast\n"));
    let token = report
        .lines()
        .last()
        .unwrap()
        .strip_prefix("confirm\t")
        .unwrap();
    let accept = |actor| review("--caption-accept", actor, token.into());
    assert!(accept("Other").is_err());
    #[cfg(feature = "journal-tests")]
    {
        use magazine::trials::{Fault, during};
        let error = during(Fault::Before, || accept("Editor")).unwrap_err();
        assert!(error.contains("caption") && !error.contains("Keep edits"));
    }
    assert!(ok(fs::read(&path))? == original);
    accept("Editor")?;
    let saved = ok(fs::read(&path))?;
    assert!(saved.starts_with(&original) && saved.len() > original.len());
    assert!(accept("Editor").is_err());
    assert!(ok(fs::read(&path))? == saved);
    check_history(&cap, &path, before, initial)
}

fn check_history(cap: &Capture, path: &Path, before: Vec<Page>, initial: Vec<Page>) -> R<()> {
    let (mut book, mut editor) = Book::load(cap, Some(path.into()))?;
    let (p, i) = book.work.placements()[0];
    let mut expected = before.clone();
    expected[p].objects[i].photo.title = "New coast".into();
    assert!(book.work.doc.pages == expected);
    assert!(
        book.work
            .optional
            .iter()
            .any(|(k, v)| k.starts_with("optional/exchange/image/1/") && v == b"Editor")
    );
    assert_eq!(book.work.optional["optional/sample"], [42]);
    book.object_history(&mut editor, false)?;
    assert!(book.work.doc.pages == before);
    book.object_history(&mut editor, false)?;
    assert!(book.work.doc.pages == initial);
    book.write(&editor, path)?;
    drop(book);
    let (mut book, mut editor) = Book::load(cap, Some(path.into()))?;
    book.object_history(&mut editor, true)?;
    assert!(book.work.doc.pages == before);
    book.object_history(&mut editor, true)?;
    assert!(book.work.doc.pages == expected);
    Ok(())
}

fn check_recovery_refusal(dir: &Path, original: &[u8]) -> R<()> {
    let backup = dir.join("native.v11.BaK");
    ok(fs::write(&backup, original))?;
    let error = execute(&[
        "--caption-accept".into(),
        backup.clone().into(),
        dir.join("absent.tsv").into(),
        "Editor".into(),
        "token".into(),
    ]);
    assert_eq!(error, Err(recovery::FRESH.into()));
    assert!(ok(fs::read(&backup))? == original);
    ok(fs::remove_file(backup))
}
