//! CL11. Reading existing work: container seals, version checks and opaque records.
use super::*;
use crate::book::regression::journal_retry::Trial;

const LEGACY: &[u8] = tideline::ISSUE;

fn sealed(magic: &[u8], body: &[u8]) -> Vec<u8> {
    [magic, &fingerprint(body), body].concat()
}

fn refused(cap: &Capture, path: &Path, bytes: &[u8], reason: &str) -> R<()> {
    ok(fs::write(path, bytes))?;
    let error = Book::open_file(cap, path.to_owned()).err();
    assert_eq!(error.as_deref(), Some(reason));
    assert!(ok(fs::read(path))? == bytes, "{reason}");
    Ok(())
}

#[test]
fn cl11_sealed_legacy_opens_and_a_bad_seal_or_wrapper_leaves_the_file() -> R<()> {
    let (cap, dir) = (capture()?, Trial::new()?);
    let path = dir.path();
    let valid = sealed(OLD_MAGIC, LEGACY);
    ok(fs::write(&path, &valid))?;
    let (book, _editor) = Book::open_file(&cap, path.clone())?;
    assert!(!book.disk.journal && !book.disk.recovering && book.work.doc.pages.len() >= 8);
    assert!(book.disk.path.as_deref() == Some(path.as_path()));
    assert!(book.disk.hash == fingerprint(LEGACY));
    drop(book);
    assert!(ok(fs::read(&path))? == valid);
    for at in [OLD_MAGIC.len(), valid.len() - 1] {
        let mut damaged = valid.clone();
        damaged[at] ^= 1;
        refused(
            &cap,
            &path,
            &damaged,
            "Damaged publication. Try the backup.",
        )?;
    }
    refused(
        &cap,
        &path,
        &sealed(MAGIC, LEGACY),
        "Mismatched file version",
    )
}

#[test]
fn cl11_resealed_issue_must_carry_the_supported_version_and_shape() -> R<()> {
    let (cap, dir) = (capture()?, Trial::new()?);
    let path = dir.path();
    let parse = || -> R<Issue> { ok(serde_json::from_slice(LEGACY)) };
    let reseal =
        |doc: &Issue| -> R<Vec<u8>> { Ok(sealed(OLD_MAGIC, &ok(serde_json::to_vec(doc))?)) };
    let control = parse()?;
    assert!(control.version == crate::paper::VERSION && control.pages.len() >= 8);
    ok(fs::write(&path, reseal(&control)?))?;
    let (book, _editor) = Book::open_file(&cap, path.clone())?;
    assert!(book.work.doc.version == crate::paper::VERSION && !book.work.doc.stories.is_empty());
    drop(book);
    let (mut newer, mut older, mut short, mut silent) = (parse()?, parse()?, parse()?, parse()?);
    newer.version += 1;
    older.version -= 1;
    short.pages.truncate(7);
    silent.stories.clear();
    for doc in [newer, older, short, silent] {
        refused(&cap, &path, &reseal(&doc)?, "Invalid magazine")?;
    }
    Ok(())
}

#[test]
fn cl11_opaque_record_crosses_open_copy_and_reopen_but_a_gap_is_refused() -> R<()> {
    let (cap, dir) = (capture()?, Trial::new()?);
    let path = dir.path();
    let (copy, gap) = (
        path.with_extension("copy.v11"),
        path.with_extension("gap.v11"),
    );
    let payload = [0xff, 0x00, 0xfe, 0x80, 0xc3, 0x28];
    seed(&cap, &path, KEY, &payload)?;
    let before = ok(fs::read(&path))?;
    let (mut book, editor) = Book::open_file(&cap, path.clone())?;
    assert!(book.disk.journal && book.work.optional[KEY] == payload);
    book.write(&editor, &copy)?;
    drop(book);
    assert!(ok(fs::read(&path))? == before);
    let saved = ok(fs::read(&copy))?;
    let (doc, mut parts) = ok(magazine::read(&saved))?;
    assert!(parts[KEY] == payload);
    let (reopened, _editor) = Book::open_file(&cap, copy.clone())?;
    assert!(reopened.disk.journal && reopened.work.optional[KEY] == payload);
    drop(reopened);
    assert!(ok(fs::read(&copy))? == saved);
    // The stack reader stops at the first missing index, so inline/2 is never decoded.
    assert!(!parts.contains_key("inline/1"));
    parts.insert("inline/2".into(), b"{}".to_vec());
    let rebuilt = ok(magazine::base(&doc, &parts))?;
    assert!(ok(magazine::read(&rebuilt))?.1[KEY] == payload);
    refused(&cap, &gap, &rebuilt, "Unknown publication records")
}
