//! D14 page design comparisons. All pictures and edits stay inside Studio.
use super::{Test, explain};
use verity_document::{Identity, IdentityCounter, fixtures::length};
use verity_numbers::{
    length::Length,
    rounding::{Cause, Loss},
};
use verity_studio::code::{
    Diagnostic,
    picture_trial::{Command, Draft, Edit, FIELDS, Field, Gap, Picture, Property, Resize},
};

const PAIR: &str = "image @a {
  left: 10mm
  top: 20mm
  width: 90mm
}
image @b {
  left: 5mm right of @a locked
  top: 20mm
  width: 30mm
}";

fn mm(amount: i64) -> Test<Length> {
    length(amount.checked_mul(144_000).ok_or("test length")?)
}

fn pair() -> Test<(Draft, Identity, Identity)> {
    let fresh = Draft::new(
        IdentityCounter::START,
        &[("@a", mm(90)?, mm(60)?), ("@b", mm(30)?, mm(20)?)],
    )?;
    let first = fresh.id("@a").ok_or("missing A")?;
    let second = fresh.id("@b").ok_or("missing B")?;
    let draft = fresh.preview_images(PAIR).map_err(explain)?.draft;
    let gap = Gap {
        after: first,
        distance: mm(5)?,
    };
    let moved = fresh
        .preview(
            first,
            &[
                Edit::Set(Property::Left(mm(10)?)),
                Edit::Set(Property::Top(mm(20)?)),
            ],
        )
        .map_err(explain)?;
    let linked = moved
        .draft
        .preview(
            second,
            &[
                Edit::SetLocked(Property::RightOf(gap)),
                Edit::Set(Property::Top(mm(20)?)),
            ],
        )
        .map_err(explain)?;
    assert_eq!(draft, linked.draft);
    assert_eq!(picture(&draft, second)?.left, mm(105)?);
    Ok((draft, first, second))
}

fn picture(draft: &Draft, id: Identity) -> Test<&Picture> {
    draft.picture(id).ok_or_else(|| "missing picture".into())
}

fn edit(draft: &Draft, id: Identity, text: &str) -> Test<Draft> {
    Ok(draft.preview_text(id, text).map_err(explain)?.draft)
}

fn refused(draft: &Draft, id: Identity, text: &str) -> Test<Diagnostic> {
    draft
        .preview_text(id, text)
        .err()
        .ok_or_else(|| format!("accepted {text}"))
}

#[path = "picture_trial/alignment.rs"]
mod alignment;
#[path = "picture_trial/anchors.rs"]
mod anchors;
#[path = "picture_trial/border.rs"]
mod border;
#[path = "picture_trial/conditions.rs"]
mod conditions;
#[path = "picture_trial/grouped.rs"]
mod grouped;
#[path = "picture_trial/limits.rs"]
mod limits;
#[path = "picture_trial/links.rs"]
mod links;
#[path = "picture_trial/palette.rs"]
mod palette;
#[path = "picture_trial/references.rs"]
mod references;
#[path = "picture_trial/relationships.rs"]
mod relationships;
#[path = "picture_trial/shapes.rs"]
mod shapes;
#[path = "picture_trial/sharing.rs"]
mod sharing;

// D14. Independent visible edges, height, follower and hidden source fractions.
#[test]
fn five_width_choices_match_the_buttons() -> Test {
    use Resize::{CropBoth, CropLeft, CropRight, Proportional, Stretch};
    let (draft, first, second) = pair()?;
    let before = draft.clone();
    let width = Edit::Set(Property::Width(mm(60)?));
    let cases = [
        ("proportional", Proportional, [10, 70, 40, 75], (0, 1, 0, 1)),
        ("stretch", Stretch, [10, 70, 60, 75], (0, 1, 0, 1)),
        ("crop left", CropLeft, [40, 100, 60, 105], (1, 3, 0, 1)),
        ("crop right", CropRight, [10, 70, 60, 75], (0, 1, 1, 3)),
        ("crop both sides", CropBoth, [25, 85, 60, 90], (1, 6, 1, 6)),
    ];
    for (word, mode, [left, right, high, follower], hidden) in cases {
        let button = draft
            .preview(first, &[Edit::Set(Property::Resize(mode)), width])
            .map_err(explain)?;
        let text = format!("width: 60mm\nresize: {word}");
        let typed = draft.preview_text(first, &text).map_err(explain)?;
        assert_eq!(typed, button, "{word}");
        assert!(typed.losses.is_empty());
        let chosen = edit(&draft, first, &format!("resize: {word}"))?;
        assert_eq!(edit(&chosen, first, "width: 60mm")?, typed.draft, "{word}");
        let image = picture(&typed.draft, first)?;
        assert_eq!(
            (image.left, image.width, image.height),
            (mm(left)?, mm(60)?, mm(high)?),
            "{word}"
        );
        assert_eq!(image.left.plus(image.width), Ok(mm(right)?), "{word}");
        let (start, end) = image.hidden;
        assert_eq!(
            (start.top(), start.bottom(), end.top(), end.bottom()),
            hidden,
            "{word}"
        );
        let next = picture(&typed.draft, second)?;
        assert_eq!((next.left, next.top), (mm(follower)?, mm(20)?), "{word}");
        assert!(next.locked.contains(&Field::Left));
        assert_eq!(
            next.follows,
            Some(Gap {
                after: first,
                distance: mm(5)?
            })
        );
        let changed = if follower == 105 {
            vec![first]
        } else {
            vec![first, second]
        };
        assert_eq!(typed.changed, changed);
        let repeated = typed.draft.preview_text(first, &text).map_err(explain)?;
        assert!(repeated.changed.is_empty(), "{word}");
        assert_eq!(repeated.draft, typed.draft, "{word}");
    }
    assert_eq!(draft, before);
    Ok(())
}

