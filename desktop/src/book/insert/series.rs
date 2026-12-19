//! Render the selected asset's private value snapshot through the existing
//! insert and reading paths. The publication has no new stored representation.
use super::*;
use verity_document::{
    Identity,
    calculation::{SeriesError, Unit},
};
use verity_studio::code::bindings::Draft;

pub(in crate::book) struct DataProof {
    pages: Vec<typeset::Print>,
    reading: String,
}

fn grids(draft: &Draft, fields: usize) -> R<Vec<Grid>> {
    // Keep the first appearance of each dimension, then declaration order
    // within that dimension. A speed and a pressure cannot share an axis.
    let trial = draft.trial();
    let mut groups: Vec<(Unit, Vec<(Identity, String)>)> = vec![];
    for row in draft.declarations().skip(fields) {
        let unit = trial.get(row.id).ok_or("Missing Docket value")?.unit;
        let item = (row.id, row.name.trim_start_matches('@').to_owned());
        if let Some((_, rows)) = groups.iter_mut().find(|(u, _)| *u == unit) {
            rows.push(item);
        } else {
            groups.push((unit, vec![item]));
        }
    }
    if groups.is_empty() {
        return Err("Use Add or Flow to give this asset some values first.".into());
    }
    groups
        .into_iter()
        .map(|(_, rows)| {
            trial
                .series(rows)
                .map(Grid::bound)
                .map_err(|e| series_error(draft, e))
        })
        .collect()
}

fn series_error(draft: &Draft, error: SeriesError) -> String {
    let name = |id| {
        draft
            .declarations()
            .find(|r| r.id == id)
            .map_or("This value", |r| r.name)
    };
    match error {
        SeriesError::Range(id) => {
            format!("{} is too large or too precise for this graph.", name(id))
        }
        SeriesError::Unit(id) => format!("{} needs a separate axis for its units.", name(id)),
        SeriesError::Missing(id) => format!("{} is missing from the Docket.", name(id)),
        SeriesError::Empty => "Add at least one value to the graph.".into(),
        SeriesError::Scope | SeriesError::Row => {
            "The Docket changed. Select the asset again.".into()
        }
    }
}

fn page(grid: &Grid) -> R<String> {
    let mut m = Model::new("Graph");
    grid.cells().clone_into(&mut m.rows);
    m.show_data = true;
    typeset::markup(&m, grid)
}

impl DataProof {
    pub(in crate::book) fn from_docket(draft: &Draft, fields: usize) -> R<Self> {
        let grids = grids(draft, fields)?;
        let reading = reading::data_proof(&grids)?;
        let mut pages = Vec::new();
        for grid in &grids {
            pages.extend(typeset::render(page(grid)?)?);
        }
        Ok(Self { pages, reading })
    }

