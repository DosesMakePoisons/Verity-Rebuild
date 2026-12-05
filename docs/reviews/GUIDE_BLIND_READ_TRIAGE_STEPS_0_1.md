# Triage of the blind read: findings for steps 0 and 1

**Who asked and why.** The owner asked on 2026-12-05 for the 21 findings of
`docs/reviews/GUIDE_BLIND_READ.md` that first hurt step 0 or step 1 to be sorted before the
Numbers part is ruled and built. The blind reader saw only the guide, so each finding was
tried against the other documents and against the gate program.

**What was read.** `docs/BUILD_GUIDE.md` (draft 5), `docs/AGENT_ROSTER.md`,
`docs/CODE_STANDARD.md`, `README.md`, `docs/proofs/GUARD_TRIALS.md`,
`docs/briefs/NUMBERS_BRIEF.md` (draft 2), `docs/briefs/NUMBERS_GUIDE_CHANGES.md`, the
workspace `Cargo.toml` and `clippy.toml`, `.claude/agents/fault-planter.md` (one line, found
by a search), and in `xtask/src/`: `faults.rs`, `parts.rs`, `hygiene.rs`, `budget.rs`,
`steps.rs` and parts of `gate.rs`. No gate was run and no tool was run, so nothing here
rests on a check that was not made.

**The verdicts.** Disproved: words on the page show the finding is wrong, or both rules can
hold. Answered elsewhere: another document or the gate program settles it. Covered: a
decision of the Numbers brief settles it if ruled as recommended. Open: real, and nothing
answers it.

## Counts

| Verdict | Count | Findings |
|---|---|---|
| Disproved | 2 | 0.3, 0.9 |
| Answered elsewhere | 6 | 0.1, 0.2, 0.4, 0.6, 0.10, 0.11 |
| Covered by the Numbers brief | 8 | 1.1 to 1.8 (1.1, 1.4, 1.7, 1.8 in part) |
| Open | 5 | 0.5, 0.7, 0.8, 1.9, 1.10 |
| Total | 21 | |

**No open finding blocks Numbers.** Eight findings are settled for Numbers only if the
owner rules the brief's decisions; section 3 below names the decision each one waits on.

## 1. The table

"Blocks" means: must be settled before Numbers is built, beyond ruling the brief itself.

| Finding | Verdict | Where or why | Blocks |
|---|---|---|---|
| 0.1 | Answered elsewhere | Roster 3 and 7; `faults.rs`; tool default | no |
| 0.2 | Answered elsewhere | `parts.rs`; rest is decision 14 | no |
| 0.3 | Disproved | B7: over budget fails "when it ends" | no |
| 0.4 | Answered elsewhere | Roster 3 and 6; standard 2; README | no |
| 0.5 | Open | "never killed" against "ended only on..." | no |
| 0.6 | Answered elsewhere | `gate.rs`, `maps.rs`: three maps; step 4 | no |
| 0.7 | Open | B2 is labelled proposed; B3 is ruled | no |
| 0.8 | Open | Header omits two rulings | no |
| 0.9 | Disproved | Guide section 24, row 13 names it | no |
| 0.10 | Answered elsewhere | Standard 1, 2, 7; `Cargo.toml`; roster 3 | no |
| 0.11 | Answered elsewhere | Roster 3, fault planter; roster 6, step 8 | no |
| 1.1 | Covered, in part | Decisions 8, 10; change 5 | no |
| 1.2 | Covered | Decisions 8, 17; change 5 | no |
| 1.3 | Covered | Decisions 8 to 11, 17; guide section 25 | no |
| 1.4 | Covered, in part | Decision 7(a); Ang 5, Ang 6 | no |
| 1.5 | Covered | Decisions 2, 12, 13, 16; changes 1, 4 | no |
| 1.6 | Covered | Gen 7; decisions 2, 9; change 5 | no |
| 1.7 | Covered, in part | Len 5; Rnd 5 `scale`; decision 5 | no |
| 1.8 | Covered, in part | Gen 5; section 5 (L9); standard 2 | no |
| 1.9 | Open | Labels are as the finding says | no |
| 1.10 | Open | No rule says what earns a row | no |

## 2. Each finding

### Step 0

