# Numbers: a line's badness and sharing by weights

## The plan and the task list for the first build step (B1a)

**Written 2026-12-20 by the planner, on the lead's order, from the owner's word of that day:
"yes, commit and push, then start the planner. We are looking for the most economical and
efficient, yet dynamic and open way to layer and scaffold all of this code."** This is the
roster's plan and task list (W2) for step B1a of `docs/plans/CONSOLIDATED_PLAN_2026-12-19.md`:
the two operations in Numbers, built twice under roster rule W1. Everything here is proposed,
except what section 1 quotes. Nothing was compiled or run against Verity's code. Every figure in
section 3 was worked by hand and then checked by this writer with a short script of its own; the
case writer works each one again, apart (X7).

It is for the builder (Fable 5.2, as the roster sets for Numbers), the twin builder (GPT-6.2
Astra), the case writer, the fault planter, the clarity reader, the finding checker, the lead and
the owner. Where these operations sit in the breaker's layers is in
`docs/plans/BREAKER_LAYERING_2026-12-20.md`.

Short names: "the brief" is `docs/briefs/TEXT_ENGINE_BRIEF.md`, draft 7; "the Numbers brief" is
`docs/briefs/NUMBERS_BRIEF.md`; "the guide" is `docs/BUILD_GUIDE.md`; "the standard" is
`docs/CODE_STANDARD.md`; "the plan" is the consolidated plan, revision 2. Statements named Lin 1
to Lin 8 are this file's, in section 3. They are proposed for the Numbers brief (task T2).

## 1. What is ruled

- **Guide N3** (ruled 2026-12-19, written into the guide 2026-12-20): "The badness of a line is
  worked in Numbers by the cause `line_badness`: one hundred times the cube of its strain, rounded
  once to the nearest hundredth, and never more than 10,000. A cubed ratio is never held as a
  ratio (N4)." And: "A length is shared out by weights in Numbers. Equal shares are the case of
  equal weights. ... Each place is taken once from the running total, to nearest, by the cause
  `line_place`, so the units left over fall where that rounding puts them and the whole length is
  used exactly."
