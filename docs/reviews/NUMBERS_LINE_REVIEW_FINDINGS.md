# Numbers line review | First reading

20 December 2026. T21 for the owner. Base c504463, staged numbers-line-build. Paths below start at crates/numbers unless marked docs. I recorded this section from numbered, comment-free copies of all eight changed source files before reading source comments.

- src/line.rs 36–86, badness. Reject either stored magnitude above 2^37 with strain_range before cubing. Cube the unsigned top and positive bottom separately. Form 100 times the bottom cube and 10,000 times the top cube. Below the threshold round once to nearest. Otherwise return 1,000,000 hundredths and subtract the exact amount from that cap. Checked arithmetic failures give working_fault.
- Lines 152–158, make_badness. Narrow digits to i64, then construct a two-place Decimal. Either failure becomes working_fault. Attach the exact loss and line_badness.
- Lines 134–147, sum_weights. In order, reject a negative before adding it, then reject signed 64-bit overflow, both as weight_range. Only a completed zero sum gives no_weight.
- Lines 104–127, share_by_weights. Validate first, allocate one output per weight, then multiply the signed total by each checked prefix and divide by the full sum. Return nearest places with line_place. A second-pass overflow gives working_fault. Length errors propagate. Allocation is the only external resource used. No input changes or I/O. I could not infer the intended memory limit or failure policy.
- src/lib.rs 5–9, 32 exposes line. src/ratio.rs 9, 26, 67 supplies reduced signed tops and positive bottoms. src/decimal.rs 8, 26, 55 accepts up to 18 digits and 0–18 places or returns decimal_range. src/length.rs 8, 22, 48–49, 165 supplies the count and rounds before checking the grid range, returning length_range outside it.
- src/working.rs 10, 29–30, 78–79, 121, 170, 178 supplies signed 128-bit division, widened products and inclusive magnitude checks. Nonpositive divisors give working_fault. Comparing remainder with its complement sends ties away from zero.
- src/rounding.rs 6–11, 19, 33–34, 46–52, 66, 80–81, 126–127, 153, 170, 183, 219 adds LineBadness and its name. ExactLoss reduces by the common factor. Rounded stores result, loss and cause unchanged. The types alone do not enforce which caller chooses a cause.
- src/refusal.rs 5–10, 43–54, 82–84, 107–111 adds the three distinct errors above, their fixed names and display strings. These supporting changes add no other side effects. Intended future callers and ownership of wording are not visible in the code.
 
## Findings, in order of potential harm

**I recommend keeping this build through T22.** I found no wrong numerical answer, loss, cause or refusal in it. The first finding concerns whether sharing can finish. The next two describe hypothetical changes that escape the cases. I did not plant them.

### 1. Sharing can fail outside the refusal system

Lin 6–8 are ruled. H7's no-panic rule is proposed. In src/line.rs 105–111, share_by_weights reserves the entire output after validating only the weights. Consider total 1 and 2^27 weights, first 1 and the rest zero. Every place must be 1 with loss 0/1. The input takes 1 GiB. Each output must hold a length and an exact loss with two 128-bit fields. Even 16 bytes per output would require 2 GiB, beyond a 32-bit signed allocation limit. On a 32-bit target where the input fits, the capacity request panics. On 64-bit machines an exhausted allocator can abort. I did not run a memory exhaustion test or establish 32-bit support.

Agree on a caller limit or use fallible reservation with an agreed resource error. Neither weight refusal describes this. A process exit could lose unsaved edits. I found no evidence of a wrong saved value.

### 2. The bottom can be cubed too early without failing a case

Ruled Lin 5 and N2, proposed X6. In src/line.rs 47–54, badness correctly returns strain_range for 1/(2^63 − 1). Move only the checked bottom cube before line 47 and it gives working_fault because (2^63 − 1)^3 exceeds 2^127 − 1. The largest generated bottom is 2^40, whose cube fits at 2^120 (tests/cases/line_draws.rs 16–19, 93–117). The huge input in tests/fixtures/line_badness.cases 31 has the large number on top. Negation leaves the bottom unchanged.

