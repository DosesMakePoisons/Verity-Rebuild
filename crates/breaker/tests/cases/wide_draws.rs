//! The seeded draws of paragraphs with words wider than their line, for `search_scan.rs` and
//! `split_scan.rs` (addendum 4; X12), written in the text form of `request_text.rs`. What each
//! kind of draw holds, and what it does not:
//!
//! - **Wide** (`wide`): 2 to 6 words, one in three of them a wide word of 2 to 4 boxes of 4 to 14,
//!   each two joined directly, at a last-resort break or, one time in eight, at a typed hyphen;
//!   the rest one box of 2 to 9. One to three widths of 10 to 24, so a wide word may be too wide
//!   for every line, for some, or for none, and one box may be too wide alone. Half are given an
//!   extra give of 1 to 30.
//! - **Ragged** (`ragged`): the same words, one in six of them wide, with glue that gives nothing
//!   throughout; one width of 15 to 35, half with a standing give that stretches; half are given
//!   an extra give of 1 to 40.
//! - **Strict** (`strict`): 2 to 5 words, two in three of them two boxes of 3 to 8 and 1 to 4
//!   joined at a typed hyphen that adds 1 to 9, one in six of the rest wide as above; glue of
//!   stretch 1 or 2; one or two widths of 9 to 18, three in four with a standing give of stretch 1
//!   or 2; a loosest strain of 1/3 to 3/4 always, so a hyphen may be too wide where a later end
//!   fits and is refused as too loose; half are given an extra give of 1 to 20.
//! - **Opening** (`opening`): 3 to 6 words, two in five of them a long word of 2 to 4 boxes of 3
//!   to 8 joined as a wide word's are; the gaps of a wide draw. Narrow widths of 8 to 14 and wide
//!   ones of 18 to 30, by turns: one to three narrow then a wide; narrow, wide, narrow; wide,
//!   narrow; wide, narrow, wide; or, one time in ten, one alone. So a long word is mostly too
//!   wide for some lines only. One in three widths has a standing give. Nine in ten are given an
//!   extra give of 1 to 6.
//! - **Strict opening** (`strict_opening`): the same words and widths, each width with a
//!   standing give of stretch 1 to 4; a loosest strain of 1/3 to 1 always; an extra give as
//!   above, so the first try, or the first two, may have no way.
//!
//! Between two words of a wide draw stands glue and a space, a quarter of that glue giving
//! nothing; or glue, a space and a tab; or a space and a tab; or glue and a tab with no break
//! between them. A break may be charged up to 500 and may add up to 3. The first gap is always
//! glue and a space, so no draw is one line with no glue in it, whose charge for a lone last word
//! is held for the owner. A loosest strain is drawn from 1/3 to 6 one time in three. No draw holds
//! an added hyphen, two break points side by side, glue at the paragraph's start or end, or more
//! than 16 break points of the try.

use super::draws::Drawn;
use super::seeded::Seeded;

/// Exact's fields for a draw, but for an extra give.
fn plain_settings(seeded: &mut Seeded) -> Vec<String> {
    let mut settings = vec![format!("tab={}", seeded.within(5, 14))];
    if seeded.one_in(1, 3) {
        settings.push(format!("line={}", seeded.within(0, 100)));
    }
    if seeded.one_in(1, 3) {
        settings.push(format!("uneven={}", seeded.within(0, 100_000)));
    }
    if seeded.one_in(1, 3) {
        settings.push("last=judged".to_owned());
    }
    if seeded.one_in(1, 3) {
        let top = seeded.within(1, 6);
        settings.push(format!("loosest={top}/{}", seeded.within(1, 3)));
    }
    settings
}

/// Exact's fields for a draw, with an extra give of up to `most_extra` in half of them.
fn settings(seeded: &mut Seeded, most_extra: i64) -> String {
    let mut settings = plain_settings(seeded);
    if seeded.one_in(1, 2) {
        settings.push(format!("extra={}", seeded.within(1, most_extra)));
    }
    settings.join(" ")
}

