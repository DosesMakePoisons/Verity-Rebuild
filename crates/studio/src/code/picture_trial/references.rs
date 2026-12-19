//! Contextual completion for a typed @. Choosing a row inserts an explicit reference.
//! Used by: private Docket selection and keyboard trials.
use super::{Draft, Paint};
use crate::code::{
    bindings,
    tokens::{Reader, bare, word},
};
use std::ops::Range;
use verity_document::Identity;

/// What an entry points to. Used by: grouping and previewing reference choices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceKind {
    /// An existing picture placement.
    Picture,
    /// A named shape with its current outline.
    Shape(super::ShapeKind),
    /// A named Boolean result.
    Compound,
    /// Live palette entry with its current sRGB preview.
    Swatch([u8; 3]),
    /// Sample the indicated field once.
    Match(Paint, [u8; 3]),
    /// An editable number.
    Value,
    /// A calculated result.
    Formula,
}

/// One selectable suggestion. Used by: the @ list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    /// Identity in the corresponding picture or numeric draft.
    pub id: Identity,
    /// Entries of different kinds may share a spelling.
    pub kind: ReferenceKind,
    /// Replacement text. Keep the @ so a custom blue stays distinct from standard blue.
    pub insert: String,
}

/// A replacement span and choices for the exact source passed in.
/// Used by: trial Docket completion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceMenu {
    /// UTF-8 byte range covering the whole unfinished reference.
    pub replace: Range<usize>,
    /// Visible, compatible references. An empty list means no match.
    pub choices: Vec<Reference>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    All,
    Pictures,
    Regions,
    Motifs,
    Colors,
    Numbers,
}

impl Draft {
    /// Return suggestions at an @ or inside its name. Supply the current numeric
    /// scope to include values and formulas. Used by: Docket input comparisons.
    pub fn reference_menu(
        &self,
        source: &str,
        caret: usize,
        values: Option<&bindings::Draft>,
    ) -> Option<ReferenceMenu> {
        if source.len() > 65_536 {
            return None;
        }
        let before = source.get(..caret)?;
        let start = before.rfind('@')?;
        let head = before.get(..start)?;
        let query = before.get(start..)?;
        if head.ends_with(|c: char| word(c) || c == '@') || head.rsplit('\n').next()?.contains("//")
        {
            return None;
        }
        let body = source.get(start..)?.strip_prefix('@')?;
        // In a selection such as @box.right, completing the name keeps the side.
        let scope = context(head);
        let part = body
            .split_once(|ch| !word(ch) && ch != '-' && (ch != '.' || scope == Scope::Regions))
            .map_or(body, |(first, _)| first);
        let part = if body.get(part.len()..)?.starts_with('>') {
            part.trim_end_matches('-')
        } else {
            part
        };
        let end = start.saturating_add(1).saturating_add(part.len());
        if end < caret {
            return None;
        }
        let has_colon = source.get(end..)?.trim_start().starts_with(':');
        let mut choices = self.options(scope, has_colon, values);
        let prefix = query.to_lowercase();
        choices.retain(|option| option.insert.to_lowercase().starts_with(&prefix));
        Some(ReferenceMenu {
            replace: start..end,
            choices,
        })
    }

    fn options(
        &self,
        scope: Scope,
        has_colon: bool,
        values: Option<&bindings::Draft>,
    ) -> Vec<Reference> {
        let mut choices = Vec::new();
        if matches!(scope, Scope::All | Scope::Colors) {
            choices.extend(self.swatches().map(|swatch| Reference {
                id: swatch.id,
                kind: ReferenceKind::Swatch(swatch.rgb),
                insert: format!("@{}", swatch.name),
            }));
        }
        if matches!(
            scope,
            Scope::All | Scope::Pictures | Scope::Regions | Scope::Motifs
        ) {
            choices.extend(
                self.names
                    .iter()
                    .filter(|&(_, &id)| self.applies(scope, id))
                    .map(|(name, &id)| self.placement_reference(name, id)),
            );
        }
        if scope == Scope::All {
            self.samples(&mut choices, has_colon);
        }
        if let Some(numbers) = values
            && matches!(scope, Scope::All | Scope::Numbers)
        {
            choices.extend(numbers.declarations().map(|item| number(&item)));
        }
        choices
    }

    fn applies(&self, scope: Scope, id: Identity) -> bool {
        match scope {
            Scope::Regions => {
                self.compounds.contains_key(&id)
                    || self
                        .picture(id)
                        .is_some_and(super::Picture::supports_boolean)
            }
            Scope::Pictures => self.picture(id).is_some(),
            Scope::All | Scope::Motifs => true,
            Scope::Numbers | Scope::Colors => false,
        }
    }

    fn placement_reference(&self, name: &str, id: Identity) -> Reference {
        Reference {
            id,
            kind: if self.compounds.contains_key(&id) {
                ReferenceKind::Compound
            } else {
                self.picture(id)
                    .and_then(|item| item.shape)
                    .map_or(ReferenceKind::Picture, ReferenceKind::Shape)
            },
            insert: name.to_owned(),
        }
    }

    fn samples(&self, choices: &mut Vec<Reference>, has_colon: bool) {
        let suffix = if has_colon { "" } else { ": match" };
        self.samples_for(choices, Paint::Color, suffix);
        self.samples_for(choices, Paint::Fill, suffix);
        self.samples_for(choices, Paint::Stroke, suffix);
    }

    fn samples_for(&self, choices: &mut Vec<Reference>, paint: Paint, suffix: &str) {
        let field = match paint {
            Paint::Color => "color",
            Paint::Fill => "fill",
            Paint::Stroke => "stroke",
        };
        choices.extend(self.names.iter().filter_map(|(name, &id)| {
            let rgb = self.sample(id, paint).ok()?;
            Some(Reference {
                id,
                kind: ReferenceKind::Match(paint, rgb),
                insert: format!("{name}.{field}{suffix}"),
            })
        }));
    }
}

fn number(binding: &bindings::Declaration<'_>) -> Reference {
    Reference {
        id: binding.id,
        kind: if binding.scalar.is_some() {
            ReferenceKind::Value
        } else {
            ReferenceKind::Formula
        },
        insert: format!("@{}", bare(binding.name)),
    }
}

fn context(source: &str) -> Scope {
    let mut input = Reader::new(source);
    if matches!(
        input.next.text.to_ascii_lowercase().as_str(),
        "connect"
            | "combine"
            | "union"
            | "merge"
            | "intersect"
            | "subtract"
            | "exclude"
            | "negative"
            | "gap"
            | "holes"
    ) {
        return Scope::Regions;
    }
    let mut recent = ("", "");
    let mut scope = Scope::All;
    while !input.next.text.is_empty() {
        let token = input.take().text;
        if matches!(token, "formula" | "if") {
            scope = Scope::Numbers;
        }
        if token == "{" || token == "}" {
            scope = Scope::All;
        }
        if token == "."
            && matches!(
                recent.1.to_ascii_lowercase().as_str(),
                "link" | "follow" | "lock" | "unlock" | "unlink"
            )
        {
            scope = Scope::Pictures;
        }
        recent = (recent.1, token);
    }
    match recent {
        ("fill" | "color" | "stroke", ":") if scope != Scope::Pictures => Scope::Colors,
        ("repeat", ":") => Scope::Motifs,
        (_, "image") | ("right", "of") => Scope::Pictures,
        _ => scope,
    }
}