Add the reciprocal with its fixed refusal. The hypothetical fault would misreport an ordinary range error as a defect in Numbers. It would save no wrong score.

### 3. No sharing case reaches a seventh weight

Ruled Lin 6–8, proposed X6. In tests/cases/line_draws.rs 124–174 and tests/fixtures/line_share.cases 8–51, draws reach six weights and rows reach four. Scaling and negation preserve the count. Imagine limiting the loop in src/line.rs 112 to six entries. For 7 by seven ones, each exact place is 7 × i / 7 = i. The current loop returns 1 through 7 with zero losses. The shortened loop returns only 1 through 6. All current lists fit the shortened loop.

Add that row and a long list ending in a negative weight. A future truncation could lose the end of a saved line.

### 4. The rounding promises disagree about who chooses and how much can be lost

Ruled Gen 5, Lin 2–3, Lin 7 and H11. In src/rounding.rs 71–72, 179–180 and 208, Rounding, Rounded and cause say the caller supplies the choices. Neither line signature accepts them. The module header gets the exception right. The badness comment at src/line.rs 23–35 omits the cause and leaves “at the ceiling” ambiguous. For 4442/957 the displayed 10,000.00 has positive loss. For 5 the same display has loss 1,000,000 − 10,000 × 125 = −250,000. The latter also falls outside the general nearest bound in docs/briefs/NUMBERS_BRIEF.md 464–465, Rnd 3. Capping is a separate operation from nearest rounding.

Name line_badness, distinguish the cube test from the displayed value and carry Gen 5's exception into Rnd 2 and the item comments. Keep the true loss. A future reader enforcing the general bound on saved scores could reject valid capped results.

### 5. Some caller lists omit Studio

Ruled H11. The new line entries are true. The lists in src/decimal.rs 8, 26, 55 and src/length.rs 48–49 omit existing callers. See crates/studio/src/code/units.rs 38–52 and 95–104. Studio constructs Decimal directly and calls Length::count. Its direct dependency at crates/studio/Cargo.toml 11 is also absent from src/lib.rs 21. These omissions predate this change. The brief at 1165–1167 allows later callers to wait until their parts exist.

Include Studio when updating these lists. No direct saved change. An incomplete list can hide the effect of a later conversion change.

### 6. The scans overstate coverage and hide some failures

Ruled Lin 7 and X7 review requirement, proposed X2. In tests/cases/line_scan.rs 14–26 and line_draws.rs 5–11, two equal weights and an odd total are said to make every place a half. For 7 by 1,1 the exact places are 7/2 and 7. Only the first is a half. Edge totals include 0, 1 and 2 (line_draws.rs 59, 142–147). A raw past-limit pair can reduce to 1/1 (111–117). In line_scan.rs 335–336 even one short of the limit counts as an endpoint. Lines 56, 147–162 name only four differing draws.

The controls also claim one error each. In line_control_cases.rs 36–40, 528 for 3/8 implies loss 528 − 527 11/32 = +21/32, yet the control supplies −11/32. At 141–145, 4 − 10/3 is +2/3, yet the control supplies −2/3. Either wrong loss can reject a control even if the nearest check disappears.

Use consistent losses for those controls, label the draw classes by what they generate, count exact endpoints separately and retain every failed input. No direct saved change. These gaps make regressions harder to isolate.

### 7. Test helper arguments and change size

Proposed code standard sections 5 and 10. In tests/cases/line_control_cases.rs 206, position takes three interchangeable i64 values despite the named Position fields. Swapping 6 and 12 in position(9, 6, 12) turns 9/2 into 18. Use named fields there and for the top and bottom pairs in line_reckoning.rs 80, 96 and line_scan.rs 198. The staged Numbers diff has 1,770 insertions and 44 deletions against guidance to split around 400 changed lines. Consider separating the extra scans and controls while keeping the interface and worked cases together. Neither issue directly changes a document.

