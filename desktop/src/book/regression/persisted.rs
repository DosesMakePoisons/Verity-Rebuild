//! Desktop restart proof. Every restart uses a separate OS process.
use super::*;
const KEY: &str = "optional/example.invalid/durable";
#[test]
fn persisted_desktop_history() -> R<()> {
    let Some(directory) = std::env::var_os("DURABLE10_CHILD") else {
        let root = std::env::temp_dir().join(uid());
        ok(fs::create_dir(&root))?;
        println!("Evidence {}", root.display());
        for step in 0..=23 {
            let status = ok(std::process::Command::new(ok(std::env::current_exe())?)
                .args([
                    "--exact",
                    "book::regression::persisted::persisted_desktop_history",
                    "--nocapture",
                ])
                .env("DURABLE10_CHILD", &root)
                .env("DURABLE10_STEP", step.to_string())
                .status())?;
            assert!(status.success(), "step {step}");
            assert!(root.join(format!("done{step}")).exists());
        }
        return Ok(());
    };
    let dir = PathBuf::from(directory);
    let path = dir.join("book.v11");
    let step = ok(ok(std::env::var("DURABLE10_STEP"))?.parse::<usize>())?;
    let cap = capture()?;
    let mut app = issue(&cap)?;
    let active = app.book.as_ref().unwrap().active;
    let payload = (0..=255).cycle().take(98319).collect::<Vec<u8>>();
    let before = if step == 0 {
        app.book
            .as_mut()
            .unwrap()
            .work
            .optional
            .insert(KEY.into(), payload.clone());
        vec![]
    } else {
        let (mut b, mut e) = Book::load(&cap, Some(path.clone()))?;
        b.focus(&mut e, 2, active)?;
        app.book = Some(b);
        app.editor = e;
        ok(fs::read(&path))?
    };
    let states = [
        "start",
        "typed",
        "formatted",
        "typed",
        "start",
        "typed",
        "formatted",
        "typed",
        "branch",
        "single",
        "double",
        "single",
        "branch",
        "single",
        "double",
        "single",
        "double",
        "split",
        "double",
        "split",
        "joined",
        "split",
        "joined",
    ];
    let check = |app: &mut App, name: &str| -> R<()> {
        let file = dir.join(format!("{name}.json"));
        let actual = bytes(app)?;
        if file.exists() {
            assert!(
                actual == ok(fs::read(file))?,
                "snapshot mismatch {name} at step {step}"
            );
        } else {
            ok(fs::write(file, actual))?;
        }
        Ok(())
    };
    if step > 0 {
        check(&mut app, states[step - 1])?;
    }
    if step == 23 {
        assert_eq!(current(&mut app)?.paragraphs[0].text, "AB");
        assert_eq!(ok(fs::read(&path))?, before);
        return ok(fs::write(dir.join("done23"), b"ok"));
    }
    match step {
        0 => {}
        1 => {
            shortcut(&mut app, "a")?;
            type_in(&mut app, "Écho noir")?;
            assert_eq!(current(&mut app)?.paragraphs[0].text, "Écho noir");
        }
        2 => {
            shortcut(&mut app, "a")?;
            app.editor.format(Format::First(48))?;
        }
        3 | 4 | 7 => app.tool(Tool::Undo)?,
        5 | 6 => app.tool(Tool::Redo)?,
        8 => {
            shortcut(&mut app, "a")?;
            type_in(&mut app, "Branch")?;
            app.tool(Tool::Redo)?;
            assert_eq!(current(&mut app)?.paragraphs[0].text, "Branch");
        }
        9 => {
            shortcut(&mut app, "a")?;
            type_in(&mut app, "A")?;
            assert_eq!(current(&mut app)?.paragraphs[0].text, "A");
        }
        10 => {
            app.editor.place_test_caret(0, 1)?;
            type_in(&mut app, "B")?;
            assert_eq!(current(&mut app)?.paragraphs[0].text, "AB");
        }
        11 | 12 | 15 => app.tool(Tool::Undo)?,
        13 | 14 | 16 | 19 | 22 => app.tool(Tool::Redo)?,
        18 | 21 => app.tool(Tool::Undo)?,
        17 => {
            app.editor.place_test_caret(0, 1)?;
            key(&mut app, N::Enter)?;
            let text = current(&mut app)?;
            assert_eq!(text.paragraphs.len(), 2);
            assert_eq!(text.paragraphs[0].text, "A");
            assert_eq!(text.paragraphs[1].text, "B");
            assert_ne!(text.paragraphs[0].serial, text.paragraphs[1].serial);
        }
        20 => {
            app.editor.place_test_caret(1, 0)?;
            key(&mut app, N::Backspace)?;
            let text = current(&mut app)?;
            assert_eq!(text.paragraphs.len(), 1);
            assert_eq!(text.paragraphs[0].text, "AB");
        }
        _ => unreachable!(),
    }
    check(&mut app, states[step])?;
    if step == 2 {
        assert_ne!(
            ok(fs::read(dir.join("typed.json")))?,
            ok(fs::read(dir.join("formatted.json")))?
        );
    }
    let b = app.book.as_mut().unwrap();
    b.write(&app.editor, &path)?;
    let raw = ok(fs::read(&path))?;
    let (doc, parts) = ok(magazine::read(&raw))?;
    assert_eq!(doc, b.work.live.document);
    assert!(parts[KEY] == payload);
    if step > 0 {
        assert!(raw.starts_with(&before) && raw.len() > before.len());
        assert!(ok(fs::read(path.with_extension("v11.bak")))? == before);
    }
    println!(
        "pid={} step={step} state={} added={} steps={}",
        std::process::id(),
        states[step],
        raw.len() - before.len(),
        parts.keys().filter(|s| s.starts_with("step/")).count()
    );
    ok(fs::write(dir.join(format!("done{step}")), b"ok"))
}
