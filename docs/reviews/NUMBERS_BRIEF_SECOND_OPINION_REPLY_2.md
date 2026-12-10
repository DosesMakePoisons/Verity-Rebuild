# Second opinion on decisions 18 to 20 of the Numbers brief (draft 3)

**From a ChatGPT model, pasted to the lead by the owner on 2026-12-10. Kept as given, below
the line.** It answers a prompt the lead wrote that day for the three decisions draft 3 added
(roster W4). The reply is advice; nothing in it is ruled. The lead recomputed its
counterexamples for findings 1, 2, 3, 6, 8 and 9 and each holds: the walk of finding 1 ends
1.1952064 units from the exact answer where the brief's bound for one fallback is under one
unit; the sum of finding 2 does not fit though the whole level's result is zero; and 125
child steps of 1,000 are exactly 128 of 1,024.

---

I would adopt **18, 19a, 19b and 20**, with the corrections below, and **revise 19c**. The arithmetic in Chi 4, Chi 7, Chi 13 and Dbl 4 checks out, including both large-number examples. The most consequential error is in **Chi 12's bound**: it covers one middle rounding, but the walk it specifies can round in the middle more than once.

### Findings, highest harm first

1. **Decision 19a, Chi 12 — The published error bound can be broken by a legal walk.** Start with 100 child steps and zero origins. Apply the following ratio three times on the child grid, then apply `1,000/1` into units so the final conversion preserves the numerical count.

   `q = 7,968,000,000,000,000,001 / 8,000,000,000,000,000,001`

   The first scale gives just over `99.6`. The reduced numerator of `100q²` exceeds `2^127−1`, so the second scale triggers a fallback and `99.6…` rounds to 100. The third scale does the same. The top rounds to **100 units**. The exact answer is `100q³ ≈ 98.8047936` units, an error of about **1.1952064 units**. Applied to either middle rounding alone, the stated bound is less than one unit. Both errors reached the top. Also, a negative scale requires an absolute value even for a single fallback.

   **Recommendation.** Write: "With nearest rounding, the final error is at most half a top-grid step, plus half a step for **each** fallback multiplied by the absolute number of top-grid steps per step at that fallback." For exactly one child-grid fallback followed by scales whose product is `s`, this gives `1/2 + |s|/2,000` units. Keep the level and grid with each loss. Describe 19a as avoiding unnecessary roundings. Fewer roundings do not guarantee the smallest actual error on every input.

2. **Decision 18, Chi 10–12 — The fit test is precise for each operation. Its placement in the walk is part of the ruling.** Two builders following Chi 12 literally must add the origin, test that reduced sum, then scale and test again. That can trigger a fallback even when the exact result of the *whole level* fits. Take Chi 13's "At the limit" fraction, give it origin `+2`, then scale by zero. The sum exceeds the numerator limit, as Chi 13 says. The whole level's exact result is `0/1`. Testing after the addition and testing after the level give different rounding histories for the same point.

   **Recommendation.** Put this sentence on the ruling sheet: "Fit is tested separately after the exact origin addition and after the exact scale and grid change, in that order, for each coordinate. A later cancellation does not undo an earlier failure." On failure, restart from the local distance **before the addition**, as step 3 intends. Add the zero-scale case and check the reported cause and loss as well as the final zero. If the owner wants fit to mean the result of a complete level, change the operation before the builders start.

3. **Decision 19c — The negative-scale objection is sound, but it proves less than the proposed refusal.** Downward rounding of `+0.5` gives zero. Multiplication by `−1` puts that zero **above** the exact `−0.5`. This rules out blindly using the same direction at every level. It leaves two different promises available: a conservative bound on the requested side, or the *closest* grid point on that side. Only the second promises the exact floor or ceiling.

   **Recommendation.** For an outward bound, permit fallback. At each middle rounding use the requested direction if the remaining signed scale is positive and reverse it if negative. A later zero scale erases that coordinate's earlier error. An equivalent option is to carry a lower and an upper endpoint, swapping them across negative scales, then select the requested endpoint at the top. Both preserve the requested side, subject to ordinary count-range refusals. Neither guarantees the closest endpoint: with the `q` above, `floor(100q²) = 99`, but flooring `100q` first and scaling again gives `floor(99q) = 98`. If exact floor or ceiling is required, use an interval when both endpoints certify the same answer and specify refinement or refusal otherwise. Put that distinction to the owner. His decision 9 did not exclude down and up.

