//! Actual Apply, including a prior artwork action on both sides of the cursor.
use super::*;
use art::insert_probes::{
    self as probe,
    Fault::{self, *},
};

fn rows(n: usize) -> insert::Model {
    let mut m = table();
    m.rows.resize(n, m.rows[1].clone());
    m
}
fn pending_redo(a: &mut App) -> R<()> {
    let b = a.book.as_mut().unwrap();
    for _ in 0..2 {
        b.work.doc.pages[2].objects[1].rect[0] += 2;
        b.publish(&a.editor)?;
    }
    b.object_history(&mut a.editor, false)?;
    assert!(b.work.art.available(false) && b.work.art.available(true));
    b.select_art(Some(1));
    Ok(())
}
fn start(a: &mut App, n: usize, focus: usize) -> R<String> {
    let group = uid();
    let b = a.book.as_mut().unwrap();
    b.install(&a.editor, rows(n), group.clone())?;
    a.visit(focus)?;
    a.enter_select();
    a.book.as_mut().unwrap().select_art(Some(0));
    Ok(group)
}
fn failures(grow: bool, cases: &[Fault]) -> R<()> {
    let cap = capture()?;
    let mut missed = vec![];
    for &f in cases {
        let mut a = issue(&cap)?;
        pending_redo(&mut a)?;
        let b = a.book.as_mut().unwrap();
        let before = Before::read(b, &a.editor)?;
        let m = if grow { table() } else { rows(4) };
        let group = uid();
        probe::arm(f);
        let result = b.install(&a.editor, m.clone(), group.clone());
        println!("grow={grow} {f:?}: {result:?}");
        assert!(probe::fired(), "{f:?}");
        if result.is_ok() {
            missed.push(f);
            continue;
        }
        before.check(b, &a.editor)?;
        b.install(&a.editor, m, group.clone())?;
        assert_eq!(b.work.insert_parts(&group).len(), if grow { 3 } else { 1 });
        assert_eq!(history(b)?, [before.history[0] + 1, 0]);
        b.object_history(&mut a.editor, false)?;
        assert_eq!(orders(b), before.orders);
        assert!(b.work.insert_parts(&group).is_empty());
    }
    assert!(missed.is_empty(), "{missed:?}");
    Ok(())
}
const COMMON: &[Fault] = &[
    Fault::Capture,
    Push,
    Group,
    Older,
    Extra,
    Detached,
    Frames,
    WrongBefore,
    WrongAfter,
    Unexpected,
    OtherPage,
    Story,
    Order,
    WrongPreview,
];
#[test]
fn install19_growth_history() -> R<()> {
    failures(
        true,
        &[
            COMMON,
            &[
                Lookup,
                MissingPeer,
                Duplicate,
                Focus,
                Selection,
                Predecessor,
                Owner,
                Lost,
            ],
        ]
        .concat(),
    )
}
#[test]
fn install19_ordinary_history() -> R<()> {
    failures(false, COMMON)
}
#[test]
fn install19_interrupted_storage() -> R<()> {
    failures(true, &[Image, Metadata, Asset, Placed])
}

#[test]
fn install19_each_asset_namespace() -> R<()> {
    let cap = capture()?;
    let mut missed = vec![];
    for store in [Image, Metadata, Asset] {
        let mut a = issue(&cap)?;
        pending_redo(&mut a)?;
        let b = a.book.as_mut().unwrap();
        let key = "occupied".to_owned();
        let img = image::DynamicImage::new_rgba8(11, 14);
        match store {
            Image => {
                b.pictures.images.insert(key.clone(), img.to_rgba8());
            }
            Metadata => {
                b.pictures.metadata.insert(
                    key.clone(),
                    assets::Info::new(&img, image::ImageFormat::Png, 42),
                );
            }
            _ => {
                b.work.doc.assets.insert(key.clone(), "cHJlc2VydmVk".into());
            }
        }
        let before = Before::read(b, &a.editor)?;
        probe::arm(Collision);
        let result = b.install(&a.editor, table(), uid());
        assert!(probe::fired());
        if result.is_ok() {
            missed.push(store);
            continue;
        }
        before.check(b, &a.editor)?;
        b.install(&a.editor, table(), uid())?;
        if store == Image {
            assert!(b.pictures.images[&key] == img.to_rgba8());
        }
        if store == Metadata {
            assert_eq!(b.pictures.metadata[&key].size, (11, 14));
        }
        if store == Asset {
            assert_eq!(b.work.doc.assets[&key], "cHJlc2VydmVk");
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
    Ok(())
}

#[test]
fn install19_surplus_dependency_and_rollback() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let group = start(&mut a, 85, 9)?;
    let b = a.book.as_mut().unwrap();
    let id = b.work.doc.pages[9].objects[0].id.clone();
    let story = b
        .work
        .doc
        .stories
        .iter()
        .position(|s| s.frames[0].page == 9)
        .unwrap();
    b.work.doc.stories[story].frames[0].anchor = Some(id.clone());
    b.publish(&a.editor)?;
    let before = Before::read(b, &a.editor)?;
    let result = b.edit_group(&a.editor, rows(4), group.clone());
    assert!(result.is_err(), "removed anchored object");
    before.check(b, &a.editor)?;
    b.work.doc.stories[story].frames[0].anchor = None;
    b.publish(&a.editor)?;
    for f in [Removed, MissingPeer, Duplicate, Group] {
        let before = Before::read(b, &a.editor)?;
        probe::arm(f);
        assert!(b.edit_group(&a.editor, rows(4), group.clone()).is_err());
        assert!(probe::fired());
        before.check(b, &a.editor)?;
    }
    b.edit_group(&a.editor, rows(4), group)?;
    assert_eq!((b.page, b.selected_id()), (9, None));
    Ok(())
}

#[test]
fn install19_edit_grows_from_index_even_in_reverse() -> R<()> {
    let cap = capture()?;
    for reversed in [false, true] {
        let mut a = issue(&cap)?;
        let group = start(&mut a, 52, 8)?;
        if reversed {
            a.page_action(Move(8, 2, false))?;
            a.visit(8)?;
            a.enter_select();
        }
        let b = a.book.as_mut().unwrap();
        b.select_art(Some(0));
        assert_eq!(b.work.insert_parts(&group), [(0, 2), (1, 8)]);
        let before = Before::read(b, &a.editor)?;
        let mut expected = before.orders.clone();
        for order in [
            &mut expected.native,
            &mut expected.manual,
            &mut expected.display,
        ] {
            after(order, 8, 9);
            after(order, 9, 10);
        }
        b.edit_group(&a.editor, rows(122), group.clone())?;
        assert_eq!(
            b.work.insert_parts(&group),
            [(0, 2), (1, 8), (2, 9), (3, 10)]
        );
        assert_eq!(orders(b), expected);
        assert_eq!(b.selected_id(), before.focus.3);
        let pages = b.work.doc.pages.clone();
        b.object_history(&mut a.editor, false)?;
        assert_eq!(orders(b), before.orders);
        assert!(b.work.doc.pages[..9] == before.pages);
        b.object_history(&mut a.editor, true)?;
        assert!(b.work.doc.pages == pages);
    }
    Ok(())
}

mod combined;
