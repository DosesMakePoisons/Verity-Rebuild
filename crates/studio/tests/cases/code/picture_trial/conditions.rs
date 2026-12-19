//! D14. A reader's number changes only the protection the author named.
use super::{Draft, Identity, IdentityCounter, Test, edit, explain, mm, picture, refused};
use verity_document::calculation::{Amount, Quantity, Unit};
use verity_numbers::decimal::Decimal;
use verity_studio::code::{
    bindings,
    picture_trial::{Comparison, Condition, Link, LinkAction, Relation},
};

fn pair() -> Test<(Draft, Identity, Identity)> {
    let fresh = Draft::new(
        IdentityCounter::START,
        &[("@a", mm(90)?, mm(60)?), ("@b", mm(30)?, mm(20)?)],
    )?;
    let a = fresh.id("@a").ok_or("missing A")?;
    let b = fresh.id("@b").ok_or("missing B")?;
    let colored = edit(&fresh, a, "color: #204080 rotate: 30deg")?;
    let held = colored
        .preview_link("Link.Color&Rotate: @a & @b locked")
        .map_err(explain)?
        .draft;
    Ok((held, a, b))
}

fn numbers(source: &str) -> Test<bindings::Draft> {
    bindings::Draft::read(source, IdentityCounter::START).map_err(explain)
}

fn at_least_123(quantity: Identity) -> Test<Condition> {
    Ok(Condition {
        value: quantity,
        comparison: Comparison::AtLeast,
        threshold: Quantity {
            amount: Amount::Fixed(Decimal::new(123, 0).map_err(|_| "decimal")?),
            unit: Unit::default(),
        },
    })
}

#[test]
fn crossing_123_unlocks_color_until_the_reader_goes_below_123() -> Test {
    let (held, a, b) = pair()?;
    let values = numbers("value @quantity = 122")?;
    let quantity = values.id("@quantity").ok_or("quantity")?;
    let change = Link {
        leader: a,
        follower: b,
        action: LinkAction::Unlock,
        properties: [Relation::Color].into(),
        except: None,
        locked: false,
    };
    let condition = at_least_123(quantity)?;
    let control = held
        .lock_rule(&values, &change, condition)
        .map_err(explain)?;
    let line = "Unlock.Color: @a & @b if @quantity >= 123";
    let typed = held.read_lock_rule(&values, line).map_err(explain)?;
    let unprotected = held.link(&change).map_err(explain)?.draft;
    let original = typed.current().map_err(explain)?;
    assert!(!original.active);
    assert_eq!(original.draft, &held);
    for (number, active) in [
        ("122", false),
        ("123", true),
        ("123.000", true),
        ("124", true),
        ("122.999999999999999", false),
        ("123", true),
        ("122", false),
    ] {
        let visible = typed.preview(quantity, number).map_err(explain)?;
        assert_eq!(visible, control.preview(quantity, number).map_err(explain)?);
        assert_eq!(visible.active, active, "{number}");
        assert_eq!(visible.draft, if active { &unprotected } else { &held });
        let other = picture(visible.draft, b)?;
        assert_eq!(other.color, picture(&held, b)?.color);
        assert_eq!(other.rotation, picture(&held, b)?.rotation);
        assert!(
            visible
                .draft
                .preview_link("Unlink.Rotate: @a & @b")
                .is_err()
        );
        assert_eq!(
            visible.draft.preview_link("Unlink.Color: @a & @b").is_ok(),
            active
        );
        let edited = edit(visible.draft, b, "color: #010203")?;
        assert_eq!(picture(&edited, a)?.color, picture(&edited, b)?.color);
    }
    assert_eq!(typed.current().map_err(explain)?, original);
    assert_eq!(values.source(), "value @quantity = 122");
    assert!(held.preview_link(line).is_err());
    Ok(())
}

