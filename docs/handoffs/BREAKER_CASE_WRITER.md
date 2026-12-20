# Order: the cases for the breaker's first part

**For the case writer, a Claude agent (Opus 5.5, as the roster sets), at high effort. Written
2026-12-20 by the planner, on the lead's order, from the owner's word: "yes, remove all four
worktrees, then start the breaker's orders." You do tasks T12, T13, T14 and T15 of
`docs/plans/BREAKER_MILESTONE_1_TASKS_2026-12-20.md` ("the task list"), as far as step B1b
reaches. The rest of T14, and all of T16, wait for the second order.** Revised the same day by
the planner, on the lead's order, after the stub of task T7 and the walk of task T9: the step,
the memory bound, `piece_range`, the enums that will grow, the units and Exact's declaration.

## Stop first: who may do this

You must be a fresh conversation. Stop, and tell the owner, if this conversation has seen
either build of the breaker, the worktrees `breaker-build`, `breaker-twin` or
`breaker-checker`, the checker's file, or the other three orders of this step (named under
"What you may not read"). Stop too if the blank commit below is still blank.

## Who is asking, and why

The owner is rebuilding Verity, his desktop publishing program, part by part, in a repository
called `verity-rebuild`. The **breaker** chooses where a paragraph's lines break, in whole
numbers, from pieces the measurer makes. Its first part is being built now, twice, once by
each model family, apart (roster W1): a new crate with its pieces and request, the join to
schemes, the Exact scheme, first fit, the answer and the refusals. Both builds are kept.

**You write the cases that judge both builds.** Tests written by the author of the code tend
to check what the code does; tests written from the brief check what was asked for (roster,
section 6, step 4). So you write from the brief, and you have seen neither build. A checker,
written apart from you, tries every set of breaks on small paragraphs; your cases call it
through the small interface fixed below, and you do not read its code. When the lead runs your
cases against both builds, a difference is a fault in a build, a fault in a case, or a
question the brief did not answer. A fault in a case is yours, so be exact.

## Where you work

Your own worktree, and only there:
`C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\breaker-cases`, on the branch
`breaker-cases`, one commit after `57de4fd` (that last commit only writes this line;
`git log -2` in your worktree must show `57de4fd` second). It has its own build folder (B5). A fresh
worktree has no build of the gate's guard; the owner builds it before you start. If
`cargo xtask` says it is missing, stop and tell the owner. The hooks guard the old code, a
running gate and history; do not try to get round them. Never read the old Verity
repositories.

A hook may refuse the first `Write` of each new file until you state who uses it, that no
duplicate exists, its format, and the instruction that asked for it. Say: the breaker's test
program `crates/breaker/tests/cases.rs` uses it; no file of that name exists; Rust (or the
`.cases` table form); and the owner's word "yes, remove all four worktrees, then start the
breaker's orders" (the task named). Then write again.

## What you may read, and what you may not

The roster's rule for your role: you may read "the guide, the brief. Not the builder's code",
and your cases use "only the public interface the plan fixes". So:

- **Read:** `docs/BUILD_GUIDE.md` (section 2 whole, F1, N3, H10, the X rules);
  `docs/CODE_STANDARD.md` (sections 3, 5, 7 and 8); `docs/briefs/TEXT_ENGINE_BRIEF.md` ("the
  brief"), sections 3, 4, 4a, 5, 6, 9a and 10, **the one source of what is asked**; the task
  list's sections 1, 2 (the rulings, and the readings of 2.5), 3, 4.1 to 4.3, the last
  paragraph of 4.4 only ("The setting of a chosen line"), section 5's tasks T11 to T16, and
  section 8; `docs/plans/TEXT_ENGINE_PLAN_2026-12-19.md`, section 2.6 only (examples A to E);
  `docs/WORDS.md`.
- **Read, to follow their form:** `crates/numbers/tests/`, its `cases.rs`, its case files and
  the `.cases` files in `tests/fixtures/`. They are cases, not a build. Follow how they walk a
  list, name every failure and cite a rule. `tests/cases/build_failure_cases.rs` shows how a
  test that starts a build of its own clears inherited compiler flags.
- **Read, for Numbers' public shapes:** `maps/ITEMS.md`, for how to make a `Length`, a
  `Ratio` and a `Decimal` and read a rounding, without opening the source.
- **Do not read:** the task list's section 4.4 apart from its last paragraph (the walk is the
  builders'; task T12's reckoning must be made apart from it); `crates/numbers/src/`; the
  worktrees `breaker-build`, `breaker-twin` and `breaker-checker`; the main checkout;
  `docs/handoffs/BREAKER_BUILDER.md`, `BREAKER_TWIN_BUILDER.md` and `BREAKER_CHECKER.md`;
  `docs/reviews/`.

