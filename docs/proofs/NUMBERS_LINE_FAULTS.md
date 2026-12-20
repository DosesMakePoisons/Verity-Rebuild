# Planted faults: Numbers, the two line operations

The list rule X6 asks for (code standard, section 2; guide section 20) for task T20, in the
form of `docs/proofs/NUMBERS_FAULTS.md`. Planted on 2026-12-20 by the fault planter (roster
step 8), in a throwaway worktree holding the kept build (`crates/numbers/src/line.rs`) and the
case writer's cases, all uncommitted, on top of c504463. Nothing was saved to history. This
proposes; the gate decides. Nothing here says the cases are sufficient.

## How it was done

Starting point: `cargo nextest run -p verity-numbers --no-fail-fast`, before any change:
`81 tests run: 81 passed, 0 skipped`.

A pristine copy of every file to be changed was kept outside the repository. Each fault below
is one change, written as an exact text replacement (more than one edit where a fault needs
more than one place). A script applied it, checked that each old text occurred exactly once,
ran `cargo nextest run -p verity-numbers --no-fail-fast`, collected the failing tests and the
first failing case's name, and put the pristine bytes back; after every fault it checked each
changed file against the original by SHA-256. After the last fault `git diff --quiet` held
(the files are staged, so it compares them with the index) and the 81 tests passed again. The
gate was not run while a fault was planted.

Not every fault is in `line.rs`. The faults on the shared half rule (s01 to s01c) are in
`working.rs`, since sharing takes its half from `Division::round`; they also fail older tests.
The refusal and cause names are in `refusal.rs` and `rounding.rs`.

Where a fault would not compile, its row says so and the nearest one that builds follows
(r06, then r06b). The first draft of r06b also failed to build, by a stray doc comment, and
was rewritten.

"Caught by" lists the failing tests (file::test), at most four, and for a line test the count
of failing cases in it with the first one by name. Each test is one table or scan holding many
named cases, so a test fails for any one case.

Kinds of test that caught a fault: a table of worked rows (`badness_table_cases`,
`share_table_cases`), the seeded scans (`line_badness_scan`, `line_sharing_scan`; fixed seeds,
X12), the refusal table (`every_refusal_caused_cases`), the name tables (`refusal_name_cases`
and the two cause-name tests) and the declaration-order test (`refusal_declaration_order`).

## Counts and what nothing caught

69 faults planted. 1 would not compile (r06), so 68 ran. 64 caught; 4 caught by nothing.

