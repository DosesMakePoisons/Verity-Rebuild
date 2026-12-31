//! Compare possible line breaks.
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
