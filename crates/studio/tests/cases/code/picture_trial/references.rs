//! D14. Optional names stay scoped to the trial. @ completion is a read-only query.
use super::{Draft, IdentityCounter, Test, edit, explain, mm, picture};
use verity_studio::code::{
    bindings,
    picture_trial::{Paint, ReferenceKind},
};

fn ready() -> Test<Draft> {
    let draft = Draft::new(
        IdentityCounter::START,
        &[("asset2", mm(20)?, mm(10)?), ("ad-copy", mm(20)?, mm(10)?)],
    )?;
    Ok(draft.preview_images("color blue = #102040 color brand-blue = #345678 image asset2 { color: @blue fill: yellow }").map_err(explain)?.draft)
}

#[test]
fn bare_names_are_the_same_picture_in_blocks_gaps_and_links() -> Test {
    let draft = ready()?;
    let first = draft.id("@asset2").ok_or("asset2")?;
    let second = draft.id("ad-copy").ok_or("ad-copy")?;
    assert_eq!(draft.id("asset2"), Some(first));
    assert_eq!(draft.id("@ad-copy"), Some(second));
    let plain = "image ad-copy { x: 5mm right of asset2 } image asset2 { x: 10mm }";
    let explicit = "image @ad-copy { x: 5mm right of @asset2 } image @asset2 { x: 10mm }";
    let images = draft.preview_images(plain).map_err(explain)?;
    assert_eq!(images, draft.preview_images(explicit).map_err(explain)?);
    assert_eq!(picture(&images.draft, second)?.left, mm(35)?);
    assert_eq!(
        draft
            .preview_link("Follow.Color: asset2->ad-copy")
            .map_err(explain)?,
        draft
            .preview_link("Follow.Color: @asset2 -> @ad-copy")
            .map_err(explain)?
    );
    assert!(
        draft
            .preview_images("image ad-copy { x: 10mm } image @ad-copy { y: 2mm }")
            .is_err()
    );
    assert!(
        Draft::new(
            IdentityCounter::START,
            &[("a", mm(2)?, mm(1)?), ("@a", mm(3)?, mm(2)?)]
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn the_reference_list_filters_by_field_and_inserts_the_selected_custom_color() -> Test {
    let draft = ready()?;
    let a = draft.id("ad-copy").ok_or("ad")?;
    let numbers = bindings::Draft::read_trial(
        "value count = 5 formula total = count * 2",
        IdentityCounter::START,
    )
    .map_err(explain)?;
    let menu = |text: &str| {
        draft
            .reference_menu(text, text.len(), Some(&numbers))
            .ok_or("expected menu")
    };
    let choices = menu("@")?.choices;
    for (kind, name) in [
        (ReferenceKind::Value, "@count"),
        (ReferenceKind::Formula, "@total"),
        (ReferenceKind::Picture, "@asset2"),
    ] {
        assert!(choices.iter().any(|c| c.kind == kind && c.insert == name));
    }
    let mut source = "// 🌊\nfill: @bl".to_owned();
    let offered = menu(&source)?;
    let [row] = offered.choices.as_slice() else {
        return Err("only blue should match".into());
    };
    assert_eq!(row.kind, ReferenceKind::Swatch([16, 32, 64]));
    assert_eq!(source.get(offered.replace.clone()), Some("@bl"));
    source.replace_range(offered.replace, &row.insert);
    let chosen = edit(&draft, a, &source)?;
    assert_eq!(picture(&chosen, a)?.fill_swatch, Some(row.id));
    assert_eq!(menu("color: @")?.choices.len(), 2);
    for text in [
        "Link.Color: @",
        "Follow.Fill: @asset2 -> @",
        "x: 3mm right of @",
        "image @",
    ] {
        let list = menu(text)?;
        assert_eq!(list.choices.len(), 2);
        assert!(
            list.choices
                .iter()
                .all(|c| c.kind == ReferenceKind::Picture)
        );
    }
    let options = menu("Unlock.Fill: ad-copy & asset2 if @")?;
    assert_eq!(options.choices.len(), 2);
    assert!(
        options
            .choices
            .iter()
            .all(|c| matches!(c.kind, ReferenceKind::Value | ReferenceKind::Formula))
    );
    Ok(())
}

#[test]
fn match_suggestions_offer_only_available_colors_and_preserve_surrounding_text() -> Test {
    let draft = ready()?;
    let ad = draft.id("ad-copy").ok_or("ad")?;
    let mut source = "@asset2.c".to_owned();
    let menu = draft
        .reference_menu(&source, source.len(), None)
        .ok_or("menu")?;
    let [choice] = menu.choices.as_slice() else {
        return Err("only source color".into());
    };
    assert_eq!(
        choice.kind,
        ReferenceKind::Match(Paint::Color, [16, 32, 64])
    );
    source.replace_range(menu.replace, &choice.insert);
    assert_eq!(source, "@asset2.color: match");
    edit(&draft, ad, &source)?;
    let inside = draft.reference_menu(&source, 9, None).ok_or("reference")?;
    assert_eq!(source.get(inside.replace), Some("@asset2.color"));
    assert!(
        inside
            .choices
            .iter()
            .any(|item| item.insert == "@asset2.color")
    );
    for text in ["fill: blue", "// @blue", "email@brand", "@@", "@blue "] {
        assert!(
            draft.reference_menu(text, text.len(), None).is_none(),
            "{text}"
        );
    }
    assert!(draft.reference_menu("🌊@", 2, None).is_none());
    Ok(())
}

#[test]
fn trial_values_keep_their_written_spelling_and_the_old_reader_stays_strict() -> Test {
    let source =
        "formula line-total = unit-price * @count\nvalue @unit-price = 30\nvalue count = 4";
    let values = bindings::Draft::read_trial(source, IdentityCounter::START).map_err(explain)?;
    let total = values.id("@line-total").ok_or("total")?;
    let count = values.id("count").ok_or("quantity")?;
    assert_eq!(values.id("line-total"), Some(total));
    assert_eq!(
        values.trial().get(total).ok_or("result")?.amount.spelling(),
        "120"
    );
    let (created, _) = values.create("value another = 1").map_err(explain)?;
    assert_eq!(created.id("line-total"), Some(total));
    let (shown, _) = values
        .preview(count, "5", true)
        .map_err(explain)?
        .visible
        .ok_or("source")?;
    assert_eq!(shown, source.replace("count = 4", "count = 5"));
    assert_eq!(values.source(), source);
    let linked = ready()?
        .preview_link("Link.Color: asset2 & ad-copy")
        .map_err(explain)?
        .draft;
    let rule = linked
        .read_lock_rule(&values, "Lock.Color: asset2 & ad-copy if line-total >= 123")
        .map_err(explain)?;
    assert!(!rule.current().map_err(explain)?.active);
    assert!(rule.preview(count, "5").map_err(explain)?.active);
    assert!(bindings::Draft::read(source, IdentityCounter::START).is_err());
    assert!(
        bindings::Draft::read_trial("value one = 1 value @one = 2", IdentityCounter::START)
            .is_err()
    );
    Ok(())
}

#[test]
fn bare_asset_names_are_distinct_from_numbered_placements() -> Test {
    let draft = Draft::new(
        IdentityCounter::START,
        &[("asset", mm(20)?, mm(10)?), ("asset-two", mm(30)?, mm(20)?)],
    )?;
    let held = draft
        .preview_link("Link.Fill: asset 1 & 2")
        .map_err(explain)?;
    for names in [
        "asset & asset-two",
        "@asset & @asset-two",
        "asset 1 & asset-two",
    ] {
        let source = format!("Link.Fill: {names}");
        assert_eq!(held, draft.preview_link(&source).map_err(explain)?);
    }
    Ok(())
}
