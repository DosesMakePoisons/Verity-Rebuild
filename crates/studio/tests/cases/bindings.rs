//! Development comparisons for the in-memory D11 fragment trial.
//! Used by: Studio's cases program.

use verity_document::{
    Identity, IdentityCounter,
    calculation::{Amount, Trial, Unit},
};
use verity_studio::code::{Diagnostic, bindings::Draft};

type Check<T = ()> = Result<T, String>;
const FLOW: &str = "// Δ 🌊\r\nformula @pressure [Pa] = @density * @speed^2 / 2\nvalue @density = 1000 [kg/m³]\nvalue @speed = 3 [m/s] // 3\nformula @label = @pressure + @pressure\nformula @other = 1/3*3";

fn read(source: &str) -> Check<Draft> {
    Draft::read(source, IdentityCounter::START).map_err(|e| e.reason)
}
fn reject(source: &str) -> Check<Diagnostic> {
    Draft::read(source, IdentityCounter::START)
        .err()
        .ok_or_else(|| format!("accepted {source}"))
}
fn id(d: &Draft, name: &str) -> Check<Identity> {
    d.id(name).ok_or_else(|| format!("missing {name}"))
}
fn spell(t: &Trial, key: Identity) -> Check<String> {
    Ok(t.get(key).ok_or("missing quantity")?.amount.spelling())
}

// C3–4. Forward references, a repeated input, an independent expression and a fresh control.
#[test]
fn pressure_agrees_with_a_full_read() -> Check {
    let d = read(FLOW)?;
    let pressure = id(&d, "@pressure")?;
    let speed = id(&d, "@speed")?;
    let label = id(&d, "@label")?;
    let original = d.trial().get(pressure).ok_or("pressure")?;
    assert_eq!(original.amount.spelling(), "4500");
    assert_eq!(Some(original.unit), Unit::named("Pa"));
    let next = d.preview(speed, "4", true).map_err(|e| e.reason)?;
    assert_eq!(next.trial.evaluated(), [pressure, label]);
    assert_eq!(spell(&next.trial, pressure)?, "8000");
    assert_eq!(spell(&next.trial, label)?, "16000");
    let (text, focus) = next.visible.ok_or("pane")?;
    assert_eq!(text, FLOW.replace("3 [m/s]", "4 [m/s]"));
    assert_eq!(text.get(focus.number), Some("4"));
    assert_eq!(text.get(focus.block), Some("value @speed = 4 [m/s]"));
    let fresh = read(&text)?;
    for name in ["@pressure", "@label", "@other", "@speed", "@density"] {
        assert_eq!(
            next.trial.get(id(&d, name)?),
            fresh.trial().get(id(&fresh, name)?)
        );
    }
    let Amount::Fraction(q) = next.trial.get(id(&d, "@other")?).ok_or("other")?.amount else {
        return Err("lost fraction".into());
    };
    assert_eq!((q.top(), q.bottom()), (1, 1));
    assert_eq!(d.source(), FLOW);
    assert_eq!(d.trial().get(pressure), Some(original));
    Ok(())
}

