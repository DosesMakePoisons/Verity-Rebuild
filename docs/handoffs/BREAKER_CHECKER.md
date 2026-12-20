# Order: the checker that tries every set of breaks

**For the writer of the checker, at high effort. Roster rule W1, ruled by the owner on
2026-12-20: "The checker is written by the most capable model available." The model chosen:
the most capable model the lead can start, as a fresh agent that is not the lead. Written
2026-12-20 by the
planner, on the lead's order, from the owner's word: "yes, remove all four worktrees, then
start the breaker's orders." You do task T11 of
`docs/plans/BREAKER_MILESTONE_1_TASKS_2026-12-20.md` ("the task list"), the checker (step
BK).** Revised the same day by the planner, on the lead's order: the refusal `piece_range`, the
step in the request, the units, and what you are told of the builds.

## Stop first: who may do this

**The lead's reading of the ruling, not the owner's words:** the checker is written by a fresh
agent that is not the lead, working from the brief alone, and seeing neither build. So stop,
and tell the owner at once, if any of these is true of this conversation:

- it is the lead's conversation, or it built either copy of the breaker, or it wrote the
  breaker's cases;
- it wrote or reviewed the text engine brief, the breaker's layering, its task list or these
  orders;
- it has seen the worktrees `breaker-build`, `breaker-twin` or `breaker-cases`, any file from
  them, or the other three orders of this step (named under "What you may not read").

Stop too if a blank above or below is still blank. Whichever family you are, you share it with
one of the two builders. Your guards are your own: you see neither build, you work from the
brief, and a person checks your worked examples (X7).

## Who is asking, and why

The owner is rebuilding Verity, his desktop publishing program, part by part, in a repository
called `verity-rebuild`. The **breaker** chooses where a paragraph's lines break, in whole
numbers. A scheme judges each line; the first scheme is called Exact. The breaker's search
and its Exact scheme are built twice, once by each model family, apart (roster W1). Both
builds are kept. They must agree on every case before the first rules number is frozen.

Two builds that agree can still share one misreading. So W1 also asks for a checker: a simple
program that, for a small paragraph, tries **every** set of breaks, costs each by its own
reading of Exact, and finds the true cheapest. Both builds are then tested against it. Its
worth is that it is simple and that it shares nothing with the builds but the brief. A clever
checker, or one that borrows the builds' design, proves nothing.

## Where you work

Your own worktree, and only there:
`C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\breaker-checker`, on the branch
`breaker-checker`, one commit after `57de4fd` (that last commit only writes this line;
`git log -2` must show `57de4fd` second). It has its own build folder. A fresh worktree has
no build of the
gate's guard; the owner builds it before you start. If `cargo xtask` says it is missing, stop
and tell the owner. If you are a ChatGPT model, the guards of
`docs/handoffs/GUARDS_FOR_CHATGPT.md` apply, under `.codex/`, once the owner has trusted them.
Never read the old Verity repositories, and do not look for them.

A hook may refuse the first `Write` of each new file until you state who uses it, that no
duplicate exists, its format, and the instruction that asked for it. Say: the breaker's test
program uses it; no file of that name exists; Rust (or the `.cases` table form); the owner's
word "yes, remove all four worktrees, then start the breaker's orders" (task T11).

## What you may read, and what you may not

"From the brief alone" is read by the planner, for the lead to confirm, as: the brief, the
rulings and readings the brief owes but has not yet taken in, the examples it cites, and the
plain data types copied below.

- **Read:** `docs/BUILD_GUIDE.md` (section 2 whole; F1, N3, H10; X1, X2, X4, X5, X7, X12);
  `docs/CODE_STANDARD.md` (sections 3, 5, 7 and 8); `docs/AGENT_ROSTER.md`, W1;
  `docs/briefs/TEXT_ENGINE_BRIEF.md` ("the brief"), sections 3, 4, 4a, 5, 6 and 10; the task
  list's **section 2 only** (the owner's rulings of 2026-12-20, A1 to A5, and the readings of
  2.5, which the brief has not yet taken in, task T3);
  `docs/plans/TEXT_ENGINE_PLAN_2026-12-19.md`, **section 2.6 only** (examples A to E);
  `docs/WORDS.md`; `maps/ITEMS.md`, for Numbers' public items; `crates/numbers/tests/`, for
  the form of cases and `.cases` tables.
- **Do not read:** the task list outside section 2; `docs/plans/BREAKER_LAYERING_2026-12-20.md`;
  `docs/plans/CONSOLIDATED_PLAN_2026-12-19.md`; `docs/plans/SCORING_SCHEMES_ON_PAPER_2026-12-19.md`;
  the rest of `TEXT_ENGINE_PLAN_2026-12-19.md`; `docs/handoffs/BREAKER_BUILDER.md`,
  `BREAKER_TWIN_BUILDER.md` and `BREAKER_CASE_WRITER.md`; `docs/reviews/`;
  `crates/numbers/src/`; every worktree but yours, and the main checkout. These hold the
  search's design or a build's; reading them would make the checker share it.

