use super::*;
mod cl19;
use assets::{Action, Caption};

const SAMPLE: &str = include_str!("../../../packages/duotone.vpkg");

fn reopen<'a>(app: &mut App<'a>, cap: &'a Capture, path: &Path) -> R<()> {
    let (book, editor) = Book::load(cap, Some(path.to_owned()))?;
    app.book = Some(book);
    app.editor = editor;
    app.asset_action(Action::Jump(2, 1))
}

#[test]
fn package_return_x14_native_copy_and_upgrade() -> R<()> {
    let exe = ok(std::env::current_exe())?;
    if exe.file_name().unwrap() == "DuotoneTrial.exe" {
        let bin = exe.parent().unwrap();
        let root = bin.parent().unwrap();
        let packages = bin.join("packages");
        if bin.ends_with("A") {
            return author(root, &packages);
        }
        assert!(bin.ends_with("B"));
        assert!(discover(&packages).is_err());
        let version = ok(ok(std::env::var("TRIAL_PASS"))?.parse::<u32>())?;
        return recipient(root, version);
    }
    let root = std::env::temp_dir().join(format!("duotone-{}", uid()));
    let installed = root.join("A/packages");
    let plain = root.join("B/packages");
    ok(fs::create_dir_all(&installed))?;
    ok(fs::create_dir_all(&plain))?;
    install::install(
        &installed,
        SAMPLE.as_bytes(),
        &install::digest(SAMPLE.as_bytes()),
    )?;
    for side in ["A", "B"] {
        let bin = root.join(side);
        ok(fs::copy(&exe, bin.join("DuotoneTrial.exe")))?;
        ok(fs::copy(
            "../crates/door/tests/fixtures/shared.bin",
            bin.join("shared.bin"),
        ))?;
    }
    let result = run_install(&root, "A", 0);
    ok(fs::remove_dir_all(root))?;
    result
}

fn run_install(root: &Path, side: &str, version: u32) -> R<()> {
    let status = ok(
        std::process::Command::new(root.join(side).join("DuotoneTrial.exe"))
            .args([
                "--exact",
                "book::package::tests::package_return_x14_native_copy_and_upgrade",
                "--nocapture",
            ])
            .env("TRIAL_PASS", version.to_string())
            .status(),
    )?;
    if !status.success() {
        return Err(format!("Installation {side} failed"));
    }
    Ok(())
}

fn recipient(root: &Path, version: u32) -> R<()> {
    let cap = capture()?;
    let mut app = regression::issue(&cap)?;
    let outgoing = root.join(format!("out{version}.v11"));
    let incoming = root.join(format!("in{version}.v11"));
    reopen(&mut app, &cap, &outgoing)?;
    let book = app.book.as_mut().unwrap();
    let sent = book.work.doc.pages[2].objects[1].clone();
    book.work.doc.pages[2].objects[1].rect[0] += 2;
    book.publish(&app.editor)?;
    app.asset_action(Action::Caption(if version == 1 {
        Caption::Title
    } else {
        Caption::File
    }))?;
    app.asset_action(Action::Reuse(2, 1))?;
    let book = app.book.as_mut().unwrap();

    // Place each retained rendition in the existing illustration band.
    let width = if version == 1 { 268 } else { 174 };
    let left = sent.rect[0] + 2;
    for (n, o) in book.work.doc.pages[2]
        .objects
        .iter_mut()
        .skip(1)
        .enumerate()
    {
        o.rect = [left + n as i64 * (width + 12), 231, width, 248];
        o.fit = false;
        assert!(o.rect[0] + width <= 596);
        if n > 0 {
            o.photo.caption = Caption::Off;
        }
    }
    book.publish(&app.editor)?;
    let copy = book.work.doc.pages[2].objects.last().unwrap().clone();
    assert_ne!(copy.id, sent.id);
    assert_eq!(copy.extensions, sent.extensions);
    let folder = book.export_pages(&app.editor, root)?;
    assert!(folder.join("page-03.png").is_file());
    if let Some(path) = std::env::var_os("VERITY_TRIAL_PROOFS") {
        let target = PathBuf::from(path).join(format!("pass-{version}"));
        ok(fs::create_dir(&target))?;
        for entry in ok(fs::read_dir(folder))? {
            let entry = ok(entry)?;
            ok(fs::copy(entry.path(), target.join(entry.file_name())))?;
        }
        ok(fs::copy(&outgoing, target.join("sample.verity")))?;
    }
    book.write(&app.editor, &incoming)?;
    if let Some(path) = std::env::var_os("VERITY_TRIAL_PROOFS") {
        ok(fs::copy(
            &incoming,
            PathBuf::from(path).join(format!("pass-{version}/returned.verity")),
        ))?;
    }
    Ok(())
}

