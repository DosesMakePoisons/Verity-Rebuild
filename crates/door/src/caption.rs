//! Reader views supply a suggestion only. Replay supplies the paragraph and its formatting.
//! Used by: hosts previewing an outside caption change.
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use verity_document::{Change, Document, Identity, Outcome, Own, publication::Paragraph};
use verity_record::{fingerprint, magazine};

/// One outside suggestion. All text fields require nonblank printable ASCII.
/// Used by: reader view adapters.
#[derive(Clone, Copy, Debug)]
pub struct Edit<'a> {
    /// Marked paragraph identity.
    /// Used by: preview.
    pub id: u64,
    /// Proposed whole caption.
    /// Used by: preview.
    pub text: &'a str,
    /// Outside tool named by the host.
    /// Used by: the durable attribution entry.
    pub actor: &'a str,
}

/// A private group. Drop to refuse without writing.
/// Used by: the host awaiting explicit confirmation.
pub struct Preview {
    path: PathBuf,
    base: [u8; 32],
    before: String,
    next: Document,
    attribution: magazine::Parts,
}

/// Lowercase hexadecimal fingerprint of the full supplied bytes.
/// Used by: reader view adapters.
pub fn seal(bytes: &[u8]) -> String {
    let mut result = String::new();
    for byte in fingerprint(bytes) {
        let digits = format!("{byte:02x}");
        result.push_str(&digits);
    }
    result
}

/// Read the marked caption from replay alone.
/// # Errors
/// Refuses malformed journals, unsupported or unmarked paragraphs and any attachment
/// outside the nonempty optional namespace.
/// Used by: hosts producing a reader view.
pub fn read(bytes: &[u8], id: u64) -> io::Result<String> {
    let (_, _, paragraph) = capture(bytes, id)?;
    Ok(paragraph.text)
}

/// Prepare one ordinary paragraph change against the exact magazine reviewed.
/// # Errors
/// Refuses stale, invalid, unsupported or unchanged suggestions.
/// Used by: reader view adapters.
pub fn preview(path: &Path, expected: &str, edit: Edit<'_>) -> io::Result<Preview> {
    let path = std::path::absolute(path)?;
    crate::recovery::check(&path)?;
    let bytes = fs::read(&path)?;
    if seal(&bytes) != expected {
        return Err(io::Error::other("stale_magazine"));
    }
    let (document, id, mut paragraph) = capture(&bytes, edit.id)?;
    printable(edit.actor)?;
    printable(edit.text)?;
    if paragraph.text == edit.text {
        return Err(io::Error::other("unchanged_caption"));
    }
    let before = std::mem::replace(&mut paragraph.text, edit.text.into());
    let ([format], [source]) = (&mut paragraph.formats[..], &mut paragraph.provenance[..]) else {
        return Err(io::Error::other("unsupported_spans"));
    };
    format.end = edit.text.len();
    source.end = edit.text.len();
    source.offset = 0;
    source.origin = fresh_origin(&document)?;
    let command = Change::SetParagraph(id, Box::new(paragraph));
    let Outcome::Done(next, _, _) = document
        .apply_group(vec![command])
        .map_err(|_| io::Error::other("invalid_caption"))?
    else {
        return Err(io::Error::other("no_group"));
    };
    let key = format!("optional/exchange/actor/{}/{expected}", edit.id);
    Ok(Preview {
        path,
        base: fingerprint(&bytes),
        before,
        next,
        attribution: magazine::Parts::from([(key, edit.actor.as_bytes().into())]),
    })
}

impl Preview {
    /// Original text from the same replay used for the group.
    /// Used by: confirmation displays.
    pub fn before(&self) -> &str {
        &self.before
    }

    /// Claim the exact base and append caption and attribution in one sealed patch.
    /// # Errors
    /// Refuses a stale or locked file or a path now naming a backup. Reopen on write failure.
    /// Used by: hosts after confirmation.
    pub fn accept(self) -> io::Result<[u8; 32]> {
        let mut session = verity_record::RecordSession::open_magazine(&self.path, self.base)?;
        crate::recovery::check(&self.path)?;
        Ok(session.save_magazine(&self.next, self.attribution)?.0)
    }
}

fn capture(bytes: &[u8], number: u64) -> io::Result<(Document, Identity, Paragraph)> {
    let (document, parts) = magazine::read(bytes)?;
    let marker = format!("optional/exchange/caption/{number}");
    if !parts.get(&marker).is_some_and(Vec::is_empty)
        || parts
            .keys()
            .any(|name| name.strip_prefix("optional/").is_none_or(str::is_empty))
    {
        return Err(io::Error::other("outside_exchange"));
    }
    let id = Identity::new(number).ok_or_else(|| io::Error::other("invalid_identity"))?;
    let Some(Own::Paragraph(row)) = document.row(id).map(|row| &row.own) else {
        return Err(io::Error::other("missing_paragraph"));
    };
    if row.formats.len() != 1
        || row.provenance.len() != 1
        || !row.heights.is_empty()
        || !row.advances.is_empty()
    {
        return Err(io::Error::other("unsupported_caption"));
    }
    printable(&row.text)?;
    let paragraph = row.clone();
    Ok((document, id, paragraph))
}

pub(super) fn printable(value: &str) -> io::Result<()> {
    if value.trim().is_empty() || !value.bytes().all(|byte| (b' '..=b'~').contains(&byte)) {
        return Err(io::Error::other("invalid_exchange_text"));
    }
    Ok(())
}

fn fresh_origin(document: &Document) -> io::Result<u64> {
    let mut highest = 0;
    for row in document.snapshot().rows {
        let Own::Paragraph(text) = row.own else {
            continue;
        };
        for span in text.provenance {
            highest = highest.max(span.origin);
        }
    }
    highest
        .checked_add(1)
        .ok_or_else(|| io::Error::other("origin_exhausted"))
}
