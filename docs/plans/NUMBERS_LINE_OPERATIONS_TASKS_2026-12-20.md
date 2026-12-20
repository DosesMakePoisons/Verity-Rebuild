# Numbers: a line's badness and sharing by weights

## The plan and the task list for the first build step (B1a)

**Written 2026-12-20 by the planner, on the lead's order, from the owner's word of that day:
"yes, commit and push, then start the planner. We are looking for the most economical and
efficient, yet dynamic and open way to layer and scaffold all of this code."** This is the
roster's plan and task list (W2) for step B1a of `docs/plans/CONSOLIDATED_PLAN_2026-12-19.md`:
the two operations in Numbers, built twice under roster rule W1.

**Amended 2026-12-20, after tasks T1, T2 and T5.** The owner ruled Q1 to Q8 as recommended, and
said yes to section 3.9 of `docs/briefs/NUMBERS_BRIEF.md` (on `main` at commit 25ed3a3). That
section is now **the one source** for what the two operations do. Section 3 of this file points
to it and no longer repeats it, so the case writer and the builders are given one version. The
lead compiled the interface (T5). This writer reran the agreement check (T4, section 7). Nothing
here says the step is done or right: the gate and the owner decide.

It is for the builder, the twin builder, the case writer, the fault planter, the clarity reader,
the finding checker, the lead and the owner. (Added later by the lead: as built, the kept build
was made by a Claude builder on a smaller model than the roster's table gives for Numbers, and
the twin by a ChatGPT model. The plan was written before that choice was made.) Where these
operations sit in the breaker's layers is in `docs/plans/BREAKER_LAYERING_2026-12-20.md`.

Short names: "the brief" is `docs/briefs/TEXT_ENGINE_BRIEF.md`, draft 7; "the Numbers brief" is
`docs/briefs/NUMBERS_BRIEF.md`, and "3.9" is its section 3.9; "the guide" is
`docs/BUILD_GUIDE.md`; "the standard" is `docs/CODE_STANDARD.md`; "the plan" is the consolidated
plan, revision 2. Lin 1 to Lin 8 are the statements of 3.9.

## 1. What is ruled

- **Guide N3** (ruled 2026-12-19; "of the size" ruled 2026-12-20): the badness of a line is
  worked in Numbers by the cause `line_badness`, one hundred times the cube of the size of its
  strain, rounded once to the nearest hundredth, never more than 10,000; a length is shared out
  by weights in Numbers, each place taken once from the running total, to nearest, by the cause
  `line_place`.
- **Guide section 2** (ruled 2026-12-20): shortfall, give, strain, badness and weight. A squeezed
  line and a stretched one of the same strain have the same badness.
- **Section 3.9 of the Numbers brief** (ruled 2026-12-20, "yes, rule the eight, commit and push,
  but tech debt it"; then "yes, commit and push, but tech debt it" for the section with its
  closing list of workings). The debt is in `docs/TECH_DEBT.md` as "Section 3.9 of the Numbers
  brief carries workings the owner did not word".
- **Section 7 of the Numbers brief:** its paragraph on sharing is marked replaced, keeping the
  caller's fixed order, shares that add up to the whole, and the two refusals.
- **`docs/briefs/ROUNDING_CAUSES.md`:** `line_badness` and `line_place` are ruled, and go in with
  the two operations.
- **Standing rules** that bind this step: 128-bit working (N2); refusals as values with fixed
  names (H7; Gen 4); no outside code in Numbers (H14); Numbers built twice (roster W1); Numbers
  extended before the breaker is begun (guide section 10, step 11).

**Not ruled:** the three refusals' one-line sentences, which the owner words (3.9, Lin 8), and
the workings named in 3.9's closing list, which he accepted without wording them.

## 2. The public interface

Compiled on 2026-12-20 by the lead (task T5), in a throwaway stub outside the repository, against
the real `verity-numbers` crate, under the workspace's full lint list, with a separate test
program calling each function. The stub and its caller built clean, and the caller's test passed.

```rust
// verity_numbers::rounding: one variant added
pub enum Cause { Typed, Scale, ParentGrid, WorkingLimit, LinePlace, LineBadness }
// LineBadness.name() == "line_badness"

// verity_numbers::refusal: three variants added, after SkewRange and before WorkingFault
//     StrainRange   // strain_range
//     NoWeight      // no_weight
//     WeightRange   // weight_range

// verity_numbers::line: a new file, src/line.rs, and `pub mod line;` in lib.rs
pub fn badness(strain: Ratio) -> Result<Rounded<Decimal>, Refusal>;
pub fn share_by_weights(total: Length, weights: &[i64]) -> Result<Vec<Rounded<Length>>, Refusal>;
```

