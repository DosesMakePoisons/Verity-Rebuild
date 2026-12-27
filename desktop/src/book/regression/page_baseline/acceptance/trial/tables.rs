//! R2.17 and R2.18. Replay through the publication's artwork cursor.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::book) enum Stop {
    Second,
    Peer,
    Sync,
}
thread_local! {
    static STOP_AT: Cell<Option<Stop>>=const{Cell::new(None)};
    static COUNT: Cell<usize>=const{Cell::new(0)};
}
pub(in crate::book) fn growth() -> R<()> {
    if STOP_AT.get() == Some(Stop::Second) && COUNT.replace(1) == 1 {
        return stop(Stop::Second);
    }
    Ok(())
}
pub(in crate::book) fn stop(point: Stop) -> R<()> {
    if STOP_AT.get() == Some(point) {
        STOP_AT.take();
        return Err(format!("Table replay stopped at {point:?}"));
    }
    Ok(())
}

fn edit(a: &mut App, group: &str, rows: usize) -> R<()> {
    let mut m = table();
    m.rows.resize(rows, m.rows[1].clone());
    m.rows[1][0] = "Revised".into();
    a.book
        .as_mut()
        .unwrap()
        .edit_group(&a.editor, m, group.to_owned())
}

fn install(a: &mut App, group: &str) -> R<()> {
    a.book
        .as_mut()
        .unwrap()
        .install(&a.editor, table(), group.to_owned())?;
    a.enter_select();
    Ok(())
}

fn replay(redo: bool, rows: usize, point: Stop) -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let path = file.path();
    let mut a = issue(&cap)?;
    let group = uid();
    a.book.as_mut().unwrap().select_art(Some(1));
    install(&mut a, &group)?;
    if rows != 0 {
        a.visit(9)?;
        a.enter_select();
        a.book.as_mut().unwrap().select_art(Some(0));
        edit(&mut a, &group, rows)?;
    }
    save(&mut a, &path)?;
    if redo {
        a.enter_select();
        shortcut(&mut a, "z")?;
        save(&mut a, &path)?;
    }
    let disk = ok(fs::read(&path))?;
    a.visit(4)?;
    a.enter_select();
    let b = a.book.as_mut().unwrap();
    let actual = b.work.doc.pages[8].clone();
    if point == Stop::Peer {
        b.work.doc.pages[8].paper ^= 1;
        b.work.art.observed[8] = b.work.doc.pages[8].clone();
        b.publish(&a.editor)?;
    } else {
        COUNT.set(0);
        STOP_AT.set(Some(point));
    }
    let before = Before::read(b, &a.editor)?;
    let result = b.object_history(&mut a.editor, redo);
    println!("rows={rows} redo={redo} {point:?} {result:?}");
    assert!(STOP_AT.take().is_none());
    let reason = result.unwrap_err();
    assert!(
        reason.contains(if point == Stop::Peer {
            "history changed"
        } else {
            "Table replay stopped"
        }),
        "{reason}"
    );
    assert_eq!(
        history(b)?,
        before.history,
        "refused replay moved the cursor"
    );
    before.check(b, &a.editor)?;
    assert!(disk == ok(fs::read(&path))?);
    b.work.doc.pages[8] = actual.clone();
    b.work.art.observed[8] = actual.clone();
    shortcut(&mut a, if redo { "y" } else { "z" })?;
    let b = a.book.as_ref().unwrap();
    let expected = match (redo, rows) {
        (false, 0) => 0,
        (true, 4) => 1,
        _ => 3,
    };
    assert_eq!(b.work.insert_parts(&group).len(), expected);
    if rows == 0 {
        assert_eq!(b.page, 2);
        assert_eq!(
            b.selected_id(),
            Some(
                b.work.doc.pages[2].objects[if redo {
                    b.work.doc.pages[2].objects.len() - 1
                } else {
                    1
                }]
                .id
                .clone()
            )
        );
    }
    save(&mut a, &path)?;
    reopen(&mut a, &path)?;
    a.enter_select();
    shortcut(&mut a, if redo { "z" } else { "y" })?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(history(b)?, before.history);
    assert_eq!(orders(b), before.orders);
    assert_eq!(b.work.live.document, before.doc);
    assert!(b.work.doc.assets == before.assets);
    let mut pages = before.pages;
    pages[8] = actual;
    assert!(b.work.doc.pages == pages);
    Ok(())
}

#[test]
fn table20_second_growth() -> R<()> {
    for redo in [false, true] {
        replay(redo, 0, Stop::Second)?;
    }
    Ok(())
}
#[test]
fn table20_mismatched_peer() -> R<()> {
    for redo in [false, true] {
        replay(redo, 0, Stop::Peer)?;
    }
    Ok(())
}
#[test]
fn table20_undo_final_sync() -> R<()> {
    replay(false, 0, Stop::Sync)
}
#[test]
fn table20_redo_final_sync() -> R<()> {
    replay(true, 0, Stop::Sync)
}
#[test]
fn table20_edit_final_sync() -> R<()> {
    for redo in [false, true] {
        replay(redo, 86, Stop::Sync)?;
    }
    Ok(())
}
#[test]
fn table20_shrink_final_sync() -> R<()> {
    for redo in [false, true] {
        replay(redo, 4, Stop::Sync)?;
    }
    Ok(())
}

fn read_table(a: &mut App, group: &str, rows: usize) -> R<()> {
    let b = a.book.as_mut().unwrap();
    let members = b.work.insert_parts(group);
    assert_eq!(members, [(0, 8), (1, 9), (2, 10)]);
    let start = b.work.rank(8);
    let end = start + 3;
    for pages in [start..start + 1, start + 1..end, start..end - 1] {
        let result = b.reading_range(&a.editor, false, reading::Edition { pages, title: None });
        assert_eq!(result.unwrap_err(), "Include the entire multi-page insert");
    }
    let html = b.reading_range(
        &a.editor,
        true,
        reading::Edition {
            pages: start..end,
            title: Some("Prices"),
        },
    )?;
    assert_eq!(html.matches("<table>").count(), 1);
    assert_eq!(html.matches("<tr>").count(), rows);
    assert_eq!(html.matches("Revised").count(), usize::from(rows == 86));
    Ok(())
}

#[test]
fn table20_complete_and_partial_reading() -> R<()> {
    let cap = capture()?;
    let file = Trial::new()?;
    let path = file.path();
    let mut a = issue(&cap)?;
    a.page_action(Add)?;
    let group = uid();
    install(&mut a, &group)?;
    save(&mut a, &path)?;
    reopen(&mut a, &path)?;
    read_table(&mut a, &group, 85)?;
    a.visit(9)?;
    a.enter_select();
    a.book.as_mut().unwrap().select_art(Some(0));
    edit(&mut a, &group, 86)?;
    let pages = a.book.as_ref().unwrap().work.doc.pages.clone();
    save(&mut a, &path)?;
    reopen(&mut a, &path)?;
    read_table(&mut a, &group, 86)?;
    assert!(a.book.as_ref().unwrap().work.doc.pages == pages);
    a.enter_select();
    shortcut(&mut a, "z")?;
    save(&mut a, &path)?;
    reopen(&mut a, &path)?;
    read_table(&mut a, &group, 85)?;
    a.enter_select();
    shortcut(&mut a, "y")?;
    read_table(&mut a, &group, 86)?;
    assert!(a.book.as_ref().unwrap().work.doc.pages == pages);
    Ok(())
}

mod joint;
#[cfg(feature = "journal-tests")]
mod storage;