**0.1 X6 and B2 against B7. Answered elsewhere.**

- The roster's fault planter may change "A throwaway worktree only" (roster section 3), and
  its role file says "In a throwaway worktree, plant at least one fault".
- The roster's hook limits B7 to "an edit to the source or inputs of the worktree under
  test" and adds "The gate may still write its logs" (roster section 7).
- The Deep gate hands planting to `cargo-mutants` with `--output target` and without the
  tool's `--in-place` option (`FAULT_PLANTING_ARGS` in `xtask/src/faults.rs`). By that
  tool's own default it plants in a copy of the tree. **Not verified here:** no file in the
  repository says "copy", and I did not run the tool. The gate also writes
  `target/gate-diff.txt`, which is in the build folder.
- The guide still needs a line. Proposal, added to B7: "The gate's own fault planting is
  done in a copy of the tree, and the gate writes only into the build folder."

**0.2 Section 9 notes against the table and H8. Answered elsewhere; the rest is covered.**

- The gate program already reads the note one way. In `xtask/src/parts.rs` Numbers may use
  nothing (`may_use: &[]`), so "Numbers may use Document" cannot pass the gate. The script
  host and the window may use Numbers and Document whole, as crates. A crate's tests may
  also use the stand-in engine ("A crate's tests may also use the stand-in engine").
- "Plain types" is still undefined in the guide. Decision 14 of the brief puts the
  question: it "reads section 9's 'plain types of Numbers' as types with their operations".
  The note on change 8 in `NUMBERS_GUIDE_CHANGES.md` says the guide would "say whether 'the
  plain types of Numbers' includes their operations". No wording is drafted yet.
- One small difference to know of: the gate would let the tests of Numbers use the stand-in
  engine, while the brief says Numbers uses no other part "in its tests too". The gate
  allows more than the brief asks; nothing breaks.
- The guide needs a line. Proposal, in place of the two notes: "Any part may also use the
  crates of Numbers and Document, their types and their operations. A part's own tests may
  also use the stand-in engine. H8 allows these two exceptions and no other. Numbers itself
  uses nothing." This waits on decision 14.

**0.3 B6 against B3. Disproved.**

- Both rules hold together. B7 says: "A gate that runs over its budget is marked failed
  when it ends" and "a running gate is never killed". So a gate that is over budget is
  still running, and the watchdog has something to report. B7 also says "The watchdog only
  reports". Nothing in B6 says the watchdog guards the budget.
- An aside, not the finding: the code differs from B6 in two small ways. `steps.rs` reports
  when a step is "still running after" 180 seconds, not after three minutes of silence, and
  it does so in every gate, Quick included. B6 says "goes silent" and "Full and Deep".

**0.4 X6 against B3. Answered elsewhere.**

- The list is not made by the Deep gate. The roster gives it to the fault planter, who
  produces "The list for rule X6: rule, fault, the test that caught it, or 'nothing caught
  it'" (section 3), at step 8 of section 6: "The fault planter fills in the X6 list."
- The standard says the gate's run is not enough alone: "A clean mutation run with no such
  list does not satisfy X6" (section 2). The README places the lists in `docs/proofs/`.
- For Numbers the brief adds: "At step 1 the whole part is changed code (B3)".
- Still unsaid anywhere: no gate checks that the list exists or is complete. The guide
  needs a pointer. Proposal, added to X6: "The fault planter makes the list for each part
  (roster section 6). The Deep gate's planting in changed code (B3) adds to it and does not
  replace it."

**0.5 B7 against itself. Open. Does not block Numbers.**

- The words are as quoted: "a running gate is never killed" and "A gate that hangs is ended
  only on the owner's or the supervisor's word, never by the agent that started it". A hung
  gate is a running gate, and it can be ended only by killing it. `steps.rs` repeats the
  first half only: "The step is never killed (build guide B7)".
- Proposal: "No agent kills a running gate. A gate that hangs is ended only on the owner's
  or the supervisor's word."

**0.6 M2 and M3 against M1. Answered elsewhere for now; a line is needed before step 4.**

- The gate program saves and checks three maps only: `named_maps` in `xtask/src/gate.rs`
  returns three, and `maps.rs` says "The three maps, each as the text of one Markdown
  file". The guide agrees on timing: at step 4 "the project map (M7) joins the map tool".
