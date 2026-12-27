//! Native Open, the explicit sample and a new publication.
use super::*;
use crate::book::navigation::article;
use journal_retry::Trial;
use workspace::Do;

mod cl10;

type Shape = (Vec<String>, usize, usize, Option<PathBuf>, bool);

fn shape(a: &App) -> Shape {
    let b = a.book.as_ref().unwrap();
    let ids = b.work.doc.stories.iter().map(|t| t.id.clone()).collect();
    (ids, b.page, b.active, b.disk.path.clone(), b.changes.dirty)
}

fn open_with(a: &mut App, name: &str) -> R<()> {
    dialogs::replies([("open", name)]);
    a.execute(Do::Open)
}

#[test]
fn bm03_open_typo_missing_invalid_and_cancel_keep_live_work() -> R<()> {
    let cap = capture()?;
    let dir = Trial::new()?;
    let path = dir.path();
    let mut a = issue(&cap)?;
    let b = a.book.as_mut().unwrap();
    b.write(&a.editor, &path)?;
    let valid = ok(fs::read(&path))?;
    let folder = path.parent().unwrap();
    let typo = folder.join("issue.v1l");
    let missing = folder.join("absent").join("issue.v11");
    let (bad, cut) = (folder.join("bad.v11"), folder.join("cut.v11"));
    ok(fs::write(&bad, b"broken"))?;
    ok(fs::write(&cut, &valid[..valid.len() / 2]))?;
    let before = shape(&a);
    let text = bytes(&mut a)?;
    let stamp = a.editor.draft_stamp();
    for name in [typo, missing, bad, cut] {
        let error = open_with(&mut a, name.to_str().unwrap()).unwrap_err();
        assert!(!error.is_empty(), "{name:?}");
        assert_eq!(shape(&a), before, "{name:?}");
        assert!(a.editor.matches_draft(&stamp), "{name:?}");
        assert!(bytes(&mut a)? == text, "{name:?}");
    }
    open_with(&mut a, "")?;
    assert_eq!(shape(&a), before);
    assert!(a.editor.matches_draft(&stamp));
    open_with(&mut a, path.to_str().unwrap())?;
    assert_eq!(a.book.as_ref().unwrap().disk.path.as_ref(), Some(&path));
    Ok(())
}

#[test]
fn bm03_tideline_article_link_leads_to_its_story() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let b = a.book.as_ref().unwrap();
    assert!(b.disk.path.is_none() && b.work.doc.stories.iter().any(article));
    assert!(b.title().starts_with("Tideline"));
    let shown = b.page;
    let (story, command) = b
        .outline()
        .into_iter()
        .find_map(|(_, c)| match c {
            Do::Outline(i) if b.work.doc.stories[i].frames[0].page != shown => Some((i, c)),
            _ => None,
        })
        .ok_or("No sample article row on another page")?;
    a.execute(command)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.page, b.work.doc.stories[story].frames[0].page);
    assert_ne!(b.page, shown);
    a.visit(1)?;
    a.pointer = Some(a.view.screen(184, 440));
    assert!(a.edit_link()?);
    let b = a.book.as_ref().unwrap();
    assert_eq!(
        b.work.doc.stories[b.active].id,
        "ba459e9a576d44078d7e5e6738676180"
    );
    assert_eq!(b.page, 2);
    Ok(())
}

#[test]
fn bm03_open_file_reports_failures_and_only_tideline_selects_the_sample() -> R<()> {
    let cap = capture()?;
    let dir = Trial::new()?;
    let typo = dir.path().with_extension("v1l");
    let bad = dir.path().with_extension("bad");
    let empty = dir.path().with_extension("empty");
    ok(fs::write(&bad, b"broken"))?;
    ok(fs::write(&empty, b""))?;
    for path in [typo, bad, empty] {
        assert!(Book::open_file(&cap, path.clone()).is_err(), "{path:?}");
    }
    let (sample, _) = Book::tideline(&cap)?;
    assert!(sample.disk.path.is_none() && sample.work.doc.stories.iter().any(article));
    Ok(())
}

#[test]
fn bm03_fresh_has_no_sample_links_stories_or_file() -> R<()> {
    let cap = capture()?;
    let (fresh, _) = Book::fresh(&cap)?;
    assert!(fresh.title().starts_with("Untitled"));
    assert!(fresh.work.doc.assets.is_empty() && fresh.work.inline.is_empty());
    let (sample, _) = Book::tideline(&cap)?;
    assert!(
        fresh
            .work
            .doc
            .stories
            .iter()
            .all(|t| sample.work.destination(&t.id).is_none())
    );
    assert!(fresh.disk.path.is_none() && !fresh.work.doc.stories.is_empty());
    assert!(fresh.work.doc.stories.iter().all(|t| !article(t)));
    for t in &fresh.work.doc.stories {
        assert!(fresh.value(t).is_none());
        assert!(t.paragraphs.iter().all(|p| p.text.is_empty()));
    }
    assert!(fresh.outline().is_empty());
    Ok(())
}

#[test]
fn bm03_fresh_edit_saves_and_opens_without_sample_links() -> R<()> {
    let cap = capture()?;
    let dir = Trial::new()?;
    let path = dir.path();
    let mut a = issue(&cap)?;
    let (book, editor) = Book::fresh(&cap)?;
    a.book = Some(book);
    a.editor = editor;
    a.editor.place_test_caret(0, 0)?;
    type_in(&mut a, "Lantern ")?;
    let b = a.book.as_mut().unwrap();
    b.publish(&a.editor)?;
    b.write(&a.editor, &path)?;
    let want = paragraphs(&mut a)?;
    assert!(want[0].starts_with("Lantern "));
    let mut a = issue(&cap)?;
    open_with(&mut a, path.to_str().unwrap())?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.disk.path.as_ref(), Some(&path));
    assert!(b.work.doc.stories.iter().all(|t| !article(t)));
    assert_eq!(paragraphs(&mut a)?, want);
    assert!(a.book.as_ref().unwrap().outline().is_empty());
    Ok(())
}

#[test]
fn bm03_ordinary_launch_reports_the_requested_name() -> R<()> {
    let cap = capture()?;
    let dir = Trial::new()?;
    let bad = dir.path();
    ok(fs::write(&bad, b"broken"))?;
    for file in [bad.with_extension("v1l"), bad.clone()] {
        dialogs::replies([("launch", "OK")]);
        let args = [file.clone().into_os_string()];
        let message = crate::launch::start(&cap, &args)
            .err()
            .ok_or("Opened a substitute")?;
        assert!(message.contains(&file.display().to_string()));
    }
    assert_eq!(ok(fs::read(&bad))?, b"broken");
    let fresh = crate::launch::start(&cap, &[])?.ok_or("Missing blank window")?;
    assert!(
        fresh
            .book
            .as_ref()
            .is_some_and(|b| b.title().starts_with("Untitled"))
    );
    let mut sample = crate::launch::start(&cap, &["--tideline".into()])?.ok_or("Missing sample")?;
    sample.visit(1)?;
    sample.pointer = Some(sample.view.screen(184, 440));
    assert!(sample.edit_link()?);
    assert_eq!(sample.book.as_ref().unwrap().page, 2);
    Ok(())
}
