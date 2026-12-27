//! CL20. A refused edit draft keeps the original table, its publication and redo.
use super::*;

#[test]
fn cl20_invalid_edit_then_unchanged_or_cancel_keeps_redo() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let group = prepare(&mut a)?;
    let b = a.book.as_mut().unwrap();
    let moved = b.work.doc.pages[8].objects[0].rect[0] + 5;
    b.work.doc.pages[8].objects[0].rect[0] = moved;
    b.publish(&a.editor)?;
    b.object_history(&mut a.editor, false)?;
    assert!(b.work.art.available(true));
    b.select_art(Some(0));
    let mut bad = table();
    bad.rows[1][3] = "=1/0".into();
    let before = Before::read(b, &a.editor)?;
    let reason = b
        .edit_group(&a.editor, bad.clone(), group.clone())
        .unwrap_err();
    assert_eq!(
        reason,
        "D2 / Invalid exponent, division by zero or overflow"
    );
    before.check(b, &a.editor)?;
    for last in [Apply(table()), Cancel] {
        script([Apply(bad.clone()), last]);
        let (result, trace) = observe(None, || edit(&mut a));
        result?;
        assert_eq!(composed(), 1);
        let calls = seen();
        assert_eq!(calls.len(), 2);
        assert!(calls[0].0 == table() && calls[0].1.is_empty());
        assert!(calls[1].0 == bad);
        assert_eq!(calls[1].1, reason);
        assert!(trace.is_empty(), "{trace:?}");
        before.check(a.book.as_ref().unwrap(), &a.editor)?;
    }
    let b = a.book.as_mut().unwrap();
    assert!(b.work.art.available(true));
    b.object_history(&mut a.editor, true)?;
    assert_eq!(b.work.doc.pages[8].objects[0].rect[0], moved);
    assert_eq!(b.work.insert_parts(&group), [(0, 2), (1, 8), (2, 9)]);
    Ok(())
}
