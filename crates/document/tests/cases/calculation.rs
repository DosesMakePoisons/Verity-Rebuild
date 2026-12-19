//! D11 calculation checks independent of the Studio reader.
//! Used by: the Document cases program.
use verity_document::{
    Identity,
    calculation::{Amount, Definition, Operation, Problem, Quantity, Step, Trial, Unit},
};
use verity_numbers::decimal::Decimal;

type Check<T = ()> = Result<T, String>;

fn fixed(digits: i64, places: u8) -> Check<Amount> {
    Decimal::new(digits, places)
        .map(Amount::Fixed)
        .map_err(|e| format!("{e:?}"))
}

fn unit(name: &str) -> Check<Unit> {
    Unit::named(name).ok_or_else(|| format!("Missing {name}"))
}

fn key(value: u64) -> Check<Identity> {
    Identity::new(value).ok_or_else(|| format!("Invalid identity {value}"))
}

fn answer(trial: &Trial, id: Identity) -> Check<Quantity> {
    trial.get(id).ok_or_else(|| format!("Missing {id:?}"))
}

// D11. Unit powers, the published pressure control and its downstream label.
#[test]
fn a_change_reaches_only_consumers_of_changed_answers() -> Check {
    let (pressure, label, speed, unrelated) = (key(3)?, key(4)?, key(5)?, key(6)?);
    let metre = unit("m")?;
    let velocity = metre.combine(unit("s")?, -1).ok_or("speed")?;
    let density = unit("kg")?.combine(metre, -3).ok_or("density")?;
    let pa = unit("Pa")?;
    assert_ne!(pa, Unit::default());
    assert_eq!(Unit::named("pa"), None);
    let input = Quantity {
        amount: fixed(3, 0)?,
        unit: velocity,
    };
    let mass = Quantity {
        amount: fixed(1000, 0)?,
        unit: density,
    };
    let two = Quantity {
        amount: fixed(2, 0)?,
        unit: Unit::default(),
    };
    let steps = vec![
        Step::Literal(mass),
        Step::Read(speed),
        Step::Square,
        Step::Pair(Operation::Multiply),
        Step::Literal(two),
        Step::Pair(Operation::Divide),
    ];
    let trial = Trial::new(
        [
            (speed, Definition::Input(input)),
            (unrelated, Definition::Input(two)),
            (pressure, Definition::Formula(steps, Some(pa))),
            (label, Definition::Formula(vec![Step::Read(pressure)], None)),
        ]
        .into(),
    )
    .map_err(|e| format!("{e:?}"))?;
    assert_eq!(trial.evaluated(), [pressure, label]);
    assert_eq!(answer(&trial, label)?.amount.spelling(), "4500");
    let next = trial
        .replace(speed, fixed(4, 0)?)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(next.evaluated(), [pressure, label]);
    assert_eq!(answer(&next, label)?.amount.spelling(), "8000");
    assert_eq!(answer(&next, pressure)?.unit, pa);
    let reversed = trial
        .replace(speed, fixed(-3, 0)?)
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(reversed.evaluated(), [pressure]);
    assert_eq!(answer(&reversed, label)?, answer(&trial, label)?);
    assert_eq!(answer(&trial, speed)?, input);
    for (id, value) in [(speed, 3), (unrelated, 5)] {
        let same = trial
            .replace(id, fixed(value, 0)?)
            .map_err(|e| format!("{e:?}"))?;
        assert!(same.evaluated().is_empty());
    }
    Ok(())
}

fn formula(steps: Vec<Step>, target: Option<Unit>) -> Check<Result<Quantity, Problem>> {
    let id = key(3)?;
    match Trial::new([(id, Definition::Formula(steps, target))].into()) {
        Ok(trial) => Ok(Ok(answer(&trial, id)?)),
        Err(issue) => Ok(Err(issue.problem)),
    }
}