/// A break point written with `letter`, a quarter of them charged and a quarter adding width.
fn break_text(seeded: &mut Seeded, letter: char, most_added: i64) -> String {
    let charge = if seeded.one_in(1, 4) {
        seeded.within(1, 500)
    } else {
        0
    };
    let adds = if seeded.one_in(1, 4) {
        seeded.within(1, most_added)
    } else {
        0
    };
    format!("{letter}/{charge}/{adds}")
}

/// One word, wide `chance` times in `out_of`.
fn word(seeded: &mut Seeded, (chance, out_of): (i64, i64), pieces: &mut Vec<String>) {
    if !seeded.one_in(chance, out_of) {
        pieces.push(format!("b{}", seeded.within(2, 9)));
        return;
    }
    joined_boxes(seeded, (4, 14), pieces);
}

/// Two to four boxes, each from `low` to `high` wide, joined as the opening comment says a wide
/// word's are.
fn joined_boxes(seeded: &mut Seeded, (low, high): (i64, i64), pieces: &mut Vec<String>) {
    pieces.push(format!("b{}", seeded.within(low, high)));
    for _ in 1..seeded.within(2, 4) {
        match seeded.within(1, 8) {
            1 => pieces.push(break_text(seeded, 'h', 3)),
            2..=6 => pieces.push(break_text(seeded, 'r', 2)),
            _ => {}
        }
        pieces.push(format!("b{}", seeded.within(low, high)));
    }
}

/// What stands between two words of a wide draw.
fn wide_gap(seeded: &mut Seeded, is_first: bool, pieces: &mut Vec<String>) {
    let way = if is_first { 0 } else { seeded.within(0, 9) };
    let natural = seeded.within(1, 4);
    let glue = if seeded.one_in(1, 4) {
        format!("g{natural}/0/0")
    } else {
        format!("g{natural}/{}/{}", seeded.within(0, 4), seeded.within(0, 3))
    };
    let space = break_text(seeded, 's', 1);
    let gap = match way {
        1 | 2 => vec![glue, space, "t".to_owned()],
        3 => vec![space, "t".to_owned()],
        4 => vec![glue, "t".to_owned()],
        _ => vec![glue, space],
    };
    pieces.extend(gap);
}

/// A wide draw, as the opening comment describes.
pub(crate) fn wide(seeded: &mut Seeded) -> Drawn {
    let mut pieces = Vec::new();
    for index in 0..seeded.within(2, 6) {
        if index > 0 {
            wide_gap(seeded, index == 1, &mut pieces);
        }
        word(seeded, (1, 3), &mut pieces);
    }
    let widths = (0..seeded.within(1, 3)).map(|_| {
        let width = seeded.within(10, 24);
        if seeded.one_in(1, 3) {
            let (natural, stretch) = (seeded.within(0, 3), seeded.within(0, 6));
            return format!("{width}+{natural}/{stretch}/{}", seeded.within(0, 3));
        }
        width.to_string()
    });
    let widths = widths.collect::<Vec<String>>().join(",");
    Drawn {
        pieces: pieces.join(" "),
        widths,
        settings: settings(seeded, 30),
    }
}

/// A ragged draw, as the opening comment describes.
pub(crate) fn ragged(seeded: &mut Seeded) -> Drawn {
    let gap = format!("g{}/0/0", seeded.within(1, 3));
    let mut pieces = Vec::new();
    for index in 0..seeded.within(3, 9) {
        if index > 0 {
            pieces.extend([gap.clone(), "s".to_owned()]);
        }
        word(seeded, (1, 6), &mut pieces);
    }
    let width = seeded.within(15, 35);
    let widths = if seeded.one_in(1, 2) {
        format!("{width}+0/{}/0", seeded.within(1, 10))
    } else {
        width.to_string()
    };
    Drawn {
        pieces: pieces.join(" "),
        widths,
        settings: settings(seeded, 40),
    }
}

