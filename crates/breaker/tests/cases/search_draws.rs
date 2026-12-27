//! The seeded draws of small paragraphs for `search_scan.rs` (task T16; X12), written in the text
//! form of `request_text.rs`. Each holds at most ten break points Exact's one try allows, so the
//! checker can list every set. What each kind of draw holds, and what it does not:
//!
//! - **Spread** (`spread`): 3 to 9 words of one box of 5 to 30, at most one of them two boxes
//!   joined by a typed hyphen that is charged 0 to 1,000 and adds 0 to 3. Between words, glue of
//!   natural width 2 to 12, stretch 1 to 9 and shrink 0 to 6 and then a space, a quarter of them
//!   charged 1 to 5,000; or, one time in six, a space and a tab. One to three widths of 45 to
//!   110, a quarter with a standing give, a tab every 10 to 40, and Exact's fields drawn: the
//!   last line judged one time in three, a loosest strain one time in three.
//! - **Coarse** (`coarse`): 3 to 6 words of one box of 1 to 3, half of them followed by a typed
//!   hyphen that adds 1 and another box; at most six break points; glue of natural width 1,
//!   stretch 1 or 2 and shrink 1; one or two widths of 4 to 8. So few sizes are used that two
//!   sets can cost the same.
//! - **Even** (`even`): 4 to 7 words of one box, all of one width from 1 to 3; glue of natural
//!   width 1, one stretch of 1 to 3 and shrink 1 throughout; one width of 4 to 14; the last line
//!   judged and a lone last word charged nothing. The same lines in another order often cost the
//!   same, so these draws hold most of the scan's exact ties.
//!
//! In all three, the first two words are joined by glue, so no draw is a paragraph of one lone
//! word, whose charge for a lone last word is held for the owner. None holds two break points
//! with nothing between them, an added hyphen, a last-resort break, or a box wider than its line.
//! The scan takes its last-resort breaks and overruns from `draws.rs`, `corners`.

use super::draws::Drawn;
use super::seeded::Seeded;

/// The settings as the text writes them, `-` for the starting values.
fn settings_text(settings: &[String]) -> String {
    if settings.is_empty() {
        return "-".to_owned();
    }
    settings.join(" ")
}

/// Exact's fields for a spread draw, each at its starting value two times in three.
fn spread_settings(seeded: &mut Seeded) -> String {
    let mut settings = vec![format!("tab={}", seeded.within(10, 40))];
    if seeded.one_in(1, 3) {
        settings.push(format!("line={}", seeded.within(0, 100)));
    }
    if seeded.one_in(1, 3) {
        settings.push(format!("uneven={}", seeded.within(0, 1_000_000)));
    }
    if seeded.one_in(1, 3) {
        settings.push(format!("lone={}", seeded.within(0, 100_000)));
    }
    if seeded.one_in(1, 3) {
        settings.push("last=judged".to_owned());
    }
    if seeded.one_in(1, 3) {
        let top = seeded.within(2, 12);
        let bottom = seeded.within(1, 4);
        settings.push(format!("loosest={top}/{bottom}"));
    }
    settings_text(&settings)
}

/// One width of a spread draw, a quarter of them with a standing give.
fn spread_width(seeded: &mut Seeded) -> String {
    let width = seeded.within(45, 110);
    if seeded.one_in(1, 4) {
        let natural = seeded.within(0, 4);
        let stretch = seeded.within(0, 20);
        let shrink = seeded.within(0, 3);
        return format!("{width}+{natural}/{stretch}/{shrink}");
    }
    width.to_string()
}

/// What stands between two words of a spread draw. The first gap is always glue and a space.
fn spread_gap(seeded: &mut Seeded, is_first: bool, pieces: &mut Vec<String>) {
    if !is_first && seeded.one_in(1, 6) {
        pieces.push("s".to_owned());
        pieces.push("t".to_owned());
        return;
    }
    let natural = seeded.within(2, 12);
    let stretch = seeded.within(1, 9);
    let shrink = seeded.within(0, 6);
    pieces.push(format!("g{natural}/{stretch}/{shrink}"));
    if seeded.one_in(1, 4) {
        pieces.push(format!("s/{}/0", seeded.within(1, 5_000)));
    } else {
        pieces.push("s".to_owned());
    }
}

/// A spread draw, as the opening comment describes.
pub(crate) fn spread(seeded: &mut Seeded) -> Drawn {
    let mut pieces = Vec::new();
    let words = seeded.within(3, 9);
    // A number past the last word gives the paragraph no typed hyphen.
    let hyphenated = seeded.within(0, words.saturating_mul(2));
    for word in 0..words {
        if word > 0 {
            spread_gap(seeded, word == 1, &mut pieces);
        }
        pieces.push(format!("b{}", seeded.within(5, 30)));
        if word == hyphenated {
            let charge = seeded.within(0, 1_000);
            pieces.push(format!("h/{charge}/{}", seeded.within(0, 3)));
            pieces.push(format!("b{}", seeded.within(5, 30)));
        }
    }
    let widths = (0..seeded.within(1, 3))
        .map(|_| spread_width(seeded))
        .collect::<Vec<String>>();
    Drawn {
        pieces: pieces.join(" "),
        widths: widths.join(","),
        settings: spread_settings(seeded),
    }
}

/// A coarse draw, as the opening comment describes.
pub(crate) fn coarse(seeded: &mut Seeded) -> Drawn {
    let mut pieces = Vec::new();
    let words = seeded.within(3, 6);
    let mut hyphens = 0_i64;
    for word in 0..words {
        if word > 0 {
            pieces.push(format!("g1/{}/1", seeded.within(1, 2)));
            pieces.push("s".to_owned());
        }
        pieces.push(format!("b{}", seeded.within(1, 3)));
        // The spaces and the hyphens together stay at six break points or fewer.
        if words.saturating_add(hyphens) < 7 && seeded.one_in(1, 2) {
            hyphens = hyphens.saturating_add(1);
            pieces.push("h/0/1".to_owned());
            pieces.push(format!("b{}", seeded.within(1, 3)));
        }
    }
    let widths = (0..seeded.within(1, 2))
        .map(|_| seeded.within(4, 8).to_string())
        .collect::<Vec<String>>();
    let mut settings = Vec::new();
    if seeded.one_in(1, 3) {
        settings.push("line=0".to_owned());
        settings.push("lone=0".to_owned());
    }
    if seeded.one_in(1, 3) {
        settings.push("last=judged".to_owned());
    }
    Drawn {
        pieces: pieces.join(" "),
        widths: widths.join(","),
        settings: settings_text(&settings),
    }
}

/// An even draw, as the opening comment describes.
pub(crate) fn even(seeded: &mut Seeded) -> Drawn {
    let word = format!("b{}", seeded.within(1, 3));
    let gap = format!(" g1/{}/1 s ", seeded.within(1, 3));
    let words: Vec<&str> = (0..seeded.within(4, 7)).map(|_| word.as_str()).collect();
    let line_charge = seeded.within(0, 10);
    let uneven = seeded.within(0, 1).saturating_mul(3_000);
    Drawn {
        pieces: words.join(&gap),
        widths: seeded.within(4, 14).to_string(),
        settings: format!("line={line_charge} uneven={uneven} lone=0 last=judged"),
    }
}
