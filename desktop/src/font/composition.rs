//! Native line measurement, break selection and caret advances.
use super::*;
// At a soft wrap only reserve one document unit for the distinct caret
// after the separator. Measure, score and draw using the same advance.
fn wrap_discount(g: &Unit, wraps: bool) -> i64 {
    if wraps && g.space {
        (g.advance - Q).max(0)
    } else {
        0
    }
}
// Tab stops repeat every 48 page units, relative to the line origin.
// Only spaces after the final tab may stretch, keeping all stops fixed.
#[derive(Default)]
struct Measure {
    x: i64,
    glue: i64,
    // Sum of em sizes at eligible inter-letter boundaries after the last tab.
    letters: i64,
    previous: i64,
}
// A single post-tab spacing budget drives both break scoring and caret placement.
struct Spacing {
    glue: i64,
    letters: i64,
}
impl Spacing {
    const TIGHT: i64 = 125;
    const LOOSE: i64 = 80;
    fn tracking(&self, adjustment: i64) -> i64 {
        let normal = adjustment.clamp(-self.glue / 6, self.glue / 5);
        (adjustment - normal).clamp(-self.letters / Self::TIGHT, self.letters / Self::LOOSE)
    }
}
impl Measure {
    fn spacing(&self, last: Option<&Unit>) -> Spacing {
        let glue = self.glue - last.filter(|g| g.space).map_or(0, |g| g.advance);
        Spacing {
            glue,
            letters: if glue > 0 { self.letters } else { 0 },
        }
    }
    fn add(&mut self, g: &Unit) {
        if g.tab {
            const STEP: i64 = 48 * Q;
            self.x = ((self.x + Q / 2) / STEP + 1) * STEP;
            self.glue = 0;
            self.letters = 0;
            self.previous = 0;
            return;
        }
        self.x += g.advance;
        if g.space {
            self.glue += g.advance;
            self.previous = 0;
        } else {
            self.letters += self.previous.min(g.size) * Q;
            self.previous = g.size;
        }
    }
}
fn cut(u: &[Unit], i: usize) -> bool {
    i + 1 == u.len() || u[i].space || u[i + 1].tab
}
// A bounded word-glue paragraph solver for the sample's equal-width columns.
pub(super) fn choose(u: &[Unit], width: i64, next_width: i64, optimize: bool) -> usize {
    let mut sum = Measure::default();
    let mut cuts = vec![0];
    let mut last = 0;
    for (i, g) in u.iter().enumerate() {
        sum.add(g);
        if sum.x - wrap_discount(g, i + 1 < u.len()) > width && last == 0 {
            last = first_cut(&cuts, i);
        }
        if !optimize && last != 0 {
            return last;
        }
        if cut(u, i) {
            cuts.push(i + 1)
        }
    }
    if last == 0 {
        return u.len();
    }
    if cuts.len() > 300 {
        return last;
    }
    let n = cuts.len();
    let mut cost = vec![f64::INFINITY; n];
    cost[n - 1] = 0.;
    let mut best = last;
    for i in (0..n - 1).rev() {
        let limit = if i == 0 { width } else { next_width };
        let end = best_line(u, &cuts, &mut cost, (i, limit));
        if i == 0
            && let Some(end) = end
        {
            best = end;
        }
    }
    best
}
impl Engine for Fonts {
    fn cache_token(&self) -> Option<std::sync::Arc<()>> {
        #[cfg(test)]
        if self.cold {
            return None;
        }
        Some(self.token.clone())
    }
    fn identity(&self) -> (&'static str, u32) {
        ("latin_toolbar", 3)
    }
    fn supports(&self, q: &Question<'_>, dir: Direction) -> Result<(), Failure> {
        let p = q.paragraph();
        if dir != Direction::LeftToRight
            || !p.attachments().is_empty()
            || p.text().len() > 4096
            || !p.text().chars().all(|c| {
                c == ' '
                    || c == '\t'
                    || c.is_ascii_graphic()
                    || matches!(c,'\u{00c0}'..='\u{00ff}'|'\u{2010}'..='\u{201d}'|'\u{2026}')
            })
        {
            return Err(Failure::Unsupported("Latin trial only"));
        }
        self.units(p, (0, p.text().len()), q.formats().size.count())?;
        Ok(())
    }
    fn line(&self, q: &Question<'_>, start: usize, width: Length) -> Result<Run, Failure> {
        #[cfg(test)]
        self.calls.set(self.calls.get() + 1);
        let p = q.paragraph();
        let f = q.formats();
        let cap = width.count() * Q;
        let indent = f.first_indent.count();
        let body = cap + if start == 0 { indent * Q } else { 0 };
        let mode = p.local().composition;
        let kp = mode == Composition::KnuthPlass;
        let justify = f.alignment == Alignment::Justified;
        let full = self.units(
            p,
            (if kp { 0 } else { start }, p.text().len()),
            f.size.count(),
        )?;
        let asked = plans::Asked {
            start,
            width: width.count(),
            first_indent: indent,
            justify,
        };
        // The breaker has no line the page can take in a frame narrower than a letter. A line
        // it cannot answer, for that or any other cause, is filled as far as it goes, and says so.
        let fallback = if kp {
            match self.plans.borrow_mut().line(&full, asked) {
                Ok(run) => return Ok(run),
                Err(cause) => Some(cause),
            }
        } else {
            None
        };
        let units = &full[full.partition_point(|g| g.end <= start)..];
        let n = choose(units, cap, body, mode == Composition::Balanced);
        let chosen = &units[..n];
        let end = if n == units.len() {
            End::Paragraph
        } else if chosen[n - 1].space {
            End::Space
        } else {
            End::Cut
        };
        let run = finish_line(chosen, start, width, (kp, justify, end))?;
        Ok(Run { fallback, ..run })
    }
}
fn finish_line(
    chosen: &[Unit],
    start: usize,
    width: Length,
    (kp, justify, end): (bool, bool, End),
) -> Result<Run, Failure> {
    let cap = width.count() * Q;
    let n = chosen.len();
    let mut natural = Measure::default();
    let mut stretch_from = 0;
    for (i, g) in chosen.iter().enumerate() {
        natural.add(g);
        if g.tab {
            stretch_from = i + 1;
        }
    }
    let spacing = natural.spacing(chosen.last());
    let glue = spacing.glue;
    let discount = chosen
        .last()
        .map_or(0, |g| wrap_discount(g, end == End::Space));
    let adjustment = if justify && end == End::Space && glue > 0 {
        cap + discount - natural.x
    } else {
        0
    };
    // Use normal word spacing first, then share the remaining correction
    // across letter gaps without scaling the outlines. Keep tabs fixed.
    let tracking = if kp { spacing.tracking(adjustment) } else { 0 };
    let adjustment = adjustment - tracking;
    let mut letter_sum = 0;
    let mut consumed = 0;
    let advance = |x| {
        Length::new(x)?.scale(
            Ratio::new(1, Q)?,
            Rounding {
                direction: Round::Nearest,
                cause: Cause::LinePlace,
            },
        )
    };
    let mut stops = vec![Stop {
        byte: start,
        advance: advance(0)?,
    }];
    let mut pen = Measure::default();
    let share =
        |amount: i64| (i128::from(amount) * i128::from(adjustment) / i128::from(glue)) as i64;
    for (i, g) in chosen.iter().enumerate() {
        let old = pen.letters;
        pen.add(g);
        if tracking != 0 && i >= stretch_from && pen.letters > old {
            let total = (i128::from(pen.letters) * i128::from(tracking)
                / i128::from(natural.letters)) as i64;
            pen.x += total - letter_sum;
            letter_sum = total;
            // The corrected boundary is the start of the current glyph.
            stops.last_mut().unwrap().advance = advance(pen.x - g.advance)?;
        }
        if i + 1 == n {
            pen.x -= discount;
        }
        if i >= stretch_from && g.space && i + 1 < n && adjustment != 0 {
            pen.x += share(consumed + g.advance) - share(consumed);
            consumed += g.advance;
        }
        stops.push(Stop {
            byte: g.end,
            advance: advance(pen.x)?,
        });
    }
    let excess = stops.last().unwrap().advance.result().minus(width)?;
    Ok(Run {
        stops,
        end,
        overrun: (excess > Length::ZERO).then_some(excess),
        fallback: None,
    })
}

mod breaks;
use breaks::{best_line, first_cut};
#[cfg(test)]
pub(super) mod earlier;
