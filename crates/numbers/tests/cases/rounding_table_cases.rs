//! Named cases for every row of the table of named rounding in brief 3.4, in all three
//! directions, by `Length::scale` (guide N3; decision 6: halves away from zero). Task list
//! group K-Rnd-table.

use verity_numbers::rounding::Cause::Scale;
use verity_numbers::rounding::Direction::{Down, Nearest, Up};
use verity_numbers::rounding::Rounding;

use super::length_cases::times;
use super::support::{Seen, rounding, took};
use super::{expect, finish};

/// One row of the table: the case, the count of units, the ratio, the rounding, the answer.
type Row = (&'static str, i64, (i64, i64), Rounding, Seen<i64>);

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "one long, flat table of cases (code standard, section 5)"
)]
fn rounding_table_cases() {
    let half = (1, 2);
    let third = (1, 3);
    let cases: Vec<Row> = vec![
        (
            "N3 Rnd table 1.5 nearest is 2, lost +1/2",
            3,
            half,
            rounding(Nearest, Scale),
            took(2, (1, 2), Scale),
        ),
        (
            "N3 Rnd table 1.5 down is 1, lost -1/2",
            3,
            half,
            rounding(Down, Scale),
            took(1, (-1, 2), Scale),
        ),
        (
            "N3 Rnd table 1.5 up is 2, lost +1/2",
            3,
            half,
            rounding(Up, Scale),
            took(2, (1, 2), Scale),
        ),
        (
            "N3 Rnd table 0.5 nearest is 1, lost +1/2",
            1,
            half,
            rounding(Nearest, Scale),
            took(1, (1, 2), Scale),
        ),
        (
            "N3 Rnd table 0.5 down is 0, lost -1/2",
            1,
            half,
            rounding(Down, Scale),
            took(0, (-1, 2), Scale),
        ),
        (
            "N3 Rnd table 0.5 up is 1, lost +1/2",
            1,
            half,
            rounding(Up, Scale),
            took(1, (1, 2), Scale),
        ),
        (
            "N3 Rnd table -0.5 nearest is -1, lost -1/2",
            -1,
            half,
            rounding(Nearest, Scale),
            took(-1, (-1, 2), Scale),
        ),
        (
            "N3 Rnd table -0.5 down is -1, lost -1/2",
            -1,
            half,
            rounding(Down, Scale),
            took(-1, (-1, 2), Scale),
        ),
        (
            "N3 Rnd table -0.5 up is 0, lost +1/2",
            -1,
            half,
            rounding(Up, Scale),
            took(0, (1, 2), Scale),
        ),
        (
            "N3 Rnd table -1.5 nearest is -2, lost -1/2",
            -3,
            half,
            rounding(Nearest, Scale),
            took(-2, (-1, 2), Scale),
        ),
        (
            "N3 Rnd table -1.5 down is -2, lost -1/2",
            -3,
            half,
            rounding(Down, Scale),
            took(-2, (-1, 2), Scale),
        ),
        (
            "N3 Rnd table -1.5 up is -1, lost +1/2",
            -3,
            half,
            rounding(Up, Scale),
            took(-1, (1, 2), Scale),
        ),
        (
            "N3 Rnd table -1,587.5 nearest is -1,588, lost -1/2",
            -50_800,
            (1, 32),
            rounding(Nearest, Scale),
            took(-1_588, (-1, 2), Scale),
        ),
        (
            "N3 Rnd table -1,587.5 down is -1,588, lost -1/2",
            -50_800,
            (1, 32),
            rounding(Down, Scale),
            took(-1_588, (-1, 2), Scale),
        ),
        (
            "N3 Rnd table -1,587.5 up is -1,587, lost +1/2",
            -50_800,
            (1, 32),
            rounding(Up, Scale),
            took(-1_587, (1, 2), Scale),
        ),
        (
            "N3 Rnd table 1/3 nearest is 0, lost -1/3",
            1,
            third,
            rounding(Nearest, Scale),
            took(0, (-1, 3), Scale),
        ),
        (
            "N3 Rnd table 1/3 down is 0, lost -1/3",
            1,
            third,
            rounding(Down, Scale),
            took(0, (-1, 3), Scale),
        ),
        (
            "N3 Rnd table 1/3 up is 1, lost +2/3",
            1,
            third,
            rounding(Up, Scale),
            took(1, (2, 3), Scale),
        ),
        (
            "N3 Rnd table -1/3 nearest is 0, lost +1/3",
            -1,
            third,
            rounding(Nearest, Scale),
            took(0, (1, 3), Scale),
        ),
        (
            "N3 Rnd table -1/3 down is -1, lost -2/3",
            -1,
            third,
            rounding(Down, Scale),
            took(-1, (-2, 3), Scale),
        ),
        (
            "N3 Rnd table -1/3 up is 0, lost +1/3",
            -1,
            third,
            rounding(Up, Scale),
            took(0, (1, 3), Scale),
        ),
    ];
    let mut failures = Vec::new();
    for (case, count, ratio, how, want) in &cases {
        expect(&mut failures, case, &times(*count, *ratio, *how), want);
    }
    finish(&failures);
}
