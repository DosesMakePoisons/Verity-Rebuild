# Planted faults: the gate program

The list rule X6 asks for (code standard, section 2). Each fault was planted, the tests were
run, and the code was put back. Planted on 2026-12-03 by the lead, by script.

| Rule | Fault planted | Caught by |
|---|---|---|
| H8 | a part's build may use the stand-in engine, not only its tests | parts_table_cases -- H8 placement may not build against the stand-in |
| H14 | outside code is reported only when it HAS a ruling | parts_table_cases -- H14 outside code needs a ruling |
| standard s2 | a crate that does not take the shared lints is not reported | lint_inheritance_cases -- standard s2 a crate must take the shared lints |
| H8 | test-only uses are read as build uses | manifest_reading_cases -- H8 a manifest is read in all three layouts |
| H9 | the file length limit is raised to 500 | hygiene_cases -- H9 a source file over 400 lines is found |
| H13 | Windows line endings are not looked for | hygiene_cases -- H13 Windows line endings are found |
| H12 | only lines WITHOUT a leftover word are reported | hygiene_cases -- H13 a clean file passes; H13 Windows line endings are found; H9 a source file over 400 lines is found |
| M1 | the file map lists only the maps themselves | map_cases -- M1 the file map leaves out the maps themselves; M1 the file map counts lines |
| M1 | private items are listed as public | map_cases -- M1 public items are listed and private ones are not |
| A2 | the old-code guard is case-sensitive | old_code_guard_cases -- A2 a forward-slash path into the old repository is blocked; A2 a doubled-backslash path is blocked; A2 capital letters do not get past the guard |
| A2 | the old-code guard ignores backslash paths | old_code_guard_cases -- A2 a doubled-backslash path is blocked |
| standard s1 | a file holding a common misspelling of "the" is added under docs/ (planted by hand, 2026-12-03, second lead session) | the gate's spelling step: `cargo xtask gate quick` failed on it and passed once it was removed |
| H8 | Numbers' tests are allowed the stand-in engine again (planted by hand by the builder, 2026-12-10) | test_use_cases -- H8 numbers' tests may not use the stand-in engine |

## Automatic fault planting (cargo-mutants), 2026-12-03

The first run planted 118 faults: 16 caught, 19 missed, 83 would not build. The builder then
made five checks in `gate.rs` public with no change in behaviour (`GateLock`, `budget`,
`is_over_budget`, `step_failures`, `check_tree`), and the case writer added cases from that
interface alone, in `xtask/tests/cases/`. The second run planted 127: 34 caught, 2 missed, 91
would not build, in 88 s.

The two still missed change only what is printed, not whether the gate passes:

| Fault | Why no test |
|---|---|
| `run_gate`: a failed step's output is printed for passed steps instead | The step is still counted as failed by `step_failures`, which is tested. Only the printed text differs. |
| `run_gate`: the Deep gate's note is printed for the other levels instead | A note only. |

After the guard fixes and their cases (2026-12-03, same session), the run planted 169 faults:
49 caught, the same 2 print-only faults missed, 118 would not build. The Deep gate took 129 s.

The owner ruled on 2026-12-03 ("Yes, both") that these two faults are skipped and the Deep
budget is 180 s. They are listed, with the reason beside each, in `.cargo/mutants.toml`.

After the fixes for the review of af98824 (2026-12-04; see
`docs/reviews/REVIEW_af98824_FINDINGS.md`), the run planted 261 faults: 88 caught, 10 missed,
163 would not build. The missed ten were the over-budget check in `run_gate` (both ways) and
eight in the new manifest reader: the `[lints]` check, and how a line is split around quotes,
escapes and `#` comments. The case writer added cases for each, from the interface alone. The
next run planted 261: 97 caught, none missed, 164 would not build. Fault planting took 519 s,
so the Deep gate failed on its 180 s budget.

The cases that caught faults for rules with no row above: roster A7 in `cases/lead_cases.rs`;
X2 (formerly cited as B2) and B3 in `cases/gate_cases.rs` and `cases/budget_cases.rs`; B7 in
`cases/hook_cases.rs` and `cases/shell_cases.rs`; M2 in `cases.rs`, including
`map_repeat_cases`, which replaces the case wrongly cited as M6. The case-by-case catches are
in cargo-mutants' own output, which is kept only in `target/`.

After the owner's ruling of 2026-12-04 ("Yes, changed code"), Deep plants faults only in the
code changed since `main`. The first such run, covering all of that day's fixes, planted 118:
54 caught, 2 missed, 62 would not build, in 289 s. Both missed faults change only what is
printed. One is the ruled `delete !` fault, moved from `run_gate` into `say_step`; its skip
now names `say_step`. The other flips the check behind the note "nothing changed since
`main`"; the owner ruled on 2026-12-04 ("Yes, skip it") that it is skipped too. Both are in
`.cargo/mutants.toml` with their reasons.