- From step 4 the finding is real: nothing says whether M2 to M5 cover the project map.
- Proposal, for M1 or M2: "M2 to M5 cover the three code maps. The project map is made on
  request from an open project (M7) and is never saved in the repository."

**0.7 B3 rests on B2. Open. Does not block Numbers.**

- The labels are as the finding says: B2 ends "(proposed)" and B3 "(ruled 2026-12-03)".
- Other ruled text already names the gates: the guide's header ("the first gate budgets
  (Deep included)"), section 25, and the roster, ruled 2026-12-03, which names the Quick
  and Full gates. None of them rules what each gate holds.
- Proposal, as B2's label: "(ruled in outline: three gates named Quick, Full and Deep, by
  the budget rulings of 2026-12-03 and 2026-12-04; what each gate holds is proposed)".

**0.8 Header against B3 and B7. Open. Does not block Numbers.**

- The header says the owner ruled "on 2026-12-03" and "The rest of the guide still waits on
  his ruling". B3 carries "(ruled 2026-12-04)" and B7 a second "(ruled 2026-12-03)" for
  shell commands, which the header does not list.
- Proposal: "Rulings are marked on the rules themselves; the latest is dated 2026-12-04.
  Every rule not marked ruled still waits on his ruling."

**0.9 A1, "Its name". Disproved.**

- The guide itself says which repository is meant. Section 24, row 13: "the new repository
  is accepted, and its name is `verity-rebuild`". Section 25: "He named the new repository
  on 2026-12-03". The README says "This repository holds only the new code."
- A1's own sentence is still clumsy. The reader's fix ("The new one is named") costs four
  words and may be taken with the next edit; nothing depends on it.

**0.10 H7, H9 and H10 cannot be checked by a tool. Answered elsewhere.**

- Section 19 opens "A rule a tool can check is checked by a tool". That is a condition; it
  does not claim every H rule is tool-checked.
- H7: the standard's list has `unwrap_used`, `expect_used`, `panic`, `indexing_slicing` and
  `arithmetic_side_effects` (section 2), and all are set to deny in the workspace
  `Cargo.toml`. That covers the finding's "indexing, arithmetic". Its third case, outside
  code in the text engine, is excepted by the guide's own words: "Outside code, such as
  Typst and the WebAssembly runtime, is exempt from H3 to H7".
- H9: the 400 lines are checked by `xtask/src/hygiene.rs`. "One subject" has no tool; the
  standard repeats it (section 7) and the roster gives the reading to the clarity reader
  and to the reviewers, who read against the standard (section 3; W3).
- H10: `typos` checks spelling only. Plain words from section 2 are the clarity reader's
  ("Proposed changes to names, order and comments").
- A pointer would help but nothing waits on it. Proposal, in section 19: "The code standard
  says which tool holds each rule (its section 1). What no tool can hold, such as one
  subject per file and plain names, the clarity reader and the reviewers check."

**0.11 X6 has no role. Answered elsewhere.**

- Roster section 3 has the row "Fault planter", and section 6, step 8, uses it. Guide
  section 18 already points there: "The full roster ... is in `docs/AGENT_ROSTER.md`" and
  "Where the two differ, the roster governs."
- The guide's own table also leaves out the lead, the planner, the case writer, the twin
  builder, the second opinion, the finding checker and lookup. One sentence would cover all
  of them. Proposal, above the table: "This table is a summary; the roster names every
  role."

### Step 1

**1.1 "Unit" against the finer grid. Covered, in part.**

- Decision 10 makes a count of child steps "its own type", which "reaches a length only by
  a named move between grids". So N1 stays true as written: a length is a whole number of
  units, and a number on the finer grid is not a length. Decision 8 fixes one child grid.
  Change 5 adds "Child step" to section 2 and rewrites N7 to match.
- Not covered: which of T1 ("two offsets in units"), S2, S6, I5 and the section 6 table
  mean "the level's own grid". The brief leaves this out on purpose: "The six parameters as
  one thing, points, boxes and pages: Document (T1)."
