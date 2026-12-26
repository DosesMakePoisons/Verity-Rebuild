//! One page object at a time. Literal geometry comes from the page. Only custom
//! declarations need an extension, checked against the placement on every read.
use super::*;
use crate::editing::docket::{Access, access};
use verity_document::{
    IdentityCounter,
    calculation::{Amount, Unit},
};
use verity_numbers::ratio::Ratio;
use verity_studio::code::bindings::Draft;
mod input;
mod paint;

const SOURCE: &str = "org.verity.docket.v1";
const NAMES: [&str; 5] = ["@left", "@top", "@width", "@height", "@angle"];
const FLOW: &str = "value @density = 1000 [kg/m³]\nvalue @speed = 3 [m/s]\nformula @pressure [Pa] = ratio(@density * @speed^2) / 2";
const LIMIT: usize = 12;
const COLS: usize = 96;
const WIDTH: i64 = 346;
const ROW: i64 = 43;
const TOP: i64 = 99;
fn data_button_y(height: i64) -> i64 {
    height - 52
}

#[derive(Default)]
pub(in crate::book) struct Pane {
    pub(in crate::book) open: bool,
    edit: Option<Entry>,
    first: usize,
}
#[derive(Clone, PartialEq)]
struct Origin {
    page: String,
    object: Object,
    angle: i32,
}
struct Entry {
    origin: Origin,
    row: usize,
    line: bool,
    text: String,
    cursor: usize,
    replace: bool,
}
impl Origin {
    fn item(&self) -> Item {
        Item {
            key: Target::Object(self.object.id.clone()),
            rect: self.object.rect,
            angle: self.angle,
        }
    }
    fn source(&self) -> String {
        self.object
            .extensions
            .get(SOURCE)
            .cloned()
            .unwrap_or_else(|| literal(&self.item()))
    }
    fn custom(&self) -> bool {
        self.object.insert.is_none()
            && (self.object.extensions.is_empty() || self.object.has_docket())
    }
}
fn spelling(it: &Item, i: usize) -> String {
    if i == 4 {
        let n = it.angle.unsigned_abs();
        let sign = if it.angle < 0 { "-" } else { "" };
        format!("{sign}{}.{}", n / 10, n % 10)
    } else {
        it.rect[i].to_string()
    }
}
fn literal(it: &Item) -> String {
    NAMES
        .iter()
        .enumerate()
        .map(|(i, name)| format!("value {name} = {}", spelling(it, i)))
        .collect::<Vec<_>>()
        .join("\n")
}

// Require one declaration per row so the editor can never conceal other changes.
fn read(source: &str) -> R<Draft> {
    let mut lines = source.split('\n');
    if source.len() > 4 * LIMIT * COLS || source.chars().any(|c| c.is_control() && c != '\n') {
        return Err("Use short lines of plain text".into());
    }
    let draft = Draft::read(source, IdentityCounter::START)
        .map_err(|e| format!("Line {}, column {}. {}", e.line, e.column, e.reason))?;
    for (i, row) in draft.declarations().enumerate() {
        let line = lines.next().ok_or("Use one definition per line")?;
        if i >= LIMIT || line.chars().count() > COLS {
            return Err("Use up to 12 lines of 96 characters".into());
        }
        if line != &source[row.block] {
            return Err("Use one definition per line without comments".into());
        }
        if i < 5 && row.name != NAMES[i] {
            return Err(format!("Keep {} on line {}", NAMES[i], i + 1));
        }
    }
    if lines.next().is_some() {
        return Err("Remove empty lines".into());
    }
    Ok(draft)
}
fn placement(d: &Draft, key: Target) -> R<Item> {
    let mut nums = [0; 5];
    for (i, name) in NAMES.iter().enumerate() {
        let q = d
            .id(name)
            .and_then(|id| d.trial().get(id))
            .ok_or_else(|| format!("Missing {name}"))?;
        if q.unit != Unit::default() {
            return Err(format!("Use page units or degrees for {name}"));
        }
        let amount = match q.amount {
            Amount::Fixed(n) => n.to_ratio().map_err(|_| "Number outside range")?,
            Amount::Fraction(r) => r,
        };
        let scaled = if i == 4 {
            amount
                .multiply(Ratio::new(10, 1).map_err(|_| "Angle scale")?)
                .map_err(|_| "Angle outside range")?
        } else {
            amount
        };
        if i == 4 && !(-1800..1800).contains(&scaled.top()) && scaled.bottom() == 1 {
            return Err("Use angles from -180 to 179.9".into());
        }
        if i != 4 && scaled.bottom() == 1 && !(-3600..=3600).contains(&scaled.top()) {
            return Err(format!("{name} is outside the page"));
        }
        if scaled.bottom() != 1 {
            return Err(
                ["Use whole page units", "Use tenths of a degree"][usize::from(i == 4)].into(),
            );
        }
        nums[i] = scaled.top();
    }
    let [x, y, w, h, a] = nums;
    let it = Item {
        key,
        rect: [x, y, w, h],
        angle: a as i32,
    };
    valid_item(it.rect, false, it.angle)?;
    Ok(it)
}

