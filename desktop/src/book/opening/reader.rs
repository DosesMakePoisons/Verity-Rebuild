//! Check the wrapper and seal on older files. Decode journal, VPUB or JSON
//! bodies and validate the issue before binding editors.
use super::Stored;
use crate::book::{MAGIC, OLD_MAGIC, R, art, decode, native, ok, package, read_stack};
use base64::{Engine, engine::general_purpose::STANDARD};
use std::collections::BTreeMap;
use verity_record::{fingerprint, magazine};

pub(in crate::book) fn file_body(bytes: &[u8]) -> R<&[u8]> {
    if bytes.starts_with(magazine::MAGIC) {
        return Ok(bytes);
    }
    let (seal, data) = bytes
        .strip_prefix(MAGIC)
        .or_else(|| bytes.strip_prefix(OLD_MAGIC))
        .and_then(|v| v.split_at_checked(32))
        .ok_or("Choose a C11 magazine file")?;
    if fingerprint(data) != seal {
        return Err("Damaged publication. Try the backup.".into());
    }
    if bytes.starts_with(MAGIC) != data.starts_with(b"VPUB") {
        return Err("Mismatched file version".into());
    }
    Ok(data)
}

impl Stored {
    pub(super) fn read(body: &[u8]) -> R<Self> {
        let mut source = None;
        let mut optional = magazine::Parts::new();
        let mut extension_required = false;
        let mut selection = None;
        let mut inline = vec![];
        let mut art = art::History::default();
        let journal = body.starts_with(magazine::MAGIC);
        let (doc, history) = if journal {
            let (document, mut parts) = ok(magazine::read(body))?;
            // Keep opaque bytes outside editable state. Native decoding must
            // still reject unknown required records and incomplete stacks.
            optional.extend(parts.extract_if(.., |key, _| optional_record(key)));
            extension_required = ok(verity_door::extensions::present(&parts))?;
            parts.remove(package::FEATURE);
            selection = parts.remove("linked-selection");
            inline = read_stack(&mut parts, "inline")?;
            art.extract(&mut parts)?;
            let (issue, history, stored) = native::unpack(document, parts)?;
            source = Some(stored);
            (issue, history)
        } else if body.starts_with(b"VPUB") {
            let (issue, history, stored) = native::decode(body)?;
            source = Some(stored);
            (issue, history)
        } else {
            (ok(serde_json::from_slice(body))?, vec![])
        };
        if doc.version != crate::paper::VERSION
            || doc.pages.len() < crate::paper::PAGE_MINIMUM
            || doc.stories.len() < crate::paper::STORY_MINIMUM
        {
            return Err("Invalid magazine".into());
        }
        // Legacy imports have no feature records. Keep the marker even across undo.
        extension_required |= doc
            .pages
            .iter()
            .flat_map(|p| &p.objects)
            .any(|o| !o.extensions.is_empty());
        let mut images = BTreeMap::new();
        let mut metadata = BTreeMap::new();
        for (k, v) in &doc.assets {
            let (im, info) = decode(&ok(STANDARD.decode(v))?)?;
            images.insert(k.clone(), im);
            metadata.insert(k.clone(), info);
        }
        if !history.is_empty() && history.len() != doc.stories.len() {
            return Err("History count".into());
        }
        Ok(Self {
            doc,
            history,
            source,
            journal,
            optional,
            extension_required,
            selection,
            inline,
            art,
            images,
            metadata,
        })
    }
}

fn optional_record(key: &str) -> bool {
    key.strip_prefix("optional/")
        .is_some_and(|name| !name.is_empty())
}
