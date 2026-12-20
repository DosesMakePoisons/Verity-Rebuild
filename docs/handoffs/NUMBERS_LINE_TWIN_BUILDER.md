# Hand-off: the twin build of Numbers' two line operations

**For a ChatGPT model, the strongest available, at high effort, working through Codex.
Written 2026-12-20 by the lead, on the owner's word: "yes, commit and push, then set up the
three worktrees." This is task T6 of
`docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`, and you do its tasks T12 and T13.**

## Who is asking, and why

The owner is rebuilding Verity, his desktop publishing program, part by part in a new
repository called `verity-rebuild`. The Numbers part is built and in the repository. This
first build step adds two operations to it, which the line breaker will one day call:

- the **badness** of a line, from its strain (the shortfall over the give);
- the **sharing** of a length by weights, as places along a line.

Numbers decides what is saved, so roster rule W1 has this work built twice, by builders who
do not see each other's work. A Claude model is building it now. You are the twin builder: you
build the same two operations, from the same texts, apart.

Cases written from the brief, by a case writer who has seen neither build, are then run
against both builds. Where they differ, the difference is a fault in one build, a faulty
case, or a question the brief did not answer. One build is kept and the other thrown away.
A build that follows the interface exactly can be compared; one that does not cannot.

## Where you work

Your own worktree, and only there:
`C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\numbers-line-twin`, on the branch
`numbers-line-twin`, at the commit the lead names, which `git log -1` shows in your worktree.
Open Codex in that folder. It has its own build folder.

Do not read or write the main checkout, the worktrees `numbers-line-build` and
`numbers-line-cases`, or any other Verity folder. Never read the old Verity repositories or
look for them.

The guards described in `docs/handoffs/GUARDS_FOR_CHATGPT.md` apply to you, and their files
are in this worktree under `.codex/`. The owner trusts them through `/hooks` before you start;
until he has, they do nothing. Do not edit them. They do not stop you opening the other
worktrees, so keeping out of those is yours to do.

A fresh worktree has no build of the gate's guard. The owner builds it here before you start.
If `cargo xtask` stops and says the guard is missing, do not work round it. Stop and tell
the owner.

## What to read first, in the worktree

- `docs/BUILD_GUIDE.md`: the rules. Labels say what is ruled. Read section 2 (the five
  words: shortfall, give, strain, badness, weight), N2, N3, and the H and X rules.
- `docs/CODE_STANDARD.md`: how code is written here.
- `docs/briefs/NUMBERS_BRIEF.md`: read **section 3.9 in full, with its closing list.** It is
  statements Lin 1 to Lin 8, with two worked tables. **It is the contract and nothing else
  is.** Read the rest of the brief as far as you need to match the existing code.
- `docs/briefs/ROUNDING_CAUSES.md`: only for the meaning of `line_badness` and `line_place`.
- `docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`: section 2 (the interface),
  section 3 (what it adds beside 3.9), tasks T12 and T13 with T10 and T11, which they copy,
  section 6 (what is not included), and section 7's opening on the agreement check.
- The existing `crates/numbers/`: its source and its tests, as the base you extend.

Where the task file and 3.9 differ, **3.9 governs.** Build 3.9's reading, and write the
difference down for the lead.

## What you must not read

These are in your worktree because they are on `main`. Reading one would make the two builds
one build:

- `docs/handoffs/NUMBERS_LINE_BUILDER.md` and `docs/handoffs/NUMBERS_LINE_CASE_WRITER.md`,
  the orders of the other two workers of this step;
- `docs/reviews/`, every file in it;
- `docs/proofs/NUMBERS_FAULTS.md`;
- `docs/WORDS.md`;
- `docs/handoffs/NUMBERS_REVIEW.md` and `docs/handoffs/NUMBERS_TWIN_BUILDER.md`.

Nothing else on `main` describes a build of these two operations, because none exists yet.
If you find any text that does (code, notes, a case, a finding), stop, say where you found it,
and do not read on. If you have seen another build of these two operations in this
conversation, say so before you start and stop. The twin must be built by a conversation that
has not.

## Exactly what to build

In the existing crate `crates/numbers` only. No new crate, and no other part.

1. **The cause** `Cause::LineBadness`, named `line_badness`, added to `Cause` after
   `LinePlace`.
2. **The refusals** `Refusal::StrainRange`, `Refusal::NoWeight` and `Refusal::WeightRange`,
   named `strain_range`, `no_weight` and `weight_range`, in that order, **after `SkewRange`
   and before `WorkingFault`.** Their one-line sentences are the owner's to word. Use these
   proposed ones exactly, so the two builds do not differ:
   - `strain_range`: "the strain's top or bottom is past 2^37 in size";
   - `no_weight`: "there is no weight to share by, or every weight is nought";
   - `weight_range`: "a weight is below nought, or the weights add up to more than
     2^63 - 1".
