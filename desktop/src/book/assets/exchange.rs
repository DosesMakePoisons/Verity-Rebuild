//! A companion file can suggest one change to an independent picture's Title caption.
//! The journal supplies all content and history, including the original displayed title.
use super::*;
use std::ffi::OsString;
use verity_door::caption::seal;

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
    let (mut book, editor) = Book::load(&cap, Some(path.clone()))?;
    if !book.journal {
        return Err("Choose a C11-3 journal".into());
    }
    if action.to_str() == Some("--caption-accept") && book.recovering {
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
                hex(&book.disk_hash)
            );
            if book.optional.contains_key(&key) {
                return Err("Existing caption attribution".into());
            }
            book.claim_writer(&path)?;
            book.optional.insert(key, actor.as_bytes().to_vec());
            let (page, index) = review.view.slot;
            book.doc.pages[page].objects[index].photo.title = review.after;
            book.write(&editor, &path)
        }
        _ => Err("Invalid caption arguments".into()),
    }
}

fn hex(hash: &[u8; 32]) -> String {
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

struct CaptionView {
    number: usize,
    slot: (usize, usize),
    before: String,
}

fn printable(value: &str) -> R<()> {
    if value.is_empty()
        || value.len() > 180
        || !value.bytes().all(|b| (32..=126).contains(&b))
        || value != clean(value)
    {
        return Err("Use 1 to 180 printable ASCII characters with single interior spaces".into());
    }
    Ok(())
}

impl CaptionView {
    fn read(book: &Book, number: usize) -> R<Self> {
        let slot = number
            .checked_sub(1)
            .and_then(|i| book.placements().get(i).copied())
            .ok_or("Missing picture")?;
        let page = &book.doc.pages[slot.0];
        let object = &page.objects[slot.1];
        if page.shared.contains_key(&object.id)
            || object.photo.caption != Caption::Title
            || !object.photo.credit.is_empty()
            || book.info(object).is_none()
        {
            return Err("Choose an independent Title picture without credit".into());
        }
        let before = object.title();
        printable(&before)?;
        Ok(Self {
            number,
            slot,
            before,
        })
    }

    fn render(&self, book: &Book) -> String {
        let n = self.number;
        let body = format!(
            "writable\tcaption.{n}\t{}\ncomputed\tbytes.{n}\t{}\n",
            self.before,
            self.before.len()
        );
        format!(
            "verity-image-caption-1\t{}\t{}\n{body}",
            hex(&book.disk_hash),
            seal(body.as_bytes())
        )
    }
}

struct Review {
    view: CaptionView,
    after: String,
    token: String,
}

impl Review {
    fn report(&self, actor: &str) -> String {
        format!(
            "actor\t{actor}\nplacement\t{}\nbefore\t{}\nafter\t{}\nconfirm\t{}\n",
            self.view.number, self.view.before, self.after, self.token
        )
    }
}

fn compare(book: &Book, path: &Path, proposal: &str, actor: &str) -> R<Review> {
    printable(actor)?;
    let bad = "Invalid caption proposal";
    let (header, rest) = proposal.split_once('\n').ok_or(bad)?;
    let (line, computed) = rest.split_once('\n').ok_or(bad)?;
    let (id, after) = line
        .strip_prefix("writable\tcaption.")
        .and_then(|s| s.split_once('\t'))
        .ok_or(bad)?;
    printable(after)?;
    let view = CaptionView::read(book, ok(id.parse())?)?;
    let original = format!(
        "{header}\nwritable\tcaption.{id}\t{}\n{computed}",
        view.before
    );
    if original != view.render(book) {
        return Err(format!(
            "Stale or altered view for picture {id}. Edit only caption.{id}"
        ));
    }
    if after == view.before {
        return Err("Unchanged caption".into());
    }
    let destination = path.to_str().ok_or("Expected a Unicode path")?;
    let token = seal(format!("{destination}\0{actor}\0{proposal}").as_bytes());
    Ok(Review {
        view,
        after: after.into(),
        token,
    })
}

#[cfg(test)]
mod tests;
