//! CL12. Journal and outside changes: a partial outside edit, a complete Save, stale evidence.
use super::*;
use crate::book::regression::journal_retry::Trial;
use verity_door::{
    caption::seal,
    extensions::FEATURE,
    measure::{Change, review},
};

const SPAN: &str = "optional/exchange/mm/span";
const CHANGE: Change<'static> = Change {
    name: "span",
    value: "2000",
    actor: "Bench",
};

fn payload() -> Vec<u8> {
    (0..=255).cycle().take(4096).collect()
}
fn bak(path: &Path) -> PathBuf {
    path.with_extension("v11.bak")
}
fn token(path: &Path, change: Change<'_>) -> R<String> {
    let preview = ok(review(path, change, None))?;
    let line = preview
        .lines()
        .last()
        .and_then(|s| s.strip_prefix("confirm\t"));
    Ok(line.ok_or("Review token")?.to_owned())
}
fn refused(path: &Path, change: Change<'_>, token: &str) -> R<()> {
    let held = (ok(fs::read(path))?, fs::read(bak(path)).ok());
    let error = review(path, change, Some(token))
        .err()
        .map(|e| e.to_string());
    assert_eq!(error.as_deref(), Some("stale_measure"));
    assert!(held == (ok(fs::read(path))?, fs::read(bak(path)).ok()));
    Ok(())
}

#[test]
fn cl12_outside_length_appends_its_own_parts_and_spares_every_other() -> R<()> {
    let (cap, dir) = (capture()?, Trial::new()?);
    let path = dir.path();
    seed(&cap, &path, KEY, &payload())?;
    let before = ok(fs::read(&path))?;
    let (doc, mut parts) = ok(magazine::read(&before))?;
    let place = seal(
        ok(std::path::absolute(&path))?
            .as_os_str()
            .as_encoded_bytes(),
    );
    let base = seal(&before);
    let exact = seal(format!("mm-1\n{place}\n{base}\nspan\n2000\nBench").as_bytes());
    let preview = format!("actor\tBench\nmm.span\tabsent\t2000\nconfirm\t{exact}\n");
    assert_eq!(ok(review(&path, CHANGE, None))?, preview);
    assert!(ok(fs::read(&path))? == before && !bak(&path).exists());
    assert_eq!(
        ok(review(&path, CHANGE, Some(&exact)))?,
        "accepted\tmm.span\t2000\n"
    );
    let after = ok(fs::read(&path))?;
    assert!(after.starts_with(&before) && (1..4096).contains(&(after.len() - before.len())));
    parts.insert(SPAN.into(), b"2000".to_vec());
    parts.insert(
        format!("optional/exchange/mm-actor/span/{base}"),
        b"Bench".to_vec(),
    );
    assert!(ok(magazine::read(&after))? == (doc, parts));
    let (book, _editor) = Book::open_file(&cap, path)?;
    assert!(!book.disk.recovering && book.disk.hash == fingerprint(&after));
    assert!(book.work.optional[KEY] == payload() && book.work.optional[SPAN] == b"2000");
    Ok(())
}

#[test]
fn cl12_consent_binds_one_file_and_revision_and_a_stale_book_leaves_the_bytes() -> R<()> {
    let (cap, dir) = (capture()?, Trial::new()?);
    let (path, copy) = (dir.path(), dir.path().with_extension("copy.v11"));
    seed(&cap, &path, KEY, &payload())?;
    let before = ok(fs::read(&path))?;
    ok(fs::write(&copy, &before))?;
    let gutter = Change {
        name: "gutter",
        value: "7",
        ..CHANGE
    };
    let span = token(&path, CHANGE)?;
    refused(&copy, CHANGE, &span)?;
    refused(&path, gutter, &span)?;
    let (mut stale, editor) = Book::open_file(&cap, path.clone())?;
    ok(review(&path, gutter, Some(&token(&path, gutter)?)))?;
    refused(&path, CHANGE, &span)?;
    let changed = ok(fs::read(&path))?;
    assert!(changed.starts_with(&before) && stale.work.optional.remove(KEY).is_some());
    assert!(stale.save(&editor, false).is_err() && stale.save(&editor, false).is_err());
    assert!(stale.disk.storage.attempt_state() == Some(crate::book::journal::State::Frozen));
    assert!(ok(fs::read(&path))? == changed && ok(fs::read(bak(&path)))? == before);
    assert!(ok(magazine::read(&changed))?.1[KEY] == payload());
    Ok(())
}

