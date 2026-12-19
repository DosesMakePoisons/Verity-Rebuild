//! Numeric declarations and bounded expressions. Operators keep their original spans.
//! Used by: the Docket fragment resolver.
use super::{Diagnostic, Span};
use crate::code::{
    tokens::{Reader, Token, handle, name},
    units,
};
use verity_document::calculation::{Amount, Operation, Quantity, Step, Unit};
use verity_numbers::decimal::Decimal;

type Read<T> = Result<T, Diagnostic>;
type Instructions<'a> = Vec<(Operand<'a>, Span)>;

pub(super) enum Operand<'a> {
    Name(&'a str),
    Ready(Step),
}

pub(super) struct Entry<'a> {
    pub name: Token<'a>,
    pub block: Span,
    pub scalar: Option<(Decimal, Span)>,
    pub unit: Option<Unit>,
    pub steps: Instructions<'a>,
}

pub(super) fn entries(source: &str, optional_names: bool) -> Read<Vec<Entry<'_>>> {
    if source.len() > 65536 {
        return Err(Diagnostic::at(
            source,
            0..0,
            "Select a smaller group of values.",
        ));
    }
    let mut input = Reader::new(source);
    input.optional_names = optional_names;
    let mut items = Vec::new();
    loop {
        if items.len() >= 256 {
            return Err(input.error("Select up to 256 values at once."));
        }
        if input.end != 0
            && input.end == input.next.span.start
            && source
                .get(..input.end)
                .is_some_and(|s| s.ends_with(char::is_alphanumeric))
        {
            return Err(input.error("Add a space or a new line before the next entry."));
        }
        items.push(entry(&mut input)?);
        match input.next.text {
            "" => return Ok(items),
            "value" | "formula" => {}
            "^" => return Err(input.error("Use a single square (^2) after each term.")),
            _ => return Err(input.error("Check for a missing operator or start a new definition.")),
        }
    }
}

fn entry<'a>(input: &mut Reader<'a>) -> Read<Entry<'a>> {
    let start = input.next.span.start;
    let formula = input.eat("formula");
    if !formula && !input.eat("value") {
        return Err(input.error("Start this entry with ‘value’ or ‘formula’."));
    }
    if input.end == input.next.span.start {
        return Err(input.error("Add a space before the name."));
    }
    if input.optional_names {
        input.extend_name();
    }
    if !(handle(input.next.text) || input.optional_names && name(input.next.text)) {
        return Err(input.error("Give this value a name like @speed."));
    }
    let name = input.take();
    let mut steps = Vec::new();
    let (scalar, unit) = if formula {
        let declared = unit(input)?;
        input.need("=")?;
        expression(input, &mut steps, 0, 0)?;
        (None, declared)
    } else {
        input.need("=")?;
        let field = signed(input)?;
        (Some(field), unit(input)?)
    };
    Ok(Entry {
        name,
        block: start..input.end,
        scalar,
        unit,
        steps,
    })
}

// The picture trial uses the same literal and unit grammar without accepting declarations.
pub(in crate::code) fn threshold(input: &mut Reader<'_>) -> Read<Quantity> {
    let (value, _) = signed(input)?;
    Ok(Quantity {
        amount: Amount::Fixed(value),
        unit: unit(input)?.unwrap_or_default(),
    })
}

fn unit(input: &mut Reader<'_>) -> Read<Option<Unit>> {
    if !input.eat("[") {
        return Ok(None);
    }
    let mut sign = 1_i16;
    let mut result = Unit::default();
    loop {
        let base = Unit::named(input.next.text)
            .ok_or_else(|| input.error("Use kg, m, s or Pa in this trial."))?;
        input.take();
        let exponent = match input.next.text {
            "²" => {
                input.take();
                2
            }
            "³" => {
                input.take();
                3
            }
            "^" => power(input)?,
            _ => 1,
        };
        let fail = || input.error("Use a smaller unit power.");
        result = result
            .combine(base, sign.checked_mul(exponent).ok_or_else(fail)?)
            .ok_or_else(fail)?;
        if input.eat("]") {
            return Ok(Some(result));
        }
        sign = if input.eat("/") {
            -1
        } else {
            input.need("*")?;
            1
        };
    }
}

