//! Isolated Typst input with embedded fonts and no external file access.
use super::*;
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::FontBook;
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_kit::fonts::{self, FontStore};
use typst_layout::PagedDocument;
struct Local {
    lib: LazyHash<Library>,
    fonts: FontStore,
    src: Source,
}
impl World for Local {
    fn library(&self) -> &LazyHash<Library> {
        &self.lib
    }
    fn book(&self) -> &LazyHash<FontBook> {
        self.fonts.book()
    }
    fn main(&self) -> FileId {
        self.src.id()
    }
    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main() {
            Ok(self.src.clone())
        } else {
            Err(FileError::AccessDenied)
        }
    }
    fn file(&self, _: FileId) -> FileResult<Bytes> {
        Err(FileError::AccessDenied)
    }
    fn font(&self, i: usize) -> Option<typst::text::Font> {
        self.fonts.font(i)
    }
    fn today(&self, _: Option<Duration>) -> Option<Datetime> {
        None
    }
}
pub(super) struct Print {
    pub png: Vec<u8>,
    pub h: i64,
}
pub(super) fn compose(m: &Model) -> R<Vec<Print>> {
    m.check()?;
    render(checked_markup(m, &Grid::legacy(m)?)?)
}

pub(super) fn render(src: String) -> R<Vec<Print>> {
    let mut fonts = FontStore::new();
    for f in fonts::embedded() {
        fonts.push(f);
    }
    let id = RootedPath::new(
        VirtualRoot::Project,
        VirtualPath::new("insert.typ").unwrap(),
    )
    .intern();
    let world = Local {
        src: Source::new(id, src),
        fonts,
        lib: LazyHash::new(Library::default()),
    };
    let doc = typst::compile::<PagedDocument>(&world)
        .output
        .map_err(|d| format!("Typst / {}", d[0].message))?;
    if doc.pages().len() > 24 {
        return Err("Split into sections of at most 24 pages".into());
    }
    doc.pages()
        .iter()
        .map(|p| {
            let pix = typst_render::render(
                p,
                &typst_render::RenderOptions {
                    pixel_per_pt: 3.0.into(),
                    ..Default::default()
                },
            );
            let (w, h) = (pix.width(), pix.height());
            let mut image =
                image::RgbaImage::from_raw(w, h, pix.take()).ok_or("Invalid Typst output")?;
            let bottom = image
                .rows()
                .rposition(|mut row| row.any(|px| px[3] != 0))
                .ok_or("Empty insert")? as u32
                + 1;
            let cropped = image::imageops::crop(&mut image, 0, 0, w, bottom).to_image();
            let mut data = std::io::Cursor::new(vec![]);
            ok(cropped.write_to(&mut data, image::ImageFormat::Png))?;
            Ok(Print {
                png: data.into_inner(),
                h: i64::from(bottom.div_ceil(3)),
            })
        })
        .collect()
}
fn math(s: &str) -> R<String> {
    if s.is_empty()
        || s.len() > 512
        || s.contains(['#', '$', '\\', '\x60', '{', '}'])
        || s.contains("//")
        || s.contains("/*")
    {
        return Err("Use math shorthand, e.g. sqrt(2) + x^2".into());
    }
    Ok(format!("$ {s} $"))
}
fn content(s: &str) -> R<String> {
    if let Some(eq) = s.strip_prefix('$').and_then(|v| v.strip_suffix('$')) {
        return math(eq);
    }
    Ok(format!("#text({s:?})"))
}
fn cell(m: &Model, s: &str, (y, x): (usize, usize)) -> R<String> {
    let mut span = String::new();
    if let Some(&[r, c, h, w]) = m
        .merges
        .iter()
        .find(|&&[r, c, h, w]| (r..r + h).contains(&y) && (c..c + w).contains(&x))
    {
        if (r, c) != (y, x) {
            return Ok(String::new());
        }
        span = format!("colspan:{w},rowspan:{h},");
    }
    let text = content(s)?;
    if m.header && y == 0 {
        return Ok(format!(
            "table.cell({span}fill:rgb(\"{}\"))[#set text(fill:white,weight:\"bold\");{text}],",
            m.color
        ));
    }
    let fill = if y % 2 == 1 { "ffffff" } else { "eef5f4" };
    Ok(format!("table.cell({span}fill:rgb(\"{fill}\"))[{text}],"))
}
fn table(m: &Model, data: &[Vec<String>]) -> R<String> {
    let widths = m
        .widths
        .iter()
        .map(|w| format!("{w}fr,"))
        .collect::<String>();
    let stroke = if m.borders {
        "0.5pt + rgb(\"a9bfc2\")"
    } else {
        "none"
    };
    let mut code = format!(
        "#table(columns:({widths}),inset:{}pt,stroke:{stroke},",
        m.padding
    );
    for (y, row) in data.iter().enumerate() {
        let cells = row
            .iter()
            .enumerate()
            .map(|(x, s)| cell(m, s, (y, x)))
            .collect::<R<String>>()?;
        if y == 0 && m.header {
            code.push_str(&format!("table.header(repeat:true,{cells}),"))
        } else {
            code.push_str(&cells)
        }
    }
    code.push(')');
    Ok(code)
}
// The renderer uses the model's colours, widths and merges for these cells.
pub(super) fn markup(m: &Model, grid: &Grid) -> R<String> {
    m.check()?;
    checked_markup(m, grid)
}

