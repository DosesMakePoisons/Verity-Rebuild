# Order: the build of Numbers' two line operations

**For the builder, a Claude agent (Fable 5.2, as the roster sets for Numbers), at high effort.
Written 2026-12-20 by the lead, on the owner's word: "yes, commit and push, then set up the
three worktrees." This is task T6 of
`docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`, and you do its tasks T10 and T11.**

## Who is asking, and why

The owner is rebuilding Verity, his desktop publishing program, part by part in a new
repository called `verity-rebuild`. The Numbers part is built and in the repository. This
first build step adds two operations to it, which the line breaker will one day call:

- the **badness** of a line, from its strain (the shortfall over the give);
- the **sharing** of a length by weights, as places along a line.

Numbers decides what is saved, so roster rule W1 has this work built twice, by builders who
do not see each other's work. You are the builder. A twin builder from the other model family
builds the same two operations, apart, from the same texts. A case writer writes cases from
the brief, having seen neither build. The cases are then run against both builds; one build
is kept and the other thrown away. A build that follows the interface exactly can be
compared; one that does not cannot.

## Where you work

Your own worktree, and only there:
`C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\numbers-line-build`, on the branch
`numbers-line-build`, at the commit the lead names, which `git log -1` shows in your worktree.
It has its own build folder (B5).

You may not read or write the worktrees `numbers-line-twin` and `numbers-line-cases`, or the
main checkout. Never read the old Verity repositories. The repository's own hooks guard the
old code, a running gate, and history; do not try to get round them. A fresh worktree has no
build of the gate's guard, and the owner builds it here before you start: if `cargo xtask`
stops and says it is missing, stop and tell the owner.

One note on a guard you will meet: a hook may deny the first `Write` of each new file until
you state who uses it, that no duplicate exists, its format, and the instruction that asked
for it. For `src/line.rs`, say: the Numbers crate's `lib.rs` will use it; no file of that name
exists; Rust; and the owner's word "yes, commit and push, then set up the three worktrees"
(task T10 of the task file). Then write again.

## What to read first, in the worktree

- `docs/BUILD_GUIDE.md`: the rules. Read section 2 (shortfall, give, strain, badness,
  weight), N2, N3, and the H, X and B rules.
- `docs/CODE_STANDARD.md`: how code is written here.
- `docs/briefs/NUMBERS_BRIEF.md`: read **section 3.9 in full, with its closing list.** It is
  statements Lin 1 to Lin 8, with two worked tables, and **it is the one source of what the
  two operations do.**
- `docs/briefs/ROUNDING_CAUSES.md`: the meaning of `line_badness` and `line_place`.
- `docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`: section 2 (the interface),
  section 3, tasks T10 and T11, section 6, and section 7.
- The existing `crates/numbers/`, as the base you extend.

Where the task file and 3.9 differ, **3.9 governs.** Build 3.9's reading, and report the
difference to the lead.

**Do not read** the twin's order (`docs/handoffs/NUMBERS_LINE_TWIN_BUILDER.md`) or the case
writer's (`docs/handoffs/NUMBERS_LINE_CASE_WRITER.md`). The case writer's new cases are not
yours to read before T14. Nothing else on `main` describes a build of these two operations,
because none exists yet; if you find text that does, stop and say where.

## Exactly what to build

In the existing crate `crates/numbers` only.

1. **The cause** `Cause::LineBadness`, named `line_badness`, after `LinePlace`.
2. **The refusals** `Refusal::StrainRange`, `NoWeight` and `WeightRange`, named
   `strain_range`, `no_weight` and `weight_range`, in that order, **after `SkewRange` and
   before `WorkingFault`.** Their one-line sentences are the owner's to word; use the three
   proposed in 3.9, Lin 5 and Lin 8, word for word: "the strain's top or bottom is past 2^37
   in size"; "there is no weight to share by, or every weight is nought"; "a weight is below
   nought, or the weights add up to more than 2^63 - 1".
