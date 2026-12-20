# Order: the cases for Numbers' two line operations

**For the case writer, a Claude agent (Opus 5.5, as the roster sets), at high effort.
Written 2026-12-20 by the lead, on the owner's word: "yes, commit and push, then set up the
three worktrees." This is task T6 of
`docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`, and you do its tasks T7, T8 and
T9.**

## Who is asking, and why

The owner is rebuilding Verity, his desktop publishing program, part by part in a new
repository called `verity-rebuild`. The Numbers part is built and in the repository. This
first build step adds two operations to it, which the line breaker will one day call:

- the **badness** of a line, from its strain (the shortfall over the give);
- the **sharing** of a length by weights, as places along a line.

Numbers decides what is saved, so roster rule W1 has the two operations built twice, by two
builders who do not see each other's work. **You write the cases that judge both builds.**
Tests written by the author of the code tend to check what the code does; tests written from
the brief check what was asked for (roster, section 6, step 4). So you write from the brief,
and you have seen neither build. When the lead runs your cases against both builds, a
difference is a fault in a build, a fault in a case, or a question the brief did not answer.
A fault in a case is yours, so be exact.

## Where you work

Your own worktree, and only there:
`C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\numbers-line-cases`, on the branch
`numbers-line-cases`, at the commit the lead names, which `git log -1` shows in your worktree.
It has its own build folder (B5). A fresh worktree has no build of the gate's guard; the
owner builds it here before you start. If `cargo xtask` stops and says it is missing, stop and
tell the owner. The repository's own hooks guard the old code, a running gate and history; do
not try to get round them.

## What you may read, and what you may not

The roster's rule for your role, exactly: you may read **"the guide, the brief. Not the
builder's code."** Your cases are "written from the brief as runnable checks that use only the
public interface the plan fixes." The task file adds, for T7: read the guide, 3.9 and section 2
of the task file; **you may not read either build.** So:

- **Read:** `docs/BUILD_GUIDE.md` (section 2's five words, N2, N3, and the X rules);
  `docs/CODE_STANDARD.md` (section 7, on plain tables kept apart from code); the Numbers
  brief, **section 3.9 in full with its closing list**, which is the one source of the
  contract; `docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`, sections 2, 3 and 7 and
  your tasks T7 to T9; `docs/briefs/ROUNDING_CAUSES.md`. Also `docs/plans/NUMBERS_PLAN.md`,
  section 2, for the public interface of the types you must build inputs from (`Ratio`,
  `Length`, `Decimal`, `Rounded`).
- **Read, to follow its form:** the existing `crates/numbers/tests/`, including
  `tests/cases.rs`, `tests/cases/support.rs` and the `.cases` files in `tests/fixtures/`.
  They are cases, not a build. Follow the way they walk a list, name a failure and cite a rule.
- **Read, for the public shapes of the existing Numbers:** `maps/ITEMS.md`, which lists every
  public item and its signature. It is how you learn to make a ratio, a length and a decimal,
  and to read a rounding's result, loss and cause, without opening the source.
- **Do not read:** `crates/numbers/src/`, the existing Numbers code behind the public
  interface (it is the first build's code, and the new operations will be added to it);
  the worktrees `numbers-line-build` and `numbers-line-twin`; the main checkout; the two other
  orders of this step (`docs/handoffs/NUMBERS_LINE_BUILDER.md` and
  `docs/handoffs/NUMBERS_LINE_TWIN_BUILDER.md`); `docs/reviews/`; `docs/proofs/NUMBERS_FAULTS.md`.
  Never read the old Verity repositories.

If a constructor or a name you need is not in the plan's section 2 or the existing tests, do
not look in `src/`. Write the question down and report it.

## What the interface is

From the task file, section 2. Only these:

```rust
// verity_numbers::rounding: Cause gains LineBadness   (name() == "line_badness")
// verity_numbers::refusal: Refusal gains, after SkewRange and before WorkingFault:
//     StrainRange (strain_range), NoWeight (no_weight), WeightRange (weight_range)
// verity_numbers::line: a new module
pub fn badness(strain: Ratio) -> Result<Rounded<Decimal>, Refusal>;
pub fn share_by_weights(total: Length, weights: &[i64]) -> Result<Vec<Rounded<Length>>, Refusal>;
```

`LinePlace` already exists. Neither function takes a direction or a cause.

**Your new cases cannot compile in your worktree**, since the two operations are not built
there. So you cannot run them. Say so (rule A4) and do not report what they "would" show. You
check each case by reading and by your own working. The lead runs them against both builds
at T14. If you have a way to check your reckoning that uses nothing from the builds, say what
it was.

## What to write

**Inside `crates/numbers/tests/` only.** The lists of causes and refusals in
`tests/cases/general_cases.rs`, `support.rs` and `fault_cases.rs` are **not yours to edit**:
the builders add the new variants there. You check those lines at T14.

**T7, badness.** `tests/cases/line_badness_cases.rs`, its rows in a `.cases` fixture where they
are a plain table (standard, section 7), and its line in `tests/cases.rs`.
- Every row of 3.9's badness table, each a named case citing its statement (X4), with the
  answer and the loss. The losses of the near-100 rows, `(2^37 - 1)/2^37` and
  `2^37/(2^37 - 1)`, are for you to work out exactly, and the 4,442/957 row with its loss
  above nought.
- Also: a strain made as 2^38 over 2, which is taken as 2^37 over 1 (Lin 1); a strain of
  (2^63 - 1)/1, which must be `strain_range` and never `working_fault`, showing the check comes
  before any working (Lin 5); and `Ratio::new(1, 0)` refused as `zero_bottom`, showing that a
  give of nought cannot be asked (Lin 1).
- Every refusal is caused by a case. The cause handed back is `line_badness`.

**T8, sharing.** `tests/cases/line_share_cases.rs`, as T7, for every row of 3.9's sharing
table. On each case, also these properties: the shares add up to the total; the last place is
the total with nothing lost; a weight of nought has a share of nought; weights in one
proportion give the same places; and a negated total gives negated places and negated losses
(Lin 7).
- Also: weights 0, -1, 0, which must be `weight_range` and not `no_weight` (Lin 8 and the
  closing list); and a total at each end of a length's range, whose places are never refused
  (Lin 7). The cause handed back is `line_place`.

**T9, the seeded scans.** One scan of strains and one of sharings, from fixed seeds (X12),
checked against your own reckoning. The reckoning checks **the defining property** of each
answer, and does not work it again the same way. For badness: twice the gap between the
answer and the exact value is less than one hundredth, or the strain is past the ceiling and
the loss is below nought. For sharing: the same for each place, and the negated total's
places. State the seeds and the counts. Also write the method note, below.

**In every file:** a test walks a named list of cases and names **every** failure, not the
first (X1, X2); each case names the rule it proves (X4); every test can run beside every
other, with no shared files or fixed temporary names (X5). Use the public interface and
nothing but Numbers and the standard library: no outside code (H8, H14), no `f32` or `f64`.
The lint list binds your tests as it binds the code: no `unwrap`, `panic`, indexing or `as`.
Files of about 400 lines at most, functions at most 60 (H9). A claim of "never" rests on the
bounds of Lin 4 and Lin 7, the edge rows and the seeded sample (X8, as 3.9 says it is met).

**If 3.9 does not settle what a case should expect, you do not decide it.** Leave the case
out, or mark it plainly as open, write the question down, and report it. A case that
guesses is a faulty case.

## What you must not do

**Rule A7: no agent commits, merges or pushes. The lead does, on the owner's word.** Leave
your work **uncommitted in the worktree** on the branch `numbers-line-cases`. Do not edit the
guide, the standard, the brief, the task file, the build code or the hooks. Do not run the
gates on code you may not read. Do not report a check you did not run (A4). You propose; the
gate decides (A1).

## What to give back

- **The case files**, listed with their paths: the two case files, their fixture rows, the
  scan files, and the lines added to `tests/cases.rs`.
- **The fixed seeds and the counts of each scan.**
- **A short method note**, written to `docs/proofs/NUMBERS_LINE_CASE_NOTES.md`, for a person
  to review before the scans are trusted (X7): how each expected result is reckoned, why the
  reckoning is apart from the build, and **three examples worked by hand**, in exact
  fractions. It also checks 3.9's proof that no badness below the ceiling ends in an exact
  half.
- Every question 3.9 did not answer, and every place the task file and 3.9 differed.
- What you could not run, and what you did not check.

Nothing about how you reasoned beyond the method note.
