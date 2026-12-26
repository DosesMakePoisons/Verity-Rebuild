//! Test-only dialog replies and controlled output at the insert preparation boundary.
use super::*;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use typeset::Print;

pub(in crate::book) enum Reply {
    Native,
    Apply(Model),
    Cancel,
    Launch,
    Malformed,
}
pub(in crate::book) enum Output {
    Empty,
    FinalDecode,
    Pages(usize),
}
type Exchange = (VecDeque<Reply>, Vec<(Model, String)>);
thread_local! {
    static SCRIPT: RefCell<Option<Exchange>> = const {RefCell::new(None)};
    static OUTPUT: Cell<Option<Output>> = const {Cell::new(None)};
    static COMPOSED: Cell<usize> = const {Cell::new(0)};
    static KEY: Cell<Option<String>> = const {Cell::new(None)};
}
pub(in crate::book) fn script(replies: impl IntoIterator<Item = Reply>) {
    SCRIPT.replace(Some((replies.into_iter().collect(), vec![])));
    COMPOSED.set(0);
}
pub(in crate::book) fn seen() -> Vec<(Model, String)> {
    let (remaining, calls) = SCRIPT.take().unwrap();
    assert!(remaining.is_empty(), "{} replies unused", remaining.len());
    calls
}
pub(in crate::book) fn composed() -> usize {
    COMPOSED.get()
}
pub(in crate::book) fn collide(group: &str) {
    KEY.set(Some(group.into()));
}
pub(super) fn key() -> String {
    KEY.take().unwrap_or_else(uid)
}
pub(super) fn reply(m: &Model, reason: &str) -> Option<R<Option<Model>>> {
    SCRIPT.with_borrow_mut(|state| {
        let (responses, calls) = state.as_mut()?;
        calls.push((m.clone(), reason.to_owned()));
        Some(
            match responses.pop_front().expect("unexpected insert dialog") {
                Reply::Native => {
                    let script = include_str!("editor.ps1").replace("$f.ShowDialog()", "'OK'");
                    dialog::run_dialog(m, reason, &script)
                }
                Reply::Apply(model) => Ok(Some(model)),
                Reply::Cancel => Ok(None),
                Reply::Launch => Err("Insert editor unavailable".into()),
                Reply::Malformed => dialog::run_dialog(
                    m,
                    reason,
                    "[void][Console]::In.ReadToEnd(); [Console]::Write('{')",
                ),
            },
        )
    })
}
pub(in crate::book) fn interrupt(output: Output) {
    OUTPUT.set(Some(output));
}
pub(super) fn prints(model: &Model) -> R<Vec<Print>> {
    COMPOSED.set(COMPOSED.get() + 1);
    match OUTPUT.take() {
        None => typeset::compose(model),
        Some(Output::Empty) => Ok(vec![]),
        Some(Output::FinalDecode) => {
            let mut prints = typeset::compose(model)?;
            assert_eq!(prints.len(), 3);
            prints.last_mut().unwrap().png.clear();
            Ok(prints)
        }
        Some(Output::Pages(n)) => typeset::render(format!(
            "#set page(width:64pt,height:64pt,margin:0pt,fill:none)\n#for i in range({n}) {{ [Part #i]; pagebreak(weak:true) }}"
        )),
    }
}
pub(in crate::book) fn invalid_math() -> Model {
    let mut m = Model::new("Equation");
    m.code = "sqrt(".into();
    m
}
pub(in crate::book) fn matches(o: &Object, m: &Model) -> bool {
    o.insert.as_ref().is_some_and(|p| p.model == *m)
}
pub(in crate::book) fn renumber(o: &mut Object, index: usize) {
    o.insert.as_mut().unwrap().index = index;
}
pub(in crate::book) fn revise(o: &mut Object) {
    o.insert.as_mut().unwrap().model.rows[1][0] = "Revised".into();
}
#[test]
fn insert18_stale_native_editor_disables_apply() -> R<()> {
    let script = include_str!("editor.ps1").replace(
        "$f.ShowDialog()",
        "$(if($save.Enabled){'OK'}else{'Cancel'})",
    );
    let m = Model::new("Table");
    assert!(
        dialog::run_dialog(
            &m,
            "Choose again. Cancel and select the page again.",
            &script
        )?
        .is_none()
    );
    assert!(dialog::run_dialog(&m, "Check a cell", &script)?.is_some());
    Ok(())
}

#[test]
fn table26_native_choices() -> R<()> {
    for (i, choice) in [
        Placement::Together,
        Placement::FixedStart,
        Placement::FixedContents,
        Placement::BothFixed,
        Placement::AfterContents,
        Placement::AllowGap,
    ]
    .into_iter()
    .enumerate()
    {
        let script = include_str!("editor.ps1").replace(
            "$f.ShowDialog()",
            &format!("$( $placement.SelectedIndex={i}; 'OK')"),
        );
        let mut model = Model::new("Table");
        let value = dialog::run_dialog(&model, "Check placement", &script)?.unwrap();
        assert!(value.placement == choice && value.rows == model.rows);
        model.placement = choice;
        let reopened = dialog::run_dialog(
            &model,
            "",
            &include_str!("editor.ps1").replace("$f.ShowDialog()", "'OK'"),
        )?
        .unwrap();
        assert!(reopened == model);
    }
    Ok(())
}

#[test]
fn table26_native_legacy_and_graph() -> R<()> {
    let script = include_str!("editor.ps1").replace(
        "$f.ShowDialog()",
        "$( $g.Rows[0].Cells[0].Value='Changed'; 'OK')",
    );
    for kind in ["Table", "Graph"] {
        let mut m = Model::new(kind);
        m.placement = Placement::Legacy;
        let result = dialog::run_dialog(&m, "", &script)?.unwrap();
        assert_eq!(result.rows[0][0], "Changed");
        assert_eq!(result.kind, kind);
        assert!(ok(serde_json::to_value(result))?.get("placement").is_none());
    }
    Ok(())
}
