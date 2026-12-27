//! The text form the case tables write a request in, and its reading into the plain parts of the
//! breaker's request and of Exact's fields (the task list, section 4.1). It uses only the plain
//! data types of `piece` and `exact`, which the plan makes public, and Numbers, so it sees
//! nothing of how a build works. A request is read afresh for each use, so no part of the
//! breaker need be copied.
//!
//! **Pieces**, separated by spaces, in order, or `none` for an empty paragraph:
//!
//! - `b30`, a box 30 wide; `b30~1/2`, one whose letters may widen 1 and narrow 2.
//! - `g12/6/4`, glue of natural width 12 that may stretch 6 and shrink 4; `g12/6/4/1/0/0` adds a
//!   stretch of each infinite order, fil, fill and filll, in turn.
//! - `s`, `h`, `x` and `r`, break points: a space, a typed hyphen, an added hyphen and a
//!   last-resort break, with no charge and adding nothing; `h/5/2` carries a charge of 5 and
//!   adds 2 if taken.
//! - `t`, a tab.
//!
//! **Widths**, separated by commas: `134`, or `100+0/3/0` for a width whose standing give is
//! written as glue is; `none` for an empty list. The last width repeats.
//!
//! **Settings**, `-` for the starting values, or `key=value` pairs separated by spaces: `step=a/b`
//! (one unit), `tab=` (48 points, 2,438,400 units, ruling A5), `work=` (2,000,000, ruling A3);
//! and Exact's fields at their ruled starting values (A3): `loosest=a/b` or `loosest=none`
//! (none), `line=` (10), `uneven=` (3,000), `lone=` (2,500), `last=free` or `last=judged`
//! (free); and `extra=` (0, reading 31). The way of searching is always first fit (reading 1 of the order).

use verity_breaker::exact::{ExactFields, LastLine};
use verity_breaker::piece::{
    AfterWidths, BreakKind, BreakPoint, Charge, Glue, LetterGive, Piece, RequestParts, Stretch,
    WayOfSearching, Width,
};
use verity_numbers::length::Length;
use verity_numbers::ratio::Ratio;

/// The tab interval when a row names none: 48 points of 50,800 units (ruling A5).
const TAB_EVERY: i64 = 2_438_400;

/// The work limit when a row names none: its ceiling (ruling A3).
const WORK_LIMIT: u64 = 2_000_000;

/// A request as a table writes it: its pieces, its widths and its settings.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Written<'a> {
    pub(crate) pieces: &'a str,
    pub(crate) widths: &'a str,
    pub(crate) settings: &'a str,
}

/// The settings a row writes, read into plain numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Settings {
    pub(crate) step: (i64, i64),
    pub(crate) tab_every: i64,
    pub(crate) work_limit: u64,
    pub(crate) loosest: Option<(i64, i64)>,
    pub(crate) line_charge: i64,
    pub(crate) uneven_neighbours: i64,
    pub(crate) lone_last_word: i64,
    pub(crate) last_line_judged: bool,
    pub(crate) extra_give: i64,
}

/// The starting values: one unit, the ruled tab interval and work limit, and Exact's ruled
/// starting fields (A3), with no extra give, so Exact makes one try (reading 31).
const STARTING: Settings = Settings {
    step: (1, 1),
    tab_every: TAB_EVERY,
    work_limit: WORK_LIMIT,
    loosest: None,
    line_charge: 10,
    uneven_neighbours: 3_000,
    lone_last_word: 2_500,
    last_line_judged: false,
    extra_give: 0,
};

/// The whole number written as `text`.
fn whole(text: &str) -> Result<i64, String> {
    text.parse()
        .map_err(|_| format!("`{text}` is not a whole number"))
}

/// The whole numbers written as `text`, separated by `/`.
fn wholes(text: &str) -> Result<Vec<i64>, String> {
    text.split('/').map(whole).collect()
}

/// A length of `count` units, made as a caller would make it.
pub(crate) fn length_of(count: i64) -> Result<Length, String> {
    Length::new(count).map_err(|refusal| format!("{count} is no length: {}", refusal.name()))
}

/// The ratio `top`/`bottom`, made as a caller would make it.
pub(crate) fn ratio_of((top, bottom): (i64, i64)) -> Result<Ratio, String> {
    Ratio::new(top, bottom).map_err(|refusal| format!("{top}/{bottom}: {}", refusal.name()))
}

/// The two numbers of a ratio written `a/b`.
fn pair(text: &str) -> Result<(i64, i64), String> {
    match wholes(text)?.as_slice() {
        [top, bottom] => Ok((*top, *bottom)),
        _ => Err(format!("`{text}` is not a ratio")),
    }
}

/// Glue written as `n/s/k` or `n/s/k/fil/fill/filll`.
fn glue(text: &str) -> Result<Glue, String> {
    let numbers = wholes(text)?;
    let (natural, orders, shrink) = match numbers.as_slice() {
        [natural, finite, shrink] => (*natural, [*finite, 0, 0, 0], *shrink),
        [natural, finite, shrink, fil, fill, filll] => {
            (*natural, [*finite, *fil, *fill, *filll], *shrink)
        }
        _ => return Err(format!("`{text}` is not glue")),
    };
    let [finite, fil, fill, filll] = orders;
    Ok(Glue {
        natural: length_of(natural)?,
        stretch: Stretch {
            finite: length_of(finite)?,
            fil: length_of(fil)?,
            fill: length_of(fill)?,
            filll: length_of(filll)?,
        },
        shrink: length_of(shrink)?,
    })
}