- **Guide section 2** (ruled 2026-12-20): the words shortfall, give, strain, badness and weight.
- **The cause's name** `line_badness` (the brief, decision 52). **`line_place`** is the ruled name
  for rounding a position along a line, and sharing by weights rounds under it ("yes, rule both,
  but tech debt it", 2026-12-19; `docs/TECH_DEBT.md`, "The names an author is told are fixed
  before any state has been seen").
- **Sharing in proportion** replaces the equal shares ruled on 2026-12-10 (the brief, decision
  35).
- **Standing rules** that bind this step: 128-bit working (N2); an exact half away from zero (N3);
  refusals are values with fixed names (H7; the Numbers brief, Gen 4); Numbers uses no outside code
  (H14); Numbers is built twice (roster W1); Numbers is extended before the breaker is begun
  (guide section 10, step 11, ruled 2026-12-20).

**Not ruled:** everything in sections 2 and 3 beyond these words, including every public name.
Section 4 puts what is needed to the owner. The brief's range proof (section 4, "Does the exact
cube fit?") is taken as the working of Lin 4; it is the brief's reasoning, not a ruling.

## 2. The public interface

The signatures a builder copies. Each new item is public, and nothing else is. Not yet compiled:
task T5 compiles them before anyone builds. The names wait on question Q1.

```rust
// verity_numbers::rounding: one variant added
pub enum Cause { Typed, Scale, ParentGrid, WorkingLimit, LinePlace, LineBadness }
// LineBadness.name() == "line_badness"

// verity_numbers::refusal: three variants added, after SkewRange and before WorkingFault
//     StrainRange   // strain_range
//     NoWeight      // no_weight
//     WeightRange   // weight_range

// verity_numbers::line: a new file, src/line.rs, and `pub mod line;` in lib.rs
#[must_use]
pub fn badness(strain: Ratio) -> Result<Rounded<Decimal>, Refusal>;
#[must_use]
pub fn share_by_weights(total: Length, weights: &[i64]) -> Result<Vec<Rounded<Length>>, Refusal>;
```

Why so few: neither operation takes a direction or a cause from its caller, because the ruling
fixes both (nearest; `line_badness`, and `line_place`). A parameter with one allowed value is
code for later (standard, section 9). Badness hands back the guide's own decimal, with two places,
so no new type is made. Both operations sit in one file of one subject, the arithmetic Numbers
does for a line of text; the clarity reader may propose a split.

## 3. The contract of each operation

### 3.1 The badness of a strain

- **Lin 1. What it takes.** A strain: an exact ratio, the shortfall over the give. A ratio is held
  in lowest terms with its bottom above nought (N4), so a give of nought cannot be asked; the
  scheme deals with a line that has no give before it asks (the brief, decision 58). The top may be
  from -2^37 to 2^37 and the bottom from 1 to 2^37, ends included. 2^37 is 137,438,953,472.
- **Lin 2. What it gives.** A decimal with exactly two places: one hundred times the cube of the
  strain's size, rounded once to the nearest hundredth, and never more than 10,000.00. A strain
  below nought (a line being squeezed) has the badness of its size (question Q3). The cause handed
  back is `line_badness`.
- **Lin 3. What it hands back as lost.** The result minus the exact value, in hundredths, as an
  exact fraction in lowest terms (N3; Rnd 2). Below the ceiling it lies strictly between -1/2 and
  +1/2: no strain gives an exact half (proof below). At the ceiling, when the cube of the strain's
  top is at least 100 times the cube of its bottom, the result is 10,000.00 and the loss is
  1,000,000 minus 10,000 times top cubed over bottom cubed, which is below nought (question Q4).
- **Lin 4. The working, so nothing passes 128 bits.** Let `a` be the size of the top and `b` the
  bottom, each at most 2^37.
  - The ceiling test is `a^3 >= 100 * b^3`. `a^3` is at most 2^111, and `100 * b^3` is below
    2^118. It is never written as `10,000 * a^3` against `1,000,000 * b^3`: the second can pass
    2^127 when `b` is near 2^37.
  - Below the ceiling, the exact value in hundredths is `10,000 * a^3 / b^3`. `10,000 * a^3` is
    below 2^125. It is rounded by the part's one rounding, nearest.
  - At the ceiling, `b^3` is at most `a^3 / 100`, so `1,000,000 * b^3` is at most `10,000 * a^3`,
    below 2^125. It is formed only after the test has passed.
  - The answer's digits are from 0 to 1,000,000, inside a decimal's 18 digits.
- **Lin 5. Refusals.** `strain_range` when the top's size or the bottom passes 2^37, checked before
  any working. `working_fault` for no input (ruling C16).

**No exact half.** In hundredths the value is `10,000 * a^3 / b^3`, with `a` and `b` sharing no
factor. For it to end in exactly one half, `20,000 * a^3 / b^3` must be an odd whole number. Then
`b^3` divides 20,000, so `b` is 1, 2, 5 or 10; and 20,000 over `b^3` is then 20,000, 2,500, 160 or
20, each even. So the case writer need not look for a half here. The halves of both signs belong
to sharing (3.2).

**Worked examples.** Each row is a case. "Lost" is in hundredths.

| Strain | One hundred times the cube of its size | Answer | Lost |
|---|---|---|---|
| 0 | 0 | 0.00 | 0 |
| 1/2 | 12.5 | 12.50 | 0 |
| -1/2 | 12.5 | 12.50 | 0 |
| 3/8 | 5.2734375 | 5.27 | -11/32 |
| -3/8 | 5.2734375 | 5.27 | -11/32 |
| 13/6 | 1,017.1296... (100 times 2,197/216) | 1,017.13 | +1/27 |
| 1 | 100 | 100.00 | 0 |
| 9/2 | 9,112.5 | 9,112.50 | 0 |
| 3 | 2,700 | 2,700.00 | 0 |
| 4,641/1,000 | 9,996.1946721 | 9,996.19 | -46,721/100,000 |
| 4,642/1,000 | 10,002.6577288, at the ceiling | 10,000.00 | -3,322,161/12,500 |
| 5 | 12,500, at the ceiling | 10,000.00 | -250,000 |
| 2^37 | at the ceiling | 10,000.00 | -25,961,484,292,674,138,142,652,481,646,099,480,000 |
| -2^37 | at the ceiling | 10,000.00 | the same |
| (2^37 - 1)/2^37 | just under 100, the largest bottom below the ceiling | 100.00 | above nought, worked by the case writer |
| 2^37/(2^37 - 1) | just over 100 | 100.00 | below nought, worked by the case writer |
| 1/2^37 | almost nought | 0.00 | -625/162,259,276,829,213,363,391,578,010,288,128 |
| 2^37 + 1 | | refused | `strain_range` |
| 1/(2^37 + 1) | | refused | `strain_range` |
| -(2^37 + 1) | | refused | `strain_range` |

The row for 2^37 over 1 is the brief's range limit. The rows for (2^37 - 1)/2^37 and its turning
over catch a build that forms `1,000,000 * b^3` before the test. The pair 4,641/1,000 and
4,642/1,000 stand either side of the ceiling. A strain made as 2^38 over 2 is held as 2^37 over 1
and is taken: the limit is on the ratio as held.

### 3.2 A length shared by weights

- **Lin 6. What it takes.** A total, which is a length of either sign, and a list of weights in the
  caller's order. Each weight is a whole number from nought up. At least one is above nought. Their
  sum is at most 2^63 - 1.
- **Lin 7. What it gives.** One place for each weight, in order. Place `i` is the total times the
  sum of the first `i` weights, over the sum of all of them, rounded once to the nearest unit, an
  exact half away from zero, by the cause `line_place`. Each place's loss is in units, from -1/2 to
  +1/2. The last place is the total, with nothing lost. A share is a place less the place before
  it; the first share is the first place. So the shares add up to the total exactly, a weight of
  nought has a share of nought, and equal weights give equal shares wherever the total divides by
  their count. Where it does not, the spare units fall where the running rounding puts them
  (question Q6 asks that places, not shares, are handed back).
  - The working: the total is at most 2^53 - 1 in size and each running sum of weights at most
    2^63 - 1, so their product is below 2^116. Each place lies between nought and the total, so it
    is always a length.
- **Lin 8. Refusals.** While the weights are summed in order: `weight_range` for a weight below
  nought, or a sum that passes 2^63 - 1. After them: `no_weight` for an empty list or a list whose
  weights are all nought (question Q7). `working_fault` for no input.

**Worked examples.** Each row is a case. Places are in units, with each place's loss in brackets.

| Total | Weights | Places (lost) | Shares |
|---|---|---|---|
| 9 | 6, 3, 3 | 5 (+1/2), 7 (+1/4), 9 (0) | 5, 2, 2 |
| -9 | 6, 3, 3 | -5 (-1/2), -7 (-1/4), -9 (0) | -5, -2, -2 |
| 10 | 1, 1, 1 | 3 (-1/3), 7 (+1/3), 10 (0) | 3, 4, 3 |
| -10 | 1, 1, 1 | -3 (+1/3), -7 (-1/3), -10 (0) | -3, -4, -3 |
| 10 | 5, 5, 5 | the same as 1, 1, 1 | 3, 4, 3 |
| 12 | 1, 1, 1 | 4, 8, 12, nothing lost | 4, 4, 4 |
| 1 | 1, 1, 1 | 0 (-1/3), 1 (+1/3), 1 (0) | 0, 1, 0 |
| 7 | 1, 1 | 4 (+1/2), 7 (0) | 4, 3 |
| -7 | 1, 1 | -4 (-1/2), -7 (0) | -4, -3 |
| 10 | 0, 1, 0, 1 | 0, 5, 5, 10, nothing lost | 0, 5, 0, 5 |
| 10 | 0, 0, 1 | 0, 0, 10, nothing lost | 0, 0, 10 |
| 0 | 2, 5 | 0, 0, nothing lost | 0, 0 |
| 10 | 7 | 10 (0) | 10 |
| 2^53 - 1 | 1, 2^63 - 2 | 0 (-9,007,199,254,740,991/9,223,372,036,854,775,807), 2^53 - 1 (0) | 0, 2^53 - 1 |
| 10 | 2^62, 2^62 | | refused, `weight_range` |
| 10 | 1, -1, 2 | | refused, `weight_range` |
| 10 | (none) | | refused, `no_weight` |
| 10 | 0, 0 | | refused, `no_weight` |
| 0 | 0 | | refused, `no_weight` |

The row "10 among 1, 1, 1" tells the ruled running rounding (3, 4, 3) from the rule of the Numbers
brief's section 7, which gave the spare unit to the largest leftover and so 4, 3, 3 (question Q8).
The rows for 9 and for 7 are exact halves of both signs.

### 3.3 What changes beside them

- `Cause::LineBadness` and its name `line_badness`, ruled.
- The comment on `Cause::LinePlace` is widened to its ruled meaning: a position along a line, to
  the nearest, taken once from the running total, with sharing by weights rounding under it. The
  variant and its name do not change.
- The three refusals of Lin 5 and Lin 8, each with a short fixed name and one plain sentence on
  one line (standard, section 6). The wording is the owner's (cross-brief ruling 6). Proposed:
  "the strain's top or bottom is past 2^37 in size"; "there is no weight to share by, or every
  weight is nought"; "a weight is below nought, or the weights add up to more than 2^63 - 1".
- Every new public item has a comment, an `# Errors` section and a used-by list, which reads
  "none yet" (H11). The cause list's own comment, and the 2026-12-10 note in
  `docs/briefs/ROUNDING_CAUSES.md` that `line_place` is proposed, are brought up to date (task T2).

## 4. To be decided before the builder starts

The owner ruled all eight as recommended on 2026-12-20, in the words "yes, rule the eight,
commit and push, but tech debt it". Each recommendation below is therefore the ruling. The
other choices are kept as the record of what was weighed. The debt is in `docs/TECH_DEBT.md`
as "The two line operations in Numbers are ruled before either is built".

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

**T1. The owner answers Q1 to Q8.**
- Reads: section 4. Writes: nothing; the lead records his words.
- Done when: each question has his answer, in his words.
- Serves: N3; standard, section 9 (a published name needs a ruling); Gen 4.

**T2. The lead writes the answers in.**
- Reads: T1's answers. Writes: an amendment to `docs/briefs/NUMBERS_BRIEF.md` (a new section 3.9
  holding Lin 1 to Lin 8 as ruled; section 7's paragraph on sharing marked replaced, as Q8 says);
  `docs/briefs/ROUNDING_CAUSES.md` (`line_badness` added; `line_place` marked ruled with its
  widened meaning); and sections 2 and 3 of this file, where an answer differs.
- May not read: old code (guide A2).
- Done when: the owner has read the amendment and said yes, so both builders build from one ruled
  brief.
- Serves: W1 ("from the same brief"); A5; H10; N3.

**T3. The word keeper reads the amendment.**
- Reads: the amendment, guide section 2, `docs/WORDS.md`. Writes: `docs/WORDS.md`.
- Done when: shortfall, give, strain, badness, weight, share and ceiling each have a written
  meaning there, and every clash is listed with its file and line. One is known already: "place" is
  a position along a line in N3, a slot where a line may stand in the briefs, and a count of
  decimal places in N8.
- Serves: H10; roster section 4 (before a part is built on a brief).

**T4. The planner runs the agreement check again.**
- Reads: the amended brief, the guide, this file. Writes: section 7 of this file.
- Done when: every statement of the amendment is in a task, every task serves a rule, and any
  contradiction with the guide is listed for the lead.
- Serves: W2.

**T5. The lead compiles the interface.**
- Reads: section 2. Writes: a throwaway stub of the signatures alone, outside the repository, and a
  separate test program that calls each one, as the step 1 plan did (`NUMBERS_PLAN.md`, section 10).
- Done when: the stub and its caller build under the workspace's lint list, or section 2 is
  corrected and T4 is run again.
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
- Reads: the guide, the amended brief, sections 2 and 3 of this file. May not read: either build.
- Writes: `crates/numbers/tests/cases/line_badness_cases.rs`, its rows in a `.cases` fixture where
  they are a plain table (standard, section 7), and its line in `tests/cases.rs`.
- Done when: every row of 3.1's table is a named case citing its statement (X4); each refusal is
  caused; the losses of the near-100 rows are worked out; the tests walk their lists and name every
  failure (X1, X2); and they use the public interface of section 2 alone, and nothing but Numbers
  (H14).
- Serves: Lin 1 to Lin 5; N2; N3; X1, X2, X4, X5; A2; roster step 4.

**T8. The case writer writes the sharing cases.**
- As T7, in `crates/numbers/tests/cases/line_share_cases.rs`, for every row of 3.2's table, and
  for these properties on each case: the shares add up to the total; the last place is the total
  with nothing lost; a weight of nought has a share of nought; and equal weights of any size give
  the same places as weights of one.
- Done when: as T7.
- Serves: Lin 6 to Lin 8; N3; the brief, decision 35; X1, X2, X4.

**T9. The case writer writes the seeded scan.**
- Writes: one scan of strains and one of sharings from fixed seeds (X12), checked against the case
  writer's own reckoning. The reckoning checks the defining property of each answer (for badness,
  that twice the gap between the answer and the exact value is less than one hundredth, or that the
  strain is past the ceiling; for sharing, the same for each place), rather than working it again
  the same way. Also a short note of the method and three examples worked by hand, for a person to
  review (X7).