If a constructor or a name you need is not in the interface below or in `maps/ITEMS.md`, do
not look in any source. Write the question down and report it.

## The interface you test through

From the task list, section 4.1, as revised after task T7 on 2026-12-20. Your cases use these
and nothing else of the breaker.

```rust
// crates/breaker/src/lib.rs (crate verity-breaker; uses verity-numbers only)
pub fn break_paragraph(
    request: &piece::Request,
    scheme: &dyn scheme::Scheme,
) -> Result<answer::Answer, refusal::Refusal>;
```

```rust
// crates/breaker/src/piece.rs
use verity_numbers::{length::Length, ratio::Ratio};

pub enum Piece {
    Box { width: Length, letters: LetterGive },
    Glue(Glue),
    BreakPoint(BreakPoint),
    Tab,
}
pub struct LetterGive { pub widen: Length, pub narrow: Length } // nought in this build
pub struct Glue { pub natural: Length, pub stretch: Stretch, pub shrink: Length }
pub struct Stretch { pub finite: Length, pub fil: Length, pub fill: Length, pub filll: Length }
pub struct BreakPoint { pub kind: BreakKind, pub charge: Charge, pub adds: Length }
pub enum BreakKind { Space, TypedHyphen, AddedHyphen, LastResort }
pub struct Charge(pub i64);
pub struct Width { pub width: Length, pub standing_give: Glue }
pub enum AfterWidths { LastRepeats, NoMoreRoom }
pub enum WayOfSearching { FirstFit, WholeParagraph }

pub struct RequestParts {
    pub step: Ratio,             // the step its numbers are counted in, in guide units
    pub pieces: Vec<Piece>,
    pub widths: Vec<Width>,
    pub after: AfterWidths,
    pub tab_every: Length,
    pub way_of_searching: WayOfSearching,
    pub work_limit: u64,
}
pub struct Request { /* the checked parts, private */ }
impl Request {
    pub fn new(parts: RequestParts) -> Result<Self, Refusal>;
    pub fn pieces(&self) -> &[Piece];
}
```

`Request` is the guide's request, ruled 2026-12-20: "what the breaker is asked for one
paragraph: its pieces, the widths of its lines and the settings the search reads. The scheme is
handed over beside it."

```rust
// crates/breaker/src/scheme.rs
use verity_numbers::{length::Length, ratio::Ratio};

pub trait Scheme {
    fn declaration(&self) -> Declaration;
    fn tries(&self) -> &[Try];                                     // question 6
    fn fallback(&self) -> FallbackRun;                             // question 6
    fn tie_order(&self) -> TieOrder;                               // question 8
    fn first_memory(&self) -> Memory;                              // question 7, before line one
    fn can_set(&self, line: &LineFacts) -> Settable;               // question 1
    fn score(&self, line: &LineFacts) -> Result<Score, Refusal>;   // question 2
    fn class(&self, line: &LineFacts, score: Score) -> Class;      // question 3
    fn cost(&self, line: &LineFacts, score: Score) -> Cost;        // question 4
    fn charges(&self, line: &LineFacts, class: Class) -> Cost;     // question 5
    fn remember(&self, line: &LineFacts, class: Class) -> Memory;  // question 7, after a line
    fn is_set_at_natural_width(&self, line: &LineFacts) -> bool;   // setting; addendum 1
    fn succeeded(&self, attempt: &Try, ways: &[WayOfBreaking<'_>]) -> bool; // question 6
}

pub struct LineFacts {
    pub attempt: usize,
    pub line: u32,               // counted as one once the widths repeat (decision 54)
    pub ahead: WidthsAhead,
    pub width: Length,
    pub natural: Length,         // the standing give's and the break's own width included
    pub stretch: Stretch,        // the standing give's included
    pub shrink: Length,
    pub letters: LetterGive,
    pub glue_pieces: u32,        // the glue pieces on the line that take room; addendum 1
    pub added: Length,           // the give the try adds to every line
    pub end: EndKind,
    pub charge: Charge,
    pub order: LineOrder,
    pub memory: Memory,
}
pub enum WidthsAhead { Differ, Same }
pub enum EndKind { At(BreakKind), ParagraphEnd }
pub enum LineOrder { First, Later }
pub enum Settable { Yes, No, StopThisStart }
pub struct Score(pub i64);
pub struct Class(pub u8);
pub struct Cost(pub i128);
pub struct Memory(pub [u16; 4]);
pub struct Try { pub allows: Vec<BreakKind>, pub added: Length }
pub enum FallbackRun { FirstFitFromStart }
pub enum TieOrder { Exact }
pub struct WayOfBreaking<'a> { pub total: Cost, pub lines: u32, pub route: &'a [usize] }
pub struct DeclaredRange<T> { pub least: T, pub most: T } // a range a declaration states
pub enum InfiniteStretch { Refused, Read }
pub struct Declaration {
    pub name: &'static str,
    pub step: Ratio,                    // the size of its step in guide units, above nought
    pub most_shortfall_or_give: Length, // the largest size of a shortfall or a give it takes
    pub infinite_stretch: InfiniteStretch,
    pub charges: DeclaredRange<Charge>,
    pub scores: DeclaredRange<Score>,
    pub costs: DeclaredRange<Cost>,
    pub most_memory_difference: Option<Cost>, // the memory bound, below; None thins nothing
}
```

