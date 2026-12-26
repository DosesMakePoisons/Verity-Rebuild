//! Apply the replies of the native open, save, export, image and colour dialogs to the publication.
use super::dialog;
use crate::book::{Bar, Book, Editor, R, View, ok};
use std::path::Path;

pub(in crate::book) fn open_dialog<'a>(
    b: &mut Book<'a>,
    e: &mut Editor<'a>,
    view: &mut View,
) -> R<()> {
    if b.close(e)? {
        let path = dialog("open")?;
        if !path.is_empty() {
            let (new, ed) = Book::open_file(b.cap, path.into())?;
            let mut new = new;
            new.docks = std::mem::take(&mut b.docks);
            new.panels_hidden = b.panels_hidden;
            new.facing = b.facing;
            new.docket.open = b.docket.open;
            *b = new;
            *e = ed;
            *view = b.fitted(view.size);
        }
    }
    Ok(())
}
pub(in crate::book) fn save_dialog(b: &mut Book, e: &Editor, choose: bool, bar: &mut Bar) -> R<()> {
    bar.report.clear();
    bar.message.clear();
    let saved = b.save(e, choose)?;
    if let Some(notice) = b.storage.notice.take() {
        bar.report = notice;
    } else if saved {
        bar.report = if b.last_bytes == 0 {
            "Already saved".into()
        } else {
            format!("Saved · {} bytes written", b.last_bytes)
        };
    }
    Ok(())
}
pub(in crate::book) fn export_dialog(b: &Book, e: &Editor, bar: &mut Bar) -> R<()> {
    b.guard_publication()?;
    let path = dialog("export")?;
    if !path.is_empty() {
        let target = b.export_pages(e, Path::new(&path))?;
        bar.report = format!(
            "{} PNGs in {}",
            b.total(),
            target.file_name().unwrap_or_default().to_string_lossy()
        );
    }
    Ok(())
}
pub(in crate::book) fn import_dialog(b: &mut Book, target: Option<usize>) -> R<()> {
    let reply = dialog("image")?;
    if !reply.is_empty() {
        let old = std::mem::take(&mut b.transform);
        b.select_art(target);
        if let Err(error) = b.import_reply(&reply) {
            b.transform = old;
            return Err(error);
        }
    }
    Ok(())
}
pub(in crate::book) fn choose_color(target: &mut u32) -> R<()> {
    let s = dialog("color")?;
    if !s.is_empty() {
        *target = ok(s.parse())?;
    }
    Ok(())
}
