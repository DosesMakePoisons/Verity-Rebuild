//! Task T12: the case writer's own first fit, which gives the breaks for any small request. It
//! reads the plain parts of a request and Numbers' `Length::count` alone, and calls nothing of
//! the breaker, so a misreading in a build cannot reach it. It was written from the brief's rule
//! and the readings of the order and its addenda, never from a build, and the task list's
//! section 4.4 was not read.
//!
//! **The rule** (the brief, section 6, "How a fallback finishes"; decisions 9 and 30): "on each
//! line, the last supplied break point at which the line fits with nothing shrunk; a line always
//! takes at least one piece." Spelled out:
//!
//! 1. A line starts after its start (the paragraph's beginning for line one) and may end at a
//!    later break point of a kind the scheme's first try allows, or at the paragraph's end
//!    (reading 19). Exact's one try allows a space and a typed hyphen (ruling A1). A last-resort
//!    point the try does not allow is used only by step 5; any other kind it does not allow is
//!    never taken.
//! 2. A line's natural width is its boxes, its tab advances and its glue that takes room, the
//!    standing give's natural width, and the width the break adds if taken there. The glue that
//!    takes no room (reading 12) is every glue piece in the unbroken run of glue and break points
//!    just before the break, and every glue piece after a taken break up to the next box or tab.
//!    The paragraph's end is a taken break, so glue just before it takes no room; glue at the
//!    paragraph's beginning takes room, since no break stands before it (addendum 3, points 2
//!    and 3).
//! 3. A tab moves on to the first stop strictly after where it starts, stops every `tab_every`
//!    from the line's start (ruling A5); an interval of nought takes no room (reading 5). The
//!    standing give stands after the line's last piece, so its natural width moves no tab's
//!    start (reading 28).
//! 4. The line fits when its natural width is at most its width and it is inside the scheme's
//!    declared ranges: a line whose shortfall, or whose give, is past the declared size of a
//!    shortfall or a give is ruled out alone (reading 11; the brief, section 4: the limit "is on
//!    the shortfall and the give themselves"). The give tested is the one the shortfall selects
//!    (reading 27). A line that fits has a shortfall of nought or above, so that give is the
//!    finite stretch of its glue that takes room after its last tab and of the standing give,
//!    with, where that is above nought, the widening of each box after that tab that another box
//!    follows on the line (addendum 5, readings 39, 40 and 43); and at a shortfall of nought
//!    there is none to test. A try that adds give is not reckoned;
//!    no case uses one.
//! 5. The line ends at the last allowed end that fits. If none fits, the word is too wide: the
//!    line ends at the last last-resort point that fits, and the finding `last_resort_break` is
//!    reported (the brief, section 6; the task list, section 4.4, step 4, as reading 34 repeats
//!    it). If none of those fits either, the line takes the first end it can, last-resort points included, and
//!    is an overrun when its natural width passes its width, the excess being that difference.
//!    Such a line that ends at a last-resort point is given both findings, in that order; the
//!    brief does not settle this, so no named case leans on it.
//! 6. Each line's width is the next in the list; the last repeats.
//!
//! **Why it can stop early.** Boxes, glue and tab advances are never below nought, so the natural
//! width up to the last box or tab is a lower bound on every later end, whatever that end adds.
//! Once it passes the width and an end has been met, no later end can fit (the brief's decision
//! 56 allows a stop only on such a proved bound). The case of the box 9, the hyphen of 2 and the
//! box 1 is why it does not stop at the first end that fails.

use verity_breaker::piece::{BreakKind, Piece, RequestParts, Width};
use verity_numbers::length::Length;

/// 2^37, the largest size of a shortfall or a give Exact takes (its declaration; the brief,
/// section 4).
pub(crate) const EXACT_MOST: i128 = 137_438_953_472;

/// Exact's one try, as ruling A1 states it: a space and a typed hyphen.
pub(crate) const EXACT_ALLOWS: [BreakKind; 2] = [BreakKind::Space, BreakKind::TypedHyphen];

/// Where a line ends: at a break point, by its index in the pieces, or at the paragraph's end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EndOfLine {
    Break(usize),
    ParagraphEnd,
}

/// A finding as a case compares it: its fixed name's meaning, and an overrun's excess in steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FindingSeen {
    LastResortBreak,
    Overrun(i64),
}

/// One line as the reckoning finds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Reckoned {
    pub(crate) first: usize,
    pub(crate) end: EndOfLine,
    pub(crate) findings: Vec<FindingSeen>,
}

/// The scheme's first try as the reckoning reads it: the kinds of break point it allows, and the
/// declared largest size of a shortfall or a give, in the request's steps.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FirstTry<'a> {
    pub(crate) allows: &'a [BreakKind],
    pub(crate) most: i128,
}

/// Exact's first try and declared size.
pub(crate) const EXACT_TRY: FirstTry<'static> = FirstTry {
    allows: &EXACT_ALLOWS,
    most: EXACT_MOST,
};

