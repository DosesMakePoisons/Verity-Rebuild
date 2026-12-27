//! CL21. Stale search focus and declined Open, compared across the routes a person can use.
use super::super::journal_retry::Trial;
use super::*;

const NONE: &str = "no prompt expected";

#[test]
fn cl21_toggle_fit_refuses_stale_page_by_enter_and_click_then_runs_fresh() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let routes: [fn(&mut App) -> R<()>; 2] = [
        |a| key(a, N::Enter),
        |a| {
            move_pointer(a, (540, 140 - i64::from(bar::MAGAZINE_HEIGHT)))?;
            hold(a, true)
        },
    ];
    for (choose, stale) in routes.into_iter().flat_map(|f| [(f, true), (f, false)]) {
        a.book.as_mut().unwrap().select_art(Some(1));
        shortcut(&mut a, "k")?;
        type_in(&mut a, "toggle fit")?;
        let b = a.book.as_mut().unwrap();
        let id = stale.then(|| std::mem::replace(&mut b.work.doc.pages[2].id, uid()));
        let pages = b.work.doc.pages.clone();
        let live = b.work.live.document.clone();
        let result = dialogs::without_prompts(|| choose(&mut a));
        let b = a.book.as_ref().unwrap();
        assert!(a.bar.palette.is_none());
        let Some(id) = id else {
            result?;
            assert_ne!(page_art(&a).fit, pages[2].objects[1].fit);
            continue;
        };
        assert_eq!(result.unwrap_err(), "Search target changed. Reopen search.");
        assert!(b.work.doc.pages == pages && b.work.live.document == live);
        a.book.as_mut().unwrap().work.doc.pages[2].id = id;
    }
    Ok(())
}

#[test]
fn cl21_declined_open_keeps_dirty_issue_on_each_route() -> R<()> {
    let cap = capture()?;
    let trial = Trial::new()?;
    let path = trial.path();
    let mut a = issue(&cap)?;
    a.book.as_mut().unwrap().write(&a.editor, &path)?;
    let disk = ok(fs::read(&path))?;
    type_in(&mut a, "unsaved")?;
    let b = a.book.as_mut().unwrap();
    b.publish(&a.editor)?;
    let live = b.work.live.document.clone();
    let text = bytes(&mut a)?;
    let routes: [fn(&mut App) -> R<()>; 3] = [
        |a| shortcut(a, "o"),
        |a| {
            shortcut(a, "k")?;
            type_in(a, "open publication")?;
            key(a, N::Enter)
        },
        |a| a.execute(workspace::Do::Open),
    ];
    for (route, consent) in routes.into_iter().flat_map(|f| [(f, false), (f, true)]) {
        if consent {
            dialogs::replies([("close", "No"), ("open", ""), (NONE, "")]);
        } else {
            dialogs::replies([("close", "Cancel"), (NONE, "")]);
        }
        route(&mut a)?;
        assert_eq!(dialogs::dialog(NONE)?, "");
        assert!(bytes(&mut a)? == text);
        let b = a.book.as_ref().unwrap();
        assert!(b.changes.dirty && b.work.live.document == live && a.bar.palette.is_none());
        assert!(b.disk.path.as_deref() == Some(path.as_path()));
        assert!(ok(fs::read(&path))? == disk);
    }
    dialogs::without_prompts(|| ());
    Ok(())
}