- Done when: the scans run with stated seeds and counts, and the method note exists.
- Serves: X7, X12; Lin 2, Lin 3, Lin 7.

**T10. The builder builds badness.**
- Reads: the guide, the standard, the amended brief, this file, the existing Numbers code. May not
  read: the twin's work, the cases.
- Writes, in `numbers-line-build`: `Cause::LineBadness`; `Refusal::StrainRange`, its name and its
  sentence; `src/line.rs` with `badness`; `pub mod line;` in `lib.rs`; comments with `# Errors`,
  the bound of Lin 4 beside the working, and used-by lists; its own checks in
  `tests/cases/build_cases.rs`; the maps (M2).
- Done when: the Quick gate passes in its worktree.
- Serves: Lin 1 to Lin 5; N2; N3; H5, H7, H11, H12, H14; the brief, decisions 51 and 52; Gen 4,
  Gen 7; Rnd 2, Rnd 4; Dec 1.

**T11. The builder builds sharing.**
- Writes: `Refusal::NoWeight` and `Refusal::WeightRange`, with names and sentences;
  `share_by_weights` in `src/line.rs`; the widened comment on `Cause::LinePlace`; its own checks;
  the maps.
- Done when: the Quick gate passes.
- Serves: Lin 6 to Lin 8; N3; the brief, decision 35; the `line_place` ruling of 2026-12-19; H5,
  H7, H11.