/// What a line holds so far, as the reckoning meets each piece from its start.
#[derive(Debug, Default)]
struct LineSoFar {
    /// Boxes, tabs and the glue between them, up to the last box or tab.
    content: i128,
    /// Glue since the last box or tab, which takes no room if a break follows it.
    pending: i128,
    /// The finite stretch of the glue in `content` after the last tab.
    stretch: i128,
    /// The finite stretch of the glue in `pending`.
    pending_stretch: i128,
    /// The widening of each box since the last tab that another box follows.
    letters: i128,
    /// The widening of the last box, which counts only once another box follows.
    pending_letters: i128,
    /// Whether glue now takes room: from the paragraph's beginning, and after a taken break once
    /// a box or a tab has been met.
    started: bool,
}

/// How an end counts for the rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EndUse {
    /// Allowed by the try, or the paragraph's end.
    Allowed,
    /// A last-resort point the try does not allow, for a word too wide.
    LastResort,
    /// Never taken.
    Never,
}

/// The ends met so far, and the choice between them.
#[derive(Debug, Default)]
struct Ends {
    /// The last allowed end that fits.
    fitting: Option<EndOfLine>,
    /// The last last-resort point that fits.
    last_resort: Option<usize>,
    /// The first end met, with its natural width and whether it is a last-resort point.
    first: Option<(EndOfLine, i128, bool)>,
}

/// What every end of one line is measured against.
#[derive(Debug, Clone, Copy)]
struct LineRoom<'a> {
    room: i128,
    standing: i128,
    standing_stretch: i128,
    first_try: FirstTry<'a>,
}

/// The message for a sum the reckoning could not form.
fn too_wide() -> String {
    "the reckoning's own sum passed 128 bits".to_owned()
}

/// `a` plus `b`, or the message that it could not be formed.
fn plus(a: i128, b: i128) -> Result<i128, String> {
    a.checked_add(b).ok_or_else(too_wide)
}

/// The size of a length, as a whole number of steps.
fn count(length: Length) -> i128 {
    i128::from(length.count())
}

/// A number for each kind of break point, so that kinds are compared without leaning on what a
/// build derives.
pub(crate) fn kind_number(kind: BreakKind) -> u8 {
    match kind {
        BreakKind::Space => 0,
        BreakKind::TypedHyphen => 1,
        BreakKind::AddedHyphen => 2,
        BreakKind::LastResort => 3,
    }
}

impl LineSoFar {
    /// Adds a box `width` wide whose letters may widen `widen`: the glue before it now takes room,
    /// and the box before it now has a gap after it.
    fn add_box(&mut self, width: i128, widen: i128) -> Result<(), String> {
        self.letters = plus(self.letters, self.pending_letters)?;
        self.pending_letters = widen;
        self.content = plus(plus(self.content, self.pending)?, width)?;
        self.stretch = plus(self.stretch, self.pending_stretch)?;
        self.pending = 0;
        self.pending_stretch = 0;
        self.started = true;
        Ok(())
    }

    /// Adds glue; glue after a taken break, before the next box or tab, takes no room.
    fn add_glue(&mut self, natural: i128, stretch: i128) -> Result<(), String> {
        if self.started {
            self.pending = plus(self.pending, natural)?;
            self.pending_stretch = plus(self.pending_stretch, stretch)?;
        }
        Ok(())
    }

    /// Adds a tab: it moves on to the first stop strictly after where it starts, and the glue
    /// before it neither stretches nor shrinks (ruling A5).
    fn add_tab(&mut self, every: i128) -> Result<(), String> {
        let at = plus(self.content, self.pending)?;
        self.content = if every == 0 {
            at
        } else {
            let stops = at.checked_div(every).ok_or_else(too_wide)?;
            plus(stops, 1)?.checked_mul(every).ok_or_else(too_wide)?
        };
        self.pending = 0;
        self.stretch = 0;
        self.pending_stretch = 0;
        self.letters = 0;
        self.pending_letters = 0;
        self.started = true;
        Ok(())
    }
}

impl Ends {
    /// Offers an end of use `end_use`, whose natural width is `natural`, which fits or not.
    fn offer(&mut self, end: EndOfLine, end_use: EndUse, (natural, fits): (i128, bool)) {
        let allowed = match end_use {
            EndUse::Allowed => true,
            EndUse::LastResort => false,
            EndUse::Never => return,
        };
        if self.first.is_none() {
            self.first = Some((end, natural, !allowed));
        }
        if allowed {
            self.fitting = fits.then_some(end).or(self.fitting);
            return;
        }
        if let (true, EndOfLine::Break(at)) = (fits, end) {
            self.last_resort = Some(at);
        }
    }