## What the checker shares with the builds, and what it is told

- **No code.** It never calls a function of `verity_breaker`: not `Request::new`, not
  `Exact`, not `break_paragraph`, not the `Scheme` trait. It reads only the plain data of
  `RequestParts` and `ExactFields`.
- **What a correct answer is.** For a given set of breaks: each line's cost and the paragraph's
  total, under the Exact scheme's ruled rules and the readings below. For the cheapest: the set
  with the lowest total among the sets whose every line Exact's one try can set, ties settled
  by the Exact tie order. That is all you are told. How the builds find their answer is theirs,
  and this order does not say.
- **How the checker reaches it:** it lists every set of breaks among the break points Exact's
  one try allows, builds each set's lines, and costs each line from its own pieces, straight
  from the list. It compares whole sets only.

The one thing it shares, by T11's own words, is Numbers' badness: `line::badness`. It may use
`verity_numbers` and the standard library, and nothing else (H14). No `f32` or `f64`.

## How small "small" is

With `n` break points of the kinds the try allows, there are 2^n sets (the paragraph's end is
always a break). Costing every set in full judges 2^(n-1) x (n+2) lines in all:

| `n` | Sets | Lines judged |
|---|---|---|
| 8 | 256 | 1,280 |
| 10 | 1,024 | 6,144 |
| 12 | 4,096 | 28,672 |
| 14 | 16,384 | 131,072 |
| 16 | 65,536 | 589,824 |
| 18 | 262,144 | 2,621,440 |
| 20 | 1,048,576 | 11,534,336 |

One line judged is a sum over its pieces, one exact ratio, one call of `line::badness` and a
few 128-bit products. **The planner's estimate, not measured:** one to two microseconds in a
debug build on this machine. Then 12 break points take about 0.03 to 0.06 seconds, 16 about 0.6
to 1.2, 18 about 2.6 to 5.2, near the six seconds `.config/nextest.toml` gives a Record test
(the one time limit on a test on file), and 20 about 12 to 23, past it. Hence:

- **at most 16** break points the try allows, anywhere: past that `cheapest_set` refuses with
  `TooManyBreakPoints`;
- **at most 12** in any case the Full gate runs, whose budget is 60 seconds for the whole
  workspace;
- the checker's whole work in one gate run held to about a million lines judged.

**Time it.** Run your worked examples and a paragraph of 12 and of 16 break points in a debug
build, in the scratch project below, and report the seconds. The lead sets the caps from that.

## The interface it must meet exactly

It is test code: `crates/breaker/tests/cases/checker.rs`, a module of the breaker's one test
program. The case writer, who does not see your file, calls it through exactly this:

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

