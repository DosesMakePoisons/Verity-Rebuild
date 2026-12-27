//! CL10. A headless launch names the file it was asked for, and only `--tideline` yields the sample.
use super::*;
use std::ffi::OsString;

fn quiet<'a>(cap: &'a Capture, args: &[OsString]) -> R<Option<App<'a>>> {
    dialogs::without_prompts(|| crate::launch::start(cap, args))
}

fn refusal(cap: &Capture, args: &[OsString]) -> R<String> {
    let opened = quiet(cap, args).err();
    opened.ok_or_else(|| "Launch opened a substitute".into())
}

fn smoke<'a>(cap: &'a Capture, request: OsString) -> R<App<'a>> {
    let app = quiet(cap, &["--studio-smoke".into(), request])?.ok_or("Missing smoke window")?;
    assert_eq!(app.smoke, Some(0));
    Ok(app)
}

#[test]
fn cl10_headless_check_names_the_typo_and_refuses_a_competing_sample() -> R<()> {
    let cap = capture()?;
    let dir = Trial::new()?;
    let folder = dir.path().parent().unwrap().to_path_buf();
    let valid = folder.join("Été issue.v11");
    let mut a = issue(&cap)?;
    a.book.as_mut().unwrap().write(&a.editor, &valid)?;
    drop(a);
    let listing = || -> R<Vec<OsString>> {
        let mut names = Vec::new();
        for entry in ok(fs::read_dir(&folder))? {
            names.push(ok(entry)?.file_name());
        }
        names.sort();
        Ok(names)
    };
    let (bytes, before) = (ok(fs::read(&valid))?, listing()?);
    let proof = folder.join("proof out");
    let check = OsString::from(format!("--check={}", proof.display()));
    let typo = folder.join("Été issue.v1l").into_os_string();
    let named = format!("Cannot open {}. ", Path::new(&typo).display());
    for args in [[check.clone(), typo.clone()], [typo.clone(), check.clone()]] {
        let message = refusal(&cap, &args)?;
        assert!(message.starts_with(&named), "{message}");
        assert!(!message.contains("issue.v11"), "{message}");
    }
    let missing = folder.join("not there").join("Été.v11").into_os_string();
    let sample = OsString::from("--tideline");
    for args in [
        [sample.clone(), missing.clone(), check.clone()],
        [check.clone(), missing.clone(), sample.clone()],
    ] {
        let message = refusal(&cap, &args)?;
        assert_eq!(message, "Conflicting --new, --tideline or file request");
    }
    assert!(!proof.exists());
    assert_eq!(listing()?, before);
    assert_eq!(ok(fs::read(&valid))?, bytes);
    Ok(())
}

#[test]
fn cl10_studio_smoke_keeps_a_lookalike_file_apart_from_the_sample() -> R<()> {
    let cap = capture()?;
    let dir = Trial::new()?;
    let saved = dir.path().with_file_name("Tideline.v11");
    {
        let (mut book, editor) = Book::fresh(&cap)?;
        book.write(&editor, &saved)?;
    }
    for (request, name, file) in [
        (
            saved.clone().into_os_string(),
            "Tideline.v11   |",
            Some(&saved),
        ),
        (OsString::from("--new"), "Untitled", None),
    ] {
        let mut a = smoke(&cap, request)?;
        let b = a.book.as_ref().unwrap();
        assert!(b.title().starts_with(name), "{}", b.title());
        assert!(!b.title().starts_with("Tideline   |"), "{}", b.title());
        assert_eq!(b.disk.path.as_ref(), file);
        assert!(b.outline().is_empty());
        let plain = |t: &Text| !article(t) && tideline::link(&t.id).is_none();
        assert!(b.work.doc.stories.iter().all(plain));
        a.pointer = Some(a.view.screen(184, 440));
        assert!(!a.edit_link()?);
    }
    let mut a = smoke(&cap, "--tideline".into())?;
    let b = a.book.as_ref().unwrap();
    assert!(b.title().starts_with("Tideline   |"), "{}", b.title());
    assert!(b.disk.path.is_none() && b.work.doc.stories.iter().any(article));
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