// C1. A private preview can be dropped, hidden or superseded without spending a project ID.
#[test]
fn a_new_input_and_gray_range_are_scoped_to_the_gesture() -> Check {
    let original = read(FLOW)?;
    let (d, key) = original
        .create("value @第2 = 3 [m/s]")
        .map_err(|e| e.reason)?;
    assert_eq!(original.id("@第2"), None);
    assert_eq!(id(&original, "@speed")?, id(&d, "@speed")?);
    assert!(original.create("value @speed = 7").is_err());
    assert!(original.create("value @a=1 value @b=2").is_err());
    let hidden = d.preview(key, "-10.20", false).map_err(|e| e.reason)?;
    assert!(hidden.visible.is_none());
    assert!(hidden.trial.evaluated().is_empty());
    assert_eq!(spell(&hidden.trial, key)?, "-10.20");
    let shown = d.preview(key, "-10.20", true).map_err(|e| e.reason)?;
    let (text, focus) = shown.visible.ok_or("missing highlight")?;
    assert_eq!(text.get(focus.block), Some("value @第2 = -10.20 [m/s]"));
    assert_eq!(text.get(focus.number), Some("-10.20"));
    assert!(text.starts_with(FLOW));
    for incomplete in ["", "-", "- 5", "1.", "@speed", "2 //", "1 + 2"] {
        assert!(d.preview(key, incomplete, true).is_err());
        let (draft, active) = d.highlight(key, incomplete).map_err(|e| e.reason)?;
        assert_eq!(draft.get(active.number), Some(incomplete));
    }
    assert!(d.preview(key, "1\nvalue @x=1", true).is_err());
    assert!(d.preview(id(&d, "@label")?, "1", true).is_err());
    assert!(d.preview(Identity::PROJECT, "1", false).is_err());
    assert_eq!(spell(d.trial(), key)?, "3");
    Ok(())
}

// N8. The point's place matters and decimal division requires explicit conversion.
#[test]
fn preserve_precision_and_operator_order() -> Check {
    for (expr, expected) in [
        ("1.20 + 1.2", "2.40"),
        ("1.20 * 2.0", "2.400"),
        ("ratio(1.20)/2", "3/5"),
        ("1/3*3", "1"),
        ("2 + 4 * 3", "14"),
        ("-(2 + 4)^2", "-36"),
        ("(-3)^2", "9"),
        ("1-2-3", "-4"),
        ("8/4/2", "1"),
        ("1.00 - 1.01", "-0.01"),
        ("1000000000.00000002 - 1000000000.00000001", "0.00000001"),
    ] {
        let d = read(&format!("formula @load-cases={expr}"))?;
        assert_eq!(
            spell(d.trial(), id(&d, "@load-cases")?)?,
            expected,
            "{expr}"
        );
    }
    let d = read("value @x=1.20 value @y=1.2 formula @z=@x - @y")?;
    assert_ne!(d.trial().get(id(&d, "@x")?), d.trial().get(id(&d, "@y")?));
    assert_eq!(spell(d.trial(), id(&d, "@z")?)?, "0.00");
    for expr in [
        "1.20/2",
        "1/3 + 0.1",
        "1/0",
        "1.001.2",
        "1.",
        "1 2",
        "1^3",
        "999999999999999999 * 10",
        "0.0000000000000000001",
    ] {
        reject(&format!("formula @a={expr}"))?;
    }
    Ok(())
}

// R10. Distinguish original bytes and human columns. Report each member of a cycle.
#[test]
fn refuse_unknown_duplicate_cyclic_and_mismatched_inputs() -> Check {
    let text = "// 🌊\r\nformula @Δ = @speeds + 1";
    let err = reject(text)?;
    assert_eq!((err.line, err.column), (2, 14));
    assert_eq!(text.get(err.span), Some("@speeds"));
    assert!(reject("formula @a = 1 @b")?.reason.contains("operator"));
    assert!(reject("formula @a = 1^2^2")?.reason.contains("square"));
    let cycle = reject("formula @first=@b formula @b=@c formula @c=@b")?;
    assert!(cycle.reason.contains("@b → @c → @b"));
    for source in [
        "value @a=1 value @a=2",
        "formula @a=@a",
        "value @a=1 [unknown]",
        "value @a=2 [m] formula @b [Pa]=@a",
        "value @a=2 [m] formula @b=@a + 1",
        "value @a=2 [m//]",
        "value @a=2 [s^20]",
        "value @1bad=2",
        "value @bad-=1",
        "script @run {}",
        "formula @a=((((1))",
        "value @a = 1value @b = 2",
    ] {
        reject(source)?;
    }
    reject(&format!("formula @deep={}1", "-".repeat(4000)))?;
    reject(&"x".repeat(65537))?;
    let exhausted = IdentityCounter::from_saved(9_007_199_254_740_991).ok_or("counter")?;
    assert!(Draft::read("value @a=1", exhausted).is_err());
    Ok(())
}

