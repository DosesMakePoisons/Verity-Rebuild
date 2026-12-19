//! Deterministic text and private trials for one docket. No desktop or journal mutations.
/// Named values and formulas in an isolated Docket fragment.
/// Used by: Studio's private value previews.
pub mod bindings;
/// Active code block and field ranges. Used by: visual asset controls.
pub mod focus;
mod paper;
pub use paper::{Paper, TrimComparison};
mod parse;
/// Private picture and shape properties and commands for Docket wording trials.
/// Used by: Studio's visual and text comparisons.
pub mod picture_trial;
mod plan;
mod tokens;
mod units;
pub use units::{Measurement, PhysicalUnit, measure};

use crate::pages::{Row, dockets::ordered};
use std::fmt::Write;
use std::ops::Range;
use verity_document::{Document, Facing, Identity, LiveRow, Own};

pub use plan::{DocketPlan, plan_docket_edit, plan_with_verified_empty_pages};

/// The first error in a draft. Columns count Unicode scalar values, starting at one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// One-based line in the draft.
    pub line: usize,
    /// One-based column on that line.
    pub column: usize,
    /// Half-open UTF-8 byte offsets. At end of input the span is empty.
    pub span: Range<usize>,
    /// What prevented this operation.
    pub reason: String,
}

impl Diagnostic {
    fn at(source: &str, span: Range<usize>, reason: impl Into<String>) -> Self {
        let prefix = source.get(..span.start).unwrap_or_default();
        let line = prefix.matches('\n').count().saturating_add(1);
        let column = prefix
            .rsplit('\n')
            .next()
            .unwrap_or_default()
            .chars()
            .count()
            .saturating_add(1);
        Self {
            line,
            column,
            span,
            reason: reason.into(),
        }
    }
}

fn facing_name(mode: Facing) -> &'static str {
    match mode {
        Facing::Single => "single",
        Facing::FirstLeft => "first-left",
        Facing::FirstRight => "first-right",
    }
}

fn header(doc: &Document, id: Identity) -> Result<(&LiveRow, Row<'_>), &'static str> {
    for (position, entry) in ordered(doc).enumerate() {
        let (owner, facts) = entry.map_err(verity_document::Refusal::sentence)?;
        if owner.id == id {
            return Ok((
                owner,
                Row::Header {
                    docket: id,
                    position,
                    facts,
                    collapsed: false,
                },
            ));
        }
    }
    Err("Choose an existing docket in this project")
}

/// Format authored page order and working links. A point contains 50,800 grid steps.
///
/// # Errors
/// Refuses a missing or non-docket subject, inconsistent rows or invalid dimensions.
pub fn format_docket(doc: &Document, id: Identity) -> Result<String, &'static str> {
    let (owner, Row::Header { facts, .. }) = header(doc, id)? else {
        return Err("Expected a docket");
    };
    let name = facts.name.replace('\\', "\\\\").replace('"', "\\\"");
    let p = facts.pagination;
    let link = |id: Option<Identity>| {
        id.map_or_else(|| "inherit".to_owned(), |v| format!("#fmt{}", v.value()))
    };
    let mut output = format!(
        "docket #d{} \"{name}\" {{\n  facing: {}\n  numbering: {}\n  number_style: {}\n  opening_page: {}\n  folio_visibility: {}\n  overflow: {}\n  contraction: {}\n  opening_format: {}\n  continuation_format: {}\n",
        id.value(),
        facing_name(p.facing),
        p.numbering.keyword(),
        p.number_style.keyword(),
        p.opening_page.keyword(),
        p.folio_visibility.keyword(),
        p.overflow.keyword(),
        p.contraction.keyword(),
        link(p.opening_format),
        link(p.continuation_format)
    );
    for page in owner.order() {
        let Some(Own::Page(data)) = doc.row(page).map(|r| &r.own) else {
            return Err("Missing page");
        };
        let width = units::points(data.size.width)?;
        let height = units::points(data.size.height)?;
        let link = data
            .working
            .map_or_else(|| "none".to_owned(), |f| format!("#fmt{}", f.value()));
        writeln!(
            output,
            "  page #p{} {{ size: {width} x {height}, format: {link} }}",
            page.value()
        )
        .map_err(|_| "Cannot write page")?;
    }
    output.push_str("}\n");
    Ok(output)
}
