//! A companion file can suggest one change to an independent picture's Title caption.
//! The journal supplies all content and history, including the original displayed title.
use super::*;
use std::ffi::OsString;

mod proposal;
use proposal::{CaptionView, compare, hex};

pub(crate) fn caption_command() -> Option<R<()>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    matches!(
        args.first()?.to_str(),
        Some("--caption-view" | "--caption-preview" | "--caption-accept")
    )
    .then(|| execute(&args))
}

fn output(path: &OsString, value: &str) -> R<()> {
    let mut file = ok(fs::File::create_new(path))?;
    ok(file.write_all(value.as_bytes()))
}

fn execute(args: &[OsString]) -> R<()> {
    let [action, file, rest @ ..] = args else {
        return Err("Missing caption arguments".into());
    };
    let cap = capture()?;
    let path = ok(std::path::absolute(file))?;
    let (mut book, editor) = Book::open_file(&cap, path.clone())?;
    if !book.disk.journal {
        return Err("Choose a C11-3 journal".into());
    }
    if action.to_str() == Some("--caption-accept") && book.disk.recovering {
        return Err(recovery::FRESH.into());
    }
    match (action.to_str(), rest) {
        (Some("--caption-view"), [number, out]) => {
            let number = ok(number.to_str().ok_or("Expected a placement")?.parse())?;
            output(out, &CaptionView::read(&book, number)?.render(&book))
        }
        (Some(mode @ ("--caption-preview" | "--caption-accept")), [proposal, actor, last]) => {
            let actor = actor.to_str().ok_or("Expected an actor")?;
            let file = ok(fs::File::open(proposal))?;
            let mut bytes = Vec::new();
            use std::io::Read;
            ok(file.take(1025).read_to_end(&mut bytes))?;
            let review = compare(&book, &path, ok(std::str::from_utf8(&bytes))?, actor)?;
            if mode == "--caption-preview" {
                return output(last, &review.report(actor));
            }
            if last.to_str() != Some(&review.token) {
                return Err("Review the current proposal first".into());
            }
            let key = format!(
                "optional/exchange/image/{}/{}",
                review.view.number,
                hex(&book.disk.hash)
            );
            if book.work.optional.contains_key(&key) {
                return Err("Existing caption attribution".into());
            }
            book.disk
                .claim_writer(&path)
                .map_err(|e| book.disk.caption_failure(e))?;
            book.work.optional.insert(key, actor.as_bytes().to_vec());
            let (page, index) = review.view.slot;
            book.work.doc.pages[page].objects[index].photo.title = review.after;
            book.write(&editor, &path)
                .map_err(|e| book.disk.caption_failure(e))?;
            if let Some(notice) = book.disk.storage.notice {
                eprintln!("{notice}");
            }
            Ok(())
        }
        _ => Err("Invalid caption arguments".into()),
    }
}

#[cfg(test)]
mod tests;