- The rest does not block Numbers, which supplies both types. It must be settled in the
  Document brief, before step 2. Proposal, added to T1: "On a child page the two offsets
  are counts of child steps (N7). In S2, S6, I5 and the table of this section, 'units'
  means the steps of the page's own grid."

**1.2 N7 against section 1. Covered.**

- Decision 8: "Fixed, as one constant" and "A child of a child is on that same grid: depth
  gives no finer one". Change 5 puts it in N7: "there is no other finer grid". Decision 17
  asks whether the constant is 1,024 or 1,000.
- One loose end: section 1 (ruled) still says "a finer grid of its own". If decision 8 is
  ruled as recommended, "of its own" is no longer true and no change is drafted for it.
  Proposal: section 1 reads "may use the finer child grid".

**1.3 N7's label. Covered.**

- The brief puts every open part of N7 to the owner before anything is built: decisions 8
  to 11 and 17, with the brief's own words "nothing is built before he rules".
- The finding's "no open ruling holds step 1" is true of section 24, but the guide does
  hold step 1: section 25, item 1, "The owner rules on this guide", stands under the
  heading "Before step 1". What earns a row in section 24 is finding 1.10.

**1.4 N6 and the table against T7. Covered, in part.**

- The part is named. Decision 7(a): "Numbers says whether an angle is exactly 0, 1, 2 or 3
  quarter turns and turns two lengths by them exactly, and every other angle is shape
  work's". Ang 5 and Ang 6 fix the behaviour.
- Not covered: T7 still gives the outer box of every "turned or slanted object" to shape
  work "in strict doubles", and no drafted change excepts N6's cases. Change 9 touches only
  T7's "rounded outward".
- The rest does not block Numbers: Numbers holds no boxes (brief section 2). It must be
  settled before shape work, step 7, and is best ruled with decision 7. Proposal, added to
  T7: "For a right angle or a half turn with no skew, the box is worked exactly in whole
  numbers with the quarter turn of Numbers (N6), and nothing is rounded."

**1.5 N5 gives an angle no form; N1 does not say a length is signed. Covered.**

- Angle: decision 12 gives the range "-180 degrees inclusive to +180 exclusive" and the
  reason "each direction then has one spelling", so 360 degrees is stored as 0. Decision 13
  gives the skew its own type and range. Decision 16 says what a rounded angle out of
  range becomes. Change 4 puts decisions 12 and 13 into N5.
- Length: decision 2 and change 1 give "from -(2^53 - 1) to 2^53 - 1", so it is signed.
- Width: neither the brief nor change 4 says how many bits hold an angle. The range fits 64
  bits and Ang 3 takes "any signed 64-bit count", so the planner can fix it; nothing waits.

**1.6 N2 against N4 and N7. Covered.**

- Gen 7 is the reader's fix in other words: "Every working value fits a signed 128-bit
  whole number (N2). No operation is refused because a working value is large: a refusal
  always means the result itself does not fit."
- The case of several levels is decision 9: "a point goes up one level at a time" and "no
  working value passes 128 bits at any depth". Change 5 puts that in N7. Decision 2 is what
  keeps the widest working value inside 128 bits; the brief says the other choice makes it
  136 bits, "so Gen 7 fails".
- No change to N2's own words is drafted. If the owner wants N2 to say it, the proposal is
  the reader's: "so a product of two 64-bit numbers cannot overflow; a result that will not
  fit is a refusal."

**1.7 The "Scale" row names no rounding. Covered, in part.**

- For Numbers it is settled. Len 5: "Times a ratio is a named rounding". Rnd 5 names the
  cause `scale`, "a size or an offset times a scale ratio (T1)". Decision 5 fixes the list.
- Not covered: the table row is unchanged, and no rule says which direction a scale rounds
  in; Numbers takes the direction from the caller. That is for the Document brief (step 2)
  or placement work, not for Numbers.
- Proposal, as the row's third cell: "128-bit whole numbers, then one named rounding
  (N3)".

**1.8 N3 cannot be shown by a tool. Covered, in part.**

- Inside Numbers: Gen 5, "There is no default, no dividing sign, no short form", and the
  step 1 test in section 5 of the brief: "every public operation that can lose value takes
  a direction and a cause (X8, over the function map)".