```rust
// crates/breaker/src/exact.rs
use verity_numbers::ratio::Ratio;

pub struct ExactFields {
    pub loosest: Option<Ratio>,  // field 4
    pub line_charge: i64,        // field 9
    pub uneven_neighbours: i64,  // field 10
    pub lone_last_word: i64,     // field 11
    pub last_line: LastLine,     // field 12
}
pub enum LastLine { Free, Judged }
pub struct Exact { /* the checked fields, its one try and its declaration, private */ }
impl Exact {
    pub fn new(fields: ExactFields) -> Result<Self, Refusal>;
}
impl Scheme for Exact { /* the twelve answers */ }

// What Exact's declaration() states, the same for every Exact (cases read it through the trait):
//   name                    "exact"
//   step                    1/1, one guide unit
//   most_shortfall_or_give  2^37 units, 137_438_953_472 (the brief, section 4)
//   infinite_stretch        InfiniteStretch::Refused
//   charges                 0 to 1_000_000: a break point's own charge (ruling A2)
//   scores                  0 to 1_000_000: a badness of 0.00 to 10,000.00, in hundredths
//   costs                   0 to 1_220_000_000_000: (100_000 + 1_000_000) squared, plus
//                           10_000 x 1_000_000 for a break point's charge
//   most_memory_difference  None: no thinning beyond what is proved
```

```rust
// crates/breaker/src/answer.rs
use verity_numbers::{length::Length, rounding::Rounded};

#[must_use]
pub struct Answer { /* private */ }
pub struct Line { /* private */ }
pub struct Place {                       // amended by addendum 2
    pub natural: Length,                 // the natural length before the piece on the line
    pub shared: Option<Rounded<Length>>, // the shortfall shared out before it; None: none
}
pub enum LineEnd { Break(usize), ParagraphEnd }
pub enum Method { FirstFit, WholeParagraph } // gains more methods later
pub enum FallbackReason { OutOfBudget, NoLegalAnswer }
pub enum Finding { LastResortBreak, Overrun { excess: Length } }
impl Method { pub fn name(self) -> &'static str; }
impl FallbackReason { pub fn name(self) -> &'static str; }
impl Finding { pub fn name(&self) -> &'static str; }

// The readers, compiled at task T7 (2026-12-20):
impl Answer {
    pub fn lines(&self) -> &[Line];
    pub fn method(&self) -> Method;
    pub fn fallback_reason(&self) -> Option<FallbackReason>;
    pub fn total(&self) -> Cost;   // scheme::Cost
    pub fn work(&self) -> u64;
    pub fn rest(&self) -> Option<usize>; // the first piece not placed, when the room ended
}
impl Line {
    pub fn first(&self) -> usize;  // the first piece after the line's start
    pub fn end(&self) -> LineEnd;
    pub fn places(&self) -> &[Place];            // amended by addendum 2
    pub fn cost(&self) -> Cost;    // all the line adds to the total: question 4 and question 5
    pub fn findings(&self) -> &[Finding];
}
```

```rust
// crates/breaker/src/refusal.rs
pub enum Refusal {
    WidthRange,          // width_range: a line's width or standing give outside its range
    PieceRange,          // piece_range: a number a piece carries outside its range
    NoWidths,            // no_widths
    SettingRange,        // setting_range
    SchemeRange,         // scheme_range
    StepDiffers,         // step_differs: the request's step is not its scheme's
    Number(verity_numbers::refusal::Refusal), // passed on under its own name
}
impl Refusal { pub fn name(&self) -> &'static str; }
impl From<verity_numbers::refusal::Refusal> for Refusal;
impl std::fmt::Display for Refusal; // the one-line sentence, proposed; the owner words it
```