4. **Decision 18, Gen 7 and Chi 10 — Signed 128-bit work is sufficient, but the method in the table is incomplete for addition.** Its instruction to cancel across and check each product works for scaling. Applied to `a/b + k`, checking `k×b` first wrongly refuses Chi 13's valid `−2` addition.

   **Recommendation.** Give the builders these two bounded methods.

   - **Scale.** Return `0/1` for zero. Otherwise keep the sign separately and cancel every numerator factor against every denominator factor, **including the grid factor of 1,000**, before multiplying. For positive factors, test `x ≤ (2^127−1)/y` before forming `x×y`. Once all cross-factors are cancelled, failure of that test means the reduced result really is outside the limit.
   - **Add.** Divide the signed numerator by its positive denominator to obtain a whole part and a remainder. Add `k` to the whole part. If the remainder and new whole part have opposite signs, borrow one whole step toward zero and adjust the remainder by one denominator so their signs agree. Then multiply and add with limit checks. For example, a positive `a/b < 1` plus `−2` has numerator `−b − (b−a)`. Both terms have the final sign, and `2b` is never formed. Since `gcd(a+kb,b)=gcd(a,b)=1`, no later reduction can rescue an oversized final numerator.

   Both methods implement the reduced-result test, including the symmetric limit that excludes `−2^127`. Chi 12's claimed safe start also holds: from a whole count, the count-times-ratio numerator uses at most 116 magnitude bits before the grid change. Even allowing a factor of 1,000 and an origin times the scaled denominator, the sum stays below `2^127`.

5. **Decision 18 — The alternative of combining scales is dismissed too broadly.** The sheet correctly identifies a limitation of using only the existing 63-bit `Rat 3` and `Chi 6`. But an intermediate origin does have an exact mathematical place: for two levels the answer before final rounding is `x(s₁s₂) + o₁s₂`, with grid factors included in the scales. Neither term needs separate rounding if they are summed exactly. Conversely, when `x=0` and all origins are zero, the proposed point method carries `0/1` through scales whose product would overflow `Rat 3`.

   **Recommendation.** Keep the carried point. Say that it handles origins with the two proposed operations, and that fit can differ from point to point. A precomputed exact scale **and offset** is a valid alternative, but needs a representation and fit rule of its own. The prototype's reported result supports exact evaluation before rounding. It does not settle which representation to use.

6. **Chi 12, steps 3 and 4 — State exactly which out-of-range count ends the walk.** Let `L=2^53−1`. On one grid, start at `L`, scale by `2`, and give the top level origin `−L`. The exact final position is `L`. Step 4 as written refuses when Chi 11 tries to return the local distance `2L`, before adding the origin. At a fallback, the opposite ambiguity arises when the rounded local count fits but adding the middle origin exceeds the count range before a shrinking scale.

   **Recommendation.** Specify both results explicitly. I favour rounding the local distance before translation, as decision 6 requires, but keeping the rounded integer as a working value until the origin is added, then checking the count that must actually be returned. That preserves the half-across-origin examples and accepts the final `L`. If the owner wants every intermediate rounded local distance to be a legal count, keep the current order and add `length_range` to the expected result for this case. In step 3, "always fits" applies to the retried **scale from a valid whole count**. Either preceding checked operation can still refuse.

7. **Section 6 — Several wrong builds could pass the new proofs.** The 13,000-position sample never reaches the limit. The fixed fallback uses a failed **scale**, zero origins, one fallback and nearest. An implementation that mishandles a failed **origin addition**, drops the first of two losses, or silently falls back on a directed request can pass those cases. The 300-level check also has an identity pair: an implementation that skips the pair gives 7 after one pair and after 150.

   **Recommendation.** Add four fixed checks: the failed-add case from finding 2, the two-fallback walk from finding 1 with all causes and losses in order, up and down across a negative remaining scale under the adopted 19c rule, and the **first half** of the identity pair. Starting from 7 child steps, the first local distance is `7/3000` unit before origin 5. Check it through Chi 11's observable result and loss. Also test a scale whose raw numerator would overflow but whose grid factor cancels; the existing `−2` witness exercises addition. At step 9 run these through the real placement walk. A hand-followed sequence at step 1 can prove the primitives only.

8. **Decision 20, Dbl 3 — The four marks are complete and exclusive. One test should distinguish reduction from premature marking.** In the marked case the reduced denominator is at least `2^127`. Only a negative binary exponent can cause this. The reduced numerator magnitude is then below `2^53 × 2^63 = 2^116`, so the nonzero exact value satisfies `0 < |x| < 1/2048`. A zero input or zero ratio reduces to `0/1`. For positive `x`, the only possible answers are zero and one. For negative `x`, they are zero and minus one. Subtracting `x` gives exactly the four open intervals in Dbl 3, including when the ratio changes the sign.

   **Recommendation.** Adopt 20 as written. Add `2^-127 × 2/1`: nearest gives zero with the **exact fraction** `−1/2^126`. A builder checking the unreduced denominator would wrongly return a mark. Also run positive `2^-127` with ratio `−1/1` to ensure the mark follows the product's sign. The `2,048` bound is independent of the child grid.