// D14. A lock protects the instruction even when a different field drives the edit.
#[test]
fn proportions_and_locks_work_in_both_directions() -> Test {
    let (draft, first, _) = pair()?;
    let narrow = edit(&draft, first, "width: 60mm")?;
    assert_eq!(narrow, edit(&draft, first, "height: 40mm")?);
    assert_eq!(narrow, edit(&draft, first, "height: 40mm width: 6 cm")?);
    assert_eq!(picture(&narrow, first)?.height, mm(40)?);
    let fixed = edit(&draft, first, "width: 90mm locked")?;
    let padlock = draft
        .command(first, Command::Lock(Field::Width))
        .map_err(explain)?;
    assert_eq!(padlock.draft, fixed);
    let text = "top: 10mm locked\nheight: 40mm";
    let error = refused(&fixed, first, text)?;
    assert!(
        error
            .reason
            .contains("Height 40 mm would change locked width to 60 mm")
    );
    assert_eq!(
        (error.line, error.column, text.get(error.span)),
        (2, 9, Some("40mm"))
    );
    let visual = fixed.preview(
        first,
        &[
            Edit::SetLocked(Property::Top(mm(10)?)),
            Edit::Set(Property::Height(mm(40)?)),
        ],
    );
    assert_eq!(
        visual.err().ok_or("changed locked width")?.reason,
        error.reason
    );
    assert_eq!(fixed, padlock.draft);
    let stretched = edit(&fixed, first, "height: 40mm resize: stretch")?;
    assert_eq!(picture(&stretched, first)?.width, mm(90)?);
    assert_eq!(picture(&stretched, first)?.height, mm(40)?);
    for (lock, conflict) in [
        ("left: 10mm locked", "resize: crop left width: 60mm"),
        ("left: 10mm locked", "resize: crop both sides width: 60mm"),
        ("top: 20mm locked", "top: 18mm"),
        ("height: 60mm locked", "width: 60mm"),
        ("resize: proportional locked", "resize: stretch width: 60mm"),
    ] {
        let locked = edit(&draft, first, lock)?;
        assert!(
            refused(&locked, first, conflict)?.reason.contains("locked"),
            "{lock}"
        );
    }
    Ok(())
}

// D14. Asking where a picture is, keeping a gap and setting it once have distinct effects.
#[test]
fn inspection_and_one_time_commands_do_not_install_a_link() -> Test {
    let (draft, first, second) = pair()?;
    let gap = Gap {
        after: first,
        distance: mm(5)?,
    };
    let before = draft.clone();
    assert_eq!(picture(&draft, second)?.follows, Some(gap));
    assert!(draft.command(second, Command::FreezeHere).is_err());
    assert!(draft.command(second, Command::SetGapOnce(gap)).is_err());
    refused(&draft, second, "left: 6mm right of @a")?;
    refused(&draft, second, "left: 105mm")?;
    let vertical = edit(&draft, second, "top: -2 cm")?;
    assert_eq!(picture(&vertical, second)?.top, mm(-20)?);
    assert_eq!(picture(&vertical, second)?.follows, Some(gap));
    assert_eq!(draft, before);
    let free = draft
        .command(second, Command::Unlock(Field::Left))
        .map_err(explain)?
        .draft;
    let frozen = free
        .command(second, Command::FreezeHere)
        .map_err(explain)?
        .draft;
    let moved = edit(&frozen, second, "left: 12mm")?;
    let once = moved
        .command(second, Command::SetGapOnce(gap))
        .map_err(explain)?
        .draft;
    assert_eq!(once, frozen);
    assert_eq!(picture(&once, second)?.follows, None);
    let following = edit(&free, second, "left: 7mm right of @a")?;
    for (source, left) in [(&once, 105), (&free, 75), (&following, 77)] {
        let next = edit(source, first, "width: 60mm")?;
        assert_eq!(picture(&next, second)?.left, mm(left)?);
    }
    Ok(())
}

// N3 and D14. Typed and coupled dimensions report separate signed losses.
#[test]
fn losses_identity_and_field_vocabulary() -> Test {
    let (draft, first, second) = pair()?;
    let example = draft
        .preview_page(verity_studio::code::Paper::A4.size()?)
        .map_err(explain)?
        .draft
        .command(second, Command::Unlock(Field::Left))
        .map_err(explain)?
        .draft
        .command(second, Command::FreezeHere)
        .map_err(explain)?
        .draft;
    for term in FIELDS {
        assert!(term.example.starts_with(term.name));
        example
            .preview_text(second, term.example)
            .map_err(explain)?;
        for alias in term.search {
            refused(&draft, second, &format!("{alias}: 5mm"))?;
        }
    }
    let preview = draft
        .preview_text(first, "width: 0.00001mm")
        .map_err(explain)?;
    let [(who, Field::Width, typed), (_, Field::Height, scaled)] = preview.losses.as_slice() else {
        return Err("missing typed or proportional loss".into());
    };
    assert_eq!(*who, first);
    assert_eq!(
        (typed.cause(), scaled.cause()),
        (Cause::Typed, Cause::Scale)
    );
    let (Loss::Exact(width), Loss::Exact(height)) = (typed.lost(), scaled.lost()) else {
        return Err("missing exact losses".into());
    };
    assert_eq!((width.top(), width.bottom()), (-11, 25));
    assert_eq!((height.top(), height.bottom()), (1, 3));
    Ok(())
}