The published names: methods `first_fit` and `whole_paragraph`; fallback reasons
`fell_back_out_of_budget` and `fell_back_no_legal_answer`; findings `last_resort_break` and
`overrun` (ruled 2026-12-19); refusals `width_range`, `piece_range`, `no_widths`,
`setting_range`, `scheme_range` and `step_differs`, all ruled 2026-12-20: `piece_range` in the
owner's words "yes, rule piece_range, but tech debt it" (`docs/TECH_DEBT.md`, "A fifth refusal,
`piece_range`, was ruled when the orders were written"), and `step_differs` in his words "yes,
rule step_differs, but tech debt it" (`docs/TECH_DEBT.md`, "A sixth refusal, `step_differs`,
guards against a fault that cannot yet happen"). The refusals' sentences are proposed; no
case pins them.

**Units.** `Score`, `Charge` and `Cost` are whole counts on the scheme's own scale. Under Exact
a `Score` counts hundredths of a badness, so 10,000.00 is `Score(1_000_000)`; a `Charge` counts
a charge as the settings state it, so 3,000 is `Charge(3_000)`; and a `Cost` counts
ten-thousandths, so a line's cost is (100 x line charge + score) squared, and a charge c adds
10,000 x c.

**The step** (the lead's reading of the owner's ruling, not his words). A declaration states
the size of its step as an exact `Ratio` of guide units, above nought, since one scaled point
is 3,175/4,096 of a unit. The request states the step its numbers are counted in, and
`break_paragraph` refuses a request whose step is not its scheme's, by `step_differs` (ruled;
above). With Exact alone every step is one unit, so the refusal guards against a fault that
cannot yet happen. The answer's numbers are counted in the request's step.

**The memory bound** (`most_memory_difference`; the scoring paper, D15). `None` means no
thinning beyond what is proved. In this milestone the search thins by no bound, whatever is
declared; a bound below nought is `scheme_range`.

**Enums that will grow.** `Settable`, `FallbackRun`, `TieOrder`, `Method`, `FallbackReason` and
`Finding` will gain variants with the TeX scheme and later steps (the task list, section 9). None
is marked `#[non_exhaustive]`: Verity is one workspace, so when a variant is added the compiler
should stop at every match in every crate, which is the code standard's honest-match guard, and a
`_` arm that silently takes a new variant is worse (the lead's decision, a build choice and not a
ruling). So your matches list every variant, with no `_`.

**Amended by addendum 1, 2026-12-20** (`docs/handoffs/BREAKER_ADDENDUM_1.md`; the lead's readings,
not the owner's words). `glue_pieces` counts the glue pieces on the line, leaving out the glue that
takes no room (reading 12); the standing give is not counted, and glue before the last tab is.
`is_set_at_natural_width` is asked once for each line of the answer, after the breaks are chosen,
and is not counted as work. Exact answers yes exactly when the line ends at the paragraph's end,
field 12 is free, and the shortfall is above nought.

`Line::places()` holds one place for each piece from `first()` up to and including the break point
the line ends at (to the last piece, at the paragraph's end), then one for where the line ends,
each a `Place`, natural length and shared room, as reading 16 says (amended by addendum 2,
2026-12-20).

## The checker's interface

The checker is written apart from you, from the brief, in `crates/breaker/tests/cases/
checker.rs`. Call it through these, and add `mod checker;` (with its `#[path]`) to your
`tests/cases.rs`. Do not read its file, and do not write one of your own.

```rust
// Test code inside the breaker's one test program. Uses verity_numbers, the plain data types
// of verity_breaker::piece and verity_breaker::exact, and the standard library only.
pub(crate) enum CheckerEnd { Break(usize), ParagraphEnd }
pub(crate) struct CheckerLine {
    pub(crate) end: CheckerEnd, // the break point the line ends at, by its index in the pieces
    pub(crate) cost: i128,      // all the line adds to the total, in ten-thousandths
    pub(crate) settable: bool,  // whether Exact's one try could set this line
}
pub(crate) struct CheckerSet { pub(crate) lines: Vec<CheckerLine>, pub(crate) total: i128 }
pub(crate) enum CheckerRefusal {
    TooManyBreakPoints, // cheapest_set only: more than 16 break points the try allows
    NotASet,            // `ends` names a piece that is no break point, or is out of order
    NoLegalSet,         // cheapest_set only: no set has every line settable
    NoWidths,           // no widths, and the last width is to repeat
    OutsideItsReading,  // a number or a piece its reading of Exact does not cover
}
pub(crate) fn cost_of_set(parts: &RequestParts, fields: &ExactFields, ends: &[usize])
    -> Result<CheckerSet, CheckerRefusal>;
pub(crate) fn cheapest_set(parts: &RequestParts, fields: &ExactFields)
    -> Result<CheckerSet, CheckerRefusal>;
```

`ends` lists the break points the lines end at, by index, in order; the last line always ends
at the paragraph's end. With `NoMoreRoom` the checker reckons the paragraph as if the last
width repeated, and gives every line; your case cuts the lines to the real slots. Call
`cheapest_set` only on paragraphs of at most 12 break points of the kinds the try allows in a
case the Full gate runs (4,096 sets), and never on more than 16. The checker answers
`OutsideItsReading` for every input a build refuses, a step other than one unit among them.
`cost_of_set` refuses so a set holding a line past Exact's declared ranges, and `cheapest_set`
counts such a set as not legal.

## The readings this order fixes

The documents leave these points open. The four orders of this step use the same readings, so
the two builds, your cases and the checker agree. They are the planner's readings, not the
owner's; the lead confirmed them before this order was handed out. Expect each as written,
and name the reading in the case that leans on it.

1. **A request asking for the whole paragraph, in this build,** is answered by first fit,
   method `first_fit`, fallback reason `fell_back_out_of_budget`. It is temporary. **Write no
   case on it.**
2. **The author's own first fit and the work limit.** The limit never stops it; it finishes,
   and `work()` reports what it did. Pin no work count in this order.
3. **The order of the checks.** `Request::new` checks its parts in the order of
   `RequestParts`' fields: every piece in list order, each piece's numbers in field order; then
   the widths (an empty list with `LastRepeats` is `no_widths`, at that point), each width in
   list order, each width's numbers in field order; then `tab_every`; then `work_limit` (above
   2,000,000 is `setting_range`). It does not check the step. The first number found outside
   its range decides the refusal. `Exact::new` checks its fields in field order.
   `break_paragraph` then checks, before any work: the scheme's declaration against the
   breaker's published ranges (`scheme_range`; a step not above nought, a memory bound below
   nought and a range whose least is above its most among them, and only the causes of
   reading 21); then the request's step
   against the declared step (`step_differs`); then every piece against the declaration
   (`piece_range`), and then every width's standing give against it (`width_range`; reading 4).
   Then it walks.
