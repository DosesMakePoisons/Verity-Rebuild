//! Ask which recovered layout to open and which folder receives the copies.
use super::{Book, Capture, Layout, R, comparison, dialog, dialogs, ok};

pub(super) fn choose(cap: &Capture, layouts: &[Layout]) -> R<Option<(usize, String)>> {
    let mut compare = vec![];
    for layout in layouts {
        let (b, ed) = Book::open_body(cap, &layout.bytes, None, false)
            .map_err(|err| format!("{} could not reopen. {err}", layout.name))?;
        compare.push(comparison::describe(layout.name, &b, &ed));
    }
    let mut payload = vec![];
    for column in compare {
        ok(serde_json::to_writer(&mut payload, &column))?;
        payload.push(b'\n');
    }
    let chosen = dialogs::exchange("compare", None, &payload)?;
    if chosen.is_empty() {
        return Ok(None);
    }
    let target = layouts
        .iter()
        .position(|v| v.name == chosen)
        .ok_or("Unknown recovery choice")?;
    let folder = dialog("recovery-folder")?;
    if folder.is_empty() {
        return Ok(None);
    }
    Ok(Some((target, folder)))
}
