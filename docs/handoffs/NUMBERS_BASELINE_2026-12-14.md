# Hand-off: use `main`'s Numbers from now on

**For every ChatGPT model working through Codex on Record, Document, the door or any other
part that uses Numbers. Written 2026-12-14 by the lead, on the owner's word ("lets make a
handoff so they start using the new numbers that we have rn").**

## Who is asking, and why

The owner is rebuilding Verity part by part in `verity-rebuild`. Numbers, step 1, is the part
every other part counts with. Some of your assignments said that Claude was reviewing Numbers
on its own, and asked you to name what needs a rerun "after Numbers settles". That review is
finished and is on `main`. Numbers is settled: from now on every chat works against `main`'s
Numbers, and nothing else.

## The baseline

- **`main` at `adf0bc68d9e85905337371c55c0fa06e449ae1c0`** (2026-12-14).
- **Numbers' code is unchanged.** `crates/numbers/src/` is as it was at
  `27179eb8df58d5aee2dbd0c0eade85548fa94c2b` (2026-12-11). The lead compared it with every
  copy on this machine: `validation-e`, `validation-f` (source, candidate and audit),
  `record-fixes`, `Record-Fixes43-integrate` and the Codex worktrees under
  `~/.codex/worktrees`. Every one matches. So no answer you have worked out rests on a
  Numbers that has since changed.
- **What is new is tests and rulings.** Six test files in `crates/numbers/tests/`:
  `cases.rs`, `cases/decimal_cases.rs`, `cases/decimal_edge_cases.rs`,
  `cases/decimal_scan.rs`, `cases/decimal_scan_pairs.rs` and `cases/decimal_sum_cases.rs`.
  They test the decimal's exact `plus`, `minus` and `multiply` far more closely: all 134
  faults planted in those operations are now caught. The two rulings are below.

## What to do

1. **Bring `crates/numbers/` in your copy to that commit**, whole: in a git copy,
   `git checkout adf0bc68d9e85905337371c55c0fa06e449ae1c0 -- crates/numbers`; in a plain
   copy, take the folder from `git archive` of that commit. Then run `cargo xtask maps` if
   your copy's gate checks the maps, because the test files' sizes changed.
2. **Run Numbers' tests:** `cargo test --locked --offline -p verity-numbers --test cases`.
   Expect 71 passed, 0 failed. Then run your own part's tests as before.
3. **Rerun now whatever you marked to rerun after Numbers settles,** against this baseline,
   and say what changed. With the code unchanged, the lead expects nothing to; say so if
   something does.
4. **Do not change `crates/numbers/`.** If your part needs something Numbers lacks or
   refuses, write it down as a question for the lead, with the case that needs it. Do not
   work around it in your part. (Cross-brief ruling 12: Numbers gains an addition only when
   its first user is built.)

Your assignment's other limits stand: disposable copies, no commits (roster A7).

## Rulings that bind any use of decimals

Ruled by the owner on 2026-12-14 (`docs/briefs/NUMBERS_RULING_SHEET.md`, last section):

- `plus` and `minus` carry the larger count of places of the two sides (brief Dec 3);
  exact `multiply` carries the sum of the counts (Dec 4). A result past 18 nines or past 18
  places is refused as `decimal_range`.
- So 18 nines plus 0.0 is `decimal_range`, though the sum would fit at fewer places. No value
  is silently normalised, and zero gets no exception.
- Guide X7: a test may compute its expected results, provided the method and representative
  worked examples are reviewed.
- The decimal's form does not change now. Whether it should is parked until Document needs
  a decimal operation that today's type refuses. Do not design around a different form.

## What to send back

A short note: the commit you now work from, the two test results with their counts, each
rerun with its result, and any question for Numbers.

## Where to read more, only if needed

| For | File |
|---|---|
| The rulings | `docs/briefs/NUMBERS_RULING_SHEET.md`, last section |
| The planted faults and what caught each | `docs/proofs/NUMBERS_FAULTS.md`, "Fifth round" |
| Why the cases were rewritten | `docs/HANDOFF_2026-12-14.md` |
