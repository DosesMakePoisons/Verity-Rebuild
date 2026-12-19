//! D14. The same relationships through pair controls and one-line Docket requests.
use super::{
    Command, Draft, Edit, Field, Identity, IdentityCounter, Property, Test, edit, explain, length,
    mm, pair, picture, refused,
};
use Relation::{Color, Gap, Placement, Ratio, Rotate, Size};
use verity_numbers::angle::Angle;
use verity_studio::code::{
    Paper,
    picture_trial::{Axis, Link, LinkAction, Relation, Spacing},
};

fn ready() -> Test<(Draft, Identity, Identity)> {
    let fresh = Draft::new(
        IdentityCounter::START,
        &[("@a", mm(90)?, mm(60)?), ("@b", mm(30)?, mm(30)?)],
    )?;
    let a = fresh.id("@a").ok_or("missing A")?;
    let b = fresh.id("@b").ok_or("missing B")?;
    let page = fresh
        .preview_page(Paper::A4.size()?)
        .map_err(explain)?
        .draft;
    let draft = page
        .preview_images("image @a { x: 10mm y: 20mm } image @b { x: 105mm y: 25mm }")
        .map_err(explain)?
        .draft;
    Ok((draft, a, b))
}

fn link(leader: Identity, follower: Identity, properties: &[Relation]) -> Link {
    Link {
        leader,
        follower,
        action: LinkAction::Link,
        properties: properties.iter().copied().collect(),
        except: None,
        locked: false,
    }
}

fn compare(draft: &Draft, request: &Link, text: &str) -> Test<Draft> {
    let typed = draft.preview_link(text).map_err(explain)?;
    assert_eq!(typed, draft.link(request).map_err(explain)?, "{text}");
    Ok(typed.draft)
}

#[test]
fn a_drag_from_either_picture_moves_the_pair_but_a_field_edit_cannot_break_the_link() -> Test {
    let (draft, a, b) = ready()?;
    let command = link(a, b, &[Placement, Gap]);
    let held = compare(&draft, &command, "Link.Placement&Gap: asset 1 & 2")?;
    assert_eq!(
        held,
        compare(&draft, &command, "link.gap & placement: @a & @b")?
    );
    let rule = picture(&held, b)?.link.as_ref().ok_or("missing link")?;
    assert_eq!(rule.leader, a);
    assert_eq!(rule.x, Some(Spacing::After(mm(5)?)));
    assert_eq!(rule.y, Some(Spacing::Offset(mm(5)?)));
    let moved = held.move_by(b, mm(10)?, mm(-5)?).map_err(explain)?;
    assert_eq!(moved, held.move_by(a, mm(10)?, mm(-5)?).map_err(explain)?);
    assert_eq!(
        moved,
        held.preview_text(a, "x: 20mm y: 15mm").map_err(explain)?
    );
    assert_eq!(moved.changed, vec![a, b]);
    let follower = picture(&moved.draft, b)?;
    assert_eq!((follower.left, follower.top), (mm(115)?, mm(20)?));
    refused(&held, b, "x: 80mm")?;
    refused(&held, b, "y: 12mm")?;
    let mut release = command;
    release.action = LinkAction::Unlink;
    let free = compare(&held, &release, "Unlink.Placement&Gap: asset 1 & 2")?;
    assert_eq!(draft, free);
    Ok(())
}

#[test]
fn placement_and_gap_are_independent_choices_when_the_leader_shrinks() -> Test {
    let (draft, a, b) = ready()?;
    for (syntax, choices, x, y) in [
        ("Link.Placement: @a & @b", vec![Placement], 105, 35),
        ("Link.Gap: @a & @b", vec![Gap], 75, 25),
        ("Link.Placement&Gap: @a & @b", vec![Placement, Gap], 75, 35),
    ] {
        let held = compare(&draft, &link(a, b, &choices), syntax)?;
        let smaller = edit(&held, a, "width: 60mm y: 30mm")?;
        let other = picture(&smaller, b)?;
        assert_eq!((other.left, other.top), (mm(x)?, mm(y)?), "{syntax}");
    }
    let together = draft
        .preview_link("Link.Placement&Gap: @a & @b")
        .map_err(explain)?
        .draft;
    let resized = edit(&together, a, "width: 60mm")?;
    let offset = resized
        .preview_link("Unlink.Gap: @a & @b")
        .map_err(explain)?
        .draft;
    assert_eq!(picture(&edit(&offset, a, "width: 90mm")?, b)?.left, mm(75)?);
    Ok(())
}

