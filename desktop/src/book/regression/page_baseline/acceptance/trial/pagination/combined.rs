//! S.04 and R2.16 from identical saved contents and artwork.
use super::super::preparation::workflow::{appendix, recovery, seed};
use super::*;
use insert::controls::{
    self,
    Reply::{Apply, Cancel},
};

fn contents(a: &mut App, path: &Path) -> R<usize> {
    let (_, drag) = seed(path)?;
    reopen(a, path)?;
    let b = a.book.as_mut().unwrap();
    let active = b
        .work
        .doc
        .stories
        .iter()
        .position(|t| t.frames.len() == 2 && t.frames[0].page == 2)
        .unwrap();
    b.focus(&mut a.editor, 2, active)?;
    for j in 0..36 {
        a.execute(Do::AddText)?;
        type_in(a, &format!("Section {j}"))?;
        a.assign(fields::Action::Heading(2))?;
    }
    a.jump_heading(10)?;
    a.assign(fields::Action::Contents(3))?;
    a.book.as_mut().unwrap().focus(&mut a.editor, 2, active)?;
    a.visit(8)?;
    save(a, path)?;
    Ok(drag)
}
fn add(a: &mut App) -> R<()> {
    let reason = warnings::warn(a, Exhaust)?;
    let h = history(a.book.as_ref().unwrap())?;
    let (result, s) = play([None, Exhaust, Exhaust], || a.execute(Do::Page(Add)));
    result?;
    let b = a.book.as_ref().unwrap();
    assert!(s.hit && s.pass == 2);
    assert_eq!(b.work.check_overflow().unwrap_err(), reason);
    assert_eq!(history(b)?, [h[0] + 1, 0]);
    assert_eq!(b.work.paging.order, [0, 1, 8, 9, 10, 2, 3, 4, 5, 6, 7]);
    Ok(())
}
fn insert(a: &mut App, path: &Path) -> R<()> {
    let reason = warnings::warn(a, Exhaust)?;
    let m = table();
    controls::script([Apply(m.clone()), Cancel]);
    let (result, s) = play([None, Exhaust, Exhaust], || {
        a.execute(Do::Insert(insert::Kind::Table))
    });
    result?;
    let calls = controls::seen();
    assert!(s.hit && calls[1].0 == m && calls[1].1.contains(&reason));
    restored(a)?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.work.check_overflow().unwrap_err(), reason);
    b.repaginate();
    b.work.check_overflow()?;
    let group = uid();
    controls::script([Apply(m)]);
    controls::collide(&group);
    a.execute(Do::Insert(insert::Kind::Table))?;
    assert_eq!(controls::seen().len(), 1);
    save(a, path)?;
    reopen(a, path)?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [0, 1, 8, 10, 11, 9, 2, 3, 4, 5, 6, 7]);
    assert_eq!(b.work.insert_parts(&group), [(0, 8), (1, 10), (2, 11)]);
    Ok(())
}
#[test]
fn joint23_contents() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let file = Trial::new()?;
    let drag = contents(&mut a, &file.path())?;
    let original = ok(fs::read(file.path()))?;
    let other = appendix(a.book.as_ref().unwrap())?;
    for action in ["page", "resize", "table"] {
        let copy = Trial::new()?;
        ok(fs::write(copy.path(), &original))?;
        reopen(&mut a, &copy.path())?;
        a.visit(8)?;
        assert_eq!(
            a.book.as_ref().unwrap().work.paging.order,
            [0, 1, 8, 9, 2, 3, 4, 5, 6, 7]
        );
        match action {
            "page" => add(&mut a)?,
            "resize" => resize(&mut a, drag, &copy.path())?,
            _ => insert(&mut a, &copy.path())?,
        }
        let b = a.book.as_ref().unwrap();
        assert!(appendix(b)? == other);
        println!(
            "Contents {action} {:?} {:?}",
            orders(b),
            b.work.check_overflow()
        );
        drop(a);
        a = issue(&cap)?;
    }
    Ok(())
}
fn resize(a: &mut App, i: usize, path: &Path) -> R<()> {
    a.book.as_mut().unwrap().focus(&mut a.editor, 0, i)?;
    let reason = warnings::warn(a, Exhaust)?;
    recovery::cancel(a, i, path, true)?;
    assert_eq!(
        a.book.as_ref().unwrap().work.check_overflow().unwrap_err(),
        reason
    );
    Ok(())
}
