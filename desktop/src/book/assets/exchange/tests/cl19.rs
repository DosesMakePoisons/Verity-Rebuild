//! CL19 caption exchange: a view made before another edit is refused by the real command.
use super::*;

fn journal(cap: &Capture) -> R<(PathBuf, PathBuf, String)> {
    let dir = std::env::temp_dir().join(format!("cl19-caption-{}", uid()));
    ok(fs::create_dir_all(&dir))?;
    let path = dir.join("native.v11");
    let mut app = crate::book::regression::issue(cap)?;
    let book = app.book.as_mut().unwrap();
    let (p, i) = book.work.placements()[0];
    book.work.doc.pages[p].objects[i].photo.caption = Caption::Title;
    book.write(&app.editor, &path)?;
    let title = book.work.doc.pages[p].objects[i].title();
    Ok((dir, path, title))
}

fn run(mode: &str, file: &Path, proposal: &Path, last: OsString) -> R<()> {
    execute(&[
        mode.into(),
        file.into(),
        proposal.into(),
        "Editor".into(),
        last,
    ])
}

fn view(file: &Path, out: &Path) -> R<String> {
    execute(&["--caption-view".into(), file.into(), "1".into(), out.into()])?;
    ok(fs::read_to_string(out))
}

fn confirm(file: &Path, proposal: &Path, report: &Path) -> R<OsString> {
    run("--caption-preview", file, proposal, report.into())?;
    let text = ok(fs::read_to_string(report))?;
    let token = text
        .lines()
        .last()
        .and_then(|line| line.strip_prefix("confirm\t"))
        .ok_or("Missing confirmation")?;
    Ok(token.into())
}

fn retitle(view: &str, from: &str, to: &str) -> String {
    view.replace(&format!("\t{from}\n"), &format!("\t{to}\n"))
}

// The stale proposal and its once-valid token change nothing on disk. A proposal made
// from a fresh view of the same file is then accepted.
fn refused_then_accepted(
    cap: &Capture,
    (dir, path): (&Path, &Path),
    (stale, token): (&Path, OsString),
    current: &str,
) -> R<()> {
    let edited = ok(fs::read(path))?;
    let report = dir.join("stale-report.txt");
    let error = run("--caption-accept", path, stale, token).unwrap_err();
    assert!(
        error.contains("Stale or altered view for picture 1"),
        "{error}"
    );
    assert!(run("--caption-preview", path, stale, report.clone().into()).is_err());
    assert!(!report.exists());
    assert!(ok(fs::read(path))? == edited);
    let fresh = dir.join("fresh.tsv");
    let latest = view(path, &dir.join("fresh-view.tsv"))?;
    ok(fs::write(&fresh, retitle(&latest, current, "New coast")))?;
    assert!(ok(fs::read_to_string(stale))? != ok(fs::read_to_string(&fresh))?);
    let token = confirm(path, &fresh, &dir.join("fresh-report.txt"))?;
    run("--caption-accept", path, &fresh, token)?;
    let saved = ok(fs::read(path))?;
    assert!(saved.starts_with(&edited) && saved.len() > edited.len());
    let (book, editor) = Book::load(cap, Some(path.into()))?;
    let (p, i) = book.work.placements()[0];
    assert_eq!(book.work.doc.pages[p].objects[i].title(), "New coast");
    drop((book, editor));
    ok(fs::remove_dir_all(dir))
}

#[test]
fn cl19_stale_caption_is_refused_after_another_caption_is_accepted() -> R<()> {
    let cap = capture()?;
    let (dir, path, title) = journal(&cap)?;
    let original = ok(fs::read(&path))?;
    let first = view(&path, &dir.join("view.tsv"))?;
    let stale = dir.join("stale.tsv");
    ok(fs::write(&stale, retitle(&first, &title, "New coast")))?;
    let old = confirm(&path, &stale, &dir.join("report.txt"))?;
    assert!(ok(fs::read(&path))? == original);

    let other = dir.join("other.tsv");
    ok(fs::write(&other, retitle(&first, &title, "Other shore")))?;
    let token = confirm(&path, &other, &dir.join("other-report.txt"))?;
    run("--caption-accept", &path, &other, token)?;
    assert!(ok(fs::read(&path))? != original);
    refused_then_accepted(&cap, (&dir, &path), (&stale, old), "Other shore")
}

#[test]
fn cl19_stale_caption_is_refused_after_an_unrelated_saved_edit() -> R<()> {
    let cap = capture()?;
    let (dir, path, title) = journal(&cap)?;
    let original = ok(fs::read(&path))?;
    let first = view(&path, &dir.join("view.tsv"))?;
    let stale = dir.join("stale.tsv");
    ok(fs::write(&stale, retitle(&first, &title, "New coast")))?;
    let old = confirm(&path, &stale, &dir.join("report.txt"))?;

    // The title on disk stays the same. Only the file the view was made from has moved on.
    let (mut book, editor) = Book::load(&cap, Some(path.clone()))?;
    let (p, i) = book.work.placements()[0];
    let (page, index) = book.work.placements()[1];
    let fit = !book.work.doc.pages[page].objects[index].fit;
    book.work.doc.pages[page].objects[index].fit = fit;
    book.write(&editor, &path)?;
    assert_eq!(book.work.doc.pages[p].objects[i].title(), title);
    drop((book, editor));
    let (saved, editor) = Book::load(&cap, Some(path.clone()))?;
    assert_eq!(saved.work.doc.pages[page].objects[index].fit, fit);
    assert_eq!(saved.work.doc.pages[p].objects[i].title(), title);
    drop((saved, editor));
    assert!(ok(fs::read(&path))? != original);
    refused_then_accepted(&cap, (&dir, &path), (&stale, old), &title)
}
