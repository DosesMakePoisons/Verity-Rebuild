//! Cross-check real printed pages and the Edit dialog's selection and message.
use super::*;
use insert::controls::{self, Reply::Apply};

#[test]
fn install19_rotated_and_moved_parts() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let group = start(&mut a, 85, 8)?;
    let b = a.book.as_mut().unwrap();
    let key = transform::key(&b.work.doc.pages[9].objects[0].id, false);
    b.work.doc.pages[9].angles.insert(key, 300);
    b.work.doc.pages[9].objects[0].rect[3] = 123;
    b.work.doc.pages[8].objects[0].rect = [55, 60, 250, 15];
    b.publish(&a.editor)?;
    let before = Before::read(b, &a.editor)?;
    let mut m = rows(86);
    m.rows[1][0] = "Revenue".into();
    let prints = insert::proof(&m)?;
    assert_eq!(prints.len(), 3);
    b.edit_group(&a.editor, m.clone(), group.clone())?;
    assert_eq!(b.selected_id(), before.focus.3);
    assert_eq!(orders(b), before.orders);
    assert_eq!(history(b)?, [before.history[0] + 1, 0]);
    for (idx, n) in b.work.insert_parts(&group) {
        let old = before.pages[n].objects.last().unwrap();
        let now = b.work.doc.pages[n].objects.last().unwrap();
        assert_eq!(old.id, now.id);
        assert_eq!(&old.rect[..3], &now.rect[..3]);
        assert_eq!(before.pages[n].angles, b.work.doc.pages[n].angles);
        assert!(controls::matches(now, &m));
        assert_ne!(old.asset, now.asset);
        let (png, h) = &prints[idx];
        let expected = if n == 9 {
            123
        } else {
            ((h * old.rect[2] + 551) / 552).clamp(1, 840 - old.rect[1])
        };
        assert_eq!(now.rect[3], expected);
        let k = now.asset.as_ref().unwrap();
        assert!(b.pictures.images[k] == decode(png)?.0);
        assert!(b.work.doc.assets[k] == STANDARD.encode(png));
    }
    let pages = b.work.doc.pages.clone();
    b.object_history(&mut a.editor, false)?;
    assert!(b.work.doc.pages == before.pages);
    b.object_history(&mut a.editor, true)?;
    assert!(b.work.doc.pages == pages);
    Ok(())
}

#[test]
fn install19_retain_page_photo_and_regrow() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let group = start(&mut a, 85, 9)?;
    let b = a.book.as_mut().unwrap();
    let mut photo = b.work.doc.pages[2].objects[1].clone();
    photo.id = uid();
    b.work.doc.pages[9].objects.push(photo.clone());
    let key = transform::key(&b.work.doc.pages[9].objects[0].id, false);
    b.work.doc.pages[9].angles.insert(key, 300);
    b.publish(&a.editor)?;
    let before = Before::read(b, &a.editor)?;
    controls::script([Apply(rows(4))]);
    a.execute(Do::Object(ObjectAction::EditInsert))?;
    let retained = a.bar.report.contains("retained");
    assert!(a.transforming());
    let b = a.book.as_mut().unwrap();
    assert_eq!(b.selected_id(), None);
    assert_eq!(b.page, 9);
    assert_eq!(orders(b), before.orders);
    assert!(b.work.doc.pages[9].objects == [photo] && b.work.doc.pages[9].angles.is_empty());
    let short = b.work.doc.pages.clone();
    b.object_history(&mut a.editor, false)?;
    assert!(b.work.doc.pages == before.pages);
    b.object_history(&mut a.editor, true)?;
    assert!(b.work.doc.pages == short);
    a.visit(2)?;
    let b = a.book.as_mut().unwrap();
    b.select_art(Some(b.work.doc.pages[2].objects.len() - 1));
    b.edit_group(&a.editor, table(), group.clone())?;
    assert_eq!(b.work.insert_parts(&group), [(0, 2), (1, 10), (2, 11)]);
    assert_eq!(&b.work.paging.order[2..8], &[2, 10, 11, 8, 9, 3]);
    assert!(b.work.doc.pages[8..10] == short[8..]);
    b.object_history(&mut a.editor, false)?;
    assert!(b.work.doc.pages[..10] == short);
    assert!(retained);
    Ok(())
}
