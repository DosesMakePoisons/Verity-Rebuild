//! Outside editor for the published caption example in `docs/CAPTION_EXCHANGE.md`.
//! Used by Deep X15. Only the standard library and child processes cross this boundary.
use std::{fs, path::Path, process::Command};

type Check<T> = Result<T, Box<dyn std::error::Error>>;
const ORIGINAL: &[u8] = include_bytes!("../../../door/tests/fixtures/caption.bin");
const ACTOR: &str = "OutsideEditor";

// These two fixed vectors can be checked with any SHA-256 tool on the example
// journals and on the last two lines of their respective views.
const BEFORE: &str = concat!(
    "verity-caption-1\t66685f369c1a642dfbbe94b544f00b7c6c8f1deffa38fddfcd82d4a6455cbcab\t",
    "fc2c1b0d0cbcac5bbf6e8fb629a0d8c3f889979f0eed9a8a0c59be32b48150f6\n",
    "writable\tcaption.5\tHarbour\ncomputed\tbytes.5\t7\n"
);
const AFTER: &str = concat!(
    "verity-caption-1\tbd0a0f8b26032c958ead2e8487f7ff9fea21f4c3a339fb8c613c783ca0d6aa89\t",
    "2e189847d82af70be0268a6db2c157a5e23fdbb7a1f7710f706ca8287ef445fb\n",
    "writable\tcaption.5\tNorth pier\ncomputed\tbytes.5\t10\n"
);

fn tool(root: &Path, args: &[&str], code: i32) -> Check<String> {
    let output = Command::new(env!("CARGO_BIN_EXE_verity"))
        .current_dir(root)
        .args(args)
        .output()?;
    assert_eq!(output.status.code(), Some(code), "{args:?} {output:?}");
    assert_eq!(output.stderr.is_empty(), code == 0);
    Ok(String::from_utf8(output.stdout)?)
}

#[test]
fn long_proof_x15_outside_caption_editor() -> Check<()> {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?;
    let root = std::env::temp_dir().join(format!(
        "verity-open-{}-{}",
        std::process::id(),
        stamp.as_nanos()
    ));
    fs::create_dir(&root)?;
    let book = root.join("book.verity");
    let backup = root.join("book.verity.bak");
    let proposal = root.join("proposal.tsv");
    fs::write(&book, ORIGINAL)?;
    let view = ["view", "book.verity", "5"];
    let raw = tool(&root, &view, 0)?;
    assert_eq!(raw, BEFORE);
    let (head, body) = raw.split_once('\n').ok_or("header")?;
    let (field, computed) = body.split_once('\n').ok_or("field")?;
    let (key, _) = field.rsplit_once('\t').ok_or("value")?;
    fs::write(&proposal, format!("{head}\n{key}\tNorth pier\n{computed}"))?;
    let review = tool(&root, &["preview", "book.verity", "proposal.tsv", ACTOR], 0)?;
    let token = review
        .strip_prefix("actor\tOutsideEditor\ncaption.5\tHarbour\tNorth pier\nconfirm\t")
        .and_then(|s| s.strip_suffix('\n'))
        .ok_or("review")?;
    assert_eq!(fs::read(&book)?, ORIGINAL);
    assert!(!backup.try_exists()?);
    let accept = ["accept", "book.verity", "proposal.tsv", ACTOR, token];
    assert_eq!(tool(&root, &accept, 0)?, "accepted\tcaption.5\n");
    let saved = fs::read(&book)?;
    let added = saved.strip_prefix(ORIGINAL).ok_or("rewritten journal")?;
    assert_eq!(
        added.get(..32),
        ORIGINAL.last_chunk::<32>().map(<[_; 32]>::as_slice)
    );
    let length = u64::from_be_bytes(added.get(32..40).ok_or("length")?.try_into()?);
    assert_eq!(usize::try_from(length)?.checked_add(72), Some(added.len()));
    assert_eq!(fs::read(&backup)?, ORIGINAL);
    assert_eq!(tool(&root, &view, 0)?, AFTER);
    assert!(tool(&root, &accept, 1)?.is_empty());
    assert_eq!(fs::read(&book)?, saved);
    assert_eq!(fs::read(&backup)?, ORIGINAL);
    assert_eq!(tool(&root, &view, 0)?, AFTER);
    for path in [book, backup, proposal] {
        fs::remove_file(path)?;
    }
    fs::remove_dir(root)?;
    Ok(())
}