pub(in crate::book) fn validate(o: &Object, a: i32) -> R<()> {
    if let Some(source) = o.extensions.get(SOURCE) {
        let it = placement(&read(source)?, Target::Object(o.id.clone()))?;
        if o.insert.is_some() || it.rect != o.rect || it.angle != a {
            return Err("Docket and saved artwork disagree".into());
        }
    }
    Ok(())
}

// A drag can change several inputs together. Patch from the end so all byte
// offsets still belong to the same revision, then evaluate the complete change.
fn visual_source(origin: &Origin, it: &Item) -> R<String> {
    let Some(source) = origin.object.extensions.get(SOURCE) else {
        return Ok(literal(it));
    };
    let draft = read(source)?;
    let mut next = source.clone();
    let old = origin.item();
    let rows = draft.declarations().take(5).enumerate().collect::<Vec<_>>();
    for (i, row) in rows.into_iter().rev() {
        if spelling(&old, i) == spelling(it, i) {
            continue;
        }
        let span = row
            .scalar
            .ok_or_else(|| format!("{} is calculated. Edit its inputs in Docket.", row.name))?;
        next.replace_range(span, &spelling(it, i));
    }
    Ok(next)
}
fn resolve_drag(old: &Page, items: &mut [Item]) -> R<Vec<(usize, String)>> {
    let mut sources = Vec::new();
    for it in items.iter_mut() {
        let Some(i) = object_index(old, &it.key) else {
            continue;
        };
        let o = &old.objects[i];
        if !o.extensions.contains_key(SOURCE) {
            continue;
        }
        let origin = origin(old, i);
        let source = visual_source(&origin, it)?;
        *it = placement(&read(&source)?, it.key.clone())?;
        sources.push((i, source));
    }
    Ok(sources)
}
pub(super) fn visual(old: &Page, items: &mut [Item]) -> R<Page> {
    let sources = resolve_drag(old, items)?;
    let mut next = updated_page(old, items)?;
    for (i, source) in sources {
        next.objects[i].extensions.insert(SOURCE.into(), source);
    }
    Ok(next)
}
fn origin(p: &Page, i: usize) -> Origin {
    let o = &p.objects[i];
    Origin {
        page: p.id.clone(),
        object: o.clone(),
        angle: angle(p, &o.id, false),
    }
}
impl Entry {
    fn proposal(&self) -> R<(String, Item)> {
        let mut source = self.origin.source();
        let d = read(&source)?;
        let field = d.declarations().nth(self.row);
        match (self.line, field) {
            (false, Some(row)) => {
                let preview = d.preview(row.id, &self.text, true).map_err(|e| e.reason)?;
                source = preview.visible.ok_or("Missing projection")?.0;
            }
            (true, Some(row)) if self.text.trim().is_empty() && self.row >= 5 => {
                source.replace_range(row.block.start - 1..row.block.end, "");
            }
            (true, Some(row)) => source.replace_range(row.block, self.text.trim()),
            (true, None) if self.row == d.declarations().count() => {
                source.push('\n');
                source.push_str(self.text.trim());
            }
            _ => return Err("Choose an editable value".into()),
        }
        let it = placement(&read(&source)?, self.origin.item().key)?;
        Ok((source, it))
    }
}