#[test]
fn either_picture_can_slide_down_its_page_edge_with_x_still_held() -> Test {
    let (draft, a, b) = ready()?;
    let corners = draft
        .preview_images("image @a { align: top left corner } image @b { align: corner top right }")
        .map_err(explain)?
        .draft;
    let mut command = link(a, b, &[Placement, Gap]);
    let both = compare(&corners, &command, "Link.Placement&Gap: asset 1 & 2")?;
    command.except = Some(Axis::Vertical);
    let free = compare(&corners, &command, "Link.Placement&Gap&!Y: asset 1 & 2")?;
    let mut release = link(a, b, &[]);
    release.action = LinkAction::UnlinkAxis(Axis::Vertical);
    assert_eq!(free, compare(&both, &release, "Unlink.Y: asset 1 & 2")?);
    let down = free.move_by(b, mm(0)?, mm(25)?).map_err(explain)?;
    assert_eq!(down.changed, vec![b]);
    let down = down.draft.move_by(a, mm(0)?, mm(15)?).map_err(explain)?;
    assert_eq!(down.changed, vec![a]);
    let first = picture(&down.draft, a)?;
    let second = picture(&down.draft, b)?;
    assert_eq!((first.left, first.top), (mm(0)?, mm(15)?));
    assert_eq!((second.left, second.top), (mm(180)?, mm(25)?));
    assert!(first.horizontal.is_some() && second.horizontal.is_some());
    assert!(
        second
            .link
            .as_ref()
            .is_some_and(|p| p.x.is_some() && p.y.is_none())
    );
    assert!(down.draft.move_by(b, mm(1)?, mm(10)?).is_err());
    assert_eq!(picture(&down.draft, b)?.top, mm(25)?);
    Ok(())
}

#[test]
fn match_color_size_and_rotation_then_release_color_alone() -> Test {
    let (draft, a, b) = ready()?;
    let angle = Angle::new(-12_500_000_000).map_err(|_| "test angle")?;
    let visual = draft
        .preview(
            a,
            &[
                Edit::Set(Property::Color([0xad, 0xd8, 0xe6])),
                Edit::Set(Property::Rotate(angle)),
            ],
        )
        .map_err(explain)?;
    let typed = draft
        .preview_text(a, "color: #ADD8E6 rotate: -12.5°")
        .map_err(explain)?;
    assert_eq!(typed, visual);
    let held = compare(
        &typed.draft,
        &link(a, b, &[Color, Size, Rotate]),
        "Link.Color&Size&Rotate: @a & @b",
    )?;
    let second = picture(&held, b)?;
    assert!(second.color.is_some());
    assert_eq!(second.color, picture(&held, a)?.color);
    assert_eq!(second.rotation, angle);
    assert_eq!((second.width, second.height), (mm(90)?, mm(60)?));
    for field in ["width: 80mm", "height: 20mm", "rotate: 75deg"] {
        assert_eq!(edit(&held, b, field)?, edit(&held, a, field)?);
    }
    let mut release = link(a, b, &[Color]);
    release.action = LinkAction::Unlink;
    let released = compare(&held, &release, "Unlink.Color: @a & @b")?;
    let changed = edit(&released, a, "width: 60mm color: #012abc rotate: 375deg")?;
    let other = picture(&changed, b)?;
    assert_eq!(other.color, second.color);
    assert_ne!(other.color, picture(&changed, a)?.color);
    assert_eq!(other.rotation.count(), 15_000_000_000);
    assert_eq!((other.width, other.height), (mm(60)?, mm(40)?));
    edit(&changed, b, "color: #000000")?;
    Ok(())
}

