//! Value checks for creation, author changes, stored rows and own-field replacements.
//!
//! Used by: Document, change, replay and validation.

use crate::{BaseStyle, Broken, DocketFacts, Identity, Own, ProjectFacts, Refusal};

#[derive(Debug)]
enum ValueProblem {
    LimitPassed(&'static str),
    CharacterNotAllowed,
    NameNotAllowed,
    SizeNotPositive,
    FormatOutOfRange,
}

impl ValueProblem {
    fn refusal(self, id: Option<Identity>) -> Refusal {
        match self {
            Self::LimitPassed(limit) => Refusal::LimitPassed(limit),
            Self::CharacterNotAllowed => Refusal::CharacterNotAllowed(id),
            Self::NameNotAllowed => Refusal::NameNotAllowed(id),
            Self::SizeNotPositive => Refusal::SizeNotPositive(id),
            Self::FormatOutOfRange => Refusal::FormatOutOfRange(id),
        }
    }

    fn broken(self) -> Broken {
        match self {
            Self::LimitPassed(_) | Self::FormatOutOfRange => Broken::OutOfRange,
            Self::CharacterNotAllowed => Broken::CharacterNotAllowed,
            Self::NameNotAllowed => Broken::NameNotAllowed,
            Self::SizeNotPositive => Broken::SizeNotPositive,
        }
    }
}

pub(crate) fn name(value: &str, id: Identity) -> Result<(), Refusal> {
    name_problems(value, "name")
        .into_iter()
        .next()
        .map_or(Ok(()), |problem| Err(problem.refusal(Some(id))))
}

fn name_problems(value: &str, limit: &'static str) -> Vec<ValueProblem> {
    let mut errors = Vec::new();
    if !(1..=200).contains(&value.chars().count()) {
        errors.push(ValueProblem::LimitPassed(limit));
    }
    if value.starts_with(char::is_whitespace)
        || value.ends_with(char::is_whitespace)
        || value
            .chars()
            .any(|character| character.is_control() || matches!(character, '\u{2028}' | '\u{2029}'))
    {
        errors.push(ValueProblem::NameNotAllowed);
    }
    errors
}

fn text_problems(value: &str) -> Vec<ValueProblem> {
    let mut errors = Vec::new();
    if value.chars().count() > 4000 {
        errors.push(ValueProblem::LimitPassed("plain_text"));
    }
    if value
        .chars()
        .any(|character| character.is_control() && !matches!(character, '\t' | '\n'))
    {
        errors.push(ValueProblem::CharacterNotAllowed);
    }
    errors
}

fn is_tag(value: &str) -> bool {
    value.len() <= 35
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

impl Own {
    pub(crate) fn value_refusal(&self, id: Option<Identity>) -> Option<Refusal> {
        self.problems()
            .into_iter()
            .map(|problem| problem.refusal(id))
            .min_by_key(|refusal| refusal.priority())
    }

    pub(crate) fn broken_values(&self) -> impl Iterator<Item = Broken> {
        self.problems().into_iter().map(ValueProblem::broken)
    }

    fn problems(&self) -> Vec<ValueProblem> {
        match self {
            Self::Project(facts) => project_problems(facts),
            Self::Docket(facts) => docket_problems(facts),
            Self::Style(style) => style_problems(style),
            Self::Page(page) => page_problems(page),
            Self::Asset { label, .. } if !label.is_empty() => name_problems(label, "label"),
            Self::Format { definition, .. } if definition.border_width.count() < 0 => {
                vec![ValueProblem::FormatOutOfRange]
            }
            Self::Frame(_)
            | Self::Paragraph(_)
            | Self::Story(_)
            | Self::Asset { .. }
            | Self::Original { .. }
            | Self::Format { .. } => Vec::new(),
        }
    }
}

fn project_problems(facts: &ProjectFacts) -> Vec<ValueProblem> {
    let mut errors = text_problems(&facts.title);
    errors.extend(text_problems(&facts.author));
    if !is_tag(&facts.language) {
        errors.push(ValueProblem::FormatOutOfRange);
    }
    errors
}

fn page_problems(page: &crate::PageFacts) -> Vec<ValueProblem> {
    let mut errors = Vec::new();
    if page.size.width.count() <= 0 || page.size.height.count() <= 0 {
        errors.push(ValueProblem::SizeNotPositive);
    }
    if let crate::PageRole::Reserved {
        purpose: Some(label),
        ..
    } = &page.role
    {
        errors.extend(name_problems(label, "purpose"));
    }
    errors
}

fn docket_problems(facts: &DocketFacts) -> Vec<ValueProblem> {
    let mut errors = name_problems(&facts.name, "name");
    if let crate::Numbering::Start(n) = facts.pagination.numbering
        && !(1..=999_999).contains(&n)
    {
        errors.push(ValueProblem::LimitPassed("first_page_number"));
    }
    errors
}

pub(crate) fn check_style(style: &BaseStyle) -> Result<(), Refusal> {
    style_problems(style)
        .into_iter()
        .map(|problem| problem.refusal(None))
        .min_by_key(|r| r.priority())
        .map_or(Ok(()), Err)
}

fn style_problems(style: &BaseStyle) -> Vec<ValueProblem> {
    let mut errors = name_problems(&style.name, "name");
    let formats = &style.formats;
    errors.extend(name_problems(&formats.family, "name"));
    if formats.size.count() <= 0
        || formats.leading.count() <= 0
        || !is_tag(&formats.language)
        || !(1..=1000).contains(&formats.weight)
        || [
            formats.start_indent,
            formats.end_indent,
            formats.space_before,
            formats.space_after,
        ]
        .iter()
        .any(|length| length.count() < 0)
    {
        errors.push(ValueProblem::FormatOutOfRange);
    }
    errors
}

impl Own {
    pub(crate) fn is_replacement_allowed(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Original { asset: earlier, .. }, Self::Original { asset: new, .. }) => {
                earlier == new
            }
            _ => std::mem::discriminant(self) == std::mem::discriminant(other),
        }
    }
}