3. **A new file `src/line.rs`**, with `pub mod line;` in `lib.rs`, holding exactly:

   ```rust
   pub fn badness(strain: Ratio) -> Result<Rounded<Decimal>, Refusal>;
   pub fn share_by_weights(total: Length, weights: &[i64])
       -> Result<Vec<Rounded<Length>>, Refusal>;
   ```

   The types are `verity_numbers::ratio::Ratio`, `decimal::Decimal`, `length::Length`,
   `refusal::Refusal` and `rounding::Rounded`. **Neither function carries `#[must_use]`:**
   the lint list refuses it there (`double_must_use`), since `Result` and `Rounded` are
   must-use already. The lead compiled a stub of these two signatures and it built clean.
   Neither takes a direction or a cause; the ruling fixes both. Add no other public item.
4. **The widened comment on `Cause::LinePlace`**: a position along a line, rounded to the
   nearest, once from the running total, with sharing by weights rounding under it (see
   `ROUNDING_CAUSES.md`). The variant and its name do not change.
5. **The lists in the existing tests.** The existing test program names every cause and every
   refusal. Once the new variants exist, it does not build until these take them:
   `tests/cases/general_cases.rs` (a list of five causes and two matches on `Cause`),
   `tests/cases/support.rs` (a list of eleven refusals and a match on `Refusal`) and
   `tests/cases/fault_cases.rs` (a match on `Refusal`). Add **only the ruled names, each in
   its stated place,** and change nothing else in those files. The case writer checks
   these lines later.

Nothing else of line breaking is built: no breaker, no scheme, no class edges, no line cost,
no search. No change to `Ratio`, `Decimal` or `Length`.

## How to build

Two tasks, in this order:

- **T12, badness.** The cause `LineBadness`; the refusal `StrainRange` and its sentence;
  `src/line.rs` with `badness`; `pub mod line;`; the new variants in the three test lists;
  your own checks; comments. Done when the Quick gate passes.
- **T13, sharing.** The refusals `NoWeight` and `WeightRange` and their sentences, in the
  three test lists; `share_by_weights`; the widened comment on `LinePlace`; your own checks.
  Done when the Quick gate passes again.

Rules that bind you, from the guide and the standard:

- **128-bit working only** (N2). The bounds of Lin 4 and Lin 7 say what fits; write them
  beside the working. Check `strain_range` before any working.
- **Whole numbers only.** No `f32` or `f64` anywhere. **No outside code** in the build or the
  tests (H8, H14).
- **The lint list is strict:** no `unwrap`, `panic`, indexing or `as`. Every conversion
  between number types is named and checked (H5). Errors are values (H7).
- **Files hold at most about 400 lines and functions at most 60** (H9). `line.rs` is one
  subject; if it grows past that, say so in your report and do not split it in secret.
- **Your own checks** go in `crates/numbers/tests/cases/build_cases.rs`, taken in by
  `crates/numbers/tests/cases.rs`. Write no other test file: the rest of `tests/` is the case
  writer's, and its line cases are written apart from you.
- **Comments are a first draft.** The owner rewrites them (H11). Give each new public item a
  short comment, a used-by list that reads "none yet", and an `# Errors` section on every
  function that returns a `Result`.
- **Names are the guide's words** (H10): strain, badness, share, weight, place along a line,
  ceiling. Do not invent a new word.
- **No leftover to-do notes, debug prints or dead code** (H12).

**If you have to decide something 3.9 does not say, you do not decide it.** Stop that point.
Write the question down, in plain words, with what 3.9 says near it. Build nothing past it
that depends on it, or build the plainest reading and mark it clearly in your report. Then
carry on with what is settled. That is how a loose brief is found, and the question goes to
the owner. Do not choose in secret.

## How to check

After each task: the crate builds; `cargo clippy -p verity-numbers --all-targets -- -D
warnings` passes; `cargo fmt --check` passes; `cargo nextest run -p verity-numbers` runs.

The Quick gate needs new files known to git (B8). Run `git add` on `crates/numbers/src/line.rs`
and any other new file. That is not a commit. If a guard blocks it, stop and tell the owner.
Then run `cargo xtask maps` and `cargo xtask gate quick`, and read its exit code. The gate
decides; you do not. Do not run the Full gate: it belongs to the kept build later (T19).

## What you must not do

Do not commit, merge, push or change history (roster rule A7: only the lead does, on the
owner's word, and your guard blocks it). Leave your work **uncommitted in the worktree.** Do
not edit the guide, the standard, the brief, the task file or the guards. Do not add outside
code. Do not read the other worktrees. Do not tell anyone a gate result you did not run
(rule A4): if you cannot run a check, say so and stop.

## What to give back

Write `docs/plans/NUMBERS_LINE_TWIN_REPORT.md` in your worktree, and paste its text to the
owner. It holds:

- the branch `numbers-line-twin` and the commit it stands on, with the work left uncommitted:
  a list of the files you changed or added;
- **the Quick gate's result as the gate printed it,** quoted and not summarised, with its
  exit code, after T12 and again after T13;
- **a list of every question 3.9 did not answer,** each with the plainest reading you built,
  or "not built";
- every place the task file and 3.9 differed, and what you built;
- anything you could not build as written;
- what you did not check.

Nothing about how you reasoned. You propose; the gate decides. Do not call the work done,
correct or safe.
