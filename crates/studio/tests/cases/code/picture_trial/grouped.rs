//! D14. One operation can span lines without changing which fields it affects.
use super::{
    Command, Draft, Edit, FIELDS, Field, Identity, IdentityCounter, Resize, Test, edit, explain,
    mm, pair, picture, refused,
};
use verity_document::PageSize;
use verity_studio::code::{
    Paper, bindings,
    picture_trial::{Align, Axis, Sizing, Third},
};

const GROUP: &str = "x & width & !height: 3/3rd of page align middle to middle";

fn ready() -> Test<(Draft, Identity, Identity)> {
    let (draft, first, second) = pair()?;
    let page = draft
        .preview_page(Paper::A4.size()?)
        .map_err(explain)?
        .draft;
    Ok((page, first, second))
}

#[test]
fn one_line_breaks_and_visual_requests_agree() -> Test {
    let (draft, first, second) = ready()?;
    let visual = draft
        .preview(
            first,
            &[Edit::FillThird(
                Axis::Horizontal,
                Third::Last,
                Align::Center,
                Sizing::KeepOther,
            )],
        )
        .map_err(explain)?;
    for spelling in [
        GROUP,
        "x & width & !height: 3/3rd of page\n  align middle to middle",
        "x & width\r\n & !height: right third of page // Last column\r\n align center",
        "x&width&!height:3/3rd of page",
    ] {
        let typed = draft.preview_text(first, spelling).map_err(explain)?;
        assert_eq!(typed, visual, "{spelling}");
    }
    let shown = picture(&visual.draft, first)?;
    assert_eq!(
        (shown.left, shown.width, shown.height),
        (mm(140)?, mm(70)?, mm(60)?)
    );
    assert_eq!(shown.resize, Resize::Proportional);
    assert!(shown.locked.is_empty());
    assert_eq!(visual.proportions_changed, [first]);
    assert_eq!(picture(&visual.draft, second)?.left, mm(215)?);
    let again = visual.draft.preview_text(first, GROUP).map_err(explain)?;
    assert!(again.changed.is_empty() && again.proportions_changed.is_empty());
    let next = edit(&visual.draft, first, "width: 35mm")?;
    assert_eq!(picture(&next, first)?.height, mm(30)?);
    assert_eq!(picture(&draft, first)?.width, mm(90)?);
    Ok(())
}

#[test]
fn position_follows_the_page_and_size_is_chosen_once() -> Test {
    let (draft, first, _) = ready()?;
    let grouped = edit(&draft, first, GROUP)?;
    let wider = PageSize {
        width: mm(240)?,
        height: mm(300)?,
    };
    let next = grouped.preview_page(wider).map_err(explain)?.draft;
    let image = picture(&next, first)?;
    assert_eq!(
        (image.left, image.width, image.height),
        (mm(165)?, mm(70)?, mm(60)?)
    );
    let resized = edit(&next, first, GROUP)?;
    assert_eq!(picture(&resized, first)?.width, mm(80)?);
    let free = edit(&draft, first, "width & !height: 70mm")?;
    assert_eq!(edit(&free, first, "x: 3/3rd of page")?, grouped);
    let proportional = edit(&draft, first, "x & width: 3/3rd of page")?;
    assert_eq!(picture(&proportional, first)?.height.count(), 6_720_000);
    Ok(())
}

#[test]
fn y_groups_keep_the_imported_width_and_place_a_row() -> Test {
    let blank = Draft::new(IdentityCounter::START, &[("@photo", mm(50)?, mm(20)?)])?;
    let id = blank.id("@photo").ok_or("photo")?;
    let draft = blank
        .preview_page(Paper::A4.size()?)
        .map_err(explain)?
        .draft;
    let from_text = draft
        .preview_text(
            id,
            "y & height & !width: 2/3rd of page align middle to middle",
        )
        .map_err(explain)?;
    let visual = draft
        .preview(
            id,
            &[Edit::FillThird(
                Axis::Vertical,
                Third::Middle,
                Align::Center,
                Sizing::KeepOther,
            )],
        )
        .map_err(explain)?;
    assert_eq!(from_text, visual);
    let image = picture(&from_text.draft, id)?;
    assert_eq!(
        (image.top, image.width, image.height),
        (mm(99)?, mm(50)?, mm(99)?)
    );
    assert_eq!(from_text.proportions_changed, [id]);
    let next = edit(&from_text.draft, id, "height & !width: 80mm")?;
    assert_eq!(picture(&next, id)?.width, mm(50)?);
    Ok(())
}

