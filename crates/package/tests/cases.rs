//! Desktop rgba8-duotone-1 reference vectors.
//! Used by: cargo test.
use verity_out_package::Duotone;

#[test]
fn duotone_matches_desktop_rounding_and_keeps_alpha() -> Result<(), &'static str> {
    let shadow = [3, 16, 55];
    let highlight = [231, 204, 190];
    let full = Duotone::new(shadow, highlight, 100).ok_or("valid percentage refused")?;
    let none = Duotone::new(shadow, highlight, 0).ok_or("valid percentage refused")?;
    let part = Duotone::new(shadow, highlight, 37).ok_or("valid percentage refused")?;
    assert_eq!(full.pixel([0; 4]), [3, 16, 55, 0]);
    assert_eq!(full.pixel([255; 4]), [231, 204, 190, 255]);
    for (original, expected) in [
        ([255, 0, 0, 0], [180, 21, 31, 0]),
        ([0, 255, 0, 1], [61, 216, 56, 1]),
        ([0, 0, 255, 128], [7, 11, 185, 128]),
        ([44, 38, 149, 255], [45, 43, 123, 255]),
    ] {
        assert_eq!(none.pixel(original), original);
        assert_eq!(part.pixel(original), expected);
    }
    for strength in 101..=255 {
        assert!(Duotone::new(shadow, highlight, strength).is_none());
    }
    Ok(())
}

#[test]
fn returned_art_requires_an_explicit_compatible_edit() -> Result<(), &'static str> {
    use verity_out_package::{
        Refusal::{Artwork, Original, Release},
        Saved,
    };
    let effect = Duotone::new([1; 3], [200; 3], 75).ok_or("initial")?;
    let change = Duotone::new([1; 3], [200; 3], 30).ok_or("changed")?;
    let palette = Duotone::new([2; 3], [200; 3], 75).ok_or("new shadows")?;
    let light = Duotone::new([1; 3], [210; 3], 75).ok_or("new highlights")?;
    let seals = [[1; 32], [2; 32]];
    let mut saved = Saved {
        version: 2,
        effect,
        rendition: "print",
        seals,
    };
    assert_eq!(saved.needs_render((2, effect), "print", seals), Ok(false));
    assert_eq!(saved.needs_render((2, change), "print", seals), Ok(true));
    assert_eq!(
        saved.needs_render((1, change), "print", seals),
        Err(Release)
    );
    for next in [palette, light] {
        assert_eq!(saved.needs_render((2, next), "print", seals), Err(Release));
        assert_eq!(saved.needs_render((3, next), "print", seals), Ok(true));
    }
    assert_eq!(saved.needs_render((3, effect), "print", seals), Ok(true));
    assert_eq!(saved.needs_render((2, effect), "copy", seals), Err(Artwork));
    assert_eq!(
        saved.needs_render((2, effect), "print", [[1; 32], [3; 32]]),
        Err(Artwork)
    );
    assert_eq!(
        saved.needs_render((2, effect), "print", [[3; 32], [2; 32]]),
        Err(Original)
    );
    saved.rendition = "";
    assert_eq!(saved.needs_render((2, effect), "", seals), Err(Artwork));
    saved.version = 0;
    assert_eq!(saved.needs_render((1, effect), "", seals), Err(Release));
    Ok(())
}
