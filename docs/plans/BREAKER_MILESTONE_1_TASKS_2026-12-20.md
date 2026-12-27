# The breaker: the plan and the task list to Milestone 1

**Written 2026-12-20 by the planner, on the lead's order, from the owner's word of that day: "Okay
let's work on getting our type there ready then".** His standing aim for this code: "We are looking
for the most economical and efficient, yet dynamic and open way to layer and scaffold all of this
code." This is the roster's plan and task list (W2) for the breaker and the steps that take it into
the window. Everything here is proposed, except what is quoted as ruled. Nothing was built,
compiled, run or timed. No gate and no git command was run. The names were brought in line the
same day with the words the owner ruled then (guide section 2): `Request` (once `Question`), the
standing give (once the background), `LineFacts` (once `Facts`) and the short refusal spellings;
section 4's other renames follow the word keeper's read. Later that day, on the lead's order, the
planner renamed `Range<T>` to `DeclaredRange<T>`, since `Range` is also a common type of Rust's
own library; used fallback only in its ruled sense; and made T48 agree with A4. Later still,
on the lead's order, the planner revised the interface after the stub of task T7 and the walk of
task T9 (sections 4.3 and 9), took in the owner's ruling of `piece_range` (A4), and ran the
agreement check again (section 8.4).

It is for the builder and the twin builder, the case writers, the fault planter, the word keeper,
the clarity reader, the finding checker, the record keeper, the lead and the owner.

Short names: "the brief" is `docs/briefs/TEXT_ENGINE_BRIEF.md`, draft 7; "the plan" is
`docs/plans/CONSOLIDATED_PLAN_2026-12-19.md`, revision 2; "the layering" is
`docs/plans/BREAKER_LAYERING_2026-12-20.md`; "the scoring paper" is
`docs/plans/SCORING_SCHEMES_ON_PAPER_2026-12-19.md`; "the amendments" is
`docs/briefs/GUIDE_AND_ROSTER_AMENDMENTS_DRAFT_2026-12-19.md`, and "entry 11" is its entry 11;
"the Numbers list" is `docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`; "3.9" is section
3.9 of `docs/briefs/NUMBERS_BRIEF.md`. "Decision N" is the brief's decision N; "merged N" is the
plan's. "The window" is the Windows host, `desktop/`, crate `verity-c11`.

**What this writer read.** The guide, the standard, the roster, the brief whole, the plan, the
layering, the scoring paper's sections D and E, the Numbers list, the twin notes,
`docs/TECH_DEBT.md` (its entries of December 19 and 20), the amendments, the alpha hand-off,
`xtask/src/parts.rs` and
its tests, and, on the lead's order, the window's engine (`desktop/src/font.rs`,
`font/composition.rs`, `font/composition/breaks.rs`, part of `font/raster.rs`) and
`crates/text-seam/src/flow.rs`. The roster's planner row names only the guide, the standard and
the brief; the lead's order went beyond it, and the lead should say whether that stands.

**Where the first step stands.** B1a, the two Numbers operations, is built twice and compared, one
build kept, faults planted, in the other family's review, and not on `main`. This plan assumes it
lands as 3.9 states it: `line::badness(Ratio) -> Result<Rounded<Decimal>, Refusal>` and
`line::share_by_weights(Length, &[i64]) -> Result<Vec<Rounded<Length>>, Refusal>`.

---

## 1. What Milestone 1 is, in plain words

### 1.1 What a person at the window sees that they do not see today

- **A long paragraph is planned as a whole.** A paragraph set "whole paragraph" (today's stored
  value 2), or "balanced" (value 1), is planned as one piece however many spaces it has, within
  today's limit of 4,096 bytes for a paragraph. Today, past about 300 spaces, it drops silently to
  taking each line as full as it will go.
- **The same breaks on every machine.** Lines are judged in whole numbers, so a paragraph breaks
  the same way on every computer and in every build.
- **A fallback is shown.** If the planning runs out of its allowance of work, or finds no set of
  breaks inside the limits, the paragraph is set line by line, and the author is told so by a mark
  in the margin beside the paragraph (J2a, ruled 2026-12-20).
- **A letter too wide for its line is placed, not refused.** It runs past the edge and is
  reported. Today the program refuses such a line.
- **Lines move.** Documents saved today will open with some lines broken differently: justified
  text set whole paragraph most of all. Nothing new is saved, and no saved file changes.

### 1.2 What is deliberately not in it

- A paragraph that runs from one frame into a narrower one is still planned one line at a time
  (Milestone 2).
- No text wraps round a picture (Milestone 3).
- No hyphens are made, and letters never widen or narrow to help a line (rulings of 2026-12-19,
  decision 60; steps S4 and L1).
- No settings page and no presets the author can change. The numbers that judge a line are the
  window's starting values, as today (step P1).
- No kept answers. A paragraph is planned again whenever it is asked for (step K1).
- No TeX scheme (step BT). Exact is the only way of judging.
- No change to saving or opening (step S0 and after).

### 1.3 How it serves the alpha's session

The alpha's session, from `docs/handoffs/DOCUMENT_TO_FOUR_PAGE_ALPHA.md`: "edit text across linked
frames, place a picture, change a shared format, move a page, Undo, save, quit, reopen and export
what was on screen".

| Action | What Milestone 1 does to it |
|---|---|
| Edit text across linked frames | Touched. Every line the window lays out is set by the new breaker. A paragraph crossing into a frame of another width is still asked one line at a time, as today |
| Place a picture | Not touched. Text does not yet go round it |
| Change a shared format | Touched. The changed paragraphs are set again by the new breaker |
| Move a page | Touched only if the move changes a frame's width; then as above |
| Undo | Touched only as above. The breaker keeps nothing, so Undo needs nothing new |
| Save | Not touched. Lines are not saved |
| Quit and reopen | Touched. Lines are worked out again by the new breaker, and come out the same as before the save, since it gives one answer for one request |
| Export what was on screen | If the export asks the window's engine for its lines, it gets the new breaker's. Whether it does was not read here, so this is not checked |

---

## 2. What must be ruled before each step

The brief had many rows still proposed. Each unruled row was sorted below. **Nine rulings were
needed before the switch, five of them before the search is built, none before B2, and four before
the window's two steps. The owner ruled all nine on 2026-12-20, as each is marked below.** A1 to
A5 are the five and J1a, J1b, J1c and J2a the four. The guide and gate changes of section 3 are
one group beside them, and are not yet ruled.

### 2.1 Needed before B1b (the pieces, the join, first fit, the Exact scheme): five, all ruled

**A1. Exact's remaining answers.** *Question:* does Exact answer the search's questions 1, 4, 5, 6
and 7 as the brief's section 4a table proposes, narrowed for this milestone to one try and a memory
of the last line's class only, and is a free last line charged for being unlike the line before
it? *Recommended by the brief:* the table's answers. In this milestone no hyphens are made, so
Exact makes one try (spaces and typed hyphens allowed, last-resort breaks only in the fallback) and
remembers no hyphen count; the hyphen rows come with step S4. On the free last line the brief gave
no answer; its worked figure for the body numbers (section 6) is now 64,128.76, which charges it.
*A number?* No. This ruling matters most: both builds and the checker must read Exact the same
way.

**Ruled, the owner, 2026-12-20.** On whether a paragraph's free last line pays the charge for an
uneven neighbour: "B". That is, it pays: the last line is free of the score for falling short, but
it is still classed by its spacing, and a sharp difference from the line above is charged like any
other. On where that charge is added: "yes, outside the square, as TeX does". For the first build:
"One try for now" and "yes, only the previous line's tightness for now".

**A2. The caps and the published ranges.** *Question:* what are the caps on a break point's own
charge and on the last-resort charge (decision 62), and the published range of every number the
breaker takes? *Recommended by the brief:* each charge capped "like the hyphen charge", that is
1,000,000. This plan adds, as its own proposal: a piece may carry a charge from -1,000,000 to
1,000,000, since another scheme may reward a break (Exact declares nought upward); every width,
stretch, shrink and tab interval from nought to 2^37 units, the brief's bound for the exact cube;
the cap on empty slots waits with decision 8. *A number?* Yes; all may start provisional.

**Ruled, provisional, the owner, 2026-12-20: "yes, rule the four ranges, but tech debt it".** The
four: a break point's own charge, 0 to 1,000,000; the last-resort charge, 0 to 1,000,000; a
piece's charge, -1,000,000 to 1,000,000; every width, stretch, shrink and tab interval, nought to
2^37 units. The cap on empty slots still waits on decision 8.

**A3. The fields of the first build, their ranges and starting values.** *Question:* which line
breaking settings exist in this milestone, with what ranges and starting values? *Recommended,
from the brief's section 5:* Exact holds field 4 (loosest strain: none, or an exact fraction above
nought; start none), 9 (line charge, 0 to 1,000; start 10), 10 (uneven neighbours, 0 to
1,000,000; start 3,000), 11 (lone last word, 0 to 10,000,000; start 2,500) and 12 (the last line:
free or judged; start free; "free down to a fraction" waits). The window holds field 1 (from the
paragraph's own stored value, as ruled), 2 (2/3), 3 (3/2), 13 (the last-resort charge, which in
this milestone only the fallback uses; the brief says "to be set by eye", so this plan proposes the
cap until then) and 16 (work, 2,000,000, ruled provisional; this plan proposes a ceiling of the
same number, so it can be lowered and not raised until it is timed). No field is shown to the
author or saved. *A number?* Yes; all provisional.

