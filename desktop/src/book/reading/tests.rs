use super::*;
use verity_door::measure::{Change, review};

fn revise(path: &Path, value: &str) -> R<()> {
    let change = Change {
        name: "span",
        value,
        actor: "Bench",
    };
    let preview = ok(review(path, change, None))?;
    let token = preview
        .lines()
        .last()
        .and_then(|line| line.strip_prefix("confirm\t"))
        .ok_or("Missing preview")?;
    ok(review(path, change, Some(token)))?;
    Ok(())
}

fn sample(path: &Path) -> R<()> {
    let cap = capture()?;
    let mut a = regression::issue(&cap)?;
    a.book.as_mut().unwrap().write(&a.editor, path)?;
    drop(a);
    revise(path, "2000")?;
    let mut a = regression::issue(&cap)?;
    let (b, e) = Book::load(&cap, Some(path.to_owned()))?;
    a.book = Some(b);
    a.editor = e;
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_mut().unwrap();
    b.install(&a.editor, insert::Model::new("Equation"), uid())?;
    let target = b.work.doc.pages[b.page]
        .equation_ids()
        .next()
        .ok_or("Missing equation")?;
    let equation = fields::Action::Equation(fingerprint(target.as_bytes()));
    a.execute(workspace::Do::AddText)?;
    a.assign(equation)?;
    for _ in 0..2 {
        a.page_action(pages::Action::Add)?;
        a.execute(workspace::Do::AddText)?;
        a.assign(fields::Action::Measurement(fingerprint(b"span")))?;
    }
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_mut().unwrap();
    let page = b.page;
    b.detail(
        &a.editor,
        detail::Placement::Place(page),
        include_str!("../../../samples/detail.dxf").into(),
    )?;
    let picture = b.work.doc.pages[page].objects.last_mut().unwrap();
    picture.rect[0] += 12;
    picture.photo = assets::Photo::new("Deck_section_A.dxf".into());
    picture.photo.caption = assets::Caption::Title;
    b.publish(&a.editor)?;
    graph_revision(&mut a, path)
}

