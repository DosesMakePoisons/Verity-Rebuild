//! Recovery and sealed named values.
//! Used by: Door exchange cases.
use super::{BASE, EDIT, Parts, fs, io, magazine, preview, read, seal};
use verity_door::{
    extensions::{FEATURE, present},
    measure::{Change as Length, PREFIX, proposal, review, view},
};
#[test]
fn exchange_preserves_recovery_generations() -> io::Result<()> {
    let path =
        std::env::temp_dir().join(format!("exchange-{}-{}.v11", std::process::id(), stamp()?));
    let backup = path.with_extension("v11.bak");
    let edit = Length {
        name: "span",
        value: "120",
        actor: "Tool",
    };
    fs::File::create_new(&path)?;
    fs::write(&path, BASE)?;
    let display = review(&path, edit, None)?;
    let token = display
        .trim_end()
        .rsplit_once('\t')
        .ok_or_else(|| io::Error::other("token"))?
        .1;
    let expected = seal(BASE);
    let foreign = magazine::base(&magazine::read(BASE)?.0, &Parts::new())?;
    for bytes in [foreign.as_slice(), magazine::MAGIC, b""] {
        let pending = preview(&path, &expected, EDIT)?;
        fs::File::create_new(&backup)?;
        fs::write(&backup, bytes)?;
        assert!(pending.accept().is_err());
        assert!(review(&path, edit, Some(token)).is_err());
        assert_eq!(fs::read(&path)?, BASE);
        assert_eq!(fs::read(&backup)?, bytes);
        fs::remove_file(&backup)?;
    }
    preview(&path, &expected, EDIT)?.accept()?;
    let first = fs::read(&path)?;
    assert!(review(&path, edit, Some(token)).is_err());
    assert_eq!(fs::read(&path)?, first);
    assert_eq!(fs::read(&backup)?, BASE);
    let display = review(&path, edit, None)?;
    let fresh = display
        .trim_end()
        .rsplit_once('\t')
        .ok_or_else(|| io::Error::other("token"))?
        .1;
    review(&path, edit, Some(fresh))?;
    assert_eq!(fs::read(&backup)?, first);
    fs::remove_file(backup)?;
    fs::remove_file(path)
}

fn stamp() -> io::Result<u128> {
    Ok(std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos())
}

#[test]
fn backup_names_are_read_only() -> io::Result<()> {
    let path = std::env::temp_dir().join(format!(
        "exchange-{}-{}.v11.BAK",
        std::process::id(),
        stamp()?
    ));
    fs::File::create_new(&path)?;
    fs::write(&path, BASE)?;
    let edit = Length {
        name: "span",
        value: "120",
        actor: "Tool",
    };
    assert!(preview(&path, &seal(BASE), EDIT).is_err());
    assert!(review(&path, edit, None).is_err());
    assert_eq!(read(&fs::read(&path)?, 5)?, "Harbour");
    fs::remove_file(path)
}

#[test]
fn outside_measurement_preserves_the_package() -> io::Result<()> {
    let path = std::env::temp_dir().join(format!(
        "length-view-{}-{}.bin",
        std::process::id(),
        stamp()?
    ));
    let (doc, mut parts) = magazine::read(BASE)?;
    assert!(!present(&parts)?);
    assert!(view(BASE, "span").is_err());
    parts.insert(format!("{PREFIX}span"), b"2400".to_vec());
    native_parts(&mut parts);
    parts.insert("optional/package/settings".into(), vec![0, 255, 2]);
    parts.insert(FEATURE.into(), vec![2]);
    let unsupported = magazine::base(&doc, &parts)?;
    assert!(view(&unsupported, "span").is_err());
    fs::File::create_new(&path)?;
    fs::write(&path, unsupported)?;
    let change = Length {
        name: "span",
        value: "2750",
        actor: "Lab",
    };
    assert!(review(&path, change, None).is_err());
    parts.insert(FEATURE.into(), vec![1]);
    assert!(present(&parts)?);
    let base = magazine::base(&doc, &parts)?;
    fs::write(&path, &base)?;
    let body = sealed_view(&base)?;
    let input = body.replace("\t2400\n", "\t2750\n");
    let show = |input: &str| proposal(&path, input, "Lab", None);
    assert!(show(&body).is_err());
    assert!(show(&input.replace("2400000", "2750000")).is_err());
    assert!(show(&input.replace("mm.span", "mm.other")).is_err());
    let report = show(&input)?;
    let token = report
        .trim_end()
        .strip_prefix("actor\tLab\nmm.span\t2400\t2750\nconfirm\t")
        .ok_or_else(|| io::Error::other("preview"))?;
    assert!(review(&path, change, Some(token)).is_err());
    assert!(proposal(&path, &input, "Lab", Some("wrong")).is_err());
    assert_eq!(
        proposal(&path, &input, "Lab", Some(token))?,
        "accepted\tmm.span\t2750\n"
    );
    let saved = fs::read(&path)?;
    assert!(
        view(&saved, "span")?
            .ends_with("writable\tmm.span\t2750\ncomputed\tmicrometres.span\t2750000\n")
    );
    assert!(show(&input.replace("2750", "2800")).is_err());
    assert!(proposal(&path, &input, "Lab", Some(token)).is_err());
    parts.insert(format!("{PREFIX}span"), b"2750".to_vec());
    parts.insert(
        format!("optional/exchange/mm-actor/span/{}", seal(&base)),
        b"Lab".to_vec(),
    );
    assert_eq!(magazine::read(&saved)?, (doc, parts));
    assert_eq!(fs::read(path.with_extension("bin.bak"))?, base);
    fs::remove_file(path.with_extension("bin.bak"))?;
    fs::remove_file(path)
}

