//! Keep only the exposed parts of the sources. Copy an existing outline intact
//! for a single-object Merge, including any added points and stroke gaps.
//! Used by: Merge, Apply and Confirm Connection.
use super::{
    BTreeMap, Curve, Draft, Identity, JoinedEdge, JoinedOutline, OPEN, Region, ResultOf, Trace,
    next,
};
use crate::code::picture_trial::{Boolean, Combination, PendingConnection};

#[derive(Clone, Copy)]
enum Mark {
    None,
    Bridge,
    Cut,
}

impl JoinedOutline {
    pub(in crate::code::picture_trial::regions) fn trace(
        draft: &Draft,
        pending: &PendingConnection,
        region: &Region,
    ) -> ResultOf<Self> {
        let mut trace = Trace::default();
        let picks = pending.selection;
        trace.source(draft, picks.first.object, false)?;
        if picks.second.object != picks.first.object {
            trace.source(draft, picks.second.object, false)?;
        }
        trace.collect(&pending.bridge, true)?;
        trace.finish(region, &pending.bridge, Mark::Bridge)
    }

    pub(in crate::code::picture_trial::regions) fn merged(
        draft: &Draft,
        sources: &[Identity],
        region: &Region,
    ) -> ResultOf<Self> {
        if let [id] = sources
            && let Some(item) = draft.compound(*id)
        {
            return match item.definition {
                Some(recipe) => Self::boolean(draft, recipe, region),
                None => item.outline.clone().ok_or(OPEN),
            };
        }
        let mut trace = Trace::default();
        for &id in sources {
            trace.source(draft, id, false)?;
        }
        trace.finish(region, &Region::default(), Mark::None)
    }

    fn boolean(draft: &Draft, recipe: Combination, area: &Region) -> ResultOf<Self> {
        let mut trace = Trace::default();
        trace.source(draft, recipe.first, false)?;
        let subtract = recipe.operation == Boolean::Subtract;
        let second = trace.source(draft, recipe.second, subtract)?;
        if subtract {
            return trace.finish(area, &second, Mark::Cut);
        }
        trace.finish(area, &Region::default(), Mark::None)
    }
}

impl Trace {
    fn finish(mut self, region: &Region, marked: &Region, mark: Mark) -> ResultOf<JoinedOutline> {
        self.scan(region)?;
        let mut pieces = self.pieces()?;
        super::junctions::align_crossings(&self, &mut pieces)?;
        self.horizontals(&mut pieces, marked)?;
        // Number in reading order, then append new handles without renumbering.
        pieces.sort_by_key(|p| (p.start.1, p.start.0, p.end.1, p.end.0));
        let mut path = JoinedOutline::default();
        let mut known = BTreeMap::new();
        for piece in pieces {
            let bridge = piece.marked && matches!(mark, Mark::Bridge);
            let cut = piece.marked && matches!(mark, Mark::Cut);
            let start = path.shared(&mut known, piece.start, (bridge, cut))?;
            let end = path.shared(&mut known, piece.end, (bridge, cut))?;
            let handles = piece
                .curve
                .map(super::Edge::controls)
                .transpose()?
                .flatten();
            path.edges.push(JoinedEdge {
                number: next(path.edges.len())?,
                start,
                end,
                bridge,
                cut,
                removed: false,
                handles,
                curve: piece.curve.filter(|_| handles.is_none()).map(|arc| Curve {
                    arc,
                    first: piece.start.0,
                    last: piece.end.0,
                }),
            });
        }
        if path.edges.is_empty() {
            return Err(OPEN);
        }
        Ok(path)
    }
}