    pub(in crate::book) fn write(&self, parent: &Path) -> R<PathBuf> {
        let dir = parent.join(format!("Docket-{}", uid()));
        ok(fs::create_dir(&dir))?;
        for (i, page) in self.pages.iter().enumerate() {
            ok(fs::write(
                dir.join(format!("page-{}.png", i + 1)),
                &page.png,
            ))?;
        }
        ok(fs::write(dir.join("values.xhtml"), &self.reading))?;
        Ok(dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use verity_document::IdentityCounter;

    fn read(source: &str) -> R<Draft> {
        Draft::read(source, IdentityCounter::START).map_err(|e| e.reason)
    }

    #[test]
    fn series_exact_data_reaches_all_consumers() -> R<()> {
        let d = read(
            "value @a=1.20 value @b=1.2 formula @third=1/3 formula @whole=1/3*3 value @low=1000000000.00000001 value @high=1000000000.00000002",
        )?;
        let data = grids(&d, 0)?;
        let [grid] = data.as_slice() else {
            return Err("Expected one dimension".into());
        };
        let print = page(grid)?;
        let html = reading::data_proof(&data)?;
        let series = grid.series().ok_or("Missing bindings")?;
        let rows = series.rows();
        let amounts = [
            "1.20",
            "1.2",
            "1/3",
            "1",
            "1000000000.00000001",
            "1000000000.00000002",
        ];
        for (i, (row, expected)) in rows.iter().zip(amounts).enumerate() {
            assert_eq!(row.occurrence, i);
            assert_eq!(Some(row.source), d.id(&format!("@{}", row.label)));
            assert_eq!(grid.data()[i][1], expected);
            assert_eq!(print.matches(&format!("#text(\"{expected}\")")).count(), 2);
            assert!(html.contains(&format!("<td>{expected}</td>")));
        }
        assert_eq!(html.matches("class=\"bar\"").count(), 6);
        assert!(rows[4].magnitude < rows[5].magnitude);
        assert_eq!(grid.scale()?.marks[4], grid.scale()?.marks[5]);
        assert_eq!(typeset::render(print)?.len(), 1);
        Ok(())
    }

    #[test]
    fn series_scale_has_one_zero_for_both_outputs() -> R<()> {
        for (a, b, zero_left, zero_top) in [
            ("-1.5", "4.5", 0.25, 0.75),
            ("3", "9", 0., 1.),
            ("-3", "-9", 1., 0.),
            ("0", "0", 0., 0.),
        ] {
            let draft = read(&format!("value @a={a} value @b={b}"))?;
            let grids = grids(&draft, 0)?;
            let grid = &grids[0];
            let html = reading::data_proof(&grids)?;
            let scale = grid.scale()?;
            let print = page(grid)?;
            assert!(std::ptr::eq(scale, grid.scale()?));
            let left = format!("class=\"zero\" style=\"left:{:.3}%", zero_left * 100.);
            let top = format!("dy:{}pt,line(length:540pt", 25. + zero_top * 160.);
            assert_eq!(html.matches(&left).count(), 2);
            assert!(print.contains(&top), "{print}");
        }
        Ok(())
    }

    #[test]
    fn series_mixed_sign_lengths_agree() -> R<()> {
        let draft = read("value @loss=-1.5 value @zero=0 value @gain=4.5")?;
        let grids = grids(&draft, 0)?;
        let html = reading::data_proof(&grids)?;
        let print = page(&grids[0])?;
        assert!(print.contains("height:40pt") && print.contains("height:120pt"));
        assert!(html.contains("width:25.000%") && html.contains("width:75.000%"));
        Ok(())
    }

    #[test]
    fn series_legacy_floor_and_table_limits_are_independent() -> R<()> {
        let tiny = Grid::plain(vec![vec!["A".into(), "1e-18".into()]], false);
        assert!((tiny.scale()?.width_fraction(1e-18) - 0.001).abs() < 1e-15);
        let mut m = Model::new("Table");
        for cells in [vec![], vec![vec!["x".into(), "0".into()]; 101]] {
            let grid = Grid::plain(cells, false);
            assert!(grid.scale().is_err());
        }
        let text = Grid::plain(vec![vec!["A".into(), "words".into()]], false);
        assert!(typeset::markup(&m, &text).is_err());
        m.header = false;
        m.widths.truncate(2);
        text.cells().clone_into(&mut m.rows);
        assert!(typeset::markup(&m, &text)?.contains("words"));
        m.color = "invalid".into();
        assert!(typeset::markup(&m, &text).is_err());
        assert!(text.scale().is_err());
        Ok(())
    }

    #[test]
    fn series_small_signed_amounts_use_the_whole_scale() -> R<()> {
        let d = read("value @loss=-0.000000000000000001 value @gain=0.000000000000000003")?;
        let data = grids(&d, 0)?;
        let html = reading::data_proof(&data)?;
        assert!(html.contains("width:25.000%;margin-left:0.000%"));
        assert!(html.contains("width:75.000%;margin-left:25.000%"));
        let print = page(&data[0])?;
        assert!(
            print.contains("height:40pt") && print.contains("height:120pt"),
            "{print}"
        );
        assert_eq!(typeset::render(print)?.len(), 1);
        Ok(())
    }

    #[test]
    fn series_errors_and_legacy_cells_stay_separate() -> R<()> {
        for source in [
            "formula @x=@lost",
            "formula @x=@y formula @y=@x",
            "formula @x=1/0",
        ] {
            assert!(read(source).is_err());
        }
        let d = read("value @mass=1000000000000 [kg]")?;
        assert!(DataProof::from_docket(&d, 0).is_err());
        let id = d.id("@mass").ok_or("Missing mass")?;
        let message = series_error(&d, SeriesError::Range(id));
        assert!(message.contains("@mass") && !message.contains("Identity"));
        let mut m = Model::new("Graph");
        m.rows[1][1] = "=1/3*3".into();
        m.rows[2][1] = "=1.20".into();
        let original = Grid::legacy(&m)?;
        assert_eq!(original.data()[0][1], "0.9999999999999999999999999999");
        assert_eq!(original.data()[1][1], "1.2");
        Ok(())
    }
}
