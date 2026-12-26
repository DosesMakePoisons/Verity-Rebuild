//! An edit on the active page can update every matching linked object.
//! Copies fit, colour and caption. Full links also copy kind, photo and asset
//! on the supplied pages. Geometry, links, selection and history stay local to the caller.
use super::Link;
use crate::book::{Object, Page};

pub(super) fn apply(o: &mut Object, src: &Object, style: bool) {
    if !style {
        o.kind.clone_from(&src.kind);
        o.photo.clone_from(&src.photo);
        o.asset.clone_from(&src.asset);
    }
    o.fit = src.fit;
    o.color = src.color;
    o.photo.caption = src.photo.caption;
}
pub(in crate::book) fn propagate(old: &[Page], pages: &mut [Page], active: usize) {
    let Some(before) = old.get(active) else {
        return;
    };
    let p = &pages[active];
    let edits = p
        .objects
        .iter()
        .filter_map(|o| {
            let link = p.shared.get(&o.id)?;
            let prev = before.art_by_id(&o.id)?;
            if before.shared.get(&o.id) != Some(link) {
                return None;
            }
            let mut copy = prev.clone();
            apply(&mut copy, o, link.style);
            (copy != *prev).then(|| (link.clone(), o.clone()))
        })
        .collect::<Vec<_>>();
    for (link, src) in edits {
        for p in &mut *pages {
            sync_page(p, &link, &src)
        }
    }
}
fn sync_page(p: &mut Page, l: &Link, src: &Object) {
    for o in p
        .objects
        .iter_mut()
        .filter(|o| p.shared.get(&o.id) == Some(l))
    {
        apply(o, src, l.style)
    }
}