fn power(input: &mut Reader<'_>) -> Read<i16> {
    input.need("^")?;
    let negative = input.eat("-");
    let n = input
        .next
        .text
        .parse::<i16>()
        .ok()
        .filter(|n| *n <= 16)
        .ok_or_else(|| input.error("Choose a whole power between −16 and 16."))?;
    input.take();
    Ok(if negative { n.saturating_neg() } else { n })
}

pub(super) fn replacement(text: &str) -> Read<Decimal> {
    let mut input = Reader::new(text);
    let (d, span) = signed(&mut input)?;
    // The signed token must cover every byte, including any surrounding trivia.
    if span != (0..text.len()) {
        return Err(input.error("Enter only the number, leaving its unit in place."));
    }
    Ok(d)
}

fn signed(input: &mut Reader<'_>) -> Read<(Decimal, Span)> {
    let start = input.next.span.start;
    let negative = input.eat("-");
    if negative && input.next.span.start != input.end {
        return Err(input.error("Put the minus sign directly before the number."));
    }
    let d = number(input)?;
    Ok((if negative { d.negate() } else { d }, start..input.end))
}

fn number(input: &mut Reader<'_>) -> Read<Decimal> {
    if !input.next.text.starts_with(|c: char| c.is_ascii_digit()) {
        return Err(input.error("Enter a number like 3 or 1.20."));
    }
    let d = units::decimal(input.next.text, false).map_err(|_| {
        input.error("Use a number like 1.20, with up to 18 digits and 18 decimal places.")
    })?;
    input.take();
    Ok(d)
}

fn expression<'a>(
    r: &mut Reader<'a>,
    out: &mut Instructions<'a>,
    minimum: u8,
    depth: u8,
) -> Read<()> {
    if depth >= 32 {
        return Err(r.error("Split this expression into shorter formulas."));
    }
    let deeper = depth.saturating_add(1);
    atom(r, out, deeper)?;
    while let Some((op, level)) = operator(r.next.text) {
        if level < minimum {
            break;
        }
        let span = r.take().span;
        expression(r, out, level.saturating_add(1), deeper)?;
        out.push((Operand::Ready(Step::Pair(op)), span));
    }
    Ok(())
}

fn operator(text: &str) -> Option<(Operation, u8)> {
    match text {
        "+" => Some((Operation::Add, 1)),
        "-" => Some((Operation::Subtract, 1)),
        "*" => Some((Operation::Multiply, 2)),
        "/" => Some((Operation::Divide, 2)),
        _ => None,
    }
}

fn atom<'a>(r: &mut Reader<'a>, out: &mut Instructions<'a>, depth: u8) -> Read<()> {
    if r.optional_names {
        r.extend_name();
    }
    let span = r.next.span.clone();
    match r.next.text {
        "+" | "-" => {
            let negative = r.take().text == "-";
            expression(r, out, 3, depth)?;
            if negative {
                out.push((Operand::Ready(Step::Negate), span));
            }
            return Ok(());
        }
        "(" | "ratio" if r.next.text == "(" || !r.optional_names || r.starts_with("ratio", "(") => {
            let ratio = r.eat("ratio");
            r.need("(")?;
            expression(r, out, 0, depth)?;
            r.need(")")?;
            if ratio {
                out.push((Operand::Ready(Step::Ratio), span));
            }
        }
        text if handle(text) || r.optional_names && name(text) => {
            out.push((Operand::Name(r.take().text), span));
        }
        text if text.starts_with(|c: char| c.is_ascii_digit()) => {
            let q = Quantity {
                amount: Amount::Fixed(number(r)?),
                unit: Unit::default(),
            };
            out.push((Operand::Ready(Step::Literal(q)), span));
        }
        _ => {
            return Err(
                r.error("Use a number, a name like @speed, or a calculation in parentheses.")
            );
        }
    }
    if r.next.text == "^" {
        let at = r.take().span;
        if !r.eat("2") {
            return Err(r.error("Only squares (^2) are available in this trial."));
        }
        out.push((Operand::Ready(Step::Square), at));
    }
    Ok(())
}
