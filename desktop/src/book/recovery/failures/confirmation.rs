//! Repair 07. Observe the two names while confirmation is still in doubt.
//! Only use unique, disposable directories. Never scan the shared temp folder.
use super::*;
use std::cell::RefCell;
use std::rc::Rc;

struct Reader {
    name: PathBuf,
    id: Identity,
    file: Option<fs::File>,
}

fn watch(hold: bool) -> Rc<RefCell<Option<Reader>>> {
    let observed = Rc::new(RefCell::new(None));
    let slot = observed.clone();
    at_install(move |target| {
        let names: Vec<_> = fs::read_dir(target.parent().unwrap())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|p| p.extension().is_some_and(|ext| ext == "tmp"))
            .collect();
        let [name] = names.try_into().expect("one temporary name before linking");
        gone(target);
        let file = fs::File::open(&name).unwrap();
        let id = identity(&file).unwrap();
        assert_eq!(information(&file).unwrap().number_of_links(), 1);
        let file = if hold {
            Some(file)
        } else {
            drop(file);
            None
        };
        slot.replace(Some(Reader { name, id, file }));
    });
    observed
}

fn gone(path: &Path) {
    assert_eq!(
        fs::symlink_metadata(path).unwrap_err().raw_os_error(),
        Some(2)
    );
}

fn reject(book: &mut Book, e: &Editor, path: &Path) -> R<()> {
    book.publish(e)?;
    let prior = book.disk.path.clone();
    let source = prior
        .as_ref()
        .map(fs::read)
        .transpose()
        .map_err(|e| e.to_string())?;
    let association = (
        book.disk.identity,
        book.disk.hash,
        book.disk.last_bytes,
        book.disk.journal,
        book.disk.recovering,
    );
    let status = book.save_status(e).label();
    let flags = (book.changes.dirty, book.changes.history_dirty);
    let saved = book.changes.saved_pages.clone();
    let doc = book.work.live.document.clone();
    let parts = book.magazine_parts(e)?;
    let expected = ok(magazine::base(&doc, &parts))?;
    let reader = watch(true);
    let error = book.write(e, path).unwrap_err();
    let observed = reader.take().expect("missed installation");
    let mut handle = observed.file.unwrap();
    let temp = observed.name;
    assert!(
        error.contains("A copy was created at")
            && error.contains(&path.display().to_string())
            && error.contains(&temp.display().to_string())
            && error.ends_with("The temporary name may remain."),
        "{error}"
    );
    // The link count can already be one while the temporary name still
    // resolves. Read via the held handle, since a new open can be denied.
    let links = ok(information(&handle))?.number_of_links();
    assert_eq!(
        ok(fs::symlink_metadata(&temp))?.len(),
        expected.len() as u64
    );
    let reopen = fs::File::open(&temp).err().and_then(|e| e.raw_os_error());
    assert!(identity(&ok(fs::File::open(path))?)? == observed.id);
    let mut held = Vec::new();
    ok(handle.read_to_end(&mut held))?;
    assert!(ok(fs::read(path))? == expected && held == expected);
    assert_eq!(book.disk.path, prior);
    assert!(
        association
            == (
                book.disk.identity,
                book.disk.hash,
                book.disk.last_bytes,
                book.disk.journal,
                book.disk.recovering
            )
    );
    assert_eq!((book.changes.dirty, book.changes.history_dirty), flags);
    assert_eq!(book.save_status(e).label(), status);
    assert!(
        book.changes.saved_pages == saved
            && book.work.live.document == doc
            && book.magazine_parts(e)? == parts
    );
    println!(
        "copy07 held {status} bytes={} links={links} temporary visible, reopen error={reopen:?}, same identity, refused: {error}",
        expected.len()
    );
    drop(handle);
    gone(&temp);
    let final_file = ok(fs::File::open(path))?;
    assert!(identity(&final_file)? == observed.id);
    assert_eq!(ok(information(&final_file))?.number_of_links(), 1);
    drop(final_file);
    // Cleanup is not retroactive confirmation. Reusing the occupied name
    // must fail without replacing it or appending to it.
    assert!(
        book.write(e, path)
            .unwrap_err()
            .contains("filename is taken")
    );
    assert_eq!(book.disk.path, prior);
    assert_eq!(book.save_status(e).label(), status);
    assert!(ok(fs::read(path))? == expected);
    gone(&sibling(path));
    if let (Some(name), Some(bytes)) = (prior, source) {
        assert!(ok(fs::read(name))? == bytes);
    }
    println!("copy07 released temporary absent, links=1, occupied retry refused");
    Ok(())
}

