//! Exercise the reader view through the command-line boundary.
//! Used by: cargo test for the native tool.
use super::call;
use std::{fs, path::Path};

type Check = Result<(), Box<dyn std::error::Error>>;
const INPUT: &[u8] = include_bytes!("../../../door/tests/fixtures/caption.bin");
const NAME: &str = "OutsideEditor";

#[test]
fn confirm_a_caption_once() -> Check {
    let root = std::env::temp_dir().join(format!(
        "verity-caption-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(std::io::Error::other)?
            .as_nanos()
    ));
    fs::create_dir(&root)?;
    let book = root.join("book.verity");
    let proposal = root.join("view.tsv");
    let file = book.to_str().ok_or("test path")?;
    let view = proposal.to_str().ok_or("test path")?;
    fs::write(file, INPUT)?;
    let original = call(&["view", file, "5"], 0);
    assert_eq!(
        original,
        concat!(
            "verity-caption-1\t66685f369c1a642dfbbe94b544f00b7c6c8f1deffa38fddfcd82d4a6455cbcab\t",
            "fc2c1b0d0cbcac5bbf6e8fb629a0d8c3f889979f0eed9a8a0c59be32b48150f6\n",
            "writable\tcaption.5\tHarbour\ncomputed\tbytes.5\t7\n"
        )
    );
    let changed = original.replace("Harbour", "North pier");
    bad_proposals(file, view, &changed)?;
    fs::write(view, &changed)?;
    let result = call(&["preview", file, view, NAME], 0);
    let token = result
        .strip_prefix("actor\tOutsideEditor\ncaption.5\tHarbour\tNorth pier\nconfirm\t")
        .and_then(|s| s.strip_suffix('\n'))
        .ok_or("review")?;
    assert_eq!(token.len(), 64);
    let accept = ["accept", file, view, NAME, token];
    call(&["accept", file, view, "Another", token], 1);
    fs::write(view, changed.replace("North pier", "North bank"))?;
    call(&accept, 1);
    fs::write(view, changed)?;
    let copy = root.join("copy.verity");
    fs::write(&copy, INPUT)?;
    call(
        &["accept", copy.to_str().ok_or("copy")?, view, NAME, token],
        1,
    );
    assert_eq!(fs::read(copy)?, INPUT);
    assert_eq!(fs::read(file)?, INPUT);
    assert_eq!(call(&accept, 0), "accepted\tcaption.5\n");
    assert_eq!(fs::read(root.join("book.verity.bak"))?, INPUT);
    let saved = fs::read(file)?;
    assert!(saved.starts_with(INPUT));
    assert!(
        call(&["view", file, "5"], 0)
            .ends_with("writable\tcaption.5\tNorth pier\ncomputed\tbytes.5\t10\n")
    );
    call(&accept, 1);
    assert_eq!(fs::read(file)?, saved);
    for name in ["book.verity", "book.verity.bak", "copy.verity", "view.tsv"] {
        fs::remove_file(root.join(name))?;
    }
    fs::remove_dir(root)?;
    Ok(())
}

fn bad_proposals(file: &str, view: &str, changed: &str) -> Check {
    assert_eq!(
        call(&["preview", file, view, NAME, "--lines"], 3),
        "refused: exchange\n"
    );
    call(&["view", file, "six"], 2);
    call(&["view", file, "1"], 1);
    call(&["accept", file, view, NAME], 2);
    for broken in [
        changed.replace("fc2c1", "fc2c2"),
        changed.replace("caption.5", "caption.05"),
        changed.replace("caption-1", "caption-2"),
        changed.replace("North pier", "Harbour"),
        changed.replace("writable", "computed"),
        changed.replace("North pier", "bad\nline"),
        changed.replace("66685", "66686"),
        changed.replace("bytes.5", "bytes.6"),
        changed.replace('\n', "\r\n"),
        format!("{changed}{changed}"),
    ] {
        fs::write(Path::new(view), broken)?;
        call(&["preview", file, view, NAME], 1);
    }
    fs::write(view, changed.replace("\t7\n", "\t10\n"))?;
    assert!(call(&["preview", file, view, NAME], 1).contains("Edit caption.5"));
    Ok(())
}

#[test]
fn confirm_length_from_an_outside_tool() -> Check {
    let temp = std::env::temp_dir().join(format!(
        "verity-mm-{}-{}.bin",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(std::io::Error::other)?
            .as_nanos()
    ));
    let file = temp.to_str().ok_or("path")?;
    fs::File::create_new(file)?;
    fs::write(file, INPUT)?;
    let before = call(&["measure", file, "span", "2400", NAME], 0);
    let token = before
        .lines()
        .last()
        .and_then(|s| s.strip_prefix("confirm\t"))
        .ok_or("missing token")?;
    let apply = ["apply-mm", file, "span", "2400", NAME, token];
    assert_eq!(call(&apply, 0), "accepted\tmm.span\t2400\n");
    call(&apply, 1);
    assert!(call(&["measure", file, "span", "2500", NAME], 0).contains("mm.span\t2400\t2500"));
    let raw = call(&["view-mm", file, "span"], 0);
    assert!(raw.ends_with("writable\tmm.span\t2400\ncomputed\tmicrometres.span\t2400000\n"));
    let tsv = temp.with_extension("tsv");
    let out = tsv.to_str().ok_or("path")?;
    fs::write(out, raw.replace("\t2400\n", "\t2750\n"))?;
    let result = call(&["preview", file, out, NAME], 0);
    let token = result.trim_end().rsplit_once('\t').ok_or("token")?.1;
    let accept = ["accept", file, out, NAME, token];
    assert_eq!(call(&accept, 0), "accepted\tmm.span\t2750\n");
    call(&accept, 1);
    assert!(call(&["view-mm", file, "span"], 0).ends_with("micrometres.span\t2750000\n"));
    fs::remove_file(tsv)?;
    fs::remove_file(temp.with_extension("bin.bak"))?;
    fs::remove_file(temp)?;
    Ok(())
}