**Ruled, provisional, the owner, 2026-12-20: "yes, rule the ten settings, but tech debt it".** Tech
debt: "The first build's line breaking settings are starting values nobody has seen". The ten, none
shown to the author or saved: the way of searching, whole paragraph, the paragraph's own stored
value winning; space least width 2/3; space greatest width 3/2; loosest strain allowed, none; line
charge 10 (0 to 1,000); uneven neighbours 3,000 (0 to 1,000,000); lone last word 2,500 (0 to
10,000,000); the last line, free (free or judged; "free down to a fraction" waits); the
last-resort charge 1,000,000, its cap, until set by eye; the work limit 2,000,000, with a ceiling
of the same number.

**A4. The names.** *Question:* how are the breaker's refusals and the answer's names spelled?
*Recommended:* refusals `width_out_of_range` (the brief's), `no_widths`, `setting_out_of_range`
and `scheme_out_of_range` (this plan's), and a Numbers refusal passed on under its own name. The
answer's names this milestone can produce are `first_fit`, `whole_paragraph`,
`fell_back_out_of_budget`, `fell_back_no_legal_answer`, `last_resort_break` and `overrun`;
`whole_paragraph_with_hyphens` and `forced` are spelled now and built with hyphens and with a line
more or fewer. This plan first read the record of decision 74 as leaving the answer's spellings to
the lead and the word keeper; the brief's section 6 records the eight as ruled on 2026-12-19, and
the ruling below confirms that. They are put here so the owner sees every published name at
once. The one-line sentences may wait, as in the first step. *A number?* No.

**Ruled, the owner, 2026-12-20: "yes, rule the four refusals, but tech debt it".**
Tech debt: "The breaker's refusals are named before one has been given". The four:
`width_out_of_range`, `no_widths`, `setting_out_of_range`, and a fourth for a scheme that declares
a number outside what it said it would use. The fourth's meaning is ruled; its spelling is left to
the word keeper, and `scheme_out_of_range` is this plan's proposal. A Numbers refusal is passed on
under its own name. The answer's eight names stand as ruled on 2026-12-19.

**Respelled, the owner, 2026-12-20: "yes, rule the short pattern, but tech debt it".** Tech debt:
"The breaker's refusals were respelled the same day they were ruled". The four are `width_range`,
`no_widths`, `setting_range` and `scheme_range`, in the short pattern Numbers uses. They replace
the three long spellings above, and settle the fourth.

**A fifth, ruled, the owner, 2026-12-20: "yes, rule piece_range, but tech debt it".** Tech debt:
"A fifth refusal, `piece_range`, was ruled when the orders were written". `piece_range` is any
number a piece carries outside its range: a width, a stretch, a shrink, a break point's own
charge, a piece's charge, a tab interval, and a letter give that is not nought while letters
give nothing. `width_range` is now a line's width outside its range, only. `setting_range`,
`scheme_range` and `no_widths` stand as before.

**A sixth, ruled, the owner, 2026-12-20: "yes, rule step_differs, but tech debt it".** Tech
debt: "A sixth refusal, `step_differs`, guards against a fault that cannot yet happen".
`step_differs` is for a request whose step differs from its scheme's declared step. That the
breaker checks the step at all is the lead's reading of the ruled word "declaration" (section
4.3). The breaker's refusals are now six: `piece_range`, `width_range`, `setting_range`,
`scheme_range`, `no_widths` and `step_differs`.

**A standing give** belongs to a line and comes in with the line's width, so a standing give
outside its range is `width_range`, not `piece_range`. This is the lead's application of the
owner's ruling that `width_range` is for the widths of the lines.

**A5. The small rules the brief leaves to the planner.** *Question:* are these the rules for
spaces, the caret, an empty paragraph and tabs? *Recommended,* the brief's section 4 table, and
today's behaviour for tabs: several spaces in a row make one break point, after the last of them;
spaces at a break that is taken take no room, at the end of the line or the start of the next; the
window keeps their byte ranges; no room is kept for the caret; an empty paragraph is one line with
no pieces; a forced break only at the paragraph's end; a tab moves to the first stop strictly after
where it starts, stops every 48 points from the line's start; spaces before the last tab on a line
neither stretch nor shrink; a break point before each tab. *A number?* Only the 48 points, today's.

**Ruled, the owner, 2026-12-20: "yes, rule the small rules, but tech debt it".** Tech
debt: "The breaker's small rules leave out line breaks inside a paragraph and settable tabs". The
rules are as listed above.

### 2.2 Needed before B2 (the whole-paragraph search): none

Everything B2 builds is ruled: the search contract (decisions 53, 54, 56), the three limits with
their provisional numbers (36), the fallback (9, 30, 58), when the room ends (61) and the tie order
(29). The plan listed ragged text's numbers (decision 43) as owed before B2. Under this plan the
window hands ragged text its give as the line's standing give (section 4.5), so the breaker never
needs decision 43; it moves to J1. The proof of the early stop (task T8) is design, for the lead.

### 2.3 Needed before J1 or J2 (the comparison and the switch): four, all ruled

**J1a. Ragged text's own numbers** (decision 43). *Question:* is a line that is not justified
judged by its shortfall over a fixed fraction of its width, with its spaces neither stretching nor
shrinking, as the window does today? *Recommended by the brief:* "numbers of its own", field 8,
from about 1/5 to 1, starting 3/10. *A number?* Yes; provisional. Before J1.

**Ruled, provisional, the owner, 2026-12-20: "yes, rule ragged text at 3/10, but tech debt it".**
Tech debt: "Ragged text is judged by a fraction nobody has seen". A line that is not justified is
judged by its shortfall over a fixed fraction of its width, its spaces neither stretching nor
shrinking. Field 8, about 1/5 to 1, starting at 3/10.

**J1b. Three causes missing from the comparison's list.** *Question:* may the fourteen causes
(ruled, "yes, the list fixed beforehand, but tech debt it") gain three, or do those paragraphs leave
the comparison? The three: letters give nothing in the first build (decision 60 says this loss "is
one of the differences listed before the host is switched", but the fourteen do not hold it); the
stored value "balanced" given its ruled meaning (decision 31), since today's balanced path scores a
line by its slack over its width, which no cause covers; and today's silent limit of 300 break
points. *Recommended:* add the three; the brief's own words support the first. *A number?* No.
Before J1. Without it the ruled rule makes every justified paragraph a fault.

**Ruled, the owner, 2026-12-20: "yes, add the three causes, but tech debt it".** Tech debt: "The
comparison's list grew by three before the comparison has run". The fourteen become seventeen. A
cause is accepted for a paragraph only when it is shown to account for the difference.

**J1c. The causes of the window's roundings.** *Question:* under which named causes does the
window round each glyph's advance from the font's units to guide units, the space's give and the
ragged give from fractions to whole units, and places back from guide units to window counts?
*Recommended by the brief:* that each is a named rounding; it names no cause. This plan proposes
existing causes, chosen by the lead against `docs/briefs/ROUNDING_CAUSES.md` (`line_place` for
places back to counts, as today), since a new cause reopens Numbers, which is built twice. *A
number?* No. Before J1.

**Ruled, the owner, 2026-12-20: "yes, rule scale and line_place, but tech debt it".** Tech debt:
"The window's roundings borrow two causes that were named for other work". `scale` for a glyph's
advance from the font's units to guide units, and for the space's give and the ragged give;
`line_place` for places back from guide units to window counts.

**J2a. How a fallback and an overrun are shown.** *Question:* where in the window does the author
see a fallback or an overrun in this milestone, and in what words? *Recommended by the brief:* "a
finding on it says so in plain words, with the fixed name" (section 9a). The place and the
sentences are the owner's; the lead proposes them; they can be tech debt. *A number?* No. Before J2.

**Ruled, the owner, 2026-12-20: "yes, rule the margin mark, but tech debt it".** Tech debt: "How a
fallback and an overrun are shown is ruled before a mark has been drawn". A mark in the margin
beside the paragraph; pointing at it shows one sentence; nothing prints. As put to him: the two
fallbacks are quiet notes; a last-resort break and an overrun are warnings, the overrun the
stronger. The four sentences are the lead's proposals, not his words: "This paragraph was too long
to search in full, so its lines were set one at a time." / "No way of breaking this paragraph kept
every line within its limits, so its lines were set one at a time." / "A word was too long for its
line and was broken inside." / "A line runs past the edge, because nothing in it could be broken."

### 2.4 Not needed for Milestone 1

| Row | Why not | Needed by |
|---|---|---|
| 2, 3, 4 | Already covered: whole numbers by decision 12, the unit by the scale ruling, every rounding named by N3, the strain by guide section 2 and decision 41, the table of numbers by the three layers (63). The brief's section 14 still calls 2 unruled (section 8.3) | Nothing |
| 7; 35's letters part; section 17 point 3 | Letters give nothing (60) | L1 |
| 8; 62's empty-slot cap; fields 26 to 28 | Empty slots deferred | When slivers are seen |
| 10 | The window keeps today's "Latin trial only" refusal | Later scripts |
| 11; section 17 points 11, 17 | Glyphs, ink, rise and fall | H0, G1 (Milestone 3) |
| 14 | The stand-in over the breaker | J3 (Milestone 2) |
| 16 to 22, 32 to 34, 37, 39; section 17 points 4 to 7, 9, 10 | Saving and opening | S0 and after |
| 23, 24 | A size that fits; filling a column | E1; deferred |
| 25; field 29 | The order of give | Waits |
| 26; fields 14, 15 | Hanging | L2 |
| 45; fields 17 to 22 | Hyphens | S4 |
| 46 to 50; fields 23 to 25 | Presets, layers, the distributor's fields | P1, S2, C5 |
| 64 to 67; section 17 point 12 | A scheme named in the settings and the save | P1, S0 |
| 68 | One set of cases for every scheme: the lead's design of cases, used from B1b | Nothing to rule |
| 44's forcing fields; section 17 points 1, 2 | A line more or fewer; a field for the lone word | When built |
| Section 17 points 13, 14, 18; merged 80 | Which TeX, installing it, its step | BT |
| Section 17 points 15, 16; merged 83 | Resuming; the pause | K2, K3 |
| Where the twin build is kept once both agree | Both are kept by ruling (decision 15); the twin is not on this milestone's path | Before the twin lands; before S1 |
| A finding for a loose line | The brief says a loose line is reported; no name exists | C4b, or P1's colouring |

### 2.5 Readings for the lead, not rulings

These are readings of ruled words. The lead settles each, tells the owner, and writes it into the
brief (task T3).

1. **A line's cost** is (line charge + badness) squared, plus the break's charge outside the
   square. The plan's "the square of the score plus the per-line charge" can be read otherwise;
   the brief's Exact row and its bound of 121,000,000 read it this way, and so does today's code.
2. **"Scored as the worst line the settings allow"** (the lone word): a badness of 10,000.00 when
   field 4 is none, else the badness of field 4's strain; its class is very loose.
3. **A free last line** that falls short has a badness of nought and the class normal. One that
   must be squeezed is judged like any other line (the lead's reading, to be told to the owner).
   The owner ruled on 2026-12-20 that a free last line is free of the score for falling short
   only; it is still classed by its spacing and pays the charge for uneven neighbours, added
   outside the square (A1).
4. **More pieces than the published limit** sends the whole-paragraph search straight to the
   fallback `fell_back_out_of_budget`; first fit still runs. The brief's table says a limit on
   pieces gives "a named fallback", and no other name fits.
5. **"Enough held back for one first-fit pass"** is read as: the fallback's work is counted apart
   and never limited, so the search has the whole work limit. The brief gives no number to hold
   back, and the fallback always ends.

### 2.6 The count

Five before B1b (A1 to A5), none before B2, four before J1 or J2 (J1a, J1b, J1c, J2a): **nine**,
all ruled on 2026-12-20, and the guide group of section 3, still not ruled. Four of the nine are
numbers that may start provisional (A2, A3, J1a, and the 48 points in A5). The three that mattered
most: **A1**, since the join's meaning is what
two builds and a checker must agree on; **J1b**, since without it the comparison fails by its own
rule; and **A5**, since it fixes what the pieces are, for the measurer and both builds.

---

## 3. The guide and gate changes owed before the breaker's crate exists

One group, for one ruling. The entry numbers are the amendments'. Each is proposed there; none is
ruled. "When" is the step that first leans on it.

| Entry | What changes | When |
|---|---|---|
| 11 | The parts table: the text engine row becomes the breaker row ("Boxes, glue, break points, tabs, line breaking settings, schemes, the searches"; whole numbers; may use Numbers). In `xtask/src/parts.rs`, `TEXT_ENGINE` (`verity-text-engine`) becomes `BREAKER` (`verity-breaker`) with `may_use: &[NUMBERS]`, in one commit with the guide (ruled, decision 12). **Added by this plan:** the breaker joins `ALONE_IN_TESTS`, so its tests cannot lean on the stand-in, which at J3 will use the breaker | B1b (task T18) |
| 11 | The window's allowed list gains the breaker: `allowed_for` for `verity-c11` in `parts.rs`, the guide's sentence on what the host consumes, and `desktop/Cargo.toml`, in one commit | J1 (task T53) |
| 2 | Section 2: Typst, text engine, breaker, measurer and stand-in engine reworded | B1b |
| 24 | Section 2: "placer" retired, as the owner confirmed ("The rest look good") | B1b |
| 3, second group | Section 2: the breaker's words, which H10 asks for before the names: scheme, line breaking preset, search, and those this interface uses that no entry lists: piece, box, glue, break point, tab, standing give, try, class, score, charge, cost, memory, candidate, fallback, overrun, last-resort break (task T4). Ruled 2026-12-20 and now in section 2, with request, answer, line facts, declaration, way of searching, tie order, candidate, finding, start and line breaking preset | B1b |
| 10 | F1 to F3: the breaker computes in whole numbers; "Typst version" goes from F3 | B1b |
| 18 | Section 19's opening and H3: double arithmetic forbidden in the breaker; Typst confined to the host | B1b |
| 14, S3 and S7 only | S3 would put Typst's pinned version inside the text engine's crate, and S7 says Typst breaks lines in strict doubles; both contradict the breaker. S1, S2, S8 and S10 wait for C3 | B1b |
| 19 | X11: a debug and a release build give the same breaks | B1b |
| 13, the rest | Section 10, step 11: the breaker built twice with a checker, the Exact scheme, then TeX once | B1b |
| 21 | Roster W1 and its rows: the breaker's search and Exact scheme built twice and both kept until the revisit. Also its builder row: Opus 5.5 by the roster as it stands, or Fable 5.2 as the entry proposes | B1b (the twin starts with it) |
| 4 | Section 2: the window count, one point, 50,800 units | J1 |

The changes to `xtask/tests/cases.rs` (lines 101-103, 120-122, 144-150) and
`xtask/tests/cases/test_use_cases.rs` (lines 86-95), which name `verity-text-engine` and forbid
the host to use it, go with the two `parts.rs` changes (tasks T18 and T53).

---

## 4. The public interface of the breaker's crate, for the first build

**Compiled 2026-12-20 as a stub** (task T7, the lead's, as the first step's T5 was): a throwaway
stub outside the repository, under the workspace's full lint list, with a caller in another
crate that implements `Scheme`, calls the way in through `&dyn Scheme` and matches on every
enum, with no `_`. After this section's revision it builds and passes `cargo clippy --all-targets --
-D warnings` and `cargo doc`.

### 4.1 The signatures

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
`Finding` will gain variants with the TeX scheme and later steps (section 9). None is marked
`#[non_exhaustive]`: Verity is one workspace, so when a variant is added the compiler should stop
at every match in every crate, which is the code standard's honest-match guard, and a `_` arm that
silently takes a new variant is worse (the lead's decision, a build choice and not a ruling).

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

**Amended by addendum 2, 2026-12-20** (`docs/handoffs/BREAKER_ADDENDUM_2.md`; the lead's readings,
not the owner's words). A line's places come back as `Place`: the natural length before each piece,
and the place `line::share_by_weights` gives for its running weight, or `None` on a line set at its
natural width. Exact's classes are tight `Class(0)`, normal `Class(1)`, loose `Class(2)` and very
loose `Class(3)`; its memory is `Memory([0, 0, 0, 0])` before line one and `Memory([1, c, 0, 0])`
after a line of class c. First fit uses the scheme's first try. The paragraph's end carries
`Charge(0)`. `scheme_range` covers exactly the causes the orders' reading 21 lists, among them a
declared costs range past (2^127 - 1) / 200,000 rounded down, so no total passes 128 bits. The
first-fit walk and the tab's scan count work as section 4.4 says.

**Amended by addendum 3, 2026-12-20** (`docs/handoffs/BREAKER_ADDENDUM_3.md`). The paragraph's
end is a taken break, so glue at the end of the last line takes no room; glue at the paragraph's
beginning takes room, since no taken break stands before it (ruling A5). "No give" in readings 6
and 9 is the give the shortfall selects (the brief, section 4). Whether a line can be set does not
depend on its break's kind (the brief, section 4a). A line that holds no box is not a line of any
set, except the empty paragraph's one line (A5). With no widths and "no more room", the right
answer is no lines and a total of nought. **Held for the owner:** whether a paragraph's only line,
an empty paragraph's included, pays the lone-last-word charge; until he rules, reading 7 stands as
written and no case pins such a total, the box 9 case's among them. And the headline preset's
fields 10 and 11.

Every type derives `Debug`; `Clone`, `Copy`, `PartialEq` and `Eq` where they mean something;
`Charge`, `Score`, `Class`, `Cost` and `Memory` also `Ord`, since the search orders them. `Answer`
carries `#[must_use]`, since it reports losses (standard, section 6). Every public item gets a
comment, an `# Errors` section where it can fail, and a used-by list (H11).

### 4.2 Why each item is public

| Item | Why it is public |
|---|---|
| `break_paragraph` | The one way in. The window calls it; a new way of searching is a value of `WayOfSearching`, not a new call |
| `piece::*` | The window, the only maker of pieces, builds them; the case writer builds them to test |
| `Request::new` | The request's numbers must be checked once against the published ranges (A2), so it is made by a checked maker (standard, section 4) |
| `scheme::Scheme` and its types | The ruled seam between search and scheme (decision 63). Two users from the first build: Exact, and the case writer's test scheme |
| `Declaration` | What the search checks every line against before asking (layering 4.4) |
| `Declaration::step`, `RequestParts::step` | The ruled declaration states its step (guide section 2); the way in compares the two before any work |
| `Declaration::most_memory_difference` | The brief's optional bound (section 4a), held now so that TeX does not reopen the declaration |
| `Exact`, `ExactFields`, `LastLine` | The window makes Exact from its resolved numbers, through a checked maker |
| `answer::*` | The window reads the answer; the case writer and the comparison of the two builds read its costs, method and work |
| `Method`, `FallbackReason`, `Finding` and their names | Published names (decision 74); the seam carries the same spellings in its own types (C4a) |
| `refusal::Refusal` | The crate's one error type (H7), each with a fixed name (standard, section 6) |

Private: the search, the limits and the setting of a line. Nothing outside uses them.

### 4.3 What this plan changes from the layering, and why

- **The step is in the request and the declaration.** This is the lead's reading of the
  owner's ruling, not his words. Guide section 2 rules that a declaration states "its name, the
  size of its step and the ranges of its numbers", and an earlier draft of this section had
  dropped the step. The stub found that a whole count of guide units cannot state TeX's step:
  one scaled point is 50,800/65,536 = 3,175/4,096 of a guide unit. So the step is an exact
  `Ratio` of guide units, above nought, and Exact declares one. The request states the step its
  numbers are counted in, and the way in refuses a request whose step differs from its scheme's,
  by `step_differs` (A4). The answer's numbers are counted in the request's step, so
  it carries none. The test scheme declares a step of its own (task T14).
- **The thinning bound is in; discretionary widths are not.** The brief's optional bound
  (section 4a; the scoring paper, D15) is a cost, `most_memory_difference`; Exact declares
  `None`, and in this milestone the search thins by no bound. "Carries on" and "adds if not
  taken" come with hyphenation or TeX. So when TeX is built, `piece.rs` and `scheme.rs` are
  reopened in both builds for what section 9 lists, which the layering's section 5 said would
  not happen.
- **Exact reads the standing give.** The layering said Exact is handed a standing give of nought.
  Here the window hands ragged text its give as the line's standing give (section 4.5), so Exact
  needs no rule of its own for alignment, and the setting of a line needs none either.
- **The work limit is in the request,** so a case can make the fallback happen on a small
  paragraph. The limits on pieces (100,000) and on candidates kept (50,000) are constants in
  `limits.rs`, as the brief says they are the program's, not the author's. The pieces limit is
  also what keeps `line::share_by_weights` from being handed a list too long to be given memory
  (finding 1 of the Numbers step's review); it is not raised without looking at that again.
- **The request has no "how it starts".** Every request starts at its first piece, with no
  memory carried in. Resuming (K2) adds it.

### 4.4 The search's walk, fixed for both builds

Two builds must stop at the same point when the work limit is reached (decision 36: "the search
stops at a fixed point in a fixed order"). So the walk and the count of work are fixed here, not
left to each builder. The lead accepts this section after task T8 has checked it.

**Running sums.** From the paragraph's start the search keeps the sums of natural width, of stretch
by order and of shrink. A line's totals are one sum taken from another, with the line's standing
give and the break's own width added. Glue just before a taken break, and glue at the start of a
line after a taken break, takes no room (A5); glue at the paragraph's beginning takes room (amended
by addendum 3, 2026-12-20). A line holding a tab is measured by a scan from the line's start: the
end's own unit, and one more for each piece from the line's first piece up to and including the
end's break point (amended by addendum 2, 2026-12-20); spaces before the last tab neither stretch
nor shrink.

**The proved stop** (decision 56). After judging the end at break point j, the walk from the same
start stops if the line's narrowest width through j, leaving out j's own width, is wider than the
line. The narrowest width is the natural width less the shrink. It cannot fall at a later end: every
width and stretch on a piece is nought or more (A2), glue never shrinks past nought, a tab never
moves back, and letters give nothing. In the compulsory case (a line 10 wide; a box 9; a hyphen
adding 2; a box 1) the narrowest width through the hyphen, without its 2, is 9, so the walk goes
on and finds the perfect line. If a later build lets any of those fall, the proof is redone.

**First fit, and the fallback.**

1. A line starts after the last break taken, or at the paragraph's start.
2. Its ends are walked in one pass, in text order, from the first end after the line's first box:
   each break point the scheme's first try allows, each last-resort break point, and the
   paragraph's end. At each, its natural width is measured, one unit of work (amended by addendum
   2, 2026-12-20).
3. The last end at which the natural width fits, and whose line is within the scheme's declared
   ranges, is remembered: a line past them is ruled out alone, as in the whole-paragraph search.
   The walk stops by the proved stop, or at the paragraph's end.
4. The line takes the remembered end. If none fits: the last last-resort end that fits, with the
   finding `last_resort_break`; if none fits either, the first end after the first box, with the
   finding `overrun`, each taken from the ends already measured, at no further work. Every line
   takes at least one box, so the walk always ends. That last line is asked even when it is past
   the declared ranges, since nothing can take its place, and a refusal the scheme gives is passed
   on under its own name.
5. Each line chosen is then costed by questions 2 to 5 and 7, in that order.

Chosen by the author, first fit counts its work against the limit and never falls back. As the
fallback, it runs from the paragraph's start with its work counted apart (reading 5).

**Whole paragraph.**

1. A candidate is kept for each key: a break point, a line number (counted as one once the widths
   repeat) and a memory. It starts with one at the paragraph's start, with the scheme's first
   memory, a total of nought and no lines.
2. Break points are visited in text order. At each, its candidates are taken by line number and
   then by memory, and from each the ends are walked in text order, as first fit walks them.
3. For each end: the line facts are built and question 1 asked, one unit of work. On "no", the next
   end; on "stop considering this start", the walk from this candidate ends; on "yes", questions
   2, 3, 4, 5 and 7 are asked, in that order. The new candidate is compared with any at its key by
   the scheme's tie order, one unit of work however long the routes, and the winner kept.
4. Before question 1, a line whose numbers go past the scheme's declared ranges is ruled out
   alone; its end still counts its one unit of work. This is the brief's "A candidate line past a
   limit is ruled out on its own. It does not make the paragraph fail" (section 4). A number the
   scheme gives back outside its ranges is `scheme_range`.
5. The search falls back as out of budget when it needs one more unit of work than the limit, or
   its candidates kept pass 50,000, or the request holds more than 100,000 pieces (reading 4).
6. At the paragraph's end the scheme is asked whether the try succeeded. If it did, the winner
   among the ends is chosen by the tie order. If not, the next try; after the last, the fallback,
   as `fell_back_no_legal_answer`.
7. "No more room": the paragraph is planned as if the last width repeated, and only the lines in
   real slots are handed back, with `rest()` naming the first piece not placed. An empty list with
   "no more room" sets no line; with "the last repeats" it is the refusal `no_widths`.

**The setting of a chosen line** (amended by addendum 1, 2026-12-20). A line for which the scheme
answers yes to `is_set_at_natural_width` (under Exact, the paragraph's last line under a free last
line, when it falls short), or which has no give (a lone word), or which overruns, is set at its
natural width. Every other line shares its shortfall among its glue after the last tab, in
proportion to each one's stretch, or to its shrink when the shortfall is below nought, by
`line::share_by_weights` under `line_place`, with the standing give as the last weight. So the
standing give's share never moves a piece, and a ragged line keeps its natural spaces. Each place
is handed back as a `Place`: the natural length before the piece, and the place
`line::share_by_weights` gives for its running weight, or `None` on a line set at its natural width
(amended by addendum 2, 2026-12-20).

### 4.5 How the window uses it

- **Counts into units.** Every window count is multiplied by 50,800, which is exact (ruled, the
  scale). A glyph's advance goes straight from the font's units to guide units, by one named
  rounding, `scale` (J1c); the 1/10,240 sub-step leaves the breaking path. Today's tracking in
  tenths of a count becomes a multiple of 5,080 units, also exact. The window keeps today's least
  advance of one count, so that J1 changes no measuring beyond units and the names of roundings.
- **Spaces.** Justified: natural width the space's advance, stretch half of it, shrink a third of it
  (fields 3 and 2), each a named rounding under `scale` (J1c). Not justified: no stretch and no
  shrink.
- **Widths.** The first line's width, then the body's, repeating, as today's `planned_break`
  builds them; the standing give's stretch is 3/10 of each width for text that is not justified
  (J1a), a rounding under `scale` (J1c), and nought for justified text.
- **Break points.** After the last space of each run (`Space`, charge nought); before each tab
  (A5); between glyphs inside each word (`LastResort`, the cap's charge, used only by the
  fallback). None after a typed hyphen, as today; otherwise the comparison would meet a difference
  outside its causes.
- **Places back.** Each place, in units, becomes a stop in window counts by one more named
  rounding, `line_place`, since the seam's stops are in counts. That is two roundings of one place
  until the window's full move to units (`docs/TECH_DEBT.md`, "The window has no stated scale").
- **The way of searching.** The paragraph's stored value: `Greedy` asks for first fit;
  `KnuthPlass` and `Balanced` ask for whole paragraph (decision 31, applied before any rules number
  exists, since J2 deletes today's balanced path).

---

## 5. The ordered task list

Each task is one subject and is meant to stay under about 400 changed lines (standard, section
10); a builder who finds one larger stops and the lead splits it. No size is estimated here. "Done
when" is how the task is known to be finished; a gate that passes is the gate's word (roster A1).
Every builder's order says: read the guide, the standard, the brief, this file and the new code;
never the other build, the case writer's new cases or the old repositories.

### 5.1 Before any code

**T1. The owner rules A1 to A5,** one at a time. *Who:* the owner; the lead puts each.
*Done when:* each has his words recorded. Done on 2026-12-20: all five are ruled, and his words
are in section 2.1. *Serves:* W2; standard, section 9; guide A5.

**T2. The owner rules the guide group of section 3.** *Done when:* recorded, or each entry he
holds back is named. *Serves:* H8, H10, roster W1; decision 12.

**T3. The lead writes T1 and T2 in.** *Writes:* the brief (draft 8), with the readings of 2.5 and
the stale labels of section 8.3 corrected; the guide's words and rules; the roster's W1. Not
`xtask` (tasks T18, T53). *Done when:* on a branch for the owner's look. *Serves:* A5; H10.

**T4. The word keeper takes in the breaker's words.** *Reads:* this file's section 4, the brief,
`docs/WORDS.md`. *Writes:* `docs/WORDS.md` and its report. *Done when:* each word of section 3's
entry 3 row has a meaning, and every clash is listed with its file and line (among them box,
piece, class, try, charge and place). *Serves:* H10; roster section 4.

**T5. The record keeper checks the guide, the brief and the gate's table against the rulings.**
*Done when:* a proposed correction exists, or "no difference", naming what was checked. *Serves:*
roster section 4.

**T6. The planner runs the agreement check again** after T1 to T3, and amends this file.
*Serves:* W2. Run on 2026-12-20 with the interface's revision; section 8.4 holds it.

**T7. The lead compiles the interface,** as section 4 says, against `main`'s Numbers. *Done
when:* the stub and its caller build clean under the full lint list, or each failure is recorded
and section 4 amended. *Serves:* W2; standard, sections 1, 2 and 6. Done 2026-12-20: section 4
holds what the stub found.

**T8. The proved stop and the walk are checked on paper.** *Who:* the finding checker, and a
person for the worked case (X7). *Reads:* section 4.4, the brief's section 4. *Writes:* confirmed,
disproved with the case that breaks it, or unresolved. *Done when:* sorted; until confirmed, B2
is built with no early stop. *Serves:* decision 56; decision 36; X7.

**T9. The scoring paper's table D is walked against the interface.** *Who:* a reader of the other
family, its strongest model. *Reads:* the scoring paper's sections D and E, section 4 here.
*Writes:* each row the interface cannot hold, and what would change. *Done when:* every row of D
is answered. *Serves:* decision 63 ("all eight questions with an exact TeX match"); the
layering's risk 1. Done 2026-12-20: what it found is in section 4.3 and section 9.

**T10. The lead sets up the work.** *Writes:* worktrees `breaker-build`, `breaker-twin`,
`breaker-cases` and `breaker-checker`, from one commit of `main` after B1a has landed, each with
its own build folder; one order for each, opening with who asked and why; the twin's as a written
hand-off. The owner builds the guard in each fresh worktree. The twin's hook is mended to point at
its own worktree (`docs/TECH_DEBT.md`, "One build of the line operations is kept on a close
call"). *Done when:* all four stand on one commit with their orders. *Serves:* A8, A9, B5; roster
section 7.

### 5.2 The checker and the cases (beside the builds; never seen by a builder until both done)

**T11. The try-everything checker (BK).** *Who:* the most capable model available (roster W1,
ruled 2026-12-20: "The checker is written by the most capable model available"), as a fresh
agent that is not the lead (the lead's reading); section 5.5 says more. *Reads:* the guide, the
brief, section 2 here, and the plain input types copied into its order. *May not read:* the
rest of this file, the layering, either build. It is told what a correct answer is, never how
the builds find it. *Writes:* `crates/breaker/tests/cases/checker.rs`, its rows in a `.cases`
fixture. It offers the cost of a given set of breaks, line by line and in total, by its own
reading of Exact with Numbers' badness; and the cheapest set, by listing every allowed set for a
paragraph of up to about a dozen break points, with the Exact tie order. *Done when:* the text
engine plan's examples A to E, both the cost of each set shown and the cheapest, and the brief's
compulsory cases, are worked by hand and checked by a person (X7). *Serves:* decision 15; merged
5, 7, 8; decisions 29, 42, 51; X1, X4, X7.

**T12. The first-fit reckoning.** *Who:* the case writer (Claude). *Reads:* the brief's rule
alone: "on each line, the last supplied break point at which the line fits with nothing shrunk; a
line always takes at least one piece". *May not read:* section 4.4. *Writes:*
`tests/cases/first_fit_reckoning.rs`. *Done when:* it gives the breaks for any small request,
and its rule is written beside it. *Serves:* decisions 9 and 30; the correction carried from the
Numbers list: first fit is never checked against the cheapest answer.

**T13. The named cases for B1b.** *Who:* the case writer. *Writes:* `crates/breaker/tests/cases/`
files and `tests/cases.rs`. Among them: first fit's breaks equal T12's, and their costs T11's cost
of the same breaks; example C, where first fit sets a b c / d e f / g h i at 2,697,443.3738 and the
cheapest is a b c d / e f g h / i at 11,812.6738; the box 9, the hyphen of 2 and the box 1; a very
loose first line charged nothing for a line before it; a line with no give that fits exactly; a
lone word on a justified line; a squeezed last line, judged like any other line (reading 2.5.3),
asked of Exact through the trait, since first fit never squeezes; each class edge on the strain;
Exact's declaration, read through the trait; each refusal caused (`piece_range` for each kind of
number a piece carries, `width_range` for a line's width and its standing give, `step_differs`
through the test scheme or a request stating another step), and the names table in full; a nonzero
letter give refused; a line past the declared ranges ruled out alone; every number at its published
limit and one past it; a running total near its bound; the cases of addendum 1 (amended by addendum
1, 2026-12-20); the cases of addendum 2 (amended by addendum 2, 2026-12-20); the cases of addendum
3 (amended by addendum 3, 2026-12-20). *Done when:* every case names its rule (X4) and every
failing case is named (X2), using the public interface alone. *Serves:* decisions 1, 13, 28, 41,
42, 55, 57, 58, 59, 60, 74; X1, X2, X4, X5.

**T14. The test scheme.** *Who:* the case writer. *Writes:* `tests/cases/test_scheme.rs`, a
second `Scheme` with signed charges; a memory of its own (a hyphen count with a limit of two); an
answer of "stop considering this start"; infinite orders read; and a declared step of its own,
1,000 units, with arithmetic that assumes it, run on a request counted in that step, which must
give the same breaks as the same paragraph counted in units, its numbers 1,000 times as large,
under the scheme declaring one unit; a request in another step than its scheme's gets
`step_differs`. *Done when:* run through the search, it shows the search assumes no unit, never
assumes a total does not fall, and keeps candidates apart by a memory it cannot read. *Serves:*
decision 63; decisions 53 and 56; the layering, 4.4.

**T15. The answer writer for the two builds.** *Who:* the case writer. *Writes:* a test that,
for fixed seeds, writes a build's answers (breaks, costs, method, fallback, findings and work) in
one plain text form to the build folder, sized to the gate budgets, with a larger run for the
Deep gate. *Done when:* it runs from the repository on either build, with the seed and count
stated. *Serves:* W1; X12; B3; `docs/TECH_DEBT.md`, "The proofs of the line operations have three
soft spots".

**T16. The cases for B2.** *Who:* the case writer. Among them: on small paragraphs, the winning
breaks and cost equal T11's cheapest set; a paragraph that falls back equals T12's breaks, at
T11's cost for them; the hyphens-in-a-row case under the test scheme; widths 100, 100, 40, 100,
where line three is told apart; the room of one line with words 6, 3 and 3 under the headline
and the body numbers, given as standing gives; the work limit passed, reported, and the fallback
finished; candidates past 50,000 under the test scheme; another copy of the repeating width never
causing a fallback; an empty list with each ending. *Done when:* as T13. *Serves:* decisions 9,
29, 36, 53, 54, 56, 58, 61; X1, X2, X4.

### 5.3 B1b: the search's frame, the Exact scheme and first fit (the builder)

Each task: *Done when:* the Quick gate passes in `breaker-build`.

**T17.** Reserved for the lead's report on B1a landing; the builder starts after it.

**T18. The crate and its row.** `Cargo.toml`'s members; `crates/breaker/Cargo.toml`;
`src/lib.rs` with its modules; `src/refusal.rs`; `xtask/src/parts.rs` and the `xtask` cases of
section 3, in one commit with the guide's row, which the lead writes. *Serves:* entry 11; decision
12; H7, H8, H14; standard, section 2.

**T19. `piece.rs`: the pieces and the request's maker,** with every range of A2 checked once
under `piece_range` and `width_range` as A4 rules, and the letter give held at nought.
*Serves:* decisions 1, 13, 55, 60; A2; standard, section 4.

**T20. `scheme.rs`: the join,** its types and the trait, with no search, with addendum 1's
glue count and setting question (amended by addendum 1, 2026-12-20). *Serves:* decision 63;
the layering, section 4.

**T21. `exact.rs`: Exact's settings maker and its twelve answers,** with addendum 2's class
numbers and memory (amended by addendum 2, 2026-12-20), using `line::badness`, with
the readings of 2.5. *Serves:* decisions 28, 41, 42, 51, 52, 57, 58, 59; merged 7 (class edges);
A1, A3.

**T22. `search/line.rs` and `limits.rs`:** the line facts from the running sums, the dropped
glue, the tab's scan, the ranges checked before asking (a line past them ruled out alone, in
first fit as in the whole-paragraph search), and the count of work, as section 4.4.
*Serves:* decisions 36, 55; A5; the layering, 4.4.

**T23. `search/first_fit.rs`, `answer.rs` and the way in:** first fit as section 4.4, with its
costs, its findings and the method `first_fit`; and the way in's checks before any work: the
declaration (`scheme_range`), the step (`step_differs`), and the pieces against the
declaration (`piece_range`). *Serves:* decisions 9, 30, 74.

**T24. `set.rs`: setting a chosen line** by `line::share_by_weights` under `line_place`, as
section 4.4. *Serves:* decision 35; the ruling on `line_place`; N3.

**T25. The lead runs T11 to T15 against B1b,** in a debug and a release build. *Writes:* a dated
record of every difference, sorted as a fault in the build, a faulty case, or a question the
brief did not answer; a disputed sorting goes to the supervisor. *Done when:* each is sorted and
the builder or the case writer has mended its own. *Serves:* roster steps 4 and 5; X11 as entry
19 extends it.

### 5.4 B2: the whole-paragraph search (the builder)

**T26. `search/whole_paragraph.rs`:** candidates by key, the walk, the questions in order, line
numbers counted as one, and the proved stop once T8 has confirmed it. *Serves:* decisions 53, 54,
56, 63.

**T27. Ties and the choice at the end,** by the scheme's tie order, each comparison one unit of
work. *Serves:* decision 29.

**T28. The three limits and the fallback** from the whole-paragraph search, with both reasons, the
method and the fallback in the answer, and the pieces limit as reading 4. *Serves:* decisions 9,
30, 36, 58, 74.

**T29. When the room ends:** "no more room", `rest()`, and the empty list. *Serves:* decision 61.

**T30. The lead runs every case and the checker against B1b and B2,** as T25. *Serves:* as T25.

**T31. The 300-break-point case timed** (P5), in a release build, with its count of work, dated.
*Who:* the measurer, from the gate's log. *Done when:* recorded beside the ceiling of 45,150 lines
judged for one width. *Serves:* P5; decision 36.

### 5.5 B2w: the second build (the other family)

**T32. The twin builds T18 to T24's parts** in `breaker-twin`, from the hand-off. **T33. The twin
builds T26 to T29's parts.** *Done when:* the Quick gate passes after each. *May not read:* the
builder's work, the case writer's new cases, and `main` after the worktree's commit. *Serves:*
decision 15; W1; A3a.

**T34. The lead compares the two builds:** every case and the checker against both, and T15's
answer files compared line by line. *Writes:* `docs/plans/BREAKER_TWIN_NOTES.md`. *Done when:*
every difference is sorted as W1 says, and only questions the brief did not answer go to the
owner. Not on this milestone's path; agreement is needed before rules number 1 is frozen.
*Serves:* decision 15; W1; X2.

**Who writes the checker.** Roster W1, ruled 2026-12-20: "The checker is written by the most
capable model available." The lead reads that as a fresh agent that is not the lead. Both
families build, so the checker shares a family with one builder whoever writes it. Its guards
are its own: it is written from the brief alone; it is told what a correct answer is and never
how the builds find it; it enumerates where the builds search; and a person checks its worked
examples (X7).

### 5.6 Closing B1b and B2 (the on-path build)

Run once for B1b and once for B2, or once for both; the lead decides. The roster's W3 reads "for
each proposed commit", so the lead says whether a series of task commits counts as one proposal.

**T35. The word keeper reads the build.** **T36. The clarity reader proposes changes;** the
builder makes those the lead accepts. **T37. The Full gate,** new files added first (B8), the
watchdog beside it (B6), nothing changed while it runs (B7). **T38. The fault planter** fills in
X6's list, in a throwaway worktree: among the faults, a score squared twice, a class edge moved,
the shrink limit ignored, the first line seeded "normal", the hyphen count left out of a
candidate's key (under the test scheme), an unproved early stop put back, line numbers counted as
one too early, two steps of the tie order swapped, the standing give's share placed before a piece,
the fallback's work counted against the limit, dropped glue given room, and a last-resort end in
the ordinary try. Each "nothing caught it" goes back to the case writer, and a row added for a
fault is shown to catch it before the list says so. **T39. The ordinary review,** by the other
family's strongest model, not the twin builder, first from a copy with comments hidden (B10a).
**T40. The finding checker** sorts every finding. **T41. The builder mends what is confirmed;**
the Full gate passes again. **T42. The record keeper** checks the guide against the code. **T43.
The owner** reads the new comments and words the refusals' sentences, or says they wait. **T44.
The lead** runs the Deep gate, reports to the owner (what was built, X6's list, the findings, the
map difference with the new public items) and commits on his word.
*Serves:* roster steps 6 to 11; W3; B2, B3, B6 to B8, B10, B10a, B11; H9 to H12; M2 to M4; X6.

### 5.7 C1: the full check in every build (beside the breaker)

**T45. The builder:** `crates/text-seam/src/cache.rs` lines 96-99 run `flow.check` in every
build, not only under `cfg(any(test, debug_assertions))`. *Serves:* merged 1 (ruled).

**T46. The case writer:** the seam's 7 reuse and 4 continuation cases in a release build; a
planted kept answer unsound in structure, caught in release and missed by the narrow check.
*Serves:* merged 1; X6.

**T47. The measurer:** typing timed before and after, dated. *Serves:* P5; `docs/TECH_DEBT.md`,
"The full check runs on every layout". Closing as 5.6, at the seam's size.

### 5.8 C4a: reporting first (beside the breaker)

**T48. The lead and the word keeper check the eight names** against the seam's types, letter
for letter, and show the owner. The eight are ruled (2026-12-19; A4 and the brief's section 6),
so nothing is spelled anew. The fourth refusal's spelling is settled: `scheme_range` (A4,
respelled 2026-12-20). A fifth, `piece_range`, and a sixth, `step_differs`, were ruled the same
day. *Serves:* decision 74; merged 29 for those names.

**T49. The builder: the seam's answer gains the method and the fallback.** `Run`
(`crates/text-seam/src/flow.rs` 83-90) gains them, in the seam's own types with the same
spellings, since the seam may not use the breaker; the trait's comment (126-141) says so. Every
`Run` literal changes: `crates/stand-in/src/lib.rs` 261, `crates/text-seam/tests/flow/check.rs`
44 and `mixed.rs` 47, `desktop/src/font/composition.rs` 312; and every other engine is checked:
`reuse.rs` 17, `rules.rs` 141, `crates/window/tests/cases.rs` 215 and 236,
`desktop/src/book/native/linked.rs` 32. The old window engine names its silent fallback at 300
break points `fell_back_out_of_budget`, so the author is told before the switch. *Serves:*
decision 74; merged 74; R10.

**T50. The builder: an overrun is placed and reported.** `crates/placement/src/placed.rs` 40-42
and 285-287, on the fresh and the kept path. The seam's refusal of an overrun of more than one
group (`crates/text-seam/src/cursor.rs` 179-188) is made to agree with the last-resort rule, or
changed on purpose, the lead recording which. *Serves:* decisions 30, 58, 74.

**T51. The case writer: C4a's cases.** One letter wider than its line, placed and reported, fresh
and kept; a test engine's forced fallback named in the answer. Planted faults: the name dropped;
the refusal put back. *Serves:* decision 74; X6. Closing as 5.6.

### 5.9 J1: the measurer in units, and the comparison (the window)

**T52. The owner rules J1a to J1c.** Done on 2026-12-20; his words are in section 2.3.
*Serves:* W2.

**T53. The builder: the window makes pieces in guide units.** A new file,
`desktop/src/font/pieces.rs`, from the shaped glyphs to pieces by A5 and section 4.5, with the
named roundings of J1c. `desktop/Cargo.toml` gains `verity-breaker`; `xtask/src/parts.rs`'s host
list gains it and `xtask/tests/cases/test_use_cases.rs` 86-95 changes with it, in one commit with
the guide's host sentence (entry 11; decision 12). The author sees no change: nothing calls the
breaker outside tests yet. *Serves:* the scale ruling; decisions 12, 40; N3; A5.

**T54. The case writer: the comparison.** A test module in the window (for example
`desktop/src/font/comparison_tests.rs`, where today's `choose` and `paragraph_breaks` can be
called) runs the old breaker and the new on the same paragraphs and widths, and writes every
difference. A small set is pinned in the Deep gate. The paragraphs: the window's own sample
documents and seeded ones, with the count of today's paragraphs past 300 break points stated.
*May not read:* the builder's reasoning. *Serves:* merged 13 (ruled); X12.

**T55. The case writer: every difference given its cause.** The large run is made by hand and
dated, in `docs/proofs/BREAKER_COMPARISON_2026-12-<day>.md`. Each difference is put to one cause
of the list as ruled with J1b (seventeen causes, each accepted only when shown to account for the
difference), by turning the cause off where a request or the test scheme can
model the old rule, and by stated reasoning where it cannot; one that fits none is a fault, sent
to the builder. No kind such as "nearly tied" is allowed. *Serves:* merged 13; `docs/TECH_DEBT.md`,
"The comparison of the old breaker with the new rests on a list made on paper".

**T56. The owner accepts J1's list,** on pages he chooses. *Serves:* merged 13; the plan's J2
proof.

### 5.10 J2: the switch (the window)

**T57. The owner rules J2a.** Done on 2026-12-20; his words are in section 2.3.

**T58. The builder: `line` is answered through the breaker.** `Fonts::line`
(`desktop/src/font/composition.rs` 196-238): the request as section 4.5 builds it; Exact from
A3's starting values; the paragraph broken from its start, and the line at `start` handed back
when `start` is on the breaks, else the rest broken afresh, as today's `planned_break` does; the
answer turned into a `Run` (stops by `line_place`; `Paragraph`, `Space` or `Cut`; the overrun;
the method and the fallback). The engine's identity (`composition.rs` 176-178) is respelled by the
lead; it lives only in memory. Timed first (P5). If too slow, the last answer is kept by its full
inputs, compared item by item, never by one fingerprint (ruled, decision 27). *Serves:* decisions
6, 9, 12, 31; merged 14, 15; the scale ruling; the plan's J2.

**T59. The builder: the old breaker goes.** `choose`, `paragraph_breaks`, `Path`, `finish_line`,
`wrap_discount`, `Measure`, `Spacing` (with its letter tracking) and the limit of 300 in
`composition.rs`; `best_line`, `badness`, `extend_paths`, `update_paths`, `planned_break` and
`first_cut` with the whole of `composition/breaks.rs`. The two tests in `desktop/src/font.rs`
that call them (`single_word_and_emergency_wrap`, `only_justified_composition_may_shrink_glue`)
are rewritten against the new path or removed, each change looked at (X7). **Kept:** the faces,
shaping, `Unit` for drawing, drawing itself, `width`, `label`, `measure_title` and `supports`
with its Latin refusal. **Left for later:** the 1/10,240 sub-step in drawing and title metrics,
and the bare divisions in `raster.rs`, which go with the window's full move to units. *Serves:*
standard, section 9 (no dead code); H12; the plan's J2.

**T60. The builder: the fallback and the overrun shown,** as J2a rules. *Serves:* decision 74;
R10.

**T61. The case writer: J2's proofs.** A paragraph of about 400 words, inside 4,096 bytes, whose
answer names `whole_paragraph` where today it falls back without a word; a fallback forced in the
window's tests by a small work limit, and shown by name; the window's own tests. *Serves:* the
plan's J2; decisions 9, 74.

**T62. The report of stored gaps and heights** that no longer fall at a line's start, run on the
owner's own files, as the plan asks of J2. *Who:* the lead, with the owner's leave to read them.
*Serves:* the plan, section 4; the brief, section 8.

**T63. The owner looks at pages.** Milestone 1 is accepted, or not. Closing as 5.6 for T53 to
T61. *Serves:* roster step 11; A7.

**Sixty-two tasks,** T1 to T63, T17 being only a marker. T1 to T10 come first; T11 to T16
run beside T18 to T29; T32 to T34 beside everything from T18; C1 (T45 to T47) and C4a (T48
to T51) beside the breaker track; J1 waits for B2's close and C4a; J2 waits for J1 and C1.

### 5.11 What can go to the other family at once

The twin build (T32, T33), by rule. The checker (T11), if the most capable model available is the
other family's (W1). The walk of table D (T9), done.
C1's and C4a's builds (T45, T49, T50), under A3a, so that two parts move at once; the text seam
is one of W1's three parts, and its twin is still an open question (the amendments, entry 21), so
these are built once, as the plan has them. The ordinary reviews of every Claude build (T39).

---

## 6. What can start today

None of these needs the Numbers review or a further ruling, and none touches Numbers.

| Task | Who | Why it is safe today |
|---|---|---|
| T2, one ruling at a time (T1 is done) | The owner, the lead putting them | Rulings precede code; each stands alone |
| T4 | The word keeper | Reads only documents; changes only `docs/WORDS.md` |
| T7 | The lead | A throwaway stub outside the repository, against types already on `main`; a later ruling changes at most a field |
| T8 | The finding checker and a person | Paper only |
| T9 | The other family's reader | Paper only |
| T10's mending of the twin's hook | The lead | A guard fix, owed already |
| T45 to T47 (C1) | A builder, a case writer, the measurer | Ruled (merged 1); the seam alone; nothing of the breaker or Numbers |
| T48, then T49 to T51 (C4a) | The lead and word keeper, then a builder and a case writer | The spellings are ruled (2026-12-19, A4); the seam and Placement alone |
| T54's choice of paragraphs, and the count past 300 | The case writer | Reads the window's sample documents; builds nothing |

T11 to T16 and T18 onward wait for T7 and B1a's landing. A1 to A5 are ruled.

---

## 7. How this plan could go wrong, and what would show it early

1. **The switch is too slow.** The seam asks one line at a time, and each ask plans the whole
   paragraph again, since kept answers come only at Milestone 2. Today's engine did the same, but
   stopped at 300 break points. *Shows early:* T31's count of work for 300 break points, times the
   lines of a paragraph; and the first timing in T58, before anything is deleted. The cure is
   T58's kept last answer, which the ruling allows.
2. **The comparison cannot sort its differences.** J1b is ruled, but a cause is accepted for a
   paragraph only when shown to account for the difference. If letter give is not shown so,
   every justified paragraph differs by it; the measurer may also change something unlisted.
   *Shows early:* T54 run on a handful of paragraphs the day T53 lands.
3. **The two builds disagree on where they stop.** If section 4.4 leaves room for two readings of
   the walk or the count of work, the builds fall back at different points on hard paragraphs.
   *Shows early:* T15's answer files hold the work done, so a difference shows in its count before
   it shows in a break; and T8 reads the walk before either build.
4. **The join is short for TeX.** This plan now holds the step and the thinning bound, but
   leaves out what section 9 lists, so TeX reopens `piece.rs` and `scheme.rs` in both builds.
   Something worse would be a question or line fact the join lacks. *Shows early:* T9, done on
   2026-12-20; section 9 holds what it found.

---

## 8. The agreement check (W2)

Run on 2026-12-20 against the brief, the plan and the guide as they stand, before T1. It is run
again after T1 to T3 (task T6).

### 8.1 Every ruled row Milestone 1 builds, the task that builds it and the task that proves it

| Ruled row | Built by | Proved by |
|---|---|---|
| Four kinds of piece; a line ends only at a supplied break; letter give on the boxes (1, 13, 55) | T19, T53 | T13 (the box 9 case; glue never breaks); T38 |
| The breaker on Numbers alone; the measurer in the window (12, 40) | T18, T53 | The gate's parts test, with T18's `xtask` cases |
| The window uses the breaker; guide and gate in one commit; the seam's check still runs (decision 12, section 7) | T53, T58 | T53's `xtask` cases; the seam's existing check on every `Run` in T61 |
| Three layers; all eight questions (63) | T20, T21 | T14; T9 |
| Two builds and a checker (15) | T32 to T34; T11 | T34 |
| Badness and its cause (51, 52; N3) | B1a | B1a; T13 through Exact |
| Class edges on the strain (merged 7) | T21 | T13, each edge; T38 |
| The break's charge outside the square (42) | T21 | T11 and T13 (example C); T38 |
| A line possible from minus one to the tolerance (41) | T21 | T13; T38 (shrink limit ignored) |
| No class before line one (57) | T21 | T13; T38 (seeded "normal") |
| A lone word on a justified line (58, its row) | T21, T24 | T13 |
| The last line (28) | T21, T24 | T13; T11 |
| The tie order (29) | T27 | T13 and T16, each step; T11; T38 |
| First fit and whole paragraph, the author's choice (5, 6) | T23, T26, T58 | T12 with T11's cost; T11's cheapest; T61 |
| "Balanced" given its meaning (31) | T58 | T55, under J1b; T61 |
| The fallback and its states (9, 30, 58) | T23, T28 | T16 (out of budget, no legal answer, last resort, overrun); T61 |
| Three limits, provisional numbers, a fixed stopping point (36) | T22, T28 | T16; T31; T34's work counts |
| Candidates kept apart (53) | T26 | T16 (hyphens in a row, under the test scheme); T38 |
| Line numbers counted as one (54) | T26 | T16 (100, 100, 40, 100); T38 |
| No early stop without a proof (56) | T26, after T8 | T13 (the box 9 case); T38 |
| Firm and soft limits (59); letters give nothing (60) | T19, T21 | T13 (shrink; letter give refused); T38 |
| When the room ends (61) | T29 | T16 (6, 3 and 3 under both numbers) |
| Sharing in proportion (35) and `line_place` | T24, T58 | T13's setting cases; T61 |
| The method and fallback named; an overrun placed (74) | T23, T28, T49, T50, T60 | T51; T61 |
| The full check in every build (merged 1) | T45 | T46 |
| The comparison under causes fixed beforehand (merged 13) | T54, T55 | T55; T56 |
| The window's scale (ruled 2026-12-19) | T53, T58 | T55; T61 |
| Every rounding named (N3) | T24, T53 | T13; T55 |
| No doubles in the breaker (H3, as entry 18 amends it) | T18 | The gate's lints |
| The same breaks in debug and release (X11, as entry 19 extends it) | Nothing to build | T25, T30 |
| Six refusals, each with a fixed name (A4, with `piece_range` and `step_differs`) | T18, T19, T23 | T13 (each caused; the names table); T38 |
| A declaration states its name, its step and its ranges (guide section 2) | T20, T21, T23 | T13 (Exact's declaration; `step_differs`); T14 |

**Ruled rows this milestone does not build,** and so have no task here: the state "found on the
second try", since no hyphens are made; a line more or fewer (44) and the soft limits crossed when
the author asks "must" (59); kept answers and their softenings (27, 71); the TeX scheme (69); the
settling need and the laps (70 and the settling ruling). Each has a later step in the plan.

**A ruled claim met by a bound, not a case.** The brief asks for "a running total near its limit,
refused and never turned into a ceiling". Under A2's ranges and the pieces limit, a total cannot
pass 128 bits, so no case can reach the refusal; T13 holds the bound's case at its edge instead.
Whether that meets the brief is the lead's to put to the owner, as X8 was for the first step.

### 8.2 Every task, and the rule it serves

Every task in section 5 names the rules it serves; **no task is without one.** T17 is a marker,
not a task.

| Rule | Tasks |
|---|---|
| W1, W2, W3 | T6, T7, T25, T30, T32 to T34, T36 to T41 |
| Decisions 1, 5, 6, 9, 12, 13, 15, 28 to 31, 35, 36, 40 to 42, 51 to 61, 63, 74 | T11 to T16, T18 to T29, T45 to T51, T53, T58 to T61 |
| Merged 1, 13, 14, 15 | T45 to T47, T54 to T56, T58 |
| N3, the scale ruling, `line_place` | T21, T24, T53, T58 |
| H3, H7 to H12, H14 | T18, T19, T35 to T44, T59 |
| X1, X2, X4 to X7, X11, X12 | T11 to T16, T25, T38, T46, T54, T59 |
| P5 | T31, T47, T58 |
| A5, A7 to A9, A3a; roster sections 4 and 7, steps 4 to 11 | T1 to T5, T10, T25, T32, T35 to T44, T63 |
| B2, B3, B5 to B8, B10, B10a, B11; M2 to M4 | T10, T15, T37 to T44 |
| Entries 2, 3, 4, 10, 11, 13, 14, 18, 19, 21, 24 | T2, T3, T18, T53 |
| R10 | T49, T60 |

### 8.3 What does not agree, for the lead

1. **The order and the plan name different eight steps.** The order lists B2w among Milestone 1's
   eight and leaves out C1; the plan puts C1 on the path by choice and B2w beside it. This plan
   follows the plan: C1 is in (T45 to T47) and B2w is off the path (T32 to T34).
2. **Decision 2.** The brief's section 14 calls it unruled; the plan says merged 4 went with the
   ruled decision 6 and the scale. Its content is held by decision 12, the scale ruling and N3.
3. **Stale labels in the brief's section 4a.** Questions 1 and 4 are marked "Proposed", though
   decisions 41 and 42 rule them.
4. **Field 4 is "Hard" in the brief's section 5;** decision 59 (ruled) and section 4's table make
   the loosest strain allowed a soft limit.
5. **Decision 60 and the fourteen causes.** Decision 60 says the letters' loss is among the listed
   differences; the fourteen do not list it. Nor do they cover "balanced" (31) or the limit of
   300. Ruled 2026-12-20 (J1b): the fourteen become seventeen.
6. **The body-preset figure of 61,128.76** (brief, section 6). Closed 2026-12-20 by ruling A1: the
   free last line pays the neighbour charge, 3,000, outside the square, so the figure is now
   64,128.76 and the brief says so.
7. **The plan's wording of a line's cost** ("the square of the score plus the per-line charge")
   can be read against the brief's Exact row and its 121,000,000 bound. Reading 2.5.1.
8. **The plan's citations of the brief's section 17** (points 3, 4, 17 to 22) do not match the
   brief, whose section 17 has eighteen points: the forcing limit is 2, the lone word's field 1,
   the TeX target 13, installing TeX 14, resuming 15, the pause 16, rise and fall 17, TeX's unit 18.
9. **The layering's section 5** says `piece.rs` and `scheme.rs` do not change when TeX is built;
   this plan leaves out what TeX needs, so they will (section 9).
10. **The layering's 4.5** has Exact handed a standing give of nought; here Exact reads it.
11. **The brief says a loose line is reported** (sections 2a and 6), but no fixed name exists for
    it. Not in this milestone.
12. **A limit on pieces** gives "a named fallback" in the brief's table, but no fallback names it.
    Reading 2.5.4.
13. **Decision 31 is ruled "from rules number 1";** J2 removes today's balanced path before any
    rules number exists, so it applies the ruled meaning early.
14. **The roster's builder row and entry 21 differ** on the breaker's builder: Opus 5.5 by the
    roster as it stands, Fable 5.2 as the entry proposes.

Nothing here contradicts the guide's ruled rules. Where this plan leans on an unruled passage of
the guide (S3, S7, F1 to F3, H3, the parts table), section 3 lists the amendment it waits for.

### 8.4 Run again, 2026-12-20, with the interface's revision (task T6)

Run against the brief, the guide and the roster as they stand, after the stub (T7), the walk of
table D (T9) and the ruling of `piece_range`.

**A ruled rule with no task:** none found. The new or changed rows each have a task that builds
them and one that proves them: `piece_range` (T19, T23; T13), the declaration's step (T20, T21,
T23; T13, T14), and the brief's "a candidate line past a limit is ruled out on its own" (T22;
T13), which had no case before.

**A task with no rule:** none. Section 9 is a list, not tasks.

**Against the guide and the standard,** for the lead:

1. **The declaration.** Before this revision the interface left out the step, against guide
   section 2's ruled "Declaration". It now holds it; how the step is checked is the lead's
   reading, and its refusal, `step_differs`, was ruled the same day.
2. **The request.** Answered: the owner ruled on 2026-12-20, "yes, rule the request's meaning,
   but tech debt it" (`docs/TECH_DEBT.md`, "The meaning of "request" was changed to fit the
   interface the day it was ruled"). Guide section 2's "Request" is now the pieces, the widths
   and the settings the search reads, with the scheme handed over beside it, so the guide and
   the type `Request` agree.
3. **Honest matches.** The enums that will grow are not marked `#[non_exhaustive]` (the lead's
   decision, a build choice), so standard section 2's guard, "adding a variant forces every
   `match` on it to be visited", holds in every crate.
4. **Reading 11 and the layering's 4.4.** The layering promises the search "checks every number
   against the scheme's ranges before asking". The one line first fit must take when no end fits
   is asked even past them, since nothing can take its place.
5. **Held for the owner (amended by addendum 3, 2026-12-20):** whether a paragraph's only line pays
   the lone-last-word charge, and the headline preset's fields 10 and 11. Field 4's range is
   narrowed at 2^37 (reading 29 of the orders), which he is told.
6. **"Bound".** `docs/WORDS.md` proposes "bound" only for a rounded result; the brief says
   "bound" for the memory bound. The field is named `most_memory_difference` to keep clear of it.

## 9. What the TeX scheme will change in this interface

The walk of the scoring paper's table D against this interface (task T9) found that these will
need a change to the interface when the TeX scheme is built. The owner ruled that TeX is built
once, after Milestone 1 (decision 69). **Both builds will be changed together at that time,**
against one amended interface; neither is changed alone, so they stay comparable. Each row names
the paper's row.

| What changes | The paper's row | What is done now |
|---|---|---|
| `succeeded` answers only yes or no. TeX's looseness asks for a line more or fewer, and the end of a try must then choose among ways of different line counts, which a bool cannot say | D3 | Left as it is |
| `BreakPoint` lacks TeX's three further fields: what the break carries on to the next line, what it adds if not taken, and what is dropped after it, since TeX drops more kinds than spaces | D9 | Left as it is |
| Widths below nought are refused. TeX takes negative widths and glue whose shrink passes its width, so the piece ranges and the proved stop of section 4.4 change, and the proof is redone | D13 | Left as it is |
| A forced break inside a paragraph. TeX's forced charge enters its own way, and `BreakKind` gains forced and other kinds; ruling A5's small rule on forced breaks changes | D11, D13; E2 | Left as it is |
| `TieOrder` gains TeX's order, which follows TeX's walk of its open starts | D16 | Left as it is; the compiler stops at every match when a variant is added |
| `FallbackRun` gains "keep the last start alive", which is not a fallback in the guide's ruled sense | D14 | Left as it is; the compiler stops at every match when a variant is added |
| `Settable` may gain an answer for TeX's rescue of an overfull line; the paper names none yet | D13, D14 | Left as it is; the compiler stops at every match when a variant is added |
| `Finding` gains a line reported as underfull, since emergency give is not drawn | D19 | Left as it is; the compiler stops at every match when a variant is added |
| `FallbackReason` and `Method` gain the states and methods a second try and a line more or fewer bring: `whole_paragraph_with_hyphens` and `forced` are spelled already | D2, D3; the brief's section 6 | Left as it is; the compiler stops at every match when a variant is added |
| The thinning of candidates by the memory bound, inside the search | D15 | The field is held now; Exact declares `None` and the search thins nothing |
| The step. TeX declares one scaled point, 3,175/4,096 of a guide unit; Numbers' sharing still counts units, so `set.rs` and `Line::places` must convert or name no unit (the layering's risk 3), and Numbers gains a rounding cause for TeX's steps | D18 | The step is held now, with its refusal `step_differs` |
