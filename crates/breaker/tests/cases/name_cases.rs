//! The table of every published name in full (task T13; the brief, section 6, "The answer's
//! names" and "The breaker's refusals"; ruling A4; decision 74; standard, section 6; X1, X2,
//! X4). Each name a case expects is copied here from the order's list of ruled names, never
//! read from a build. Each list below is matched with every variant and no `_`, so a variant
//! added to the breaker does not build until its name is written here (the order, "Enums that
//! will grow"). A refusal's sentence is proposed and is not pinned; only that it is one line
//! that is not empty (standard, section 6: a message is never broken across lines).

use verity_breaker::answer::{FallbackReason, Finding, Method};
use verity_breaker::refusal::Refusal;
use verity_numbers::length::Length;
use verity_numbers::refusal::Refusal as NumberRefusal;

use super::seen::published;
use super::{expect, finish};

/// The ruled name of each method.
fn method_name(method: Method) -> &'static str {
    match method {
        Method::FirstFit => "first_fit",
        Method::WholeParagraph => "whole_paragraph",
    }
}

/// The ruled name of each fallback reason.
fn fallback_name(reason: FallbackReason) -> &'static str {
    match reason {
        FallbackReason::OutOfBudget => "fell_back_out_of_budget",
        FallbackReason::NoLegalAnswer => "fell_back_no_legal_answer",
    }
}

/// The ruled name of each finding.
fn finding_name(finding: &Finding) -> &'static str {
    match finding {
        Finding::LastResortBreak => "last_resort_break",
        Finding::Overrun { .. } => "overrun",
    }
}

#[test]
fn answer_name_cases() {
    let mut failures = Vec::new();
    let methods = [
        (
            Method::FirstFit.name(),
            method_name(Method::FirstFit),
            "first_fit",
        ),
        (
            Method::WholeParagraph.name(),
            method_name(Method::WholeParagraph),
            "whole_paragraph",
        ),
    ];
    let reasons = [
        (
            FallbackReason::OutOfBudget.name(),
            fallback_name(FallbackReason::OutOfBudget),
            "fell_back_out_of_budget",
        ),
        (
            FallbackReason::NoLegalAnswer.name(),
            fallback_name(FallbackReason::NoLegalAnswer),
            "fell_back_no_legal_answer",
        ),
    ];
    let overrun = Finding::Overrun {
        excess: Length::ZERO,
    };
    let findings = [
        (
            Finding::LastResortBreak.name(),
            finding_name(&Finding::LastResortBreak),
            "last_resort_break",
        ),
        (overrun.name(), finding_name(&overrun), "overrun"),
    ];
    for (got, listed, want) in methods.iter().chain(&reasons).chain(&findings) {
        let name = format!("decision 74 A4 the name `{want}` is published as ruled");
        expect(&mut failures, &name, &(*got, *listed), &(*want, *want));
    }
    finish(&failures);
}

/// Every refusal of the breaker, and a Numbers refusal passed on.
fn refusals() -> [(Refusal, &'static str); 8] {
    [
        (Refusal::WidthRange, "width_range"),
        (Refusal::PieceRange, "piece_range"),
        (Refusal::NoWidths, "no_widths"),
        (Refusal::SettingRange, "setting_range"),
        (Refusal::SchemeRange, "scheme_range"),
        (Refusal::StepDiffers, "step_differs"),
        (Refusal::Number(NumberRefusal::StrainRange), "strain_range"),
        (Refusal::Number(NumberRefusal::LengthRange), "length_range"),
    ]
}

#[test]
fn refusal_name_cases() {
    let mut failures = Vec::new();
    for (refusal, want) in refusals() {
        let name = format!("A4 brief 6 the refusal `{want}` is published as ruled");
        expect(
            &mut failures,
            &name,
            &(refusal.name(), published(refusal)),
            &(want, want),
        );
        let sentence = refusal.to_string();
        let one_line = !sentence.is_empty() && !sentence.contains('\n');
        let name = format!("standard 6 the sentence of `{want}` is one line, not empty");
        expect(&mut failures, &name, &one_line, &true);
    }
    let passed = Refusal::from(NumberRefusal::StrainRange);
    expect(
        &mut failures,
        "A4 a Numbers refusal is passed on as itself, under its own name",
        &(
            matches!(passed, Refusal::Number(NumberRefusal::StrainRange)),
            passed.name(),
        ),
        &(true, "strain_range"),
    );
    finish(&failures);
}
