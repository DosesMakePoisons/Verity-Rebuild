use super::*;
use studio::label;
use verity_studio::panel::contains;
use workspace::Do;
const LIBRARY: [i64; 4] = [81, 50, 142, 77];
fn placement(y: i64) -> [i64; 4] {
    [20, y, 224, y + ROW - 3]
}
fn reuse(y: i64) -> [i64; 4] {
    [195, y + 12, 220, y + 38]
}
fn button(l: i64, t: i64, w: i64) -> [i64; 4] {
    [l, t, l + w, t + 27]
}
type Pt = (i64, i64);
const LIST: i64 = 362;
const ROW: i64 = 54;
pub(in crate::book) fn height(n: usize) -> i64 {
    LIST + ROW * n as i64 + 12
}
fn buttons(o: Option<&Object>) -> Vec<(i64, i64, i64, &'static str, Action, bool)> {
    let mut rows = vec![(146, 50, 76, "+ Place", Action::Place, true)];
    if let Some(o) = o {
        let c = o.photo.caption;
        rows.extend([
            (
                22,
                323,
                200,
                "Duotone package…",
                Action::Duotone,
                package::attached(o),
            ),
            (22, 197, 92, "Replace…", Action::Replace, true),
            (119, 197, 103, "Metadata…", Action::Metadata, false),
            (22, 230, 97, "Fit", Action::Fit(true), o.fit),
            (124, 230, 98, "Fill", Action::Fit(false), !o.fit),
            (
                22,
                289,
                36,
                "Off",
                Action::Caption(Caption::Off),
                c == Caption::Off,
            ),
            (
                62,
                289,
                53,
                "Title",
                Action::Caption(Caption::Title),
                c == Caption::Title,
            ),
            (
                119,
                289,
                41,
                "File",
                Action::Caption(Caption::File),
                c == Caption::File,
            ),
            (
                164,
                289,
                58,
                "Details",
                Action::Caption(Caption::Details),
                c == Caption::Details,
            ),
        ])
    }
    rows
}
fn current<'a>(b: &'a Book) -> Option<&'a Object> {
    b.selected_picture()
        .map(|i| &b.work.doc.pages[b.page].objects[i])
}
pub(in crate::book) fn hit(b: &Book, p: Pt, list: &[(usize, usize)]) -> Option<Do> {
    if contains(LIBRARY, p) {
        return Some(Do::Library(library::Action::Open));
    }
    for (l, t, w, _, cmd, _) in buttons(current(b)) {
        if contains(button(l, t, w), p) {
            return Some(Do::Asset(cmd));
        }
    }
    let index = (p.1 - LIST).div_euclid(ROW);
    let &(page, i) = list.get(usize::try_from(index).ok()?)?;
    let y = LIST + index * ROW;
    if !contains(placement(y), p) {
        return None;
    }
    Some(Do::Asset(if contains(reuse(y), p) {
        Action::Reuse(page, i)
    } else {
        Action::Jump(page, i)
    }))
}
pub(in crate::book) fn paint(
    b: &Book,
    e: &Editor,
    (v, out): (View, &mut [u32]),
    list: &[(usize, usize)],
) {
    let o = current(b);
    label(e, (v, out), ("Images", (19, 69)), (16, true));
    v.rect(out, LIBRARY, 0xcbece7);
    label(e, (v, out), ("Library", (89, 68)), (14, true));
    if let Some(obj) = o {
        details(b, e, (v, out), obj);
    } else {
        label(
            e,
            (v, out),
            ("Select an image below", (22, 117)),
            (16, true),
        );
        label(
            e,
            (v, out),
            ("Click + to reuse it on this page.", (22, 142)),
            (14, false),
        );
        label(e, (v, out), ("Embedded originals", (22, 199)), (15, true));
        label(
            e,
            (v, out),
            ("Print target   /   300 ppi", (22, 222)),
            (14, false),
        );
        label(
            e,
            (v, out),
            ("Fit and Fill change effective PPI.", (22, 248)),
            (14, false),
        );
    }
    for (x, y, w, name, _, on) in buttons(o) {
        v.rect(out, button(x, y, w), if on { 0xb6ebe2 } else { 0xe4edef });
        label(e, (v, out), (name, (x + 7, y + 18)), (14, on));
    }
    if o.is_none() {
        let unique = list
            .iter()
            .map(|&(p, i)| &b.work.doc.pages[p].objects[i].asset)
            .collect::<std::collections::BTreeSet<_>>();
        label(
            e,
            (v, out),
            (
                &format!("{} assets    /    {} placements", unique.len(), list.len()),
                (22, 347),
            ),
            (14, true),
        );
    }
    for (j, &(n, i)) in list.iter().enumerate() {
        let obj = &b.work.doc.pages[n].objects[i];
        let on = n == b.page && b.selected_picture() == Some(i);
        row(
            b,
            e,
            (v, out),
            (obj, b.work.number(n), LIST + j as i64 * ROW, on),
        );
    }
}
fn details(b: &Book, e: &Editor, (v, out): (View, &mut [u32]), obj: &Object) {
    let Some(info) = b.info(obj) else { return };
    let (w, h) = info.size;
    let ppi = info.ppi(obj);
    let ink = Ink {
        family: 1,
        flags: 1,
        ..Default::default()
    };
    let title = short(e, (14, ink), &obj.filename(), 193);
    label(e, (v, out), (&title, (22, 101)), (16, true));
    label(
        e,
        (v, out),
        (&format!("{w} × {h} px   ·   {}", info.format), (22, 121)),
        (14, false),
    );
    label(
        e,
        (v, out),
        (
            &format!("{:.1} KiB   /   Embedded", info.bytes as f64 / 1024.),
            (22, 139),
        ),
        (14, false),
    );
    let note = if ppi < 300. { "Below 300" } else { "Meets 300" };
    v.rect(
        out,
        [22, 150, 222, 181],
        if ppi < 300. { 0xffe7ca } else { 0xd3eee8 },
    );
    label(
        e,
        (v, out),
        (&format!("{ppi:.0} ppi    /    {note}"), (29, 170)),
        (15, true),
    );
    label(e, (v, out), ("Automatic caption", (22, 280)), (14, true));
}
fn row(
    b: &Book,
    e: &Editor,
    (v, out): (View, &mut [u32]),
    (o, page, y, on): (&Object, usize, i64, bool),
) {
    let Some(info) = b.info(o) else { return };
    let ppi = info.ppi(o);
    v.rect(out, placement(y), if on { 0xd5f1eb } else { 0xeaf0f3 });
    if let Some(im) = o.asset.as_ref().and_then(|k| b.pictures.images.get(k)) {
        thumbnail(im, (v, out), (25, y + 6))
    }
    let ink = Ink {
        family: 1,
        flags: 1,
        ..Default::default()
    };
    let title = short(e, (12, ink), &o.title(), 119);
    label(e, (v, out), (&title, (72, y + 20)), (14, true));
    label(
        e,
        (v, out),
        (&format!("p. {page:02}   ·   {ppi:.0} ppi"), (72, y + 39)),
        (14, false),
    );
    if ppi < 300. {
        v.rect(out, [20, y, 23, y + ROW - 3], 0xda7232)
    }
    v.rect(out, reuse(y), 0xffffff);
    label(e, (v, out), ("+", (201, y + 30)), (18, true));
}
fn thumbnail(im: &image::RgbaImage, (v, out): (View, &mut [u32]), (l, t): Pt) {
    let (w, h) = im.dimensions();
    let k = w.max(h) as f64 / 40.;
    let (dw, dh) = ((w as f64 / k) as i64, (h as f64 / k) as i64);
    for y in 0..dh {
        for x in 0..dw {
            let [r, g, b, _] = im.get_pixel((x as f64 * k) as u32, (y as f64 * k) as u32).0;
            let i = (t + y + (40 - dh) / 2) * i64::from(v.size.0) + l + x + (40 - dw) / 2;
            out[i as usize] = u32::from_be_bytes([0, r, g, b]);
        }
    }
}
