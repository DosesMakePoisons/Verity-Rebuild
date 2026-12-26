//! On a candidate page, place a part with its
//! stored picture, or take an excess part away when the insert shortens.
use super::{BTreeMap, INVALID, Issue, Object, Page, Part, R, fields, transform, uid};

pub(super) fn upsert(page: &mut Page, part: Part, key: String, h: i64) -> usize {
    let objects = &mut page.objects;
    let i = objects
        .iter()
        .position(|o| o.insert.as_ref().is_some_and(|p| p.group == part.group))
        .unwrap_or(objects.len());
    if i == objects.len() {
        objects.push(Object {
            extensions: BTreeMap::new(),
            insert: None,
            photo: Default::default(),
            id: uid(),
            kind: part.model.kind.clone(),
            asset: None,
            color: 0,
            fit: true,
            rect: [44, 64, 552, h.max(8)],
        });
    }
    let o = &mut objects[i];
    o.asset = Some(key);
    o.kind.clone_from(&part.model.kind);
    if !page.angles.contains_key(&transform::key(&o.id, false)) {
        let room = crate::paper::counts().1 - o.rect[1];
        o.rect[3] = ((h * o.rect[2] + 551) / 552).clamp(1, room.max(1))
    }
    o.insert = Some(Box::new(part));
    i
}

pub(super) fn remove_part(p: &mut Page, group: &str, doc: &Issue) -> R<()> {
    let i = p
        .objects
        .iter()
        .position(|o| o.insert.as_ref().is_some_and(|v| v.group == group))
        .ok_or(INVALID)?;
    let id = &p.objects[i].id;
    let anchored = doc
        .stories
        .iter()
        .flat_map(|t| &t.frames)
        .any(|r| r.anchor.as_ref() == Some(id));
    let referenced = doc
        .pages
        .iter()
        .flat_map(|page| page.fields.values())
        .any(|role| matches!(role,fields::Role::Equation(k) if k==id));
    if anchored || referenced || p.shared.contains_key(id) {
        return Err("A frame or link still uses this insert part. Remove that connection before shortening the insert.".into());
    }
    p.angles.remove(&transform::key(id, false));
    p.objects.remove(i);
    Ok(())
}