- **No `#[must_use]` on either function.** Clippy refuses it there (`double_must_use`), because
  `Result` and `Rounded<T>` are already marked must-use, so nothing is lost.
- **The types resolve as written:** `verity_numbers::ratio::Ratio`,
  `verity_numbers::decimal::Decimal`, `verity_numbers::length::Length`,
  `verity_numbers::refusal::Refusal` and `verity_numbers::rounding::Rounded`.
- **Not compiled:** the two enum additions (`Cause::LineBadness` and the three refusals), since
  they cannot be added outside Numbers. They stay as written. The builders' first Quick gate
  (T10, T12) is their first build.
- **Owed by the lead:** the exact types above are now to be written into 3.9, which said they
  would be fixed after T5. Until then, this section is the one place they are written.

Neither function takes a direction or a cause from its caller, since the ruling fixes both
(3.9, point 1). Both sit in one file of one subject; the clarity reader may propose a split.

## 3. The contract of each operation

**Section 3.9 of the Numbers brief is the one source.** The builders build from it, and the case
writer writes cases from it. This file does not restate it. In particular, take from 3.9 alone:

- Lin 1 to Lin 5, the badness of a strain, with the proof that no badness ends in an exact half;
- the worked table for badness, with its row for 4,442/957 (just below the ceiling, 10,000.00
  with a loss above nought) and its note on (2^37 - 1)/2^37;
- Lin 6 to Lin 8, sharing by weights, and the worked table for sharing;
- what the statements add to the proofs (X4, Gen 4, X8, X12);
- the closing list of workings taken into the ruling.

This file's earlier draft of the contract differed from 3.9 in three places, and 3.9 is the one
that stands: the new row for 4,442/957; "exactly two decimal places" in Lin 2; and the reworded
note on (2^37 - 1)/2^37, whose bottom is the largest allowed, so that 1,000,000 times its cube
passes 2^127.

**What this file adds, beside 3.9:**

- **The comment on `Cause::LinePlace`** is widened to its ruled meaning (`ROUNDING_CAUSES.md`):
  a position along a line, rounded to the nearest, once from the running total, with sharing by
  weights rounding under it. The variant and its name do not change.
- **The existing tests match on every cause and every refusal.** `tests/cases/general_cases.rs`
  holds a list of five causes and two matches on `Cause`; `tests/cases/support.rs` holds a list of
  eleven refusals and a match on `Refusal`; `tests/cases/fault_cases.rs` holds a match on
  `Refusal`. Once the new variants are added, the crate's test program does not build until each
  of these takes them. Tasks T10 to T13 say who adds them.
- **Every new public item** has a comment, an `# Errors` section and a used-by list, which reads
  "none yet" (H11).

## 4. The questions put to the owner

