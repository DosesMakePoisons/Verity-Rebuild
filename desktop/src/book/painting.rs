//! Draw artwork and text in page order.
use super::*;
use editor::Mark;

impl<'a> Book<'a> {
    pub fn paint(
        &self,
        e: &Editor,
        (v, out): (View, &mut [u32]),
        (active, caret): (bool, bool),
    ) -> R<()> {
        self.render_page(e, (v, out), (self.page, Some((active, caret))))
    }
    pub(super) fn render_page(
        &self,
        e: &Editor,
        (v, out): (View, &mut [u32]),
        (number, interaction): (usize, Option<(bool, bool)>),
    ) -> R<()> {
        paint_page(self, e, (v, out), (number, interaction, false))?;
        Ok(())
    }
}

pub(super) fn paint_artwork(
    cmd: crate::display::Command,
    (v, out): (View, &mut [u32]),
    images: &BTreeMap<String, image::RgbaImage>,
    (selected, angle): (bool, i32),
) -> R<()> {
    use crate::display::{Command, screen_color};
    let ([x, y, w, h], asset, fit, ellipse, color) = match cmd {
        Command::Fill {
            rect,
            ellipse,
            color,
        } => (rect, None, false, ellipse, screen_color(&color)?),
        Command::Image { rect, asset, fit } => (rect, Some(asset), fit, false, 0),
        Command::Glyph { .. } => return Err("Invalid image command".into()),
    };
    let (l, t) = v.screen(x, y);
    let (r, b) = v.screen(x + w, y + h);
    let (width, height) = crate::paper::counts();
    let (pw, ph) = v.screen(width, height);
    let pic = asset.as_ref().and_then(|k| images.get(k));
    let (dw, dh) = ((r - l).max(1) as f64, (b - t).max(1) as f64);
    let (sw, sh) = pic.map_or((1., 1.), |im| (im.width() as f64, im.height() as f64));
    let k = assets::scale((dw, dh), (sw, sh), fit);
    let (sin, cos) = (-f64::from(angle) / 10.).to_radians().sin_cos();
    let pad = if angle == 0 {
        0
    } else {
        ((dw + dh) / 2.) as i64 + 1
    };
    for yy in (t - pad).max(0).max(v.offset.1)..(b + pad).min(v.size.1 as i64).min(ph) {
        let dy = (yy - t) as f64 + 0.5 - dh / 2.;
        for xx in (l - pad).max(0).max(v.offset.0)..(r + pad).min(v.size.0 as i64).min(pw) {
            let dx = (xx - l) as f64 + 0.5 - dw / 2.;
            let dest = &mut out[yy as usize * v.size.0 as usize + xx as usize];
            sample(
                dest,
                (dx * cos - dy * sin, dx * sin + dy * cos),
                (dw, dh),
                (pic, k, ellipse, color),
            );
        }
    }
    if selected && angle != 0 {
        transform::outline((v, out), [x, y, w, h], angle, 0x007df2);
        return Ok(());
    }
    if selected {
        for rect in [
            [l, t, r, t + 2],
            [l, t, l + 2, b],
            [r - 2, t, r, b],
            [l, b - 2, r, b],
            [r - 10, b - 10, r, b],
        ] {
            v.rect(out, rect, 0x007df2)
        }
    }
    Ok(())
}

/// One page with no margin marks, for every picture of a page but the editing view.
pub(super) fn paint_page(
    book: &Book,
    e: &Editor,
    target: (View, &mut [u32]),
    what: (usize, Option<(bool, bool)>, bool),
) -> R<()> {
    paint_marked(book, e, target, what).map(drop)
}