**T12 and T13. The twin builder builds badness, then sharing.**
- As T10 and T11, in `numbers-line-twin`, from the written hand-off. May not read: the builder's
  work, the cases.
- Done when: the Quick gate passes in its worktree after each.
- Serves: as T10 and T11; W1; A3a.

**T14. The lead runs the cases against both builds.**
- Starts only when T7 to T13 are all done (roster step 4). Copies the case files unchanged into
  each build's worktree and runs them. Each build also writes its answers for the seeded lists in
  one plain text form, and the two files are compared line by line.
- Writes: a dated record, `docs/plans/NUMBERS_LINE_TWIN_NOTES.md`, listing every difference and
  how it is sorted: a fault in one build, a faulty case, or a question the brief did not answer.
  Only the last goes to the owner; his answer is written into the brief. A disputed sorting goes to
  the supervisor.
- Done when: every difference is sorted.
- Serves: W1; X2; roster step 5.

**T15. The builders and the case writer mend what T14 found.**
- Each mends only its own work. T14 is run again.
- Done when: both builds pass every case and give the same seeded answers, line for line.
- Serves: W1; A2.

**T16. The owner chooses the build to keep.**
- Reads: the lead's proposal, with T14's record. The other build's worktree is kept until the
  commit, then thrown away.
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
  way; `1,000,000 * b^3` formed before the test; the ceiling moved; the sign kept on a strain below
  nought; the limit off by one either way; each share rounded alone; the spare unit given to the
  largest leftover; the running sum taken one weight late; a weight of nought skipped; two refusal
  names swapped; `line_place` handed back from badness; the sign of a loss turned.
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
- Reads: guide N3 and section 2, the amended Numbers brief, `ROUNDING_CAUSES.md`, the code's list
  of causes and refusals. Writes: a proposed correction, or "no difference", naming what it checked.
