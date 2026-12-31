//! The Knuth-Plass planning Verity used before the new breaker. It is kept for tests alone, as
//! the measure the new lines are compared with.
//! Used by: `comparison_tests.rs`, `plan_tests.rs`, and the tests in `font.rs`.
use super::*;

/// Sets one line as Verity did before the new breaker.
pub(in crate::font) fn line(
    fonts: &Fonts,
    q: &Question<'_>,
    start: usize,
    width: Length,
) -> Result<Run, Failure> {
    let p = q.paragraph();
    let f = q.formats();
    let cap = width.count() * Q;
    let indent = f.first_indent.count() * Q;
    let body = cap + if start == 0 { indent } else { 0 };
    let justify = f.alignment == Alignment::Justified;
    let full = fonts.units(p, (0, p.text().len()), f.size.count())?;
    let offset = full.partition_point(|g| g.end <= start);
    let units = &full[offset..];
    let planned = planned_break(&full, offset, (body, indent, cap), justify);
    let n = planned.unwrap_or_else(|| choose(units, cap, body, false));
    let chosen = &units[..n];
    let end = if n == units.len() {
        End::Paragraph
    } else if chosen[n - 1].space {
        End::Space
    } else {
        End::Cut
    };
    finish_line(chosen, start, width, (true, justify, end))
}
impl Spacing {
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
pub(in crate::font) fn paragraph_breaks(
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
