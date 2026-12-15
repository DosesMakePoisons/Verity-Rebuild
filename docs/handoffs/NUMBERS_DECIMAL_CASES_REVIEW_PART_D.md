# Hand-off: second reading of the exact decimal cases, Part D

**For the ChatGPT reviewer who wrote the Job 1 review of 2026-12-14, at high effort. Written
2026-12-14 by the lead, on the owner's word ("Yes, package it").**

## Who is asking, and why

Your Job 1 review of the case writer's exact decimal cases made five findings. Finding
checkers and the lead tried to disprove each, and every one was confirmed
(`findings/NUMBERS_DECIMAL_CASES_REVIEW_FINDINGS.md` in this packet). The case writer was
sent back and made the changes it calls Part D. This is the second reading of that work.
It is a reading of what changed, not a second review of the whole.

Job 2, the decimal's form, is not part of this. It waits on the owner's answers to your five
questions. The owner's rulings of 2026-12-14 still bind: N8 and every existing case stand, 18
nines plus 0.0 is `decimal_range`, no value is normalised, zero gets no exception, and X7
allows a computed expected result provided the method and representative examples are
reviewed.

## What changed in Part D

The case writer still has not seen the build. It was told your three wrong builds in words
and given the three pairs you named; it worked the answers itself. It did not see your
suggested rows or your patch, and neither did the lead.

| Your finding | What was done |
|---|---|
| 1 to 3, three pairs no case reached | A new file, `decimal_edge_cases.rs`, with 12 written-out rows: your three pairs and nine neighbours the case writer judged needed (the other 32-bit edges for `plus` and `minus`, the unsigned sum edge, the product with the other sign, two products past 32 bits that fit, and the zero product in the other order and at 18 places). `decimal_cases.rs` had no room under the 400-line limit |
| 4, the scan could shrink or go quiet | The walk fails on the count of differing pairs, and the shown examples are only the message. It fails unless it walks exactly 4,289,041 end pairs and 20,000 sampled pairs. Its 109 end digits are checked member by member against a second working, and its 2,071 ends are checked for each digit at every count of places. The promised counts are written apart from the code that builds the walk |
| 5, the headers | `cases.rs` no longer claims the scan is the only file with computed results, and its history is gone. The scan's opening comment names all three written-out files and states what the X7 ruling requires. The comment on `drawn` says what the draw does. The order of events is in the notes |

## What the lead checked, so you need not find it again

All in throwaway copies on the baseline Numbers tree
`7215ce381ac042db43105bedd91ff6936b4d0896`. `evidence/` holds the driver, its output and the
result lines.

- The sound build: 71 of 71 tests pass.
- Your three wrong builds, as the finding checkers planted them: each now fails. The
  saturating and the wrapping subtraction and the signed square each fail one edge-case test.
  The zero product in the build alone fails an edge-case test and the multiply scan. The zero
  product shared by the build and the scan's rule fails an edge-case test.
- Your three ways of weakening the scan: the power 10^8 left out, and the sample cut to
  1,000, each fail all three scans. Nothing shown, with the zero-product build, fails the
  multiply scan and an edge-case test.
- The 134 planted faults and six sound controls, replayed a fourth time: 134 caught by the
  scan, 134 by a hand-written case, six controls passing.
- **The Full gate passed** in the case writer's worktree: exit code 0, 14 seconds
  (`evidence/gate-full.log`). The Deep gate has not been run.
- Since the packet you reviewed, `decimal_cases.rs` is unchanged and `decimal_sum_cases.rs`
  differs in comments only. `part-d.patch` is the whole difference from that packet.

**Not checked by anyone:** your "conforming variant" of finding 1; whether the scan can be
weakened in ways other than the three you showed. The case writer names one itself:
narrowing the sample's values while keeping its size.

## What to look for, in this order

1. **The 12 edge rows.** Is any expected answer wrong by the brief? Does any row use the
   scan's rule or depend on it? Do your own three suggested rows differ from the case
   writer's rendering of the same pairs, and if so which is right? Is any of the nine
   neighbours a row that cannot fail, and should it stay?
2. **The scan's self-checks.** Find a way to weaken the scan that still leaves every test
   green: a member swapped for another with the count unchanged, the second working sharing
   a mistake with the first, a promised count that follows a change it should catch, the
   sample narrowed in value. Show the change and the run. Say also whether the self-checks
   are more machinery than the risk deserves, and whether any of it could reject a sound
   change to the walk that a later case writer might reasonably make.
3. **The rule is unchanged, but confirm it.** `kept`, `at_places`, `rule_sum`,
   `rule_difference` and `rule_product` should read as they did when you accepted them. Say
   if any line of them moved.
4. **The headers.** Is every sentence now true, of this file and of the test program? Is
   anything a later reader needs now missing, the split between rows written blind and rows
   aimed at described wrong builds above all?
5. **The standard.** The new file and the longer scan against the code standard and the
   guide's section 19, where the lints would not catch a break. The scan is now 346 lines.

## What you are given

| Folder | Contents |
|---|---|
| `cases/` | The five changed or new test files in full |
| `cases.patch` | The whole change against `main` at `7fb3412` |
| `part-d.patch` | Only what changed since the packet you reviewed |
| `notes/` | The case writer's notes; Part D is the last part. Read the files first and the notes after, as before |
| `findings/` | The record of the checks made on your review |
| `evidence/` | `partd.py` and `partd.log` (the nine checks), `round4/` (the fourth replay), `faults/` (the subtraction faults as planted), `gate-full.log` |

`SHA256SUMS` lists every file.

## What to give back

For each finding: the rule or brief statement and whether it is ruled or proposed; the file,
line and function; a failing case, meaning the exact change or input, what happened, what
should have, and your working (roster rule W3); and the harm if it stood. A finding without
a case is marked "no case". Then say what you tried that found nothing, by item of the list
above. If Part D closes your five findings, say so for each by number.

Change nothing in the repository or its worktrees and commit nothing. If you cannot run a
check, say so; never report what an unrun check would show. Your findings are advice: a
finding checker will try to disprove each, and nothing is ruled until the owner says so.
