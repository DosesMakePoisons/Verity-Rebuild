//! Encode and replay sealed publication changes.
//! Used by: the publication journal.
use super::{
    BTreeMap, Document, DocumentFields, Parts, Save, Tip, V, changed, fingerprint, invalid, io,
    wire,
};

fn key(row: &V) -> Option<i64> {
    row.group()?.first()?.whole()
}
fn rows(fields: DocumentFields) -> Option<BTreeMap<i64, V>> {
    fields
        .rows
        .into_iter()
        .map(|r| Some((key(&r)?, r)))
        .collect()
}
pub(super) fn patch(
    prior: Option<&Tip>,
    doc: &Document,
    parts: &Parts,
    save: Save,
) -> io::Result<(Vec<u8>, super::extents::Updates)> {
    use V::{Bytes, Group, List, Nothing, Text, Whole};
    let before = prior.map_or_else(
        || DocumentFields {
            counter: 0,
            rows: vec![],
        },
        |t| crate::document_fields(&t.document),
    );
    let after = crate::document_fields(doc);
    if after.counter < before.counter {
        return Err(changed());
    }
    let counter = after.counter;
    let previous = before.counter;
    let mut old = rows(before).ok_or_else(invalid)?;
    let mut edits = Vec::new();
    for r in after.rows {
        if old.remove(&key(&r).ok_or_else(invalid)?).as_ref() != Some(&r) {
            edits.push(r);
        }
    }
    edits.extend(old.into_keys().map(Whole));
    let mut attachments = vec![];
    for (name, value) in parts {
        if prior.and_then(|t| t.parts.get(name)) != Some(value) {
            attachments.push(Group(vec![Text(name.clone()), Bytes(value.clone())]));
        }
    }
    if let Some(t) = prior {
        if let Save::Replace = save {
            let removed = t.parts.keys().filter(|k| !parts.contains_key(*k));
            attachments.extend(removed.map(|name| Group(vec![Text(name.clone()), Nothing])));
        }
        if edits.is_empty() && attachments.is_empty() && counter == previous {
            return Ok((vec![], vec![]));
        }
    }
    let mut body = vec![];
    let value = Group(vec![wire::whole(counter), List(edits), List(attachments)]);
    wire::encode(&value, &mut body);
    if wire::decode(&body).ok().flatten().as_ref() != Some(&value) {
        return Err(invalid());
    }
    let mut block = prior.map_or([0; 32], |p| p.seal).to_vec();
    block.extend_from_slice(&wire::to_count(body.len()).to_be_bytes());
    block.extend(body);
    let Some([_, _, List(entries)]) = value.group() else {
        return Err(invalid());
    };
    let start = prior.map_or(0, |t| t.verified.length);
    let updates = super::extents::locate(&block, start, entries)?;
    block.extend(fingerprint(&block));
    Ok((block, updates))
}

pub(super) fn apply(
    rows: &mut BTreeMap<i64, V>,
    parts: &mut Parts,
    edits: &[V],
    entries: &[V],
) -> io::Result<()> {
    for r in edits {
        if let V::Whole(id) = r {
            rows.remove(id).ok_or_else(invalid)?;
        } else {
            rows.insert(key(r).ok_or_else(invalid)?, r.clone());
        }
    }
    for pair in entries {
        let [V::Text(k), v] = pair.group().ok_or_else(invalid)? else {
            return Err(invalid());
        };
        match v {
            V::Nothing => {
                parts.remove(k).ok_or_else(invalid)?;
            }
            V::Bytes(b) => {
                parts.insert(k.clone(), b.clone());
            }
            V::Group(_) | V::Text(_) | V::List(_) | V::Whole(_) => return Err(invalid()),
        }
    }
    Ok(())
}