    /// The line the rule chooses, from `first`, for a width of `room` (step 5).
    fn choose(&self, first: usize, room: i128) -> Result<Reckoned, String> {
        if let Some(end) = self.fitting {
            let findings = Vec::new();
            return Ok(Reckoned {
                first,
                end,
                findings,
            });
        }
        if let Some(at) = self.last_resort {
            let findings = vec![FindingSeen::LastResortBreak];
            let end = EndOfLine::Break(at);
            return Ok(Reckoned {
                first,
                end,
                findings,
            });
        }
        let (end, natural, last_resort) = self.first.ok_or("a line with no end")?;
        let mut findings = Vec::new();
        if last_resort {
            findings.push(FindingSeen::LastResortBreak);
        }
        if natural > room {
            let excess = natural.checked_sub(room).ok_or_else(too_wide)?;
            let excess = i64::try_from(excess).map_err(|_| too_wide())?;
            findings.push(FindingSeen::Overrun(excess));
        }
        Ok(Reckoned {
            first,
            end,
            findings,
        })
    }
}

impl LineRoom<'_> {
    /// How an end of `kind` (`None` for the paragraph's end) counts under the try (reading 19).
    fn use_of(self, kind: Option<&BreakKind>) -> EndUse {
        let Some(kind) = kind else {
            return EndUse::Allowed;
        };
        let number = kind_number(*kind);
        let allows = self.first_try.allows;
        if allows.iter().any(|allowed| kind_number(*allowed) == number) {
            return EndUse::Allowed;
        }
        if matches!(kind, BreakKind::LastResort) {
            return EndUse::LastResort;
        }
        EndUse::Never
    }

    /// Offers the end `end`, of `kind`, adding `adds` if taken, to `ends` (steps 2 and 4).
    fn offer(
        self,
        so_far: &LineSoFar,
        ends: &mut Ends,
        (end, kind, adds): (EndOfLine, Option<&BreakKind>, i128),
    ) -> Result<(), String> {
        let natural = plus(plus(so_far.content, adds)?, self.standing)?;
        let stretch = plus(so_far.stretch, self.standing_stretch)?;
        let give = if stretch > 0 {
            plus(stretch, so_far.letters)?
        } else {
            0
        };
        let shortfall = self.room.saturating_sub(natural);
        let most = self.first_try.most;
        let in_range = shortfall <= most && (shortfall == 0 || give <= most);
        let fits = natural <= self.room && in_range;
        ends.offer(end, self.use_of(kind), (natural, fits));
        Ok(())
    }
}

/// The one line that starts at piece `first`, of `width`, under `first_try`.
fn one_line(
    parts: &RequestParts,
    first: usize,
    width: &Width,
    first_try: FirstTry<'_>,
) -> Result<Reckoned, String> {
    let line_room = LineRoom {
        room: count(width.width),
        standing: count(width.standing_give.natural),
        standing_stretch: count(width.standing_give.stretch.finite),
        first_try,
    };
    let every = count(parts.tab_every);
    let mut so_far = LineSoFar {
        started: first == 0,
        ..LineSoFar::default()
    };
    let mut ends = Ends::default();
    let rest = parts.pieces.get(first..).unwrap_or_default();
    for (at, piece) in (first..).zip(rest) {
        match piece {
            Piece::Box { width, letters } => {
                so_far.add_box(count(*width), count(letters.widen))?;
            }
            Piece::Glue(glue) => {
                so_far.add_glue(count(glue.natural), count(glue.stretch.finite))?;
            }
            Piece::Tab => so_far.add_tab(every)?,
            Piece::BreakPoint(point) => {
                let end = (EndOfLine::Break(at), Some(&point.kind), count(point.adds));
                line_room.offer(&so_far, &mut ends, end)?;
            }
        }
        if plus(so_far.content, line_room.standing)? > line_room.room && ends.first.is_some() {
            return ends.choose(first, line_room.room);
        }
    }
    line_room.offer(&so_far, &mut ends, (EndOfLine::ParagraphEnd, None, 0))?;
    ends.choose(first, line_room.room)
}

/// The lines first fit sets for `parts` under `first_try`, by the rule above. A request with no
/// widths has no lines.
pub(crate) fn first_fit(
    parts: &RequestParts,
    first_try: FirstTry<'_>,
) -> Result<Vec<Reckoned>, String> {
    let mut lines: Vec<Reckoned> = Vec::new();
    let mut first = 0_usize;
    loop {
        let width = parts
            .widths
            .get(lines.len())
            .or_else(|| parts.widths.last())
            .ok_or("no widths")?;
        let line = one_line(parts, first, width, first_try)?;
        let end = line.end;
        lines.push(line);
        match end {
            EndOfLine::ParagraphEnd => return Ok(lines),
            EndOfLine::Break(at) => first = at.checked_add(1).ok_or("an index past the last")?,
        }
    }
}

/// The break points the lines end at, in order, leaving out the paragraph's end: the set the
/// checker is asked about.
pub(crate) fn ends_of(lines: &[Reckoned]) -> Vec<usize> {
    lines
        .iter()
        .filter_map(|line| match line.end {
            EndOfLine::Break(at) => Some(at),
            EndOfLine::ParagraphEnd => None,
        })
        .collect()
}