9. **Decisions 9, 14 and 17 — The three rulings are identifiable; the grid-migration debt contains one false claim.** The guide, brief and sheet carry through 1,000 steps, raw binary64 bits, and top rounding wherever the chosen working fits. The sheet correctly labels 19c as a proposed departure. I found no current calculation accidentally using 1,024. The historical fixture sizes and planted faults use it deliberately. But the brief and sheet say changing back to 1,024 would round *every* sub-unit coordinate. `125/1000 = 128/1024` exactly. More generally, an old count `c` converts exactly when `125` divides `c`, since `1024/1000 = 128/125`.

   **Recommendation.** Correct the debt note in both places. A finer grid that is a multiple of 1,000 preserves precision **provided the converted count fits**; with fixed count limits it reduces physical reach. Also qualify decision 8's statement about detail finer than a child step: stored coordinates use whole steps, while Chi 9 deliberately carries fractional steps during evaluation.

### Independent arithmetic check

I recomputed the fractions and decoded the hexadecimal binary64 inputs independently. **None of the worked answers in the four requested statements differs.**

| Statement | Results checked |
|---|---|
| **Chi 4** | `1500/1000 = 1.5` gives nearest 2, down 1. `−500/1000` gives nearest −1, up 0. One child step gives nearest 0 with loss `−1/1000`, or up 1 with `+999/1000`. `125/1000 = 1/8` gives nearest 0 with `−1/8`. `1000/1000` is exact. |
| **Chi 7** | `1331×5/(4×1000) = 1331/800` gives 2 with `+269/800`. Rounding early gives 1 with `−331/1000`, followed by `5/4 → 1` with `−1/4`. |
| **Chi 13, first five cases** | The half-step amplified by 4,000 gives exact 2 versus level-by-level 4. `±1499/3000` gives zero with loss `∓1499/3000`; the level-by-level results are `±1`, with the printed positive-case losses `+1/3` and `+1/2`. For "Origins", `(5+7/3)×5/(4×1000)=11/1200`, giving local zero and final `−12`. The two half-across-origin cases give 1 and 0 in the stated order. Both identity scales preserve 123,456. |
| **Chi 13, "At the limit"** | The reduced numerator is `91,957,019,207,442,086,949,464,237,767,365,639,029`. The denominator is `92,233,720,368,547,748,606,627,963,145,224,217,000`, above `2^126`. Their difference is the printed nearest loss numerator `276,701,161,105,661,657,163,725,377,858,577,971`. Twice the remainder exceeds `2^127−1`. Subtracting two gives numerator `−92,510,421,529,653,410,263,791,688,523,082,794,971`, which fits. Adding two gives `276,424,459,944,537,584,162,720,164,057,814,073,029`, which exceeds the limit. |
| **Chi 13, "The fallback"** | The first scale gives `18,419,073,957,598,987,234,657 / 9,223,372,036,854,775,783`. The next scale would give reduced numerator `184,190,739,575,989,817,089,348,127,203,038,296,029`, above `2^127−1`. The middle rounding to 1,997 loses `+3,994 / 9,223,372,036,854,775,783`. Retrying gives `19,969,999,999,999,994,009 / 9,999,999,999,999,999,000`. The top rounds to 2 with the printed loss `+30,000,000,000,003,991 / 9,999,999,999,999,999,000`. |
| **Dbl 4** | The bit patterns for `1.5`, `0.5`, `2.5`, `−0.5` and negative zero give the stated results. Binary64 `0.1` point gives 5,080 units with `−635/2,251,799,813,685,248`, or 5,080,000 child steps with `−79,375/281,474,976,710,656`. I checked the exact fraction at `2^-126`, the marks and directions at `±2^-127` and `2^-1074`, both length refusals, both infinities and NaN times zero. The given 180-degree bits wrap to `−180,000,000,000` nanodegrees. The given bits nearest `10^308` degrees wrap to `−64,000,000,000`, with zero loss. |

### Decisions as they stand

- **18 — Agree.** Use a reduced fraction per coordinate and grid. State explicitly that each ordered addition and scale has its own fit test.
- **19a — Agree.** Fall back at each failed crossing and resume exact work. Correct the bound for multiple failures.
- **19b — Agree.** `working_limit` distinguishes an intermediate rounding from the requested top rounding, even when their rounded values happen to agree.
- **19c — Disagree.** Preserve the requested side by accounting for the sign of the remaining transform. Reserve refusal for a separately stated promise of exact floor or ceiling that cannot be certified.
- **20 — Agree.** The four marks report both side and size, and cover every finite input requiring a mark.