## Checks and limits

1. **Answers.** I ran cargo nextest run -p verity-numbers --no-fail-fast. All 81 passed, none skipped. My separate Python Fraction calculation checked all 32 badness and 44 sharing fixture rows, including all 21 and 19 brief rows respectively. Zero differences in values, losses, shares or refusal names. The Rust comparisons also check causes. I found no arithmetic error in the two tables or closing workings.
2. **Bounds.** For stored magnitudes a,b ≤ 2^37 each cube is at most 2^111. The threshold 100b³ is below 2^118 and 10,000a³ below 2^125. Only after the lower branch returns does line 76 form 1,000,000b³ ≤ 10,000a³. Their difference fits. Each nonnegative prefix fits the validated sum. Its product with either length extreme is at most (2^53 − 1)(2^63 − 1) < 2^116. The widened multiply never clamps.
3. **Order.** 2^38/2 reduces to 2^37/1 before the inclusive check. Both signs at the limit pass. One beyond either limit fails. A zero bottom fails in Ratio::new. In sharing, even total zero must pass validation. Two weights of 2^62 overflow on the second addition. A single 2^63 − 1 succeeds.
4. **Overlap.** The lead is right. Empty or all-zero lists contain no negative and cannot overflow. A list such as [1, −1] sums mathematically to zero but fails before completion. The refusal header's precedence rule survives.
5. **Loss.** A half would require b³ to divide 20,000 with odd quotient times a³. The only possible b are 1, 2, 5, 10 and all four quotients are even. Equality at the cap would require a rational cube root of 100, impossible since its prime exponents are 2. Thus ordinary losses are strictly inside half a step and capped losses strictly negative. At 4641/1000, 4642/1000 and 4442/957 the losses are −46721/100000, −3322161/12500 and +304120000/876467493. At 1/2^37 the loss is −625/2^107. Reduction gives zero as 0/1.
6. **Places.** For 10 by three ones, rounding 10/3, 20/3 and 10 gives 3, 7, 10. Independent shares give 3, 3, 3 and fail. The final prefix equals the denominator, so the last place is exact. Zero weights repeat a place. Both signs of 9 by 6,3,3 give first losses of ±1/2. The tables cover both length extremes, a lone weight and total zero.
7. **Comments.** I checked the changed source promises and caller additions against the functions and searched production sources. Neither public line operation has a production caller. The private helpers and new refusal entries match. No wording was changed. Owner wording and T22 decisions remain open.
8. **Cases.** Badness fixture lines 6–26 cover the first table in order. Sharing lines 8–21 and 33–37 cover the second. The scans check 22,000 strains and 14,000 sharings by multiplying answers back and checking the gap, with separate fraction reduction and a wider sum. They share the cube threshold and consume Numbers' reduced ratio. They cannot independently prove that constructor or internal check order. I did not rerun Full, twin comparisons or fault planting.
9. **Choices.** Two passes with exact reservation, shared Division rounding and a private decimal constructor are implementation choices. A checked reservation and an inline conversion were possible. The public signatures, causes and running places were settled.
10. **Hygiene.** I found no additional production issue under section 19. The fixed refusal sentences match the proposals. I did not treat their wording as ruled.

**Review record.** I used git diff --cached c504463 for Numbers, including staged line.rs blob ea9d5ea. No unstaged Numbers diff appeared. A Python script preserved strings and numbered the sources in temporary storage outside the repository. There were no block comments. The first temporary directory expired between commands, so I regenerated and read the copies in one command. While locating the assigned plan ranges, my search also displayed headings and short matching excerpts outside Q1–Q8 and T21–T23. That exceeded the requested plan scope. I opened no excluded file or other worktree. I changed only this report and made no commit.