#[test]
fn cl12_desktop_save_replaces_the_exact_inventory_and_an_omitted_part_is_gone() -> R<()> {
    let (cap, dir) = (capture()?, Trial::new()?);
    let (path, control) = (dir.path(), dir.path().with_extension("control.v11"));
    seed(&cap, &path, KEY, &payload())?;
    ok(review(&path, CHANGE, Some(&token(&path, CHANGE)?)))?;
    let mid = ok(fs::read(&path))?;
    let kept = ok(magazine::read(&mid))?.1;
    ok(fs::write(&control, &mid))?;
    let (mut book, editor) = Book::open_file(&cap, path.clone())?;
    assert!(book.work.optional.remove(KEY).is_some());
    book.work.extension_required = true;
    book.work.doc.pages[0].paper ^= 0x0001_0101;
    assert!(book.save(&editor, false)?);
    let whole = (
        book.work.live.document.clone(),
        book.magazine_parts(&editor)?,
    );
    let saved = ok(fs::read(&path))?;
    assert!(saved.starts_with(&mid) && saved.len() == mid.len() + book.disk.last_bytes);
    assert!(!book.changes.dirty && book.disk.hash == fingerprint(&saved));
    drop(book);
    assert!(ok(magazine::read(&saved))? == whole);
    let (doc, parts) = whole;
    assert!(!parts.contains_key(KEY) && parts[FEATURE] == [1]);
    let ours = kept
        .iter()
        .filter(|(k, _)| k.starts_with("optional/exchange/"));
    assert!(ours.clone().count() == 2 && ours.clone().all(|(k, v)| parts.get(k) == Some(v)));
    let mut writer = ok(RecordSession::open_magazine(&control, fingerprint(&mid)))?;
    ok(writer.save_magazine(&doc, parts.clone()))?;
    assert!(ok(magazine::read(&ok(fs::read(&control))?))?.1[KEY] == payload());
    ok(writer.replace_magazine_parts(&doc, parts.clone()))?;
    assert!(ok(magazine::read(&ok(fs::read(&control))?))? == (doc, parts));
    let (again, _editor) = Book::open_file(&cap, path)?;
    assert!(again.work.extension_required && !again.work.optional.contains_key(KEY));
    Ok(())
}

#[test]
fn cl12_torn_tail_or_damaged_frame_is_refused_and_whole_generations_replay() -> R<()> {
    let (cap, dir) = (capture()?, Trial::new()?);
    let (path, bad) = (dir.path(), dir.path().with_extension("bad.v11"));
    seed(&cap, &path, KEY, &payload())?;
    let before = ok(fs::read(&path))?;
    ok(review(&path, CHANGE, Some(&token(&path, CHANGE)?)))?;
    let after = ok(fs::read(&path))?;
    assert!(
        !ok(magazine::read(&after[..before.len()]))?
            .1
            .contains_key(SPAN)
    );
    let mut cases = vec![
        after[..after.len() - 1].to_vec(),
        after[..before.len() + 20].to_vec(),
    ];
    for at in [magazine::MAGIC.len() + 40, before.len(), after.len() - 1] {
        let mut damaged = after.clone();
        damaged[at] ^= 1;
        cases.push(damaged);
    }
    for bytes in cases {
        ok(fs::write(&bad, &bytes))?;
        let opened = Book::open_file(&cap, bad.clone()).err();
        assert_eq!(
            opened.as_deref(),
            Some("Invalid publication journal. Try the backup.")
        );
        let claim = RecordSession::open_magazine(&bad, fingerprint(&bytes)).err();
        assert_eq!(
            claim.map(|e| e.kind()),
            Some(std::io::ErrorKind::InvalidData)
        );
        assert!(review(&bad, CHANGE, None).is_err());
        assert!(ok(fs::read(&bad))? == bytes && !bak(&bad).exists());
    }
    ok(fs::write(&bad, &after))?;
    assert!(Book::open_file(&cap, bad)?.0.work.optional[SPAN] == b"2000");
    Ok(())
}
