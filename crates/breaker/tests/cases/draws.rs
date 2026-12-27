//! The seeded draws of small requests for `first_fit_scan.rs` and `answer_writer.rs` (X12),
//! written in the text form of `request_text.rs`. What each kind of draw holds, and what it
//! does not:
//!
//! - **Plain words** (`plain_words`): 3 to 14 words of one box, or of two boxes joined by a
//!   typed hyphen that adds 0 to 3; between words, glue of natural width 2 to 12, stretch 0 to
//!   8 and shrink 0 to 6 (so some glue has no give at all), then a space break point, a quarter
//!   of them charged 0 to 5,000. One to three widths of 70 to 160, a quarter with a standing
//!   give. No word is wider than its narrowest line, so these draws hold **no overrun, no
//!   last-resort break and no tab**. Exact's fields are drawn across their ruled ranges, a third
//!   of the last lines judged and a quarter with a loosest strain allowed.
//! - **Corners** (`corners`): 2 to 10 words of one to four boxes of 1 to 60, the boxes of a word
//!   joined directly or at a last-resort break point charged 0 to 1,000,000; between words,
//!   glue and a space, or a space and a tab. One or two widths of 20 to 80 with no standing
//!   give, and a tab every 10 to 40. These draws hold **overruns, last-resort breaks and tabs**,
//!   and lines whose cost the brief leaves open (an overrun with no give).
//!
//! Neither kind holds an added hyphen, glue at a line's very start or end, a fil stretch, a
//! letter give, a step other than one unit, or a list of widths that ends the room.

use super::request_text::Written;
use super::seeded::Seeded;

/// A drawn request in the text form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Drawn {
    pub(crate) pieces: String,
    pub(crate) widths: String,
    pub(crate) settings: String,
}

impl Drawn {
    /// The request as the text reader takes it.
    pub(crate) fn written(&self) -> Written<'_> {
        Written {
            pieces: &self.pieces,
            widths: &self.widths,
            settings: &self.settings,
        }
    }
}

/// Exact's fields drawn across their ruled ranges (A3), each at its starting value two times in
/// three.
fn drawn_settings(seeded: &mut Seeded) -> Vec<String> {
    let mut settings = Vec::new();
    if seeded.one_in(1, 3) {
        settings.push(format!("line={}", seeded.within(0, 1_000)));
    }
    if seeded.one_in(1, 3) {
        settings.push(format!("uneven={}", seeded.within(0, 1_000_000)));
    }
    if seeded.one_in(1, 3) {
        settings.push(format!("lone={}", seeded.within(0, 10_000_000)));
    }
    if seeded.one_in(1, 3) {
        settings.push("last=judged".to_owned());
    }
    if seeded.one_in(1, 4) {
        let top = seeded.within(1, 8);
        let bottom = seeded.within(1, 4);
        settings.push(format!("loosest={top}/{bottom}"));
    }
    settings
}

/// The settings as the text writes them, `-` for the starting values.
fn settings_text(settings: &[String]) -> String {
    if settings.is_empty() {
        return "-".to_owned();
    }
    settings.join(" ")
}

/// One plain word: a box, or two boxes joined by a typed hyphen.
fn plain_word(seeded: &mut Seeded, pieces: &mut Vec<String>) {
    pieces.push(format!("b{}", seeded.within(1, 30)));
    if seeded.one_in(1, 6) {
        let charge = seeded.within(0, 1_000);
        let adds = seeded.within(0, 3);
        pieces.push(format!("h/{charge}/{adds}"));
        pieces.push(format!("b{}", seeded.within(1, 30)));
    }
}

/// One width of a plain request, a quarter of them with a standing give.
fn plain_width(seeded: &mut Seeded) -> String {
    let width = seeded.within(70, 160);
    if seeded.one_in(1, 4) {
        let natural = seeded.within(0, 4);
        let stretch = seeded.within(0, 10);
        let shrink = seeded.within(0, 3);
        return format!("{width}+{natural}/{stretch}/{shrink}");
    }
    width.to_string()
}

/// A request of plain words, as the opening comment describes.
pub(crate) fn plain_words(seeded: &mut Seeded) -> Drawn {
    let mut pieces = Vec::new();
    let words = seeded.within(3, 14);
    plain_word(seeded, &mut pieces);
    for _ in 1..words {
        let natural = seeded.within(2, 12);
        let stretch = seeded.within(0, 8);
        let shrink = seeded.within(0, 6);
        pieces.push(format!("g{natural}/{stretch}/{shrink}"));
        if seeded.one_in(1, 4) {
            pieces.push(format!("s/{}/0", seeded.within(0, 5_000)));
        } else {
            pieces.push("s".to_owned());
        }
        plain_word(seeded, &mut pieces);
    }
    let widths = (0..seeded.within(1, 3))
        .map(|_| plain_width(seeded))
        .collect::<Vec<String>>();
    Drawn {
        pieces: pieces.join(" "),
        widths: widths.join(","),
        settings: settings_text(&drawn_settings(seeded)),
    }
}

/// One corner word: one to four boxes, joined directly or at a last-resort break point.
fn corner_word(seeded: &mut Seeded, pieces: &mut Vec<String>) {
    pieces.push(format!("b{}", seeded.within(1, 60)));
    for _ in 1..seeded.within(1, 4) {
        if seeded.one_in(1, 2) {
            pieces.push(format!("r/{}/0", seeded.within(0, 1_000_000)));
        }
        pieces.push(format!("b{}", seeded.within(1, 60)));
    }
}

/// A request of corner words, as the opening comment describes.
pub(crate) fn corners(seeded: &mut Seeded) -> Drawn {
    let mut pieces = Vec::new();
    let words = seeded.within(2, 10);
    corner_word(seeded, &mut pieces);
    for _ in 1..words {
        if seeded.one_in(1, 5) {
            pieces.push("s".to_owned());
            pieces.push("t".to_owned());
        } else {
            let natural = seeded.within(1, 8);
            let stretch = seeded.within(0, 6);
            let shrink = seeded.within(0, 4);
            pieces.push(format!("g{natural}/{stretch}/{shrink}"));
            pieces.push("s".to_owned());
        }
        corner_word(seeded, &mut pieces);
    }
    let widths = (0..seeded.within(1, 2))
        .map(|_| seeded.within(20, 80).to_string())
        .collect::<Vec<String>>();
    let mut settings = vec![format!("tab={}", seeded.within(10, 40))];
    settings.extend(drawn_settings(seeded));
    Drawn {
        pieces: pieces.join(" "),
        widths: widths.join(","),
        settings: settings_text(&settings),
    }
}
