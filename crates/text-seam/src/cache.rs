//! One checked answer per editing session. No caller-supplied previous rows.
use crate::{Clearance, Direction, Engine, Failure, Flow, Room, Row};
use std::sync::{Arc, Mutex};
use verity_document::story::{Draft, Position};

/// Shared immutable lines after structural replay.
#[derive(Clone)]
pub struct Checked {
    /// Rows in reading order.
    pub rows: Arc<[Row]>,
    /// First position that did not fit.
    pub remainder: Option<Position>,
    /// Engine name and version.
    pub engine: (&'static str, u32),
}

struct Snapshot<'doc> {
    draft: Draft<'doc>,
    rooms: Vec<Room>,
    direction: Direction,
    dedicated: bool,
    geometry: Arc<()>,
    plain: bool,
    fonts: Arc<()>,
    answer: Checked,
}

/// A bounded composition cache. Dropping a proposal requires no invalidation.
#[derive(Default)]
pub struct Cache<'doc>(Mutex<Option<Arc<Snapshot<'doc>>>>);

/// Room and clearance inputs for one composition request.
#[derive(Clone, Copy)]
pub struct CompositionPlan<'a> {
    /// Ordered frame capacities.
    pub rooms: &'a [Room],
    /// Story direction.
    pub direction: Direction,
    /// Whether to reserve the first room.
    pub dedicated: bool,
    /// Exclusions and geometry revision.
    pub clearance: &'a dyn Clearance,
}
impl<'doc> Cache<'doc> {
    fn previous(&self) -> Option<Arc<Snapshot<'doc>>> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Compose against the requested source, reusing only compatible immutable inputs.
    /// # Errors
    /// Returns the same composition and structural errors as full replay.
    pub fn compose(
        &self,
        draft: &Draft<'doc>,
        spec: CompositionPlan<'_>,
        engine: &impl Engine,
    ) -> Result<Checked, Failure> {
        let CompositionPlan {
            rooms,
            direction,
            dedicated,
            clearance,
        } = spec;
        let flow = Flow::new(draft, rooms, direction)?
            .with_clearance(clearance)
            .dedicated_first(dedicated);
        let tokens = clearance.geometry_token().zip(engine.cache_token());
        // Never hold the lock during shaping or geometry callbacks.
        let previous = self.previous();
        let compatible =
            previous.filter(|p| p.compatible(tokens.as_ref(), &flow, engine.identity()));
        let unchanged = compatible.as_ref().is_some_and(|p| p.same_text(draft));
        if let Some(p) = &compatible
            && unchanged
            && p.rooms == rooms
        {
            return Ok(p.answer.clone());
        }
        // A balanced answer can be returned verbatim, but only natural rows
        // can seed an edit or resize. Hard starts apply during placement.
        // Soft repairs follow the join.
        let compatible = compatible.filter(|p| !constrained(&p.draft));
        let layout = match &compatible {
            Some(p) if p.rooms == rooms => flow.compose_incremental(engine, &p.draft, &p.answer)?,
            Some(p) if unchanged && p.plain && clearance.unobstructed() => {
                flow.resize(engine, &p.rooms, &p.answer)?
            }
            _ => flow.compose(engine)?,
        };
        if let Some(p) = compatible.filter(|p| p.can_check_delta(&flow)) {
            flow.check_delta(&layout.rows, layout.remainder, &p.answer)?;
            #[cfg(any(test, debug_assertions))]
            flow.check(&layout.rows, layout.remainder)?;
        } else {
            flow.check(&layout.rows, layout.remainder)?;
        }
        let answer = Checked {
            rows: layout.rows.into(),
            remainder: layout.remainder,
            engine: layout.engine,
        };
        if let Some((geometry, fonts)) = tokens {
            let next = Snapshot {
                draft: draft.clone(),
                rooms: rooms.to_vec(),
                direction,
                dedicated,
                geometry,
                plain: clearance.unobstructed(),
                fonts,
                answer: answer.clone(),
            };
            *self
                .0
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Arc::new(next));
        }
        Ok(answer)
    }
}

impl Snapshot<'_> {
    // Full-width clearance cannot skip a strip, so an unchanged tail keeps its skip count.
    fn can_check_delta(&self, flow: &Flow<'_>) -> bool {
        self.plain
            && flow.clearance.is_some_and(Clearance::unobstructed)
            && !constrained(flow.draft)
    }
    fn same_text(&self, draft: &Draft<'_>) -> bool {
        let old = self.draft.paragraphs();
        let new = draft.paragraphs();
        old.len() == new.len() && old.iter().zip(new).all(|(a, b)| Arc::ptr_eq(a, b))
    }
    fn compatible(
        &self,
        tokens: Option<&(Arc<()>, Arc<()>)>,
        flow: &Flow<'_>,
        engine: (&'static str, u32),
    ) -> bool {
        let Some((geometry, fonts)) = tokens else {
            return false;
        };
        (Arc::ptr_eq(geometry, &self.geometry)
            // Unobstructed frames may still belong to different pages.
            || (self.plain && flow.clearance.is_some_and(Clearance::unobstructed)
                && !constrained(&self.draft)))
            && Arc::ptr_eq(fonts, &self.fonts)
            && self.answer.engine == engine
            && self.direction == flow.direction
            && self.dedicated == flow.dedicated_first
            && self.rooms.len() == flow.rooms.len()
            && flow.draft.same_styles(&self.draft)
    }
}

fn constrained(draft: &Draft<'_>) -> bool {
    draft
        .paragraphs()
        .iter()
        .any(|p| p.rules() != verity_document::story::ParagraphRules::default())
}