// These two plain CSV files are the complete, numeric output of one notebook cell.
// Reproduce them with Python, then set VERITY_NOTEBOOK_CSV to their directory.
const CELL: &str = r"import csv
rho = 1000
for edition, speeds in [('first', (1, 2, 3)), ('revised', (1, 2, 4))]:
    with open(edition + '.csv', 'w', newline='', encoding='utf-8') as stream:
        rows = csv.writer(stream, lineterminator='\n')
        rows.writerow(['Speed (m/s)', 'Dynamic pressure (Pa)'])
        for v in speeds:
            rows.writerow([v, rho * v**2 // 2])
";
const FIRST: &str = "Speed (m/s),Dynamic pressure (Pa)\n1,500\n2,2000\n3,4500\n";
const REVISED: &str = "Speed (m/s),Dynamic pressure (Pa)\n1,500\n2,2000\n4,8000\n";

fn notebook_graph(edition: &str, expected: &str) -> R<insert::Model> {
    let file = format!("{edition}.csv");
    let csv = if let Some(dir) = std::env::var_os("VERITY_NOTEBOOK_CSV") {
        ok(fs::read_to_string(PathBuf::from(dir).join(&file)))?
    } else {
        expected.to_owned()
    };
    assert_eq!(csv, expected);
    let mut graph = insert::Model::new("Graph");
    graph.rows = csv
        .lines()
        .map(|line| line.split(',').map(String::from).collect())
        .collect();
    if let Some(dir) = std::env::var_os("VERITY_TRIAL_PROOFS") {
        let rows = graph
            .rows
            .iter()
            .map(|row| row.join(","))
            .collect::<Vec<_>>()
            .join("\n");
        let exported = format!("{rows}\n");
        assert_eq!(csv, exported);
        ok(fs::write(PathBuf::from(dir).join(file), exported))?;
    }
    Ok(graph)
}

fn graph_revision(a: &mut App, path: &Path) -> R<()> {
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_mut().unwrap();
    let group = uid();
    b.install(&a.editor, notebook_graph("first", FIRST)?, group.clone())?;
    let page = b.page;
    let prior = b.work.doc.pages[page]
        .objects
        .last()
        .ok_or("Missing graph")?
        .clone();
    b.write(&a.editor, path)?;
    let first = ok(fs::read(path))?;
    let text = b.reading_xhtml(&a.editor, false)?;
    assert!(text.contains("<td>3</td><td>4500</td>"));
    assert_eq!(text.matches(">2000 mm<").count(), 2);
    assert!(text.contains("Deck section A · 2000 mm at 1:50"));
    let cad = b.work.paging.order[4];
    let old = b.work.doc.pages[cad].objects.last().unwrap().clone();
    let revision = include_str!("../../../samples/revised.dxf");
    b.detail(&a.editor, detail::Placement::Revise(cad), revision.into())?;
    let revised = b.work.doc.pages[cad].objects.last().unwrap();
    assert_eq!(old.id, revised.id);
    assert_eq!(old.rect, revised.rect);
    assert!(old.photo == revised.photo);
    assert_ne!(old.asset, revised.asset);
    let mut changed = revised.clone();
    changed.rect[2] += 1;
    assert!(b.detail_length(&changed).is_err());
    changed.rect = old.rect;
    changed.asset = old.asset.clone();
    assert!(b.detail_length(&changed).is_err());
    let (key, state) = changed.extensions.iter_mut().next().unwrap();
    let old_source: serde_json::Value = ok(serde_json::from_str(&old.extensions[key]))?;
    let mut mixed: serde_json::Value = ok(serde_json::from_str(state))?;
    mixed["png"] = old_source["png"].clone();
    *state = ok(serde_json::to_string(&mixed))?;
    assert!(b.detail_length(&changed).is_err());
    b.edit_group(
        &a.editor,
        notebook_graph("revised", REVISED)?,
        group.clone(),
    )?;
    assert_eq!(b.work.insert_parts(&group), [(0, page)]);
    let current = b.work.doc.pages[page]
        .objects
        .last()
        .ok_or("Missing replacement")?;
    assert_eq!(current.id, prior.id);
    assert_eq!(current.rect, prior.rect);
    assert_ne!(current.asset, prior.asset);
    b.write(&a.editor, path)?;
    assert!(ok(fs::read(path))?.starts_with(&first));
    if let Some(dir) = std::env::var_os("VERITY_TRIAL_PROOFS") {
        let folder = PathBuf::from(dir);
        ok(fs::write(folder.join("reading-first.v11"), first))?;
        let notebook = serde_json::json!({
            "nbformat":4, "nbformat_minor":5,
            "metadata":{"kernelspec":{"name":"python3","display_name":"Python 3","language":"python"}},
            "cells":[{"cell_type":"code","id":"pressure","metadata":{},"source":CELL,
                "execution_count":null,"outputs":[]}]
        });
        ok(fs::write(
            folder.join("pressure.ipynb"),
            ok(serde_json::to_vec_pretty(&notebook))?,
        ))?;
    }
    Ok(())
}

#[test]
fn native_reading() -> R<()> {
    let folder =
        std::env::var_os("VERITY_TRIAL_PROOFS").map_or_else(std::env::temp_dir, PathBuf::from);
    let path = folder.join(format!("reading-{}.v11", uid()));
    sample(&path)?;
    revise(&path, "2400")?;
    let cap = capture()?;
    let (mut b, mut e) = Book::load(&cap, Some(path.clone()))?;
    let page = b.reading_xhtml(&e, false)?;
    assert!(!page.contains("<script") && !page.contains("<input"));
    assert!(page.contains(r#"<figure id="eq-1">"#));
    assert!(page.contains(r##"href="#eq-1">Equation 1</a>"##));
    assert!(page.contains("1/2 rho v^2"));
    assert_eq!(page.matches(">2400 mm<").count(), 2);
    assert!(!page.contains(">2000 mm<"));
    assert!(page.contains("Deck section A · 2500 mm at 1:50"));
    assert!(page.contains(r#"width="63.5mm" height="6.35mm" viewBox="0 0 3175 317.5""#));
    assert!(page.contains(r#"<rect width="2500" height="250""#));
    assert!(page.contains("<td>4</td><td>8000</td>"));
    assert!(!page.contains("<td>4500</td>"));
    b.object_history(&mut e, false)?;
    let prior = b.reading_xhtml(&e, false)?;
    assert!(prior.contains("<td>3</td><td>4500</td>"));
    assert!(!prior.contains("<td>8000</td>"));
    assert_eq!(prior.matches(">2400 mm<").count(), 2);
    b.object_history(&mut e, false)?;
    assert!(
        b.reading_xhtml(&e, false)?
            .contains("Deck section A · 2000 mm at 1:50")
    );
    b.object_history(&mut e, true)?;
    b.object_history(&mut e, true)?;
    assert_eq!(b.reading_xhtml(&e, false)?, page);
    let handout = b.reading_range(
        &e,
        false,
        Edition {
            pages: 1..6,
            title: Some("Lab &amp; paper"),
        },
    )?;
    assert!(handout.contains("<h1>Lab &amp; paper</h1>"));
    assert_eq!(handout.matches("class=\"bar\"").count(), 3);
    assert!(!handout.contains("Tideline"));
    assert!(
        b.reading_range(
            &e,
            false,
            Edition {
                pages: 0..usize::MAX,
                title: Some("Invalid")
            }
        )
        .is_err()
    );
    let web = b.reading_xhtml(&e, true)?;
    assert_eq!(web.matches("<input").count(), 1);
    assert_eq!(web.matches(">2400 mm<").count(), 2);
    assert!(web.contains("<script>"));
    if std::env::var_os("VERITY_TRIAL_PROOFS").is_some() {
        ok(fs::write(folder.join("sample.xhtml"), web))?;
        ok(fs::write(folder.join("sample-static.xhtml"), page))?;
        ok(fs::File::create_new(folder.join("reading.v11")))?
            .write_all(&ok(fs::read(path))?)
            .map_err(|e| e.to_string())?;
    }
    b.work.optional.remove("optional/exchange/mm/span");
    assert!(b.reading_xhtml(&e, false).is_err());
    Ok(())
}

#[test]
fn xml_text() -> R<()> {
    assert_eq!(escape("<&>")?, "&lt;&amp;&gt;");
    assert!(escape("\0").is_err());
    Ok(())
}

#[test]
fn reading_range_requires_whole_table() -> R<()> {
    let cap = capture()?;
    let mut a = regression::issue(&cap)?;
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_mut().unwrap();
    let mut model = insert::Model::new("Table");
    model.rows.resize(85, model.rows[1].clone());
    let group = uid();
    b.install(&a.editor, model, group.clone())?;
    let parts = b.work.insert_parts(&group);
    assert!(parts.len() > 1);
    let first = b.work.rank(parts[0].1);
    let end = first + parts.len();
    for range in [first..first + 1, first + 1..end] {
        assert_eq!(
            b.reading_range(
                &a.editor,
                false,
                Edition {
                    pages: range,
                    title: Some("Table")
                }
            )
            .unwrap_err(),
            "Include the entire multi-page insert"
        );
    }
    let text = b.reading_range(
        &a.editor,
        true,
        Edition {
            pages: first..end,
            title: Some("Table"),
        },
    )?;
    assert_eq!(text.matches("<table>").count(), 1);
    assert_eq!(text.matches("<tr>").count(), 85);
    Ok(())
}

#[test]
fn reading_range_requires_equation_even_without_title() -> R<()> {
    let cap = capture()?;
    let mut a = regression::issue(&cap)?;
    a.page_action(pages::Action::Add)?;
    let b = a.book.as_mut().unwrap();
    b.install(&a.editor, insert::Model::new("Equation"), uid())?;
    let id = b.work.doc.pages[b.page].equation_ids().next().unwrap();
    let binding = fields::Action::Equation(fingerprint(id.as_bytes()));
    a.page_action(pages::Action::Add)?;
    a.execute(workspace::Do::AddText)?;
    a.assign(binding)?;
    let b = a.book.as_mut().unwrap();
    let last = b.work.rank(b.page);
    for title in [None, Some("Excerpt")] {
        assert_eq!(
            b.reading_range(
                &a.editor,
                true,
                Edition {
                    pages: last..last + 1,
                    title
                }
            )
            .unwrap_err(),
            "Include the referenced equation"
        );
    }
    let text = b.reading_range(
        &a.editor,
        false,
        Edition {
            pages: last - 1..last + 1,
            title: Some("Excerpt"),
        },
    )?;
    assert_eq!(text.matches(r##"href="#eq-1""##).count(), 1);
    assert_eq!(text.matches(r#"id="eq-1""#).count(), 1);
    Ok(())
}

#[test]
fn excerpt_omits_explicit_running_headers_but_keeps_references() {
    for running in [false, true] {
        assert_eq!(
            running_field(Some(&Role::Reference("heading".into(), running))),
            running
        );
        assert_eq!(
            running_field(Some(&Role::Paragraph("heading".into(), 7, running))),
            running
        );
    }
}

#[test]
fn x13_reading_bars_keep_signed_notebook_values() -> R<()> {
    let grid = |data: &[Vec<String>], header| insert::Grid::plain(data.to_vec(), header);
    let rows = [
        vec!["Trial".into(), "Change".into(), "Notes".into()],
        vec!["A".into(), "-1.50".into(), "a & b".into()],
        vec!["B".into(), "0".into(), String::new()],
        vec!["C".into(), "4.5e0".into(), String::new()],
    ];
    for header in [true, false] {
        let data = if header { &rows[..] } else { &rows[1..] };
        let html = reading_table("Graph", &grid(data, header), true)?;
        assert_eq!(html.contains(r#"<th scope="col">Change</th>"#), header);
        assert!(html.contains("<td>-1.50</td><td>a &amp; b</td>"));
        assert!(html.contains("<td>4.5e0</td>"));
        assert_eq!(
            html.matches(r#"class="zero" style="left:25.000%""#).count(),
            3
        );
        assert!(html.contains("width:25.000%;margin-left:0.000%"));
        assert!(html.contains("width:0.000%;margin-left:25.000%"));
        assert!(html.contains("width:75.000%;margin-left:25.000%"));
    }
    let plain = reading_table("Table", &grid(&rows, true), false)?;
    assert!(!plain.contains("class=\"bar\""));
    let zero = reading_table("Graph", &grid(&rows[2..3], false), true)?;
    assert!(zero.contains("width:0.000%;margin-left:0.000%"));
    for bad in ["NaN", "-inf", "1e12", ""] {
        assert!(
            graph_bars(&grid(&[vec!["A".into(), bad.into()]], false)).is_err(),
            "{bad}"
        );
    }
    Ok(())
}