fn author(root: &Path, installed: &Path) -> R<()> {
    let cap = capture()?;
    let mut app = regression::issue(&cap)?;
    let mut m = discover(installed)?;
    app.asset_action(Action::Jump(2, 1))?;
    let book = app.book.as_mut().unwrap();
    let original = book.work.doc.pages[2].objects[1].clone();
    book.apply_duotone(&app.editor, &m, 75)?;
    let source = original.asset.unwrap();
    let raw = book.work.doc.assets[&source].clone();
    for version in [1, 2] {
        let outgoing = root.join(format!("out{version}.v11"));
        let incoming = root.join(format!("in{version}.v11"));
        let book = app.book.as_mut().unwrap();
        let sent = book.work.doc.pages[2].objects[1].clone();
        assert_eq!(sent.id, original.id);
        assert_eq!(settings(&sent)?.unwrap().version, version);
        assert_ne!(book.work.doc.assets[sent.asset.as_ref().unwrap()], raw);
        book.write(&app.editor, &outgoing)?;
        let (_, parts) = ok(magazine::read(&ok(fs::read(&outgoing))?))?;
        assert_eq!(parts.get(FEATURE), Some(&vec![1]));
        run_install(root, "B", version)?;
        if version == 1 {
            m.version = 2;
            m.shadow = [115, 20, 8];
            let update = ok(serde_json::to_vec(&m))?;
            install::install(installed, &update, &install::digest(&update))?;
            assert_eq!(ok(fs::read(installed.join(FILE)))?, SAMPLE.as_bytes());
        }
        m = discover(installed)?;
        reopen(&mut app, &cap, &incoming)?;
        let book = app.book.as_mut().unwrap();
        let edited = book.work.doc.pages[2].objects[1].clone();
        assert_eq!(edited.rect[0], sent.rect[0] + 2);
        assert_eq!(edited.extensions, sent.extensions);
        assert_eq!(edited.asset, sent.asset);
        assert_eq!(
            edited.caption_text(book.info(&edited).unwrap()),
            "Lantern Point"
        );
        assert!(
            edited.photo.caption
                == if version == 1 {
                    Caption::Title
                } else {
                    Caption::File
                }
        );
        let copy = book.work.doc.pages[2].objects.last().unwrap().clone();
        assert_eq!(copy.extensions, sent.extensions);
        assert_ne!(copy.id, edited.id);
        book.apply_duotone(&app.editor, &m, 30 * version as u8)?;
        let changed = book.work.doc.pages[2].objects[1].clone();
        assert_eq!(changed.rect, edited.rect);
        assert!(changed.photo == edited.photo);
        assert_eq!(
            changed.caption_text(book.info(&changed).unwrap()),
            "Lantern Point"
        );
        assert_ne!(changed.asset, edited.asset);
        assert_eq!(settings(&changed)?.unwrap().source, source);
        assert_eq!(settings(&changed)?.unwrap().strength, 30 * version as u8);
        assert_eq!(book.work.doc.assets[&source], raw);
        assert!(book.work.doc.pages[2].objects.last() == Some(&copy));
        book.write(&app.editor, &incoming)?;
        reopen(&mut app, &cap, &incoming)?;
        let book = app.book.as_mut().unwrap();
        assert!(book.work.doc.pages[2].objects[1] == changed);
        book.object_history(&mut app.editor, false)?;
        let edited = book.work.doc.pages[2].objects[1].clone();
        assert_eq!(edited.rect[0], sent.rect[0] + 2);
        assert_eq!(edited.extensions, sent.extensions);
        assert_eq!(edited.asset, sent.asset);
        assert_eq!(
            edited.caption_text(book.info(&edited).unwrap()),
            "Lantern Point"
        );
        assert!(
            edited.photo.caption
                == if version == 1 {
                    Caption::Title
                } else {
                    Caption::File
                }
        );
        let copy = book.work.doc.pages[2].objects.last().unwrap().clone();
        assert_eq!(copy.extensions, sent.extensions);
        assert_ne!(copy.id, edited.id);
        book.object_history(&mut app.editor, true)?;
        assert!(book.work.doc.pages[2].objects[1] == changed);
        book.select_art(Some(1));
    }
    let book = app.book.as_mut().unwrap();
    book.import(&ok(STANDARD.decode(raw))?)?;
    let manual = book.work.doc.pages[2].objects[1].clone();
    assert!(
        book.apply_duotone(&app.editor, &m, 10)
            .unwrap_err()
            .contains("by hand")
    );
    assert!(book.work.doc.pages[2].objects[1] == manual);
    drop(app);
    Ok(())
}