// Both callers validate the model before resolving or drawing cells.
fn checked_markup(m: &Model, grid: &Grid) -> R<String> {
    if grid.header() != m.header
        || grid.cells().len() != m.rows.len()
        || grid.cells().iter().any(|row| row.len() != m.widths.len())
    {
        return Err("The table layout does not match its data.".into());
    }
    let mut code = format!(
        "#set page(width:552pt,height:710pt,margin:0pt,fill:none)\n#set text(size:{}pt,fill:rgb(\"14373e\"))\n#set par(leading:0.5em)\n",
        m.size
    );
    let data = grid.cells();
    let body = match m.kind.as_str() {
        "Table" => table(m, data)?,
        "Equation" => format!(
            "#block(width:100%,fill:white,inset:9pt)[{}]",
            math(m.code.trim())?
        ),
        "Code" => format!(
            "#block(width:100%,fill:white,inset:9pt)[#raw({:?},block:true)]",
            m.code
        ),
        "Callout" => format!(
            "#block(width:100%,inset:14pt,fill:rgb(\"e5f4ee\"),stroke:(left:4pt + rgb(\"{}\")))[#text({:?})]",
            m.color, m.code
        ),
        "Graph" if m.show_data => format!("{}\n#v(12pt)\n{}", chart(m, grid)?, table(m, data)?),
        "Graph" => chart(m, grid)?,
        _ => return Err("Unknown insert".into()),
    };
    code.push_str(&body);
    Ok(code)
}

fn chart(m: &Model, grid: &Grid) -> R<String> {
    let scale = grid.scale()?;
    let values = &scale.marks;
    let y = |n: f64| 25. + scale.top_fraction(n) * 160.;
    let dx = 514. / values.len() as f64;
    let mut code =
        String::from("#block(width:552pt,height:228pt,fill:white)[\n#set text(size:10pt)\n");
    code.push_str(&format!(
        "#place(top+left,dy:{}pt,line(length:540pt,stroke:0.6pt + rgb(\"a9bfc2\")))\n",
        y(0.)
    ));
    let mut last = None;
    for (i, (row, n)) in grid.data().iter().zip(values).enumerate() {
        let label = &row[0];
        let x = 18. + dx * (0.5 + i as f64);
        let t = y(*n);
        let c = &m.color;
        if let Some((u, v)) = last
            && m.chart == "Line"
        {
            code.push_str(&format!("#place(top+left,line(start:({u}pt,{v}pt),end:({x}pt,{t}pt),stroke:2pt+rgb(\"{c}\")))\n"))
        }
        if m.chart == "Bar" {
            code.push_str(&format!(
                "#place(top+left,dx:{}pt,dy:{}pt,rect(width:{}pt,height:{}pt,fill:rgb(\"{c}\")))\n",
                x - dx * 0.32,
                t.min(y(0.)),
                dx * 0.64,
                (t - y(0.)).abs()
            ))
        } else {
            code.push_str(&format!(
                "#place(top+left,dx:{}pt,dy:{}pt,circle(radius:3pt,fill:rgb(\"{c}\")))\n",
                x - 3.,
                t - 3.
            ))
        }
        last = Some((x, t));
        if grid.series().is_some() {
            code.push_str(&data_labels((label, &row[1]), (x, dx), (t, *n)));
        } else if i % values.len().div_ceil(10) == 0 {
            code.push_str(&format!("#place(top+left,dx:{}pt,dy:198pt,text({:?}))\n#place(top+left,dx:{}pt,dy:{}pt,text(\"{n:.3}\"))\n",x-12.,label.chars().take(9).collect::<String>(),x-9.,t-16.))
        }
    }
    code.push(']');
    Ok(code)
}

fn data_labels(
    (label, caption): (&str, &str),
    (center, dx): (f64, f64),
    (top, value): (f64, f64),
) -> String {
    // Long names and exact fractions stay intact in the accompanying table.
    // Skip a label when it could obscure another mark.
    let width = dx - 3.;
    let x = center - width / 2.;
    let caption_y = if value < 0. { top + 2. } else { top - 16. };
    let place = |text: &str, y: f64| {
        let size = if text.chars().count() as f64 * 6. > width {
            7
        } else {
            10
        };
        format!(
            "#place(top+left,dx:{x}pt,dy:{y}pt,block(width:{width}pt)[#set text(size:{size}pt)\n#context {{ let label = [#text({text:?})]\nif measure(label).width <= {width}pt {{ align(center, label) }} }}])\n"
        )
    };
    format!("{}{}", place(label, 198.), place(caption, caption_y))
}