- Done when: its report exists.
- Serves: roster section 4 (after any ruling); H10.

**T25. The owner reads the new comments.**
- He writes or rewrites the comments on the new public items (H11). The lead asks him first
  whether the commit waits for this.
- Done when: he says the comments stand, or that they wait.
- Serves: H11.

**T26. The lead closes the step.**
- Runs the Deep gate, which plants faults in the code changed since `main` (B2, B3), and reports
  to the owner: what was built, the X6 list, the confirmed findings with the count disproved, and
  the map difference, with the new public items pointed out (M3, M4). Commits on his word (A7).
  After the merge, throws away the other build's worktree and deletes the build folders (B11).
- Done when: the owner has ruled on the report.
- Serves: B2, B3, B11; M3, M4; A7; roster step 11.

Twenty-six tasks. T7 to T9 and T10 to T13 run side by side; every other task waits for the one
before it.

## 6. What this step does not include

- No breaker crate, no scheme, no class edges, no line cost and no tries. Nothing calls either
  operation yet; their used-by lists say "none yet".
- No change to the window, the seam, Placement, Document or Record. Nothing is saved.
- No guide change beyond the three ruled on 2026-12-20. The words "of its size" (Q3) and the word
  clash of T3 are proposed amendments for the lead.
- No TeX steps, no rounding cause for them, and no letters' share of spare room.
- No sharing for other callers, such as column widths, which would carry another cause.
- No new type for a strain, and no change to `Ratio`, `Decimal` or `Length`.
- No ruling on the Deep gate's budget, and no amendment to roster W1 for the breaker's twin builds.