// D11. Preserve decimal places, force explicit conversion and check dimensions.
#[test]
fn expressions_check_spelling_conversion_and_units() -> Check {
    let metre = unit("m")?;
    let second = unit("s")?;
    let one = Step::Literal(Quantity {
        amount: fixed(1, 0)?,
        unit: metre,
    });
    let three = Step::Literal(Quantity {
        amount: fixed(3, 0)?,
        unit: second,
    });
    let decimal = Step::Literal(Quantity {
        amount: fixed(5, 2)?,
        unit: metre,
    });
    let zero = Step::Literal(Quantity {
        amount: fixed(0, 0)?,
        unit: second,
    });
    let add = Step::Pair(Operation::Add);
    let divide = Step::Pair(Operation::Divide);
    let speed = metre.combine(second, -1).ok_or("velocity")?;
    for (steps, target, expected) in [
        (vec![one], metre, "1"),
        (vec![decimal, Step::Negate], metre, "-0.05"),
        (vec![decimal, one, add], metre, "1.05"),
        (vec![one, three, divide], speed, "1/3"),
        (vec![decimal, Step::Ratio, three, divide], speed, "1/60"),
        (vec![three, three, divide], Unit::default(), "1"),
    ] {
        let result = formula(steps, Some(target))?.map_err(|e| format!("{e:?}"))?;
        assert_eq!(result.amount.spelling(), expected);
        assert_eq!(result.unit, target);
    }
    for (steps, expected) in [
        (vec![one, zero, divide], Problem::Zero),
        (vec![decimal, three, divide], Problem::Conversion),
        (vec![one, three, add], Problem::Unit),
        (vec![one, one], Problem::Operands),
        (vec![Step::Read(key(4)?)], Problem::Missing),
    ] {
        assert_eq!(formula(steps, None)?, Err(expected));
    }
    assert_eq!(formula(vec![one], Some(second))?, Err(Problem::Unit));
    Ok(())
}

// Document supplies these labels and bindings even when no Studio reader is present.
#[test]
fn series_units_distinguish_dimensionless_and_compound_axes() -> Check {
    let (kg, m, s) = (unit("kg")?, unit("m")?, unit("s")?);
    assert_eq!(Unit::default().symbol(), "");
    assert_eq!(unit("Pa")?.symbol(), "Pa");
    assert_eq!(kg.combine(m, -3).ok_or("density")?.symbol(), "kg/m³");
    assert_eq!(m.combine(s, -1).ok_or("speed")?.symbol(), "m/s");
    assert_eq!(kg.combine(s, -2).ok_or("compound")?.symbol(), "kg s^-2");
    Ok(())
}

#[test]
fn series_moves_check_both_ends_and_preserve_occurrences_on_refresh() -> Check {
    use verity_document::calculation::SeriesError;
    let (a, b, c) = (key(3)?, key(4)?, key(5)?);
    let metre = unit("m")?;
    let input = |amount, unit| Definition::Input(Quantity { amount, unit });
    let definitions = [
        (a, input(fixed(120, 2)?, metre)),
        (b, input(fixed(-3, 0)?, metre)),
        (c, input(fixed(1, 0)?, unit("s")?)),
    ];
    let make = || Trial::new(definitions.clone().into()).map_err(|e| format!("{e:?}"));
    let trial = make()?;
    let bind = |key| (key, "same".to_owned());
    assert_eq!(
        trial.series([bind(a), bind(c)]).err(),
        Some(SeriesError::Unit(c))
    );
    let mut series = trial
        .series([a, b, a].map(bind))
        .map_err(|e| format!("{e:?}"))?;
    assert_eq!(series.unit(), metre);
    let original = series.rows().to_vec();
    for (from, to) in [(3, 0), (0, 3), (3, 3)] {
        assert_eq!(series.move_row(from, to), Err(SeriesError::Row));
        assert_eq!(series.rows(), original);
    }
    assert_eq!(series.rename(3, "missing".into()), Err(SeriesError::Row));
    assert_eq!(series.rename(2, "other".into()), Ok(()));
    assert_eq!(series.move_row(2, 0), Ok(()));
    let next = trial
        .replace(a, fixed(225, 2)?)
        .map_err(|e| format!("{e:?}"))?;
    let updated = series.refresh(&next).map_err(|e| format!("{e:?}"))?;
    let [last, first, middle] = updated.rows() else {
        return Err("three occurrences".into());
    };
    assert_eq!(
        (last.occurrence, first.occurrence, middle.occurrence),
        (2, 0, 1)
    );
    assert_eq!(
        (last.label.as_str(), first.label.as_str()),
        ("other", "same")
    );
    assert_eq!((last.source, first.source, middle.source), (a, a, b));
    assert_eq!(last.value.amount.spelling(), "2.25");
    assert_eq!((last.magnitude.top(), last.magnitude.bottom()), (9, 4));
    assert_eq!(first.value, last.value);
    assert_eq!(middle.value.amount.spelling(), "-3");
    assert_eq!(
        series.rows().first().ok_or("old")?.value.amount.spelling(),
        "1.20"
    );
    assert_eq!(series.refresh(&make()?).err(), Some(SeriesError::Scope));
    Ok(())
}
