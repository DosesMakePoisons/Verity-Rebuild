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
    fn ratio(&self, delta: i64, width: i64, (tail, justify): (bool, bool)) -> Option<f64> {
        let shrink = self.glue / 3 + self.letters / Self::TIGHT;
        if delta < 0 && (!justify || tail || -delta > shrink) {
            return None;
        }
        let g = self.glue as f64;
        let letters = self.letters as f64;
        Some(if tail {
            0.
        } else if !justify {
            delta as f64 / (width as f64 * 0.30)
        } else if delta < 0 {
            delta as f64 / (g / 3. + letters / Self::TIGHT as f64)
        } else {
            delta as f64 / (g / 2. + letters / Self::LOOSE as f64).max(1.)
        })
    }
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
// Word boxes, adjustable interword glue and four line fitness classes.
// Use the full paragraph on each query so the fitness of the previous line
// still influences the continuation. This trial has equal-width columns.
#[derive(Clone, Copy)]
struct Path {
    demerits: f64,
    from: usize,
    class: usize,
}
pub(super) fn paragraph_breaks(
    u: &[Unit],
    first: i64,
    body: i64,
    justify: bool,
) -> Option<Vec<usize>> {
    let mut cuts = vec![0];
    cuts.extend((0..u.len()).filter(|&i| cut(u, i)).map(|i| i + 1));
    if cuts.len() > 300 || first <= 0 || body <= 0 {
        return None;
    }
    let mut paths = vec![[None; 4]; cuts.len()];
    paths[0][1] = Some(Path {
        demerits: 0.,
        from: 0,
        class: 1,
    });
    for i in 0..cuts.len() - 1 {
        let width = if i == 0 { first } else { body };
        if paths[i].iter().all(Option::is_none) {
            continue;
        }
        extend_paths(u, &cuts, &mut paths, (i, width, justify));
    }
    let mut j = cuts.len() - 1;
    let mut path = paths[j]
        .iter()
        .flatten()
        .min_by(|a, b| a.demerits.total_cmp(&b.demerits))
        .copied()?;
    let mut breaks = vec![];
    while j > 0 {
        breaks.push(cuts[j]);
        j = path.from;
        path = paths[j][path.class]?;
    }
    breaks.reverse();
    Some(breaks)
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
        ("latin_toolbar", 2)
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
        let indent = f.first_indent.count() * Q;
        let body = cap + if start == 0 { indent } else { 0 };
        let mode = p.local().composition;
        let kp = mode == Composition::KnuthPlass;
        let full = self.units(
            p,
            (if kp { 0 } else { start }, p.text().len()),
            f.size.count(),
        )?;
        let offset = full.partition_point(|g| g.end <= start);
        let units = &full[offset..];
        let planned = kp
            .then(|| {
                planned_break(
                    &full,
                    offset,
                    (body, indent, cap),
                    f.alignment == Alignment::Justified,
                )
            })
            .flatten();
        let n = planned.unwrap_or_else(|| choose(units, cap, body, mode == Composition::Balanced));
        let chosen = &units[..n];
        let end = if n == units.len() {
            End::Paragraph
        } else if chosen[n - 1].space {
            End::Space
        } else {
            End::Cut
        };
        finish_line(
            chosen,
            start,
            width,
            (kp, f.alignment == Alignment::Justified, end),
        )
    }
}
fn first_cut(cuts: &[usize], i: usize) -> usize {
    if cuts.len() > 1 {
        *cuts.last().unwrap()
    } else {
        i.max(1)
    }
}
fn best_line(
    u: &[Unit],
    cuts: &[usize],
    cost: &mut [f64],
    (i, limit): (usize, i64),
) -> Option<usize> {
    let n = cuts.len();
    let mut best = None;
    let mut line = Measure::default();
    for j in i + 1..n {
        for g in &u[cuts[j - 1]..cuts[j]] {
            line.add(g);
        }
        let slack = limit - line.x + wrap_discount(&u[cuts[j] - 1], j + 1 < n);
        if slack < 0 {
            break;
        }
        let ratio = slack as f64 / limit as f64;
        let bad = badness(ratio, i, j, n);
        let score = (1. + bad).powi(2) + cost[j];
        if score < cost[i] {
            cost[i] = score;
            best = Some(cuts[j]);
        }
    }
    best
}
fn badness(ratio: f64, i: usize, j: usize, n: usize) -> f64 {
    if j == n - 1 {
        // A shortened final line is natural. Penalize an isolated last word and very short tails.
        let short = (ratio - 0.25).max(0.);
        100. * short.powi(3) + if j == i + 1 && i != 0 { 25. } else { 0. }
    } else {
        100. * ratio.powi(3)
    }
}
fn extend_paths(
    u: &[Unit],
    cuts: &[usize],
    paths: &mut [[Option<Path>; 4]],
    (i, width, justify): (usize, i64, bool),
) {
    let mut line = Measure::default();
    for j in i + 1..cuts.len() {
        for g in &u[cuts[j - 1]..cuts[j]] {
            line.add(g);
        }
        let tail = j + 1 == cuts.len();
        let end = cuts[j];
        let delta = width - line.x + wrap_discount(&u[end - 1], !tail);
        let Some(ratio) = line
            .spacing(u.get(end - 1))
            .ratio(delta, width, (tail, justify))
        else {
            continue;
        };
        let class: usize = if ratio < -0.5 {
            0
        } else if ratio <= 0.5 {
            1
        } else if ratio <= 1. {
            2
        } else {
            3
        };
        let bad = (100. * ratio.abs().powi(3)).min(10000.);
        let penalty = if tail && j == i + 1 && i > 0 {
            2500.
        } else {
            0.
        };
        update_paths(paths, (i, j), class, (bad, penalty));
    }
}
fn update_paths(
    paths: &mut [[Option<Path>; 4]],
    (i, j): (usize, usize),
    class: usize,
    (bad, penalty): (f64, f64),
) {
    for previous in 0..4 {
        let Some(prev) = paths[i][previous] else {
            continue;
        };
        let jump = if class.abs_diff(previous) > 1 {
            3000.
        } else {
            0.
        };
        let score = prev.demerits + (10. + bad).powi(2) + jump + penalty;
        if paths[j][class].is_none_or(|old| score < old.demerits) {
            paths[j][class] = Some(Path {
                demerits: score,
                from: i,
                class: previous,
            });
        }
    }
}
fn planned_break(
    full: &[Unit],
    offset: usize,
    (body, indent, cap): (i64, i64, i64),
    justify: bool,
) -> Option<usize> {
    let units = &full[offset..];
    paragraph_breaks(full, body - indent, body, justify).and_then(|ends| {
        // A new column may have a different width. Replan the suffix
        // if the previous column ended off this width's break path.
        if offset != 0 && !ends.contains(&offset) {
            return paragraph_breaks(units, cap, body, justify)
                .and_then(|tail| tail.first().copied());
        }
        ends.into_iter().find(|&i| i > offset).map(|i| i - offset)
    })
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
    })
}