4. **Which refusal for which number.** Ruled, the owner, 2026-12-20: "yes, rule piece_range,
   but tech debt it". `width_range` is a line's width outside nought to 2^37, and its standing
   give outside its range (below).
   `piece_range` is any number a piece carries outside its range: in `Request::new`, a box's
   width, a glue's natural width, a stretch, a shrink, a break point's `adds` or a tab interval
   outside nought to 2^37, a piece's charge outside -1,000,000 to 1,000,000, and a letter give
   that is not nought while letters give nothing; in `break_paragraph`, a break point's own charge
   outside the scheme's declared charges (under Exact, 0 to 1,000,000, ruling A2), and a
   stretch of infinite order that is not nought while the scheme declares
   `InfiniteStretch::Refused`. So under Exact an unbounded ("fil") stretch is `piece_range`,
   before any work: Exact's ranges hold only a finite give, of at most 2^37 steps (the brief,
   section 4), and Exact reads the finite order alone. A standing give belongs to a line and
   comes in with the line's width, so a standing give outside its range, a stretch of infinite
   order among them, is `width_range` (the lead's application of the owner's ruling that
   `width_range` is for the widths of the lines). `setting_range` is a
   field of `ExactFields` or the work limit outside its range, and a loosest strain (field 4)
   that is not above nought.
