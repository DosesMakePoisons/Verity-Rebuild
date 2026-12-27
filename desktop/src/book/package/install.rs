//! Offline inspection and explicit installation of the reviewed data file.
use super::*;

pub(super) fn digest(bytes: &[u8]) -> String {
    fingerprint(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn check_fresh_install(folder: &Path) -> R<()> {
    // A fresh base would activate unreviewed leftovers or conflict with them.
    for entry in ok(fs::read_dir(folder))? {
        if release_version(&ok(entry)?.file_name()).is_some() {
            return Err(
                "Missing duotone.vpkg. Move existing Duotone upgrades aside before reinstalling."
                    .into(),
            );
        }
    }
    Ok(())
}

pub(super) fn install(folder: &Path, data: &[u8], token: &str) -> R<()> {
    if token != digest(data) {
        return Err("Package differs from the inspected file".into());
    }
    ok(fs::create_dir_all(folder))?;
    let destination = if ok(folder.join(FILE).try_exists())? {
        let installed = discover(folder)?;
        let new: Manifest = ok(serde_json::from_slice(data))?;
        if new.version <= installed.version {
            return Err("Choose a newer package version".into());
        }
        folder.join(format!("duotone-v{}.vpkg", new.version))
    } else {
        check_fresh_install(folder)?;
        folder.join(FILE)
    };
    let temporary = folder.join(format!("{}.tmp", uid()));
    let mut output = ok(fs::File::create_new(&temporary))?;
    let result = (|| {
        ok(output.write_all(data))?;
        ok(output.sync_all())?;
        drop(output);
        // Publish without replacing an existing installation, even if another installer won.
        ok(fs::hard_link(&temporary, destination))
    })();
    let cleanup = fs::remove_file(&temporary);
    result?;
    ok(cleanup)
}

fn example(folder: &Path) -> R<()> {
    let m = discover(&ok(std::env::current_exe())?.with_file_name("packages"))?;
    let cap = crate::capture()?;
    let (mut book, mut editor) = Book::tideline(&cap)?;
    let page = usize::from(m.example.page) - 1;
    let object = usize::from(m.example.object) - 1;
    book.work
        .doc
        .pages
        .get(page)
        .and_then(|p| p.objects.get(object))
        .filter(|o| o.picture())
        .ok_or("Missing example picture")?;
    book.go(&mut editor, page)?;
    book.select_art(Some(object));
    book.apply_duotone(&editor, &m, m.example.strength)?;
    ok(fs::create_dir(folder))?;
    book.write(&editor, &folder.join("example.verity"))
}
fn execute(args: &[std::ffi::OsString]) -> R<()> {
    let [action, file, rest @ ..] = args else {
        return Err("Expected package file".into());
    };
    if action == "--package-example" && rest.is_empty() {
        return example(Path::new(file));
    }
    let (manifest, data) = load(Path::new(file))?;
    match (action.to_str(), rest) {
        (Some("--inspect-package"), []) => {
            println!("{}", ok(serde_json::to_string_pretty(&manifest))?);
            println!("sha256 {}", digest(&data));
        }
        (Some("--install-package"), [token]) => {
            let dir = ok(std::env::current_exe())?.with_file_name("packages");
            install(&dir, &data, token.to_str().ok_or("Invalid token")?)?;
        }
        _ => return Err("Use --inspect-package FILE or --install-package FILE SHA256".into()),
    }
    Ok(())
}
pub(crate) fn package_command() -> Option<R<()>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    matches!(
        args.first()?.to_str(),
        Some("--inspect-package" | "--install-package" | "--package-example")
    )
    .then(|| execute(&args))
}

#[test]
fn reviewed_bytes_only() -> R<()> {
    let root = std::env::temp_dir().join(format!("duotone-install-{}", uid()));
    let data = include_bytes!("../../../packages/duotone.vpkg");
    assert!(install(&root, data, "changed").is_err());
    assert!(!root.exists());
    install(&root, data, &digest(data))?;
    assert_eq!(discover(&root)?.version, 1);
    assert!(install(&root, data, &digest(data)).is_err());
    assert_eq!(ok(fs::read(root.join(FILE)))?, data);
    for invalid in [
        vec![b' '; 8193],
        b"{}".to_vec(),
        std::str::from_utf8(data)
            .unwrap()
            .replace("rgba8-duotone-1", "unsupported")
            .into_bytes(),
    ] {
        ok(fs::write(root.join(FILE), invalid))?;
        assert!(discover(&root).is_err());
    }
    ok(fs::remove_file(root.join(FILE)))?;
    ok(fs::remove_dir(root))
}
