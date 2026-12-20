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

## The review of 2026-12-20 and what was done

All of this section is the lead's record, not a ruling. A ChatGPT reviewer read the kept build;
its report is `docs/reviews/NUMBERS_LINE_REVIEW_FINDINGS.md` in the worktree `numbers-line-build`.
Finding checkers then checked each finding against the code, and mends were made.

**The reviewer's verdict.** Keep the build. It found no wrong answer, no loss, no cause and no
refusal that was wrong. It ran 81 of 81 cases, and all 76 fixture rows matched its own separate
reckoning. It also agreed with the lead that `no_weight` and `weight_range` can never both
hold, so the rule in the refusal header stands.

| Finding | What the checkers found | What was done |
|---|---|---|
| 1. Sharing reserves memory for the whole list and cannot refuse by name if memory runs out | Checked: not a fault in the planned use. The breaker's limit of 100,000 pieces holds the list to about that many weights, and nothing builds for a 32-bit target | No mend. The owner has not spoken to it in his own words; it is open with him |
| 2. The bottom's cube could be moved before the range check unnoticed | Confirmed | Two rows added to `line_badness.cases`: 1 over 9223372036854775807 and its negative, each `strain_range` |
| 3. No case with seven weights | Confirmed | Four rows added to `line_share.cases`: ten by seven ones (places 1, 3, 4, 6, 7, 9, 10); seven by seven ones (places 1 to 7, nothing lost); and a negative seventh weight and a negative eighth weight, each `weight_range` |
| 4. Comments on rounding | Stands in part. The brief is not contradicted: Lin 3 gives the capped loss as the true loss | Four item comments in `rounding.rs` and the comment on `badness` in `line.rs` were made true |
| 5. "Used by" lists omit callers | Stands, and was wider than reported | Every "Used by" line in the eight changed source files was checked against the code and about forty were corrected. Only comment lines changed |
| 6. The scans overstate coverage | Stands in part. The claim that a failing scan hides failed inputs was disproved | Three controls were wrong in two ways at once and now carry their true loss: 3/8 offering 528 gives +21/32; offering 526 gives -43/32; ten by three ones offering 4 gives +2/3. Four comments made true. One tally now counts exact endpoints only |
| 7. Look-alike helper arguments; the size of the change | Note only; both rules are drafts | Helper arguments now use named fields. The change was not split: 231 lines in `src/` and 1,539 in `tests/` |

After the mends the word keeper read the names. Test helpers that used a guide word in a second
sense were renamed: class to batch, answer to result, record to tally, `Position` to
`PlaceSums`, `Placed` to `Places`, and the `Strain` and `Badness` holders to `StrainHeld` and
`BadnessHeld`. The Full gate passed on the kept build in 31 seconds. The fixtures now hold 34
badness rows and 48 sharing rows.

**A lesson.** 69 faults were planted (`docs/proofs/NUMBERS_LINE_FAULTS.md`), and the review still
found two kinds that were never tried: an order changed and a loop cut short.

## Not yet done

- The Deep gate on the kept build.
- The two faults the review found untried, a reordered range check and a loop cut short: six
  fixture rows now cover them, but the faults have not been planted and confirmed caught.
- The owner's word on finding 1, and his reading of the comments and the three refusal
  sentences (tasks T25 and T26).

Done since this note was first written: the Full gate on the kept build, fault planting, and
the review by the other model family. The scans check answers against the case writer's own
reckoning and write no answer file; the line-by-line comparison was the lead's scratch program.