fn sealed_view(base: &[u8]) -> io::Result<String> {
    let fields = "writable\tmm.span\t2400\ncomputed\tmicrometres.span\t2400000\n";
    let body = view(base, "span")?;
    assert_eq!(
        body,
        format!(
            "verity-mm-1\t{}\t{}\n{fields}",
            seal(base),
            seal(fields.as_bytes())
        )
    );
    Ok(body)
}

#[test]
fn outside_measurement_requires_supported_attachments() -> io::Result<()> {
    let path = std::env::temp_dir().join(format!(
        "extensions-{}-{}.bin",
        std::process::id(),
        stamp()?
    ));
    let (doc, mut parts) = magazine::read(BASE)?;
    parts.insert(format!("{PREFIX}span"), b"2400".to_vec());
    parts.insert(FEATURE.into(), vec![1]);
    let change = Length {
        name: "span",
        value: "2750",
        actor: "Lab",
    };
    fs::File::create_new(&path)?;
    for name in [
        "required/vendor",
        "required/",
        "optional/",
        "vendor/future",
        "page/0/unknown",
        "inline/00",
        "step/1/2/0",
    ] {
        let mut opaque = parts.clone();
        opaque.insert(name.into(), vec![1]);
        let blocked = magazine::base(&doc, &opaque)?;
        fs::write(&path, &blocked)?;
        assert!(view(&blocked, "span").is_err());
        assert!(review(&path, change, None).is_err());
        assert_eq!(fs::read(&path)?, blocked);
        assert!(!path.with_extension("bin.bak").try_exists()?);
    }
    fs::remove_file(path)
}

fn native_parts(parts: &mut Parts) {
    for key in [
        "page-slots",
        "page/0",
        "linked-selection",
        "asset/sub/key",
        "inline/0",
        "floor/1",
        "step/1/0/0",
        "art/1/0",
        "detached/3",
        "detached-owner/3",
    ] {
        parts.insert(key.into(), vec![42]);
    }
}

#[cfg(any(unix, windows))]
#[test]
fn confirmation_rechecks_the_recovery_name_even_if_the_seal_matches() -> io::Result<()> {
    let folder = std::env::temp_dir().join(format!("caption-{}-{}", std::process::id(), stamp()?));
    fs::create_dir(&folder)?;
    let path = folder.join("draft.verity");
    let retained = folder.join("retained.verity.bak");
    fs::write(&path, BASE)?;
    let pending = preview(&path, &seal(BASE), EDIT)?;
    fs::rename(&path, &retained)?;
    #[cfg(unix)]
    std::os::unix::fs::symlink(&retained, &path)?;
    #[cfg(windows)]
    if let Err(error) = std::os::windows::fs::symlink_file(&retained, &path) {
        // Windows can withhold the privilege to make a symbolic link.
        fs::remove_file(retained)?;
        fs::remove_dir(folder)?;
        return if error.raw_os_error() == Some(1314) {
            Ok(())
        } else {
            Err(error)
        };
    }
    let result = pending.accept();
    assert!(result.is_err());
    assert_eq!(fs::read(&retained)?, BASE);
    assert!(!folder.join("draft.verity.bak").try_exists()?);
    fs::remove_file(path)?;
    fs::remove_file(retained)?;
    fs::remove_dir(folder)
}