- Across crates, in part: the standard's `arithmetic_side_effects` and `as_conversions` are
  deny for the whole workspace (`Cargo.toml`). The first stops most whole-number division
  but not, as far as I know, division by a plain non-zero number such as `count / 2`. **Not
  verified here:** I did not run the lint.
- The brief says the rest comes later: "The lint across crates comes later" and, under
  proofs not possible yet, "that no other crate rounds for itself (L9), which needs other
  crates". So it does not block Numbers. It should be settled before step 2, when the first
  other crate exists.
- Proposal, for the standard's section 2 and one line in guide section 19: "Whole-number
  division is forbidden by lint (`integer_division`) in every crate. Numbers allows it only
  in the file that holds the named rounding."

**1.9 Ruled rules resting on proposed ones. Open. Does not block Numbers.**

- The labels are as the finding says: G1 (ruled) cites F6 (proposed); F1 (ruled) cites F2
  (proposed); X10 (ruled) names "nestings", which rest on D3 and N7 (both proposed); O4
  (ruled in outline) needs O5 (proposed).
- "How to read this guide" softens it but does not settle it: under "(ruled)" it says "This
  guide's wording still needs his approval."
- Only one piece touches Numbers: X10's nestings and N7. Decision 11 covers it ("step 1
  proves one level and two"), and the brief lists X10's zooms, undos and redos as not
  provable until later parts exist.
- Proposal, one bullet in "How to read this guide": "A ruled rule that cites a proposed
  rule is ruled only as far as it stands without that rule."

**1.10 Section 24 is uneven. Open. Does not block Numbers.**

- Nothing in the guide says what earns a row. Rows 5 and 14 ask only whether R8 and R11 are
  accepted, while N6, N7 and T1 to T7 have no row.
- Numbers is not held up: the brief's decisions 7 to 11 and 17 do the work of rows for N6
  and N7, and section 25, item 1, holds step 1 until the guide is ruled.
- Proposal, one line above the table: "A row is a question the owner must answer in his own
  words, or a proposed rule the lead expects him to question. Any other proposed rule is
  ruled when he rules on the guide (section 25, item 1) or on its part's brief."

## 3. Open findings that block Numbers

**None.** Each of the five open findings (0.5, 0.7, 0.8, 1.9, 1.10) is a fault of wording or
labels in the guide, and no builder of Numbers has to choose between two readings because
of it. Their proposed wordings are in section 2.

What does stand between the guide and the build is the ruling of the brief. These findings
are settled for Numbers only by these decisions; if the owner rules one another way, its
finding must be looked at again:

- **1.1:** decisions 8 and 10 (one child grid; child steps are their own type).
- **1.2:** decisions 8 and 17 (one fixed grid; 1,024 or 1,000).
- **1.3:** decisions 8 to 11 and 17 (every open part of N7).
- **1.4:** decision 7(a) (Numbers owns the quarter turn).
- **1.5:** decisions 2, 12, 13 and 16 (ranges of a length, an angle and a skew).
- **1.6:** decisions 2 and 9, with Gen 7 (working values stay inside 128 bits).
- **1.7:** decision 5, with Len 5 and Rnd 5 (the cause `scale`).
- **1.8:** Gen 5 and the step 1 test of brief section 5 (no decision; ruled with the brief).
- **0.2, the rest of it:** decision 14 (whether "plain types" includes operations).

Four leftovers are not for Numbers but have a step by which they are needed. All four
wordings are proposals:

- **Before step 2 (Document), from 1.1.** T1 gains: "On a child page the two offsets are
  counts of child steps (N7). In S2, S6, I5 and the table of this section, 'units' means
  the steps of the page's own grid."
- **Before step 2, from 1.8.** The standard gains: "Whole-number division is forbidden by
  lint (`integer_division`) in every crate. Numbers allows it only in the file that holds
  the named rounding."
- **Before step 4, from 0.6.** M1 or M2 gains: "M2 to M5 cover the three code maps. The
  project map is made on request from an open project (M7) and is never saved in the
  repository."
- **Before step 7 (shape work), from 1.4.** T7 gains: "For a right angle or a half turn
  with no skew, the box is worked exactly in whole numbers with the quarter turn of Numbers
  (N6), and nothing is rounded."
