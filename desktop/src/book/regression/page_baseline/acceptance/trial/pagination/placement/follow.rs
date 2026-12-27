//! Revisit the table when other work changes the pages around it.
use super::*;

#[test]
fn table26_parent() -> R<()> {
    let cap = capture()?;
    let mut a = warnings::siblings(&cap)?;
    a.visit(1)?;
    let group = uid();
    assert!(apply(&mut a, choice("FixedContents")?, &group).is_err());
    apply(&mut a, table(), &group)?;
    assert_eq!(
        a.book.as_ref().unwrap().work.paging.order,
        [0, 1, 10, 11, 8, 9, 2, 3, 4, 5, 6, 7]
    );
    Ok(())
}
#[test]
fn table26_later_page() -> R<()> {
    let cap = capture()?;
    let mut a = warnings::siblings(&cap)?;
    let group = uid();
    apply(&mut a, table(), &group)?;
    let depth = history(a.book.as_ref().unwrap())?;
    for cmd in [Add, pages::Action::Duplicate, Move(2, 10, true)] {
        assert!(a.page_action(cmd).is_err());
        let b = a.book.as_ref().unwrap();
        check(b, &group, 8, true);
        assert_eq!(history(b)?, depth);
    }
    a.visit(11)?;
    a.page_action(Add)?;
    Ok(())
}
#[test]
fn table26_second_insert() -> R<()> {
    let cap = capture()?;
    let mut a = warnings::siblings(&cap)?;
    let group = uid();
    apply(&mut a, table(), &group)?;
    let depth = history(a.book.as_ref().unwrap())?;
    for model in [insert::Model::new("Code"), choice("AllowGap")?] {
        assert!(apply(&mut a, model, &uid()).is_err());
        let b = a.book.as_ref().unwrap();
        check(b, &group, 8, true);
        assert_eq!(history(b)?, depth);
    }
    Ok(())
}
#[test]
fn table26_later_growth() -> R<()> {
    let cap = capture()?;
    for value in ["AfterContents", "FixedContents", "BothFixed"] {
        let mut a = warnings::siblings(&cap)?;
        if value != "AfterContents" {
            a.visit(9)?;
        }
        let group = uid();
        apply(&mut a, choice(value)?, &group)?;
        more_headings(&mut a)?;
        a.visit(9)?;
        let b = a.book.as_mut().unwrap();
        b.work.check_overflow()?;
        let expected = [0, 1, 8, 9, 10, 11, 12, 2, 3, 4, 5, 6, 7];
        assert_eq!(b.work.paging.order, expected);
        controls::interrupt(Output::Pages(3));
        let mut revised = choice(value)?;
        revised.rows[0][0] = "Revised".into();
        b.edit_group(&a.editor, revised, group)?;
        assert_eq!(b.work.paging.order, expected);
    }
    Ok(())
}
#[test]
fn table26_delete_first() -> R<()> {
    let cap = capture()?;
    let mut a = warnings::siblings(&cap)?;
    let b = a.book.as_mut().unwrap();
    let mut photo = b.work.doc.pages[0].objects[0].clone();
    photo.id = uid();
    b.work.doc.pages[8].objects.push(photo);
    b.publish(&a.editor)?;
    let group = uid();
    apply(&mut a, table(), &group)?;
    let b = a.book.as_mut().unwrap();
    b.remove_object(&a.editor, &b.selected_id().unwrap())?;
    let expected = [0, 1, 8, 9, 10, 11, 2, 3, 4, 5, 6, 7];
    assert_eq!(b.work.paging.order, expected);
    let dir = Trial::new()?;
    save(&mut a, &dir.path())?;
    reopen(&mut a, &dir.path())?;
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.work.paging.order, expected);
    b.object_history(&mut a.editor, false)?;
    check(b, &group, 8, true);
    Ok(())
}
#[test]
fn table26_alternate_message() -> R<()> {
    let cap = capture()?;
    let mut a = warnings::siblings(&cap)?;
    controls::script([Reply::Apply(choice("AfterContents")?)]);
    controls::interrupt(Output::Pages(3));
    a.technical(Some(insert::Kind::Table))?;
    assert!(a.bar.report.contains("last contents page"));
    Ok(())
}

#[test]
fn table26_short_neighbour() -> R<()> {
    let cap = capture()?;
    let mut a = warnings::siblings(&cap)?;
    let b = a.book.as_mut().unwrap();
    b.install(&a.editor, insert::Model::new("Table"), uid())?;
    let group = uid();
    apply(&mut a, table(), &group)?;
    check(a.book.as_ref().unwrap(), &group, 8, true);
    Ok(())
}

fn more_headings(a: &mut App) -> R<()> {
    a.visit(0)?;
    for j in 0..48 {
        a.execute(Do::AddText)?;
        type_in(a, &format!("Appendix {j}"))?;
        a.assign(fields::Action::Heading(2))?;
        if a.book.as_ref().unwrap().work.paging.order.len() > 12 {
            break;
        }
    }
    Ok(())
}
