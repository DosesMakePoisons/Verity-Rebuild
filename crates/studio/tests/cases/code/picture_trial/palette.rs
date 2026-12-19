//! D14. Standard names, authored swatches, live references and a one-time match.
use super::{
    Draft, Edit, Identity, IdentityCounter, Property, Test, edit, explain, mm, picture, refused,
};
use verity_document::publication::{ColorSpec, RgbSpace};
use verity_studio::code::picture_trial::Paint;

const BRAND: &str = "color blue = #0055AA\ncolor brand-gold = #F0B000";
const ORIGINAL: &str = "// Launch palette 🌊\r\ncolor blue = #0055AA\r\nimage ad { fill:  @blue  color: red }\r\nimage @asset2 { color: @blue fill: navy }\r\n";

fn ready() -> Test<(Draft, Identity, Identity)> {
    let draft = Draft::new(
        IdentityCounter::START,
        &[("ad", mm(90)?, mm(60)?), ("@asset2", mm(30)?, mm(20)?)],
    )?;
    let a = draft.id("@ad").ok_or("ad")?;
    let b = draft.id("asset2").ok_or("asset2")?;
    Ok((draft, a, b))
}

#[test]
fn standard_blue_and_our_blue_are_independent_even_with_the_same_name() -> Test {
    let (draft, a, b) = ready()?;
    let brand = draft.preview_images(BRAND).map_err(explain)?.draft;
    let blue = brand.swatch("blue").ok_or("blue")?;
    assert_eq!(Some(blue), brand.swatch("@blue"));
    let typed = brand
        .preview_text(a, "fill: blue color: @blue")
        .map_err(explain)?;
    let visual = brand
        .preview(
            a,
            &[
                Edit::Set(Property::Fill([0, 0, 255])),
                Edit::Set(Property::Swatch(Paint::Color, blue.id)),
            ],
        )
        .map_err(explain)?;
    assert_eq!(visual, typed);
    let item = picture(&typed.draft, a)?;
    assert_eq!(
        item.fill,
        Some(ColorSpec::Rgb(RgbSpace::Srgb, [0, 0, 65535]))
    );
    assert_eq!(
        item.color,
        Some(ColorSpec::Rgb(RgbSpace::Srgb, [0, 0x5555, 0xaaaa]))
    );
    assert_eq!(item.fill_swatch, None);
    let combined = edit(&typed.draft, b, "fill: @blue locked color: brand-gold")?;
    assert_eq!(
        combined,
        edit(&typed.draft, b, "fill: @blue locked color: @brand-gold")?
    );
    let updated = combined
        .preview_images("color @blue = #112233")
        .map_err(explain)?;
    assert_eq!(
        updated,
        combined
            .define_color("blue", [17, 34, 51])
            .map_err(explain)?
    );
    assert_eq!(updated.changed, [a, b]);
    let second = picture(&updated.draft, b)?;
    assert_eq!(second.fill_swatch, Some(blue.id));
    assert_eq!(second.fill, picture(&updated.draft, a)?.color);
    assert_eq!(picture(&updated.draft, a)?.fill, item.fill);
    assert_eq!(second.color, picture(&combined, b)?.color);
    refused(&updated.draft, b, "fill: #112233")?;
    assert_eq!(brand.swatch("blue").ok_or("lost color")?.rgb, [0, 85, 170]);
    Ok(())
}

#[test]
fn match_copies_the_opening_color_and_does_not_establish_a_link() -> Test {
    let (draft, a, b) = ready()?;
    let base = draft.preview_images(ORIGINAL).map_err(explain)?.draft;
    let typed = base
        .preview_text(a, "@asset2.color: match")
        .map_err(explain)?;
    assert_eq!(
        typed,
        base.preview(a, &[Edit::Match(Paint::Color, b)])
            .map_err(explain)?
    );
    assert_eq!(
        typed,
        base.preview_text(a, "asset2.color: match")
            .map_err(explain)?
    );
    let matched = picture(&typed.draft, a)?;
    assert_eq!(matched.color, picture(&base, b)?.color);
    assert!(matched.link.is_none() && matched.color_swatch.is_none());
    assert_eq!(matched.fill, picture(&base, a)?.fill);
    let changed = typed
        .draft
        .define_color("blue", [12, 34, 56])
        .map_err(explain)?
        .draft;
    assert_eq!(picture(&changed, a)?.color, matched.color);
    assert_ne!(picture(&changed, b)?.color, matched.color);
    let later = edit(&changed, b, "color: red")?;
    assert_eq!(picture(&later, a)?.color, matched.color);
    let simultaneous = base
        .preview_images("image asset2 { color: red } image ad { @asset2.color: match }")
        .map_err(explain)?;
    assert_eq!(picture(&simultaneous.draft, a)?.color, matched.color);
    assert_ne!(picture(&simultaneous.draft, b)?.color, matched.color);
    Ok(())
}