**All eight ruled on 2026-12-20, as recommended** ("yes, rule the eight, commit and push, but
tech debt it"), and written into 3.9 (task T2). They are kept here as the record, since 3.9 cites
them as "points 1 to 8".

- **Q1. The public names.** Recommended: `line::badness(strain)` and
  `line::share_by_weights(total, weights)`, in one new file, `src/line.rs`, with the refusals
  `strain_range`, `no_weight` and `weight_range`. Neither takes a direction or a cause, since the
  ruling fixes both. Other choices: a method on the ratio, `Ratio::line_badness`; or a rounding
  handed in, as every other named rounding in Numbers takes one, though only one value would be
  allowed.
- **Q2. What badness takes.** Recommended: the strain, as an exact ratio. A ratio cannot have a
  bottom of nought, so a give of nought never reaches Numbers, and the scheme settles that line as
  the brief's decision 58 says. Other choice: the shortfall and the give as two numbers. Then
  Numbers needs a rule for a give of nought (refuse it; give 10,000, as TeX does; or give nought
  when the shortfall is nought too), and two numbers of one kind can be swapped by mistake.
- **Q3. A strain below nought.** Recommended: the badness of its size, so a strain of -1/2 gives
  12.50, as in TeX and the paper. Other choice: the formula as the guide words it, which gives
  -12.50, so a squeezed line would score better than a perfect one. If the owner takes the
  recommendation, guide section 2 and N3 need the words "of its size" (an amendment).
- **Q4. The loss at the ceiling.** Recommended: the true loss, the result minus the exact value,
  which always fits by Lin 4. Other choice: a separate answer, "at the ceiling", with no loss. That
  is one more public type, and the loss would no longer always be what N3 says it is.
- **Q5. The limit.** Recommended: 2^37 for the strain's top and bottom, ends included, as the
  brief's proof uses, refused by the new name `strain_range`. Other choice: reuse
  `unrounded_range`, which would not say what was wrong.
- **Q6. Places or shares.** Recommended: hand back the places, each with its own loss, since each
  is the rounding; a share is one subtraction. The breaker sets each piece from a place. Other
  choice: hand back the shares. A share's error is then the difference of two losses, not the loss
  of any one rounding.
- **Q7. Weights that cannot share.** Recommended: refused, as the ruled Numbers brief had it on
  2026-12-10 (section 7): `no_weight` for no weights or all nought; `weight_range` for one below
  nought or a sum past 2^63 - 1. The breaker never shares where there is no give. Other choices for
  all-nought weights: share as if they were equal; or give everything to the last.
- **Q8. The Numbers brief's section 7.** It was ruled on 2026-12-10 that the spare units go to the
  largest leftover fractions, so ten among three equal shares is 4, 3, 3. N3, ruled on 2026-12-19,
  takes each place from the running total, which gives 3, 4, 3. Recommended: N3 governs, as its own
  words say it replaces the earlier ruling; section 7's contract is withdrawn, keeping its two
  refusals and its "parts in a fixed order given by the caller"; and the brief is amended (task T2).

## 5. The ordered task list

Each task is one subject, under about 400 changed lines (standard, section 10). "Done when" is how
it is known to be finished. A gate that passes is the gate's word, not the agent's (roster A1).

**T1. The owner answers Q1 to Q8.** **Done 2026-12-20:** all eight as recommended.
- Serves: N3; standard, section 9 (a published name needs a ruling); Gen 4.

**T2. The lead writes the answers in.** **Done 2026-12-20,** on `main` at commit 25ed3a3: 3.9
added, with a closing list of workings; section 7's paragraph on sharing marked replaced;
`ROUNDING_CAUSES.md` amended. A checker confirmed every row of 3.9 in exact fractions, and seven
changes of wording were made, one of them the new row for 4,442/957. The owner said yes to 3.9.
- Serves: W1 ("from the same brief"); A5; H10; N3.

**T3. The word keeper reads the amendment.** **Running** as of this amendment.
- Reads: 3.9, guide section 2, `docs/WORDS.md`. Writes: `docs/WORDS.md`.
- Done when: shortfall, give, strain, badness, weight, share and ceiling each have a written
  meaning there, and every clash is listed with its file and line. One is known already: "place" is
  a position along a line in N3 and 3.9, a slot where a line may stand in the briefs, and a count
  of decimal places in N8.
- Serves: H10; roster section 4 (before a part is built on a brief).

**T4. The planner runs the agreement check again.** **Done 2026-12-20:** section 7.
- Serves: W2.

**T5. The lead compiles the interface.** **Done 2026-12-20:** see section 2. `#[must_use]` came
off both functions (`double_must_use`); the two enum additions could not be compiled outside
Numbers. Still owed by the lead: the exact types written into 3.9.
- Serves: W2 (the plan fixes the interface); standard, sections 1 and 2.

**T6. The lead sets up the work.**
- Writes: three worktrees from one commit of `main`, each with its own build folder:
  `numbers-line-build`, `numbers-line-twin` and `numbers-line-cases`. Three orders, each beginning
  with who asked for the work and why. The twin builder's order is a written hand-off file.
- Note: a fresh worktree has no build of the gate's guard, and the owner builds it there before
  any agent can work in it.
- Done when: the three worktrees stand on one commit and the three orders are written.
- Serves: A8, B5; A9; roster section 7 (written hand-offs).

**T7. The case writer writes the badness cases.**
- Reads: the guide, 3.9, section 2 of this file. May not read: either build.
- Writes: `crates/numbers/tests/cases/line_badness_cases.rs`, its rows in a `.cases` fixture where
  they are a plain table (standard, section 7), and its line in `tests/cases.rs`.
- Beyond 3.9's table, also: a strain made as 2^38 over 2, which is taken as 2^37 over 1 (Lin 1);
  a strain of (2^63 - 1)/1, which must be `strain_range` and never `working_fault`, showing the
  check comes before any working (Lin 5); and `Ratio::new(1, 0)` refused as `zero_bottom`, showing
  that a give of nought cannot be asked (Lin 1).
- Done when: every row of 3.9's badness table, and each case above, is a named case citing its
  statement (X4); each refusal is caused; the losses of the near-100 rows are worked out; the
  tests walk their lists and name every failure (X1, X2); and they use the public interface of
  section 2 alone, and nothing but Numbers (H14).
- Serves: Lin 1 to Lin 5; N2; N3; X1, X2, X4, X5; A2; roster step 4.

**T8. The case writer writes the sharing cases.**
- As T7, in `crates/numbers/tests/cases/line_share_cases.rs`, for every row of 3.9's sharing
  table, and for these properties on each case: the shares add up to the total; the last place is
  the total with nothing lost; a weight of nought has a share of nought; weights in one proportion
  give the same places; and a negated total gives negated places and negated losses (Lin 7).
- Beyond 3.9's table, also: weights 0, -1, 0, which must be `weight_range` and not `no_weight`
  (Lin 8 and the closing list); and a total at each end of a length's range, whose places are
  never refused (Lin 7).
- Done when: as T7.
- Serves: Lin 6 to Lin 8; N3; the brief, decision 35; X1, X2, X4.

**T9. The case writer writes the seeded scan.**
- Writes: one scan of strains and one of sharings from fixed seeds (X12), checked against the case
  writer's own reckoning. The reckoning checks the defining property of each answer (for badness,
  that twice the gap between the answer and the exact value is less than one hundredth, or that the
  strain is past the ceiling with a loss below nought; for sharing, the same for each place, and the
  negated total's places), rather than working it again the same way. Also a short note of the
  method and three examples worked by hand, for a person to review (X7), which also checks 3.9's
  proof that no badness ends in an exact half.
- Done when: the scans run with stated seeds and counts, and the method note exists.
- Serves: X7, X8 (as 3.9 says it is met), X12; Lin 2, Lin 3, Lin 7.

**T10. The builder builds badness.**
- Reads: the guide, the standard, 3.9, this file, the existing Numbers code. May not read: the
  twin's work, the case writer's new cases.
- Writes, in `numbers-line-build`: `Cause::LineBadness`; `Refusal::StrainRange`, its name and a
  proposed sentence; `src/line.rs` with `badness`; `pub mod line;` in `lib.rs`; comments with
  `# Errors`, the bounds of Lin 4 beside the working, and used-by lists; its own checks in
  `tests/cases/build_cases.rs`; the maps (M2).
- Also: the new variants added to the existing lists and matches in `general_cases.rs`,
  `support.rs` and `fault_cases.rs` (section 3), so that the test program builds. Only the ruled
  names go in, each in its stated place; the case writer checks these lines at T14.
- Done when: the Quick gate passes in its worktree.
- Serves: Lin 1 to Lin 5; N2; N3; H5, H7, H11, H12, H14; the brief, decisions 51 and 52; Gen 4,
  Gen 7; Rnd 2, Rnd 4; Dec 1.

**T11. The builder builds sharing.**
- Writes: `Refusal::NoWeight` and `Refusal::WeightRange`, with names and proposed sentences, and
  in the existing lists and matches as in T10; `share_by_weights` in `src/line.rs`; the widened
  comment on `Cause::LinePlace`; its own checks; the maps.
- Done when: the Quick gate passes.
- Serves: Lin 6 to Lin 8; N3; the brief, decision 35; the `line_place` ruling of 2026-12-19; H5,
  H7, H11.

**T12 and T13. The twin builder builds badness, then sharing.**
- As T10 and T11, in `numbers-line-twin`, from the written hand-off. May not read: the builder's
  work, the case writer's new cases.
- Done when: the Quick gate passes in its worktree after each.
- Serves: as T10 and T11; W1; A3a.

**T14. The lead runs the cases against both builds.**
- Starts only when T7 to T13 are all done (roster step 4). Copies the case files unchanged into
  each build's worktree and runs them. Each build also writes its answers for the seeded lists in
  one plain text form, and the two files are compared line by line. The case writer checks each
  build's added lines in the existing test lists (T10, T11).
- Writes: a dated record, `docs/plans/NUMBERS_LINE_TWIN_NOTES.md`, listing every difference and
  how it is sorted: a fault in one build, a faulty case, or a question the brief did not answer.
  Only the last goes to the owner; his answer is written into 3.9. A disputed sorting goes to the
  supervisor.
- Done when: every difference is sorted.
- Serves: W1; X2; roster step 5.

**T15. The builders and the case writer mend what T14 found.**
- Each mends only its own work. T14 is run again.
- Done when: both builds pass every case and give the same seeded answers, line for line.
- Serves: W1; A2.

**T16. The owner chooses the build to keep.**
- Reads: the lead's proposal, with T14's record.
- **For the two Numbers operations, one build is kept and the other thrown away, as roster W1
  says.** The other build's worktree is kept until the commit, then thrown away. The layering
  file's section 8 sentence that both builds are kept is about the breaker alone, not this step.
- Done when: his word is recorded.
- Serves: W1 ("one build is then kept"); A3 (the reviewers then come from the other family).

**T17. The word keeper reads the kept build.**
- Reads: the new names and comments, against `docs/WORDS.md`. Writes: `docs/WORDS.md` and its
  report.
- Done when: every word used has a meaning, or each gap is listed with its file and line.
- Serves: H10; roster section 4 (after a part is built, before the clarity reader).

**T18. The clarity reader reads the kept build.**
- Reads: the standard and the changed code. Writes: a list of proposed changes to names, order and
  comments. The kept build's builder makes those the lead accepts, and passes the Quick gate.
- Done when: the list is answered, item by item.
- Serves: roster step 6; standard, sections 3, 5 and 8.

**T19. The kept build's builder runs the Full gate.**
- New files are added to git first (B8); the watchdog runs beside it (B6); nothing changes while it
  runs (B7).
- Done when: the Full gate passes and its log is kept.
- Serves: B2, B6, B7, B8; M2; H9.

**T20. The fault planter fills in the list for X6.**
- Reads: the guide, the kept build, its tests. Works in a throwaway worktree only.
- Plants at least one fault for each rule the cases cite. Among them: the cube made a square; the
  rounding sent down; a half sent toward zero in sharing; the ceiling test written the overflowing
  way; 1,000,000 times b cubed formed before the test; the ceiling moved; the sign kept on a strain
  below nought; the limit off by one either way; the range check moved after the working; each
  share rounded alone; the spare unit given to the largest leftover; the running sum taken one
  weight late; a weight of nought skipped; `no_weight` checked before a weight below nought; two
  refusal names swapped; `line_place` handed back from badness; the sign of a loss turned.
- Writes: the list of rule, fault, and the test that caught it or "nothing caught it". The lead
  keeps it as `docs/proofs/NUMBERS_LINE_FAULTS.md`.
- Done when: every cited rule has a row, and each "nothing caught it" has gone back to the case
  writer for a case and been planted again.
- Serves: X6; standard, section 2 (what satisfies X6).

**T21. The ordinary review.**
- One blinded reviewer from the family that did not write the kept build, its strongest model.
  Whoever wrote the other build sits it out (A3). Reads: the guide, the standard, the brief, the new
  code, first as a reading copy with comments hidden (B10a). Not the builder's reasoning.
- Writes: findings, each with a failing case.
- Done when: the findings file exists, or it says what was tried and that nothing was found.
- Serves: W3; B10, B10a; A3.

**T22. The finding checker tries to disprove each finding.**
- Reads: one finding and the code it names. Writes: for each, confirmed with its case, disproved
  with the reason, or unresolved with the evidence missing.
- Done when: every finding is sorted.
- Serves: W3.

**T23. The kept build's builder mends the confirmed findings.**
- Done when: the Full gate passes again (B10).
- Serves: B10; W3.

**T24. The record keeper checks the guide against the code.**
- Reads: guide N3 and section 2, 3.9, `ROUNDING_CAUSES.md`, the code's list of causes and
  refusals. Writes: a proposed correction, or "no difference", naming what it checked.
- Done when: its report exists.
- Serves: roster section 4 (after any ruling); H10.

**T25. The owner reads the new comments and words the three sentences.**
- He writes or rewrites the comments on the new public items (H11), and words the one-line
  sentence of each new refusal (3.9, Lin 8; H7). The lead asks him first whether the commit waits
  for this.
- Done when: he says the comments and sentences stand, or that they wait.
- Serves: H11; H7.

**T26. The lead closes the step.**
- Runs the Deep gate, which plants faults in the code changed since `main` (B2, B3), and reports
  to the owner: what was built, the X6 list, the confirmed findings with the count disproved, and
  the map difference, with the new public items pointed out (M3, M4). Commits on his word (A7).
  After the merge, throws away the other build's worktree and deletes the build folders (B11).
- Done when: the owner has ruled on the report.
- Serves: B2, B3, B11; M3, M4; A7; roster step 11.

Twenty-six tasks; as of 2026-12-20, T1 to T24 are done. T25 (the owner reads the comments and
words the three sentences) and T26 (the Deep gate, then the close on his word) remain. T7 to T9
and T10 to T13 ran side by side; every other task waited for the one before it.

## 6. What this step does not include

- No breaker crate, no scheme, no class edges, no line cost and no tries. Nothing calls either
  operation yet; their used-by lists say "none yet".
- No change to the window, the seam, Placement, Document or Record. Nothing is saved.
- No TeX steps, no rounding cause for them, and no letters' share of spare room.
- No sharing for other callers, such as column widths, which would carry another cause.
- No new type for a strain, and no change to `Ratio`, `Decimal` or `Length`.
- No ruling on the Deep gate's budget, and no amendment to roster W1 for the breaker's twin builds.

**Carried forward to the breaker's planner: first fit is never checked against the cheapest
answer.** A correction from the other model family's reviewer, recorded here so that the
breaker's task list inherits it. First fit takes as much as fits on each line in turn; the
try-everything checker finds the cheapest set of breaks, which is the whole-paragraph search's
answer. The two differ by design, and the brief's own worked examples show it. So the
whole-paragraph search is checked against the checker, case by case; first fit is checked against
its own stated rule, line by line, and never against the cheapest answer. The plan's step B1b,
which asks for "every case equal to BK's answer" while it builds first fit, must be read that way.

## 7. The agreement check (W2)

Run on 2026-12-20 against 3.9 and section 7 of the Numbers brief, `ROUNDING_CAUSES.md`, and the
guide's section 2 and N3, as amended.

### 7.1 Every statement of 3.9, the task that builds it, and the tasks whose cases prove it

| Statement | Built by | Proved by |
|---|---|---|
| The two public operations, in one file, taking no direction or cause (point 1) | T5 (interface), T10 to T13 | T14: one set of cases builds and runs against both builds |
| Lin 1. What badness takes | T10, T12 | T7: the limit rows, 2^38 over 2, and `Ratio::new(1, 0)` refused |
| Lin 2. What it gives, of the size, two decimal places | T10, T12 | T7: the table's rows, both signs; T9: the scan |
| Lin 3. The loss, and the true loss at the ceiling | T10, T12 | T7: the ceiling rows, and 4,442/957 with its loss above nought; T9 |
| Lin 4. The working within 128 bits | T10, T12 | T7: the rows at 2^37 and (2^37 - 1)/2^37; T20: the overflowing test, and the early forming |
| Lin 5. `strain_range`, checked first | T10, T12 | T7: the refused rows and (2^63 - 1)/1; T20: the check moved, the limit off by one |
| No exact half below the ceiling | Nothing to build | T9: the method note, reviewed by a person (X7); T21 |
| The badness table and its notes | Nothing to build | T7 |
| Lin 6. What sharing takes | T11, T13 | T8: the negative totals and the weight below nought |
| Lin 7. The places, their losses, and what follows | T11, T13 | T8: the table and its five properties; T9 |
| Lin 8. The refusals, and the order of the checks | T11, T13 | T8: the refused rows and 0, -1, 0; T20: the order turned |
| The sharing table and its notes | Nothing to build | T8 |
| What the statements add to the proofs (X4, Gen 4, X8, X12) | Nothing to build | T7, T8, T9 |
| Closing list: the limit on the ratio as held | T10, T12 | T7: 2^38 over 2 |
| Closing list: `strain_range` before any working | T10, T12 | T7: (2^63 - 1)/1 |
| Closing list: the bounds of Lin 4 and the form of the test | T10, T12 | T7; T20 |
| Closing list: no exact half | Nothing to build | T9; T21 |
| Closing list: the loss at the ceiling always below nought | T10, T12 | T7; T9 |
| Closing list: a total of either sign; weights signed 64-bit | T11, T13 | T8 |
| Closing list: one proportion, one set of places; a negated total, negated places and losses | T11, T13 | T8; T9 |
| Closing list: no place ever refused | T11, T13 | T8: a total at each end of its range; T9 |
| Closing list: a weight below nought is `weight_range` among noughts, and the order of checks | T11, T13 | T8: 0, -1, 0; T20 |
| Closing list: the three sentences proposed, and worded by the owner | T10, T11 (proposed) | T25 (his wording) |
| Closing list: the two rows added after review are worked rows | Nothing to build | T7 |

**Every statement has a task that builds it and a task whose cases prove it.** Where nothing is
built, the statement is a worked row or a piece of reasoning, and it has a proof task.

### 7.2 Every task, and the rule it serves

Each task in section 5 names the rules it serves. **No task is without one.** The rules in turn:

| Rule | Tasks |
|---|---|
| N2 (128-bit working) | T7, T10, T12, T20 |
| N3 (badness, sharing, causes, halves) | T1, T2, T7 to T13, T20, T24 |
| The brief's decisions 35, 51 and 52; the `line_place` ruling | T8, T10, T11 |
| Guide section 2 (the five words) | T3, T17, T24 |
| Numbers brief Gen 4, Gen 7, Rnd 2, Rnd 4, Dec 1 | T1, T10, T11 |
| H5, H7, H11, H12, H14 | T7, T10 to T13, T25 |
| H9, H10 | T2, T3, T17, T19, T24 |
| X1, X2, X4, X5 | T7, T8, T14 |
| X6 | T20, T26 |
| X7, X8, X12 | T9 |
| A2, A3, A3a, A5, A7, A8, A9 | T2, T6, T7, T12, T16, T21, T26 |
| B2, B3, B5 to B8, B10, B10a, B11 | T6, T19, T21, T23, T26 |
| M2, M3, M4 | T10, T11, T19, T26 |
| W1, W2, W3 | T2, T4, T5, T12 to T16, T21, T22 |
| Roster section 4 (word keeper, record keeper) | T3, T17, T24 |
| Roster steps 4 to 11 | T7, T14, T18, T26 |

**X8** ("a claim of never is checked against every item") is met as 3.9 says, by the bounds of
Lin 4 and Lin 7, the edge rows and a fixed-seed sample. The guide's words still say "every item";
whether 3.9's reading is enough for an operation over numbers is the lead's to put to the owner.

### 7.3 What does not agree, for the lead

1. **The existing tests will not build once the variants are added.** `general_cases.rs`,
   `support.rs` and `fault_cases.rs` match on every cause or every refusal. That is not in 3.9;
   section 3 and tasks T10, T11 and T14 now cover it.
2. **`ROUNDING_CAUSES.md` says `line_place` is first used by Numbers' sharing, then by the text
   seam at step 8.** The code already holds `Cause::LinePlace`, and the text seam
   (`crates/text-seam/src/cursor.rs`), the stand-in (`crates/stand-in/src/lib.rs`) and the window
   (`desktop/src/font/composition.rs`) use it today. The Numbers brief's Rnd 5 still lists four
   causes at step 1 where the code has five. Neither is new, and neither changes what is built.
3. **3.9's opening says the operations are the only public items it adds "besides the causes and
   refusals named below".** Only one cause is added, `line_badness`; `line_place` already exists.
4. **Guide N3 labels its badness sentence "(ruled 2026-12-19)" only,** though "of the size" was
   ruled on 2026-12-20, as guide section 2's label says. Mended on 2026-12-20: the label now
   gives both dates.
5. **3.9 says the exact types are written in after T5.** T5 is done, so they are owed now
   (section 2), with `#[must_use]` gone from both functions.
6. **The plan's step B1b** asks first fit to equal the checker's answer. Section 6 records the
   correction for the breaker's planner. It is outside this step.

Items 2, 3 and 5 were mended in the brief, and item 4 in the guide, on 2026-12-20; item 1 is
covered by tasks T10, T11 and T14; item 6 is outside this step (the lead's record). Nothing in
3.9 contradicts the guide's section 2 or N3 as amended. Nothing in this file now contradicts
3.9.
