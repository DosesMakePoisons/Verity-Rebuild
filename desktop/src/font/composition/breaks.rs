//! Compare possible line breaks and recover the chosen path.
use super::*;

pub(super) fn first_cut(cuts: &[usize], i: usize) -> usize {
    if cuts.len() > 1 {
        *cuts.last().unwrap()
    } else {
        i.max(1)
    }
}
pub(super) fn best_line(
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
pub(super) fn extend_paths(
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
pub(super) fn planned_break(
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