#[test]
fn revert_returns_the_authors_exact_spelling_and_binding_after_a_temporary_change() -> Test {
    let (draft, a, b) = ready()?;
    let mut view = draft.read_pictures(ORIGINAL).map_err(explain)?;
    let original = view.current().clone();
    view.preview_text(a, "@asset2.fill: match")
        .map_err(explain)?;
    let preview = view.current().clone();
    assert_eq!(picture(&preview, a)?.fill, picture(&preview, b)?.fill);
    assert_eq!(picture(&preview, a)?.fill_swatch, None);
    assert!(view.preview_text(a, "fill: @missing").is_err());
    assert_eq!(view.current(), &preview);
    view.revert();
    assert_eq!(view.source().as_bytes(), ORIGINAL.as_bytes());
    assert_eq!(view.current(), &original);
    view.preview(a, &[Edit::Match(Paint::Fill, b)])
        .map_err(explain)?;
    assert_eq!(view.current(), &preview);
    view.revert();
    view.preview_link("Follow.Fill: asset2 -> ad")
        .map_err(explain)?;
    assert!(picture(view.current(), a)?.link.is_some());
    view.revert();
    assert_eq!(view.current(), &original);
    assert_eq!(view.source(), ORIGINAL);
    let changed = view
        .current()
        .define_color("blue", [0, 20, 70])
        .map_err(explain)?;
    assert_eq!(changed.changed, [a, b]);
    assert_ne!(
        picture(&changed.draft, a)?.fill,
        picture(&original, a)?.fill
    );
    Ok(())
}

#[test]
fn linked_fill_and_picture_color_change_independently() -> Test {
    let (draft, a, b) = ready()?;
    let base = draft.preview_images(ORIGINAL).map_err(explain)?.draft;
    let linked = base
        .preview_link("Link.Fill: ad & asset2 locked")
        .map_err(explain)?
        .draft;
    let update = linked
        .define_color("blue", [40, 50, 60])
        .map_err(explain)?
        .draft;
    assert_eq!(picture(&update, a)?.fill, picture(&update, b)?.fill);
    assert_eq!(picture(&update, a)?.color, picture(&base, a)?.color);
    let changed = edit(&update, b, "fill: yellow")?;
    assert_eq!(picture(&changed, a)?.fill, picture(&changed, b)?.fill);
    assert!(changed.preview_link("Unlink.Fill: ad & asset2").is_err());
    let follow = base
        .preview_link("Follow.Fill: ad -> asset2")
        .map_err(explain)?
        .draft;
    refused(&follow, b, "fill: green")?;
    assert_eq!(picture(&follow, b)?.fill, picture(&base, a)?.fill);
    Ok(())
}

#[test]
fn bad_references_never_fall_back_to_a_builtin_or_apply_a_partial_palette() -> Test {
    let (draft, a, b) = ready()?;
    let before = draft.clone();
    let missing = "width: 25mm\n fill: @blue";
    let error = refused(&draft, a, missing)?;
    assert_eq!(missing.get(error.span), Some("@blue"));
    assert_eq!((error.line, error.column), (2, 8));
    for bad in [
        "fill: @@blue",
        "color: unknown",
        "@asset2.color: match",
        "asset2.fill: match",
        "@nobody.color: match",
        "@asset2.height: match",
        "fill: blue fill: red",
    ] {
        refused(&draft, a, bad)?;
    }
    for bad in [
        "color blue = red color @blue = #123456",
        "color blue = #abc",
        "color @gold = @blue",
        "color blue = red image ad { fill: @missing }",
        "color @ = green",
        "color 123 = orange",
    ] {
        assert!(draft.preview_images(bad).is_err(), "{bad}");
    }
    assert!(
        draft
            .preview(a, &[Edit::Set(Property::Swatch(Paint::Fill, b))])
            .is_err()
    );
    assert_eq!(draft, before);
    Ok(())
}
