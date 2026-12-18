use super::dialog::run_dialog;
use super::*;
#[test]
fn insert_math_and_charts() -> R<()> {
    for kind in ["Equation", "Callout", "Table", "Graph", "Code"] {
        let mut m = Model::new(kind);
        m.code = "x^2".into();
        assert_eq!(typeset::compose(&m)?.len(), 1);
    }
    typeset::compose(&plot())?;
    let mut m = Model::new("Graph");
    m.show_data = true;
    m.chart = "Line".into();
    typeset::compose(&m)?;
    let mut m = Model::new("Table");
    m.merges.push([1, 0, 1, 2]);
    m.rows[2][0] = "$sqrt(2)$".into();
    typeset::compose(&m)?;
    Ok(())
}
#[test]
fn insert_formulas() -> R<()> {
    let mut m = Model::new("Table");
    assert_eq!(formula::resolve(&m.rows)?[3][3], "340");
    m.rows[3][3] = "=1- (1 - 1/10)^2".into();
    assert_eq!(formula::resolve(&m.rows)?[3][3], "0.19");
    for s in ["=1/0", "=D4", "=D9", "=D3+Z5"] {
        m.rows[3][3] = s.into();
        assert!(formula::resolve(&m.rows).is_err())
    }
    Ok(())
}
#[test]
fn insert_native_editor_roundtrip() -> R<()> {
    for kind in ["Table", "Equation", "Graph", "Code", "Callout"] {
        let mut m = Model::new(kind);
        m.rows[0][0] = "Café".into();
        let test = include_str!("editor.ps1").replace("$f.ShowDialog()", "'OK'");
        let out = run_dialog(&m, "", &test)?.unwrap();
        assert!(out == m, "{kind}");
    }
    Ok(())
}

#[test]
fn insert_csv_and_widths() -> R<()> {
    let m = Model::new("Table");
    let script = include_str!("editor.ps1").replace(
        "if($f.ShowDialog() -eq 'OK')",
        r#"
$g.CurrentCell=$g.Rows[1].Cells[0]
Read-GridText ('"Café, Nord",4,7,=B2*C2'+[Environment]::NewLine+'West,3,4,=B3*C3')
$g.Columns[0].Width=222
$g.ClearSelection()
$g.Rows[3].Cells[0].Selected=$true
$g.Rows[3].Cells[1].Selected=$true
Merge-Cells
if($true)"#,
    );
    let out = run_dialog(&m, "", &script)?.unwrap();
    assert_eq!(out.widths[0], 222);
    assert_eq!(out.rows[1][0], "Café, Nord");
    assert_eq!(out.merges, vec![[3, 0, 1, 2]]);
    assert_eq!(formula::resolve(&out.rows)?[3][3], "40");
    Ok(())
}

fn grid_probe(actions: &str) -> R<Model> {
    let script = include_str!("editor.ps1").replace(
        "if($f.ShowDialog() -eq 'OK')",
        &format!("\n$g.CurrentCell=$g.Rows[0].Cells[0]\n{actions}\nif($true)"),
    );
    run_dialog(&Model::new("Table"), "", &script)?.ok_or("Cancelled".into())
}

#[test]
fn insert_preserves_empty_rows_and_quoted_tabs() -> R<()> {
    let m = grid_probe(r#"Read-GridText "One,1`r`n`r`nThree,3`r`n""#)?;
    assert_eq!(m.rows[1][..2], ["", ""]);
    assert_eq!(m.rows[2][..2], ["Three", "3"]);
    assert_eq!(m.rows[3][0], "Total");
    let m = grid_probe(r#"Read-GridText ('"one'+[char]9+'two",23')"#)?;
    assert_eq!(m.rows[0][..2], ["one\ttwo", "23"]);
    Ok(())
}

#[test]
fn insert_classifies_spaced_formulas_consistently() -> R<()> {
    let data = vec![vec![" =2+3 ".into(), "=A1".into()]];
    assert_eq!(formula::resolve(&data)?[0], ["5", "5"]);
    Ok(())
}

#[test]
fn insert_width_limits() -> R<()> {
    for w in [19, 20, 2000, 2001] {
        let mut m = Model::new("Table");
        m.widths[1] = w;
        if (20..=2000).contains(&w) {
            m.check()?;
        } else {
            assert!(m.check().unwrap_err().contains("Column B"));
        }
    }
    Ok(())
}

#[test]
fn insert_spreadsheet_and_multiline_csv() -> R<()> {
    let m = grid_probe(
        r#"
$text="1,200`r`n2,300"
Read-GridText $text (Select-Delimiter $text $true)
$g.CurrentCell=$g.Rows[2].Cells[0]
Read-GridText ('"A""B'+[char]10+'C",7,')
$g.Columns[0].Width=12
$g.Columns[1].Width=2200
"#,
    )?;
    assert_eq!(m.rows[0][..2], ["1,200", "Count"]);
    assert_eq!(m.rows[1][..2], ["2,300", "3"]);
    assert_eq!(m.rows[2][..3], ["A\"B\nC", "7", ""]);
    assert_eq!(m.widths[..2], [MIN_WIDTH, MAX_WIDTH]);
    Ok(())
}

#[test]
fn insert_invalid_paste_is_atomic() -> R<()> {
    let m = grid_probe(
        r#"
foreach($bad in @(("first"+[char]10+'"unfinished'),('A,'*26),('x'*4097),("a`n"*501))){
 $rejected=$false
 try{Read-GridText $bad}catch{$rejected=$true}
 if(!$rejected){throw 'Bad import accepted'}
}
$g.CurrentCell=$g.Rows[3].Cells[3]
try{Read-GridText ('x,'*23)}catch{}
"#,
    )?;
    assert!(m == Model::new("Table"));
    let script = include_str!("editor.ps1").replace("$f.ShowDialog()", "'Cancel'");
    assert!(run_dialog(&m, "", &script)?.is_none());
    Ok(())
}