3. **A new file `src/line.rs`**, with `pub mod line;` in `lib.rs`, holding exactly:

   ```rust
   pub fn badness(strain: Ratio) -> Result<Rounded<Decimal>, Refusal>;
   pub fn share_by_weights(total: Length, weights: &[i64])
       -> Result<Vec<Rounded<Length>>, Refusal>;
   ```

   **Neither carries `#[must_use]`** (`double_must_use` refuses it under the lint list; the
   lead compiled a stub on 2026-12-20). Neither takes a direction or a cause. Add no other
   public item.
4. **The widened comment on `Cause::LinePlace`** (see `ROUNDING_CAUSES.md`): a position along a
   line, rounded to the nearest, once from the running total, with sharing by weights
   rounding under it. The variant and its name do not change.
5. **The existing tests' lists.** `tests/cases/general_cases.rs` (five causes, two matches on
   `Cause`), `tests/cases/support.rs` (eleven refusals, a match on `Refusal`) and
   `tests/cases/fault_cases.rs` (a match on `Refusal`) must take the new variants, or the test
   program does not build. Add only the ruled names, each in its stated place. Change nothing
   else in them. The case writer checks these lines at T14.

Nothing else of line breaking is built: no breaker, no scheme, no class edges, no line cost,
no search. No change to `Ratio`, `Decimal` or `Length`.

## How to build

- **T10, badness:** the cause; `StrainRange` and its sentence; `badness`; `pub mod line;`; the
  new variants in the three test lists; comments with `# Errors`, the bounds of Lin 4 beside
  the working, and used-by lists; your own checks; the maps (M2). Done when the Quick gate
  passes.
- **T11, sharing:** `NoWeight` and `WeightRange` and their sentences, and the three test
  lists; `share_by_weights`; the widened `LinePlace` comment; your own checks; the maps.
  Done when the Quick gate passes.

Rules that bind you: 128-bit working only, with `strain_range` checked before any working
(N2); whole numbers only; no outside code in the build or the tests (H8, H14); no `unwrap`,
`panic`, indexing or `as` (H5, H7); files of about 400 lines at most and functions at most 60
(H9); names from guide section 2 (H10); no leftovers (H12). Every new public item has a
short comment, a used-by list that reads "none yet", and an `# Errors` section on each
function returning a `Result` (H11). The comments are a first draft: the owner rewrites them.

Your own checks go in `crates/numbers/tests/cases/build_cases.rs`, taken in by
`crates/numbers/tests/cases.rs`. Write no other test file; the rest of `tests/` is the case
writer's.

**If you have to decide something 3.9 does not say, you do not decide it.** Stop that point,
write the question down in plain words with what 3.9 says near it, and carry on with what is
settled. Either build nothing that depends on the point, or build the plainest reading and
mark it clearly. The question goes to the owner. That is how a loose brief is found.

## How to check

After each task: the crate builds; `cargo clippy -p verity-numbers --all-targets -- -D
warnings`; `cargo fmt --check`; `cargo nextest run -p verity-numbers`. New files are added to
git before the gate (B8): `git add` is not a commit. Then `cargo xtask maps` and
`cargo xtask gate quick`, and read its exit code. Do not run the Full gate; it is T19's, for
the kept build. Nothing changes while a gate runs, and a running gate is never killed (B7).

## What you must not do

**Rule A7: no agent commits, merges or pushes. The lead does, on the owner's word.** So you
commit nothing. Leave your work **uncommitted in the worktree** on the branch
`numbers-line-build`. Do not edit the guide, the standard, the brief, the task file or the
hooks. Do not read the other worktrees. Do not report a check you did not run (rule A4).

## What to give back

Write `docs/plans/NUMBERS_LINE_BUILD_REPORT.md` in your worktree, and give its text in your
reply. It holds:

- the branch and its commit, with the work uncommitted, and the list of files you changed or
  added;
- **the Quick gate's result as the gate printed it,** quoted, with its exit code, after T10
  and again after T11;
- **a list of every question 3.9 did not answer,** each with the plainest reading you built,
  or "not built";
- every place the task file and 3.9 differed, and what you built;
- anything you could not build as written, and what you did not check.

Nothing about how you reasoned. You propose; the gate decides (A1). Do not call the work
done, correct or safe.
