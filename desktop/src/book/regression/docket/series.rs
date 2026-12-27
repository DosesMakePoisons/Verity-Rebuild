//! The export is a snapshot. Only applying a Docket edit changes the publication.
use super::*;

fn proof(a: &App, dir: &Path, amount: &str) -> R<PathBuf> {
    let b = a.book.as_ref().ok_or("Book")?;
    let data = b.docket_data()?;
    let folder = data.write(dir)?;
    let html = ok(fs::read_to_string(folder.join("values.xhtml")))?;
    assert!(html.contains(&format!("<td>pressure</td><td>{amount}</td>")));
    assert!(html.contains("<td>reference</td><td>6000</td>"));
    assert!(html.contains("<title>Docket values</title>"));
    for caption in ["Pressure (Pa)", "Density (kg/m³)", "Speed (m/s)"] {
        assert!(html.contains(&format!("<caption>{caption}</caption>")));
    }
    assert!(html.contains("Value (Pa)"));
    assert!(html.contains("Value (kg/m³)"));
    assert!(html.contains("Value (m/s)"));
    assert_eq!(html.matches("<table>").count(), 3);
    assert_eq!(html.matches("class=\"bar\"").count(), 4);
    assert!(!html.contains("<script") && !html.contains("<td>width</td>"));
    Ok(folder)
}

#[test]
fn series_pressure_in_native_window() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    start(&mut a)?;
    assert!(key(&mut a, N::F9).is_err());
    panel(&mut a, 302, 62)?;
    panel(&mut a, 235, 61)?;
    type_in(&mut a, "value @reference = 6000 [Pa]")?;
    assert!(key(&mut a, N::F9).is_err());
    key(&mut a, N::Enter)?;
    let dir = transform_dir()?;
    let path = dir.join("series.v11");
    a.book.as_mut().unwrap().write(&a.editor, &path)?;
    let before = ok(fs::read(&path))?;
    let first = proof(&a, &dir, "4500")?;
    a.preview_screen(&dir.join("before.png"))?;
    assert!(!a.book.as_ref().unwrap().changes.dirty);
    row(&mut a, 6, 328)?;
    let next = proof(&a, &dir, "8000")?;
    a.preview_screen(&dir.join("docket.png"))?;
    let page = |folder: &Path, i: usize| ok(fs::read(folder.join(format!("page-{i}.png"))));
    assert!(page(&first, 1)? == page(&next, 1)?);
    assert!(page(&first, 2)? != page(&next, 2)?);
    assert!(page(&first, 3)? != page(&next, 3)?);
    shortcut(&mut a, "z")?;
    let undo = proof(&a, &dir, "4500")?;
    assert!(page(&first, 3)? == page(&undo, 3)?);
    shortcut(&mut a, "y")?;
    assert_eq!(result(&a, "@pressure")?, "8000");
    assert!(ok(fs::read(&path))? == before);
    println!(
        "Native series evidence {} / {}",
        first.display(),
        next.display()
    );
    Ok(())
}

#[test]
fn series_export_click_and_f9_report_the_same_invalid_value() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    start(&mut a)?;
    panel(&mut a, 235, 61)?;
    type_in(&mut a, "value @mass = 1000000000000 [kg]")?;
    key(&mut a, N::Enter)?;
    // Stop before opening the system folder picker.
    let message = key(&mut a, N::F9).expect_err("outside graph range");
    assert!(message.contains("mass"), "{message}");
    let y = i64::from(a.view.size.1) - 39;
    assert_eq!(panel(&mut a, 100, y), Err(message));
    Ok(())
}
