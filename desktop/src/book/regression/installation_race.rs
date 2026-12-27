//! F03. Two independently prepared editions reach the last installation step together.
use super::*;
use std::time::{Duration, Instant};

const CHILD: &str = "VERITY_TEST_INSTALL_RACE";
const CASE: &str = "book::regression::installation_race::two_editors";

fn await_marker(path: &Path) {
    let start = Instant::now();
    while !path.exists() {
        assert!(
            start.elapsed() < Duration::from_secs(45),
            "missing {path:?}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn contender(dir: &Path, id: u8) -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    shortcut(&mut a, "a")?;
    type_in(&mut a, if id == 1 { "North" } else { "South" })?;
    let b = a.book.as_mut().unwrap();
    b.publish(&a.editor)?;
    let initial = b.disk.hash;
    let target = dir.join("issue.v11");
    let ready = dir.join(format!("ready-{id}"));
    let start = dir.join("start");
    recovery::at_install(move |_| {
        fs::File::create_new(ready).unwrap();
        await_marker(&start);
    });
    let result = b.write(&a.editor, &target);
    if result.is_ok() {
        assert!(
            !b.changes.dirty && !b.changes.history_dirty && b.disk.path.as_ref() == Some(&target)
        );
        assert_eq!(b.disk.hash, fingerprint(&ok(fs::read(&target))?));
    } else {
        assert!(
            b.changes.dirty
                && b.changes.history_dirty
                && b.disk.path.is_none()
                && b.disk.hash == initial
        );
        b.write(&a.editor, &dir.join("second.v11"))?;
    }
    let saved = b.disk.path.as_ref().unwrap();
    let snapshot = ok(magazine::read(&ok(fs::read(saved))?))?;
    assert!(snapshot.0 == b.work.live.document && snapshot.1 == b.magazine_parts(&a.editor)?);
    ok(fs::File::create_new(dir.join(if result.is_ok() {
        "won"
    } else {
        "refused"
    })))?;
    Ok(())
}

#[test]
fn two_editors() -> R<()> {
    if let Ok(token) = std::env::var(CHILD) {
        let (id, name) = token.split_once('-').unwrap();
        assert!(name.chars().all(|c| c.is_ascii_hexdigit()));
        let dir = std::env::temp_dir().join(format!("verity-race-{name}"));
        return contender(&dir, ok(id.parse())?);
    }
    let name = uid();
    let dir = std::env::temp_dir().join(format!("verity-race-{name}"));
    ok(fs::create_dir(&dir))?;
    let mut children = Vec::new();
    for id in 1..=2 {
        children.push(ok(std::process::Command::new(
            ok(std::env::current_exe())?,
        )
        .args(["--exact", CASE])
        .env(CHILD, format!("{id}-{name}"))
        .spawn())?);
    }
    for id in 1..=2 {
        await_marker(&dir.join(format!("ready-{id}")));
    }
    assert!(!dir.join("issue.v11").exists());
    ok(fs::File::create_new(dir.join("start")))?;
    let statuses: Vec<_> = children.iter_mut().map(|c| c.wait().unwrap()).collect();
    assert!(statuses.iter().all(std::process::ExitStatus::success));
    let mut texts = Vec::new();
    for file in ["issue.v11", "second.v11"] {
        let cap = capture()?;
        let (book, _) = Book::load(&cap, Some(dir.join(file)))?;
        let story = book
            .work
            .doc
            .stories
            .iter()
            .find(|s| s.frames.len() == 2)
            .unwrap();
        texts.push(story.paragraphs[0].text.clone());
    }
    texts.sort();
    assert_eq!(texts, ["North", "South"]);
    for file in [
        "issue.v11",
        "second.v11",
        "won",
        "refused",
        "ready-1",
        "ready-2",
        "start",
    ] {
        ok(fs::remove_file(dir.join(file)))?;
    }
    ok(fs::remove_dir(dir))
}
