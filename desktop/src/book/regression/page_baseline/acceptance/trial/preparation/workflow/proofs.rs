//! Verify redraw retry without a second Apply and compare clean reopened pages.
use super::*;

pub(super) fn render(a: &App) -> R<Vec<Vec<u32>>> {
    let b = a.book.as_ref().unwrap();
    [9, 10, 11]
        .into_iter()
        .flat_map(|page| [(page, 100), (page, 200)])
        .map(|(page, scale)| {
            let v = View {
                scale,
                size: if scale == 100 {
                    (640, 840)
                } else {
                    (1280, 1680)
                },
                offset: (0, 0),
                paper_size: (640, 840),
            };
            let mut out = vec![0; (v.size.0 * v.size.1) as usize];
            paint_page(b, &a.editor, (v, &mut out), (page, None, true))?;
            Ok(out)
        })
        .collect()
}

pub(super) fn retry(a: &mut App) -> R<()> {
    let b = a.book.as_mut().unwrap();
    let before = Before::read(b, &a.editor)?;
    let key = b.work.doc.pages[9].objects[0].asset.clone().unwrap();
    let image = b.pictures.images.remove(&key).unwrap();
    let failed = render(a).map(drop);
    assert!(failed.is_err() && !a.exit_after_paint(failed));
    assert!(a.error.is_none());
    a.book.as_mut().unwrap().pictures.images.insert(key, image);
    render(a)?;
    assert!(!a.exit_after_paint(Ok(())));
    before.check(a.book.as_ref().unwrap(), &a.editor)?;
    assert_eq!(controls::composed(), 1);
    Ok(())
}
