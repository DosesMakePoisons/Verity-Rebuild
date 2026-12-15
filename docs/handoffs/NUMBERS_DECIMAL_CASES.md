# Hand-off: the exact decimal cases of Numbers

**For the case writer (Opus 5.5, high effort), in a conversation that has seen neither build
of Numbers. Written 2026-12-14 by the lead, on the owner's word ("Write handoff now").**

## Who is asking, and why

The owner is rebuilding Verity part by part. Numbers, step 1, is built, and its cases are on
`main`. Two outside reviews of the cases for the exact side of the decimal (brief 3.5, Dec 3
and Dec 4's exact multiply) found that they prove less than they appear to.

- The lead planted 134 faults in `plus`, `minus` and `multiply`. The named cases on `main`
  let many of them through.
- The lead then wrote a candidate: a scan of the three operations against the rule, and four
  more named examples. An independent reviewer from the other model family checked it, and
  planted one more fault that passed all 66 tests: a build that refuses a product of exactly
  18 nines when neither side is 0, 1 or -1. A fifth named example closes that.

None of this can go into the case files as it stands, for one reason: **the lead wrote the
candidate after reading the build.** The header of `crates/numbers/tests/cases.rs` says the
cases were written by a case writer who has seen neither build, and that every expected
number is written out in its case. The candidate would make both sentences false. Roster
section 6, step 4, is the guard this order restores: cases are written from the brief by
someone who has not seen the code.

So the work is yours, and it comes in two parts. In Part A you work from the brief alone and
write your result down. Only then does the lead send Part B, with the candidate, for you to
compare against what you wrote.

## Where you work

Your own worktree, and only there:
`C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\numbers-decimal-cases`, on the
branch `numbers-decimal-cases`, made from `main` at `7fb3412`. The lead makes it and the
owner builds its `xtask` before you start. If a guard blocks every tool with a message about
`cargo build -p xtask`, say so and stop; do not build it yourself.

Do not read or write the main checkout or any other worktree. Never read the old Verity
repositories or look for them.

## What to read first, in the worktree

- `docs/BUILD_GUIDE.md`, above all N8 and section 20 (X1 to X12).
- `docs/CODE_STANDARD.md`.
- `docs/briefs/NUMBERS_BRIEF.md`: section 3.5, Dec 1 to Dec 4, and the refusal table.
- `docs/plans/NUMBERS_PLAN.md`, section 2 (the public interface) and section 3.7 (what
  `Decimal` promises). Not section 7.
- `docs/plans/NUMBERS_TASKS.md`, the groups K-Dec1 to K-Dec4.
- The case files under `crates/numbers/tests/`, apart from the two named below. They show
  how a case is written here: `joined`, `plain`, `refused`, `expect`, `finish`, `Seeded`.

## What you must not read

Each of these is the build, or describes it, or holds an answer you are asked to reach alone.

- `crates/numbers/src/`, every file. You may compile and run it; you may not open it.
- `crates/numbers/tests/cases/build_cases.rs` and `build_failure_cases.rs`: the builders'
  own checks.
- `docs/plans/NUMBERS_PLAN.md`, section 7, and `docs/plans/NUMBERS_TWIN_NOTES.md`.
- `docs/reviews/`, every file; `docs/proofs/NUMBERS_FAULTS.md`;
  `docs/proofs/NUMBERS_TWIN_COMPARISON.md`; `docs/handoffs/NUMBERS_REVIEW.md`.
- Any file named `Fable-04-*` or `Numbers-04-*`, wherever you meet one.

If you have seen any of them, or either build, or the candidate, in this conversation, say so
before you start and stop.

## Part A: from the brief alone

**A1. The rule, written out.** For two decimals as a case writes them, each a whole number
of digits and a count of places, state what the brief gives for `plus`, `minus` and exact
`multiply`: the digits and places of the result, and exactly when the result is
`decimal_range`. Cite the sentence of the brief behind each clause. Where the brief does not
settle a point, write the point down and do not choose in secret.

**A2. Five examples, worked by you.** For each pair below, work what the brief gives, by
exact arithmetic of your own, and show the working. The lead holds answers to all five and
will compare; they are kept from you on purpose. Digits and places are written as a case
writes them.

| | First | Operation | Second |
|---|---|---|---|
| 1 | (2, 0) | plus | (0, 1) |
| 2 | (999999999999999999, 0) | plus | (0, 0) |
| 3 | (999999999999999999, 0) | plus | (0, 1) |
| 4 | (0, 17) | multiply | (2, 1) |
| 5 | (999999999, 0) | multiply | (1000000001, 0) |

Then say which further examples, if any, the brief's Dec 3 and Dec 4 need that K-Dec3 and
K-Dec4 do not list. Subtraction of amounts that cancel at different counts of places (1.20
minus 1.2) is already a case and stays one.

**A3. Whether to scan, and how.** The named cases are worked examples. The open question is
whether the three operations should also be walked against the rule of A1, computed in the
test in whole numbers of your own, over the ends of the range at every count of places and a
fixed-seed sample between them (X8, X12). Decide it and give your reasons. Three points to
answer in writing:

- **X7.** A scan's expected results are computed when the test runs, not written out. Say
  whether you read X7 as allowing that. The reviewer read it as allowing it; that is a
  reading, not a ruling. If you think the owner must rule, say so.
- **What a scan cannot prove.** A rule written in the test catches no misreading it shares
  with the build. Say which named examples must stay independent of the scan's rule for
  that reason, and what the scan cannot reach at all.
- **The ends.** If you scan, choose the digits and places you walk and say why. The fifth
  example above exists because one choice of ends could not reach a product of exactly 18
  nines without a 1 on one side. Say what your choice cannot reach.

If you decide to scan, write the scan. It must keep its arithmetic inside the widths you can
show are enough, with the bound written beside each step, and it must not claim to prove
anything for every decimal the type allows.

**A4. Write it into the cases.** In `crates/numbers/tests/cases/decimal_cases.rs`, and in a
new file `crates/numbers/tests/cases/decimal_scan.rs` if you scan, taken in by
`crates/numbers/tests/cases.rs`. Every case names its rule and statement (X4). Every existing
case stays.

**A5. Give Part A back before anything else.** Write
`docs/plans/NUMBERS_DECIMAL_CASES_NOTES.md` in your worktree, with A1 to A3 in full, the
checks you ran with their output quoted, and what you did not check. Name the file in your
reply and stop. Part B is not sent until this file exists.

## Part B: the comparison (sent by the lead after Part A)

The lead then puts the candidate in your worktree: its scan, its four examples and the
reviewer's fifth. You compare, and add a second section to the same notes file:

- each place where the candidate's rule differs from yours in A1, and which is what the brief
  says;
- each of the five examples where its answer differs from yours;
- how its scan differs from yours in the ends walked, the sample and the bounds, and anything
  in either that the other lacks;
- what you keep, change or take from it, and why. Taking a thing from the candidate is
  allowed once you have checked it against your own Part A work; say which lines you took.

Part B also settles two smaller things:

- **The headers.** Make the header of `cases.rs` and the opening comment of the scan true of
  what the files then hold: which expected results are written out and which are computed,
  and who wrote what having seen what. Claim no more independence than there was.
- **The scan's report.** The candidate gathers every differing pair before showing two, and
  works its rule a second time to count refusals. One pass can do both. This is tidiness in
  test code only; do it if you scan, and leave it if it costs clarity.

## How to check

After each change, in the worktree: `cargo fmt --check`;
`cargo clippy -p verity-numbers --all-targets -- -D warnings`;
`cargo nextest run -p verity-numbers`. At the end: `cargo xtask maps`, then
`cargo xtask gate quick`, and read its exit code. Quote what each printed.

A case of yours that fails against the build is a result, not a mistake to mend. Do not
open the build to see why and do not change the case to fit. Write down the case, what it
got and what you expected, and the sentence of the brief you rest on.

## What you may change

`crates/numbers/tests/cases.rs`, `crates/numbers/tests/cases/decimal_cases.rs`, the new
`decimal_scan.rs`, and your notes file. Nothing else: not the build, not the guide, the
standard, the brief, the plan or the task list, and not `maps/` by hand.

Do not commit, merge or push. Leave your work uncommitted in the worktree.

## What is not yours

These follow your work and belong to others. They are listed so that you do not do them.

- The fault planter records the planted faults, the reviewer's among them, against K-Dec3 and
  K-Dec4 in the X6 list.
- The lead proposes any change to the K-Dec3 and K-Dec4 rows of the task list.
- The Full gate, and the ordinary review by the other model family (W3), come before the
  lead reports to the owner. The work done so far was outside W3 and counts for none of it.
- The lead writes the review record of who contributed what.

You propose; the gate decides. Do not call the cases done, correct or sufficient.
