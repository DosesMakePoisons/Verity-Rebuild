//! Answer Knuth-Plass text's lines from the new breaker, one line at a time, and keep the
//! paragraphs planned last so that each is planned once and not once for every line.
//! Used by: `composition.rs`.
use super::{pieces::SetLine, *};
use verity_breaker::answer::FallbackReason;

/// The give the breaker's later tries add, as a part of the narrowest width: the one its
/// guidance asks for.
pub(super) const EXTRA_GIVE: (i64, i64) = (1, 50);

/// The paragraphs planned last, the newest at the end.
#[derive(Default)]
pub(super) struct Plans(Vec<Rc<Plan>>);

/// One planned paragraph with everything it was planned from. A kept plan is used again only
/// when all of that is equal, so a line never depends on what was asked before.
struct Plan {
    units: Vec<Unit>,
    widths: (i64, i64),
    justify: bool,
    lines: Vec<SetLine>,
    fallback: Option<Fallback>,
}

impl Plan {
    fn new(units: &[Unit], widths: (i64, i64), justify: bool) -> Result<Self, String> {
        let (lines, answer) = pieces::set(units, widths, justify, EXTRA_GIVE)?;
        let fallback = answer.fallback_reason().map(|reason| match reason {
            FallbackReason::OutOfBudget => Fallback::OutOfBudget,
            FallbackReason::NoLegalAnswer => Fallback::NoLegalAnswer,
        });
        Ok(Self {
            units: units.to_vec(),
            widths,
            justify,
            lines,
            fallback,
        })
    }
}

/// The line the page asks for. Widths are in window counts.
#[derive(Clone, Copy)]
pub(super) struct Asked {
    /// The byte the line starts at.
    pub(super) start: usize,
    pub(super) width: i64,
    pub(super) first_indent: i64,
    pub(super) justify: bool,
}

impl Plans {
    /// Pages ask for a paragraph's lines in a row, so few plans are ever wanted at once.
    const MOST: usize = 8;

    /// How many glyphs each kept plan has.
    #[cfg(test)]
    pub(super) fn sizes(&self) -> Vec<usize> {
        self.0.iter().map(|plan| plan.units.len()).collect()
    }

    /// Sets one line of the paragraph `full`. Where the paragraph goes on into a column of
    /// another width, its next line may not start where the plan for that width has one. Then
    /// the lines just ahead are planned from there. The line says why the breaker's own fallback
    /// set its plan, if it did.
    /// # Errors
    /// `PlanRanOver` for a planned line the page cannot take, and `NoPlan` for every other cause.
    pub(super) fn line(&mut self, full: &[Unit], asked: Asked) -> Result<Run, Fallback> {
        let run = self.planned(full, asked).map_err(|_| Fallback::NoPlan)?;
        // The page takes a line past its edge only when it holds a single glyph, and so two stops.
        if run.overrun.is_some() && run.stops.len() > 2 {
            return Err(Fallback::PlanRanOver);
        }
        Ok(run)
    }

    fn planned(&mut self, full: &[Unit], asked: Asked) -> Result<Run, String> {
        let first = full.partition_point(|unit| unit.end <= asked.start);
        let widths = if asked.start == 0 {
            (asked.width, asked.width + asked.first_indent)
        } else {
            (asked.width - asked.first_indent, asked.width)
        };
        let whole = self.plan(full, widths, asked.justify);
        if asked.start == 0 {
            let plan = whole?;
            return run(full, (&plan, &plan.lines[0]), asked);
        }
        // An indent wider than this column leaves no first line to plan the whole from.
        if let Ok(plan) = whole
            && let Some(line) = plan.lines.iter().find(|line| line.units.0 == first)
        {
            return run(full, (&plan, line), asked);
        }
        let rest = &full[first..];
        let ahead = &rest[..lines_ahead(rest, asked.width)];
        let plan = self.plan(ahead, (asked.width, asked.width), asked.justify)?;
        run(rest, (&plan, &plan.lines[0]), asked)
    }

    fn plan(
        &mut self,
        units: &[Unit],
        widths: (i64, i64),
        justify: bool,
    ) -> Result<Rc<Plan>, String> {
        let is_same = |plan: &Rc<Plan>| {
            plan.widths == widths && plan.justify == justify && plan.units == units
        };
        let kept = self.0.iter().rposition(is_same).map(|at| self.0.remove(at));
        let plan = kept.map_or_else(|| Plan::new(units, widths, justify).map(Rc::new), Ok)?;
        self.0.push(plan.clone());
        self.0.drain(..self.0.len().saturating_sub(Self::MOST));
        Ok(plan)
    }
}

/// How many glyphs to plan to choose one line well: about a dozen lines of them, up to the end
/// of a word. Text further on hardly ever changes the choice, and planning all of it again for
/// each line of a long paragraph is slow.
fn lines_ahead(rest: &[Unit], width: i64) -> usize {
    const LINES: i64 = 12;
    let mut room = LINES * width.max(1) * Q;
    let within = rest.iter().take_while(|unit| {
        room -= unit.advance;
        room >= 0
    });
    let within = within.count().max(1);
    if within == rest.len() {
        return within;
    }
    let word_end = rest[..within].iter().rposition(|unit| unit.space);
    word_end.map_or(within, |space| space + 1)
}

/// A planned line as the page takes it: a caret stop before each glyph and one after the last.
fn run(units: &[Unit], (plan, line): (&Plan, &SetLine), asked: Asked) -> Result<Run, String> {
    let (first, after) = line.units;
    let glyphs = units.get(first..after).ok_or("glyphs")?;
    let last = glyphs.last().ok_or("empty line")?;
    let end = if after == units.len() {
        End::Paragraph
    } else if last.space {
        End::Space
    } else {
        End::Cut
    };
    let mut places = line.stops.clone();
    // A space that ends a line takes no room in the plan, but the caret can stand after it.
    if let Some(place) = places.last_mut().filter(|_| last.space) {
        *place = if end == End::Paragraph {
            let after_space = *place + (last.advance + Q / 2) / Q;
            after_space.min(asked.width.max(*place))
        } else {
            *place + 1
        };
    }
    let excess = places.last().map_or(0, |place| place - asked.width);
    let bytes = std::iter::once(asked.start).chain(glyphs.iter().map(|unit| unit.end));
    let stops = bytes.zip(places).map(|(byte, place)| {
        let advance = line_place(place)?;
        Ok(Stop { byte, advance })
    });
    let overrun = (excess > 0).then(|| Length::new(excess));
    Ok(Run {
        stops: stops.collect::<Result<_, String>>()?,
        end,
        overrun: overrun.transpose().map_err(|e| format!("{e:?}"))?,
        fallback: plan.fallback,
    })
}

/// A place already in whole counts, under the cause the page expects of every stop.
fn line_place(place: i64) -> Result<verity_numbers::rounding::Rounded<Length>, String> {
    let rounding = Rounding {
        direction: Round::Nearest,
        cause: Cause::LinePlace,
    };
    let whole = Ratio::new(1, 1).and_then(|ratio| Length::new(place)?.scale(ratio, rounding));
    whole.map_err(|e| format!("{e:?}"))
}
