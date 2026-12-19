//! D14. Link shares, Follow has a source, Lock protects, and only Unlink disconnects.
use super::{
    Command, Draft, Edit, Field, Identity, IdentityCounter, Property, Test, edit, explain, mm,
    picture, refused,
};
use LinkAction::{Follow, Lock, Unlink, Unlock};
use Relation::{Color, Gap, Placement, Ratio, Rotate, Size};
use verity_studio::code::picture_trial::{Axis, Link, LinkAction, Relation, Spacing};

fn ready() -> Test<(Draft, Identity, Identity, Identity)> {
    let fresh = Draft::new(
        IdentityCounter::START,
        &[
            ("@a", mm(90)?, mm(60)?),
            ("@b", mm(30)?, mm(30)?),
            ("@c", mm(10)?, mm(10)?),
        ],
    )?;
    let a = fresh.id("@a").ok_or("missing A")?;
    let b = fresh.id("@b").ok_or("missing B")?;
    let c = fresh.id("@c").ok_or("missing C")?;
    let draft = fresh
        .preview_images("image @a { x: 10mm y: 20mm color: #00AAFF } image @b { x: 105mm y: 25mm }")
        .map_err(explain)?
        .draft;
    Ok((draft, a, b, c))
}

fn operation(pair: (Identity, Identity), action: LinkAction, properties: &[Relation]) -> Link {
    Link {
        leader: pair.0,
        follower: pair.1,
        action,
        properties: properties.iter().copied().collect(),
        except: None,
        locked: false,
    }
}

fn step(draft: &Draft, request: &Link, text: &str) -> Test<Draft> {
    let visual = draft.link(request).map_err(explain)?;
    let typed = draft.preview_link(text).map_err(explain)?;
    assert_eq!(typed, visual, "{text}");
    Ok(typed.draft)
}

fn run(draft: &Draft, text: &str) -> Test<Draft> {
    Ok(draft.preview_link(text).map_err(explain)?.draft)
}

#[test]
fn lock_protects_a_link_unlock_keeps_it_and_unlink_ends_it() -> Test {
    let (draft, a, b, _) = ready()?;
    let pair = (a, b);
    let shared = run(&draft, "Link.Color&Rotate: @a & @b")?;
    let held = step(
        &shared,
        &operation(pair, Lock, &[Color]),
        "Lock.Color: @a & @b",
    )?;
    let before = held.clone();
    let selected = picture(&held, b)?.link.as_ref().ok_or("no pair")?;
    assert!(selected.locks.contains(&(Color, None)));
    for text in [
        "Unlink.Color: @a & @b",
        "Unlink.Rotate&Color: @b & @a",
        "Follow.Color: @a -> @b",
    ] {
        let error = held
            .preview_link(text)
            .err()
            .ok_or("changed a locked link")?;
        assert!(error.reason.contains("locked"));
    }
    assert_eq!(before, held);
    let red = edit(&held, b, "color: #ff0000")?;
    assert_eq!(picture(&red, a)?.color, picture(&red, b)?.color);
    assert_ne!(picture(&red, a)?.color, picture(&draft, a)?.color);
    let unprotected = step(
        &red,
        &operation(pair, Unlock, &[Color]),
        "Unlock.Color: @b & @a",
    )?;
    assert_eq!(unprotected, edit(&shared, a, "color: #ff0000")?);
    let green = edit(&unprotected, b, "color: #00ff00")?;
    assert_eq!(picture(&green, a)?.color, picture(&green, b)?.color);
    let apart = step(
        &green,
        &operation(pair, Unlink, &[Color]),
        "Unlink.Color: @a & @b",
    )?;
    assert_eq!(picture(&apart, b)?.color, picture(&green, b)?.color);
    let changed = edit(&apart, a, "color: #000000 rotate: 90deg")?;
    assert_ne!(picture(&changed, a)?.color, picture(&changed, b)?.color);
    assert_eq!(picture(&changed, b)?.rotation.count(), 90_000_000_000);
    Ok(())
}