// C4. Failure after a length change points at the new slash and leaves the old trial alone.
#[test]
fn a_failed_dependent_does_not_leak_a_partial_result() -> Check {
    let d = read("value @n=12345 formula @a=@n*2 formula @b=1/@a")?;
    let key = id(&d, "@n")?;
    let err = d.preview(key, "0", true).err().ok_or("accepted zero")?;
    let (text, _) = d.highlight(key, "0").map_err(|e| e.reason)?;
    assert_eq!(text.get(err.span), Some("/"));
    assert!(err.reason.contains("zero"));
    assert_eq!(spell(d.trial(), id(&d, "@a")?)?, "24690");
    assert!(
        d.preview(key, "12345", true)
            .map_err(|e| e.reason)?
            .trial
            .evaluated()
            .is_empty()
    );
    Ok(())
}

// A graphic's width can match its height and another graphic's width.
#[test]
fn only_the_mapped_field_changes_in_a_large_asset_draft() -> Check {
    use verity_studio::code::focus::Edit;
    let prefix = "// 🌊\n".repeat(4000);
    let graph = "graph @flow {\n  width: 80pt\n  height: 80pt\n}";
    let suffix = "\ngraph @pressure { width: 80pt }";
    let source = format!("{prefix}{graph}{suffix}");
    let block = prefix.len()..prefix.len().saturating_add(graph.len());
    let a = source.find("80pt").ok_or("width")?;
    let (text, focus) = Edit::new(&source, block.clone(), a..a.saturating_add(2), "120.5")
        .map_err(|e| e.reason)?
        .project();
    assert_eq!(text.get(focus.number), Some("120.5"));
    assert_eq!(
        text.get(focus.block),
        Some("graph @flow {\n  width: 120.5pt\n  height: 80pt\n}")
    );
    assert_eq!(text, source.replacen("80pt", "120.5pt", 1));
    for bad in [0..1, a..source.len(), a..a.saturating_sub(1)] {
        assert!(Edit::new(&source, block.clone(), bad, "7").is_err());
    }
    assert!(Edit::new(&source, 0..source.len(), 4..5, "8").is_err());
    let (draft, insert) = Edit::new(&source, block.clone(), a..a, "1")
        .map_err(|e| e.reason)?
        .project();
    assert_eq!(draft.get(insert.number), Some("1"));
    assert_eq!(
        draft.get(insert.block),
        Some(graph.replacen("80", "180", 1).as_str())
    );
    Ok(())
}

// C7. Source order differs from name and evaluation order. Only the input is writable.
#[test]
fn map_declarations_to_the_original_revision() -> Check {
    let d = read("// 🌊\r\nformula @z = @a + 1\nvalue @a = -2.00 // -2.00")?;
    let mut rows = d.declarations();
    let result = rows.next().ok_or("formula")?;
    assert_eq!(result.name, "@z");
    assert_eq!(d.source().get(result.block), Some("formula @z = @a + 1"));
    assert!(result.scalar.is_none());
    let input = rows.next().ok_or("input")?;
    assert_eq!(input.id, id(&d, "@a")?);
    assert_eq!(d.source().get(input.scalar.ok_or("number")?), Some("-2.00"));
    assert!(rows.next().is_none());
    Ok(())
}