/// A strict draw, as the opening comment describes.
pub(crate) fn strict(seeded: &mut Seeded) -> Drawn {
    let mut pieces = Vec::new();
    for index in 0..seeded.within(2, 5) {
        if index > 0 {
            let (stretch, shrink) = (seeded.within(1, 2), seeded.within(0, 1));
            pieces.push(format!("g{}/{stretch}/{shrink}", seeded.within(1, 3)));
            pieces.push("s".to_owned());
        }
        if seeded.one_in(2, 3) {
            pieces.push(format!("b{}", seeded.within(3, 8)));
            pieces.push(format!("h/0/{}", seeded.within(1, 9)));
            pieces.push(format!("b{}", seeded.within(1, 4)));
        } else {
            word(seeded, (1, 6), &mut pieces);
        }
    }
    let widths = (0..seeded.within(1, 2)).map(|_| {
        let width = seeded.within(9, 18);
        if seeded.one_in(3, 4) {
            return format!("{width}+0/{}/0", seeded.within(1, 2));
        }
        width.to_string()
    });
    let widths = widths.collect::<Vec<String>>().join(",");
    let mut settings = match seeded.within(1, 4) {
        1 => "loosest=1/3",
        2 => "loosest=1/2",
        3 => "loosest=2/3",
        _ => "loosest=3/4",
    }
    .to_owned();
    if seeded.one_in(1, 2) {
        settings = format!("{settings} extra={}", seeded.within(1, 20));
    }
    Drawn {
        pieces: pieces.join(" "),
        widths,
        settings,
    }
}

/// The widths of an opening draw, each narrow or wide by turns, with a standing give in
/// `chance` of `out_of`.
fn opening_widths(seeded: &mut Seeded, (chance, out_of): (i64, i64)) -> String {
    const NARROW: (i64, i64) = (8, 14);
    const WIDE: (i64, i64) = (18, 30);
    let turns = match seeded.within(1, 10) {
        1 | 2 => vec![NARROW, WIDE],
        3 => vec![NARROW, NARROW, WIDE],
        4 => vec![NARROW, NARROW, NARROW, WIDE],
        5 | 6 => vec![NARROW, WIDE, NARROW],
        7 => vec![WIDE, NARROW],
        8 | 9 => vec![WIDE, NARROW, WIDE],
        _ => vec![WIDE],
    };
    let widths = turns.into_iter().map(|(low, high)| {
        let width = seeded.within(low, high);
        if seeded.one_in(chance, out_of) {
            let (natural, stretch) = (seeded.within(0, 1), seeded.within(1, 4));
            return format!("{width}+{natural}/{stretch}/{}", seeded.within(0, 2));
        }
        width.to_string()
    });
    widths.collect::<Vec<String>>().join(",")
}

/// The pieces of an opening draw.
fn opening_pieces(seeded: &mut Seeded) -> String {
    let mut pieces = Vec::new();
    for index in 0..seeded.within(3, 6) {
        if index > 0 {
            wide_gap(seeded, index == 1, &mut pieces);
        }
        if seeded.one_in(2, 5) {
            joined_boxes(seeded, (3, 8), &mut pieces);
        } else {
            pieces.push(format!("b{}", seeded.within(2, 9)));
        }
    }
    pieces.join(" ")
}

/// An extra give for an opening draw, to follow the settings before it.
fn opening_extra(seeded: &mut Seeded) -> String {
    if seeded.one_in(9, 10) {
        return format!(" extra={}", seeded.within(1, 6));
    }
    String::new()
}

/// An opening draw, as the opening comment describes.
pub(crate) fn opening(seeded: &mut Seeded) -> Drawn {
    Drawn {
        pieces: opening_pieces(seeded),
        widths: opening_widths(seeded, (1, 3)),
        settings: plain_settings(seeded).join(" ") + &opening_extra(seeded),
    }
}

/// A strict opening draw, as the opening comment describes.
pub(crate) fn strict_opening(seeded: &mut Seeded) -> Drawn {
    let loosest = match seeded.within(1, 4) {
        1 => "loosest=1/3",
        2 => "loosest=1/2",
        3 => "loosest=3/4",
        _ => "loosest=1/1",
    };
    Drawn {
        pieces: opening_pieces(seeded),
        widths: opening_widths(seeded, (1, 1)),
        settings: format!(
            "tab={} {loosest}{}",
            seeded.within(5, 14),
            opening_extra(seeded)
        ),
    }
}
