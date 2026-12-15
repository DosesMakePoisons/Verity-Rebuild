# Numbers: the exact decimal cases, the case writer's notes

**Part A, written 2026-12-14 by the case writer (Opus 5.5), to the hand-off
`docs/handoffs/NUMBERS_DECIMAL_CASES.md`.** Part B is not yet sent and is not in this file.

## What I read, and what I did not

Before starting, I had seen none of the files the hand-off forbids, neither build, and not the
candidate. In this run I read:

- the hand-off;
- `.claude/agents/case-writer.md`;
- `docs/CODE_STANDARD.md`;
- guide section 4 (N1 to N8) and section 20 (X1 to X15);
- roster section 6;
- brief section 3.1 (Gen 1 to Gen 7 and both tables) and 3.5 (Dec 1 to Dec 7);
- plan section 2 (the `Refusal` and `Decimal` signatures) and section 3.7;
- task list section 4.5 (K-Dec1 to K-Dec7);
- these case files: `cases.rs`, `decimal_cases.rs`, `support.rs`, `seeded.rs` and `exact.rs`,
  the head of `double_scan.rs` and `interface_scan.rs`, and three lines of
  `repeat_cases.rs` and `decimal_rounding_cases.rs` found by a search.

I did not open:

- any file under `crates/numbers/src/`;
- `build_cases.rs` or `build_failure_cases.rs`;
- plan section 7 or the twin notes;
- `docs/reviews/`, `NUMBERS_FAULTS.md`, `NUMBERS_TWIN_COMPARISON.md` or `NUMBERS_REVIEW.md`.

My searches of the case folder left out the two builders' files. The shared notes folder was
empty.

## A1. The rule, written out