/// A box written as `30` or `30~widen/narrow`.
fn box_of(text: &str) -> Result<Piece, String> {
    let (width, letters) = match text.split_once('~') {
        Some((width, letters)) => (width, pair(letters)?),
        None => (text, (0, 0)),
    };
    Ok(Piece::Box {
        width: length_of(whole(width)?)?,
        letters: LetterGive {
            widen: length_of(letters.0)?,
            narrow: length_of(letters.1)?,
        },
    })
}

/// A break point of `kind`, followed by nothing or by `/charge/adds`.
fn break_point(kind: BreakKind, rest: &str) -> Result<Piece, String> {
    let (charge, adds) = match rest.strip_prefix('/') {
        Some(numbers) => pair(numbers)?,
        None if rest.is_empty() => (0, 0),
        None => return Err(format!("`{rest}` follows a break point")),
    };
    Ok(Piece::BreakPoint(BreakPoint {
        kind,
        charge: Charge(charge),
        adds: length_of(adds)?,
    }))
}

/// One piece, written as the opening comment says.
fn piece(token: &str) -> Result<Piece, String> {
    if token == "t" {
        return Ok(Piece::Tab);
    }
    if let Some(rest) = token.strip_prefix('b') {
        return box_of(rest);
    }
    if let Some(rest) = token.strip_prefix('g') {
        return glue(rest).map(Piece::Glue);
    }
    let kinds = [
        ('s', BreakKind::Space),
        ('h', BreakKind::TypedHyphen),
        ('x', BreakKind::AddedHyphen),
        ('r', BreakKind::LastResort),
    ];
    for (letter, kind) in kinds {
        if let Some(rest) = token.strip_prefix(letter) {
            return break_point(kind, rest);
        }
    }
    Err(format!("`{token}` is not a piece"))
}

/// The pieces written as `text`.
pub(crate) fn pieces_of(text: &str) -> Result<Vec<Piece>, String> {
    if text == "none" {
        return Ok(Vec::new());
    }
    text.split_whitespace().map(piece).collect()
}

/// One width, written as `100` or `100+n/s/k`.
fn width(text: &str) -> Result<Width, String> {
    let (width, standing) = match text.split_once('+') {
        Some((width, standing)) => (width, glue(standing)?),
        None => (text, glue("0/0/0")?),
    };
    Ok(Width {
        width: length_of(whole(width)?)?,
        standing_give: standing,
    })
}

/// The widths written as `text`.
fn widths_of(text: &str) -> Result<Vec<Width>, String> {
    if text == "none" {
        return Ok(Vec::new());
    }
    text.split(',').map(width).collect()
}

/// Sets the one setting `key` to `value`.
fn set(settings: &mut Settings, key: &str, value: &str) -> Result<(), String> {
    match key {
        "step" => settings.step = pair(value)?,
        "tab" => settings.tab_every = whole(value)?,
        "work" => {
            settings.work_limit = value
                .parse()
                .map_err(|_| format!("`{value}` is no work limit"))?;
        }
        "loosest" if value == "none" => settings.loosest = None,
        "loosest" => settings.loosest = Some(pair(value)?),
        "line" => settings.line_charge = whole(value)?,
        "uneven" => settings.uneven_neighbours = whole(value)?,
        "lone" => settings.lone_last_word = whole(value)?,
        "extra" => settings.extra_give = whole(value)?,
        "last" if value == "judged" => settings.last_line_judged = true,
        "last" if value == "free" => settings.last_line_judged = false,
        _ => return Err(format!("`{key}={value}` is not a setting")),
    }
    Ok(())
}

/// The settings written as `text`.
pub(crate) fn settings_of(text: &str) -> Result<Settings, String> {
    let mut settings = STARTING;
    if text == "-" {
        return Ok(settings);
    }
    for pair in text.split_whitespace() {
        let Some((key, value)) = pair.split_once('=') else {
            return Err(format!("`{pair}` is not a setting"));
        };
        set(&mut settings, key, value)?;
    }
    Ok(settings)
}

/// The request's parts, made afresh from what the table writes. Its way of searching is first
/// fit and its last width repeats.
pub(crate) fn parts(written: &Written<'_>) -> Result<RequestParts, String> {
    let settings = settings_of(written.settings)?;
    Ok(RequestParts {
        step: ratio_of(settings.step)?,
        pieces: pieces_of(written.pieces)?,
        widths: widths_of(written.widths)?,
        after: AfterWidths::LastRepeats,
        tab_every: length_of(settings.tab_every)?,
        way_of_searching: WayOfSearching::FirstFit,
        work_limit: settings.work_limit,
    })
}

/// Exact's fields, made afresh from what the table writes.
pub(crate) fn fields(written: &Written<'_>) -> Result<ExactFields, String> {
    let settings = settings_of(written.settings)?;
    let loosest = match settings.loosest {
        Some(strain) => Some(ratio_of(strain)?),
        None => None,
    };
    let last_line = if settings.last_line_judged {
        LastLine::Judged
    } else {
        LastLine::Free
    };
    Ok(ExactFields {
        loosest,
        line_charge: settings.line_charge,
        uneven_neighbours: settings.uneven_neighbours,
        lone_last_word: settings.lone_last_word,
        last_line,
        extra_give: length_of(settings.extra_give)?,
    })
}
