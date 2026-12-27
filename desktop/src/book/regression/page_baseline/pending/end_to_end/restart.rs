//! Read the actual saved issue in another process, including its page history.
use super::*;
const PATH_KEY: &str = "VERITY_VERIFY06_ISSUE";
const NAME: &str = "book::regression::page_baseline::pending::end_to_end::verify06_page_four_and_continuation_after_repeated_interruption";

pub(super) fn check(path: &Path, story: usize, follow: bool) -> R<()> {
    let disk = ok(fs::read(path))?;
    let output = ok(std::process::Command::new(ok(std::env::current_exe())?)
        .args(["--exact", NAME, "--nocapture"])
        .env(PATH_KEY, path)
        .env("VERITY_VERIFY06_STORY", story.to_string())
        .env("VERITY_VERIFY06_FOLLOW", follow.to_string())
        .output())?;
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && text.contains("Verified page history after restart"),
        "{text} {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(ok(fs::read(path))? == disk);
    Ok(())
}

pub(super) fn child() -> Option<R<()>> {
    std::env::var_os(PATH_KEY).map(|path| load(Path::new(&path)))
}

fn load(path: &Path) -> R<()> {
    let story = ok(ok(std::env::var("VERITY_VERIFY06_STORY"))?.parse::<usize>())?;
    let follow = ok(ok(std::env::var("VERITY_VERIFY06_FOLLOW"))?.parse::<bool>())?;
    let cap = capture()?;
    let mut a = issue(&cap)?;
    reopen(&mut a, path)?;
    assert_eq!(status(&a), "Saved");
    let mut added = GROWN.to_vec();
    added.insert(if follow { 5 } else { 4 }, 9);
    let b = a.book.as_ref().unwrap();
    let slots = b.work.live.slots.clone();
    assert_eq!(slots.len(), 10);
    let text = ok(serde_json::to_vec(&b.work.doc.stories[story]))?;
    a.enter_select();
    for action in [None, Some("z"), Some("y")] {
        if let Some(key) = action {
            shortcut(&mut a, key)?;
        }
        let b = a.book.as_ref().unwrap();
        let undo = action == Some("z");
        let expected = if undo {
            GROWN.as_slice()
        } else {
            added.as_slice()
        };
        let order = orders(b);
        assert_eq!(order.native, expected);
        assert_eq!(order.display, expected);
        assert_eq!(order.manual, expected);
        assert_eq!(b.work.live.slots, slots);
        assert_eq!(history(b)?, if undo { [0, 1] } else { [1, 0] });
        let t = &b.work.doc.stories[story];
        assert_eq!(t.paragraphs[0].text, "Hello Hello Hello");
        assert_eq!(
            t.frames.iter().map(|f| f.page).collect::<Vec<_>>(),
            [HOST, HOST, NEXT]
        );
        assert_eq!(ok(serde_json::to_vec(t))?, text);
        assert!(
            b.work.doc.stories[10].paragraphs[0]
                .text
                .starts_with("Earlier copy. ")
        );
    }
    println!("Verified page history after restart");
    Ok(())
}
