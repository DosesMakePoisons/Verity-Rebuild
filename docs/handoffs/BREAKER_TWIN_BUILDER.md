# Hand-off: the twin build of the breaker's first part

**For the twin builder: a ChatGPT model, as the roster's twin builder row sets (GPT-6.2
Astra), at high effort, working through Codex, in a fresh conversation the owner starts.
Written 2026-12-20 by the planner, on the lead's order, from the owner's word: "yes, remove
all four worktrees, then start the breaker's orders." You do task T32 of
`docs/plans/BREAKER_MILESTONE_1_TASKS_2026-12-20.md` ("the task list"): the parts of its tasks
T18 to T24, which make step B1b.** Revised the same day by the planner, on the lead's order,
after the stub of task T7 and the walk of task T9: the step, the memory bound, `piece_range`,
the enums that will grow, the units and Exact's declaration.

## Stop first: who may do this

Roster rule W1 has the breaker's search and its Exact scheme built once by each model family.
A Claude model builds the other copy. You must be a ChatGPT model, in a fresh conversation.

**Stop, and tell the owner at once, if any of these is true of this conversation:**

- it reviewed the text engine brief, the breaker's layering, its task list or these orders,
  or gave a second opinion on any of them;
- it has seen the worktree `breaker-build`, `breaker-cases` or `breaker-checker`, or any
  file from them, or the builder's report;
- it has seen the other three orders of this step (named under "Do not read").

Stop and tell the owner, too, if the blank commit below is still blank. A twin made by someone
who has seen the other build, or the cases that will judge it, is not a twin.

## Who is asking, and why

The owner is rebuilding Verity, his desktop publishing program, part by part, in a repository
called `verity-rebuild`. The text engine turns a paragraph into lines. It is two parts: the
measurer, which reads fonts and makes pieces, and the **breaker**, which chooses where the
lines break, in whole numbers, and never sees a letter. Numbers already holds the two
operations the breaker needs: `line::badness` and `line::share_by_weights`.

This hand-off builds the breaker's first part: a new crate, its pieces and its request, the
join to schemes with its declaration, the Exact scheme, first fit, the answer and the
refusals. The whole-paragraph search comes in a second hand-off.

A Claude builder builds the same parts now, from the same texts, apart. A case writer writes
cases from the brief, and a checker is written that tries every set of breaks on small
paragraphs; neither has seen either build. The cases and the checker are then run against
both builds, through the public interface only, and the two builds are compared on seeded
inputs by answer, refusal and finding. **Both builds are kept** (W1, ruled 2026-12-19 as debt
to revisit). A difference is a fault in one build, a faulty case, or a question the brief did
not answer. A build that meets the interface exactly can be compared; one that does not
cannot. Whoever writes one build sits out the review of the other.

## Where you work

Your own worktree, and only there:
`C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\breaker-twin`, on the branch
`breaker-twin`, one commit after `57de4fd` (that last commit only writes this line;
`git log -2` in your worktree must show `57de4fd` second). Open Codex in that folder. It has its own
build folder.

Do not read or write the main checkout, the worktrees `breaker-build`, `breaker-cases` and
`breaker-checker`, or any other Verity folder. Never read the old Verity repositories or look
for them.

The guards in `docs/handoffs/GUARDS_FOR_CHATGPT.md` apply to you; their files are in this
worktree under `.codex/`. The owner trusts them through `/hooks` before you start; until he
has, they do nothing. Do not edit them. They do not stop you opening the other worktrees, so
keeping out of those is yours to do. A fresh worktree has no build of the gate's guard; the
owner builds it before you start. If `cargo xtask` says the guard is missing, do not work round
it. Stop and tell the owner.

## What to read first, in the worktree

- `docs/BUILD_GUIDE.md`: section 2, the words, all of it; rules F1 to F3, N2, N3, S3, S7; the
  H rules (H7 to H14 above all); the X rules; B5 to B8. Labels say what is ruled.