#[test]
fn share_the_proportions_without_sharing_the_width() -> Test {
    let (draft, a, b) = ready()?;
    let held = compare(&draft, &link(a, b, &[Ratio]), "Link.Ratio: asset 1 & 2")?;
    let second = picture(&held, b)?;
    assert_eq!((second.width, second.height), (mm(30)?, mm(20)?));
    let flatter = edit(&held, a, "resize: stretch height: 45mm")?;
    assert_eq!(picture(&flatter, b)?.height, mm(15)?);
    let wider = edit(&flatter, b, "width: 50mm")?;
    assert_eq!(picture(&wider, b)?.height, mm(25)?);
    assert_eq!(picture(&wider, a)?.width, mm(90)?);
    let shorter = edit(&held, b, "height: 10mm")?;
    assert_eq!(picture(&shorter, b)?.width, mm(15)?);
    assert_eq!(picture(&shorter, a)?.width, mm(90)?);
    let stretched = edit(&held, b, "resize: stretch height: 10mm")?;
    assert_eq!(picture(&stretched, a)?.height, mm(30)?);
    Ok(())
}

#[test]
fn earlier_locked_gap_still_follows_alongside_color_and_rotation() -> Test {
    let (draft, a, b) = pair()?;
    let held = compare(
        &draft,
        &link(a, b, &[Rotate, Color]),
        "Link.Rotate&Color: asset 1 & 2",
    )?;
    let changed = edit(&held, a, "color: #45f7a0 rotate: 10deg width: 60mm")?;
    let other = picture(&changed, b)?;
    assert_eq!(other.left, mm(75)?);
    assert!(other.locked.contains(&Field::Left));
    assert_eq!(other.color, picture(&changed, a)?.color);
    assert_eq!(other.rotation.count(), 10_000_000_000);
    assert!(changed.preview_link("Link.Placement: @a & @b").is_err());
    assert!(changed.command(b, Command::FreezeHere).is_err());
    Ok(())
}

#[test]
fn a_fractional_height_reports_its_loss_only_once() -> Test {
    let draft = Draft::new(
        IdentityCounter::START,
        &[
            ("@a", length(3)?, length(2)?),
            ("@b", length(5)?, length(5)?),
        ],
    )?;
    let b = draft.id("@b").ok_or("missing B")?;
    let link = draft.preview_link("Link.Ratio: @a & @b").map_err(explain)?;
    assert_eq!(picture(&link.draft, b)?.height, length(3)?);
    assert!(matches!(link.losses.as_slice(),[(id,Field::Height,_)] if *id == b));
    let shift = link.draft.preview_text(b, "x: 1mm").map_err(explain)?;
    assert!(shift.losses.is_empty());
    Ok(())
}

#[test]
fn linked_color_can_be_changed_from_either_end_and_conflicts_are_atomic() -> Test {
    let (draft, a, b) = ready()?;
    let held = compare(&draft, &link(a, b, &[Color]), "Link.Color: asset 1 & 2")?;
    let visual = held
        .preview(b, &[Edit::Set(Property::Color([0, 18, 52]))])
        .map_err(explain)?;
    assert_eq!(visual.changed, [a, b]);
    for id in [a, b] {
        assert_eq!(
            visual,
            held.preview_text(id, "color: #001234").map_err(explain)?
        );
    }
    let same = "image @b { color: #001234 } image @a { color: #001234 }";
    assert_eq!(visual, held.preview_images(same).map_err(explain)?);
    let conflict = "image @b { color: #001234 width: 80mm }\nimage @a { color: #FFEEDD }";
    let error = held
        .preview_images(conflict)
        .err()
        .ok_or("accepted different colors")?;
    assert_eq!(error.line, 2);
    assert_eq!(conflict.get(error.span), Some("#FFEEDD"));
    assert_eq!(picture(&held, b)?.width, mm(30)?);
    assert!(picture(&held, a)?.color.is_none() && picture(&held, b)?.color.is_none());
    let locked = held
        .command(a, Command::Lock(Field::Color))
        .map_err(explain)?
        .draft;
    let denied = refused(&locked, b, "color: #ff0000")?;
    assert!(denied.reason.contains("locked"));
    Ok(())
}

