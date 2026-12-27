//! CL22: the live PNG proof follows the moved order and leaves selection overlays out.
use super::*;

fn proof(dir: &Path, rank: usize) -> R<Vec<u32>> {
    let pic = ok(image::open(dir.join(format!("page-{:02}.png", rank + 1))))?.into_rgb8();
    assert_eq!(pic.dimensions(), (1280, 1680));
    Ok(pic
        .pixels()
        .map(|p| u32::from_be_bytes([0, p.0[0], p.0[1], p.0[2]]))
        .collect())
}

fn same(proof: &[u32], drawn: &[u32]) -> bool {
    proof.len() == drawn.len() && proof.iter().zip(drawn).all(|(p, c)| *p == c & 0xff_ffff)
}

#[test]
fn cl22_png_proof_follows_moved_order_and_live_text_without_selection() -> R<()> {
    let cap = capture()?;
    let mut a = issue(&cap)?;
    let story = a.book.as_ref().unwrap().active;
    a.page_action(pages::Action::Move(5, 0, false))?;
    a.book.as_mut().unwrap().focus(&mut a.editor, 2, story)?;
    visible(&a);
    a.editor.place_test_caret(0, 0)?;
    let clean = full_page(&a, 2)?;
    type_in(&mut a, "Coast ")?;
    assert!(paragraphs(&mut a)?[0].starts_with("Coast "));
    let b = a.book.as_mut().unwrap();
    b.select_art(Some(1));
    let kept = (b.page, b.selected());
    assert_eq!(kept, (2, Some(1)));
    let dir = b.export_pages(&a.editor, &std::env::temp_dir())?;
    let b = a.book.as_ref().unwrap();
    assert_eq!(b.work.paging.order, [5, 0, 1, 2, 3, 4, 6, 7]);
    assert_eq!((b.page, b.selected()), kept);
    assert_eq!(ok(fs::read_dir(&dir))?.count(), b.work.total());
    assert!(same(&proof(&dir, 0)?, &full_page(&a, 5)?));
    let live = proof(&dir, b.work.rank(2))?;
    assert!(same(&live, &full_page(&a, 2)?));
    assert!(!same(&live, &clean));
    // Positive control: the canvas draws the selection the proof must omit.
    let v = View {
        scale: 200,
        size: (1280, 1680),
        offset: (0, 0),
        paper_size: (640, 840),
    };
    let mut shown = vec![0; 1280 * 1680];
    b.paint(&a.editor, (v, &mut shown), (false, false))?;
    let [x, y, ..] = b.work.doc.pages[2].objects[1].rect;
    let (l, t) = v.screen(x, y);
    let at = (t * 1280 + l) as usize;
    assert_eq!(shown[at], 0x007df2);
    assert_ne!(live[at], 0x007df2);
    drop(a);
    ok(fs::remove_dir_all(dir))
}
