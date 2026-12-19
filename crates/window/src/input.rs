//! A focus and anchor on one immutable Door placement.
//! Used by: pointer, keyboard and headless interaction.
use super::{Camera, Caret, Error, Identity, Image, Length, Marks, PlacementError, Span};
use verity_door::story::{
    self, Position, Story,
    measure::Engine,
    placement::{Candidate, Move, Placed, Plan},
};

mod edit;
pub use edit::{Command, Overflow, Review};

/// Input failures leave focus, history and authored text alone.
/// Used by: interaction hosts.
#[derive(Debug, PartialEq, Eq)]
pub enum InputError {
    /// Refusal from the current or proposed story.
    Story(story::Error),
    /// Page ownership or layout refusal.
    Place(story::PlaceError),
    /// No such occurrence in the checked layout.
    Layout(PlacementError),
    /// Camera or drawing refusal.
    View(Error),
    /// A position or arithmetic result cannot be represented.
    Range,
    /// Explicit approval is needed to keep a hidden suffix.
    Overset(Position),
}

/// Navigation in logical reading order.
/// Used by: keyboard adapters.
#[derive(Clone, Copy, Debug)]
pub enum Key {
    /// Prior measured occurrence.
    Previous,
    /// Following measured occurrence.
    Next,
    /// Beginning of the line.
    Home,
    /// End of the line.
    End,
    /// Preceding line at the preferred x.
    Up,
    /// Following line at the preferred x.
    Down,
}

/// Reuse one placement for pointer moves, selection and redraws.
/// Used by: native and scripted interactions.
pub struct Interaction<'s, 'p, 'doc, E> {
    story: &'s Story<'doc>,
    plan: &'p Plan<'p>,
    engine: &'p E,
    placed: Placed<'p>,
    anchor: Position,
    focus: Caret,
    preferred: Length,
}

impl<'s, 'p, 'doc, E: Engine> Interaction<'s, 'p, 'doc, E>
where
    'doc: 'p,
{
    /// Focus the first visible stop. The shared borrow holds the revision stable.
    /// # Errors
    /// Refuses failed composition or a layout without any visible stops.
    pub fn new(
        story: &'s Story<'doc>,
        plan: &'p Plan<'p>,
        engine: &'p E,
    ) -> Result<Self, InputError> {
        let placed = story
            .place(&story.stamp(), plan, engine)
            .map_err(InputError::Place)?;
        Self::from_placed(story, plan, engine, placed)
    }

    /// Construct an interaction in `O(1)` by promoting an already-computed `Placed` trial layout
    /// (eliminating the second full-story recomposition per keystroke — CF-06).
    /// # Errors
    /// Refuses a layout without any visible stops.
    pub fn from_placed(
        story: &'s Story<'doc>,
        plan: &'p Plan<'p>,
        engine: &'p E,
        placed: Placed<'p>,
    ) -> Result<Self, InputError> {
        let focus = placed.line(0).map_err(InputError::Layout)?.first;
        Ok(Self {
            story,
            plan,
            engine,
            placed,
            anchor: focus.source,
            focus,
            preferred: focus.point.x,
        })
    }
    /// Inspect the same checked answer used for all gestures.
    pub fn layout(&self) -> &Placed<'p> {
        &self.placed
    }
    /// Active end, retaining wrap affinity.
    pub fn focus(&self) -> Caret {
        self.focus
    }
    /// Ordered by gesture, even for a backwards drag.
    pub fn span(&self) -> Span {
        Span(self.anchor, self.focus.source)
    }
    /// Render focus and selection for one page.
    /// # Errors
    /// Refuses missing pages, unsupported engines or invalid camera settings.
    pub fn draw(&self, camera: &Camera, page: Identity) -> Result<Image, InputError> {
        camera
            .draw(
                &self.placed,
                page,
                Marks {
                    cursor: Some(self.focus),
                    selection: Some(self.span()),
                },
            )
            .map_err(InputError::View)
    }
    /// All possible frame targets in reading order. Empty frames stay explicit.
    /// # Errors
    /// Rejects invalid pixels and coordinate overflow.
    pub fn targets(
        &self,
        camera: &Camera,
        page: Identity,
        pixel: (u32, u32),
    ) -> Result<Vec<Candidate>, InputError> {
        let at = camera.locate(pixel).map_err(InputError::View)?;
        self.placed
            .strip_candidates(page, at)
            .map_err(InputError::Layout)
    }
    /// Place or extend to a checked stop, including a caller-chosen overlap candidate.
    /// # Errors
    /// Rejects any mismatched position, frame, line or point.
    pub fn point(&mut self, at: Caret, extend: bool) -> Result<(), InputError> {
        if !self
            .placed
            .carets(at.source)
            .map_err(InputError::Layout)?
            .contains(&at)
        {
            return Err(InputError::View(Error::Cursor));
        }
        self.set(at, extend, at.point.x);
        Ok(())
    }
    /// Move or extend by one logical step. False means the visible edge was reached.
    /// # Errors
    /// Rejects a movement that cannot be projected.
    pub fn press(&mut self, key: Key, extend: bool) -> Result<bool, InputError> {
        let movement = match key {
            Key::Previous => Move::Previous,
            Key::Next => Move::Next,
            Key::Home => Move::Home,
            Key::End => Move::End,
            Key::Up => Move::Up(self.preferred),
            Key::Down => Move::Down(self.preferred),
        };
        let Some(at) = self
            .placed
            .navigate(self.focus, movement)
            .map_err(InputError::Layout)?
        else {
            return Ok(false);
        };
        let preferred = match key {
            Key::Up | Key::Down => self.preferred,
            Key::Previous | Key::Next | Key::Home | Key::End => at.point.x,
        };
        self.set(at, extend, preferred);
        Ok(true)
    }
    fn set(&mut self, at: Caret, extend: bool, preferred: Length) {
        if !extend {
            self.anchor = at.source;
        }
        self.focus = at;
        self.preferred = preferred;
    }

    /// Borrow selected text as paragraph fragments, without synthetic hyphens.
    /// # Errors
    /// Propagates Door selection and source refusals.
    pub fn fragments(&self) -> Result<Vec<Vec<&str>>, InputError> {
        let sel = self
            .story
            .select(&self.story.stamp(), &[self.span()])
            .map_err(InputError::Story)?;
        self.story.fragments(&sel).map_err(InputError::Story)
    }
}
