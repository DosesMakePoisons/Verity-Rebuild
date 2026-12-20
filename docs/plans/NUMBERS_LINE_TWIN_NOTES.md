# The two builds of Numbers' line operations, compared

**Task T14 of `NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`. Written by the lead on 2026-12-20.
Nothing here is on `main` except this note. Both builds are uncommitted in their worktrees, at
commit `c504463`.**

## What was compared

- **The build:** worktree `numbers-line-build`, by a Claude builder (Sonnet).
- **The twin:** worktree `numbers-line-twin`, by the other model family's builder, in a fresh
  conversation, from the hand-off `docs/handoffs/NUMBERS_LINE_TWIN_BUILDER.md`.
- **The cases:** worktree `numbers-line-cases`, by a Claude case writer (Sonnet) who saw neither
  build. Eleven files under `crates/numbers/tests/`, copied unchanged into both builds.

## What was run, and what it gave

| Check | The build | The twin |
|---|---|---|
| Numbers tests with the cases in | 81 of 81 passed | 83 of 83 passed |
| Quick gate with the cases in | Passed | Passed |
| Answers for 608,534 seeded inputs | One file | The same file, byte for byte |

The counts of tests differ only by each builder's own checks, which go with the build that is
not kept.

The seeded inputs were 408,520 strains and 200,014 sharings, from the seed `0x5EED_2026_1220`,
written by a scratch program outside the repository that each build was compiled into in turn.
They gave 342,881 badness answers and 6,886 refusals, all `strain_range`; and 135,123 sharing
answers and 62,517 refusals, as `no_weight` or `weight_range`. The rest were inputs neither
build was asked about, such as a ratio with a bottom of nought.

## Every difference, and how it is sorted

| Difference | Sorted as |
|---|---|
| The first Quick gate with the cases in failed in both builds: three blocks nested too deeply in `line_scan.rs` | A faulty case file. The case writer mended it; no seed, count or checked property changed |
| Two existing tables, `interface_cases.rs` and `refusal_cases.rs`, failed in both builds until the case writer's lines were in | A gap in the task list, which named three files where five needed lines. Not a fault in either build |
| Both builders extended a second list in `fault_cases.rs` that the task list did not name | The same reading by both. A gap in the task list |
| No difference in any answer or refusal | Nothing to sort |

## Questions the brief did not answer

1. **From the twin:** what should happen if the list of places cannot be given memory? Both
   builds do nothing special. For the owner.
2. **From the case writer:** should a case pin the wording of the three new refusals' sentences?
   They are proposed, and the owner words them. For the owner.
3. **From the case writer:** task T9 says a place's answer lies within "less than one hundredth"
   of the exact value. That is badness's property. For sharing an exact half gives a loss of one
   half, so the case writer checked "at most one half, away from nought on a tie", which is what
   N3 says. A fault in the task list, not a question.

## Not yet done

The Full and Deep gates on either build. Fault planting, which proves the cases catch a wrong
build. The review by the other model family. The scans check answers against the case writer's
own reckoning and write no answer file; the line-by-line comparison was the lead's scratch
program.
