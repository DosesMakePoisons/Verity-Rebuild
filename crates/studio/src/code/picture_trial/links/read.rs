//! One explicit pair request. Names and placement numbers resolve within this draft.
//! Used by: relationship previews in the Docket trial.
use super::{Axis, Check, Diagnostic, Draft, Link, LinkAction, Preview, RELATIONS, Relation};
use crate::code::tokens::Reader;
use std::collections::BTreeSet;
use verity_document::Identity;

impl Draft {
    /// Try one relationship instruction. Numbers select placements in initial draft order.
    /// Used by: relationship wording comparisons.
    /// # Errors
    /// Reject unknown properties, missing placements, conflicts and trailing text.
    pub fn preview_link(&self, source: &str) -> Check<Preview> {
        let mut input = Reader::new(source);
        let (request, span) = self.read_pair(&mut input)?;
        if !input.next.text.is_empty() {
            return Err(input.error("Use one pair per link instruction."));
        }
        self.link(&request)
            .map_err(|error| Diagnostic::at(source, span, error.reason))
    }

    pub(super) fn read_pair(
        &self,
        input: &mut Reader<'_>,
    ) -> Check<(Link, std::ops::Range<usize>)> {
        if input.source.len() > 65_536 {
            return Err(input.error("Use a shorter link instruction."));
        }
        let (action, properties, except) = choices(input)?;
        input.need(":")?;
        let start = input.next.span.start;
        let numbered = input.before_number("asset") && input.eat("asset");
        let leader = self.source_picture(input, numbered, action)?;
        let second = input.before_number("asset") && input.eat("asset");
        let follower = self.reference(input, numbered || second)?;
        let span = start..input.end;
        let locked = action.creates() && input.eat("locked");
        Ok((
            Link {
                leader,
                follower,
                action,
                properties,
                except,
                locked,
            },
            span,
        ))
    }

    fn source_picture(
        &self,
        input: &mut Reader<'_>,
        numbered: bool,
        action: LinkAction,
    ) -> Check<Identity> {
        // Hyphens belong to handles. Read the last one as part of a tight arrow only here.
        let tight = action == LinkAction::Follow
            && input.next.text.ends_with('-')
            && input
                .source
                .get(input.next.span.end..)
                .is_some_and(|rest| rest.starts_with('>'));
        if tight && let Some(name) = input.next.text.strip_suffix('-') {
            input.next.text = name;
            input.next.span.end = input.next.span.start.saturating_add(name.len());
        }
        let leader = self.reference(input, numbered)?;
        if action == LinkAction::Follow && input.eat("-") {
            input.need(">")?;
        } else {
            input.need("&")?;
        }
        Ok(leader)
    }

    fn reference(&self, input: &mut Reader<'_>, numbered: bool) -> Check<Identity> {
        input.extend_name();
        let name = input.next.text;
        let id = if numbered && name.starts_with(|ch: char| ch.is_ascii_digit()) {
            let index = name
                .parse::<usize>()
                .ok()
                .and_then(|n| n.checked_sub(1))
                .ok_or_else(|| input.error("Choose a picture number starting at 1."))?;
            self.pictures.keys().nth(index).copied()
        } else {
            self.id(name)
        };
        let value = id.ok_or_else(|| input.error("Choose a picture in this draft."))?;
        input.take();
        Ok(value)
    }
}

fn axis(input: &mut Reader<'_>) -> Check<Axis> {
    let value = match input.next.text {
        "X" | "x" => Axis::Horizontal,
        "Y" | "y" => Axis::Vertical,
        _ => return Err(input.error("Choose X or Y.")),
    };
    input.take();
    Ok(value)
}

fn choices(input: &mut Reader<'_>) -> Check<(LinkAction, BTreeSet<Relation>, Option<Axis>)> {
    let action = match input.next.text.to_ascii_lowercase().as_str() {
        "link" => LinkAction::Link,
        "follow" => LinkAction::Follow,
        "lock" => LinkAction::Lock,
        "unlock" => LinkAction::Unlock,
        "unlink" => LinkAction::Unlink,
        _ => return Err(input.error("Start with Link, Follow, Lock, Unlock or Unlink.")),
    };
    input.take();
    input.need(".")?;
    let mut properties = BTreeSet::new();
    if matches!(input.next.text, "X" | "Y" | "x" | "y") {
        let scoped = match action {
            LinkAction::Lock => LinkAction::LockAxis(axis(input)?),
            LinkAction::Unlock => LinkAction::UnlockAxis(axis(input)?),
            LinkAction::Unlink => LinkAction::UnlinkAxis(axis(input)?),
            LinkAction::Link
            | LinkAction::Follow
            | LinkAction::LockAxis(_)
            | LinkAction::UnlockAxis(_)
            | LinkAction::UnlinkAxis(_) => {
                return Err(input.error(
                    "Use Placement&!Y to connect only X, or Placement&!X to connect only Y.",
                ));
            }
        };
        return Ok((scoped, properties, None));
    }
    loop {
        input.extend_name();
        let item = relationship(input)?;
        if !properties.insert(item) {
            return Err(input.error("Name this relationship only once."));
        }
        input.take();
        if !input.eat("&") {
            return Ok((action, properties, None));
        }
        if action.creates() && input.eat("!") {
            return Ok((action, properties, Some(axis(input)?)));
        }
    }
}

fn relationship(input: &Reader<'_>) -> Check<Relation> {
    let word = input.next.text;
    if word.eq_ignore_ascii_case("rotation") {
        return Ok(Relation::Rotate);
    }
    RELATIONS
        .iter()
        .find(|term| word.eq_ignore_ascii_case(term.name))
        .map(|term| term.relation)
        .ok_or_else(|| {
            let names = RELATIONS
                .iter()
                .map(|term| term.name)
                .collect::<Vec<_>>()
                .join(", ");
            input.error(format!("Choose a relationship from {names}."))
        })
}