#[test]
fn copy07_unconfirmed_new_and_edited_issue_need_a_fresh_name() -> R<()> {
    let cap = capture()?;
    for edited in [false, true] {
        let dir = std::env::temp_dir().join(format!("verity-confirm-{}", uid()));
        ok(fs::create_dir(&dir))?;
        let mut a = regression::issue(&cap)?;
        let b = a.book.as_mut().unwrap();
        let source = dir.join("original.v11");
        if edited {
            b.write(&a.editor, &source)?;
            a.editor.place_test_caret(0, 0)?;
            a.editor.paste("Keep this correction. ")?;
            b.publish(&a.editor)?;
            assert_eq!(b.save_status(&a.editor).label(), "Unsaved changes");
        } else {
            assert_eq!(b.save_status(&a.editor).label(), "New publication");
        }
        let refused = dir.join("unconfirmed.v11");
        reject(b, &a.editor, &refused)?;
        let fresh = dir.join("fresh.v11");
        let prior = ok(fs::read(&refused))?;
        let reader = watch(false);
        b.write(&a.editor, &fresh)?;
        let observed = reader.take().expect("missed retry");
        gone(&observed.name);
        assert!(b.disk.identity == Some(observed.id));
        assert_eq!(b.disk.path.as_ref(), Some(&fresh));
        assert_eq!(b.save_status(&a.editor).label(), "Saved");
        assert!(ok(fs::read(&refused))? == prior && ok(fs::read(&fresh))? == prior);
        let expected = (b.work.live.document.clone(), b.magazine_parts(&a.editor)?);
        drop(a);
        let (mut loaded, e) = Book::load(&cap, Some(fresh.clone()))?;
        assert!(
            loaded.work.live.document == expected.0 && loaded.magazine_parts(&e)? == expected.1
        );
        drop(loaded);
        println!("copy07 reader released before link, confirmed and reopened fresh issue");
        for path in [refused, fresh] {
            ok(fs::remove_file(path))?;
        }
        if edited {
            ok(fs::remove_file(source))?;
        }
        ok(fs::remove_dir(dir))?;
    }
    Ok(())
}

#[test]
fn copy07_reused_temp_name_is_never_removed_or_accepted() -> R<()> {
    let dir = std::env::temp_dir().join(format!("verity-reuse-{}", uid()));
    ok(fs::create_dir(&dir))?;
    let target = dir.join("copy.v11");
    let cap = capture()?;
    let (mut b, e) = Book::load(&cap, None)?;
    let data = ok(magazine::base(
        &b.work.live.document.clone(),
        &b.magazine_parts(&e)?,
    ))?;
    let folder = Folder::hold(&target)?;
    let (temp, mut file) = claim(&dir)?;
    ok(file.write_all(&data))?;
    ok(file.sync_all())?;
    let id = identity(&file)?;
    ok(fs::hard_link(&temp, &target))?;
    drop(file);
    gone(&temp);
    // A different owner acquires the released name before inspection.
    ok(ok(fs::File::create_new(&temp))?.write_all(b"other owner"))?;
    assert!(identity(&ok(fs::File::open(&temp))?)? != id);
    let error = confirm(folder, &target, (&temp, id), &data)
        .err()
        .expect("ambiguous name accepted");
    assert_eq!(error, "The temporary name may remain.");
    assert!(ok(fs::read(&target))? == data && ok(fs::read(&temp))? == b"other owner");
    ok(fs::remove_file(target))?;
    ok(fs::remove_file(temp))?;
    ok(fs::remove_dir(dir))
}

#[test]
fn copy07_save_as_and_save_on_close_leave_the_unsaved_issue_open() -> R<()> {
    let cap = capture()?;
    let mut a = regression::issue(&cap)?;
    let dir = std::env::temp_dir().join(format!("verity-consent-{}", uid()));
    ok(fs::create_dir(&dir))?;
    a.editor.place_test_caret(0, 0)?;
    a.editor.paste("First correction. ")?;
    let first = a.editor.draft_words()?;
    a.editor.paste("Second correction. ")?;
    let second = a.editor.draft_words()?;
    assert_ne!(first, second);
    a.editor.history(false)?;
    assert_eq!(a.editor.draft_words()?, first);
    a.book.as_mut().unwrap().publish(&a.editor)?;
    let stamp = a.editor.draft_stamp();
    for closing in [false, true] {
        let target = dir.join(if closing { "close.v11" } else { "save-as.v11" });
        let name = target.to_str().unwrap();
        let reader = watch(true);
        let error = if closing {
            dialogs::replies([("close", "Yes"), ("save", name)]);
            a.book.as_mut().unwrap().close(&a.editor).unwrap_err()
        } else {
            a.bar.report = "Already saved".into();
            dialogs::replies([("save", name)]);
            let result = a.execute(workspace::Do::SaveAs);
            assert!(a.bar.report.is_empty());
            result.unwrap_err()
        };
        dialogs::without_prompts(|| ());
        assert!(
            error.contains("save under another name")
                && error.contains(name)
                && error.ends_with("The temporary name may remain."),
            "{error}"
        );
        let b = a.book.as_ref().unwrap();
        assert!(b.disk.path.is_none() && b.changes.dirty && a.editor.matches_draft(&stamp));
        assert_eq!(b.save_status(&a.editor).label(), "Unsaved changes");
        let observed = reader.take().unwrap();
        drop(observed.file);
        gone(&observed.name);
    }
    let fresh = dir.join("retry.v11");
    dialogs::replies([("save", fresh.to_str().unwrap())]);
    a.execute(workspace::Do::SaveAs)?;
    assert!(a.bar.report.starts_with("Saved"));
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.disk.path.as_ref(), Some(&fresh));
    let story = b.active;
    let page = b.page;
    drop(a);
    let (mut b, mut e) = Book::load(&cap, Some(fresh.clone()))?;
    b.focus(&mut e, page, story)?;
    assert_eq!(e.draft_words()?, first);
    e.history(true)?;
    assert_eq!(e.draft_words()?, second);
    e.history(false)?;
    assert_eq!(e.draft_words()?, first);
    drop(b);
    let bytes = ok(fs::read(&fresh))?;
    for name in ["close.v11", "save-as.v11", "retry.v11"] {
        let file = dir.join(name);
        assert!(ok(fs::read(&file))? == bytes);
        ok(fs::remove_file(file))?;
    }
    ok(fs::remove_dir(dir))
}
