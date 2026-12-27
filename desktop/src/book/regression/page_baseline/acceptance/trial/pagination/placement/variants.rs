//! Real pagination, prior-file compatibility and changes to an existing group.
use super::*;

#[test]
fn table26_reflow() -> R<()> {
    let cap = capture()?;
    let mut a = warnings::siblings(&cap)?;
    let group = uid();
    let b = a.book.as_mut().unwrap();
    b.install(&a.editor, table(), group.clone())?;
    check(b, &group, 8, true);
    a.visit(0)?;
    for j in 0..48 {
        a.execute(Do::AddText)?;
        type_in(&mut a, &format!("Appendix {j}"))?;
        a.assign(fields::Action::Heading(2))?;
        if a.book.as_ref().unwrap().work.paging.order.len() > 12 {
            break;
        }
    }
    let b = a.book.as_mut().unwrap();
    b.work.check_overflow()?;
    assert_eq!(
        b.work.paging.order,
        [0, 1, 8, 10, 11, 9, 12, 2, 3, 4, 5, 6, 7]
    );
    let ids = b
        .work
        .doc
        .stories
        .iter()
        .filter(|t| {
            t.paragraphs[0].text.starts_with("Section ")
                || t.paragraphs[0].text.starts_with("Appendix ")
        })
        .map(|t| t.id.clone())
        .collect::<Vec<_>>();
    for page in &mut b.work.doc.pages {
        page.fields.retain(|key, _| !ids.contains(key));
    }
    b.publish(&a.editor)?;
    b.work.check_overflow()?;
    assert_eq!(b.work.paging.order, [0, 1, 8, 10, 11, 2, 3, 4, 5, 6, 7]);
    assert!(b.work.doc.pages[9].auto.is_some() && b.work.doc.pages[12].auto.is_some());
    Ok(())
}

#[test]
fn table26_legacy_and_code() -> R<()> {
    let cap = capture()?;
    let mut old = ok(serde_json::to_value(table()))?;
    old.as_object_mut().unwrap().remove("placement");
    for m in [ok(serde_json::from_value(old))?, insert::Model::new("Code")] {
        let mut a = warnings::siblings(&cap)?;
        let dir = Trial::new()?;
        let group = uid();
        apply(&mut a, m, &group)?;
        save(&mut a, &dir.path())?;
        reopen(&mut a, &dir.path())?;
        check(a.book.as_ref().unwrap(), &group, 8, false);
    }
    Ok(())
}

#[test]
fn table26_edit_shrink() -> R<()> {
    let cap = capture()?;
    let mut a = warnings::siblings(&cap)?;
    let group = uid();
    apply(&mut a, choice("AllowGap")?, &group)?;
    let b = a.book.as_mut().unwrap();
    let before = b.work.doc.pages.clone();
    controls::interrupt(Output::Pages(3));
    assert!(
        b.edit_group(&a.editor, choice("AfterContents")?, group.clone())
            .is_err()
    );
    assert!(before == b.work.doc.pages);
    controls::interrupt(Output::Pages(3));
    b.edit_group(&a.editor, table(), group.clone())?;
    check(b, &group, 8, true);
    b.object_history(&mut a.editor, false)?;
    check(b, &group, 8, false);
    b.object_history(&mut a.editor, true)?;
    check(b, &group, 8, true);
    b.edit_group(&a.editor, insert::Model::new("Table"), group.clone())?;
    assert_eq!(b.work.insert_parts(&group), [(0, 8)]);
    assert_eq!(b.work.paging.order, [0, 1, 8, 9, 10, 11, 2, 3, 4, 5, 6, 7]);
    b.object_history(&mut a.editor, false)?;
    check(b, &group, 8, true);
    Ok(())
}
#[test]
fn table26_alternate_stale() -> R<()> {
    let cap = capture()?;
    let mut a = warnings::siblings(&cap)?;
    let m = choice("AfterContents")?;
    controls::script([Reply::Apply(m.clone()), Reply::Cancel]);
    controls::interrupt(Output::Pages(3));
    crate::book::regression::page_baseline::CHANGE.set(Some(|b, _| {
        b.work.doc.pages[9].id = uid();
        b.work.art.observed[9]
            .id
            .clone_from(&b.work.doc.pages[9].id);
        Ok(())
    }));
    a.technical(Some(insert::Kind::Table))?;
    let replies = controls::seen();
    assert!(replies[1].0 == m && replies[1].1.contains("Choose again"));
    assert_eq!(a.book.as_ref().unwrap().work.total(), 10);
    Ok(())
}
