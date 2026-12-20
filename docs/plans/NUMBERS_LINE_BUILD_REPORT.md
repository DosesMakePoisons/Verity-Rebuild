# Numbers line operations: the builder's report (T10, T11)

Branch `numbers-line-build`, at commit c504463. The work is uncommitted; changed files are
staged with `git add` only (B8).

## Files

Added: `crates/numbers/src/line.rs`.
Changed: `crates/numbers/src/lib.rs`, `refusal.rs`, `rounding.rs`;
`crates/numbers/tests/cases/build_cases.rs`, `general_cases.rs`, `support.rs`,
`fault_cases.rs`; `maps/FILES.md`, `maps/ITEMS.md` (by `cargo xtask maps`).

## Quick gate, as printed

- After T10: `quick gate: passed in 5 s`, exit code 0 (also printed: a warning for
  `xtask/tests/cases/desktop_cases.rs`, 402 code lines).
- After T11: `quick gate: passed in 3 s`, exit code 0 (same warning).

## Numbers test run (`cargo nextest run -p verity-numbers --no-fail-fast`, after T11)

72 run, 70 passed, 2 failed. Both are in the case writer's files, which I did not edit:

- `interface_cases::public_item_cases`: "the part makes nothing public that plan section 2
  does not fix: got ["fn badness", "fn share_by_weights", "mod line"], want []".
- `refusal_cases::every_refusal_caused_cases`: 3 failing cases: `strain_range`, `no_weight`
  and `weight_range` each "has a pair of the brief's table, or is listed as caused by no
  input, and not both: got false, want true".

After T10 the same two failed, with `fn badness` and `mod line`, and `strain_range` alone.

## Questions 3.9 did not answer

None that I had to decide.

## Task file against 3.9

- The task file (section 3) names `fault_cases.rs` as holding "a match on `Refusal`". It also
  holds `refusal_declaration_order`, a list of the refusals' names in order, which fails
  unless it takes the new names. I added `StrainRange`, `NoWeight` and `WeightRange` to it,
  in their stated place. That is one more edit than "a match".
- `support.rs` also holds the length of `REFUSALS` (11, now 14), and `general_cases.rs` that of
  `CAUSES` (5, now 6); I changed both counts.

## Not built as written, not checked

- Nothing left unbuilt. The three sentences are 3.9's proposed ones, word for word.
- Not run: the Full gate, the Deep gate, `cargo doc`, any fault planting (X6), and any seeded
  scan. My own checks are the worked tables of 3.9 (23 badness rows, 20 sharing rows) in
  `build_cases.rs`; badness losses of the two near-100 rows were worked in exact fractions in
  Python outside the repository. No check of `build_cases.rs` against H9's 400-line aim: it is
  429 physical lines, and the gate printed no warning for it.

## Update after the reader's changes

My own line checks in `build_cases.rs` were removed (the file is back to its 350 lines): every
one of the 23 badness and 20 sharing rows is a row of the case writer's `line_badness.cases`
and `line_share.cases`. The Quick gate after the update printed `quick gate: passed in 3 s`
(exit 0); the Numbers run was 81 run, 81 passed.
