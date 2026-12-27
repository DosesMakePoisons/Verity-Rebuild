//! The join between the search and a scheme: the questions a scheme answers, the line facts
//! the search hands over, and what a scheme declares about itself (the brief, section 4a;
//! the layering, section 4).
//!
//! The search walks and counts; the scheme judges one line from the facts it is handed. The
//! scheme never sees the paragraph or the work, and the search never works out a score, a
//! class or a charge. No search file names a scheme.
//!
//! Used by: `lib.rs`, `exact.rs`, `answer.rs`, `search/first_fit.rs`, `search/walk.rs`,
//! `search/whole_paragraph.rs`, `set.rs`; the builder's checks in `tests/cases/build_cases.rs`.

use verity_numbers::length::Length;
use verity_numbers::ratio::Ratio;

use crate::piece::{BreakKind, Charge, LetterGive, Stretch};
use crate::refusal::Refusal;

/// A swappable set of answers to the search's questions, such as Exact. The search asks
/// through a reference to this trait. Every answer depends only on what the scheme is
/// handed, and every number it gives back lies within its declaration.
///
/// Used by: `break_paragraph`, `search/first_fit.rs`, `search/walk.rs`,
/// `search/whole_paragraph.rs`, `set.rs`, `Exact`; the builder's checks.
pub trait Scheme {
    /// What the scheme states about itself before it is used: its name, its step and the
    /// ranges of its numbers.
    fn declaration(&self) -> Declaration;
    /// Question 6: the tries, in order.
    fn tries(&self) -> &[Try];
    /// Question 6: what runs when the last try fails.
    fn fallback(&self) -> FallbackRun;
    /// Question 8: how exact ties are settled.
    fn tie_order(&self) -> TieOrder;
    /// Question 7: what is assumed before line one.
    fn first_memory(&self) -> Memory;
    /// Question 1: can this line be set on this try?
    ///
    /// A scheme must never answer yes for a line squeezed past its full shrink: one whose
    /// natural width less `shrink` is wider than its width. The try's `added` give counts only
    /// as stretch. The search's proved stop rests on this, and may miss a line a scheme would
    /// set against it.
    fn can_set(&self, line: &LineFacts) -> Settable;
    /// Question 2: the line's score.
    ///
    /// # Errors
    ///
    /// A refusal the scheme gives for a line it cannot score, such as Numbers'
    /// `strain_range`.
    fn score(&self, line: &LineFacts) -> Result<Score, Refusal>;
    /// Question 3: the line's class.
    fn class(&self, line: &LineFacts, score: Score) -> Class;
    /// Question 4: how the score and the break's charge combine into the line's cost.
    fn cost(&self, line: &LineFacts, score: Score) -> Cost;
    /// Question 5: the charges for earlier lines and for the last line.
    fn charges(&self, line: &LineFacts, class: Class) -> Cost;
    /// Question 7: what is remembered after this line.
    fn remember(&self, line: &LineFacts, class: Class) -> Memory;
    /// Whether a chosen line is set at its natural width, its shortfall left unshared.
    /// Asked once for each line of the answer, after the breaks are chosen (addendum 1).
    fn is_set_at_natural_width(&self, line: &LineFacts) -> bool;
    /// Question 6: whether a try succeeded, given the open ways to the paragraph's end.
    fn succeeded(&self, attempt: &Try, ways: &[WayOfBreaking<'_>]) -> bool;
    /// Question 6: whether the next try is made too, though this one succeeded, since its
    /// winner is poor. Asked only when a try is left. If no later try finishes with a way to
    /// the end, this winner is used (reading 33). So it is when the later try differs only by
    /// a charge for splitting words, and does no better (reading 38).
    fn may_improve(&self, _attempt: &Try, _winner: &WayOfBreaking<'_>) -> bool {
        false
    }
}

/// What the search tells a scheme about one line.
///
/// Used by: every question of `Scheme`, `Exact`'s answers, `search/walk.rs`,
/// `search/whole_paragraph.rs`, `set.rs`; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineFacts {
    /// The try's number, counted from nought in the scheme's list of tries.
    pub attempt: usize,
    /// The line's number, counted from one, and counted as one once the widths repeat.
    pub line: u32,
    /// Whether the widths still differ from this line on.
    pub ahead: WidthsAhead,
    /// The width the line must fill.
    pub width: Length,
    /// Its natural width, the standing give's and the break's own width included.
    pub natural: Length,
    /// Its stretch by order, the standing give's included.
    pub stretch: Stretch,
    /// Its shrink, the standing give's included.
    pub shrink: Length,
    /// How far its letters may widen and narrow in all, as far as they count on this line
    /// (readings 39 and 40).
    pub letters: LetterGive,
    /// How many glue pieces on the line take room.
    pub glue_pieces: u32,
    /// The give the try adds to every line.
    pub added: Length,
    /// Where the line ends.
    pub end: EndKind,
    /// The charge of the break point the line ends at; nought at the paragraph's end.
    pub charge: Charge,
    /// Whether this is the paragraph's first line.
    pub order: LineOrder,
    /// What the scheme remembered from the lines before.
    pub memory: Memory,
}

/// Whether the widths still differ from a line on.
///
/// Used by: `LineFacts`, `search/walk.rs`; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidthsAhead {
    /// Some later width differs from this line's.
    Differ,
    /// Every width from here on is the same.
    Same,
}

/// Where a line ends.
///
/// Used by: `LineFacts`, `search/first_fit.rs`, `search/walk.rs`, `Exact`'s answers; the builder's
/// checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndKind {
    /// At a break point of this kind.
    At(BreakKind),
    /// At the paragraph's end.
    ParagraphEnd,
}