Derive `Debug`, `Clone`, `PartialEq` and `Eq` on its types, `Copy` where it means something.
`ends` lists the break points the lines end at, by index, in order; the last line always ends
at the paragraph's end. `cost_of_set` takes an end of any kind of break point, and marks a
line the try could not set. `cheapest_set` considers sets of `Space` and `TypedHyphen` break
points only (A1: Exact's one try; last-resort breaks belong to the fallback alone), and among
sets whose every line is settable returns the cheapest by the tie order. With `NoMoreRoom` it
reckons the paragraph as if the last width repeated, and gives every line.

It refuses with `OutsideItsReading` every input a build refuses, or that its reading does not
cover, and its method note lists each: a step that is not one guide unit; a line's width, or
any width, stretch, shrink, break point's `adds` or tab interval a piece or a standing give
carries, outside nought to 2^37 units; a break point's charge outside nought to 1,000,000
(Exact's range, ruling A2); a field of `ExactFields` outside its range (ruling A3); a letter
give that is not nought; and a stretch of infinite order that is not nought. A line whose
shortfall or give passes 2^37 in size is past Exact's ranges, and the brief rules such a line
out on its own (section 4): `cost_of_set` refuses a set holding one, and `cheapest_set` counts
such a set as not legal.

**Units.** `Score`, `Charge` and `Cost` are whole counts on the scheme's own scale. Under Exact
a `Score` counts hundredths of a badness, so 10,000.00 is `Score(1_000_000)`; a `Charge` counts
a charge as the settings state it, so 3,000 is `Charge(3_000)`; and a `Cost` counts
ten-thousandths, so a line's cost is (100 x line charge + score) squared, and a charge c adds
10,000 x c. The checker's costs are `i128` counts of the same ten-thousandths, so a build's
total compares with it directly.

The plain data types it reads, from the task list's section 4.1 (the input side only):

```rust
// verity_breaker::piece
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
    pub step: Ratio,                      // the checker takes one guide unit only
    pub pieces: Vec<Piece>,
    pub widths: Vec<Width>,
    pub after: AfterWidths,
    pub tab_every: Length,
    pub way_of_searching: WayOfSearching, // the checker ignores it
    pub work_limit: u64,                  // the checker ignores it
}

// verity_breaker::exact
pub struct ExactFields {
    pub loosest: Option<Ratio>,  // field 4
    pub line_charge: i64,        // field 9
    pub uneven_neighbours: i64,  // field 10
    pub lone_last_word: i64,     // field 11
    pub last_line: LastLine,     // field 12
}
pub enum LastLine { Free, Judged }
```

`Length` and `Ratio` are Numbers' (`verity_numbers::length`, `verity_numbers::ratio`). The
type `Request`, made from these parts, is the guide's request, ruled 2026-12-20: "what the
breaker is asked for one paragraph: its pieces, the widths of its lines and the settings the
search reads. The scheme is handed over beside it."

## The reading of Exact it is held to

From the brief (sections 4, 4a, 5 and 6) and the rulings of the task list's section 2. Write
each in your method note in your own words, with where it comes from.

- **A line.** Its width is the list's width for its slot, the last width once the list runs
  out. Its natural width is its boxes, its glue's natural widths, its tabs' advances, its
  standing give's natural width, and what its break point adds if the line ends there. Its
  shortfall is the width less the natural width. Its give is its glue's stretch and the
  standing give's when the shortfall is above nought, their shrink when below. Its strain is
  the shortfall over the give, an exact ratio.
- **Can it be set** in the one try: when its strain is from minus one up to field 4's strain
  (no upper end when field 4 is none), both ends included; and the lines without give by the
  readings below.
- **Its badness:** `line::badness` of the strain. **Its class**, on the strain itself: normal
  from -1/2 to 1/2, both included; loose above 1/2 up to 1, so 1 is loose; very loose above
  1; tight below -1/2.
- **Its cost:** (100 x line charge + its badness in hundredths), squared, in ten-thousandths;
  plus its break point's own charge, not squared (nought at the paragraph's end); plus the
  uneven-neighbours charge when its class and the line before's are more than one class apart,
  in the order tight, normal, loose, very loose (none on line one: no class before it); plus
  the lone-last-word charge on the last line, by reading 7. A charge c adds 10,000 x c, as the
  units above say. The total is the sum of the lines.
- **The last line** is the one that ends at the paragraph's end. Free (field 12): see reading
  8. Judged: like any other line.
- **Tabs** (ruling A5): a tab moves to the first stop strictly after where it starts, stops
  every `tab_every` from the line's start; glue before the last tab on a line neither
  stretches nor shrinks.
- **The tie order** (decision 29, ruled for Exact): the lower total wins; then fewer lines;
  then, at the first line end where they differ, the set that breaks later in the text; then
  (slots left empty are not in this build) the kind of break, a space before a typed hyphen
  before an added hyphen before a last-resort break.

The readings below are the planner's, for the lead to confirm; the numbers are those of the
builders' and the case writer's orders, which use the same readings. Reading 15 is the
checker's alone in this round; the builders meet it in their second order.

5. **A tab with an interval of nought** takes no room.
6. **A lone word, for scoring:** a line with no glue that takes room, no give at all, and a
   shortfall above nought. It can be set; its score is the worst the settings allow
   (10,000.00 when field 4 is none, else the badness of field 4's strain); its class is very
   loose.
7. **A lone last word, for the charge of field 11** (whether a paragraph's only line pays it is held
   for the owner, amended by addendum 3, 2026-12-20): the paragraph's last line holds no glue
   that takes room. The charge applies whether the last line is free or judged.
8. **A free last line that falls short** is set at its natural width: badness nought, class
   normal (reading 2.5.3; the brief's figure 64,128.76 follows it). One that must be squeezed
   is judged like any other line.
9. **A line with no give, a shortfall above nought and some glue** cannot be set in the try. Costed
   anyway, by `cost_of_set`, its score is 10,000.00 and its class very loose.
12. **The glue that takes no room** at a taken break: every glue piece in the unbroken run of
    glue and break points just before the break, and every glue piece after it up to the first
    box or tab.
15. **"Later in the text."** A break point's position is the count of pieces before it that
    are not break points, so break points with only break points between them share one
    position. Step 3 compares positions; step 5 then compares kinds; two break points of one
    kind at one position are settled by the later in the list.

Amended by addendum 1, 2026-12-20 (`docs/handoffs/BREAKER_ADDENDUM_1.md`): nothing changes in
these readings, nor in your interface. Amended by addendum 2, 2026-12-20
(`docs/handoffs/BREAKER_ADDENDUM_2.md`): nothing changes either; your class order and the charge
of nought at the paragraph's end already stand above.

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

**Two changes to your checker** (amended by addendum 3, 2026-12-20): with no widths and "no more
room", give a set of no lines and a total of nought, not a refusal; and refuse with `NotASet` a set
holding a line with no box, other than the empty paragraph's one line. Keep 2,600 for the box 9
case and your headline fields for now, marked as held.

Anything else the brief leaves open, you do not decide alone: write the question down with
what the brief says near it, give the checker the plainest reading, mark it in the code and
the note, and report it. A difference between the checker and a build that no input can show
is recorded and put to the owner, never worked round.

## What to write

In your worktree, inside `crates/breaker/tests/` only (the crate itself is not there):

- `tests/cases/checker.rs`: the checker, with the interface above;
- `tests/cases/checker_cases.rs` and `tests/fixtures/checker.cases`: the checker's own cases,
  each row a worked example with its expected lines and costs, each naming its rule (X4), and
  every failure named (X2);
- `docs/proofs/BREAKER_CHECKER_NOTES.md`: the method note (below).

**The worked examples it must reproduce,** each worked by hand first (X7):

- examples A and B of `TEXT_ENGINE_PLAN_2026-12-19.md`, section 2.6, each as a one-line paragraph
  with the last line judged (free, it would cost the square of the line charge, 100): 506.25 and
  365.1921, and B's line that cannot be set;
- example C: first fit's lines a b c / d e f / g h i at 2,697,443.3738 by `cost_of_set`, and
  the cheapest, a b c d / e f g h / i, at 11,812.6738;
- example D: 101,258,196.0369 for the first-fit lines, the cheapest at 9,930.133, and the next
  best at 1,058,602.2869;
- example E's spaces-only line (badness 2,700.00; cost 7,344,100); its letter give is outside
  this build's reading, so that half is refused, and the note says so;
- the brief's compulsory cases that need no search of the builds: the box 9, the hyphen of 2 and
  the box 1 in a line 10 wide; the one line of room with words 6, 3 and 3 and spaces of 1, under
  the review's numbers (368.96 and 2,700), the headline's (68.45) and the body's (64,128.76,
  exactly 64,128.7616, against 2,700), each set of numbers given as standing gives; a very loose
  first line charged nothing for a line before it; a line with no give that fits exactly; and each
  step of the tie order this build can reach (1, 2, 3 and 5).

**How it is written.** Plain and slow is right: the code a person can check by eye beats the
code that runs fast. One subject; files of about 400 code lines, functions at most 60 (H9). No
`unwrap`, `panic`, indexing or `as`; every conversion named and checked. Every loop ends.
Comments true, plain and short; the owner rewrites them. **Names are guide words used as
defined** (H10), helpers included: the last step's helpers had to be renamed for using
"class", "answer", "record" and "position" in a second sense. "Answer" is the breaker's word,
so the checker's result is a set, not an answer. Check each name against guide section 2 and
`docs/WORDS.md`, and list every name made from a word not in section 2 ("checker" is the
roster's word). A control (a row made wrong on purpose, to show a check can fail) is wrong in
exactly one way, every other number true. A label or comment on any draw says what the draw
really is.

## What you can run

The file cannot compile in your worktree, since the crate is not there. So prove it in a
scratch project **outside every repository**: a small crate named `verity-breaker` that holds
only the plain data types above, typed from this order, with no functions; it depends on your
worktree's `crates/numbers` by path. Your two files are taken in by `#[path]`, unchanged, under
the workspace's lint list (copy `[workspace.lints]` from the root `Cargo.toml`). Run its cases
and the timings there, in a debug build. Say exactly what you ran and what it showed. In the
worktree, run `cargo fmt --check` on what you can and `typos` on your files. Do not run the
gates there. If you cannot run something, say so and stop on that point (A4).

## What you must not do

**Roster A7: no agent commits, merges or pushes.** Leave your work uncommitted in the
worktree on the branch `breaker-checker`. Do not edit the guide, the standard, the brief, the
task list, the hooks, or anything outside your three files. Do not read the other worktrees.
Do not call the checker right, done or safe; you propose, and the gate decides (A1).

## What to give back

- **The three files,** with their paths.
- **The method note,** `docs/proofs/BREAKER_CHECKER_NOTES.md`, for a person to review before
  the checker is trusted (X7): its reading of Exact, rule by rule, with where each comes from;
  every worked example in exact fractions; what is outside its reading; and the timings.
- **What you ran,** quoted as the tools printed it, and the seconds each timing took.
- Every question the brief did not answer, with the plainest reading you gave the checker.
- Every name made from a word not in guide section 2.
- What you could not run, and what you did not check.
