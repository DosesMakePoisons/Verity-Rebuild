//! The publisher sees the real artwork and page order from each reopened issue.
use super::*;
#[derive(Serialize)]
pub(super) struct Comparison {
    name: &'static str,
    pages: Vec<String>,
    proofs: Vec<String>,
}
pub(super) fn describe(name: &'static str, b: &Book, e: &Editor) -> Comparison {
    let mut pages = vec![];
    let mut proofs = vec![];
    let story = &b.work.doc.stories[b.active];
    for (i, &slot) in b.work.paging.order.iter().enumerate() {
        let p = &b.work.doc.pages[slot];
        let mut detail = format!("{}   {}   ({} objects)", i + 1, p.name, p.objects.len());
        for (n, f) in story
            .frames
            .iter()
            .enumerate()
            .filter(|(_, f)| f.page == slot)
        {
            let [x, y, w, h] = f.rect;
            detail.push_str(&format!("\nFrame {}   {w} x {h} at {x}, {y}", n + 1));
        }
        pages.push(detail);
        proofs.push(proof(b, e, slot).unwrap_or_default());
    }
    Comparison {
        name,
        pages,
        proofs,
    }
}
fn proof(b: &Book, e: &Editor, slot: usize) -> R<String> {
    let size = (330, 432);
    let mut pixels = vec![0; (size.0 * size.1) as usize];
    b.render_page(e, (View::portrait(size), &mut pixels), (slot, None))?;
    let mut out = std::io::Cursor::new(vec![]);
    let rgb: Vec<_> = pixels
        .into_iter()
        .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, p as u8])
        .collect();
    ok(image::write_buffer_with_format(
        &mut out,
        &rgb,
        size.0,
        size.1,
        image::ColorType::Rgb8,
        image::ImageFormat::Png,
    ))?;
    Ok(STANDARD.encode(out.into_inner()))
}