#[test]
fn package_return_o5_full_resolution_alpha_and_endpoints() -> R<()> {
    let m: Manifest = ok(serde_json::from_str(SAMPLE))?;
    let mut src = image::RgbaImage::new(3000, 1);
    src.put_pixel(0, 0, image::Rgba([255, 255, 255, 80]));
    let mut bytes = Cursor::new(Vec::new());
    ok(src.write_to(&mut bytes, image::ImageFormat::Png))?;
    let result = ok(image::load_from_memory(&render(bytes.get_ref(), &m, 100)?))?.to_rgba8();
    assert_eq!(result.width(), 3000);
    assert_eq!(result.get_pixel(0, 0).0, [255, 225, 169, 80]);
    assert_eq!(result.get_pixel(2999, 0).0, [10, 44, 68, 0]);
    Ok(())
}

#[test]
fn package_return_rejects_missing_or_non_picture_examples() -> R<()> {
    let path = std::env::temp_dir().join(format!("example-{}.vpkg", uid()));
    let mut m: Manifest = ok(serde_json::from_str(SAMPLE))?;
    for (page, object) in [(3, 1), (3, u16::MAX), (u16::MAX, 2)] {
        m.example.page = page;
        m.example.object = object;
        ok(fs::write(&path, ok(serde_json::to_vec(&m))?))?;
        let rejected = load(&path).is_err();
        ok(fs::remove_file(&path))?;
        assert!(rejected, "accepted {page}/{object}");
    }
    Ok(())
}

#[test]
fn package_return_preserves_caption_metadata() -> R<()> {
    let cap = capture()?;
    let mut app = regression::issue(&cap)?;
    let book = app.book.as_mut().unwrap();
    book.select_art(Some(1));
    let mut m: Manifest = ok(serde_json::from_str(SAMPLE))?;
    book.work.doc.pages[2].objects[1].photo = ok(serde_json::from_str(
        r#"{"name":"","title":"Breakwater","credit":"J. Lee","caption":"Title"}"#,
    ))?;
    for version in [1, 2] {
        m.version = version;
        book.apply_duotone(&app.editor, &m, 80)?;
        let mut picture = book.work.doc.pages[2].objects[1].clone();
        let info = book.info(&picture).unwrap();
        assert_eq!(picture.caption_text(info), "Breakwater   /   J. Lee");
        picture.photo.caption = Caption::File;
        assert_eq!(picture.caption_text(info), "Lantern Point");
    }
    Ok(())
}

