//! Render the active object and its private proposal in the native workspace.
use super::*;
use std::ops::Range;
struct Surface<'a> {
    font: &'a crate::font::Fonts,
    v: View,
    out: &'a mut [u32],
    x: i64,
    h: i64,
}
impl Surface<'_> {
    fn rect(&mut self, [l, t, r, b]: Rect, color: u32) {
        let (x, y) = (self.x, i64::from(bar::MAGAZINE_HEIGHT));
        self.v
            .rect(self.out, [x + l, y + t, x + r, y + b.min(self.h)], color)
    }
    fn text(&mut self, (x, y): Pt, s: &str, style: (i64, u8, u8)) -> i64 {
        if y > self.h {
            return 0;
        }
        let (size, color, flags) = style;
        self.font.label(
            (self.v, self.out),
            (s, (self.x + x, y + i64::from(bar::MAGAZINE_HEIGHT))),
            (
                size,
                Ink {
                    family: 1,
                    color,
                    flags,
                    ..Ink::default()
                },
            ),
        )
    }
    fn button(&mut self, (x, y): Pt, w: i64, s: &str) {
        self.rect([x, y, x + w, y + 27], 0xe4eeed);
        let width = self.font.width(
            s,
            12,
            Ink {
                family: 1,
                flags: 1,
                ..Ink::default()
            },
        );
        self.text((x + (w - width) / 2, y + 18), s, (12, 3, 1));
    }
    fn header(&mut self, b: &Book) {
        self.rect([0, 0, WIDTH, self.h], 0xf7faf9);
        self.rect([0, 0, 1, self.h], 0xa8bfbb);
        self.text((16, 29), "Docket", (19, 10, 1));
        let access = b.docket_access();
        if access == Access::Normal {
            self.button((146, 9), 64, "Undo");
            self.button((215, 9), 64, "Redo");
            self.button((297, 9), 37, "F6");
        }
        if access.can_browse(b.field_active()) {
            self.button((13, 50), 30, "<");
            self.button((47, 50), 30, ">");
        }
        let Some(i) = b.single_art() else {
            self.text((90, 68), "Choose one asset", (14, 10, 1));
            self.text((16, 119), "Select a photo, shape or insert.", (14, 10, 0));
            self.text(
                (16, 144),
                "Use the arrows to step through this page.",
                (13, 1, 0),
            );
            return;
        };
        let o = &b.doc.pages[b.page].objects[i];
        let label = format!(
            "{}  ·  {}",
            o.kind.chars().take(10).collect::<String>(),
            i + 1
        );
        self.text((88, 68), &label, (14, 10, 1));
        if access == Access::Normal && b.origin().is_ok_and(|o| o.custom()) {
            self.button((218, 50), 54, "+ Add");
            self.button((278, 50), 56, "Flow");
        }
        self.text((15, 94), "Page units   /   Degrees", (12, 1, 0));
    }
    fn fit(&self, s: &str, width: i64) -> String {
        let ink = Ink {
            family: 1,
            ..Ink::default()
        };
        if self.font.width(s, 14, ink) <= width {
            return s.to_owned();
        }
        let end = s
            .char_indices()
            .map(|(i, _)| i)
            .take_while(|&i| self.font.width(&s[..i], 14, ink) <= width - 14)
            .last()
            .unwrap_or(0);
        format!("{}…", &s[..end])
    }
    fn source(
        &mut self,
        y: i64,
        line: &str,
        (mut live_range, edit): (Option<Range<usize>>, Option<&Entry>),
    ) {
        let style = (14, 10, 0);
        let mut text = line.to_owned();
        if let Some(entry) = edit {
            live_range = Some(entry.project(&mut text, live_range));
        }
        let Some(r) = live_range else {
            self.text((16, y), &text, style);
            return;
        };
        let mut at = 16;
        let mut prefix = &text[..r.start];
        let mut value = &text[r.clone()];
        let mut suffix = &text[r.end..];
        // Keep the caret visible in long formulas.
        if value.chars().count() > 29 {
            let before = value.split_once('|').map_or(0, |p| p.0.chars().count());
            let offset = value
                .char_indices()
                .nth(before.saturating_sub(24))
                .map_or(0, |p| p.0);
            value = &value[offset..];
            prefix = "";
            suffix = "";
        }
        at += self.text((at, y), prefix, style);
        let value = self.fit(value, WIDTH - at - 10);
        let w = self.text((at, y), &value, (14, 1, 0)).max(3);
        for x in (at..at + w).step_by(4) {
            self.rect([x, y + 3, x + 2, y + 4], 0x657776);
        }
        self.text((at + w, y), suffix, style);
    }
    fn draw(&mut self, b: &Book, (o, source): (Origin, String), changed: Vec<usize>) -> R<()> {
        let edit = b.docket.edit.as_ref();
        let draft = read(&source)?;
        let preview = edit.map(Entry::proposal).transpose();
        let pending = preview
            .as_ref()
            .ok()
            .and_then(|x| x.as_ref())
            .map(|(s, _)| read(s))
            .transpose()?;
        let count = source.lines().count();
        let n = count + usize::from(edit.is_some_and(|e| e.row == count));
        let first = b.first(self.h as u32, n);
        let visible = capacity(self.h as u32).min(n - first);
        let active = edit.is_some()
            || !changed.is_empty()
            || b.transform.drag.is_some()
            || b.gesture.is_some();
        self.rect(
            [8, TOP, WIDTH - 8, TOP + ROW * visible as i64],
            if active { 0xe5f3ed } else { 0xffffff },
        );
        let rows = Rows {
            b,
            custom: o.custom(),
            active,
            changed,
            draft: &draft,
            pending: pending.as_ref(),
            valid: preview.is_ok(),
        };
        for i in first..first + visible {
            self.row(&rows, i, TOP + ROW * (i - first) as i64);
        }

        let y = self.h - 64;
        match b.docket_access() {
            Access::CancelOnly => {
                self.text((14, y), "Esc discards only this Docket entry.", (13, 10, 0));
                self.button((177, y + 21), 153, "Cancel");
            }
            Access::InspectOnly => {
                self.text((14, y), "Text pending. Inspect values only.", (13, 10, 0));
            }
            Access::Normal => self.footer(
                edit,
                preview.err(),
                (n > visible, count > NAMES.len(), o.custom()),
            ),
        }
        Ok(())
    }
    fn footer(
        &mut self,
        edit: Option<&Entry>,
        err: Option<String>,
        (scroll, data, custom): (bool, bool, bool),
    ) {
        let y = self.h - 64;
        if edit.is_some() {
            let msg =
                err.unwrap_or_else(|| "Enter applies   /   Esc cancels   /   Ctrl+S saves".into());
            self.text(
                (14, y),
                &msg.chars().take(47).collect::<String>(),
                (13, 10, 0),
            );
            self.button((14, y + 21), 150, "Apply");
            self.button((177, y + 21), 153, "Cancel");
        } else if data {
            let hint = [
                "Click a value to change it. F7 starts editing.",
                "Scroll for more definitions.",
            ][usize::from(scroll)];
            self.text((14, y), hint, (13, 10, 0));
            self.button(
                (14, data_button_y(self.h)),
                216,
                "Export table and graph    F9",
            );
        } else {
            self.text(
                (14, y),
                "Click a value to change it. F7 starts editing.",
                (13, 10, 0),
            );
            let hint = idle_hint(scroll, custom);
            self.text((14, y + 23), hint, (13, 1, 0));
        }
    }
    fn row(&mut self, rows: &Rows, i: usize, y: i64) {
        let row = rows.draft.declarations().nth(i);
        let input = row.as_ref().is_some_and(|r| r.scalar.is_some());
        let field = rows.b.docket.edit.as_ref().filter(|e| e.row == i);
        let mut line = rows.draft.source().lines().nth(i).unwrap_or("").to_owned();
        let mut range = row
            .as_ref()
            .filter(|_| rows.changed.contains(&i) || field.is_some())
            .and_then(|f| {
                f.scalar
                    .as_ref()
                    .map(|r| r.start - f.block.start..r.end - f.block.start)
            });
        if let Some((j, text, _)) = &rows.b.transform.field
            && i == *j
            && let Some(r) = range.as_mut()
        {
            line.replace_range(r.clone(), text);
            r.end = r.start + text.len();
        }
        if field.is_some() {
            self.rect([9, y, WIDTH - 9, y + ROW - 1], 0xd6ebe4)
        }
        let wrap = field.is_none() && !input && line.contains('=');
        if wrap {
            let (title, body) = line.split_once('=').unwrap_or_default();
            self.text((16, y + 17), &self.fit(title.trim_end(), 185), (14, 10, 0));
            self.text(
                (16, y + 35),
                &self.fit(&format!("= {}", body.trim()), 310),
                (14, 10, 0),
            );
        } else if field.is_none() && range.is_none() {
            self.text((16, y + 19), &self.fit(&line, 225), (14, 10, 0));
        } else {
            self.source(y + 19, &line, (range, field));
        }

        if field.is_none() && input && rows.b.docket_access() == Access::Normal {
            self.controls(y, rows);
        }
        if let Some(answer) = rows.answer(i, field) {
            let (x, baseline, w) = match wrap {
                true => (206, y + 17, 124),
                false => (17, y + 37, 310),
            };
            self.text(
                (x, baseline),
                &self.fit(&format!("= {answer}"), w),
                (13, 3, 1),
            );
        }
        self.rect([13, y + ROW - 1, WIDTH - 12, y + ROW], 0xd9e5e2);
    }
    fn controls(&mut self, y: i64, rows: &Rows) {
        self.rect(
            [246, y, WIDTH, y + ROW - 1],
            if rows.active { 0xe5f3ed } else { 0xffffff },
        );
        if rows.custom {
            self.button((247, y + 7), 33, "Edit");
        }
        self.button((283, y + 7), 28, "−");
        self.button((314, y + 7), 27, "+");
    }
}
struct Rows<'a, 'b> {
    b: &'a Book<'b>,
    custom: bool,
    active: bool,
    changed: Vec<usize>,
    draft: &'a Draft,
    pending: Option<&'a Draft>,
    valid: bool,
}
impl Rows<'_, '_> {
    fn answer(&self, i: usize, field: Option<&Entry>) -> Option<String> {
        if !self.valid || field.is_some_and(|e| e.line && e.text.trim().is_empty()) {
            return None;
        }
        let values = self.pending.unwrap_or(self.draft);
        // A private deletion shifts every later index. Resolve unchanged rows
        // by their handles in the new scope, never by their previous IDs.

        let f = if field.is_some() {
            values.declarations().nth(i)?
        } else {
            let old = self.draft.declarations().nth(i)?;
            values.declarations().find(|new| new.name == old.name)?
        };
        if f.scalar.is_some() {
            return None;
        }
        Some(values.trial().get(f.id)?.amount.spelling())
    }
}
impl Entry {
    fn project(&self, text: &mut String, live: Option<Range<usize>>) -> Range<usize> {
        let range = if self.line {
            0..text.len()
        } else {
            live.unwrap_or(0..text.len())
        };
        text.replace_range(range.clone(), &self.text);
        let mut end = range.start + self.text.len();
        if !self.replace {
            text.insert(range.start + self.cursor, '|');
            end += 1;
        }

        range.start..end
    }
}
impl Book<'_> {
    pub(in crate::book) fn docket_outline(&self, v: View, out: &mut [u32]) {
        if let Some(edit) = &self.docket.edit
            && self.origin().is_ok_and(|o| o == edit.origin)
            && let Ok((_, it)) = edit.proposal()
        {
            outline((v, out), it.rect, it.angle, 0x0b987b);
        }
    }
    pub(in crate::book) fn draw_docket(&self, e: &Editor, v: View, out: &mut [u32]) {
        if !self.docket.open {
            return;
        }
        let mut s = Surface {
            v,
            out,
            font: &e.font,
            x: i64::from(v.size.0) - WIDTH,
            h: i64::from(v.size.1 - bar::MAGAZINE_HEIGHT - bar::FOOT),
        };
        s.header(self);
        let Ok(mut o) = self.origin() else { return };
        let mut it = o.item();
        if let Some(drag) = &self.gesture {
            o.object.rect = drag.original;
        }
        if let Some(d) = &self.transform.drag
            && let [item] = d.trial.as_slice()
        {
            it = item.clone()
        }
        let mut changed = (0..5)
            .filter(|&i| spelling(&o.item(), i) != spelling(&it, i))
            .collect::<Vec<_>>();
        if let Some((i, _, _)) = &self.transform.field {
            changed.push(*i)
        }
        if let Some(edit) = &self.docket.edit
            && edit.origin != o
        {
            s.text(
                (16, 130),
                "Selection changed. Press Esc to cancel.",
                (13, 10, 1),
            );
            return;
        }
        let source = visual_source(&o, &it).and_then(|source| {
            placement(&read(&source)?, it.key.clone())?;
            Ok(source)
        });
        let msg = source.as_ref().err().cloned();
        let text = source.unwrap_or_else(|_| o.source());
        let result = s.draw(self, (o, text), changed);
        if let Some(error) = msg.or(result.err()) {
            s.rect([4, s.h - 84, WIDTH, s.h], 0xf7faf9);
            s.text(
                (12, s.h - 52),
                &error.chars().take(48).collect::<String>(),
                (13, 10, 1),
            );
        }
    }
}

fn idle_hint(scroll: bool, custom: bool) -> &'static str {
    match (scroll, custom) {
        (true, _) => "Scroll for more definitions.",
        (_, true) => "Edit changes a line. Flow adds an example.",
        _ => "Use the minus and plus buttons to adjust.",
    }
}
