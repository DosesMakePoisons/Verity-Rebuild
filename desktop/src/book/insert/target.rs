//! Keep the page and every original member fixed for the lifetime of one dialog.
use super::*;
use pages::EditTarget;
use std::collections::BTreeSet;

const FRAME: &str = "Choose a page with a text frame for this insert.";
const MISSING: &str = "The insert is missing. Restore the removed page or open an intact copy.";
const CHANGED: &str = "The selected page or insert changed.";

struct Member {
    page: EditTarget,
    object: Object,
    angle: Option<i32>,
}

pub(super) enum Intent {
    New(String),
    Edit(String),
}

pub(super) struct Target {
    alternate: Option<EditTarget>,
    page: EditTarget,
    selection: verity_studio::Selection,
    intent: Intent,
    members: Vec<Member>,
}

fn address(b: &Book, slot: usize) -> R<EditTarget> {
    let page = b
        .work
        .paging
        .order
        .iter()
        .position(|&n| n == slot)
        .and_then(|position| b.work.edit_target(position))
        .ok_or(CHANGED)?;
    b.work.resolve_edit(&page)?;
    Ok(page)
}

pub(super) fn requested(b: &Book, e: &Editor, dragging: bool) -> R<EditTarget> {
    b.guard_publication()?;
    b.check_edit_boundary(e)?;
    if dragging || b.has_preview(e) || b.preview_held() {
        return Err("Finish or cancel the current edit first.".into());
    }
    let slot = b.visible_page();
    let page = address(b, slot)?;
    if !b
        .work
        .doc
        .stories
        .iter()
        .any(|s| s.frames.iter().any(|r| r.page == slot))
    {
        return Err(FRAME.into());
    }
    Ok(page)
}

impl Intent {
    fn group(&self) -> &str {
        match self {
            Self::New(group) | Self::Edit(group) => group,
        }
    }
}

// Removed sheets are still physical pages. Checking only reading order
// would allow the visible subset to overwrite a broken group.
struct Located<'a> {
    page: EditTarget,
    object: &'a Object,
    part: &'a Part,
    angle: Option<i32>,
}

fn members<'a>(intent: &Intent, b: &'a Book) -> R<Vec<Located<'a>>> {
    let mut slots = BTreeSet::new();
    let mut parts = Vec::new();
    let objects = b
        .work
        .doc
        .pages
        .iter()
        .enumerate()
        .flat_map(|(slot, page)| page.objects.iter().map(move |object| (slot, page, object)));
    for (slot, page, object) in objects {
        let Some(part) = object
            .insert
            .as_deref()
            .filter(|p| p.group == intent.group())
        else {
            continue;
        };
        if matches!(intent, Intent::New(_)) {
            return Err("That insert name is already in use. Start a new insert.".into());
        }
        if !slots.insert(slot) {
            return Err("Two insert parts share a page. Open an intact copy.".into());
        }
        let number = part.index.saturating_add(1);
        let target=address(b,slot).map_err(|_| {
            format!("Insert part {number} is unavailable. Restore the removed page or open an intact copy.")
        })?;
        let angle = page.angles.get(&transform::key(&object.id, false)).copied();
        parts.push(Located {
            page: target,
            object,
            part,
            angle,
        });
    }
    if matches!(intent, Intent::New(_)) {
        return Ok(parts);
    }
    parts.sort_unstable_by_key(|m| m.part.index);
    let start = parts.first().ok_or(MISSING)?;
    for (index, member) in parts.iter().enumerate() {
        if member.part.index != index || member.part.model != start.part.model {
            let number = index + 1;
            return Err(format!(
                "Check insert part {number}. Restore the removed page or open an intact copy."
            ));
        }
    }
    Ok(parts)
}

impl Target {
    pub(super) fn capture(b: &Book, page: EditTarget, intent: Intent) -> R<Self> {
        b.verify_visible(&page)?;
        // Zoom can mark the active page itself as browsed. Only a different
        // visible sheet overrides the page that owns the selection.
        if b.page != b.visible_page() {
            return Err("Return to the page with the selected insert.".into());
        }
        let members = members(&intent, b)?
            .into_iter()
            .map(|m| Member {
                page: m.page,
                object: m.object.clone(),
                angle: m.angle,
            })
            .collect();
        let last = b.work.last_sibling(b.page);
        let alternate = (last != b.page)
            .then(|| b.work.edit_target(b.work.rank(last)))
            .flatten();
        Ok(Self {
            alternate,
            page,
            selection: b.selected_targets().clone(),
            intent,
            members,
        })
    }

    pub(super) fn verify_alternate(&self, b: &Book) -> R<()> {
        let last = b.work.last_sibling(b.page);
        if self
            .alternate
            .as_ref()
            .map(|t| b.work.resolve_edit(t))
            .transpose()?
            != (last != b.page).then_some(last)
        {
            return Err(CHANGED.into());
        }
        Ok(())
    }

    pub(super) fn group(&self) -> &str {
        self.intent.group()
    }

    pub(super) fn unchanged(&self, model: &Model) -> bool {
        self.members
            .first()
            .and_then(|m| m.object.insert.as_ref())
            .is_some_and(|part| &part.model == model)
    }

    pub(super) fn verify(&self, b: &Book, e: &Editor) -> R<()> {
        if b.page != b.visible_page()
            || b.selected_targets() != &self.selection
            || requested(b, e, false)? != self.page
        {
            return Err(CHANGED.into());
        }
        let current = members(&self.intent, b)?;
        if current.len() != self.members.len()
            || current.iter().zip(&self.members).any(|(now, old)| {
                now.page != old.page || now.object != &old.object || now.angle != old.angle
            })
        {
            return Err(CHANGED.into());
        }
        Ok(())
    }
}
