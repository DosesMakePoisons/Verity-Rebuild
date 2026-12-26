use super::*;
mod cl15;
#[test]
fn title_stays_separate() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    let v = View::fit((816, 560));
    assert!(e.frame_label(0).starts_with("Headline"));
    assert!(e.frame_label(1).starts_with("Body column 1 of 2"));
    assert!(e.start_resize(v, (408, 114))?);
    e.preview_resize(v, (408, 151))?;
    let ui = e.current()?;
    for row in ui.layout().page_lines(e.page) {
        let c = ok(row)?.first;
        assert_eq!(c.source.0 == 0, c.frame.get() == 1);
    }
    assert!(e.preview_resize(v, (408, 80)).is_err());
    assert_eq!(bounds(&e.plan.frames()[0])[3], 151);
    e.finish_resize(false)?;
    assert_eq!(bounds(&e.plan.frames()[0])[3], 114);
    assert!(e.undo.is_empty());
    Ok(())
}
#[test]
fn resize_reflows_and_undo_interleaves() -> Result<(), String> {
    let cap = crate::capture()?;
    for mode in [
        Composition::Greedy,
        Composition::Balanced,
        Composition::KnuthPlass,
    ] {
        let mut e = sample(&cap)?;
        e.select_all()?;
        e.format(Format::Compose(mode))?;
        e.point((55, 175), false)?;
        e.edit(Command::Text("A"))?;
        let original = e.image()?;
        let selection = e.range();
        let n = e.undo.len();
        let v = View::fit((816, 560));
        assert!(e.start_resize(v, (384, 437))?);
        e.preview_resize(v, (370, 440))?;
        e.preview_resize(v, (340, 460))?;
        e.preview_resize(v, (435, 460))?;
        assert_eq!(bounds(&e.plan.frames()[1])[2], 432);
        assert!(e.preview_resize(v, (450, 460)).is_err());
        e.preview_resize(v, (340, 460))?;
        assert!(e.preview_resize(v, (120, 200)).is_err());
        e.finish_resize(true)?;
        assert_eq!(e.undo.len(), n + 1);
        assert_eq!(e.range(), selection);
        assert_eq!(bounds(&e.plan.frames()[1]), [48, 162, 340, 460]);
        let resized = e.image()?;
        assert_ne!(resized, original);
        e.edit(Command::Text("B"))?;
        e.history(false)?;
        assert_eq!(e.image()?, resized);
        e.history(false)?;
        assert_eq!(e.image()?, original);
        e.history(true)?;
        assert_eq!(e.image()?, resized);
        e.history(true)?;
        assert_ne!(e.image()?, resized);
    }
    Ok(())
}
#[test]
fn all_grips_at_zoom() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    let mut v = View::fit((1120, 640));
    v.zoom((560, 320), true);
    v.pan(-8, 4);
    let rect = e.frame_rects(v).nth(1).unwrap().1;
    for (a, b, x, y) in handles(rect) {
        assert!(e.start_resize(v, (x, y))?);
        e.preview_resize(v, (x + a * 11, y + b * 11))?;
        let [l, t, r, d] = bounds(&e.plan.frames()[1]);
        assert_eq!((r - l, d - t), (336 + a.abs() * 10, 275 + b.abs() * 10));
        e.finish_resize(false)?;
    }
    Ok(())
}

#[test]
fn undersized_paper_refuses_resize_and_move() -> Result<(), String> {
    let cap = crate::capture()?;
    let mut e = sample(&cap)?;
    let mut v = View::fit((816, 560));
    v.paper_size = (30, 20);
    let old = bounds(&e.plan.frames()[1]);
    for axis in [(1, 1), (0, 0)] {
        e.begin_transform(1, axis, (0, 0))?;
        assert!(e.preview_resize(v, (5, 5)).is_err());
        e.finish_resize(false)?;
        assert_eq!(bounds(&e.plan.frames()[1]), old);
        assert!(e.undo.is_empty());
    }
    Ok(())
}