/// Whether a line is the paragraph's first.
///
/// Used by: `LineFacts`, `search/walk.rs`; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineOrder {
    /// The paragraph's first line.
    First,
    /// Any later line.
    Later,
}

/// The answer to question 1.
///
/// Used by: `Scheme::can_set`, `Exact`'s answer to it, `search/whole_paragraph.rs`; the builder's
/// checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Settable {
    /// The line can be set on this try.
    Yes,
    /// It cannot.
    No,
    /// It cannot, and no later end from the same start is to be tried.
    StopThisStart,
}

/// A line's score, as a whole count on the scheme's own scale, before any charges.
///
/// Used by: `Scheme`, `Declaration`, `WayOfBreaking`, `search/walk.rs`,
/// `search/whole_paragraph.rs`, `Exact`'s answers and declaration; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Score(pub i64);

/// A line's class: which kind its spacing is, as a small number whose meaning is the
/// scheme's.
///
/// Used by: `Scheme`, `Exact`'s answers; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Class(pub u8);

/// A cost, as a whole count on the scheme's own scale: what a line adds to a paragraph's
/// total, or the total itself.
///
/// Used by: `Scheme`, `Declaration`, `WayOfBreaking`, `Answer::total`, `Line::cost`,
/// `search/first_fit.rs`, `search/walk.rs`, `search/whole_paragraph.rs`, `Exact`'s answers and
/// declaration, the way in's checks in `lib.rs`; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cost(pub i128);

/// What a scheme carries from one line to the next, in a form only the scheme reads. The
/// search only compares two memories.
///
/// Used by: `Scheme`, `LineFacts`, `search/first_fit.rs`, `search/walk.rs`,
/// `search/whole_paragraph.rs`, `Exact`'s answers; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Memory(pub [u16; 4]);

/// One try: the kinds of break point it allows, the give it adds to every line, and whether it
/// may split a word too wide for only some lines.
///
/// Used by: `Scheme::tries`, `Scheme::succeeded`, `search/whole_paragraph.rs`, `Exact`; the
/// builder's checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Try {
    /// The kinds of break point a line may end at on this try.
    pub allows: Vec<BreakKind>,
    /// The give the try adds to every line.
    pub added: Length,
    /// What a line pays, besides its own cost, to split a word that is too wide for its own
    /// slot or the next but not for every slot; none when this try splits no such word
    /// (reading 38). It lies within the scheme's declared costs, and is read only under
    /// `FallbackRun::FirstFitWhereStuck`.
    pub split_charge: Option<Cost>,
}

/// The ways the search provides to run when a scheme's last try fails.
///
/// Used by: `Scheme::fallback`, `Exact`'s answer to it, `lib.rs`, `search/whole_paragraph.rs`;
/// the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FallbackRun {
    /// Setting the lines by first fit from the paragraph's start.
    FirstFitFromStart,
    /// Letting any line split a word too wide for every line, and on a try with a charge for it
    /// one too wide for only some; and setting by first fit only a line that starts where no
    /// end can be set, because even the first is too wide, then searching on from its end. If
    /// the search still finds no way to the paragraph's end, or passes a limit, first fit from
    /// the paragraph's start.
    FirstFitWhereStuck,
}

/// The tie orders the search provides.
///
/// Used by: `Scheme::tie_order`, `Exact`'s answer to it, `search/whole_paragraph.rs`; the
/// builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TieOrder {
    /// Decision 29's order: the lower total, then fewer lines, then the later first
    /// differing break, then the earlier slot, then the kind of break.
    Exact,
}

/// One open way to the paragraph's end, as handed to `Scheme::succeeded` and
/// `Scheme::may_improve`.
///
/// Used by: `Scheme::succeeded`, `Scheme::may_improve`, `Exact`'s answers to them,
/// `search/whole_paragraph.rs`; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WayOfBreaking<'a> {
    /// Its total cost.
    pub total: Cost,
    /// Its count of lines.
    pub lines: u32,
    /// The break points its lines end at, in order.
    pub route: &'a [usize],
    /// The highest score among its lines, leaving out those first fit set where the search was
    /// stuck; nought when it has no others.
    pub worst: Score,
}

/// A range a declaration states, from its least to its most, both included.
///
/// Used by: `Declaration`, the way in's checks in `lib.rs`, `search/walk.rs`, `Exact`'s
/// declaration; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeclaredRange<T> {
    /// The least the number may be.
    pub least: T,
    /// The most the number may be.
    pub most: T,
}

/// Whether a scheme reads stretch of infinite order.
///
/// Used by: `Declaration`, the way in's checks in `lib.rs`, `Exact`'s declaration; the
/// builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfiniteStretch {
    /// Any stretch of infinite order is refused before work.
    Refused,
    /// Stretch of infinite order is read.
    Read,
}

/// What a scheme states about itself before it is used.
///
/// Used by: `Scheme::declaration`, the way in's checks in `lib.rs`, `search/first_fit.rs`,
/// `search/walk.rs`, `search/whole_paragraph.rs`, `Exact`; the builder's checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Declaration {
    /// The scheme's name.
    pub name: &'static str,
    /// The size of its step in guide units, above nought.
    pub step: Ratio,
    /// The largest size of a shortfall or a give it takes.
    pub most_shortfall_or_give: Length,
    /// Whether it reads stretch of infinite order.
    pub infinite_stretch: InfiniteStretch,
    /// The range of a break point's own charge.
    pub charges: DeclaredRange<Charge>,
    /// The range of its scores.
    pub scores: DeclaredRange<Score>,
    /// The range of each cost it gives back.
    pub costs: DeclaredRange<Cost>,
    /// The most a difference in memory can change any later cost, or none; no search in this
    /// build thins its candidates by it.
    pub most_memory_difference: Option<Cost>,
}