/// Draws one page and hands back the margin marks of its stories, undrawn. They come from the
/// lines just painted, so no story is placed again to find them. A turned frame has none, and
/// those of the story being edited come with its guides.
pub(super) fn paint_marked(
    book: &Book,
    e: &Editor,
    (v, out): (View, &mut [u32]),
    (number, interaction, published): (usize, Option<(bool, bool)>, bool),
) -> R<Vec<Mark>> {
    let mut marks = vec![];
    v.paper(out)?;
    let page = &book.work.doc.pages[number];
    let selected = book.selected();
    use crate::display::{Command, DisplayList, screen_color, srgb};
    let mut list = DisplayList(Vec::new());
    let (width, height) = crate::paper::counts();
    list.fill([0, 0, width, height], page.paper);
    for o in &page.objects {
        list.0.push(if let Some(asset) = &o.asset {
            Command::Image {
                asset: asset.clone(),
                rect: o.rect,
                fit: o.fit,
            }
        } else {
            Command::Fill {
                rect: o.rect,
                color: srgb(o.color),
                ellipse: o.kind == "Circle",
            }
        });
    }
    for (index, command) in list.0.into_iter().enumerate() {
        if index == 0
            && let Command::Fill {
                rect: [x, y, w, h],
                color,
                ..
            } = &command
        {
            let (l, t) = v.screen(*x, *y);
            let (r, b) = v.screen(x + w, y + h);
            v.rect(out, [l, t, r, b], screen_color(color)?);
        } else if page.objects[index - 1].insert.is_none() {
            paint_artwork(
                command,
                (v, out),
                &book.pictures.images,
                (
                    interaction.is_some() && selected == index.checked_sub(1),
                    transform::angle(page, &page.objects[index - 1].id, false),
                ),
            )?;
            book.caption(e, (v, out), (page, &page.objects[index - 1]));
        }
    }
    for (i, slot) in book
        .work
        .doc
        .stories
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            t.frames
                .iter()
                .position(|r| r.page == number)
                .map(|slot| (i, slot))
        })
    {
        // A rejected shortening keeps the old page in the publication.
        // The draft has no text to paint there. Never ask for a removed slot.
        if i == book.active && book.draft_omits_frame(e, slot) {
            continue;
        }
        let f = &book.work.doc.stories[i].frames[slot];
        let a = transform::angle(page, &f.id, true);
        let live = !published
            && i == book.active
            && interaction.is_some()
            && !book.transform.enabled
            && (book.work.has_inline(i) || book.work.styled_instance(i))
            && matches!(
                book.work.role(&book.work.doc.stories[i]),
                None | Some(fields::Role::Plain | fields::Role::Heading(_))
            );
        let generated = if live && book.work.styled_instance(i) {
            book.styled_live(i, e)?
        } else if live {
            book.live_inline(i, e).unwrap_or_default()
        } else if published {
            book.field(i)?
        } else if (book.work.shared_link(i).is_some()
            || book.work.role(&book.work.doc.stories[i]).is_some()
            || book.work.has_inline(i)
            || book.value(&book.work.doc.stories[i]).is_some())
            && (book.transform.enabled
                || i != book.active
                || interaction.is_none()
                || book.content_copy())
        {
            book.field(i)
                .unwrap_or_else(|_| book.editing_link(&book.work.doc.stories[i]))
        } else {
            None
        };
        let draw = |v: View, out: &mut [u32]| match (
            generated.as_ref().or(book.editors[i].as_ref()),
            interaction,
        ) {
            (Some(item), Some((active, caret))) if live => item
                .paint((v, out), active && selected.is_none(), caret)
                .map(|()| vec![]),
            (None, Some((active, caret))) => e
                .paint((v, out), active && selected.is_none(), caret)
                .map(|()| vec![]),
            (Some(item), _) => item.paint_slot(v, out, slot),
            (None, None) => e.paint_slot(v, out, slot),
        };
        if a != 0 {
            transform::rotate_text((v, out), (f.rect, a), |v, out| draw(v, out).map(drop))?;
            continue;
        }
        let found = draw(v, out)?;
        // A linked copy being edited is painted from its source, and still has its guides.
        if i != book.active || interaction.is_none() {
            marks.extend(found);
        }
    }
    insert::foreground(book, (v, out), number, interaction.is_some())?;
    Ok(marks)
}
fn sample(
    dest: &mut u32,
    (dx, dy): (f64, f64),
    (dw, dh): (f64, f64),
    (pic, k, ellipse, color): (Option<&image::RgbaImage>, f64, bool, u32),
) {
    if dx < -dw / 2. || dx >= dw / 2. || dy < -dh / 2. || dy >= dh / 2. {
        return;
    }
    if let Some(im) = pic {
        let (sw, sh) = (f64::from(im.width()), f64::from(im.height()));
        let u = dx / k + sw / 2.;
        let z = dy / k + sh / 2.;
        if !(u >= 0. && u < sw && z >= 0. && z < sh) {
            return;
        }
        let [red, g, blue, a] = im.get_pixel(u as u32, z as u32).0;
        let alpha = u32::from(a);
        let mix = |c: u8, n: u32| {
            ((u32::from(c) * alpha + ((*dest >> n) & 255) * (255 - alpha)) / 255) << n
        };
        *dest = mix(red, 16) | mix(g, 8) | mix(blue, 0)
    } else if !ellipse || (dx / dw).powi(2) + (dy / dh).powi(2) <= 0.25 {
        *dest = color
    }
}
