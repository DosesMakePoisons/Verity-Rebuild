use super::*;

#[test]
fn warm_artwork_saves_append_and_reopen() -> R<()> {
    warm_artwork_saves()?;
    Ok(())
}

#[test]
#[ignore = "time warm artwork saves against wall-clock limits"]
fn warm_artwork_save_latency() -> R<()> {
    let samples = warm_artwork_saves()?;
    println!("artwork save microseconds {samples:?}");
    // Smoke limits written for a debug build. The gates skip this test; run it with --ignored.
    assert!(samples[18] < 250_000, "p95 exceeded 250 ms");
    assert!(samples[19] < 1_000_000, "one save exceeded one second");
    Ok(())
}

#[test]
fn missing_fragment_floor_never_reissues_spent_identity() -> R<()> {
    let cap = capture()?;
    let mut app = issue(&cap)?;
    app.editor.place_test_caret(0, 5)?;
    key(&mut app, N::Enter)?;
    let spent = current(&mut app)?.paragraphs[1].serial;
    app.tool(Tool::Undo)?;
    app.tool(Tool::Set(Format::First(17)))?;
    let b = app.book.as_mut().unwrap();
    let path = std::env::temp_dir().join(format!("{}.v11", uid()));
    b.write(&app.editor, &path)?;
    let (doc, mut parts) = ok(magazine::read(&ok(fs::read(&path))?))?;
    let keys = parts
        .keys()
        .filter_map(|k| k.strip_prefix("step/")?.split('/').next())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(keys.len(), 1);
    let base = keys.first().unwrap().to_string();
    let floor = parts.remove(&format!("floor/{base}")).unwrap();
    assert!(u64::from_be_bytes(floor.try_into().unwrap()) > spent);
    let altered = path.with_extension("missing.v11");
    let bytes = ok(magazine::base(&doc, &parts))?;
    ok(fs::write(&altered, &bytes))?;
    let error = Book::load(&cap, Some(altered.clone()))
        .err()
        .ok_or("missing floor accepted")?;
    assert!(error.contains("Missing fragment floor"));
    assert_eq!(ok(fs::read(&altered))?, bytes);
    assert!(!altered.with_extension("v11.bak").exists());
    parts.insert(format!("floor/{base}"), 0_u64.to_be_bytes().to_vec());
    let zero = ok(magazine::base(&doc, &parts))?;
    ok(fs::write(&altered, &zero))?;
    assert!(Book::load(&cap, Some(altered.clone())).is_err());
    assert_eq!(ok(fs::read(&altered))?, zero);
    drop(app);
    ok(fs::remove_file(altered))?;
    ok(fs::remove_file(path))
}

/// Makes 20 warm saves of the first page's paper colour and checks that each appends exactly
/// its new bytes, that the backup stays one generation behind and that the file reopens to the
/// last colour. Returns each save's microseconds, sorted. Used by
/// `warm_artwork_saves_append_and_reopen` and `warm_artwork_save_latency`.
fn warm_artwork_saves() -> R<Vec<u128>> {
    let cap = capture()?;
    let (mut book, editor) = Book::load(&cap, None)?;
    let folder = std::env::temp_dir().join(format!("verity-warm-saves-{}", uid()));
    ok(fs::create_dir(&folder))?;
    let file = folder.join("issue.v11");
    let backup = folder.join("issue.v11.bak");
    book.write(&editor, &file)?;
    book.work.doc.pages[0].paper = 0x113355;
    book.write(&editor, &file)?;
    let mut samples = Vec::new();
    for n in 1..=20 {
        let previous = ok(fs::metadata(&file))?.len();
        book.work.doc.pages[0].paper = 0x113355 + n;
        let start = std::time::Instant::now();
        book.write(&editor, &file)?;
        samples.push(start.elapsed().as_micros());
        assert!(book.disk.last_bytes > 0);
        assert_eq!(ok(fs::metadata(&backup))?.len(), previous);
        assert_eq!(
            ok(fs::metadata(&file))?.len(),
            previous + book.disk.last_bytes as u64
        );
    }
    let current = ok(fs::read(&file))?;
    assert_eq!(book.disk.hash, fingerprint(&current));
    assert!(current.starts_with(&ok(fs::read(&backup))?));
    drop(book);
    let (after, _) = Book::load(&cap, Some(file.clone()))?;
    assert_eq!(after.work.doc.pages[0].paper, 0x113355 + 20);
    drop(after);
    ok(fs::remove_file(file))?;
    ok(fs::remove_file(backup))?;
    ok(fs::remove_dir(folder))?;
    samples.sort_unstable();
    Ok(samples)
}