impl Book<'_> {
    fn origin(&self) -> R<Origin> {
        let i = self.single_art().ok_or("Select one artwork object")?;
        let page = &self.doc.pages[self.page];
        let item = origin(page, i);
        if page
            .objects
            .iter()
            .filter(|o| o.id == item.object.id)
            .count()
            != 1
        {
            return Err("Ambiguous object identity".into());
        }
        Ok(item)
    }
    // Keep raw user intent separate from the evaluated outline. Otherwise a
    // dependent's new size would look like an attempt to overwrite its formula.
    pub(super) fn shown_items(&self) -> Vec<Item> {
        let Some(drag) = &self.transform.drag else {
            return self.picked();
        };
        let mut items = drag.trial.clone();
        if resolve_drag(&self.doc.pages[self.page], &mut items).is_err() {
            return drag.origin.clone();
        }
        items
    }
    #[cfg(test)]
    pub(in crate::book) fn shown_rect(&self) -> Rect {
        self.shown_items()[0].rect
    }
    #[cfg(test)]
    pub(in crate::book) fn docket_source(&self) -> R<String> {
        let old = self.origin()?;
        if let Some(edit) = &self.docket.edit {
            return Ok(edit.proposal()?.0);
        }
        if let Some(d) = &self.transform.drag
            && let [trial] = d.trial.as_slice()
        {
            return visual_source(&old, trial);
        }
        Ok(old.source())
    }
    pub(crate) fn pending_docket(&self) -> bool {
        self.docket.edit.is_some()
    }
    pub(crate) fn docket_access(&self) -> Access {
        access(self.recovery_active(), self.pending_docket())
    }
    fn docket_refusal(&self) -> String {
        self.pending_error()
    }
    fn apply_source(&mut self, e: &mut Editor, old: &Origin, source: String) -> R<()> {
        self.publish(e)?;
        if self.origin()? != *old || self.gesture.is_some() || self.field_active() {
            return Err("The selection changed. Cancel and select the asset again.".into());
        }
        let item = placement(&read(&source)?, old.item().key)?;
        let mut page = updated_page(&self.doc.pages[self.page], std::slice::from_ref(&item))?;
        let i = object_index(&page, &item.key).ok_or("Missing artwork")?;
        let obj = &mut page.objects[i];
        // Literal fields on ordinary frames need no second persisted geometry.
        let custom = source.lines().count() > 5 || source.lines().any(|s| s.starts_with("formula"));
        if custom && !old.custom() {
            return Err("This asset supports placement edits only".into());
        }
        if custom {
            obj.extensions.insert(SOURCE.into(), source);
        } else {
            obj.extensions.remove(SOURCE);
        }
        if self.install_transform(e, &[item], page)? {
            self.publish(e)?;
        }
        self.extension_required |= custom;
        Ok(())
    }
    pub(crate) fn finish_docket(&mut self, e: &mut Editor) -> R<()> {
        if let Some(edit) = &self.docket.edit {
            let (source, _) = edit.proposal()?;
            let origin = edit.origin.clone();
            self.apply_source(e, &origin, source)?;
            self.docket.edit = None;
        }
        Ok(())
    }
    pub(in crate::book) fn begin_bound_drag(&mut self, i: usize, pos: Pt, resize: bool) {
        self.select_art(Some(i));
        self.transform.enabled = true;
        self.start_drag(self.picked(), pos, usize::from(resize));
    }
}

impl Object {
    pub(in crate::book) fn has_docket(&self) -> bool {
        self.extensions.contains_key(SOURCE)
    }
}
fn capacity(height: u32) -> usize {
    ((i64::from(height) - TOP - 88) / ROW).clamp(1, LIMIT as i64) as usize
}
impl Book<'_> {
    fn first(&self, h: u32, count: usize) -> usize {
        let n = capacity(h);
        let start = self.docket.first.min(count.saturating_sub(n));
        self.docket.edit.as_ref().map_or(start, |e| {
            start.min(e.row).max((e.row + 1).saturating_sub(n))
        })
    }
    fn begin_entry(&mut self, row: usize, line: bool) -> R<()> {
        if self.docket_access() != Access::Normal {
            return Err(self.docket_refusal());
        }
        let origin = self.origin()?;
        let source = origin.source();
        let draft = read(&source)?;
        let field = draft.declarations().nth(row);
        let line = line || field.as_ref().is_none_or(|f| f.scalar.is_none());
        if line && !origin.custom() {
            return Err("Edit the numeric value for this asset".into());
        }
        let text = if let Some(f) = field {
            let span = match line {
                true => f.block,
                false => f.scalar.ok_or("Choose an input")?,
            };
            source[span].to_string()
        } else if row == source.lines().count() && row < LIMIT {
            let name = std::iter::once("@gap".to_owned())
                .chain((2..=LIMIT).map(|i| format!("@gap{i}")))
                .find(|name| draft.id(name).is_none())
                .ok_or("No free value name")?;
            format!("value {name} = 5")
        } else {
            return Err("Use up to 12 declarations".into());
        };
        self.docket.edit = Some(Entry {
            origin,
            row,
            line,
            cursor: text.len(),
            text,
            replace: true,
        });
        Ok(())
    }
}