#[test]
fn invalid_or_incompatible_pair_requests_do_not_apply_any_part() -> Test {
    let (draft, a, b) = ready()?;
    let locked = edit(&draft, b, "width: 30mm locked")?;
    let before = locked.clone();
    let bad = "Link.Color&Size&Rotate: @a & @b";
    let error = locked
        .preview_link(bad)
        .err()
        .ok_or("linked a protected width")?;
    assert_eq!(bad.get(error.span), Some("@a & @b"));
    assert!(error.reason.contains("locked"));
    assert!(locked.link(&link(a, b, &[Color, Size, Rotate])).is_err());
    assert_eq!(locked, before);
    for text in [
        "Link.Placement: @a & @a",
        "Link.Color&Color: @a & @b",
        "Link.Gap: asset 1 & 0",
        "Link.Color&!X: @a & @b",
        "Unlink.X: @a & @b",
        "Link.Color: asset 1 & 3",
        "Link.Color: @a & @b & @a",
        "Link.Width: @a & @b",
        "Link.Placement&!Z: @a & @b",
    ] {
        assert!(draft.preview_link(text).is_err(), "{text}");
    }
    let unknown = "// 🌊\nLink.Color: @a & @岸";
    let error = draft.preview_link(unknown).err().ok_or("missing target")?;
    assert_eq!(unknown.get(error.span), Some("@岸"));
    assert_eq!((error.line, error.column), (2, 18));
    let overlap = edit(&draft, b, "x: 15mm")?;
    assert!(overlap.preview_link("Link.Gap: @a & @b").is_err());
    let held = overlap
        .preview_link("Link.Placement: @a & @b")
        .map_err(explain)?
        .draft;
    assert!(held.preview_link("Link.Placement: @b & @a").is_err());
    for text in [
        "color: #123",
        "color: #abcdef0",
        "color: #zzzzzz",
        "rotate: 3",
        "rotate: 2rad",
        "rotate: 10.0000000001deg",
    ] {
        refused(&held, a, text)?;
    }
    Ok(())
}

#[test]
fn the_horizontal_axis_can_be_free_while_the_lower_edge_follows_a_vertical_gap() -> Test {
    let (draft, a, b) = ready()?;
    let below = edit(&draft, b, "y: 85mm")?;
    let mut vertical = link(a, b, &[Gap, Placement]);
    vertical.except = Some(Axis::Horizontal);
    let held = compare(&below, &vertical, "Link.Placement&Gap&!X: @a & @b")?;
    let taller = edit(&held, a, "height: 80mm")?;
    let other = picture(&taller, b)?;
    assert_eq!((other.left, other.top), (mm(105)?, mm(105)?));
    let moved = held.move_by(b, mm(-20)?, mm(5)?).map_err(explain)?.draft;
    assert_eq!(picture(&moved, a)?.left, mm(10)?);
    assert_eq!(picture(&moved, a)?.top, mm(25)?);
    assert_eq!(picture(&moved, b)?.left, mm(85)?);
    let mut reversed = link(b, a, &[Gap]);
    reversed.except = Some(Axis::Horizontal);
    let held = compare(&below, &reversed, "Link.Gap&!X: @b & @a")?;
    let taller = edit(&held, a, "height: 80mm")?;
    assert_eq!(picture(&taller, a)?.top, mm(0)?);
    Ok(())
}

#[test]
fn a_late_page_conflict_points_to_the_driving_axis_and_discards_other_edits() -> Test {
    let (draft, a, b) = ready()?;
    let anchored = edit(&draft, b, "align: top")?;
    let held = compare(
        &anchored,
        &link(a, b, &[Placement, Color]),
        "Link.Placement&Color: @a & @b",
    )?;
    let before = held.clone();
    let request = "color: #abcdef\nx: 15mm y: 55mm";
    let error = refused(&held, a, request)?;
    assert!(error.reason.contains("Y Placement"));
    assert_eq!(request.get(error.span), Some("55mm"));
    assert_eq!(before, held);
    Ok(())
}

#[test]
fn every_inspector_choice_can_be_linked_then_released_from_either_end() -> Test {
    use verity_studio::code::picture_trial::RELATIONS;
    let (draft, a, b) = ready()?;
    for term in RELATIONS {
        let instruction = format!("Link.{}: @a & @b", term.name);
        let mut command = link(a, b, &[term.relation]);
        let held = compare(&draft, &command, &instruction)?;
        assert!(!term.help.is_empty());
        command.action = LinkAction::Unlink;
        let release = format!("Unlink.{}: @b & @a", term.name);
        let free = compare(&held, &command, &release)?;
        assert!(picture(&free, b)?.link.is_none());
        let before = picture(&held, b)?;
        let after = picture(&free, b)?;
        assert_eq!((before.width, before.height), (after.width, after.height));
        assert_eq!((before.left, before.top), (after.left, after.top));
    }
    Ok(())
}