#[test]
fn unlocking_an_axis_still_moves_the_pair_until_unlink() -> Test {
    let (draft, a, b, _) = ready()?;
    let pair = (a, b);
    let mut create = operation(pair, LinkAction::Link, &[Placement, Gap]);
    create.locked = true;
    let held = step(&draft, &create, "Link.Placement&Gap: asset 1 & 2 locked")?;
    let free = step(
        &held,
        &operation(pair, LinkAction::UnlockAxis(Axis::Vertical), &[]),
        "Unlock.Y: asset 1 & 2",
    )?;
    assert!(free.preview_link("Unlink.X: @a & @b").is_err());
    assert!(held.preview_link("Unlink.Y: @a & @b").is_err());
    assert_eq!(
        held,
        step(
            &free,
            &operation(pair, LinkAction::LockAxis(Axis::Vertical), &[]),
            "Lock.Y: @a & @b"
        )?
    );
    let moved = free.move_by(b, mm(4)?, mm(10)?).map_err(explain)?.draft;
    assert_eq!(picture(&moved, a)?.top, mm(30)?);
    assert_eq!(picture(&moved, b)?.top, mm(35)?);
    let apart = step(
        &moved,
        &operation(pair, LinkAction::UnlinkAxis(Axis::Vertical), &[]),
        "Unlink.Y: @a & @b",
    )?;
    let moved = apart.move_by(b, mm(1)?, mm(20)?).map_err(explain)?.draft;
    let first = picture(&moved, a)?;
    let second = picture(&moved, b)?;
    assert_eq!((first.left, first.top), (mm(15)?, mm(30)?));
    assert_eq!((second.left, second.top), (mm(110)?, mm(55)?));
    let rule = second.link.as_ref().ok_or("lost horizontal relationship")?;
    assert!(rule.locks.contains(&(Gap, Some(Axis::Horizontal))));
    assert_eq!(rule.x, Some(Spacing::After(mm(5)?)));
    assert!(rule.y.is_none());
    Ok(())
}

#[test]
fn a_follower_cannot_edit_the_source_even_when_the_relationship_is_unlocked() -> Test {
    let (draft, a, b, _) = ready()?;
    let mut follow = operation((a, b), Follow, &[Color, Rotate, Size]);
    follow.locked = true;
    let held = step(&draft, &follow, "Follow.Color&Rotate&Size: @a -> @b locked")?;
    assert_eq!(
        held,
        run(&draft, "follow.size&color&rotation: asset 1 & 2 locked")?
    );
    let edited = edit(&held, a, "width: 60mm color: #345678 rotate: 45deg")?;
    let other = picture(&edited, b)?;
    assert_eq!((other.width, other.height), (mm(60)?, mm(40)?));
    assert_eq!(other.rotation.count(), 45_000_000_000);
    assert_eq!(other.color, picture(&edited, a)?.color);
    assert!(edited.preview_link("Link.Color: @a & @b").is_err());
    let free = run(&edited, "Unlock.Color&Size&Rotate: @a & @b")?;
    for (text, word) in [
        ("color: #fff000", "#fff000"),
        ("rotate: 3deg", "3deg"),
        ("width: 10mm", "10mm"),
        ("height: 9mm", "9mm"),
    ] {
        let error = refused(&free, b, text)?;
        assert_eq!(text.get(error.span), Some(word));
        assert!(error.reason.contains("source"));
    }
    let two_way = run(&free, "Link.Color: @a & @b")?;
    let changed = edit(&two_way, b, "color: #222222")?;
    assert_eq!(picture(&changed, a)?.color, picture(&changed, b)?.color);
    refused(&changed, b, "rotate: 8deg")?;
    let detached = run(&changed, "Unlink.Rotate: @a & @b")?;
    let turn = edit(&detached, b, "rotate: 0deg")?;
    assert_ne!(picture(&turn, a)?.rotation, picture(&turn, b)?.rotation);
    Ok(())
}

#[test]
fn follow_ratio_allows_scaling_and_only_the_source_can_change_proportions() -> Test {
    let (draft, a, b, c) = ready()?;
    let first = step(
        &draft,
        &operation((a, b), Follow, &[Ratio]),
        "Follow.Ratio: @a -> @b",
    )?;
    let chain = run(&first, "Link.Ratio: @b & @c")?;
    let scaled = edit(&chain, b, "width: 45mm")?;
    assert_eq!(picture(&scaled, b)?.height, mm(30)?);
    assert_eq!(picture(&scaled, a)?.width, mm(90)?);
    refused(&scaled, b, "resize: stretch height: 15mm")?;
    refused(&scaled, c, "height & !width: 2mm")?;
    let changed = edit(&scaled, a, "height & !width: 18mm")?;
    assert_eq!(picture(&changed, b)?.height, mm(9)?);
    assert_eq!(picture(&changed, c)?.height, mm(2)?);
    Ok(())
}