5. **A tab with an interval of nought** is accepted and takes no room.
6. **A lone word, for scoring:** a line with no glue that takes room, no give at all, and a
   shortfall above nought. It can be set; its score is the worst the settings allow (10,000.00 when
   field 4 is none, else the badness of field 4's strain); its class is very loose; it is set at
   its natural width. Under Exact, "no glue that takes room" is `glue_pieces` of nought (amended by
   addendum 1, 2026-12-20).
7. **A lone last word, for the charge of field 11** (whether a paragraph's only line pays it is held
   for the owner, amended by addendum 3, 2026-12-20): the paragraph's last line holds no glue
   that takes room. The charge applies whether the last line is free or judged.
   Under Exact that is `glue_pieces` of nought (amended by addendum 1, 2026-12-20).
8. **A free last line that falls short** is set at its natural width: badness nought, class normal
   (reading 2.5.3; the brief's figure 64,128.76 follows it). One that must be squeezed is judged
   like any other line. The search sets it so because Exact answers yes to
   `is_set_at_natural_width` (amended by addendum 1, 2026-12-20).
9. **A line with no give, a shortfall above nought and some glue** cannot be set in the try.
   If first fit keeps it, its score is 10,000.00 and its class very loose.
   "Some glue" is `glue_pieces` above nought (amended by addendum 1, 2026-12-20).
10. **Setting a line.** A line whose shortfall is nought, or whose weights are all nought, is
    set at its natural width.
11. **A line whose numbers pass the scheme's declared ranges** (under Exact, a shortfall or a
    give past 2^37 in size) is ruled out alone, before the scheme is asked, in first fit as in
    the whole-paragraph search; its end still counts its one unit of work. First fit treats such
    an end as one that does not fit. The one line that cannot be ruled out is the line first
    fit must take when no end fits, the overrun: it is asked anyway, and a refusal the scheme
    gives, such as Numbers' `strain_range` under Exact, is passed on under its own name. This
    follows the brief, section 4: "A candidate line past a limit is ruled out on its own. It
    does not make the paragraph fail."
12. **The glue that takes no room** at a taken break: every glue piece in the unbroken run of
    glue and break points just before the break, and every glue piece after it up to the first
    box or tab.
13. **A number a scheme gives back outside its declared ranges** is `scheme_range`, in first
    fit as in the whole-paragraph search.
14. **When the room ends** belongs to the second order (task T29). **Write no case on
    `NoMoreRoom` against a build in this order;** a case may still call the checker with it.
16. **A line's places** (amended by addendum 2, 2026-12-20). Each `Place` is a piece's place in two
    exact parts: `natural`, the natural length before the piece on the line, and `shared`, the
    place `line::share_by_weights` gives under `line_place` for that piece's running weight. The
    place is their sum, exact, and its loss is `shared`'s alone. On a line set at its natural width
    every `shared` is `None`; on a line whose shortfall is shared every `shared` is `Some`, and the
    last is the whole shortfall with nothing lost.
17. **Exact's class numbers** (amended by addendum 2, 2026-12-20): tight `Class(0)`, normal
    `Class(1)`, loose `Class(2)`, very loose `Class(3)`. "More than one class apart" is numbers
    that differ by more than one.
18. **Exact's memory** (amended by addendum 2, 2026-12-20): `Memory([0, 0, 0, 0])` before line one,
    no class; `Memory([1, c, 0, 0])` after a line of class c.
19. **The try first fit uses** (amended by addendum 2, 2026-12-20): the scheme's first try, its
    allowed kinds and its added give, for the author's first fit and for the fallback alike. With
    no tries, first fit's lines end only at the paragraph's end or by the last-resort and overrun
    rules, and the whole-paragraph search makes no try and falls back as
    `fell_back_no_legal_answer`.
20. **The paragraph's end carries no charge** (amended by addendum 2, 2026-12-20): a line ending
    there is handed `Charge(0)`.
21. **What `scheme_range` covers, and nothing else** (amended by addendum 2, 2026-12-20). Before
    any work: a step not above nought; a memory bound given and below nought; a range whose least
    is above its most; `most_shortfall_or_give` below nought; a costs range past the bound of
    reading 22. And, by reading 13, a score from question 2 or a cost from question 4 or 5 outside
    its declared range.
22. **No total passes 128 bits** (amended by addendum 2, 2026-12-20). A declared costs range must
    lie within -850,705,917,302,346,158,658,436,518,579,420 to
    850,705,917,302,346,158,658,436,518,579,420, which is (2^127 - 1) / 200,000 rounded down: at
    most 100,000 lines of two costs each.
The builders' readings 23 and 24 are about how the search counts its work; they change no
answer, cost or refusal, and no case pins work in this order.

25. **A line too wide with nothing to shrink** (amended by addendum 3, 2026-12-20), its shortfall
    below nought and its shrink nought, cannot be set. If first fit keeps it as an overrun, its
    score is 10,000.00 and its class tight.
26. **A free last line that falls short can be set** (amended by addendum 3, 2026-12-20), whatever
    field 4 says and whether or not it holds glue. It scores nought and is classed normal (reading
    8), and it comes before readings 6 and 9, as example C's last line `i` at 100 + 2,500 shows.
27. **The give tested against the declared ranges** (amended by addendum 3, 2026-12-20) is the one
    the shortfall selects: the stretch when the shortfall is above nought, the shrink when it is
    below, none at a shortfall of nought. It is tested even on a free last line.
28. **The standing give stands after the line's last piece** (amended by addendum 3, 2026-12-20),
    as its place as the last weight in sharing says. Its natural width moves no piece's place and
    no tab's start; it is counted only in the place where the line ends.
29. **Field 4 is an exact fraction above nought whose top and bottom are each at most 2^37**
    (amended by addendum 3, 2026-12-20). `Exact::new` refuses a larger one with `setting_range`,
    since no strain past 2^37 can be scored by Numbers. This narrows A3's ruled range at Numbers'
    own limit; the owner is told.

**Also amended by addendum 3, 2026-12-20** (`docs/handoffs/BREAKER_ADDENDUM_3.md`). The paragraph's
end is a taken break, so glue at the end of the last line takes no room; glue at the paragraph's
beginning takes room, since no taken break stands before it (ruling A5). "No give" in readings 6
and 9 is the give the shortfall selects (the brief, section 4). Whether a line can be set does not
depend on its break's kind (the brief, section 4a). A line that holds no box is not a line of any
set, except the empty paragraph's one line (A5). With no widths and "no more room", the right
answer is no lines and a total of nought. **Held for the owner:** whether a paragraph's only line,
an empty paragraph's included, pays the lone-last-word charge; until he rules, reading 7 stands as
written and no case pins such a total, the box 9 case's among them. And the headline preset's
fields 10 and 11.
## What to write

**Inside `crates/breaker/tests/` only:** your own `tests/cases.rs`, your case files under
`tests/cases/`, and your tables under `tests/fixtures/`. Not `build_cases.rs`, which is each
builder's, and not `checker.rs`. The crate is not in your worktree, so your `tests/cases.rs`
is yours alone; the lead joins it with the builders' line when the cases are brought in.

- **T12. The first-fit reckoning,** `tests/cases/first_fit_reckoning.rs`, from the brief's
  rule alone: "on each line, the last supplied break point at which the line fits with
  nothing shrunk; a line always takes at least one piece", with section 6's rules for a word
  too wide (its last-resort break points) and a box too wide (set alone, an overrun), and
  reading 11 for a line past the declared ranges. Write the rule beside it. It gives the breaks
  for any small request.
- **T13. The named cases for B1b,** each citing its rule (X4), every failure named (X2). Among
  them: first fit's breaks equal T12's, and each line's cost and the total equal the checker's
  `cost_of_set` for the same breaks; example C, where first fit sets a b c / d e f / g h i at
  2,697,443.3738, and the checker's cheapest is a b c d / e f g h / i at 11,812.6738; the box 9,
  the hyphen of 2 and the box 1 in a line 10 wide; a very loose first line charged nothing for a
  line before it; a line with no give that fits exactly; a lone word on a justified line; a
  squeezed last line under a free last line, judged like any other line (reading 8): first fit
  never squeezes, so ask Exact through the trait with the line facts of such a line, and compare
  the checker's `cost_of_set` for a set that squeezes it; each class edge on the strain, through
  the neighbour charge; Exact's declaration, read through the trait, field by field as the
  interface states it; each refusal caused, with `piece_range` for each kind of number a piece
  carries, both in `Request::new` and in `break_paragraph` (under Exact, a break point's charge of
  -1, and an unbounded stretch), `width_range` for a line's width and for its standing give (a
  standing give's stretch past 2^37, and an unbounded standing give under Exact); `step_differs`,
  through the test scheme or under Exact with a request stating another step than one unit
  (3,175/4,096, say), since with Exact alone every step is one, and a request stating 2/2 accepted,
  since it is one unit in lowest terms; `step_differs` before `piece_range` when a request is wrong
  both ways (reading 3); the table of every published name in full; a letter give that is not
  nought refused; a line past Exact's declared ranges ruled out alone (reading 11); every number at
  its published limit and one past it; a running total near its bound; the setting of a line,
  places and losses, from the task list's last paragraph of 4.4; and the cases of addendum 1
  (amended by addendum 1, 2026-12-20): a lone word against two boxes joined by rigid glue, the
  lone-last-word charge on each, a word with its space at a taken break, a free against a judged
  last line, and `is_set_at_natural_width` through the trait; and the cases of addendum 2 (amended
  by addendum 2, 2026-12-20): places in two parts, the class numbers and the memory through the
  trait, the test scheme with no tries, the paragraph's end charged nought, and `scheme_range` for
  each cause of reading 21; and the cases of addendum 3 (amended by addendum 3, 2026-12-20), none
  pinning the lone-last-word charge on a paragraph's only line.
- **T14, its first part. The test scheme,** `tests/cases/test_scheme.rs`: a second `Scheme`
  with signed charges; a memory of its own (a count of hyphens, with a limit of two); an
  answer of "stop considering this start"; infinite orders read; a declared step of its own,
  1,000 units, with arithmetic that assumes it. In this order, run it only through first fit:
  a request counted in that step gives the same breaks as the same paragraph counted in units,
  its numbers 1,000 times as large, under the same scheme declaring one unit; a request whose
  step is not its scheme's gets `step_differs` before any work; signed charges give signed
  totals, never held at nought; a declaration past the breaker's published ranges, a memory
  bound below nought among them, is `scheme_range` before any work; a score given back outside
  its declared range is `scheme_range` (reading 13). Its
  cases that need the whole-paragraph search (candidates kept apart by a memory the search
  cannot read; "stop considering this start") come with the second order.
- **T15. The answer writer** for the two builds: a test that, for fixed seeds (X12), writes a
  build's answers in one plain text form to the build folder: for each request, its breaks,
  each line's cost, the total, the method, the fallback reason, the findings and the work;
  **or its refusal by name.** Answer, refusal and finding are all written, so the two builds
  can be compared on all three, through the public interface only. Size the run to the Full
  gate's budget (60 seconds for the whole workspace: keep this run near one second), with a
  larger run for the Deep gate. State the seed and the counts in the file it writes.

## How the cases must be made

These are lessons of the Numbers step. Each is a requirement.

- **Limits on both sides.** Every limit is tried at the limit and just past it, and every
  fraction from both sides: each class edge (a strain of 1/2, -1/2 and 1) at the edge, just
  inside and just outside, from above and from below; a strain of -1 and just past it; field
  4's strain at it and just past it; the ceiling of badness either side; 2^37 and one more;
  each charge and field at its cap and one past; a break point's charge at nought and -1 under
  Exact, and a piece's charge at -1,000,000 and one less; the work limit at 2,000,000 and one
  more.
- **Lists longer than any loop bound a careless build might use:** 100,000 pieces and
  100,001; more than 256 and more than 65,536 lines; more than 65,536 widths; long runs of
  glue and of break points.
- **Each check with its order tested.** For every pair of checks in reading 3, a request wrong
  in both ways, so that a check moved before or after the other fails a case.
- **Planted faults.** The fault planter will plant, among others, **checks reordered and loops
  cut short**, which the Numbers step's 69 planted faults missed. Write cases that catch them.
- **A control** (a row made wrong on purpose, to show a check can fail) **is wrong in exactly
  one way,** every other number true, so that it proves one check.
- **Scans say what their draws are.** A label or comment on a seeded scan says what the draws
  really are; claim no coverage a draw does not give.
- **A test that starts a build of its own** clears inherited compiler flags, as
  `crates/numbers/tests/cases/build_failure_cases.rs` does.
- **Names are guide words used as defined** (H10), every helper included. The last step's
  helpers had to be renamed for using "class", "answer", "record" and "position" in a second
  sense. Here "position" is a place in the text, "place" is along a line, and "class",
  "answer", "finding", "start", "try" and "request" each have one ruled meaning. Check each
  name against guide section 2 and `docs/WORDS.md`, and list every name made from a word not
  in section 2.
- A test walks a named list of cases and names every failure (X1, X2); every case names its
  rule (X4); every test can run beside every other, with no shared files or fixed temporary
  names (X5). Public interface only; Numbers and the standard library only; no `f32` or
  `f64`; no `unwrap`, `panic`, indexing or `as`. Files of about 400 code lines, functions at
  most 60 (H9); plain tables go in `.cases` fixtures (standard, section 7). Comments are true,
  plain and short; the owner rewrites them.

**If the brief does not settle what a case should expect, you do not decide it.** Leave the
case out, or mark it plainly as open, write the question down, and report it. A case that
guesses is a faulty case. Where a case could not tell a fault from the right code for any
input, say so; it is put to the owner, not worked round.

## What you can run

**Your cases cannot compile in your worktree,** since the crate is not there. Say so (A4) and
do not report what they "would" show. You may check your own reckoning by a scratch program
outside every repository that uses `crates/numbers` and a copy of the plain data types of
`piece.rs` and `exact.rs` typed from this order, and nothing else of the breaker. Say what you
ran and what it showed. Run `cargo fmt --check` on what you can, and the repository's spelling
check (`typos`) on your files. Do not run the gates on code you may not read.

## What you must not do

**Roster A7: no agent commits, merges or pushes.** Leave your work uncommitted in the worktree
on the branch `breaker-cases`. Do not edit the guide, the standard, the brief, the task list,
the hooks or any file outside `crates/breaker/tests/` and your note. Do not report a check you
did not run (A4). You propose; the gate decides (A1).

## What to give back

- **The case files,** listed with their paths, and the lines of your `tests/cases.rs`.
- **The fixed seeds and the counts** of each scan and of the answer writer's runs.
- **A method note,** `docs/proofs/BREAKER_CASE_NOTES.md`, for a person to review before the
  cases are trusted (X7): how each expected result is reckoned, why the reckoning is apart
  from either build, and **three examples worked by hand**, in exact fractions.
- Every question the brief did not answer, and every place the task list and the brief
  differed; every name made from a word not in guide section 2.
- What you could not run, and what you did not check.

Nothing about how you reasoned beyond the method note.
