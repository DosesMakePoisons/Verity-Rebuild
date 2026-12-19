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

fn append_controls(body: &mut String, controls: BTreeMap<String, u32>) {
    if controls.is_empty() {
        return;
    }
    for (name, n) in controls {
        body.push_str(&control(&name, n));
    }
    body.push_str(CONTROL);
}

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
pub(super) struct Edition<'a> {
    pub(super) pages: std::ops::Range<usize>,
    pub(super) title: Option<&'a str>,
}

impl Book<'_> {
    pub(crate) fn reading_xhtml(&mut self, editor: &Editor, interactive: bool) -> R<String> {
        self.reading_range(
            editor,
            interactive,
            Edition {
                pages: 0..self.order.len(),
                title: None,
            },
        )
    }
    pub(super) fn reading_range(
        &mut self,
        editor: &Editor,
        interactive: bool,
        Edition {
            pages: range,
            title,
        }: Edition<'_>,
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
            body.push_str(&self.read_page(page, title.is_some(), &mut controls)?);
        }
        if interactive {
            append_controls(&mut body, controls);
        }
        body.push_str("</main></body></html>");
        Ok(body)
    }

    fn reading_frame<'s>(
        &self,
        story: &'s Text,
        page: usize,
        omit_running: bool,
    ) -> Option<&'s Room> {
        let first = story.frames.iter().find(|f| self.order.contains(&f.page))?;
        (first.page == page && !(omit_running && running_field(self.role(story)))).then_some(first)
    }

    fn read_page(
        &self,
        page: usize,
        omit_running: bool,
        controls: &mut BTreeMap<String, u32>,
    ) -> R<String> {
        let mut blocks = vec![];
        let starts = self
            .doc
            .stories
            .iter()
            .enumerate()
            .filter_map(|(i, story)| {
                self.reading_frame(story, page, omit_running)
                    .map(|frame| (i, frame))
            });
        for (i, frame) in starts {
            blocks.push((
                (frame.rect[1], frame.rect[0]),
                self.read_story(i, controls)?,
            ));
        }
        for obj in &self.doc.pages[page].objects {
            blocks.push(((obj.rect[1], obj.rect[0]), self.read_object(obj)?));
        }
        blocks.sort_by_key(|(position, _)| *position);
        let mut text = String::new();
        for (_, block) in blocks {
            text.push_str(&block);
            text.push('\n');
        }
        Ok(text)
    }

    fn check_reading_range(&self, pages: &[usize]) -> R<()> {
        self.check_reading_parts(pages)?;
        if pages.len() == self.order.len() {
            return Ok(());
        }
        for story in &self.doc.stories {
            self.check_story_range(story, pages)?;
        }
        Ok(())
    }

    fn check_story_range(&self, story: &Text, pages: &[usize]) -> R<()> {
        if !story.frames.iter().any(|f| pages.contains(&f.page)) {
            return Ok(());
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

    fn read_figure(&self, obj: &Object, detail: Option<u32>) -> R<String> {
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
        Ok(format!(
            "<figure><figcaption>{}</figcaption></figure>",
            escape(&label)?
        ))
    }

    fn read_object(&self, obj: &Object) -> R<String> {
        let detail = self.detail_length(obj)?;
        let Some(part) = &obj.insert else {
            return self.read_figure(obj, detail);
        };
        let Some((kind, source)) = part.reading_source() else {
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
            "Graph" | "Table" => reading_table(
                kind,
                &part.reading_grid()?,
                kind == "Graph" && part.is_bar(),
            ),
            _ => Err("Unknown reading block".into()),
        }
    }
}

// Use the same column and numeric limits as the print chart. Only the marks
// use floating point. Readers always get the original resolved cell strings.
fn graph_bars(grid: &insert::Grid) -> R<Vec<String>> {
    let scale = grid.scale()?;
    let zero = scale.left_fraction(0.) * 100.;
    Ok(scale.marks.iter().map(|&n| {
        let left = scale.left_fraction(n.min(0.)) * 100.;
        let width = scale.width_fraction(n) * 100.;
        format!(
            r#"<td aria-hidden="true"><span class="plot"><span class="zero" style="left:{zero:.3}%"></span><span class="bar" style="width:{width:.3}%;margin-left:{left:.3}%"></span></span></td>"#
        )
    }).collect())
}

fn append_cells(out: &mut String, row: &[String], heading: bool) -> R<()> {
    for cell in row {
        let text = escape(cell)?;
        if heading {
            out.push_str(&format!(r#"<th scope="col">{text}</th>"#));
        } else {
            out.push_str(&format!("<td>{text}</td>"));
        }
    }
    Ok(())
}

pub(super) fn data_proof(grids: &[insert::Grid]) -> R<String> {
    let mut body = START.replace("Verity reading edition", "Docket values");
    body.push_str("<h1>Docket values</h1>");
    for grid in grids {
        body.push_str(&reading_table("Graph", grid, true)?);
    }
    Ok(format!("{body}</main></body></html>"))
}

fn reading_table(kind: &str, grid: &insert::Grid, bar: bool) -> R<String> {
    let caption = if let Some(series) = grid.series() {
        let unit = series.unit().symbol();
        match unit.as_str() {
            "Pa" => "Pressure (Pa)".into(),
            "kg/m³" => "Density (kg/m³)".into(),
            "m/s" => "Speed (m/s)".into(),
            "" => "Unitless values".into(),
            _ => format!("Values in {unit}"),
        }
    } else {
        format!("{kind} data")
    };
    let mut out = format!("<table><caption>{}</caption>", escape(&caption)?);
    let mut bars = if bar {
        graph_bars(grid)?.into_iter()
    } else {
        Vec::new().into_iter()
    };
    for (j, row) in grid.cells().iter().enumerate() {
        let heading = j == 0 && grid.header();
        out.push_str("<tr>");
        append_cells(&mut out, row, heading)?;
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
