//! Trial composition before a caller may accept an edit through Door.
//! Used by: typing, paragraph breaks and cluster deletion.
use super::{Engine, InputError, Interaction, Move, Position, Span, story};
use verity_door::story::Action;

/// One change to the current range.
/// Used by: text input adapters.
#[derive(Debug, Clone, Copy)]
pub enum Command<'a> {
    /// Insert or replace plain text.
    Text(&'a str),
    /// Remove a selection or the preceding source group.
    Backspace,
    /// Remove a selection or the next source group.
    Delete,
    /// Replace the selection with one paragraph boundary.
    Break,
}

/// Decision for this exact proposed layout.
/// Used by: hosts confirming a reviewed change.
#[derive(Debug, Clone, Copy)]
pub enum Overflow {
    /// Require every paragraph to fit.
    RequireFit,
    /// Preserve unseen source in the draft.
    KeepText,
}

/// A single Door proposal with the result of its placement trial.
/// Used by: accept and cancel controls.
pub struct Review<'p, 'doc> {
    plan: story::Plan<'doc>,
    placed: super::Placed<'p>,
    remainder: Option<Position>,
    insertion: Position,
}

impl<'p, 'doc> Review<'p, 'doc> {
    /// First hidden source position if any.
    pub fn remainder(&self) -> Option<Position> {
        self.remainder
    }
    /// Logical end of the insertion. A new cluster can absorb this boundary.
    pub fn insertion(&self) -> Position {
        self.insertion
    }
    /// Read the exact proposed text without accepting it.
    pub fn proposed(&self) -> story::View<'_> {
        self.plan.proposed()
    }
    /// Inspect the already-computed trial placement without recomposing.
    pub fn placed(&self) -> &super::Placed<'p> {
        &self.placed
    }
    /// Release the reviewed group for Door's revision-checked acceptance.
    /// # Errors
    /// Rejects overset if complete fit was requested.
    pub fn finish(self, policy: Overflow) -> Result<story::Plan<'doc>, InputError> {
        if let (Overflow::RequireFit, Some(at)) = (policy, self.remainder) {
            return Err(InputError::Overset(at));
        }
        Ok(self.plan)
    }
    /// Release both the reviewed group AND its already-computed `Placed` layout for `O(1)`
    /// promotion into `Interaction::from_placed` after acceptance (CF-06).
    /// # Errors
    /// Rejects overset if complete fit was requested.
    pub fn finish_with_placed(
        self,
        policy: Overflow,
    ) -> Result<(story::Plan<'doc>, super::Placed<'p>), InputError> {
        if let (Overflow::RequireFit, Some(at)) = (policy, self.remainder) {
            return Err(InputError::Overset(at));
        }
        Ok((self.plan, self.placed))
    }
}

impl<'p, 'doc, E: Engine> Interaction<'_, 'p, 'doc, E>
where
    'doc: 'p,
{
    /// Compose one proposed edit. At a visible deletion edge there is no change.
    /// # Errors
    /// Refuses unsupported content, incompatible joins, or a failed trial.
    pub fn review(&self, command: Command<'_>) -> Result<Option<Review<'p, 'doc>>, InputError> {
        self.review_with(command, |_| Ok(()))
            .map(|answer| answer.map(|(review, ())| review))
    }

    /// Inspect the checked trial once, for example to draw the proposed page.
    /// The inspector receives no write access. Its result may accompany the review.
    /// # Errors
    /// Propagates editing, composition and inspection failures without acceptance.
    pub fn review_with<T>(
        &self,
        command: Command<'_>,
        inspect: impl FnOnce(&super::Placed<'_>) -> Result<T, InputError>,
    ) -> Result<Option<(Review<'p, 'doc>, T)>, InputError> {
        let Span(a, b) = self.span();
        let Some(Span(start, end)) = self.range(a.min(b), a.max(b), command)? else {
            return Ok(None);
        };
        let stamp = self.story.stamp();
        let (result, insertion) = match command {
            Command::Text(text) => {
                let at = start.1.checked_add(text.len()).ok_or(InputError::Range)?;
                (
                    self.story
                        .preview(&stamp, [Action::Replace(start, end, text)]),
                    Position(start.0, at),
                )
            }
            Command::Break => {
                let para = start.0.checked_add(1).ok_or(InputError::Range)?;
                let actions = [Action::Replace(start, end, ""), Action::Split(start)];
                (self.story.preview(&stamp, actions), Position(para, 0))
            }
            Command::Delete | Command::Backspace => (
                self.story
                    .preview(&stamp, [Action::Replace(start, end, "")]),
                start,
            ),
        };
        let plan = result.map_err(InputError::Story)?;
        let placed = self
            .story
            .trial_place_incremental(&plan, self.plan, self.engine, &self.placed)
            .map_err(InputError::Place)?;
        let result = inspect(&placed)?;
        let remainder = placed.remainder();
        Ok(Some((
            Review {
                plan,
                placed,
                remainder,
                insertion,
            },
            result,
        )))
    }

    fn range(
        &self,
        a: Position,
        b: Position,
        command: Command<'_>,
    ) -> Result<Option<Span>, InputError> {
        if a != b {
            return Ok(Some(Span(a, b)));
        }
        let direction = match command {
            Command::Text(_) | Command::Break => return Ok(Some(Span(a, b))),
            Command::Delete => Move::Next,
            Command::Backspace => Move::Previous,
        };
        let step = |here| {
            self.placed
                .navigate(here, direction)
                .map_err(InputError::Layout)
        };
        let next = match step(self.focus)? {
            Some(other) if other.source == a => step(other)?,
            result => result,
        };
        Ok(next.map(|c| Span(a.min(c.source), a.max(c.source))))
    }
}