- `docs/CODE_STANDARD.md`, all of it.
- `docs/AGENT_ROSTER.md`: section 2, and W1.
- `docs/briefs/TEXT_ENGINE_BRIEF.md` ("the brief"): sections 3, 4, 4a, 5, 6, 7, 9a and 10.
  **It is the contract.** Where the task list and the brief differ, build the brief's reading
  and write the difference down.
- The task list: sections 1 to 4 whole (4.4 is the walk both builds must follow, so that they
  stop at the same point), section 5's tasks T17 to T29 and T32, section 7 and section 8.
- `docs/plans/BREAKER_LAYERING_2026-12-20.md` ("the layering").
- `docs/WORDS.md`, to check names.
- `crates/numbers/`: its public items (`maps/ITEMS.md` lists them) and `src/line.rs`, the two
  operations you call. Read `crates/numbers/tests/cases/build_failure_cases.rs` for how a test
  that starts a build of its own clears inherited compiler flags.

## Do not read

These are in your worktree because they are on `main`. Reading one would make two builds one:

- `docs/handoffs/BREAKER_BUILDER.md`, `BREAKER_CASE_WRITER.md` and `BREAKER_CHECKER.md`;
- `docs/reviews/`, every file in it;
- the other three worktrees, and the main checkout.

Nothing on `main` describes a build of the breaker, because none exists. If you find any text
that does (code, notes, a case, a finding), stop, say where, and read no further.

## The interface you must meet exactly

From the task list, section 4.1, as revised after task T7 on 2026-12-20. Add no other public
item. Every type derives `Debug`; `Clone`, `Copy`, `PartialEq` and `Eq` where they mean
something; `Charge`, `Score`, `Class`, `Cost` and `Memory` also `Ord`. Where `#[must_use]` may
go is under "Lints the stub met", below.

```rust
// crates/breaker/Cargo.toml
//   [package] name = "verity-breaker"
//   [dependencies] verity-numbers = { path = "../numbers" }
//   [lints] workspace = true

// crates/breaker/src/lib.rs
#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]
pub mod answer;
pub mod exact;
pub mod piece;
pub mod refusal;
pub mod scheme;
mod limits;
mod search; // search/line.rs, search/first_fit.rs, search/whole_paragraph.rs
mod set;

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

The published names, exactly: methods `first_fit` and `whole_paragraph`; fallback reasons
`fell_back_out_of_budget` and `fell_back_no_legal_answer`; findings `last_resort_break` and
`overrun` (ruled 2026-12-19); refusals `width_range`, `piece_range`, `no_widths`,
`setting_range`, `scheme_range` and `step_differs`, all ruled 2026-12-20: `piece_range` in the
owner's words "yes, rule piece_range, but tech debt it" (`docs/TECH_DEBT.md`, "A fifth refusal,
`piece_range`, was ruled when the orders were written"), and `step_differs` in his words "yes,
rule step_differs, but tech debt it" (`docs/TECH_DEBT.md`, "A sixth refusal, `step_differs`,
guards against a fault that cannot yet happen"). A Numbers
refusal keeps its own name. The refusals' sentences are the owner's to word: write one short
plain sentence each, say in your report that they are proposed, and let no check of yours pin
their wording.

**Units.** `Score`, `Charge` and `Cost` are whole counts on the scheme's own scale. Under Exact
a `Score` counts hundredths of a badness, so 10,000.00 is `Score(1_000_000)`; a `Charge` counts
a charge as the settings state it, so 3,000 is `Charge(3_000)`; and a `Cost` counts
ten-thousandths, so a line's cost is (100 x line charge + score) squared, and a charge c adds
10,000 x c.

**The step** (the lead's reading of the owner's ruling, not his words). Guide section 2 rules
that a declaration states "its name, the size of its step and the ranges of its numbers". One
scaled point is 3,175/4,096 of a guide unit, so a whole count of units cannot state TeX's step;
the step is an exact `Ratio` of guide units, above nought. The request states the step its
numbers are counted in, and `break_paragraph` refuses a request whose step differs from its
scheme's declared step, by `step_differs` (ruled; above). With Exact alone every step is one
unit, so the refusal guards against a fault that cannot yet happen. The answer's numbers are
counted in the request's step, so the answer carries no step of its own.

**The memory bound** (the brief, section 4a: "optionally, a bound on how much a difference in
memory can change any later cost, so the search may safely thin its candidates"; the scoring
paper, D15). `most_memory_difference` states it, as a cost. `None` means no thinning beyond
what is proved. In this milestone the search thins by no bound, whatever is declared: it only
checks that a bound given is not below nought (`scheme_range`). Thinning comes with the TeX
scheme.

**Enums that will grow.** `Settable`, `FallbackRun`, `TieOrder`, `Method`, `FallbackReason` and
`Finding` will gain variants with the TeX scheme and later steps (the task list, section 9). None
is marked `#[non_exhaustive]`: Verity is one workspace, so when a variant is added the compiler
should stop at every match in every crate, which is the code standard's honest-match guard, and a
`_` arm that silently takes a new variant is worse (the lead's decision, a build choice and not a
ruling).