#[test]
fn an_exclusion_never_unlocks_or_silently_overwrites_another_instruction() -> Test {
    let (draft, first, second) = ready()?;
    let fixed = draft
        .command(first, Command::Lock(Field::Height))
        .map_err(explain)?
        .draft;
    let next = edit(&fixed, first, GROUP)?;
    assert!(picture(&next, first)?.locked.contains(&Field::Height));
    refused(&next, first, "height: 55mm")?;
    for field in [Field::Left, Field::Width, Field::Resize] {
        let locked = draft
            .command(first, Command::Lock(field))
            .map_err(explain)?
            .draft;
        let original = locked.clone();
        refused(&locked, first, GROUP)?;
        assert_eq!(locked, original);
    }
    refused(&draft, second, GROUP)?;
    for bad in [
        "x & height: 3/3rd of page",
        "x & width & !width: 3/3rd of page",
        "x & width & !height: 3/3rd of page height: 60mm",
        "width: 50mm x & width: 3/3rd of page",
        "x & width: 3/3rd of page locked",
        "x & width: 3/3 of page",
        "x & width: 3/3rd of page align middle to",
        "y & height: 4/3rd of page",
        "width & !height: 60mm height & !width: 55mm",
    ] {
        refused(&draft, first, bad)?;
    }
    let source = "x & width & !height: 3/3rd of page\n  align middle to nowhere";
    let error = refused(&draft, first, source)?;
    assert_eq!(
        (error.line, error.column, source.get(error.span)),
        (2, 19, Some("nowhere"))
    );
    assert!(bindings::Draft::read(GROUP, IdentityCounter::START).is_err());
    Ok(())
}

#[test]
fn inspector_names_and_short_forms_share_existing_properties() -> Test {
    let (draft, first, second) = ready()?;
    for (name, label) in [("x", "X Placement"), ("y", "Y Placement")] {
        assert_eq!(
            FIELDS
                .iter()
                .find(|term| term.name == name)
                .map(|term| term.label),
            Some(label)
        );
    }
    assert_eq!(
        edit(&draft, first, "x: 25mm y: 1 in")?,
        edit(&draft, first, "left: 25mm top: 72pt")?
    );
    assert_eq!(edit(&draft, second, "x: 5mm right of @a locked")?, draft);
    assert_eq!(
        edit(&draft, first, "y: 1/3rd of page")?,
        edit(&draft, first, "vertical: top third of page")?
    );
    refused(&draft, first, "x: 30mm left: 20mm")?;
    refused(&draft, first, "y: 10mm vertical: bottom third of page")?;
    Ok(())
}

#[test]
fn placement_units_are_read_without_rewriting_the_input() -> Test {
    let (draft, first, _) = ready()?;
    for number in ["240mm", "24 cm", ".24m", "0.240 m"] {
        let next = edit(&draft, first, &format!("x: {number}"))?;
        assert_eq!(picture(&next, first)?.left, mm(240)?);
    }
    for number in ["1\"", "1 in", "1 inch", "25.4mm", "72pt"] {
        let next = edit(&draft, first, &format!("y: {number}"))?;
        assert_eq!(picture(&next, first)?.top.count(), 3_657_600);
    }
    for source in ["x: . 24m", "x: .2.4m", "x: 1.2.3in", "x: 1\"\""] {
        refused(&draft, first, source)?;
    }
    assert!(verity_studio::code::measure(".24m").is_err());
    assert!(verity_studio::code::measure("1\"").is_err());
    Ok(())
}