// D11. Measure source and edits in UTF-8 bytes, including unfinished input.
#[test]
fn text_limits_apply_independently_to_reads_and_gestures() -> Check {
    let start = "value @cafe\u{301}_1 = 3 [m²] //";
    let source = format!(
        "{start}{}",
        "x".repeat(65_536_usize.saturating_sub(start.len()))
    );
    let d = read(&source)?;
    let k = id(&d, "@cafe\u{301}_1")?;
    let metres = Unit::named("m").ok_or("metre")?;
    assert_eq!(
        d.trial().get(k).ok_or("area")?.unit,
        metres.combine(metres, 1).ok_or("area unit")?
    );
    assert!(
        reject(&format!("{source}x"))?
            .reason
            .contains("smaller group")
    );
    assert!(d.preview(k, "9", false).is_ok());
    assert!(
        d.highlight(k, "10")
            .is_err_and(|e| e.reason.contains("shorter number"))
    );

    let short = read("value @n = 3")?;
    let n = id(&short, "@n")?;
    assert!(short.highlight(n, &"é".repeat(64)).is_ok());
    for invalid in ["7\n", "7\r3", &"0".repeat(129)] {
        assert!(short.highlight(n, invalid).is_err(), "{invalid:?}");
    }
    for partial in [" 3", "3 ", "3 //", "3 + 4", "3 [m]"] {
        assert!(short.highlight(n, partial).is_ok());
        assert!(
            short
                .preview(n, partial, true)
                .is_err_and(|e| e.reason.contains("only the number")),
            "{partial:?}"
        );
    }
    assert_eq!(short.source(), "value @n = 3");
    Ok(())
}

#[test]
fn ordered_uses_survive_rename_reorder_and_preview() -> Check {
    use verity_document::calculation::SeriesError;
    let d = read(FLOW)?;
    let p = id(&d, "@pressure")?;
    let label = id(&d, "@label")?;
    let speed = id(&d, "@speed")?;
    let t = d.trial();
    let show = |e| format!("{e:?}");
    let mut series = t
        .series([p, label, p].map(|key| (key, "Same".into())))
        .map_err(show)?;
    series.rename(1, "Double".into()).map_err(show)?;
    series.move_row(2, 0).map_err(show)?;
    assert_eq!(series.move_row(3, 0), Err(SeriesError::Row));
    let next = d.preview(speed, "4", false).map_err(|e| e.reason)?;
    let updated = series.refresh(&next.trial).map_err(show)?;
    assert_eq!(updated.unit().symbol(), "Pa");
    let rows = updated
        .rows()
        .iter()
        .map(|r| {
            (
                r.occurrence,
                r.source,
                r.label.as_str(),
                r.value.amount.spelling(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        rows,
        [
            (2, p, "Same", "8000".into()),
            (0, p, "Same", "8000".into()),
            (1, label, "Double", "16000".into())
        ]
    );
    assert_eq!(
        series.rows().first().ok_or("row")?.value.amount.spelling(),
        "4500"
    );
    assert_eq!(
        series.refresh(read(FLOW)?.trial()).err(),
        Some(SeriesError::Scope)
    );
    assert_eq!(t.series([]).err(), Some(SeriesError::Empty));
    let absent = Identity::PROJECT;
    assert_eq!(
        t.series([(absent, "missing".into())]).err(),
        Some(SeriesError::Missing(absent))
    );
    assert_eq!(
        t.series([(p, "A".into()), (speed, "B".into())]).err(),
        Some(SeriesError::Unit(speed))
    );
    Ok(())
}

#[test]
fn graph_inputs_compare_as_exact_numbers() -> Check {
    let d = read(
        "value @a=1.20 value @b=1.2 formula @one=1/3*3 value @lo=1000000000.00000001 value @hi=1000000000.00000002",
    )?;
    let series = d
        .trial()
        .series(d.declarations().map(|r| (r.id, r.name.into())))
        .map_err(|e| format!("{e:?}"))?;
    let [a, b, one, lo, hi] = series.rows() else {
        return Err("missing row".into());
    };
    assert_eq!(a.magnitude, b.magnitude);
    assert_eq!(a.value.amount.spelling(), "1.20");
    assert_eq!(b.value.amount.spelling(), "1.2");
    assert_eq!((one.magnitude.top(), one.magnitude.bottom()), (1, 1));
    assert!(lo.magnitude < hi.magnitude);
    Ok(())
}