**Lints the stub met** (task T7). Every public item, field and variant needs a one-line doc
comment (`missing_docs` is denied). A function takes at most four arguments. No unchecked
arithmetic: `+=`, `+`, `*` and the like on plain numbers fail `arithmetic_side_effects`, so use
checked forms. Nesting is limited to three levels. `#[must_use]` may sit on `Answer` and on
plain readers. It must not be put on `break_paragraph`, `Request::new`, `Exact::new`,
`Scheme::score` or `Line::places` (clippy's `double_must_use`). Each private module needs an
item that is used.

**Amended by addendum 1, 2026-12-20** (`docs/handoffs/BREAKER_ADDENDUM_1.md`; the lead's readings,
not the owner's words). `glue_pieces` counts the glue pieces on the line, leaving out the glue that
takes no room (reading 12); the standing give is not counted, and glue before the last tab is.
`is_set_at_natural_width` is asked once for each line of the answer, after the breaks are chosen,
and is not counted as work. Exact answers yes exactly when the line ends at the paragraph's end,
field 12 is free, and the shortfall is above nought.

`Line::places()` holds one place for each piece from `first()` up to and including the break point
the line ends at (to the last piece, at the paragraph's end), then one for where the line ends.
Each is a `Place`, natural length and shared room, as reading 16 says (amended by addendum 2,
2026-12-20).

## The readings this hand-off fixes

The documents leave these points open. The four orders of this step use the same readings, so
the two builds, the cases and the checker agree. They are the planner's readings, not the
owner's; the lead confirmed them before this hand-off was given out. Build each as written,
and mark each in a comment as a reading, briefly.

1. **A request asking for the whole paragraph, in this build.** The search is not built yet.
   Answer it as the fallback will when the search cannot finish: first fit from the
   paragraph's start, method `first_fit`, fallback reason `fell_back_out_of_budget`. The
   second hand-off replaces this. No case pins it.
2. **The author's own first fit and the work limit.** First fit chosen by the author counts its
   work and never falls back (the task list, 4.4). Read: the limit never stops it; it finishes,
   and `work()` reports what it did.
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
5. **A tab with an interval of nought** is accepted (A2's range starts at nought) and moves
   nothing: it takes no room. Every loop over tab stops must end.
6. **A lone word, for scoring** (decision 58; reading 2.5.2): a line with no glue that takes room,
   no give at all, and a shortfall above nought. It can be set; its score is the worst the settings
   allow (10,000.00 when field 4 is none, else the badness of field 4's strain); its class is very
   loose; it is set at its natural width. Under Exact, "no glue that takes room" is `glue_pieces`
   of nought (amended by addendum 1, 2026-12-20).
7. **A lone last word, for the charge of field 11** (whether a paragraph's only line pays it is held
   for the owner, amended by addendum 3, 2026-12-20): the paragraph's last line holds no glue
   that takes room. The charge applies whether the last line is free or judged.
   Under Exact that is `glue_pieces` of nought (amended by addendum 1, 2026-12-20).
8. **A free last line that falls short** is set at its natural width, so its spacing is natural:
   badness nought, class normal (reading 2.5.3, which the brief's figure 64,128.76 follows). One
   that must be squeezed is judged like any other line. The search sets it so because Exact answers
   yes to `is_set_at_natural_width` (amended by addendum 1, 2026-12-20).
9. **A line with no give, a shortfall above nought and some glue** (glue that cannot stretch)
   cannot be set in the try. If first fit keeps it, its score is 10,000.00 and its class very
   loose.
   "Some glue" is `glue_pieces` above nought (amended by addendum 1, 2026-12-20).
10. **Setting a line.** A line whose shortfall is nought, or whose weights are all nought, is
    set at its natural width: sharing is never asked with every weight nought, since Numbers
    refuses that as `no_weight`.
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
    fit as in the whole-paragraph search (the task list, 4.4, step 4).
14. **When the room ends** belongs to the second hand-off (task T29). In this build first fit
    sets lines while real slots remain and then stops; `rest()` names the first piece not
    placed, or is `None` when every piece was placed. No case pins it in this hand-off.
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
23. **The first-fit walk counts every end in one pass** (amended by addendum 2, 2026-12-20; for the
    two builders). From the first end after a line's first box, the walk visits in text order each
    end the try allows, each last-resort end and the paragraph's end, one unit of work each, until
    the proved stop or the paragraph's end. Step 4 of the walk takes its last-resort end or its
    overrun from the ends already measured, at no further work.
24. **A line holding a tab** (amended by addendum 2, 2026-12-20; for the two builders). An end
    whose line holds a tab before it costs its one unit, and one more for each piece from the
    line's first piece up to and including the end's break point (the last piece, at the
    paragraph's end).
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

## What to build

The parts of the task list's T18 to T24, in that order, in your worktree only. Each is done
when the Quick gate passes.

- **T18. The crate and its row.** The workspace `Cargo.toml` members gain `crates/breaker`;
  `crates/breaker/Cargo.toml`; `src/lib.rs` with its modules; `src/refusal.rs`. In
  `xtask/src/parts.rs`, `TEXT_ENGINE` (`verity-text-engine`) becomes `BREAKER`
  (`verity-breaker`) with `may_use: &[NUMBERS]`, and the breaker joins `ALONE_IN_TESTS`. The
  `xtask` cases that name `verity-text-engine` change with it, each keeping its meaning:
  `xtask/tests/cases.rs` lines 101-103, 120-122 and 144-150, and
  `xtask/tests/cases/test_use_cases.rs` lines 86-95 (the host may not use the breaker yet).
  Add cases that the breaker may use Numbers, may not use Document, and that its tests may not
  use the stand-in. Change no other row. Do not edit the guide; the lead writes its row.
- **T19. `piece.rs`:** the pieces and the request's checked maker, every range of A2 checked
  once, the letter give held at nought, in the order of reading 3.
- **T20. `scheme.rs`:** the join, its types and the trait, with no search.
- **T21. `exact.rs`:** Exact's checked maker and its twelve answers, using `line::badness`,
  with the readings of the task list's 2.5 and of this hand-off. Exact's one try allows
  `Space` and `TypedHyphen`; it remembers only the last line's class (A1).
- **T22. `search/line.rs` and `limits.rs`:** the line facts from the running sums, the glue
  that takes no room, the tab's scan, the ranges checked before asking, the count of work, as
  the task list's 4.4.
- **T23. `search/first_fit.rs`, `answer.rs` and the way in:** first fit as 4.4, with its
  costs, its findings, the method `first_fit`, the checks the way in makes before any work
  (reading 3), and reading 1.
- **T24. `set.rs`:** setting a chosen line by `line::share_by_weights` under `line_place`, as
  4.4 and reading 10.

Write no whole-paragraph search. `search/whole_paragraph.rs` is not made in this hand-off.

## Rules that bind you

- **Whole numbers only.** No `f32` or `f64`, no doubles of any kind (F1, F2). Every
  conversion between number types is named and checked (H5).
- **Numbers and nothing else.** The crate uses `verity-numbers` and the standard library. No
  outside code, in the build or its tests (H8, H14).
- **No panics.** No `unwrap`, `expect`, `panic`, indexing or `as`. Errors are values, in the
  crate's one error type (H7). Every loop ends, and you can say why.
- **Every rounding is named** (N3). The only roundings are Numbers' own: `line_badness`
  inside `line::badness`, and `line_place` inside `line::share_by_weights`. Say in a comment
  where each is taken.
- Files of about 400 code lines at most, functions at most 60 (H9); one subject per file. If a
  file must be longer, say so in your report; do not split it in secret.
- No leftover to-do notes, debug prints or dead code (H12). No code for later.

## Comments, names and "Used by" lines

- The owner rewrites every comment himself. So each comment is true, plain and short: what the
  item does, what it promises, how it can fail (`# Errors` on every function that returns a
  `Result`). Do not copy the wording of Numbers' line comments; their form is a model, not
  their words.
- **"Used by" lines are the owner's study map.** Every public item has one. Each must be
  accurate and complete: every caller in the workspace by file, tests included, and "none
  outside the crate yet" where that is so. Check each one against the code with a search
  before you report. Never drop one.
- **Every name is made of guide words used as defined** (H10), test helpers included. Check
  each name against guide section 2 and `docs/WORDS.md` before you use it. The last step's
  helpers had to be renamed for using "class", "answer", "record" and "position" in a second
  sense. Here "position" is a place in the text, "place" is along a line, "slot" is where a
  line may stand, and "class", "answer", "finding", "start" and "try" each have one ruled
  meaning. Do not invent a word. List every name you made from a word not in section 2.

## Your own checks

They go in `crates/breaker/tests/cases/build_cases.rs`, taken in by a new
`crates/breaker/tests/cases.rs` that holds only that module's line. Write no other test file:
the rest of `tests/` is the case writer's. Check through the public interface. A fault planter
will plant, among others, **checks moved before or after one another and loops cut short**.
Write your checks so that a check moved, or a loop stopped early, fails one of them. A test
that starts a build of its own clears inherited compiler flags, as `build_failure_cases.rs`
does.

**If you have to decide something the brief, the task list and this hand-off do not settle,
you do not decide it.** Stop that point. Write the question down in plain words with what the
documents say near it. Build nothing past it that depends on it, or build the plainest reading
and mark it clearly in your report; then carry on. The question goes to the owner. Do not
choose in secret. A fault that no input can tell apart from the right code is recorded and put
to the owner; it is never worked round by bending the code.

## How to check

After each task: `cargo build -p verity-breaker`; `cargo clippy -p verity-breaker
--all-targets -- -D warnings`; `cargo fmt --check`; `cargo nextest run -p verity-breaker`; and
for T18 also `cargo nextest run -p xtask`. The Quick gate needs new files known to git (B8):
run `git add` on each new file. That is staging, not a commit. If a guard blocks it, stop and
tell the owner. Then `cargo xtask maps` and `cargo xtask gate quick`, and read its exit code.
The gate decides; you do not. Do not run the Full gate.

## What you must not do

Do not commit, merge, push or change history (roster A7: only the lead does, on the owner's
word, and your guard blocks it). Leave your work **uncommitted in the worktree** on the branch
`breaker-twin`. Do not edit the guide, the standard, the roster, the brief, the task list, the
layering or the guards. Do not add outside code. Do not read the other worktrees. Do not tell
anyone a gate result you did not run (A4): if you cannot run a check, say so and stop.

## What to give back

Write `docs/plans/BREAKER_TWIN_REPORT.md` in your worktree, and paste its text to the owner:

- the branch `breaker-twin` and the commit it stands on, with the work left uncommitted, and
  every file you changed or added;
- **the Quick gate's result as the gate printed it,** quoted and not summarised, with its exit
  code, after each of T18 to T24;
- every question the documents did not answer, each with the reading you built or "not built";
- every place the task list and the brief differed, and what you built;
- every name made from a word not in guide section 2;
- anything you could not build as written, and what you did not check.

Nothing about how you reasoned. You propose; the gate decides. Do not call the work done,
correct or safe.
