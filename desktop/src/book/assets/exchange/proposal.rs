//! Reads one picture's Title caption as a view and checks a proposal against that view.
//! Reads the open book and the given text only. No storage
//! writes, no file access and no change to the book. The parent command does all writing.
use crate::book::assets::{Caption, clean};
use crate::book::{Book, R, ok};
use std::path::Path;
use verity_door::caption::seal;

pub(super) fn hex(hash: &[u8; 32]) -> String {
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub(super) struct CaptionView {
    pub(super) number: usize,
    pub(super) slot: (usize, usize),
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
    pub(super) fn read(book: &Book, number: usize) -> R<Self> {
        let slot = number
            .checked_sub(1)
            .and_then(|i| book.work.placements().get(i).copied())
            .ok_or("Missing picture")?;
        let page = &book.work.doc.pages[slot.0];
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

    pub(super) fn render(&self, book: &Book) -> String {
        let n = self.number;
        let body = format!(
            "writable\tcaption.{n}\t{}\ncomputed\tbytes.{n}\t{}\n",
            self.before,
            self.before.len()
        );
        format!(
            "verity-image-caption-1\t{}\t{}\n{body}",
            hex(&book.disk.hash),
            seal(body.as_bytes())
        )
    }
}

pub(super) struct Review {
    pub(super) view: CaptionView,
    pub(super) after: String,
    pub(super) token: String,
}

impl Review {
    pub(super) fn report(&self, actor: &str) -> String {
        format!(
            "actor\t{actor}\nplacement\t{}\nbefore\t{}\nafter\t{}\nconfirm\t{}\n",
            self.view.number, self.view.before, self.after, self.token
        )
    }
}

pub(super) fn compare(book: &Book, path: &Path, proposal: &str, actor: &str) -> R<Review> {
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
