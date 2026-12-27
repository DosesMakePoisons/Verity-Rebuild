//! CL20. Only the first table’s own edit can allow a gap in it.
use super::*;

const SPLIT: &str =
    "This would split a table. Choose a page outside the table or allow a gap in its editor.";

#[test]
fn cl20_second_gap_table_keeps_first_whole() -> R<()> {
    let cap = capture()?;
    let mut a = warnings::siblings(&cap)?;
    let group = uid();
    apply(&mut a, table(), &group)?;
    let mut second = choice("AllowGap")?;
    second.rows[1][0] = "Second table".into();
    let before = Before::read(a.book.as_ref().unwrap(), &a.editor)?;
    let images = a.book.as_ref().unwrap().pictures.images.clone();
    controls::script([Reply::Apply(second.clone()), Reply::Cancel]);
    controls::interrupt(Output::Pages(3));
    a.technical(Some(insert::Kind::Table))?;
    assert_eq!(controls::composed(), 1);
    let asked = controls::seen();
    assert_eq!(asked.len(), 2);
    assert!(asked[1].0 == second);
    assert_eq!(asked[1].1, SPLIT);
    let b = a.book.as_mut().unwrap();
    before.check(b, &a.editor)?;
    assert!(b.pictures.images == images);
    check(b, &group, 8, true);

    // The same choice is allowed for the protected table itself.
    let mut own = choice("AllowGap")?;
    own.rows[1][0] = "Own gap".into();
    controls::interrupt(Output::Pages(3));
    b.edit_group(&a.editor, own.clone(), group.clone())?;
    assert_eq!(history(b)?, [before.history[0] + 1, 0]);
    let parts = b.work.insert_parts(&group);
    assert_eq!(parts.len(), 3);
    for (_, n) in parts {
        assert!(
            b.work.doc.pages[n]
                .objects
                .iter()
                .any(|o| controls::matches(o, &own))
        );
    }
    b.object_history(&mut a.editor, false)?;
    check(b, &group, 8, true);
    assert!(b.work.doc.pages == before.pages);
    Ok(())
}
