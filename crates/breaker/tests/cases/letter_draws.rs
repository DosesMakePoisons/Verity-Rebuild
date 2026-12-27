//! Letter give for the seeded draws (addendum 5; X12). `with_letters` takes a draw of `draws.rs`,
//! `search_draws.rs` or `wide_draws.rs` and gives its boxes letters that widen and narrow, so every
//! kind of paragraph those files make is asked again with letters that give. What it changes, and
//! what it does not:
//!
//! - One box in three that is 2 or wider is cut into two boxes side by side, so a word has a gap
//!   inside it; the widths add up as before. One word in ten gains a box of no width beside it.
//! - Each draw has one most widening, of 2, 8 or 40, and one most narrowing, of 1, 5 or 40; the
//!   last is wider than most boxes. Each box takes from nought up to each. One draw in six has no
//!   widening and one in six no narrowing.
//! - The glue, the break points, the tabs, the widths and the settings stay as they were drawn, so
//!   no draw gains a break point.

use super::draws::Drawn;
use super::seeded::Seeded;

/// The most each box of one draw may widen and narrow.
struct Most {
    widen: i64,
    narrow: i64,
}

/// One of three sizes, or nought one time in six.
fn most_of(seeded: &mut Seeded, sizes: [i64; 3]) -> i64 {
    let [small, middle, large] = sizes;
    match seeded.within(1, 6) {
        1 | 2 => small,
        3 | 4 => middle,
        5 => large,
        _ => 0,
    }
}

/// A box `width` wide with its letters' give.
fn lettered(seeded: &mut Seeded, width: i64, most: &Most) -> String {
    let widen = seeded.within(0, most.widen);
    let narrow = seeded.within(0, most.narrow);
    format!("b{width}~{widen}/{narrow}")
}

/// The boxes that stand for one box `width` wide.
fn boxes(seeded: &mut Seeded, width: i64, most: &Most) -> Vec<String> {
    let first = if width >= 2 && seeded.one_in(1, 3) {
        seeded.within(1, width.saturating_sub(1))
    } else {
        width
    };
    let mut made = vec![lettered(seeded, first, most)];
    if first < width {
        made.push(lettered(seeded, width.saturating_sub(first), most));
    }
    if seeded.one_in(1, 10) {
        let empty = lettered(seeded, 0, most);
        let at = if seeded.one_in(1, 2) { 0 } else { made.len() };
        made.insert(at, empty);
    }
    made
}

/// `drawn` with letters that give, as the opening comment describes.
///
/// Used by: `letter_scan.rs`.
pub(crate) fn with_letters(seeded: &mut Seeded, drawn: &Drawn) -> Drawn {
    let most = Most {
        widen: most_of(seeded, [2, 8, 40]),
        narrow: most_of(seeded, [1, 5, 40]),
    };
    let mut pieces = Vec::new();
    for token in drawn.pieces.split(' ') {
        match token.strip_prefix('b').and_then(|width| width.parse().ok()) {
            Some(width) => pieces.extend(boxes(seeded, width, &most)),
            None => pieces.push(token.to_owned()),
        }
    }
    Drawn {
        pieces: pieces.join(" "),
        ..drawn.clone()
    }
}
