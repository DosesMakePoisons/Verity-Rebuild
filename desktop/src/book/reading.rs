//! A story reads once, at its first visible frame. Keep its paragraphs together.
use super::*;
use fields::Role;
#[cfg(test)]
mod tests;

pub(super) fn escape(s: &str) -> R<String> {
    if s.chars()
        .any(|c| !matches!(c,'\t'|'\n'|'\r'|' '..='\u{d7ff}'|'\u{e000}'..='\u{fffd}'|'\u{10000}'..))
    {
        return Err("Text contains a character XML cannot represent".into());
    }
    Ok(s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\r', "&#13;"))
}

const START: &str = r#"<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" lang="en" xml:lang="en">
<head><meta charset="utf-8"/><title>Verity reading edition</title>
<style>
body{max-width:42em;margin:2em auto;padding:0 5%;line-height:1.55;color:#15333a;background:white}
h1,h2,h3,figcaption,label{font-family:sans-serif}
p,pre,td,th{white-space:pre-wrap;overflow-wrap:anywhere}
a,output{color:#06695b}figure,aside{margin:1em 0;padding:1em;background:#eef6f5}
input,button{font:inherit}th,td{padding:.25em;text-align:left;border-bottom:1px solid #b8cdca}
header{font:bold .8em sans-serif;letter-spacing:.16em;color:#08695f;border-bottom:2px solid;padding-bottom:.7em}
h1{line-height:1.15;margin:.6em 0} p:empty{display:none}
table,.detail{break-inside:avoid}table{width:100%;border-collapse:collapse}caption{text-align:left;font:bold 1.15em sans-serif;margin-bottom:.5em}
.plot{display:block;position:relative;min-width:5em}
.zero{position:absolute;height:100%;border-left:1px solid currentColor}
.bar{display:block;height:.8em;background:#107067;print-color-adjust:exact}
@media print{body{margin:1em auto;font-size:11pt}}
@media print{aside[data-control]{display:none} .detail{print-color-adjust:exact}}
</style></head><body><main>
"#;

const CONTROL: &str = r#"<script>
for (const box of document.querySelectorAll('aside[data-control]')) {
  const input = box.querySelector('input');
  let displayed = input.defaultValue;
  function show(value) {
    for (const field of document.querySelectorAll('output[data-mm]')) {
      if (field.dataset.mm === box.dataset.control) field.textContent = value + ' mm';
    }
  }
  function update() {
    const value = input.value;
    const valid = /^[1-9][0-9]{0,9}$/.test(value) ? 4294967295 >= Number(value) : false;
    box.querySelector('small').hidden = valid;
    input.setAttribute('aria-invalid', String(!valid));
    if (!valid) return;
    displayed = value;
    show(value);
  }
  window.addEventListener('beforeprint', () => show(input.defaultValue));
  window.addEventListener('afterprint', () => show(displayed));
  input.addEventListener('input', update);
  box.querySelector('button').addEventListener('click', () => {
    input.value = input.defaultValue;
    update();
  });
  box.hidden = false;
}
</script>"#;

fn control(name: &str, n: u32) -> String {
    format!(
        r#"<aside hidden="hidden" data-control="{name}">
<label>Try a different {name} (mm) <input type="text" inputmode="numeric" value="{n}"/></label>
<button type="button">Reset</button>
<small hidden="hidden" role="alert">Enter whole millimetres from 1 to 4294967295.</small>
<p>Changes apply only to this reading. Printing uses the saved value.</p></aside>"#
    )
}

fn running_field(role: Option<&Role>) -> bool {
    matches!(
        role,
        Some(
            Role::Number(_)
                | Role::Running
                | Role::Reference(_, true)
                | Role::Paragraph(_, _, true)
        )
    )
}
impl Book<'_> {
    pub(crate) fn reading_xhtml(&mut self, editor: &Editor, interactive: bool) -> R<String> {
        self.reading_range(editor, interactive, 0..self.order.len(), None)
    }
    pub(super) fn reading_range(
        &mut self,
        editor: &Editor,
        interactive: bool,
        range: std::ops::Range<usize>,
        title: Option<&str>,
    ) -> R<String> {
        self.publish(editor)?;
        self.check_overflow()?;
        let mut body = String::from(START);
        let mut controls = BTreeMap::new();
        let pages = self
            .order
            .get(range)
            .filter(|x| !x.is_empty())
            .ok_or("Invalid page range")?;
        if let Some(name) = title {
            body = body.replace("Verity reading edition", name);
            body.push_str(&format!(
                "<header>VERITY · READING EDITION</header><h1>{name}</h1>"
            ));
        }
        self.check_reading_range(pages)?;
        for &page in pages {
            let mut blocks = vec![];
            for (i, t) in self.doc.stories.iter().enumerate() {
                let Some(f) = t.frames.iter().find(|f| self.order.contains(&f.page)) else {
                    continue;
                };
                if f.page == page {
                    if title.is_some() && running_field(self.role(t)) {
                        continue;
                    }
                    let block = self.read_story(i, &mut controls)?;
                    blocks.push(((f.rect[1], f.rect[0]), block));
                }
            }
            for obj in &self.doc.pages[page].objects {
                blocks.push(((obj.rect[1], obj.rect[0]), self.read_object(obj)?));
            }
            blocks.sort_by_key(|(position, _)| *position);
            for (_, block) in blocks {
                body.push_str(&block);
                body.push('\n');
            }
        }
        if interactive && !controls.is_empty() {
            for (name, n) in controls {
                body.push_str(&control(&name, n));
            }
            body.push_str(CONTROL);
        }
        body.push_str("</main></body></html>");
        Ok(body)
    }

    fn check_reading_range(&self, pages: &[usize]) -> R<()> {
        self.check_reading_parts(pages)?;
        if pages.len() == self.order.len() {
            return Ok(());
        }
        for story in &self.doc.stories {
            if !story.frames.iter().any(|f| pages.contains(&f.page)) {
                continue;
            }
            if story
                .frames
                .iter()
                .any(|f| self.order.contains(&f.page) && !pages.contains(&f.page))
            {
                return Err("Include the entire linked story".into());
            }
            if let Some(Role::Equation(id)) = self.role(story)
                && !pages
                    .iter()
                    .any(|&p| self.doc.pages[p].equation_ids().any(|k| k == *id))
            {
                return Err("Include the referenced equation".into());
            }
        }
        Ok(())
    }
    fn read_story(&self, i: usize, controls: &mut BTreeMap<String, u32>) -> R<String> {
        let t = &self.doc.stories[i];
        match self.role(t) {
            Some(Role::Equation(target)) => {
                let n = self.equation_number(target)?;
                return Ok(format!(r##"<p><a href="#eq-{n}">Equation {n}</a></p>"##));
            }
            Some(Role::Measurement(name)) => {
                // The native reader validates names as ASCII identifiers.
                let n = ok(verity_door::measure::read(&self.optional, name))?
                    .ok_or("Missing named measurement")?;
                controls.insert(name.clone(), n);
                return Ok(format!(
                    r#"<p>{name} <output data-mm="{name}">{n} mm</output></p>"#
                ));
            }
            _ => {}
        }
        let mut text = t.clone();
        if let Some(field) = self.field(i)? {
            field.snapshot(&mut text)?;
        }
        let levels = self.doc.pages[t.frames[0].page].levels.get(&t.id);
        let mut out = String::new();
        for (j, p) in text.paragraphs.iter().enumerate() {
            let level = t
                .paragraphs
                .get(j)
                .and_then(|row| levels?.get(&row.serial))
                .copied()
                .or(self.level(t));
            let tag = match level {
                Some(1) => "h1",
                Some(2) => "h2",
                Some(3) => "h3",
                _ => "p",
            };
            out.push_str(&format!("<{tag}>{}</{tag}>", escape(&p.text)?));
        }
        Ok(out)
    }

    fn read_object(&self, obj: &Object) -> R<String> {
        let detail = self.detail_length(obj)?;
        let Some(part) = &obj.insert else {
            let Some(info) = self.info(obj) else {
                return Ok(String::new());
            };
            let caption = obj.caption_text(info);
            let label = if caption.is_empty() {
                obj.title()
            } else {
                caption
            };
            if let Some(mm) = detail {
                // Keep both viewport dimensions on whole CSS pixels (240 by 24).
                // A fractional viewport can shrink the 1:50 mark during printing.
                return Ok(format!(
                    r##"<figure class="detail"><svg xmlns="http://www.w3.org/2000/svg" width="63.5mm" height="6.35mm" viewBox="0 0 3175 317.5"><title>Detail at 1:50</title><rect width="{mm}" height="250" fill="#107067"/></svg><figcaption>{} · {mm} mm at 1:50</figcaption></figure>"##,
                    escape(&label)?
                ));
            }
            return Ok(format!(
                "<figure><figcaption>{}</figcaption></figure>",
                escape(&label)?
            ));
        };
        let Some((kind, source, header)) = part.reading_source() else {
            return Ok(String::new());
        };
        let code = escape(source)?;
        match kind {
            "Equation" => {
                let n = self.equation_number(&obj.id)?;
                Ok(format!(
                    r#"<figure id="eq-{n}"><figcaption>Equation {n}</figcaption><code>{code}</code></figure>"#
                ))
            }
            "Code" => Ok(format!("<pre><code>{code}</code></pre>")),
            "Callout" => Ok(format!("<aside>{code}</aside>")),
            "Graph" | "Table" => {
                let cells = part.reading_cells()?;
                reading_table(kind, &cells, header, kind == "Graph" && part.is_bar())
            }
            _ => Err("Unknown reading block".into()),
        }
    }
}

// Use the same column and numeric limits as the print chart. Only the marks
// use floating point. Readers always get the original resolved cell strings.
fn graph_bars(rows: &[Vec<String>]) -> R<Vec<String>> {
    if !(1..=100).contains(&rows.len()) {
        return Err("Plot 1 to 100 data rows".into());
    }
    let values = rows
        .iter()
        .map(|row| {
            row.get(1)
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|n| n.is_finite() && n.abs() < 1e12)
                .ok_or("Enter numeric values in column B")
        })
        .collect::<Result<Vec<_>, _>>()?;
    let low = values.iter().copied().fold(0., f64::min);
    let high = values.iter().copied().fold(0., f64::max);
    let span = (high - low).max(1e-15);
    let zero = (0. - low) / span * 100.;
    Ok(values.into_iter().map(|n| {
        let left = (n.min(0.) - low) / span * 100.;
        let width = n.abs() / span * 100.;
        format!(
            r#"<td aria-hidden="true"><span class="plot"><span class="zero" style="left:{zero:.3}%"></span><span class="bar" style="width:{width:.3}%;margin-left:{left:.3}%"></span></span></td>"#
        )
    }).collect())
}

fn reading_table(kind: &str, cells: &[Vec<String>], header: bool, bar: bool) -> R<String> {
    let mut out = format!("<table><caption>{kind} data</caption>");
    let mut bars = if bar {
        let data = cells
            .get(usize::from(header)..)
            .ok_or("Missing graph header")?;
        graph_bars(data)?.into_iter()
    } else {
        Vec::new().into_iter()
    };
    for (j, row) in cells.iter().enumerate() {
        let heading = j == 0 && header;
        out.push_str("<tr>");
        for cell in row {
            let text = escape(cell)?;
            if heading {
                out.push_str(&format!(r#"<th scope="col">{text}</th>"#));
            } else {
                out.push_str(&format!("<td>{text}</td>"));
            }
        }
        if bar && heading {
            out.push_str(r#"<th aria-hidden="true">Relative value</th>"#);
        } else if let Some(mark) = bars.next() {
            out.push_str(&mark);
        }
        out.push_str("</tr>");
    }
    out.push_str("</table>");
    Ok(out)
}
