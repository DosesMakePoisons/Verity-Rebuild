//! Physical output sides and folios shared by screen and export consumers.
use crate::pages::dockets::ordered;
use verity_document::{
    DocketPagination, Document, Identity, NumberStyle, Numbering, Opening, Refusal, Visibility,
};

/// A physical output side. An implied blank has no page identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Side {
    /// Owning docket or the docket whose opening requires a blank.
    pub docket: Identity,
    /// Persistent identity for a real page only.
    pub page: Option<Identity>,
    /// True for recto, starting on the right.
    pub right: bool,
    /// Counter value even when suppressed.
    pub folio: u64,
    /// Resolved reference label regardless of visibility.
    pub label: String,
    /// Whether a folio should be drawn.
    pub visible: bool,
}

fn alpha(mut n: u64) -> Result<String, Refusal> {
    let mut chars = Vec::new();
    while n > 0 {
        n = n.saturating_sub(1);
        let digit = u8::try_from(n % 26).map_err(|_| Refusal::WorkingFault)?;
        chars.push(char::from(b'A'.saturating_add(digit)));
        n /= 26;
    }
    Ok(chars.into_iter().rev().collect())
}

fn roman(mut n: u64) -> Result<String, Refusal> {
    if n > 999_999 {
        return Err(Refusal::LimitPassed("roman_folio"));
    }
    let mut text = String::new();
    for (value, token) in [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while n >= value {
            text.push_str(token);
            n = n.saturating_sub(value);
        }
    }
    Ok(text)
}

fn label(style: NumberStyle, n: u64) -> Result<String, Refusal> {
    Ok(match style {
        NumberStyle::Decimal => n.to_string(),
        NumberStyle::UpperAlpha => alpha(n)?,
        NumberStyle::LowerAlpha => alpha(n)?.to_ascii_lowercase(),
        NumberStyle::UpperRoman => roman(n)?,
        NumberStyle::LowerRoman => roman(n)?.to_ascii_lowercase(),
        NumberStyle::Inherit => return Err(Refusal::WorkingFault),
    })
}

/// Count every emitted side, even in hidden or collapsed dockets.
/// Physical parity is independent of display spreads and number restarts.
///
/// # Errors
/// Returns invalid membership, invalid defaults or unrepresentable labels.
pub fn output_plan(doc: &Document, defaults: DocketPagination) -> Result<Vec<Side>, Refusal> {
    selected_plan(doc, defaults, |_| true)
}

// Retained contents pages that are not in this edition must not affect
// opening parity, numbering or the choice of the first printable page.
pub(super) fn selected_plan(
    doc: &Document,
    defaults: DocketPagination,
    include: impl Fn(Identity) -> bool,
) -> Result<Vec<Side>, Refusal> {
    defaults.check_links(doc)?;
    let mut out = Vec::new();
    let mut next = 1_u64;
    let mut style = NumberStyle::Decimal;
    for entry in ordered(doc) {
        let (row, facts) = entry?;
        let mut pages = row.order().filter(|&p| include(p)).peekable();
        if pages.peek().is_none() {
            continue;
        }
        let docket = row.id;
        let policy = facts.pagination.resolved(defaults);
        let right = out.len().is_multiple_of(2);
        if matches!(
            (policy.opening_page, right),
            (Opening::Right, false) | (Opening::Left, true)
        ) {
            out.push(Side {
                docket,
                page: None,
                right,
                folio: next,
                label: label(style, next)?,
                visible: false,
            });
            next = next.checked_add(1).ok_or(Refusal::WorkingFault)?;
        }
        next = match policy.numbering {
            Numbering::Continue => next,
            Numbering::Restart => 1,
            Numbering::Start(n) => u64::from(n),
        };
        style = policy.number_style;
        for (position, page) in pages.enumerate() {
            let visible = match policy.folio_visibility {
                Visibility::Hide => false,
                Visibility::Show => true,
                Visibility::SuppressOpening => position != 0,
                Visibility::Inherit => return Err(Refusal::WorkingFault),
            };
            out.push(Side {
                docket,
                page: Some(page),
                right: out.len().is_multiple_of(2),
                folio: next,
                label: label(style, next)?,
                visible,
            });
            next = next.checked_add(1).ok_or(Refusal::WorkingFault)?;
        }
    }
    Ok(out)
}