#[test]
fn a_two_way_link_downstream_cannot_write_back_across_follow() -> Test {
    let (draft, a, b, c) = ready()?;
    let one_way = run(&draft, "Follow.Color&Size&Placement&Gap&!Y: @a -> @b")?;
    let three = run(&one_way, "Link.Color&Size&Placement: @b & @c")?;
    let before = three.clone();
    refused(&three, c, "color: #FFA000")?;
    refused(&three, c, "width: 30mm")?;
    assert!(three.move_by(c, mm(1)?, mm(25)?).is_err());
    assert_eq!(three, before);
    let moved = three.move_by(c, mm(0)?, mm(25)?).map_err(explain)?.draft;
    assert_eq!(picture(&moved, a)?.top, mm(20)?);
    assert_eq!(picture(&moved, b)?.top, mm(50)?);
    let changed = edit(&moved, a, "x: 20mm width: 60mm color: #220011")?;
    assert_eq!(picture(&changed, b)?.left, mm(85)?);
    assert_eq!(picture(&changed, c)?.left, mm(-20)?);
    assert_eq!(picture(&changed, c)?.width, mm(60)?);
    assert_eq!(picture(&changed, c)?.color, picture(&changed, a)?.color);
    Ok(())
}

#[test]
fn a_pair_lock_and_an_individual_field_lock_are_independent() -> Test {
    let (draft, a, b, _) = ready()?;
    let held = run(&draft, "Link.Color: @a & @b locked")?;
    let fixed = held
        .command(a, Command::Lock(Field::Color))
        .map_err(explain)?
        .draft;
    let unprotected = run(&fixed, "Unlock.Color: @a & @b")?;
    refused(&unprotected, b, "color: #123456")?;
    assert!(picture(&unprotected, a)?.locked.contains(&Field::Color));
    let editable = fixed
        .command(a, Command::Unlock(Field::Color))
        .map_err(explain)?
        .draft;
    assert!(editable.preview_link("Unlink.Color: @a & @b").is_err());
    let chosen = editable
        .preview(a, &[Edit::Set(Property::Color([1, 2, 3]))])
        .map_err(explain)?;
    assert_eq!(chosen.changed, [a, b]);
    Ok(())
}

#[test]
fn follow_direction_is_explicit_even_with_tight_arrows_and_hyphenated_names() -> Test {
    let draft = Draft::new(
        IdentityCounter::START,
        &[
            ("@sea-view", mm(30)?, mm(20)?),
            ("@small-copy", mm(9)?, mm(8)?),
        ],
    )?;
    let first = draft.id("@sea-view").ok_or("source")?;
    let second = draft.id("@small-copy").ok_or("copy")?;
    let pair = (first, second);
    let held = step(
        &draft,
        &operation(pair, Follow, &[Size]),
        "Follow.Size:@sea-view->@small-copy",
    )?;
    assert_eq!(held, run(&draft, "Follow.Size: asset 1 -> 2")?);
    assert_eq!(picture(&held, second)?.width, mm(30)?);
    let source = "Follow.Size: @no-such-picture->@small-copy";
    let error = draft.preview_link(source).err().ok_or("missing picture")?;
    assert_eq!(source.get(error.span), Some("@no-such-picture"));
    for bad in [
        "Link.Size: @sea-view -> @small-copy",
        "Follow.Size: @sea-view <- @small-copy",
        "Follow.Size: @sea-view->@small-copy locked locked",
        "Unlock.Size: @sea-view & @small-copy locked",
        "Unlink.Size: @sea-view & @sea-view",
        "Lock.Size&!Y: @sea-view & @small-copy",
        "Lock.Color&Size: @sea-view & @small-copy",
        "Follow.Size: @small-copy -> @sea-view",
        "Link.Ratio: @sea-view & @small-copy",
    ] {
        assert!(held.preview_link(bad).is_err(), "{bad}");
    }
    Ok(())
}

#[test]
fn unlocking_the_gap_leaves_placement_protected_and_linked() -> Test {
    let (draft, a, b, _) = ready()?;
    let both = run(&draft, "Link.Placement&Gap: @a & @b locked")?;
    let only_placement_locked = run(&both, "Unlock.Gap: @a & @b")?;
    assert!(
        only_placement_locked
            .preview_link("Unlink.Placement: @a & @b")
            .is_err()
    );
    let smaller = edit(&only_placement_locked, a, "width: 60mm")?;
    assert_eq!(picture(&smaller, b)?.left, mm(75)?);
    let without_gap = run(&smaller, "Unlink.Gap: @a & @b")?;
    assert!(
        without_gap
            .preview_link("Unlink.Placement: @a & @b")
            .is_err()
    );
    let larger = edit(&without_gap, a, "width: 90mm")?;
    assert_eq!(picture(&larger, b)?.left, mm(75)?);
    let shifted = larger.move_by(b, mm(10)?, mm(0)?).map_err(explain)?;
    assert_eq!(picture(&shifted.draft, a)?.left, mm(20)?);
    Ok(())
}