- b04b: the ceiling test made `<=` in place of `<`. Nothing can catch it: it differs from the
  real test only where the cubed top equals 100 times the cubed bottom, and Lin 3 shows that
  never arises (100 is no ratio's cube). An equal mutant, not a hole in the cases.
- r10, r11, r12: a changed plain sentence of `strain_range`, `no_weight` or `weight_range`
  (swapped; one with its limit left out; one with the sum limit left out). No case reads the
  sentence of a new refusal. The wording is the owner's to settle (H7, Lin 8), so no case
  is proposed here; the gap is stated.

Caught by one test only: s07 (the order of the checks of sharing, caught by the sharing scan
alone; no worked row has a negative weight beside a list that sums to nought), b08 (2^37 - 1
as the limit, by the badness table alone), r05 and r06b (the declaration order), r07 and r08
(each one cause name).

## The faults

Rows b are badness, s sharing, r the refusals and cause names. "Lin n" is the brief's
statement of 3.9.

| Id | Rule | Fault planted | File:line | Caught by |
|---|---|---|---|---|
| b01 | Lin 2 | cube of the top made a square (top only) | line.rs:46 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 36 failing cases in badness_table_cases, e.g. "N3 Lin 3: the badness of 3/8" |
| b01b | Lin 2 | cube of the bottom made a square (bottom only) | line.rs:48 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 28 failing cases in badness_table_cases, e.g. "N3 Lin 2: the badness of 1/2" |
| b01c | Lin 2 | both cubes made squares | line.rs:46 (+1 more) | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 44 failing cases in badness_table_cases, e.g. "N3 Lin 2: the badness of 1/2" |
| b02 | Lin 2 | badness rounded down instead of to nearest | line.rs:62 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 6 failing cases in badness_table_cases, e.g. "N3 Lin 3: the badness of 13/6" |
| b02b | Lin 2 | badness rounded up instead of to nearest | line.rs:62 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 12 failing cases in badness_table_cases, e.g. "N3 Lin 3: the badness of 3/8" |
| b03 | Lin 4 | ceiling test as 10,000 times the top cubed against 1,000,000 times the bottom cubed (overflows) | line.rs:52 (+1 more) | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 8 failing cases in badness_table_cases, e.g. "N3 Lin 4: the badness of 137438953471/137438953472" |
| b03b | Lin 4 | ceiling test with only the bottom side made 1,000,000 times (wrong scale, overflows) | line.rs:52 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 16 failing cases in badness_table_cases, e.g. "N3 Lin 3: the badness of 4642/1000" |
| b04 | Lin 3 | ceiling test comparison flipped (below the ceiling when at or above) | line.rs:57 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 48 failing cases in badness_table_cases, e.g. "N3 Lin 2: the badness of 0/1" |
| b04b | Lin 3 | ceiling test made strict the other way (equality goes to the ceiling branch; equality never arises) | line.rs:57 | nothing caught it |
| b05 | Lin 4 | 1,000,000 times the cubed bottom formed before the ceiling test | line.rs:52 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 8 failing cases in badness_table_cases, e.g. "N3 Lin 4: the badness of 137438953471/137438953472" |
| b06 | Lin 2 | ceiling value moved to 9,999 (digits and loss) | line.rs:39 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 16 failing cases in badness_table_cases, e.g. "N3 Lin 3: the badness of 4642/1000" |
| b06b | Lin 2 | ceiling value moved to 10,001 (digits and loss) | line.rs:39 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 16 failing cases in badness_table_cases, e.g. "N3 Lin 3: the badness of 4642/1000" |
| b06c | Lin 3 | ceiling test threshold moved to 99 times the cubed bottom | line.rs:52 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 2 failing cases in badness_table_cases, e.g. "N3 Lin 3: the badness of 4641/1000" |
| b06d | Lin 3 | ceiling test threshold moved to 101 times the cubed bottom | line.rs:52 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 4 failing cases in badness_table_cases, e.g. "N3 Lin 3: the badness of 4642/1000" |
| b07 | Lin 2 | sign kept on a strain below nought (top cubed signed) | line.rs:46 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 24 failing cases in badness_table_cases, e.g. "N3 Lin 2: the badness of minus 1/2 is the same (Lin 2)" |
| b08 | Lin 1 | range limit one short: 2^37 - 1 (2^37 refused) | line.rs:33 | line_badness_cases::badness_table_cases; 12 failing cases in badness_table_cases, e.g. "N3 Lin 1 Lin 3: the badness of 137438953472/1" |
| b08b | Lin 1 | range limit one over: 2^37 + 1 (2^37 + 1 allowed) | line.rs:33 | line_badness_cases::badness_table_cases, refusal_cases::every_refusal_caused_cases; 10 failing cases in badness_table_cases, e.g. "N3 Lin 5: the badness of 137438953473/1" |
| b08c | Lin 5 | bottom not checked against the limit | line.rs:41 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan, refusal_cases::every_refusal_caused_cases; 2 failing cases in badness_table_cases, e.g. "N3 Lin 5: the badness of 1/137438953473" |
| b08d | Lin 5 | top not checked against the limit | line.rs:41 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan, refusal_cases::every_refusal_caused_cases; 10 failing cases in badness_table_cases, e.g. "N3 Lin 5: the badness of 137438953473/1" |
| b08e | Lin 5 | limit tested on top and bottom jointly (and, not or) | line.rs:41 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan, refusal_cases::every_refusal_caused_cases; 12 failing cases in badness_table_cases, e.g. "N3 Lin 5: the badness of 137438953473/1" |
| b09 | Lin 2 | badness factor 10 instead of 100 in the exact value | line.rs:55 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 48 failing cases in badness_table_cases, e.g. "N3 Lin 2: the badness of 1/2" |
| b10 | Lin 2 | badness counted in thousandths (3 places) | line.rs:139 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 50 failing cases in badness_table_cases, e.g. "N3 Lin 2: the badness of 0/1" |
| b11 | Lin 3 | loss sign turned below the ceiling (badness) | line.rs:62 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 18 failing cases in badness_table_cases, e.g. "N3 Lin 3: the badness of 3/8" |
| b11b | Lin 3 | loss sign turned at the ceiling (in_hundredths minus ceiling) | line.rs:73 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 16 failing cases in badness_table_cases, e.g. "N3 Lin 3: the badness of 4642/1000" |
| b12 | Lin 3 | true loss at the ceiling replaced by nought | line.rs:72 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 16 failing cases in badness_table_cases, e.g. "N3 Lin 3: the badness of 4642/1000" |
| b13 | Lin 2 | badness hands back line_place as the cause | line.rs:144 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 50 failing cases in badness_table_cases, e.g. "N3 Lin 2: the badness of 0/1" |
| b14 | Lin 4 | ceiling rounded with a ceiling value in whole units (digits 10,000 not hundredths) | line.rs:76 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan; 16 failing cases in badness_table_cases, e.g. "N3 Lin 3: the badness of 4642/1000" |
| s01 | Lin 7 | a half sent toward nought (shared half rule: positive half down, negative up) | working.rs:99 | angle_cases::flip_cases, build_cases::build_cases, child_count_cases::unrounded_cases, child_grid_cases::child_step_cases and 15 more; 3 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s01b | Lin 7 | a half sent up always | working.rs:99 | angle_cases::flip_cases, build_cases::build_cases, child_grid_cases::child_step_cases, decimal_rounding_cases::decimal_rounding_cases and 11 more; 3 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s01c | Lin 7 | a half sent down always | working.rs:99 | angle_cases::flip_cases, build_cases::build_cases, child_count_cases::unrounded_cases, child_grid_cases::child_step_cases and 15 more; 3 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s02 | Lin 7 | sharing rounds down instead of to nearest | line.rs:98 | line_scan::line_sharing_scan, line_share_cases::share_table_cases; 3 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s02b | Lin 7 | sharing rounds up (ten among three gives 4, 7, 10: shares 4, 3, 3) | line.rs:98 | line_scan::line_sharing_scan, line_share_cases::share_table_cases; 3 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s03 | Lin 7 | each share rounded alone, places taken as the running total of the rounded shares | line.rs:102 (+2 more) | line_scan::line_sharing_scan, line_share_cases::share_table_cases; 3 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s03b | Lin 7 | each place is its own share rounded alone, not from the running total | line.rs:110 | line_scan::line_sharing_scan, line_share_cases::share_table_cases; 3 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s04 | Lin 7 | running sum taken one weight late | line.rs:106 (+1 more) | line_scan::line_sharing_scan, line_share_cases::share_table_cases; 4 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s05 | Lin 7 | a weight of nought skipped (no place for it) | line.rs:103 | line_scan::line_sharing_scan, line_share_cases::share_table_cases; 2 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s06 | Lin 8 | no_weight and weight_range swapped (all three uses in the checks) | line.rs:125 (+2 more) | line_scan::line_sharing_scan, line_share_cases::share_table_cases, refusal_cases::every_refusal_caused_cases; 3 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s06b | Lin 8 | negative weight refused as no_weight | line.rs:125 | line_scan::line_sharing_scan, line_share_cases::share_table_cases, refusal_cases::every_refusal_caused_cases; 2 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s06c | Lin 8 | sum overflow refused as no_weight | line.rs:128 | line_share_cases::share_table_cases, refusal_cases::every_refusal_caused_cases; 2 failing cases in share_table_cases, e.g. "N3 Lin 8: 10 shared by [4611686018427387904, 4611686018427387904]" |
| s06d | Lin 8 | no or all-nought weights refused as weight_range | line.rs:131 | line_scan::line_sharing_scan, line_share_cases::share_table_cases, refusal_cases::every_refusal_caused_cases; 2 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s07 | Lin 8 | order of checks changed: negative checked after the no-weight test | line.rs:124 (+1 more) | line_scan::line_sharing_scan; 1 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s07b | Lin 8 | negative weight not refused at all (left to the sum) | line.rs:124 | line_scan::line_sharing_scan, line_share_cases::share_table_cases, refusal_cases::every_refusal_caused_cases; 2 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s07c | Lin 8 | overflow of the sum wraps instead of being refused | line.rs:128 | line_share_cases::share_table_cases, refusal_cases::every_refusal_caused_cases; 2 failing cases in share_table_cases, e.g. "N3 Lin 8: 10 shared by [4611686018427387904, 4611686018427387904]" |
| s07d | Lin 8 | overflow of the sum saturates instead of being refused | line.rs:128 | line_share_cases::share_table_cases, refusal_cases::every_refusal_caused_cases; 2 failing cases in share_table_cases, e.g. "N3 Lin 8: 10 shared by [4611686018427387904, 4611686018427387904]" |
| s07e | Lin 8 | a weight of nought refused as weight_range | line.rs:124 | line_scan::line_sharing_scan, line_share_cases::share_table_cases, refusal_cases::every_refusal_caused_cases; 2 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s07f | Lin 8 | all-nought weights not refused (only empty list is) | line.rs:130 | line_scan::line_sharing_scan, line_share_cases::share_table_cases, refusal_cases::every_refusal_caused_cases; 1 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s07g | Lin 8 | empty list not refused as no_weight (sum 0 test removed for empty) | line.rs:130 | line_scan::line_sharing_scan, line_share_cases::share_table_cases, refusal_cases::every_refusal_caused_cases; 1 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s08 | Lin 7 | hands back line_badness as the cause from sharing | line.rs:99 | line_scan::line_sharing_scan, line_share_cases::share_table_cases; 7 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s09 | Lin 7 | loss sign turned in sharing | line.rs:115 | line_scan::line_sharing_scan, line_share_cases::share_table_cases; 3 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s10 | Lin 7 | places handed back in reverse order | line.rs:117 | line_scan::line_sharing_scan, line_share_cases::share_table_cases; 3 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s11 | Lin 7 | last place not the total (bottom one over the sum) | line.rs:111 | line_scan::line_sharing_scan, line_share_cases::share_table_cases; 4 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s12 | Lin 7 | total's sign dropped (absolute value taken) | line.rs:110 | line_scan::line_sharing_scan, line_share_cases::share_table_cases; 4 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s13 | Lin 7 | first place never rounded from the total (first place forced to nought) | line.rs:115 | line_scan::line_sharing_scan, line_share_cases::share_table_cases; 1 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s14 | Lin 7 | place weights summed in the divisor omit the last weight | line.rs:111 | line_scan::line_sharing_scan, line_share_cases::share_table_cases; 1 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| s15 | Lin 7 | running sum begun at 1 instead of 0 | line.rs:101 | line_scan::line_sharing_scan, line_share_cases::share_table_cases; 4 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| r01 | Gen 4 / H7 | strain_range name misspelt | refusal.rs:82 | general_cases::refusal_name_cases, line_badness_cases::badness_table_cases, line_scan::line_badness_scan, refusal_cases::every_refusal_caused_cases; 12 failing cases in badness_table_cases, e.g. "N3 Lin 5: the badness of 137438953473/1" |
| r02 | Gen 4 / H7 | no_weight name misspelt (no_weights) | refusal.rs:83 | general_cases::refusal_name_cases, line_scan::line_sharing_scan, line_share_cases::share_table_cases, refusal_cases::every_refusal_caused_cases; 2 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| r03 | Gen 4 / H7 | weight_range name misspelt (two letters swapped) | refusal.rs:84 | general_cases::refusal_name_cases, line_scan::line_sharing_scan, line_share_cases::share_table_cases, refusal_cases::every_refusal_caused_cases; 2 failing cases in line_sharing_scan, e.g. "N3 Lin 7 Lin 8 X12 the sharing scan: the number of draws that differ from the reckoning; t" |
| r04 | Gen 4 / H7 | strain_range and weight_range names swapped | refusal.rs:82 (+1 more) | general_cases::refusal_name_cases, line_badness_cases::badness_table_cases, line_scan::line_badness_scan, line_scan::line_sharing_scan and 2 more; 12 failing cases in badness_table_cases, e.g. "N3 Lin 5: the badness of 137438953473/1" |
| r05 | Gen 4 | new variant in the wrong place: NoWeight declared before StrainRange | refusal.rs:43 | fault_cases::refusal_declaration_order |
| r06 | Gen 4 | new variant in the wrong place: WorkingFault declared before the three new ones | refusal.rs:55 | would not compile; see r06b |
| r07 | Gen 4 | line_place cause name misspelt | rounding.rs:65 | line_share_cases::share_cause_name_cases; 1 failing cases in share_cause_name_cases, e.g. "N3 Gen 4 the cause of a place is published as line_place" |
| r08 | Gen 4 | line_badness cause name misspelt | rounding.rs:66 | line_badness_cases::badness_cause_name_cases; 1 failing cases in badness_cause_name_cases, e.g. "N3 Gen 4 the cause of a badness is published as line_badness" |
| r09 | Gen 4 | cause names line_place and line_badness swapped | rounding.rs:65 (+1 more) | line_badness_cases::badness_cause_name_cases, line_share_cases::share_cause_name_cases; 1 failing cases in badness_cause_name_cases, e.g. "N3 Gen 4 the cause of a badness is published as line_badness" |
| r10 | H7 | plain sentences of strain_range and weight_range swapped | refusal.rs:107 (+1 more) | nothing caught it |
| r11 | Gen 4 | strain_range sentence omits its limit | refusal.rs:107 | nothing caught it |
| r06b | Gen 4 | new variant in the wrong place: WorkingFault declared before StrainRange | refusal.rs:55 (+1 more) | fault_cases::refusal_declaration_order |
| r12 | H7 | plain sentence of weight_range changed to leave out the sum limit | refusal.rs:110 | nothing caught it |
| r13 | Gen 4 | range limit moved to 2^38 (2^37 + 1 allowed) | line.rs:33 | line_badness_cases::badness_table_cases, line_scan::line_badness_scan, refusal_cases::every_refusal_caused_cases; 10 failing cases in badness_table_cases, e.g. "N3 Lin 5: the badness of 137438953473/1" |

## Added by the lead after the list was made (2026-12-20)

Fault s07, the order of the checks of sharing, was caught only by the seeded scan. The case
writer then added four worked rows in which a weight is below nought and the weights add up to
nought (`10 by -1 1`, `10 by 1 -1`, `0 by -1 1`, `10 by -2 1 1`). The lead planted the fault
again in the throwaway copy: `line_share_cases::share_table_cases` now fails on it. Five rows
added first, with a weight below nought among weights of nought, do not catch it, since those
weights do not add up to nought; they stay as rows of their own.

The four faults nothing caught are b04b, which changes no answer, and r10, r11 and r12, which
change the wording of a new refusal's sentence. No case reads those sentences until the owner
has worded them (ruled 2026-12-20).

## Addendum of 2026-12-20, after the review (the lead's record)

The line numbers in this record refer to the build as it stood when the faults were planted.
Mends made after the review have moved them, so they no longer match the code.

This planting never tried a reordered range check, though the plan's task T20 names "the range
check moved", and it never tried a loop cut short. The review by the other model family found
both gaps (its findings 2 and 3, in `docs/plans/NUMBERS_LINE_TWIN_NOTES.md`). Six fixture rows
now cover them: two in `line_badness.cases` and four in `line_share.cases`. These two faults
have still not been planted and confirmed caught. Until they are, the six rows are a proposed
cover and nothing more.