A case writes a decimal as `(d, p)`: whole digits `d` and a count of places `p`. Its amount
is d / 10^p. A valid decimal has |d| <= 10^18 - 1 and 0 <= p <= 18 (Dec 1: "The digits are a
whole number from -999,999,999,999,999,999 to 999,999,999,999,999,999. The places are 0 to
18."). Write `N` for 10^18 - 1, which is 18 nines. Below, `a = (da, pa)` and
`b = (db, pb)` are both valid.

**Refused, for every operation below.** A result `(d, p)` is `decimal_range` exactly when
|d| > N or p > 18. Three sentences give this:

- the first table: "`decimal_range` | A decimal above 18 digits, or places outside 0 to 18 |
  Dec 1; Dec 3 to 6";
- N8: "A result that will not fit is a refusal";
- Gen 7: "a range refusal ... means the result asked for is outside what its type allows".

"Above 18 digits" is read on the digits as held at the result's own count of places. Dec 1
defines the digits as the whole number held, and Dec 2 keeps places on purpose ("1.20 is not
1.2"), so trailing zeros are digits like any other. Nothing else refuses. Gen 7: "No other
operation is refused because a working value is large."

**`plus`.** Let P = max(pa, pb). Then:

- the digits are da x 10^(P - pa) + db x 10^(P - pb), at P places;
- it is refused as above, and never because of P, since P <= 18 always.

Sentences: Dec 3, "Add and subtract are exact and carry the larger count: 1.20 plus 1.2 is
2.40"; N8, "Adding and subtracting are exact and carry the larger count of places". The
result is not reduced: 2.40 stays (240, 2). That one side's digits, put at P places, pass N is
no refusal (Gen 7, above). Only the sum's digits are tested.

**`minus`.** As `plus`, with -db in place of db (Dec 3, the same sentences, and "1.20 minus 1.2
is 0.00"). The order is a minus b. There is no minus zero (Dec 2): digits of 0 have no sign.

**`multiply`, the exact kind.** Then:

- the digits are da x db, at pa + pb places;
- it is refused when pa + pb > 18 or |da x db| > N, even where da x db is 0.

Sentences: Dec 4, "*Exact multiply* carries the sum of the counts: 1.20 times 1.2 is 1.440.
More than 18 places or 18 digits is a refusal, even for zero: 0 with 18 places times 0.0";
N8, "Multiplying is exact and carries the sum of the two counts". A product of exactly 18
digits is taken. "More than ... 18 digits" is the refusal, so |d| = N fits.

**The points the brief does not settle in so many words.** I write each down and say how I
read it. None is chosen in secret.

1. **A sum that fits at fewer places but not at the larger count**, such as 18 nines plus 0.0.
   Dec 4 says "even for zero" for the product. Dec 3 says nothing like it for the sum. The
   brief's own Dec 3 refusal, 0.1 plus 18 nines, is too large at either count, so it does not
   decide the point. I read "carry the larger count", with Dec 1's digit limit, as a refusal.
   Handing back (N, 0) would carry the smaller count. Dec 2 makes (N, 0) and (10N, 1) different
   values, so that answer is not the result asked for. **This is the clause I hold most likely
   to be read two ways; the lead may want the owner's word on it.**
2. **A product whose places pass 18, though its amount could be held at 18 or fewer**, such as
   0.000000000000000005 times 0.2, which is exactly 10^-18. Dec 4, "More than 18 places ... is
   a refusal", is general; "even for zero" shows that the amount is not consulted. So it is
   refused.
3. **A product whose digits pass 18 only through trailing zeros**, such as 1.0 times 18 nines.
   It is read as in point 2: (10N, 1) has 19 digits, so it is refused.
4. **A working value past 18 digits on the way to a result that fits**, such as 10^17 put at
   1 place on the way to 10^17 minus 0.1. Gen 7 settles it, so this is no open point. I list it
   because a build could reasonably check each side as it is scaled.
5. **A count of places below 0.** It cannot be written. Plan section 3.7 makes every count a
   `u8`, and `Decimal::new` refuses above 18, so `plus`, `minus` and `multiply` only ever meet
   valid places.

## A2. The five examples, worked

1. **(2, 0) plus (0, 1).**
   - P = max(0, 1) = 1.
   - 2 x 10^1 + 0 x 10^0 = 20, at 1 place.
   - |20| <= N.
   - **(20, 1)**, that is 2.0.
2. **(999999999999999999, 0) plus (0, 0).**
   - P = 0.
   - N + 0 = N.
   - |N| <= N.
   - **(999999999999999999, 0)**.
3. **(999999999999999999, 0) plus (0, 1).**
   - P = 1.
   - N x 10 + 0 = 9,999,999,999,999,999,990.
   - That has 19 digits and exceeds N.
   - **`decimal_range`** (A1, point 1).
4. **(0, 17) multiply (2, 1).**
   - Places 17 + 1 = 18, which is <= 18.
   - Digits 0 x 2 = 0.
   - **(0, 18)**. The places are at the limit, not past it, so "even for zero" does not refuse
     it.
5. **(999999999, 0) multiply (1000000001, 0).**
   - Places 0 + 0 = 0.
   - Digits (10^9 - 1)(10^9 + 1) = 10^18 - 1 = N.
   - Long-hand: 999,999,999 x 10^9 + 999,999,999 = 999,999,999,000,000,000 + 999,999,999 =
     999,999,999,999,999,999.
   - |N| <= N.
   - **(999999999999999999, 0)**.

**What Dec 3 and Dec 4 need beyond K-Dec3 and K-Dec4.** Every one below is now a named case in
`decimal_cases.rs`, worked by hand, with its expected result written out.

| Case | Expected | Why the listed cases miss it |
|---|---|---|
| The five examples above | as worked | 1: the larger count taken from a zero side. 2 and 3: the limit met exactly, and point 1. 4: the places limit with zero, just inside. 5: a product of exactly 18 nines with neither side 0, 1 or -1. |
| 1.5 minus 2 is -0.5; 2 minus 1.5 is 0.5 | (-5, 1); (5, 1) | Each listed `minus` result is 0 or a refusal, so a build that subtracts in the wrong order passes them all: 1.2 - 1.20 = 0 either way, and -1 - N is refused as N - (-1) is. |
| 0.00000000000000001 plus 0.000000000000000005 | (15, 18) | Scaling at 18 places, on the side with fewer. |
| (N - 1) plus 1 | (N, 0) | The sum's limit met exactly, from inside. |
| 10^17 plus -0.1 | (N, 1) | Gen 7: the scaled side, 10^18 at 1 place, passes 18 digits; the sum does not. |
| 1 minus 0.999999999999999999 | (1, 18) | Gen 7 again, at a scale of 10^18. |
| 10 minus 0.999999999999999999 | `decimal_range` | The working passes 64 bits (10^19); the true result has 19 digits. |
| N plus N at 18 places | `decimal_range` | The widest sum working, near 10^36. |
| -999999999 times 1000000001 | (-N, 0) | Example 5 with a sign. |
| 10^9 squared | `decimal_range` | 10^18, one past N: the other side of example 5. |
| 2^32 squared | `decimal_range` | 2^64 wraps to 0 in 64 bits; Gen 3 forbids wrapping. |
| N squared | `decimal_range` | The widest product working, near 10^36. |
| 0.000000000000000005 times 0.2 | `decimal_range` | A point 2. |
| 1.0 times N | `decimal_range` | A point 3. |
| N with 18 places times 1 | (N, 18) | Both limits met at once, inside. |
| -0.3 times -0.04 | (12, 3) | Two negatives, different places. |

## A3. Whether to scan, and how

**Decision: scan.** I scan as well as naming cases; I do not scan in place of them. The named
cases hold the clauses of A1 that a reader could take two ways, each written out. Between those
points, the limits move with every count of places. Two examples show it:

- a sum passes 18 digits at a different size for each of the 19 differences of places;
- a product passes 18 digits along every split of 18 digits between two factors.

No hand-written list of a reasonable size meets every one of those edges. A walk can, and
the scan is cheap: the three scans took about 1.1 s together in the debug build (see Checks).

**X7.** X7 is proposed, not ruled: "A saved expected result is looked at by a person before it
is trusted." I read it as being about a saved result, a number stored once and compared
against for ever after, and a scan saves none. What a person must look at instead is the rule
that computes each expected result. Here that is three short functions in `decimal_scan.rs`
(`rule_sum`, `rule_difference`, `rule_product`, with `kept`), and A1 sets the same rule out in
prose with the brief's sentences beside it. On that reading X7 allows the scan, provided a
person checks those functions against A1 and the brief. Part B and the W3 review are where
that happens; I have not had it checked by anyone. I think an owner's ruling is needed only if
a planted fault in the X6 list is caught by the scan and by no named case. Then an expected
result that nobody wrote out would be carrying a proof, and X7 in its present wording does not
say whether that is allowed.

**What a scan cannot prove.** The scan's rule is my reading of A1. Any misreading it shares
with the build passes. These named cases must therefore stay independent of the scan's rule,
written out by hand and never computed:

- each of the brief's own examples (K-Dec3, K-Dec4);
- the larger count kept through a zero side (example 1) and refused at the limit (example 3,
  point 1);
- "even for zero" at 19 places, and its inside edge (example 4);
- the 19-place and 19-digit products that could be reduced (points 2 and 3);
- the Gen 7 sums whose working passes 18 digits;
- the product of exactly 18 nines (example 5) and its neighbour 10^9 squared.

Beyond its rule, the scan cannot reach:

- **Any pair it does not walk.** Each side has about 3.8 x 10^19 x 19 valid values. The scan
  walks 2,071 ends and 20,000 drawn pairs per operation. It proves nothing for every decimal,
  and it does not claim to.
- **Faults set off by a value that is neither an end nor likely to be drawn.** Two examples:
  - a 64-bit product that wraps to a small number. 2^32 squared wraps to 0, and 2^32 is no
    end. The named case covers it.
  - a product of exactly 18 nines from factors other than 10^9 - 1 and 10^9 + 1, such as
    333,667 x 2,997,000,002,997. N = 3^4 x 7 x 11 x 13 x 19 x 37 x 52,579 x 333,667.
- **How the build works.** The scan sees results only, never the width of a working value, so
  it shows a 128-bit fault only where the fault changes a result.
- **Places outside 0 to 18, or digits outside the range.** `Decimal::new` refuses them, and
  K-Dec1 covers those.

**The ends.**

- **Digits:** 0, and each of 10^k - 1, 10^k and 10^k + 1 for k from 0 to 18 that lies from 1
  to N, each with its negative. That is 109 digits, among them 1, 2, 9, 10, 11, ..., 10^17 + 1
  and N.
- **Places:** every count from 0 to 18, so there are 109 x 19 = 2,071 ends.
- **Pairs:** every ordered pair of ends, 4,289,041 per operation.

The reasons for these ends:

- *Dec 3.* A side with da digits, scaled by 10^s, passes N exactly where da crosses
  10^(18 - s). The ends hold 10^(18-s) - 1, 10^(18-s) and 10^(18-s) + 1 for every s, at every
  pair of places, so every scale meets digits on both sides of its edge. They also hold
  10^17 against -1 and 1 against N, both Gen 7 cases.
- *Dec 4.* Products (10^i - 1)(10^j + 1) = 10^18 + 10^i - 10^j - 1 for i + j = 18 reach N
  exactly at i = j = 9. The ends also hold 10^i x 10^j = 10^18, one past N, and the
  places-sum edges 18 and 19 for every split.

This choice reaches a product of exactly 18 nines only as (10^9 - 1)(10^9 + 1) and with ±1 x N.
It cannot reach the other factor pairs listed above, or any end of a non-power form. The
sample is there for the middle:

- **The sample:** for each side, a count of digits from 0 to 18 drawn first, then digits up
  to that many, then places from 0 to 18, so small values are drawn as often as large ones.
  The seeds are fixed (X12): 0x0044_6563_0003 for plus, 0x0044_6563_0103 for minus and
  0x0044_6563_0004 for multiply. A 20,000-pair sample is a spot check and claims nothing about
  the pairs it misses.

**Bounds** (written beside each step in `decimal_scan.rs`):

- A power of ten, 0 to 18: at most 10^18, below 2^60.
- A side put at a larger count: at most (10^18 - 1) x 10^18, below 10^36, 120 bits.
- The sum of two such: below 2 x 10^36, 121 bits, matching the brief's second table.
- The product of two digits: below 10^36, 120 bits.
- The sum of two counts of places: at most 36, inside a `u8`.

All of these sit inside `i128`, and every step is checked. A failed check gives `None`, which
the scan reports as a differing pair ("the rule gives None"), never as a pass.

**Its report.** One pass over each walk:

- it counts every pair that differs and names the first 4 (`SHOWN`);
- it counts how many pairs the rule took and refused, and fails the walk if either count is
  0, so that a walk that could not fail in one direction is caught. There is no second pass.

**That the scan can fail.** I broke the scan's own rule, not the build, for one run and then put
the file back byte for byte. The breaks were: the sum carrying the smaller count, and the
product refusing exactly N. All three scans failed and named the pairs:

```
FAIL [   0.335s] (1/3) verity-numbers::cases decimal_scan::decimal_multiply_scan
1 failing cases: N8 Dec 4 exact multiply X8 over every pair of ends: 3040 pairs differ from the rule, the first shown: got ["(-999999999999999999, 0) and (-1, 0): got Ok((999999999999999999, 0)), the rule gives Some(Err((DecimalRange, \"decimal_range\")))", ...
FAIL [   0.590s] (2/3) verity-numbers::cases decimal_scan::decimal_plus_scan
2 failing cases: N8 Dec 3 plus X8 over every pair of ends: 4063378 pairs differ from the rule, ...
FAIL [   0.624s] (3/3) verity-numbers::cases decimal_scan::decimal_minus_scan
2 failing cases: N8 Dec 3 minus X8 over every pair of ends: 4063378 pairs differ from the rule, ...
```

After the file was put back, the three scans passed again (`3 tests run: 3 passed`).

## A4. What was written

- **`crates/numbers/tests/cases/decimal_cases.rs`.** It has 21 new rows at the end of
  `decimal_exact_cases`: every case in the A2 table. Every existing case is unchanged. 377
  lines.
- **`crates/numbers/tests/cases/decimal_scan.rs`.** New, 233 lines. It holds the three scans
  `decimal_plus_scan`, `decimal_minus_scan` and `decimal_multiply_scan`, each case named
  "N8 Dec 3" or "N8 Dec 4" with X8 or X12.
- **`crates/numbers/tests/cases.rs`.** It has `mod decimal_scan` added, and nothing else.
- **`maps/FILES.md`.** `cargo xtask maps` rewrote it; I did not edit it by hand.

**Left for Part B, as the hand-off says.** The header of `cases.rs` still says "Every expected
number is written out in its case". That is no longer true of `decimal_scan.rs`, whose expected
results are computed. The hand-off gives the headers to Part B, so I have not changed it.

**Cases that failed against the build:** none. Every new named case and all three scans
passed. That a case passed shows only that the build agrees with my reading on the pairs
tried.

## Checks

Every check was run in this worktree after the last change to a test file. The maps and Quick
runs below were repeated after this notes file was written.

`cargo fmt --check`: nothing printed, exit 0.

`cargo clippy -p verity-numbers --all-targets -- -D warnings`:

```
    Checking verity-numbers v0.0.0 (C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\numbers-decimal-cases\crates\numbers)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.85s
```

Exit 0. An earlier run failed on `excessive_nesting` and `arithmetic_side_effects` in
`end_digits`, and I rewrote that function as an iterator chain.

`cargo nextest run -p verity-numbers`:

```
    Starting 68 tests across 2 binaries
     Summary [   1.148s] 68 tests run: 68 passed, 0 skipped
```

Exit 0. Filtered to `decimal`:

```
PASS [   0.019s] (1/8) verity-numbers::cases decimal_rounding_cases::typed_decimal_cases
PASS [   0.022s] (2/8) verity-numbers::cases decimal_cases::decimal_making_cases
PASS [   0.026s] (3/8) verity-numbers::cases decimal_rounding_cases::decimal_rounding_cases
PASS [   0.029s] (4/8) verity-numbers::cases decimal_cases::decimal_exact_cases
PASS [   0.033s] (5/8) verity-numbers::cases decimal_cases::decimal_compare_cases
PASS [   0.332s] (6/8) verity-numbers::cases decimal_scan::decimal_multiply_scan
PASS [   1.046s] (7/8) verity-numbers::cases decimal_scan::decimal_plus_scan
PASS [   1.134s] (8/8) verity-numbers::cases decimal_scan::decimal_minus_scan
Summary [   1.134s] 8 tests run: 8 passed, 60 skipped
```

`cargo xtask maps`:

```
wrote maps/ARCHITECTURE.md
wrote maps/FILES.md
wrote maps/ITEMS.md
```

Exit 0. It changed only `maps/FILES.md`, adding:

- the new line counts of `decimal_cases.rs` (377) and `cases.rs` (97);
- `decimal_scan.rs` (233);
- `docs/handoffs/NUMBERS_DECIMAL_CASES.md`;
- this notes file.

`cargo xtask gate quick`, run after this file was written:

```
layout: passed (0 s)
lints: passed (0 s)
spelling: passed (0 s)
quick gate: passed in 0 s
```

Exit code 0. An earlier run, before this file existed, printed the same with lints at 2 s and
the total at 3 s, and also exited 0. I also put this run's printed output in two scratch files
in the folder above the worktree by mistake, then deleted them. Nothing else was written outside
the worktree.

**Line endings.** Each of the three Rust files and this notes file has zero carriage-return
bytes, counted with `tr -cd '\r' < file | wc -c`.

## What I did not check

- **The Full and Deep gates, and the workspace test run.** I did not run them, so I cannot say
  how the 1.1 s of scanning sits in Full's 60 s budget.
- **Whether the new cases catch the lead's 134 planted faults or the reviewer's fault.** I have
  not seen them, and planting is not my role.
- **The scan's rule, checked by a second person against A1 and the brief.** Not done (A3, X7).
- **That the sample is spread as described.** I did not measure what it draws.
- **A release build of the tests.** Only the debug build was run.
- **The headers.** These are left for Part B, as said above.

I propose; the gate decides. I do not call these cases done, correct or sufficient.

---

# Part B: the comparison with the lead's candidate

**Written 2026-12-14, after the lead sent Part B.** The sections above are the sealed Part A
record and are left as they were.

The candidate was read from `docs/handoffs/numbers-decimal-candidate/`:

- `cases.rs.txt`, 97 lines;
- `decimal_cases.rs.txt`, 292 lines, read as its difference from `main`;
- `decimal_scan.rs.txt`, 132 lines.

The reviewer's fifth example is the pair I worked as example 5. I did not edit the candidate's
files and copied none of them over mine. I still opened nothing under `crates/numbers/src/` and
none of the other forbidden files.

Two rulings by the owner, given today and passed on by the lead, bind this part:

- Example 3 is `decimal_range`, and no case may normalise a value or treat zero as an
  exception to Dec 3 or Dec 4.
- X7 allows a computed expected result, provided the reference rule and representative named
  examples are reviewed.

The first settles the clause I flagged in A1, point 1, the way I read it. The second settles
A3's X7 question.

## B1. Where the candidate's rule differs from mine

**In what it gives, nowhere.** Both rules make the same three statements:

- `plus` puts both sides at the larger count and adds;
- `minus` is the sum with the second side's sign changed;
- the exact `multiply` multiplies the digits at the sum of the counts.

Both refuse as `decimal_range` exactly when the result's digits pass 18 nines or its places pass
18. Neither reduces a result or treats zero apart. So both agree with A1, points 1 to 3, and with
the owner's first ruling.

**In how the working is guarded.**

- **The candidate** works with saturating steps: `saturating_pow`, `saturating_mul`,
  `saturating_add` and `saturating_neg`. A saturated value is far past 18 nines, so its `held`
  would turn it into an expected `decimal_range`. The scan's own working would then pass a
  limit unnoticed, and the case would expect a refusal.
- **Mine** uses checked steps. A failed step gives `None`, which is reported as a differing
  pair ("the rule gives None").

The bounds written in both files show that no step can saturate or fail for valid inputs, so
the two give the same expectations. The difference is what each would do if a bound were
wrong. Brief Gen 3 says a result that will not fit is never handed back as a nearby value.
That binds the part, not the tests, but mine follows it in the test as well. The brief does not
decide between the two, since it speaks of the part. I keep mine.

The candidate's `drawn` also falls back to 0 with `unwrap_or(0)` where a conversion fails. Mine
reports a failed draw as a failing case. The same holds there: neither can fail within its
bounds.

## B2. Where the candidate's examples differ from mine

**In their answers, nowhere.** The candidate's four examples and the reviewer's fifth give
exactly the answers I worked in A2:

| | Pair | Candidate | Mine |
|---|---|---|---|
| 1 | (2, 0) plus (0, 1) | (20, 1) | (20, 1) |
| 2 | (18 nines, 0) plus (0, 0) | (18 nines, 0) | (18 nines, 0) |
| 3 | (18 nines, 0) plus (0, 1) | `decimal_range` | `decimal_range` |
| 4 | (0, 17) multiply (2, 1) | (0, 18) | (0, 18) |
| 5 | (999999999, 0) multiply (1000000001, 0), the reviewer's | (18 nines, 0) | (18 nines, 0) |

Only the names differ. For example, the candidate's "18 nines plus 0 keeps all 18 digits"
against my "18 nines plus 0 is 18 nines".

**What the candidate's cases lack.** The candidate adds those four rows and no others. It has
none of the other 16 rows in the A2 table:

- the ordered subtractions, which catch a reversed `minus` that every listed `minus` case lets
  through;
- the Gen 7 sums whose working passes 18 or 64 bits;
- 10^9 squared and the signed 18 nines;
- 2^32 squared;
- the 19-place and 19-digit products that could be reduced;
- the two widest workings;
- (18 nines, 18) times 1;
- the two negatives.

**What mine lack.** Nothing that the candidate's cases hold: its four rows are among my 21.

The candidate also makes `joined` `pub(crate)` so its scan can call it. My scan reads results
through `plain` and `shown`, so I leave `joined` private.

## B3. How the scans differ

| | Candidate | Mine |
|---|---|---|
| Digits walked | 0, 1, -1, 18 nines, minus 18 nines: 5 | 0, and 10^k - 1, 10^k, 10^k + 1 for k = 0 to 18 within range, with negatives: 109 |
| Places walked | 0 to 18 on both sides | 0 to 18 on both sides |
| Ends | 95 | 2,071 |
| Pairs of ends, per operation | 9,025 | 4,289,041 |
| Sample | 2,000 pairs from one seed, shared by all three operations | 20,000 pairs per operation, each from its own seed |
| How a draw is made | a count of digits 0 to 18, digits up to it, places 0 to 18 | the same |
| Tests | one, `decimal_exact_scan`, the three operations in turn | three, one per operation, so nextest runs them side by side |
| Working | saturating (B1) | checked; a failed step is a failing case (B1) |
| Bounds written | below 10^36 and 2 x 10^36 for sum and product | the same, plus 10^18 for the power, and 36 for the places |
| Ends made | through `joined`, so a refused end would show as a differing pair | made once beforehand; a refused end is its own failing case |
| Reaching both kinds | refusals counted in a second pass over all pairs, ends and sample together | counted in the same pass, for the ends and for the sample separately |
| Differing pairs | all collected, the first 2 shown | all counted, the first 4 shown |

**Whose ends cover whose.** My digits include all five of the candidate's: 1 is 10^0, and 18
nines is 10^18 - 1. Both walk every count of places. So every pair of ends the candidate walks
is also among mine, for each of the three operations. Its sample is not inside mine, since the
seeds differ, but mine is ten times larger for each operation.

What the candidate's ends cannot reach and mine can:

- every scale edge of Dec 3 below 18 nines, such as 10^17 plus -0.1;
- a 64-bit working on the way to a result that fits;
- the product (10^9 - 1)(10^9 + 1) and its neighbours 10^18 and 10^18 - 2. This is the gap the
  reviewer's fifth example was written to close;
- every split of the places-sum edge at 18 and 19 with digits other than 0, ±1 and ±18 nines.

What neither reaches: the products of exactly 18 nines from other factor pairs, and 64-bit
wrapping at values that are no end (Part A, A3). Named cases cover two of those, 2^32 squared
and example 5.

What mine costs: about 1.1 s across its three tests in the debug build. I did not run the
candidate's scan, so I cannot compare times.

## B4. What I keep, change or take

- **Kept: my rule, my ends, my sample and my 21 named rows, unchanged.** The comparison bears
  this out on three counts:
  - the rules agree;
  - my ends are a strict superset of the candidate's at every count of places;
  - my named rows include all of the candidate's.
- **Taken from the candidate: no line.** I considered two things and left both:
  - naming the number of pairs walked in the failing case's name. My check that each walk
    reaches both a decimal and a refusal already shows the walk was not empty.
  - a single test over the three operations. Three tests run side by side and name the
    operation that failed in the test's own name.
- **Changed: the two headers,** as below. No case and no rule changed in Part B.

## B5. The headers

**`crates/numbers/tests/cases.rs`.** Its opening comment was written before this work and said
two things that were no longer true of every file it takes in. It now says:

- what every file of the program does: the public interface only, the named cases (X4), and
  fixed seeds;
- who wrote what, having seen what:
  - The named cases are the case writer's, from the brief, with neither build seen, and every
    number is written out and worked again (X7).
  - The rows of `decimal_cases.rs` after "0.000000001 squared" were added today by a second
    case writer, from the brief alone, before seeing either build or the candidate. They are
    written out too. That writer then read the candidate and took no line from it.
  - `decimal_scan.rs` is the one file whose expected results are computed, not written out,
    under the owner's X7 ruling of today.
  - `build_cases.rs` and `build_failure_cases.rs` are the builders' own checks, not the case
    writer's. The old header's "written ... by the case writer, who has not seen either build"
    took them in without saying so. I know they are the builders' checks only from the
    hand-off; I have not opened them.

It claims nothing about the older named cases beyond what the old header claimed. I have no
other record of their history.

**`crates/numbers/tests/cases/decimal_scan.rs`.** Its opening comment now says:

- that the case writer wrote it before seeing either build or the candidate;
- that its expected results are computed when the test runs, allowed by the owner's X7 ruling
  of 2026-12-14 subject to review;
- what a reviewer must read:
  - the rule functions `kept`, `at_places`, `rule_sum`, `rule_difference` and
    `rule_product`, against A1 and the brief;
  - the named examples in `decimal_cases.rs`, which use no line of the rule.

**What a reviewer must read, in plain terms.**

1. **The rule:** five functions, about 30 lines, in `decimal_scan.rs`. Read them against A1
   and the brief's Dec 3, Dec 4 and first table.
2. **The named examples independent of that rule:** every row of `decimal_exact_cases` in
   `decimal_cases.rs`. Each has its answer written out by hand. The rows that carry the
   clauses a shared misreading could hide, as A3 lists them, are:
   - the brief's own examples;
   - examples 1 to 5;
   - the ordered subtractions;
   - the Gen 7 sums;
   - 10^9 squared;
   - 2^32 squared;
   - the 19-place and 19-digit products.

## B6. The scan's report

The hand-off asks for one pass that both gathers the differing pairs and counts refusals. My
scan already does both in one pass: `Tally::check` counts what the rule took, what it refused
and what differed as it goes, and keeps only the first 4 differing pairs. There is no second
working of the rule, so nothing was changed. The candidate's version collects every differing
pair, then walks the rule again to count refusals; mine does neither.

## B7. Checks for Part B

Every check below was run in this worktree after the last change to a test file.

`cargo fmt --check`: nothing printed, exit 0.

`cargo clippy -p verity-numbers --all-targets -- -D warnings`:

```
    Checking verity-numbers v0.0.0 (C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\numbers-decimal-cases\crates\numbers)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.60s
```

Exit 0.

`cargo nextest run -p verity-numbers`, filtered to the start, the decimal tests and the
summary:

```
    Starting 68 tests across 2 binaries
        PASS [   0.017s] ( 2/68) verity-numbers::cases decimal_cases::decimal_exact_cases
        PASS [   0.030s] ( 5/68) verity-numbers::cases decimal_cases::decimal_making_cases
        PASS [   0.040s] ( 8/68) verity-numbers::cases decimal_rounding_cases::decimal_rounding_cases
        PASS [   0.053s] (11/68) verity-numbers::cases decimal_cases::decimal_compare_cases
        PASS [   0.084s] (17/68) verity-numbers::cases decimal_rounding_cases::typed_decimal_cases
        PASS [   0.408s] (65/68) verity-numbers::cases decimal_scan::decimal_multiply_scan
        PASS [   1.110s] (67/68) verity-numbers::cases decimal_scan::decimal_plus_scan
        PASS [   1.142s] (68/68) verity-numbers::cases decimal_scan::decimal_minus_scan
     Summary [   1.143s] 68 tests run: 68 passed, 0 skipped
```

Exit 0.

`cargo xtask maps`, run after this section was written:

```
wrote maps/ARCHITECTURE.md
wrote maps/FILES.md
wrote maps/ITEMS.md
```

Exit 0.

`cargo xtask gate quick`, run after this section was written:

```
layout: passed (0 s)
lints: passed (0 s)
spelling: passed (0 s)
quick gate: passed in 0 s
```

Exit code 0. Writing these quotes in changed this file's line count, so I ran maps and Quick
once more afterwards. That run's result is in my reply, not here.

The Part B files and this notes file have zero carriage-return bytes, counted with
`tr -cd '\r' < file | wc -c`. Nothing was written outside the worktree in Part B.

## B8. What Part B did not check

- **The Full and Deep gates, and a workspace test run.** Not run.
- **Whether my cases catch the lead's 134 planted faults or the reviewer's fault.** Still not
  seen, and planting is not my role.
- **The candidate's scan, run.** It was never compiled: the files are text on purpose. Every
  claim about it here comes from reading it.
- **The older named cases' history.** I cannot vouch for it beyond what the old header said.
- **A second person reading my rule.** That is the review the owner's ruling now calls for.

I propose; the gate decides. I do not call these cases done, correct or sufficient.

---

# Part C: written cases for the families only the scan caught

**Written 2026-12-14, on the lead's third order**, sent on the owner's word: "Yes, send it
back". Parts A and B above are left as they were.

The lead reports replaying 134 planted faults and six sound controls against my Part B files.
All 134 were caught and all six controls passed, but 71 faults were caught by the scan alone.
The order describes eight families of wrong build behind those 71. I have not seen the faults,
the replay or the build; I worked only from the family descriptions and the brief.

## C1. Where the rows went, and why

`decimal_cases.rs` was 377 lines. Adding 63 rows of 5 lines each would take it far past the
standard's 400 lines a file (section 7). So the rows are in a new file,
`crates/numbers/tests/cases/decimal_sum_cases.rs`, 362 lines, taken in by `cases.rs`. Its
subject is the exact sum and difference, Dec 3. It holds two tests, each a long flat table
under the same `too_many_lines` allowance and written reason as `decimal_exact_cases`
(standard section 5):

- `decimal_zero_and_limit_cases`, families 1 to 5, 34 rows;
- `decimal_line_up_cases`, families 6 to 8, 29 rows.

I made `joined` in `decimal_cases.rs` `pub(crate)` so the new file can use it. That is the only
change to `decimal_cases.rs`, and every existing case stands.

Every row names "N8 Dec 3", and the 64-bit rows add Gen 3 (X4). Every expected result is
written out by hand. No row calls or copies `kept`, `at_places`, `rule_sum`, `rule_difference`
or `rule_product`. I worked every answer with exact whole-number arithmetic of my own: by hand
for the rows below, and checked for all 63 with arbitrary-size integers in Python, run inline
with no file written. That check worked each line-up from the brief directly: each side's
digits times ten to the gap, then added. It shares no code with the scan.

**The owner's rulings.** Example 3's reading stands. No row reduces a value or treats zero
apart: each zero row is the ordinary rule of Dec 3 applied to a value that happens to be zero.
The larger count is carried, and the digits are tested at that count.

## C2. The rows, by family, with working

Each row is written as first, operation, second, then the result.

### Family 1. A zero in `plus`, handed back as the other side unchanged (10 rows)

| First | | Second | Result | Zero's places against the other's |
|---|---|---|---|---|
| (0, 3) | plus | (25, 1) | (2500, 3) | zero first, more; other positive |
| (-25, 1) | plus | (0, 3) | (-2500, 3) | zero second, more; other negative |
| (0, 1) | plus | (-1234, 3) | (-1234, 3) | zero first, fewer; other negative |
| (1234, 3) | plus | (0, 1) | (1234, 3) | zero second, fewer; other positive |
| (0, 2) | plus | (-77, 2) | (-77, 2) | zero first, same |
| (77, 2) | plus | (0, 2) | (77, 2) | zero second, same |
| (0, 1) | plus | (18 nines, 0) | `decimal_range` | zero first, more; does not fit |
| (-18 nines, 0) | plus | (0, 3) | `decimal_range` | zero second, more; does not fit |
| (1, 0) | plus | (0, 18) | `decimal_range` | zero second, more; does not fit |
| (0, 18) | plus | (-1, 0) | `decimal_range` | zero first, more; does not fit |

Working, (0, 3) plus (25, 1):

- P = max(3, 1) = 3.
- 0 x 10^0 + 25 x 10^2 = 2,500, at 3 places, which is within 18 nines.
- The result is (2500, 3), that is 2.500.

The wrong build hands back (25, 1). That is 2.5, a different value (Dec 2).

Working, (1, 0) plus (0, 18):

- P = 18.
- 1 x 10^18 + 0 = 10^18, which has 19 digits.
- `decimal_range`, where the wrong build hands back (1, 0).

Where the zero has fewer or the same places, the true result is the other side unchanged. So
those four rows cannot tell this family's wrong build from a sound one. They are there because
the order asks for that coverage, and to show the ordinary rule giving that answer. The six rows
with the zero at more places are the ones that catch the family. The existing rows "2 plus 0.0"
and "18 nines plus 0.0" (Part A) are two more.

### Family 2. A zero in `minus`, both orders (10 rows)

| First | | Second | Result |
|---|---|---|---|
| (25, 1) | minus | (0, 3) | (2500, 3) |
| (0, 3) | minus | (25, 1) | (-2500, 3) |
| (-25, 1) | minus | (0, 3) | (-2500, 3) |
| (0, 3) | minus | (-25, 1) | (2500, 3) |
| (1234, 3) | minus | (0, 1) | (1234, 3) |
| (0, 1) | minus | (1234, 3) | (-1234, 3) |
| (0, 2) | minus | (77, 2) | (-77, 2) |
| (18 nines, 0) | minus | (0, 1) | `decimal_range` |
| (0, 1) | minus | (18 nines, 0) | `decimal_range` |
| (0, 18) | minus | (1, 0) | `decimal_range` |

Working, (0, 3) minus (25, 1):

- P = 3.
- 0 - 25 x 10^2 = -2,500, at 3 places.
- The result is (-2500, 3).

The two wrong builds give different answers:

- one hands back the other side unchanged, (25, 1);
- the other negates it at the wrong count of places, (-25, 1).

Both differ from (-2500, 3) in places, and the first in sign too.

Working, (0, 1) minus (18 nines, 0):

- P = 1.
- 0 - (10^18 - 1) x 10 = -9,999,999,999,999,999,990, which has 19 digits.
- `decimal_range`, where the wrong build hands back (-18 nines, 0).

### Family 3. Zero with zero at different places (4 rows)

| First | | Second | Result |
|---|---|---|---|
| (0, 1) | plus | (0, 3) | (0, 3) |
| (0, 3) | plus | (0, 1) | (0, 3) |
| (0, 0) | minus | (0, 18) | (0, 18) |
| (0, 18) | minus | (0, 0) | (0, 18) |

Working, (0, 0) minus (0, 18):

- P = 18.
- 0 x 10^18 - 0 = 0, at 18 places.
- The result is (0, 18).

The wrong build hands back the first, (0, 0). That is the same amount but a different value
(Dec 2: 0, 0.0 and 0.00 are three values). The rows whose first side has the fewer places
catch this family. The other two show the rule in the other order, where the first side
unchanged happens to be right.

### Family 4. Lenient where the result does not fit (5 rows)

| First | | Second | Result |
|---|---|---|---|
| (18 nines, 0) | plus | (1, 0) | `decimal_range` |
| (1, 0) | plus | (18 nines, 0) | `decimal_range` |
| (-18 nines, 0) | minus | (1, 0) | `decimal_range` |
| (1, 1) | minus | (-18 nines, 1) | `decimal_range` |
| (-18 nines, 18) | minus | (18 nines, 18) | `decimal_range` |

Between them, these put the large side first and second, in `plus` and in `minus`, at 0, 1 and
18 places. A wrong build that hands back either side unchanged gives `Ok` where each row wants
the refusal. Family 1's and 2's refusal rows, and Part A's existing ones, add more.

Working, (1, 1) minus (-18 nines, 1):

- P = 1.
- 1 - (-(10^18 - 1)) = 10^18, which has 19 digits.
- `decimal_range`.

### Family 5. Exactly minus 18 nines, held (5 rows)

| First | | Second | Result |
|---|---|---|---|
| (-999999999999999998, 0) | plus | (-1, 0) | (-18 nines, 0) |
| (-1, 0) | minus | (999999999999999998, 0) | (-18 nines, 0) |
| (-99999999999999999, 0) | plus | (-9, 1) | (-18 nines, 1) |
| (-1, 0) | minus | (-1, 18) | (-18 nines, 18) |
| (-500000000000000000, 0) | plus | (-499999999999999999, 0) | (-18 nines, 0) |

None of these comes from 18 nines negated. They reach the limit by four routes:

- a sum;
- a difference;
- a line-up of 1 place, and one of 18;
- a split down the middle.

Working, (-1, 0) minus (-1, 18):

- P = 18.
- -1 x 10^18 - (-1) = -10^18 + 1 = -(10^18 - 1), which is minus 18 nines, held at 18 places.
- The result is (-18 nines, 18).

### Family 6. One power of ten too small for one gap (18 rows, one per gap)

| Gap | First | | Second | Result |
|---|---|---|---|---|
| 1 | (3, 1) | plus | (7, 2) | (37, 2) |
| 2 | (7, 4) | minus | (3, 2) | (-293, 4) |
| 3 | (3, 3) | plus | (7, 6) | (3007, 6) |
| 4 | (7, 4) | minus | (3, 0) | (-29993, 4) |
| 5 | (3, 1) | plus | (7, 6) | (300007, 6) |
| 6 | (7, 8) | minus | (3, 2) | (-2999993, 8) |
| 7 | (3, 3) | plus | (7, 10) | (30000007, 10) |
| 8 | (7, 8) | minus | (3, 0) | (-299999993, 8) |
| 9 | (3, 1) | plus | (7, 10) | (3000000007, 10) |
| 10 | (7, 10) | minus | (3, 0) | (-29999999993, 10) |
| 11 | (3, 0) | plus | (7, 11) | (300000000007, 11) |
| 12 | (7, 12) | minus | (3, 0) | (-2999999999993, 12) |
| 13 | (3, 0) | plus | (7, 13) | (30000000000007, 13) |
| 14 | (7, 14) | minus | (3, 0) | (-299999999999993, 14) |
| 15 | (3, 0) | plus | (7, 15) | (3000000000000007, 15) |
| 16 | (7, 16) | minus | (3, 0) | (-29999999999999993, 16) |
| 17 | (3, 0) | plus | (7, 17) | (300000000000000007, 17) |
| 18 | (1, 0) | minus | (1, 18) | (18 nines, 18) |

How the pairs were chosen:

- For gap g, the side with fewer places has digit 3 and is scaled by 10^g.
- Odd gaps are `plus` with that side first.
- Even gaps are `minus` with it second, so the scaled side is met in both places and both
  operations.
- The lower count of places varies (0 to 3), so the gap, not the counts themselves, is what
  is held.
- Gap 18 must start from 0 places. 3 x 10^18 would not fit, so it uses 1 minus
  0.000000000000000001.

A power one too small, 10^(g - 1), changes the scaled side by a factor of ten, so every row's
answer changes.

Working, gap 4, (7, 4) minus (3, 0):

- P = 4.
- 7 - 3 x 10^4 = 7 - 30,000 = -29,993, at 4 places.
- With 10^3 instead, the answer would be -2,993: wrong.

**Whether fewer would do.** I judge one per gap needed, not fewer. A wrong power for gap g
shows only in a pair whose gap is g. A row at another gap uses a different power, so it says
nothing about g. Fewer rows would leave some gaps where a wrong power could hide. The 18 rows
close each gap once. They do not close a wrong power that shows only for one order of the
sides, one operation or one particular lower count at a given gap. The scan still walks those.

### Family 7. Lining up in a working too narrow for it (4 rows)

| First | | Second | Result | What 64-bit wrapping would give |
|---|---|---|---|---|
| (184467440737095516, 0) | plus | (16, 2) | `decimal_range` | (0, 2) |
| (18, 0) | plus | (446744073709551616, 18) | `decimal_range` | (0, 18) |
| (-184467440737095516, 0) | minus | (16, 2) | `decimal_range` | (0, 2) |
| (16, 2) | minus | (184467440737095516, 0) | `decimal_range` | (32, 2) |

**Why every answer here is a refusal.** Only the side with fewer places is scaled. If it passes
64 bits, its size is at least 2^63, about 9.22 x 10^18. The other side is at most 18 nines in
size, so the sum is still at least about 8.2 x 10^18, past 18 nines. A pair whose lined-up
digits pass 64 bits can therefore only be refused. No such pair has a result that fits, so the
definite answer the order asks for is always `decimal_range`.

What makes these rows useful is that a build wrapping in 64 bits lands back inside the range
and hands back a plausible value. The pairs are chosen so the wrapped working is exactly 0, or
32.

Working, (184467440737095516, 0) plus (16, 2):

- P = 2.
- 184,467,440,737,095,516 x 100 = 18,446,744,073,709,551,600, which is 2^64 - 16.
- Plus 16 gives 2^64 = 18,446,744,073,709,551,616, which has 20 digits: `decimal_range`.
- Wrapped in 64 bits, 2^64 - 16 is -16, and -16 + 16 = 0, giving (0, 2).

For (18, 0), 18 x 10^18 = 2^64 - 446,744,073,709,551,616. It wraps to -446,744,073,709,551,616,
and adding the second side gives 0.

### Family 8. Middling digits, 4 to 12 on each side (7 rows)

| First | | Second | Result | Digits per side |
|---|---|---|---|---|
| (12345678, 4) | plus | (98765, 2) | (22222178, 4) | 8, 5 |
| (-12345678, 4) | plus | (98765, 2) | (-2469178, 4) | 8, 5 |
| (-4321, 0) | plus | (-56789012345, 6) | (-61110012345, 6) | 4, 11 |
| (123456789012, 3) | minus | (987654321, 5) | (12344691246879, 5) | 12, 9 |
| (-55555, 1) | minus | (44444, 1) | (-99999, 1) | 5, 5 |
| (1000, 0) | minus | (987654, 3) | (12346, 3) | 4, 6 |
| (-987654321, 2) | minus | (-123456789, 2) | (-864197532, 2) | 9, 9 |

These cover both operations, both signs on each side, results of both signs, and the same and
different places.

Working, (123456789012, 3) minus (987654321, 5):

- P = 5.
- 123,456,789,012 x 100 = 12,345,678,901,200.
- Less 987,654,321 gives 12,344,691,246,879, at 5 places.
- So 123,456,789.012 - 9,876.54321 = 123,446,912.46879.

A sum one too large would give ...880.

## C3. Results against the build

All 63 new rows pass. No row failed, so there is no failing row to record. A pass shows only
that the build agrees with these written answers. It does not show that these rows alone would
catch the lead's 71 faults. I have not replayed them; that is the lead's to do.

## C4. Checks for Part C

All were run in this worktree after the last change to a test file.

`cargo fmt --check`: nothing printed, exit 0.

`cargo clippy -p verity-numbers --all-targets -- -D warnings`:

```
    Checking verity-numbers v0.0.0 (C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\numbers-decimal-cases\crates\numbers)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.69s
```

Exit 0.

`cargo nextest run -p verity-numbers`, filtered to the start, the decimal tests and the
summary:

```
    Starting 70 tests across 2 binaries
        PASS [   0.022s] ( 1/70) verity-numbers::cases decimal_cases::decimal_exact_cases
        PASS [   0.033s] ( 3/70) verity-numbers::cases decimal_cases::decimal_compare_cases
        PASS [   0.060s] ( 9/70) verity-numbers::cases decimal_rounding_cases::typed_decimal_cases
        PASS [   0.082s] (14/70) verity-numbers::cases decimal_sum_cases::decimal_line_up_cases
        PASS [   0.095s] (15/70) verity-numbers::cases decimal_sum_cases::decimal_zero_and_limit_cases
        PASS [   0.102s] (17/70) verity-numbers::cases decimal_cases::decimal_making_cases
        PASS [   0.110s] (18/70) verity-numbers::cases decimal_rounding_cases::decimal_rounding_cases
        PASS [   0.411s] (67/70) verity-numbers::cases decimal_scan::decimal_multiply_scan
        PASS [   1.196s] (69/70) verity-numbers::cases decimal_scan::decimal_minus_scan
        PASS [   1.196s] (70/70) verity-numbers::cases decimal_scan::decimal_plus_scan
     Summary [   1.201s] 70 tests run: 70 passed, 0 skipped
```

Exit 0. There are 70 tests now, against 68 before: the two new ones.

`cargo xtask maps`, run after this section was written:

```
wrote maps/ARCHITECTURE.md
wrote maps/FILES.md
wrote maps/ITEMS.md
```

Exit 0.

`cargo xtask gate quick`, run after this section was written:

```
layout: passed (0 s)
lints: passed (0 s)
spelling: passed (0 s)
quick gate: passed in 0 s
```

Exit code 0. Quoting these changed this file's line count, so I ran maps and Quick once more
after; that result is in my reply.

`decimal_sum_cases.rs`, `cases.rs`, `decimal_cases.rs` and this notes file have zero
carriage-return bytes, counted with `tr -cd '\r' < file | wc -c`. Nothing was written outside
the worktree in Part C.

## C5. What Part C did not check

- **Whether the 63 rows catch the 71 faults they were written for.** I have not seen the
  faults or replayed them.
- **The Full and Deep gates, and a workspace test run.** Not run.
- **Families 1 and 3 for the orders where the wrong answer equals the right one.** No row can
  catch those, since the two answers are the same (C2).
- **Family 6 for a wrong power that shows only for one order, one operation or one lower count
  at a given gap.** The rows give one example per gap (C2).
- **A second person reading these rows.** Not done.

I propose; the gate decides. I do not call these cases done, correct or sufficient.

---

# Part C, second round

**Written 2026-12-14.** The lead replayed Part C. It reports that:

- the written cases now catch 131 of the 134 planted faults, against 63 before;
- the scan still catches all 134;
- all six sound controls pass.

The three faults left are zero shortcuts with a negative other side. Everything above is left
as it was.

## The mirror table

Each row below is a zero with more places than the other side, the only kind where a shortcut
can differ from the rule. "Present" names an existing row; "added" names a new one.

| Operation | Zero | Other side | Result | Row |
|---|---|---|---|---|
| plus | first | positive | fits | present: 0.000 plus 2.5 |
| plus | first | negative | fits | **added** (the lead's 1) |
| plus | first | positive | does not fit | present: 0.0 plus 18 nines |
| plus | first | negative | does not fit | present: 0 with 18 places plus -1 |
| plus | second | positive | fits | present: 2 plus 0.0 (Part A) |
| plus | second | negative | fits | present: -2.5 plus 0.000 |
| plus | second | positive | does not fit | present: 1 plus 0 with 18 places; 18 nines plus 0.0 (Part A) |
| plus | second | negative | does not fit | present: minus 18 nines plus 0.000 |
| minus | second | positive | fits | present: 2.5 minus 0.000 |
| minus | second | negative | fits | present: -2.5 minus 0.000 |
| minus | second | positive | does not fit | present: 18 nines minus 0.0 |
| minus | second | negative | does not fit | **added** (the lead's 2) |
| minus | first | positive | fits | present: 0.000 minus 2.5 |
| minus | first | negative | fits | present: 0.000 minus -2.5 |
| minus | first | positive | does not fit | present: 0.0 minus 18 nines; 0 with 18 places minus 1 |
| minus | first | negative | does not fit | **added** (the lead's 3) |

The table holds all 16 combinations of operation, the zero's side, the other side's sign, and
fits or not. That covers the mirrors the lead asked about, with the other side's sign reversed
and with `plus` and `minus` exchanged. Only the lead's three cells were empty, so no further
mirror was missing. For each empty cell I added two rows: one at a gap of 1 or 2 places, and
one at 18 places.

## The rows added (6), in `decimal_zero_and_limit_cases`

| First | | Second | Result | The wrong build gives |
|---|---|---|---|---|
| (0, 3) | plus | (-25, 1) | (-2500, 3) | (-25, 1) |
| (0, 18) | plus | (-5, 17) | (-50, 18) | (-5, 17) |
| (-18 nines, 0) | minus | (0, 1) | `decimal_range` | (-18 nines, 0) |
| (-1, 0) | minus | (0, 18) | `decimal_range` | (-1, 0) |
| (0, 1) | minus | (-18 nines, 0) | `decimal_range` | (18 nines, 0) |
| (0, 18) | minus | (-1, 0) | `decimal_range` | (1, 0) |

The first pair are `plus` rows. They do not reach `plus` through `minus`, as the lead asked.

**Working:**

- **(0, 3) plus (-25, 1).**
  - P = max(3, 1) = 3.
  - 0 + (-25) x 10^2 = -2,500, at 3 places, within 18 nines.
  - The result is (-2500, 3).
- **(0, 18) plus (-5, 17).**
  - P = 18.
  - 0 + (-5) x 10 = -50, at 18 places.
  - The result is (-50, 18).
- **(-18 nines, 0) minus (0, 1).**
  - P = 1.
  - -(10^18 - 1) x 10 - 0 = -9,999,999,999,999,999,990, which has 19 digits.
  - `decimal_range`.
- **(-1, 0) minus (0, 18).**
  - P = 18.
  - -1 x 10^18 - 0 = -10^18, which has 19 digits.
  - `decimal_range`.
- **(0, 1) minus (-18 nines, 0).**
  - P = 1.
  - 0 - (-(10^18 - 1)) x 10 = 9,999,999,999,999,999,990, which has 19 digits.
  - `decimal_range`.
- **(0, 18) minus (-1, 0).**
  - P = 18.
  - 0 - (-1) x 10^18 = 10^18, which has 19 digits.
  - `decimal_range`.

Each zero is held to the ordinary rule of Dec 3, under the owner's rulings: the larger count is
carried, and the digits are tested at it. The answers were also checked with arbitrary-size
integers in Python, run inline with no file written, sharing no code with the scan.

**Where it went.** `decimal_sum_cases.rs` is now 392 lines, still under the standard's 400, so
nothing was split. The header of `cases.rs` now also says three more wrong builds were described
to the case writer.

**Against the build:** all six rows pass, so there is no failing row to record. Whether they
catch the three faults is for the lead's replay.

## Checks

All were run in this worktree after the last change to a test file.

`cargo fmt --check`: nothing printed, exit 0.

`cargo clippy -p verity-numbers --all-targets -- -D warnings`:

```
    Checking verity-numbers v0.0.0 (C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\numbers-decimal-cases\crates\numbers)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.48s
```

Exit 0.

`cargo nextest run -p verity-numbers`, filtered:

```
    Starting 70 tests across 2 binaries
        PASS [   0.078s] (15/70) verity-numbers::cases decimal_sum_cases::decimal_line_up_cases
        PASS [   0.090s] (18/70) verity-numbers::cases decimal_sum_cases::decimal_zero_and_limit_cases
     Summary [   1.153s] 70 tests run: 70 passed, 0 skipped
```

Exit 0.

`cargo xtask maps`, run after this section was written:

```
wrote maps/ARCHITECTURE.md
wrote maps/FILES.md
wrote maps/ITEMS.md
```

Exit 0.

`cargo xtask gate quick`, run after this section was written:

```
layout: passed (0 s)
lints: passed (0 s)
spelling: passed (0 s)
quick gate: passed in 1 s
```

Exit code 0. The edit to the header of `cases.rs` came after the clippy and test runs above,
and touched a comment only. So the format check, clippy, the tests, maps and Quick were all run
once more at the end; that result is in my reply. The changed files and this notes file have
no carriage-return bytes.

## Not checked

- **The lead's replay of the three faults against these rows.**
- **The Full and Deep gates.**
- **A second person reading the rows.**

I propose; the gate decides. I do not call these cases done, correct or sufficient.

---

# Part D: the review's findings

**Written 2026-12-14, on the lead's fourth order**, given on the owner's word ("Yes, send it
back"). The other model family reviewed the cases, and finding checkers confirmed every
finding. As the lead reports it, the review:

- found no wrong answer in the 90 rows and no fault in the five rule functions;
- recommends accepting the scan's method under X7;
- found three wrong builds that pass all 70 tests;
- found two weaknesses in how the scan guards itself;
- found three untrue or incomplete sentences in the headers.

The wrong builds were described to me. I have still not seen the build, the faults or the
review, and I opened no forbidden file. Everything above is left as it was.

## D1. Written-out rows for the three wrong builds, and their neighbours

**Where they went.** `decimal_cases.rs` is 377 lines, and 12 more rows would take it to about
437, past the standard's 400. So the rows are in a new file,
`crates/numbers/tests/cases/decimal_edge_cases.rs`, 88 lines, with one test,
`decimal_edge_cases`, taken in by `cases.rs`. Its subject is the exact operations at the edges
of workings narrower than the brief's, and the product of two zeros. It uses `joined` from
`decimal_cases.rs`. Every answer is written out, and none uses the scan's rule. I worked each one
below and checked them with arbitrary-size integers in Python, run inline with no file written.

**The three rows asked for:**

| First | | Second | Result |
|---|---|---|---|
| (2147483647, 0) | minus | (-1, 0) | (2147483648, 0) |
| (4294967295, 0) | times | (4294967295, 0) | `decimal_range` |
| (0, 1) | times | (0, 2) | (0, 3) |

Working:

- **(2147483647, 0) minus (-1, 0).**
  - P = 0.
  - 2,147,483,647 - (-1) = 2,147,483,648 = 2^31, within 18 nines.
  - The result is (2147483648, 0).
  - A 32-bit signed working gives 2^31 - 1 if it saturates, or -2^31 if it wraps.
- **(4294967295, 0) times (4294967295, 0).**
  - Places 0.
  - (2^32 - 1)^2 = 2^64 - 2^33 + 1 = 18,446,744,073,709,551,616 - 8,589,934,592 + 1 =
    18,446,744,065,119,617,025. That has 20 digits.
  - `decimal_range`.
  - Read as signed 32 bits, each side is -1, and the wrong build would hand back (1, 0).
- **(0, 1) times (0, 2).**
  - Dec 4: "carries the sum of the counts". Places 1 + 2 = 3, at most 18.
  - Digits 0 x 0 = 0.
  - The result is (0, 3), that is 0.000.
  - The wrong build gives (0, 0), the same amount but a different value (Dec 2).
  - This is the ordinary rule applied to two zeros, as the owner's rulings require. It is not
    an exception for zero.

**Whether the brief gives reason for the neighbours.** The brief names no 32-bit working. Gen 7
fixes 128 bits, so a 32-bit edge matters only as the place a described wrong build breaks.

- *The other 32-bit edge, and the other operation.* Dec 3 gives `plus` and `minus` the same
  rule, and the plan makes them separate methods. A build may work `plus` on its own, and a
  narrow working may fail at either edge. I judged these needed:
  - 2^31 - 1 plus 1;
  - -2^31 minus 1;
  - -2^31 plus -1;
  - 2^32 - 1 plus 1, the unsigned edge of the sum.
- *The other sign of the product.* (2^32 - 1) times -(2^32 - 1) is also 20 digits. A build
  that reads 32 unsigned bits as signed would give -1 x 1 = -1 there. Added.
- *A product past 32 bits that fits.* The asked-for product row and the 2^32-squared row are
  both refusals. A 32-bit product that wraps where the true product fits is not met by either,
  so I added two rows:
  - 46,341 squared = 2,147,488,281, past 2^31 - 1;
  - 65,536 squared = 2^32 = 4,294,967,296, past 2^32 - 1.
- *The other order of the zero product*, (0, 2) times (0, 1), giving (0, 3). Added: Dec 4
  gives no order, and a build may test the sides in turn.
- *The zero product at the places limit*, (0, 9) times (0, 9), giving (0, 18). Added, because
  it shows the sum of the counts kept up to 18. Part A's row "0 with 18 places times 0.0"
  shows the refusal just past it.
- *Not added: (0, 0) times (0, 0), giving (0, 0).* The right answer and the wrong build's are
  the same, so it can catch nothing.

There are 12 rows in all, every one passing against the build. No row failed, so there is no
failing row to record.

## D2. The scan's safeguards

**What changed in `decimal_scan.rs`.**

- **It fails on the count.** `Tally::report` now compares the count of differing pairs with 0.
  The first `SHOWN` pairs go into the case's name only, as the message, so `SHOWN = 0` can no
  longer silence a failure.
- **It counts the pairs walked.** `Tally` counts every pair. Each walk is a `Walk` with its
  name and the pairs it promises, and fails if it walked any other number: 4,289,041 for the
  ends, 20,000 for the sample.
- **It checks the ends.** `check_ends` is called in each scan. It fails if:
  - the end digits differ, member by member, from `end_digits_by_hand`, a second working
    that multiplies by ten again and again instead of calling `power_of_ten`;
  - there are not 109 of them;
  - there are not 2,071 ends;
  - any (digit, places), for every digit of the second working and every places from 0 to 18,
    is missing from the ends.
- **The promised figures are written apart.** 109, 2,071, 4,289,041 and 20,000 are written as
  constants apart from the code that makes the walk (`PROMISED_DIGITS`, `PROMISED_ENDS`,
  `PROMISED_END_PAIRS`, `PROMISED_SAMPLE`). Changing `SAMPLE`, or the range that builds the ends,
  alone therefore fails.

All of it keeps to the standard: no panic, no indexing, and checked or saturating steps. A failed
step in the second working gives an empty set, which then differs from the walked digits. The
file is 346 lines.

**Each safeguard broken, then restored.** I broke the scan's own code, never the build, ran
`decimal_plus_scan`, then copied the file back from a copy kept in the worktree's ignored
`target/` folder. `cmp` confirmed the file was restored byte for byte, the copy was deleted, and
the three scans passed again (`3 tests run: 3 passed`). The output, with long lines cut:

```
=== break 1: power 10^9 left out of the end digits
    5 failing cases: N8 X8 the scan's end digits are 0, and 10^k - 1, 10^k and 10^k + 1 in range, signed: got {-999999999999999999, ...
      | N8 X8 the scan walks 109 end digits: got 103, want 109
      | N8 X8 the scan walks 2,071 ends: got 1957, want 2071
      | N8 X8 every end digit is walked at every count of places, 0 to 18: got [(-1000000001, 0), (-1000000001, 1), ...
      | N8 Dec 3 plus X8 over every pair of ends: the pairs walked: got 3829849, want 4289041
=== break 2: sample cut to 1,000
    1 failing cases: N8 Dec 3 plus X12 over the seeded sample: the pairs walked: got 1000, want 20000
=== break 3: nothing shown, and the rule made wrong
    2 failing cases: N8 Dec 3 plus X8 over every pair of ends: the pairs that differ from the rule, the first of them []: got 4063302, want 0
      | N8 Dec 3 plus X12 over the seeded sample: the pairs that differ from the rule, the first of them []: got 18969, want 0
=== break 4: ends leave out 18 places
    3 failing cases: N8 X8 the scan walks 2,071 ends: got 1962, want 2071
      | N8 X8 every end digit is walked at every count of places, 0 to 18: got [(-999999999999999999, 18), ...
      | N8 Dec 3 plus X8 over every pair of ends: the pairs walked: got 3849444, want 4289041
```

The breaks were these:

- **Break 1.** It filtered exponent 9 out of `end_digits`. The member check names the missing
  digits, here 10^9 - 1, 10^9 and 10^9 + 1 and their negatives; the counts fail too.
- **Break 2.** It set `SAMPLE` to 1,000.
- **Break 3.** It set `SHOWN` to 0 and made `rule_sum` carry the smaller count. The build was
  right, so the rule had to be made wrong to make pairs differ. Nothing was shown, and the
  walk still failed on the count.
- **Break 4.** It made `ends` stop before 18 places.

## D3. The headers

Code standard, section 8: an opening comment says what the file is for, where it fits and what
uses it. History moves to these notes, where it already is in substance (Parts A to C).

- **`cases.rs`.** Now says:
  - that it is the one test program, and what it may call;
  - how a test reports: most walk a named list, and the three scans fail on the count of
    differing pairs and show the first few;
  - what the files hold:
    - The named cases are written from the brief, not the build. Most expected results are
      written out, and some files compute theirs with `exact.rs`. That replaces the untrue
      sentence that `decimal_scan.rs` was the one file computing its results.
    - Among the exact decimal files, `decimal_cases.rs`, `decimal_sum_cases.rs` and
      `decimal_edge_cases.rs` write every result out, and `decimal_scan.rs` computes its own.
    - The later rows were aimed at described families of wrong build.
    - The two build files are the builders' own checks.

  It points to these notes for who wrote what. Dates and who saw what are gone from it.
- **`decimal_scan.rs`.** Now says:
  - what it is for, and that `cases.rs` takes it in, beside the three written-out files, now
    with `decimal_sum_cases.rs` and `decimal_edge_cases.rs` named;
  - what the owner's X7 ruling requires, as a method: the rule reviewed against the brief,
    with what each function does (the larger count for a sum or difference, the sum of the
    counts for a product, `decimal_range` past 18 nines or 18 places, nothing reduced). It
    also requires representative examples written out by hand, independent of the rule,
    reviewed in those three files;
  - what the walk takes and that it fails if it walks anything else.

  The sentence on who wrote it and when is gone.
- **The comment on `drawn`.** It now says what the draw does. A ceiling of digits is drawn
  evenly from 0 to 18, then the digits evenly up to that ceiling in size, so any number under
  the ceiling, zero included, can come, though most have the ceiling's full count. Every
  ceiling comes equally often, so small numbers are far more common than in an even draw over
  the whole range. The old claim that small values come as often as large ones is gone.
- **`decimal_sum_cases.rs`.** Its opening comment now says it is taken in by `cases.rs`, and
  that its rows are aimed at described families of wrong build. The phrase about whose
  arithmetic it was is gone.

## D4. A correction to A1, dated 2026-12-14

A1, point 1, says: "Dec 2 makes (N, 0) and (10N, 1) different values". (10N, 1) is no value of
the type: 10N has 19 digits, and Dec 1 does not allow it. Read the sentence as follows instead.
(10N, 1) is the pair the rule requires as the result: the larger count, with the digits put at
it. The type cannot hold that pair, so the result is `decimal_range`. Handing back (N, 0)
instead would be a different value from the one the rule asks for, since Dec 2 makes a value
its digits and its places. The sealed text of A1 is left as it was.

## D5. Checks for Part D

All were run in this worktree after the last change to a test file.

`cargo fmt --check`: nothing printed, exit 0.

`cargo clippy -p verity-numbers --all-targets -- -D warnings`:

```
    Checking verity-numbers v0.0.0 (C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\numbers-decimal-cases\crates\numbers)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.47s
```

Exit 0.

`cargo nextest run -p verity-numbers`, filtered:

```
    Starting 71 tests across 2 binaries
        PASS [   0.015s] ( 1/71) verity-numbers::cases decimal_edge_cases::decimal_edge_cases
        PASS [   0.374s] (68/71) verity-numbers::cases decimal_scan::decimal_multiply_scan
        PASS [   1.084s] (70/71) verity-numbers::cases decimal_scan::decimal_plus_scan
        PASS [   1.182s] (71/71) verity-numbers::cases decimal_scan::decimal_minus_scan
     Summary [   1.182s] 71 tests run: 71 passed, 0 skipped
```

Exit 0. There are 71 tests now, the one new being `decimal_edge_cases`.

`cargo xtask maps`, run after this section was written:

```
wrote maps/ARCHITECTURE.md
wrote maps/FILES.md
wrote maps/ITEMS.md
```

Exit 0.

`cargo xtask gate quick`, run after this section was written:

```
layout: passed (0 s)
lints: passed (0 s)
spelling: passed (0 s)
quick gate: passed in 0 s
```

Exit code 0. Quoting these changed this file's line count, so every check was run once more at
the end; that result is in my reply. Nothing was written outside the worktree: the break copy
was kept under the worktree's ignored `target/` folder and then deleted.

## D6. What Part D did not check

- **Whether the new rows catch the three described wrong builds.** That is the lead's replay.
- **Whether the safeguards catch other ways of shrinking the scan than the four I tried.** For
  example, a change to `drawn` that narrows the sample's values while keeping its size is not
  checked by any count.
- **The Full and Deep gates.** Not run.
- **A second reading of the new rows and of `check_ends` by anyone else.** Not done.

I propose; the gate decides. I do not call these cases done, correct or sufficient.

---

# Part E: the review of Part D

**Written 2026-12-14, on the lead's fifth order**, given on the owner's word ("Yes, send it
back"). The other model family read Part D, and finding checkers confirmed its three new
findings. The reviewer keeps the twelve edge rows and the five rule functions, found no wrong
answer, and counts the earlier findings closed.

The wrong builds below were described to me; I have still not seen the build, and I opened no
forbidden file. I changed no line of the five rule functions. Everything above is left as it
was.

## E1. Both orders of the grid

**The guard.** `Tally::check` counts the calls in which the first written pair, places
included, is greater than the second: `first.0 > second.0`, on the pair as passed in. The grid
walk's `Walk` now carries `reversed: Some(PROMISED_REVERSED_PAIRS)`, and `report` fails unless
the count is exactly that. The sample's walk carries `None`, since its order is drawn, not
promised.

**The promised number, worked.**

- The 2,071 ends are all different: 109 different digits, each at 19 different counts of
  places.
- The written pairs are compared as `(digits, places)`, so of any two different ends exactly
  one is the greater.
- Of the 2,071 x 2,071 = 4,289,041 ordered pairs, 2,071 pair an end with itself.
- The other 4,286,970 split evenly between greater-first and smaller-first:
  4,286,970 / 2 = 2,143,485.
- It is written as a constant apart from the walk, `PROMISED_REVERSED_PAIRS = 2_143_485`,
  with that working in its comment.

**The opening comment** now says what the self-checks establish:

- the end digits' membership;
- each digit at every count of places;
- the number of comparisons;
- the number with the greater side first, so that both orders are walked;
- the sample's size and its reach.

It also says they cannot prove that every pair was visited. No second grid, set of pairs or
checksum was added.

## E2. Opposite amounts at equal places

I added seven written-out rows, in `decimal_edge_cases.rs`:

| First | | Second | Result | Why |
|---|---|---|---|---|
| (1, 1) | plus | (-1, 1) | (0, 1) | the row asked for |
| (-1, 1) | plus | (1, 1) | (0, 1) | the other order |
| (25, 2) | plus | (-25, 2) | (0, 2) | another count of places, other digits |
| (-18 nines, 5) | plus | (18 nines, 5) | (0, 5) | the largest digits, negative first |
| (7, 18) | plus | (-7, 18) | (0, 18) | the most places |
| (1, 1) | minus | (1, 1) | (0, 1) | the same cancellation by `minus`, at equal places |
| (18 nines, 18) | minus | (18 nines, 18) | (0, 18) | `minus`, the largest digits at the most places |

Working, (1, 1) plus (-1, 1):

- P = max(1, 1) = 1.
- Neither side is scaled.
- 1 + (-1) = 0, at 1 place.
- The result is (0, 1), that is 0.0.

The described wrong build hands back (0, 0), the same amount but a different value (Dec 2).
Every row here follows the same working: d + (-d) = 0, or d - d = 0, at the common count p,
giving (0, p). I checked each by hand. They are the ordinary rule of Dec 3 with a result that
happens to be zero; none treats zero apart, and none reduces a value.

Why these neighbours:

- **The other order,** because a build may test the sides in turn.
- **Several counts of places (1, 2, 5, 18),** because a build that drops the places only for
  some counts would pass one row.
- **The largest digits,** because a cancelling shortcut may be written only for small ones.
- **`minus`,** because the lead reports a build whose `minus` does not go through `plus`.

Not added: cancelling at places 0. The right answer is (0, 0), which is also the wrong build's,
and the existing row "18 nines plus -18 nines is 0" already shows it.

`decimal_edge_cases.rs` is now 124 lines. Every row passes against the build, so there is no
failing row to record.

## E3. A correction, dated 2026-12-14

Part D, D3, says of the header of `cases.rs`: "The later rows were aimed at described families
of wrong build." That is wrong for `decimal_cases.rs`.

- **The 21 rows added there are my Part A rows,** written from the brief before any wrong
  build was described. For five of them, the A2 examples, the lead supplied the pairs with the
  answers withheld. I chose the other sixteen.
- **The rows of `decimal_sum_cases.rs` and `decimal_edge_cases.rs`** (Parts C, D and E) were
  aimed at described wrong builds. Some are on pairs the lead supplied: the three D1 rows and
  (1, 1) plus (-1, 1). I chose the rest.
- **All of them** give their expected answers independently of the scan.

The header of `cases.rs` now says this briefly.

## E4. The sample

**The comment on `drawn`** now says what the draw does. Each draw chooses a ceiling of digits
from 0 to 18, then signed digits within it, then places from 0 to 18. That favours small sizes.
The ceilings come out roughly, not exactly, alike in number, and any number under a ceiling can
come, zero included. The untrue claim that every ceiling is drawn as often as any other is gone.

**The range guard.** I judged a light guard worth its weight, because the sample's job is to
reach the middle and the top of the range away from the ends. A collapse to small sizes would
otherwise go unseen, since its size stays the same. The guard is this:

- `is_wide` takes a side as wide when it has at least 15 digits (`WIDE` = 10^14) and is not one
  of the end digits.
- The sample loop notes whether the first sides and the second sides each reached a wide value.
- The walk fails unless both did.

It promises no histogram.

## E5. Wording

- **`cases.rs`** now says "Some name fewer than every failure. For example, the three tests in
  `decimal_scan.rs` ...", in place of "the exception". It already listed the edge file among the
  exact decimal files.
- **`decimal_edge_cases.rs`** now says `decimal_cases.rs` "has 23 lines free under the
  standard's 400, too few for these rows". It also covers the cancelling rows, and says
  `cases.rs` takes it in.
- **The edge row** is now named "-(2^32 - 1) times (2^32 - 1)".
- **The scan's report** says "the number of pairs that differ from the rule; the first of them:
  ...", and "the number of pairs walked". The comment on `SHOWN` says the walk fails on the
  number of differing pairs, whatever `SHOWN` is set to. The doc comment of `report` says "the
  number" throughout.

## E6. Each guard broken, then restored

I broke the scan only, never the build. Each time I ran `decimal_plus_scan`, then copied the
file back from a copy under the worktree's ignored `target/` folder. `cmp` confirmed the file
restored byte for byte, the copy was deleted, and the three scans passed again
(`3 tests run: 3 passed`).

```
=== break 1: the grid loop sorts each pair, smaller written pair first
    1 failing cases: N8 Dec 3 plus X8 over every pair of ends: the number of pairs with the greater side first: got 0, want 2143485
     Summary [   0.798s] 1 test run: 0 passed, 1 failed, 70 skipped
=== break 2: the sample's ceiling narrowed to 2 digits
    1 failing cases: N8 Dec 3 plus X12 each side of the sample reaches a wide value: got (false, false), want (true, true)
     Summary [   0.757s] 1 test run: 0 passed, 1 failed, 70 skipped
```

The breaks were these:

- **Break 1.** It replaced `tally.check(operation, *first, *second)` in the grid with a call
  on the pair sorted smaller first.
- **Break 2.** It changed the ceiling's draw from `within(0, 18)` to `within(0, 2)`.

In each break, every other self-check passed, as the lead described. Only the new guard failed.

## E7. Checks for Part E

All were run in this worktree after the last change to a test file.

`cargo fmt --check`: nothing printed, exit 0.

`cargo clippy -p verity-numbers --all-targets -- -D warnings`:

```
    Checking verity-numbers v0.0.0 (C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\numbers-decimal-cases\crates\numbers)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.69s
```

Exit 0.

`cargo nextest run -p verity-numbers`, filtered:

```
    Starting 71 tests across 2 binaries
        PASS [   0.035s] ( 6/71) verity-numbers::cases decimal_edge_cases::decimal_edge_cases
        PASS [   0.434s] (68/71) verity-numbers::cases decimal_scan::decimal_multiply_scan
        PASS [   0.939s] (70/71) verity-numbers::cases decimal_scan::decimal_plus_scan
        PASS [   1.049s] (71/71) verity-numbers::cases decimal_scan::decimal_minus_scan
     Summary [   1.050s] 71 tests run: 71 passed, 0 skipped
```

Exit 0. The last edit after this run was to the opening comment of `cases.rs`, so every check
was run again at the end; that result is in my reply.

`cargo xtask maps`, run after this section was written:

```
wrote maps/ARCHITECTURE.md
wrote maps/FILES.md
wrote maps/ITEMS.md
```

Exit 0.

`cargo xtask gate quick`, run after this section was written:

```
layout: passed (0 s)
lints: passed (0 s)
spelling: passed (0 s)
quick gate: passed in 1 s
```

Exit code 0.

Line counts: `decimal_scan.rs` 399, `decimal_edge_cases.rs` 124, `cases.rs` 121. Each is
within the standard's 400. `decimal_scan.rs` is one line under it, so a further guard there
would need the file split first.

## E8. What Part E did not check

- **Whether the new rows and the order guard catch the described wrong `plus`.** That is the
  lead's replay.
- **Ways of skipping pairs that keep both counts right.** For example, a loop that visits some
  pairs twice and others not at all, in matching numbers. The opening comment says the
  self-checks cannot prove every pair was visited.
- **The sample's spread beyond the wide-value guard.** No histogram is promised or checked.
- **The Full and Deep gates, and a second reading by anyone else.** Not done.

I propose; the gate decides. I do not call these cases done, correct or sufficient.

# Part F: the clarity read, items 2 and 8

**Written 2026-12-14, on the lead's sixth order**, given on the owner's word ("Yes, land
them"). The clarity read (`docs/reviews/NUMBERS_DECIMAL_CASES_CLARITY_READ.md`, in the main
checkout) made eleven proposals. The owner chose two: item 2, because an X7 reviewer is told
to rely on the scan's opening comment, so it must say exactly what the self-checks do; and
item 8, because `decimal_scan.rs` was at 399 of 400 lines. Everything else in that read is
left for later. No row, constant value, promised count or name changed, and I did not see the
build.

## F1. The scan's opening comment

Each self-check claim now says what the code checks:

- **"The first side is the greater"** is the order of the written pair, digits first and then
  places, as `first.0 > second.0` compares it. It is not the decimals' order by amount.
- **"Values of many digits"** is at least 15 digits (`WIDE` = 10^14), not an end digit, at
  least once on each side of the sample.
- **The fourth check is now listed:** each walk reaches both a decimal and a refusal. It counts
  what the rule gave (`taken` and `refusals` are counted from `ruled`), not what the build gave.
- **"Every pair was visited"** is now "every pair of the grid".
- **The second working of the end digits** is said to be another build of the same rule for
  choosing them. It guards against a slip in the arithmetic, not a misreading of that rule.

The two hard sentences were rewritten. "Of the test's own, apart from the part" became: the
rule is written in this file, works in whole numbers and calls no operation of Numbers. "Under
the owner's X7 ruling that stands only while two things are reviewed" became: the owner's ruling
on X7 allows computed results, but such a result is trusted only after a reviewer has read two
things. That follows the reading of X7 ruled on 2026-12-14.

## F2. The split

`decimal_scan_pairs.rs` now holds which decimals the scan walks:

- `SAMPLE`, the four promised counts, `PROMISED_REVERSED_PAIRS` and `WIDE`;
- `end_digits`, then `ends`, then `check_ends`, which checks them;
- `drawn` and `is_wide`;
- last, the private `end_digits_by_hand`.

It has its own short opening comment. `decimal_scan.rs` keeps how a walk compares a pair, the
rule, `scan` and the three tests under their old paths. `Written`, `MOST_PLACES` and
`power_of_ten` stay beside the rule, which uses them, so the rule the X7 reviewer reads is whole
in one file. The new file imports those three from `decimal_scan.rs`, which imports the walk's
inputs back from it.

Code was moved, not changed, with these exceptions:

- Items used across the two files became `pub(crate)`, as in the other case files.
- The comments on the promised counts and on `check_ends` now say "the opening comment of
  `decimal_scan.rs`", since they no longer sit under it.
- `use std::collections::BTreeSet` moved with the code that uses it.

`cases.rs` declares the new module after `decimal_scan`, in order.

## F3. Checks for Part F

All were run in this worktree after the last change to a test file.

- `cargo fmt --check -p verity-numbers`: nothing printed, exit 0.
- `cargo clippy --locked --offline -p verity-numbers --all-targets -- -D warnings`: exit 0.
- `cargo test --locked --offline -p verity-numbers --test cases`: exit 0,
  `test result: ok. 71 passed; 0 failed`. The three scans pass under their old paths,
  `decimal_scan::decimal_plus_scan`, `decimal_minus_scan` and `decimal_multiply_scan`.
- `cargo xtask maps`, then `cargo xtask gate quick`: both exit 0; layout, lints and spelling
  passed. Both were run again after this section was written; that result is in my reply.

Line counts: `decimal_scan.rs` 282, `decimal_scan_pairs.rs` 145, `cases.rs` 123.

Not checked: the rows and promised counts compared by machine before and after, the replay of
the planted faults, and the Full gate. Those are the lead's.

I propose; the gate decides.