#[test]
fn a_formula_can_control_protection_without_becoming_editable() -> Test {
    let (held, _, _) = pair()?;
    let values = numbers("value @points = 122999 formula @score = @points / 1000")?;
    let input = values.id("@points").ok_or("points")?;
    let score = values.id("@score").ok_or("score")?;
    let rule = held
        .read_lock_rule(&values, "Unlock.Color: @a & @b if @score>=123.00")
        .map_err(explain)?;
    let below = rule.current().map_err(explain)?;
    assert!(!below.active);
    assert_eq!(below.observed.amount.spelling(), "122999/1000");
    assert!(rule.preview(input, "123000").map_err(explain)?.active);
    assert!(rule.preview(input, "123001").map_err(explain)?.active);
    assert!(rule.preview(score, "0").is_err());
    assert!(rule.preview(input, "not a number").is_err());
    assert_eq!(rule.current().map_err(explain)?, below);
    Ok(())
}

#[test]
fn conditional_locks_expire_without_changing_the_direction_of_follow() -> Test {
    let (held, a, b) = pair()?;
    let free = held
        .preview_link("Unlock.Color: @a & @b")
        .map_err(explain)?
        .draft;
    let follower = free
        .preview_link("Follow.Color: @a -> @b")
        .map_err(explain)?
        .draft;
    let values = numbers("value @quantity = 123")?;
    let input = values.id("@quantity").ok_or("quantity")?;
    let rule = follower
        .read_lock_rule(&values, "Lock.Color: @a & @b if @quantity >= 123")
        .map_err(explain)?;
    let on = rule.current().map_err(explain)?;
    let off = rule.preview(input, "122").map_err(explain)?;
    assert!(on.draft.preview_link("Unlink.Color: @a & @b").is_err());
    assert!(off.draft.preview_link("Unlink.Color: @a & @b").is_ok());
    assert_eq!(off.draft, &follower);
    for state in [on, off] {
        refused(state.draft, b, "color: #ABCDEF")?;
        let changed = edit(state.draft, a, "color: #ABCDEF")?;
        assert_eq!(picture(&changed, a)?.color, picture(&changed, b)?.color);
    }
    Ok(())
}

#[test]
fn each_comparison_uses_exact_amounts_and_matching_units() -> Test {
    let (held, _, _) = pair()?;
    let values = numbers("value @weight = 2.00 [kg]")?;
    let id = values.id("@weight").ok_or("weight")?;
    for (sign, expected) in [
        ("<", [true, false, false]),
        ("<=", [true, true, false]),
        ("=", [false, true, false]),
        ("!=", [true, false, true]),
        (">=", [false, true, true]),
        (">", [false, false, true]),
    ] {
        let source = format!("Unlock.Color: @a & @b if @weight {sign} 2 [kg]");
        let rule = held.read_lock_rule(&values, &source).map_err(explain)?;
        for (number, active) in ["1.99", "2.00", "2.01"].into_iter().zip(expected) {
            let result = rule.preview(id, number).map_err(explain)?;
            assert_eq!(result.active, active, "{source} at {number}");
        }
    }
    Ok(())
}

#[test]
fn errors_in_conditions_and_dependent_values_leave_the_authored_lock_intact() -> Test {
    let (held, _, _) = pair()?;
    let values = numbers("value @n = 1 formula @part = 123 / @n")?;
    let input = values.id("@n").ok_or("input")?;
    let rule = held
        .read_lock_rule(&values, "Unlock.Color: @a & @b if @part >= 123")
        .map_err(explain)?;
    assert!(rule.preview(input, "0").is_err());
    assert!(rule.current().map_err(explain)?.active);
    for (source, word) in [
        (
            "// 🌊\nUnlock.Color: @a & @b if @missing >= 123",
            "@missing",
        ),
        ("Unlock.Color: @a & @b if @n >= 1 [s]", "1 [s]"),
        ("Unlock.Color: @a & @b if @n >= 1 else Unlink", "else"),
        ("Unlock.Color: @a & @b if @n >= 1 >= 0", ">"),
        ("Unlock.Color: @a & @b if @n >= ", ""),
        ("Unlock.Size: @a & @b if @n >= 9", "@a & @b"),
        ("Unlink.Color: @a & @b if @n >= 1", "@a & @b"),
        ("Follow.Color: @a -> @b if @n >= 1", "@a -> @b"),
    ] {
        let error = held
            .read_lock_rule(&values, source)
            .err()
            .ok_or("accepted an invalid rule")?;
        assert_eq!(source.get(error.span), Some(word), "{source}");
    }
    assert!(held.preview_link("Unlink.Color: @a & @b").is_err());
    Ok(())
}