#[test]
fn package_return_repeat_and_stale_release() -> R<()> {
    let cap = capture()?;
    let mut app = regression::issue(&cap)?;
    let mut m: Manifest = ok(serde_json::from_str(SAMPLE))?;
    m.version = 2;
    let book = app.book.as_mut().unwrap();
    book.select_art(Some(0));
    assert!(book.apply_duotone(&app.editor, &m, 75).is_err());
    book.select_art(Some(1));
    let original = book.work.doc.pages[2].objects[1].clone();
    book.apply_duotone(&app.editor, &m, 75)?;
    let saved = book.work.doc.pages[2].objects[1].clone();

    let before = book
        .work
        .doc
        .assets
        .values()
        .map(String::len)
        .sum::<usize>();
    let start = std::time::Instant::now();
    for _ in 0..5 {
        book.apply_duotone(&app.editor, &m, 75)?;
    }
    let added = book
        .work
        .doc
        .assets
        .values()
        .map(String::len)
        .sum::<usize>()
        - before;
    println!(
        "5 identical applies {:?}, {added} added base64 bytes",
        start.elapsed()
    );
    assert_eq!(added, 0);
    m.version = 1;
    assert!(book.apply_duotone(&app.editor, &m, 75).is_err());
    m.version = 2;
    m.shadow[0] += 1;
    assert!(book.apply_duotone(&app.editor, &m, 75).is_err());
    assert!(book.work.doc.pages[2].objects[1] == saved);
    book.object_history(&mut app.editor, false)?;
    assert!(book.work.doc.pages[2].objects[1] == original);
    assert!(book.work.extension_required);
    book.object_history(&mut app.editor, true)?;
    assert!(book.work.doc.pages[2].objects[1] == saved);
    m.shadow[0] -= 1;
    for (version, strength) in [(0, 75), (2, 101)] {
        let mut invalid = saved.clone();
        let mut state = settings(&invalid)?.unwrap();
        state.version = version;
        state.strength = strength;
        invalid
            .extensions
            .insert(ID.into(), ok(serde_json::to_string(&state))?);
        assert!(book.original(&invalid, &m, 75).is_err());
    }
    let mut changed = saved.clone();
    changed.asset = original.asset;
    assert!(book.original(&changed, &m, 75).is_err());
    m.version = 3;
    assert!(book.original(&saved, &m, 75)?.is_some());
    Ok(())
}

#[test]
fn package_return_unknown_settings_survive_legacy_import() -> R<()> {
    let cap = capture()?;
    let mut doc: Issue = ok(serde_json::from_slice(include_bytes!(
        "../../../tideline.json"
    )))?;
    let picture = &mut doc.pages[2].objects[1];
    picture
        .extensions
        .insert(ID.into(), r#"{"future": [1, 2]}"#.into());
    picture
        .extensions
        .insert("other".into(), "opaque\0β".into());
    let saved = picture.extensions.clone();
    let data = ok(serde_json::to_vec(&doc))?;
    let path = std::env::temp_dir().join(format!("legacy-{}.v11", uid()));
    ok(fs::write(
        &path,
        [OLD_MAGIC, &fingerprint(&data), &data].concat(),
    ))?;
    let (mut book, mut editor) = Book::load(&cap, Some(path.clone()))?;
    ok(fs::remove_file(&path))?;
    book.go(&mut editor, 2)?;
    book.select_art(Some(1));
    let m = ok(serde_json::from_str(SAMPLE))?;
    assert!(book.apply_duotone(&editor, &m, 75).is_err());
    book.work.doc.pages[2].objects[1].rect[0] += 1;
    let out = path.with_extension("verity");
    // The input was removed after opening. Conversion refuses, but the
    // publisher can rescue the complete live issue under a new name.
    assert!(book.write(&editor, &out).is_err());
    assert!(!out.exists());
    dialogs::replies([("rescue", "Yes"), ("save", out.to_str().unwrap())]);
    assert!(book.save(&editor, false)?);
    drop(book);
    let (_, parts) = ok(magazine::read(&ok(fs::read(&out))?))?;
    assert_eq!(parts.get(FEATURE), Some(&vec![1]));
    let (returned, _) = Book::load(&cap, Some(out.clone()))?;
    assert_eq!(returned.work.doc.pages[2].objects[1].extensions, saved);
    drop(returned);
    ok(fs::remove_file(out))
}

#[test]
fn package_return_missing_base_cannot_reactivate_old_upgrades() -> R<()> {
    let root = std::env::temp_dir().join(format!("duotone-reinstall-{}", uid()));
    let base = SAMPLE.as_bytes();
    let mut m: Manifest = ok(serde_json::from_slice(base))?;
    m.version = 2;
    let update = ok(serde_json::to_vec(&m))?;
    let put = |data: &[u8]| install::install(&root, data, &install::digest(data));
    put(base)?;
    put(&update)?;
    let upgrade = root.join("duotone-v2.vpkg");
    ok(fs::remove_file(root.join(FILE)))?;
    for candidate in [base, update.as_slice()] {
        assert!(put(candidate).unwrap_err().contains("Missing duotone.vpkg"));
        assert!(!root.join(FILE).exists());
        assert_eq!(ok(fs::read(&upgrade))?, update);
    }
    ok(fs::rename(&upgrade, root.join("saved.vpkg")))?;
    put(&update)?;
    assert_eq!(discover(&root)?.version, 2);
    ok(fs::remove_dir_all(root))
}