## 7. The agreement check (W2)

Run on this file against the brief, the guide and the Numbers brief as they stand. T4 runs it
again on the amended brief.

**Every rule the step cites, and the tasks that serve it.**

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
| X7, X12 | T9 |
| A2, A3, A3a, A5, A7, A8, A9 | T2, T6, T7, T12, T16, T21, T26 |
| B2, B3, B5 to B8, B10, B10a, B11 | T6, T19, T21, T23, T26 |
| M2, M3, M4 | T10, T11, T19, T26 |
| W1, W2, W3 | T2, T4, T5, T12 to T16, T21, T22 |
| Roster section 4 (word keeper, record keeper) | T3, T17, T24 |
| Roster steps 4 to 11 | T7, T14, T18, T26 |

**A rule with no full task: X8.** "A claim of never is checked against every item, not a sample."
Two claims here are of that kind: the badness is never above 10,000.00, and the shares always add
up to the total. Neither can be checked on every input. They rest on the bounds of Lin 4 and Lin
7, the edge cases and the seeded scans, which are samples. The lead should say whether that
satisfies X8 for an operation over numbers.

**A task with no rule:** none.

**What contradicts the guide or a ruled text.**

1. **The Numbers brief's section 7** (ruled 2026-12-10) gives spare units to the largest leftover,
   "4, 3, 3"; N3 (ruled 2026-12-19) takes them from the running total, 3, 4, 3. N3 says it
   replaces the earlier ruling. Question Q8; task T2.
2. **The guide's wording of badness** is negative for a strain below nought. Question Q3.
3. **`docs/briefs/ROUNDING_CAUSES.md`** still lists `line_place` as proposed, first used at step 8,
   and does not list `line_badness`. Its rule that no cause goes into Numbers before its first user
   is built is met by the lead's reading, told to the owner, that these two operations are the
   breaker's first piece (`docs/TECH_DEBT.md`, "The guide carries three of twenty-five owed
   amendments"). Task T2.
4. **The code's comment on `Cause::LinePlace`**, "a text engine placing a glyph or a caret on the
   line grid", is narrower than its ruled meaning. Section 3.3; task T11.
5. **The word "place"** has three meanings (task T3).
6. **The plan's step B1a asks for "exact halves of both signs".** None exists for badness (3.1);
   the halves are sharing's.
