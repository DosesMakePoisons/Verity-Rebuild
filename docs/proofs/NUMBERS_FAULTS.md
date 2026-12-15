# Planted faults: Numbers

The list rule X6 asks for (code standard, section 2; guide section 20), in the form of
`docs/proofs/XTASK_FAULTS.md`. Planted on 2026-12-10 by the fault planter (roster step 8), in a
throwaway copy of the joined work (the crate, the builder's `build_cases.rs` and the case
writer's 23 files). Nothing was committed. This proposes; the gate decides. Nothing here says
the cases are sufficient.

## How it was done

Starting point: `cargo nextest run -p verity-numbers --no-fail-fast` in the copy, before any
change: `Summary [   0.852s] 44 tests run: 44 passed, 0 skipped`.

Each fault below is one change to the source, written by hand as an exact text replacement
(one to four edits where a fault needs a field and its users, as the build-failure faults do).
A small script applied the text, ran `cargo nextest run -p verity-numbers --no-fail-fast`,
collected the failing tests and the case names in their messages, and put the original bytes
back; it checked after every fault that each changed file had the same SHA-256 as before. After
the last fault the tests passed again: `Summary [   0.489s] 44 tests run: 44 passed, 0 skipped`.
The script and the raw output of each run are in the planter's scratchpad, not in the copy.

Faults that would not compile (the workspace denies `unused`) were changed to the nearest fault
that builds: the first draft of the multiply fault (f10) left `refused` and `cancelled` unused,
the one for lowest terms in a scale (f25) left `cancel` unused, and the first draft of the zeroed
loss (f48) left `lost` unused. Each was given an `allow` or a `let _ =` and then built. The row
names the fault as run.

Where the brief's wording of a fault could be read more than one way, the row says which was
planted, and the variants are rows of their own (f03, f03b, f04; f10, f10a, f10b; f24, f24b;
f50, f50b).

"Caught by" lists the failing tests (file::test) and some of the failing cases by name. The last
column says whether a case writer's test failed, and whether the builder's one test
(`build_cases::build_cases`) also failed. A fault the builder's test alone caught would be a hole
in the brief's cases; there is none.

Counts: 66 faults planted by hand. 64 caught: 53 by the case writer's tests and the builder's
test together, 11 by the case writer's tests only, none by the builder's test only. 2 caught by
nothing (f24, f50). Five faults are caught by one failing case only: f24b, f30, f37, f38 and
f52.

## Planted by hand

The rules are the ones the tests cite: N1 to N8, G1, H3, H5, H7, I4 to I6, R10, T4, C3, X10 and
the build-failure group's Gen 2, Chi 9, Rnd 1, Skw 1 and decision 10; plus the three the task
list adds (Rnd 4, X9, and G1 for the double). X6 itself (the control crate must build) has no
row: a fault that stops the control from building would stop the tests from building. T6 and D3
are cited by no case. Rows f53 to f61 are the K-Build faults, one for each of the nine mistakes.

| Id | Rule | Fault planted | Caught by | Case writer's cases |
|---|---|---|---|---|
| f01 | N1 | drop the range check on add (Length::plus) | length_cases::length_cases, refusal_cases::every_refusal_caused_cases -- 3 failing cases, e.g. "N1 Len 3 largest plus 1 is length_range"; "H7 Len 3 largest plus largest is length_range" | case writer and builder |
| f02 | N2 | form the length times the top in 64 bits (Length::scale) | crossing_cases::one_level_cases, length_cases::length_scale_cases, rounding_cases::loss_sample_cases -- 9 failing cases, e.g. "N7 Chi 11 unit to unit, Nearest: made unrounded, scaled and rounded equals "; "N7 Chi 11 unit to unit, Down: made unrounded, scaled and rounded equals Chi" | case writer and builder |
| f03 | N3 | halves go toward zero | angle_cases::flip_cases, child_count_cases::unrounded_cases, child_grid_cases::child_step_cases and 11 more -- 41 failing cases, e.g. "N7 Chi 1 half of 125 child steps is not whole: nearest 63, lost +1/2"; "N7 Chi 1 500 child steps is half a unit: nearest 1, lost +1/2" | case writer and builder |
| f03b | N3 | halves go toward minus infinity (always the floor) | angle_cases::flip_cases, child_count_cases::unrounded_cases, child_grid_cases::child_step_cases and 11 more -- 25 failing cases, e.g. "N7 Chi 11 the origin is added after the rounding: 7/2 rounds to 4, lost +1/"; "N8 Dec 5 1.25 to 1 place, nearest, is 1.3, lost +1/2" | case writer and builder |
| f04 | N3 | halves go toward plus infinity (always the ceiling) | angle_cases::flip_cases, child_grid_cases::child_step_cases, decimal_rounding_cases::decimal_rounding_cases and 7 more -- 19 failing cases, e.g. "G1 Dbl 4 -0.5, nearest, is -1, lost -1/2"; "N8 Dec 5 -1.25 to 1 place, nearest, is -1.3, lost -1/2" | case writer and builder |
| f05 | N3 | lost has the wrong sign when rounding up | angle_cases::flip_cases, child_count_cases::unrounded_cases, child_grid_cases::child_step_cases and 13 more -- 62 failing cases, e.g. "N6 Ang 7 the mirror of it: 1 times 1/2, nearest, is 1, lost +1/2"; "N8 Dec 7 0.00001 point, nearest, is 1 unit, lost +123/250" | case writer and builder |
| f06 | N3 | lost has the wrong sign when rounding down | angle_cases::flip_cases, child_grid_cases::child_step_cases, decimal_rounding_cases::decimal_rounding_cases and 11 more -- 65 failing cases, e.g. "N8 Dec 7 0.00001 point, down, is 0 units, lost -127/250"; "N5 Dec 7 180.0000000005, down, is stored as -180,000,000,000, lost -1/2" | case writer and builder |
| f07 | N3 | a different cause handed back (Length::rounded always says typed) | angle_cases::flip_cases, child_count_cases::down_and_up_cases, child_grid_cases::child_step_cases and 6 more -- 107 failing cases, e.g. "N7 Chi 1 500 child steps is half a unit: nearest 1, lost +1/2"; "N7 Chi 1 500 child steps, up, is 1, lost +1/2" | case writer and builder |
| f08 | N4 | skip the cancelling (lowest_terms divides by 1) | child_count_cases::down_and_up_cases, child_grid_cases::child_step_cases, crossing_cases::one_level_cases and 11 more -- 111 failing cases, e.g. "N8 Dec 4 0.35 times 0.35 to 1 place, nearest, is 0.1, lost -9/40; rounding "; "N8 Dec 4 1.20 times 1.2 to 1 place, down, is 1.4, lost -2/5" | case writer and builder |
| f09 | N4 | let a zero bottom through (Ratio::new builds 0 bottom) | general_cases::refusal_name_cases, ratio_cases::ratio_cases, refusal_cases::every_refusal_caused_cases -- 4 failing cases, e.g. "R10 Gen 4 i64::MIN over 0 is zero_bottom, not ratio_range"; "N4 Rat 2 5/0 is zero_bottom" | case writer and builder |
| f10 | N4 | refuse a product that would fit (multiply does not cancel crosswise; both pairs) | ratio_cases::ratio_cases -- 5 failing cases, e.g. "N4 Rat 3 (2^63-1)/1 times 1/(2^63-1) is 1/1"; "N4 Rat 1 N4 Rat 3 (2^63-1)/1 times 1/(2^63-1) is 1/1: sign on the top, bott" | case writer and builder |
| f10a | N4 | multiply does not cancel the first pair (self.top with other.bottom) only | ratio_cases::ratio_cases -- 5 failing cases, e.g. "N4 Rat 3 (2^63-1)/1 times 1/(2^63-1) is 1/1"; "N4 Rat 1 N4 Rat 3 (2^63-1)/1 times 1/(2^63-1) is 1/1: sign on the top, bott" | case writer and builder |
| f10b | N4 | multiply does not cancel the second pair (other.top with self.bottom) only | ratio_cases::ratio_cases -- 4 failing cases, e.g. "N4 Rat 3 (2^63-1)/2 times 4/(2^63-1) fits once cancelled: 2/1"; "N4 Rat 1 N4 Rat 3 (2^63-1)/2 times 4/(2^63-1) fits once cancelled: 2/1: sig" | case writer and builder |
| f11 | N5 | take 180,000,000,000 by Ang 2 (range made inclusive) | angle_cases::angle_cases, refusal_cases::every_refusal_caused_cases -- 2 failing cases, e.g. "N5 Ang 2 180,000,000,000 is angle_range"; "N2 Gen 7 R10 Ang 2 refuses with angle_range" | case writer and builder |
| f12 | N5 | take 90,000,000,000 as a skew | angle_cases::skew_cases, decimal_rounding_cases::typed_decimal_cases, double_cases::double_cases and 1 more -- 10 failing cases, e.g. "N5 Dec 7 skew 89.9999999995, nearest, is skew_range"; "N5 Dec 7 skew 89.9999999995, up, is skew_range" | case writer and builder |
| f13 | N5 | bring a rounded angle into range before rounding (Decimal::to_angle) | decimal_rounding_cases::typed_decimal_cases -- 2 failing cases, e.g. "N5 Dec 7 180.0000000005, nearest, is stored as -179,999,999,999, lost +1/2"; "N5 Dec 7 -180.0000000005, nearest, is stored as 179,999,999,999, lost -1/2" | case writer and builder |
| f14 | N5 | count an angle's loss from the stored count (Decimal::to_angle) | decimal_rounding_cases::typed_decimal_cases -- 5 failing cases, e.g. "N5 Dec 7 180 degrees is stored as -180,000,000,000"; "N5 Dec 7 180.0000000005, nearest, is stored as -179,999,999,999, lost +1/2" | case writer and builder |
| f15 | N5 | check a skew's range before rounding (Decimal::to_skew) | decimal_rounding_cases::typed_decimal_cases -- 2 failing cases, e.g. "N5 Dec 7 skew 89.9999999995, down, is 89,999,999,999, lost -1/2"; "N5 Dec 7 skew -89.9999999995, up, is -89,999,999,999, lost +1/2" | case writer and builder |
| f16 | N6 | send (x, y) to (y, -x) on a quarter turn One | placement_cases::one_level_check_cases, repeat_cases::repeated_turn_cases, turn_cases::quarter_turn_cases and 1 more -- 15 failing cases, e.g. "N6 X10 400 quarter turns from (9, 10) end there; the first three are (-10, "; "N6 Ang 6 One turns (9, 10) of lengths to (-10, 9)" | case writer and builder |
| f17 | N6 | do nothing on a turn One | placement_cases::one_level_check_cases, repeat_cases::repeated_turn_cases, turn_cases::quarter_turn_cases and 1 more -- 15 failing cases, e.g. "N6 X10 400 quarter turns from (9, 10) end there; the first three are (-10, "; "N6 Ang 6 One turns (9, 10) of lengths to (-10, 9)" | case writer and builder |
| f18 | N7 | round to units before scaling (ChildSteps::scale_to_length) | child_grid_cases::child_step_cases, crossing_cases::one_level_cases, placement_cases::one_level_check_cases and 2 more -- 13 failing cases, e.g. "N7 Chi 6 child to unit: 1 child step times 1/3 is 0, lost -1/3,000 unit"; "N7 Chi 6 child to unit: the largest count times 1,000/1 is the largest leng" | case writer and builder |
| f19 | N7 | go down by 1,024 (Length::to_child_steps only) | child_count_cases::child_count_cases, child_count_cases::down_and_up_cases -- 7 failing cases, e.g. "N7 Chi 3 X9 9,007,199,254,740 units go down to 9,007,199,254,740,000 child "; "N7 Chi 3 X9 -9,007,199,254,740 units go down to -9,007,199,254,740,000" | case writer and builder |
| f20 | N7 | wrap past the limit going down (Length::to_child_steps) | child_count_cases::child_count_cases, refusal_cases::every_refusal_caused_cases -- 4 failing cases, e.g. "N7 Chi 3 X9 9,007,199,254,741 units is child_step_range"; "N7 Chi 3 X9 -9,007,199,254,741 units is child_step_range" | case writer and builder |
| f21 | N7 | round inside the scale of Chi 10 (Fraction::times rounds each step) | child_count_cases::unrounded_cases, crossing_cases::one_level_cases, fallback_cases::fallback_cases and 5 more -- 39 failing cases, e.g. "N7 Chi 13 Rnd 4 L12 at the limit: nearest 1, its doubled remainder past 2^1"; "N7 Chi 10 at the limit, the count -2 added fits though 2 times the bottom d" | case writer and builder |
| f22 | N7 | let a step through whose result does not fit (plus_whole saturates, never refuses) | fallback_cases::fallback_cases -- 2 failing cases, e.g. "N7 Chi 10 at the limit, the count +2 added is unrounded_range"; "N7 Chi 13 a failed add: adding 2 is unrounded_range though the level's resu" | case writer and builder |
| f23 | N7 | refuse a step that fits: origin times bottom in the add | fallback_cases::fallback_cases -- 2 failing cases, e.g. "N7 Chi 10 at the limit, the count -2 added fits though 2 times the bottom d"; "N7 Chi 10 at the limit, the count -2 added, nearest, is -1" | case writer and builder |
| f24 | N7 | refuse a step that fits: the 1,000 multiplied before cancelling | nothing caught it | - |
| f24b | N7 | the 1,000 multiplied before cancelling (tops formed whole, cancelled only after) | fallback_cases::fallback_cases -- 1 failing cases, e.g. "N7 Chi 13 the 1,000 cancels: it fits, nearest 36,028,797,027,647 child step" | case writer and builder |
| f25 | N7 | leave an unrounded count out of lowest terms (times does not cancel) | fallback_cases::fallback_cases, repeat_cases::chain_cases -- 2 failing cases, e.g. "N7 Chi 13 the 1,000 cancels: it fits, nearest 36,028,797,027,647 child step"; "N7 X10 a chain of 300 levels from 7 child steps ends at 7: one rounding, no" | case writer and builder |
| f26 | N7 | round an unrounded count by doubling its remainder (128 bits, refuses past 2^127) | fallback_cases::fallback_cases -- 3 failing cases, e.g. "N7 Chi 13 Rnd 4 L12 at the limit: nearest 1, its doubled remainder past 2^1"; "N7 Chi 10 at the limit, the count -2 added, nearest, is -1" | case writer and builder |
| f27 | N7 | check a rounded local distance's range before the origin (Fraction::round_from) | child_count_cases::unrounded_cases, fallback_cases::fallback_cases -- 2 failing cases, e.g. "N7 Chi 13 a local distance past the range: the place is the largest length"; "N7 Chi 10 an add does not check a count's range: the largest plus the large" | case writer and builder |
| f28 | N8 | strip trailing zeros (Decimal::from_wide) | decimal_cases::decimal_compare_cases, decimal_cases::decimal_exact_cases, decimal_cases::decimal_making_cases and 2 more -- 21 failing cases, e.g. "N8 Dec 2 1.20 keeps its 2 places"; "N8 Dec 3 1.20 plus 1.2 is 2.40" | case writer and builder |
| f29 | N8 | carry the smaller count of places on add | decimal_cases::decimal_exact_cases -- 4 failing cases, e.g. "N8 Dec 3 1.20 plus 1.2 is 2.40"; "N8 Dec 3 1.20 minus 1.2 is 0.00" | case writer and builder |
| f30 | N8 | round the inputs of a multiply (multiply_to_places) | decimal_rounding_cases::decimal_rounding_cases -- 1 failing cases, e.g. "N8 Dec 4 0.35 times 0.35 to 1 place, nearest, is 0.1, lost -9/40; rounding " | case writer only |
| f31 | N8 | refuse a product whose rounded result fits (exact product must fit first) | decimal_rounding_cases::decimal_rounding_cases -- 2 failing cases, e.g. "N8 Dec 4 123456789.123456789 times 2.000000001 to 9 places, nearest"; "N8 Dec 4 0.0000000001 squared to 18 places, nearest, is 0, lost -1/100" | case writer and builder |
| f32 | N8 | let a quotient of 19 digits through (largest decimal raised to i64::MAX) | decimal_cases::decimal_exact_cases, decimal_cases::decimal_making_cases, refusal_cases::every_refusal_caused_cases -- 4 failing cases, e.g. "N8 Dec 3 18 nines minus -1 is decimal_range"; "N8 Dec 1 10^18 is decimal_range" | case writer and builder |
| f33 | G1 | store a sum of angles out of range (Angle::plus does not wrap) | angle_cases::angle_cases, repeat_cases::repeated_turn_cases -- 6 failing cases, e.g. "G1 Ang 4 179,999,999,999 plus 1 is -180,000,000,000"; "G1 Ang 4 170 degrees plus 170 degrees is -20 degrees" | case writer and builder |
| f34 | H5 | let an out-of-range whole number become a length (Length::new) | length_cases::length_cases, refusal_cases::every_refusal_caused_cases -- 5 failing cases, e.g. "H5 Len 2 one past the largest is length_range"; "H5 Len 2 one past the smallest is length_range" | case writer and builder |
| f35 | H7 | hand back the largest length for a sum out of range (Length::plus) | length_cases::length_cases, refusal_cases::every_refusal_caused_cases -- 3 failing cases, e.g. "N1 Len 3 largest plus 1 is length_range"; "H7 Len 3 largest plus largest is length_range" | case writer and builder |
| f36 | R10 | refuse under the wrong fixed name (length range refused as child_step_range) | child_count_cases::unrounded_cases, crossing_cases::one_level_cases, double_cases::double_cases and 2 more -- 20 failing cases, e.g. "N7 Chi 11 the range is checked on the sum with the origin: the largest plus"; "I5 Dbl 4 2^53 units is length_range" | case writer and builder |
| f37 | R10 | name 1 by 0 to 19 places decimal_range (places checked before the divisor) | general_cases::refusal_name_cases -- 1 failing cases, e.g. "R10 Gen 4 1 divided by 0 to 19 places is divide_by_zero, not decimal_range" | case writer and builder |
| f38 | C3 | check a ratio sum's limits before cancelling | ratio_cases::ratio_cases -- 1 failing cases, e.g. "C3 Rat 5 1/2^62 plus 1/2^62 is 1/2^61, cancelled before the limits" | case writer and builder |
| f39 | I4 | turn the ratio over in Len 6 (Length::scale multiplies by bottom over top) | angle_cases::flip_cases, child_grid_cases::child_step_cases, crossing_cases::one_level_cases and 8 more -- 50 failing cases, e.g. "N7 Chi 13 the same scale by Len 5 is length_range"; "N6 Ang 7 a pure flip: 9 times -1/1 is -9, nothing lost" | case writer and builder |
| f40 | I6 | give 1.20 and 1.2 different ratios (to_ratio ignores places beyond the first) | ratio_cases::ratio_cases -- 3 failing cases, e.g. "I6 Rat 7 0.02 is 1/50"; "I6 Rat 7 1.20 is 6/5" | case writer and builder |
| f41 | Rnd 4 | double the remainder in 64 bits | crossing_cases::one_level_cases, double_cases::double_cases, fallback_cases::fallback_cases and 1 more -- 14 failing cases, e.g. "N3 Dbl 4 2^-126 unit, nearest, is 0, lost -1/2^126, still a fraction"; "I5 Dbl 4 the test is on the reduced bottom: 2^-127 times 2/1 is 0, lost -1/" | case writer and builder |
| f42 | X9 | go down and up by 1,024 (the grid constant) | child_count_cases::child_count_cases, child_count_cases::down_and_up_cases, child_grid_cases::child_step_cases and 6 more -- 50 failing cases, e.g. "N7 Chi 1 500 child steps is half a unit: nearest 1, lost +1/2"; "N7 Chi 1 500 child steps, up, is 1, lost +1/2" | case writer and builder |
| f43 | X10 | bring an angle sum back one step too far (half turn kept positive) | angle_cases::angle_cases, decimal_rounding_cases::typed_decimal_cases, double_cases::double_cases and 1 more -- 10 failing cases, e.g. "N5 Ang 3 180,000,000,000 gives -180,000,000,000"; "N5 Ang 3 -180,000,000,000 stays" | case writer and builder |
| f44 | G1 | the double: halves to even | double_cases::double_cases -- 3 failing cases, e.g. "G1 Dbl 4 0.5, nearest, is 1: halves go away from zero"; "G1 Dbl 4 2.5, nearest, is 3, not the even 2" | case writer and builder |
| f45 | T4 | take a not-a-number's bits as zero (any exponent of 2,047 reads as 0) | double_cases::not_finite_cases, general_cases::refusal_name_cases, refusal_cases::every_refusal_caused_cases -- 6 failing cases, e.g. "T4 Dbl 2 an infinity times 0/1 is not_finite in all four functions"; "T4 Dbl 2 minus an infinity times 0/1 is not_finite in all four functions" | case writer and builder |
| f46 | T4 | read an exponent of 0 as an ordinary exponent with the implied one | double_cases::double_cases, double_cases::not_finite_cases -- 5 failing cases, e.g. "G1 Dbl 2 minus zero is 0, nothing lost"; "T4 Dbl 2 all bits clear is 0, nothing lost" | case writer and builder |
| f47 | I5 | stop a huge double at the largest length (double::length_from_bits) | double_cases::double_cases, refusal_cases::every_refusal_caused_cases -- 2 failing cases, e.g. "I5 Dbl 4 2^53 units is length_range"; "N2 Gen 7 R10 Dbl 1 refuses with length_range" | case writer and builder |
| f48 | I5 | report nothing lost for the double 0.1 (exact loss zeroed) | double_cases::double_cases -- 10 failing cases, e.g. "G1 Dbl 4 1.5, nearest, is 2, lost +1/2"; "G1 Dbl 4 1.5, down, is 1, lost -1/2" | case writer and builder |
| f49 | I5 | just_below where almost_step_above is due | double_cases::double_cases -- 3 failing cases, e.g. "I5 Dbl 3 2^-127 unit, up, is 1, almost_step_above"; "T4 Dbl 2 the smallest double, up, is 1, almost_step_above" | case writer and builder |
| f50 | I5 | a mark by the bottom before it is reduced (no lowest terms in exact) | nothing caught it | - |
| f50b | I5 | a mark by the bottom before it is reduced (powers of two not cancelled before the test) | double_cases::double_cases -- 2 failing cases, e.g. "N3 Dbl 4 2^-126 unit, nearest, is 0, lost -1/2^126, still a fraction"; "I5 Dbl 4 the test is on the reduced bottom: 2^-127 times 2/1 is 0, lost -1/" | case writer and builder |
| f51 | I5 | a mark's side from the double's sign (not the product's) | double_cases::double_cases -- 3 failing cases, e.g. "I5 Dbl 4 the mark goes by the product: 2^-127 times -1/1, nearest, is 0, ju"; "I5 Dbl 4 2^-127 times -1/1, up, is 0, just_above" | case writer and builder |
| f52 | H3 | a double type named in a source file | no_double_cases::no_double_cases -- 1 failing cases, e.g. "H3 Gen 6 X8 no source file of the part names f32 or f64" | case writer only |
| f53 | N7 decision 10 | a length plus child steps builds (Length::plus takes either) | build_failure_cases::build_failure_cases -- 2 failing cases, e.g. "N7 decision 10 a length plus child steps does not build" | case writer only |
| f54 | N7 decision 10 | a length compared with child steps builds (PartialEq<ChildSteps> for Length) | build_failure_cases::build_failure_cases -- 2 failing cases, e.g. "N7 decision 10 a length compared with child steps does not build" | case writer only |
| f55 | N7 decision 10 | an unrounded child-step count rounded with a length origin builds | build_failure_cases::build_failure_cases -- 2 failing cases, e.g. "N7 decision 10 an unrounded child-step count rounded with a length origin d" | case writer only |
| f56 | N5 Skw 1 | an angle plus a skew builds (Angle::plus takes a skew) | build_failure_cases::build_failure_cases -- 2 failing cases, e.g. "N5 Skw 1 an angle plus a skew does not build" | case writer only |
| f57 | N1 Gen 2 | a length written as a struct literal builds (public field count) | build_failure_cases::build_failure_cases -- 2 failing cases, e.g. "N1 Gen 2 a length written as a struct literal does not build" | case writer only |
| f58 | N3 Gen 2 | an exact loss written as a struct literal builds (public fields) | build_failure_cases::build_failure_cases -- 2 failing cases, e.g. "N3 Gen 2 an exact loss written as a struct literal does not build" | case writer only |
| f59 | N7 Chi 9 | two unrounded counts compared builds (PartialEq derived) | build_failure_cases::build_failure_cases -- 2 failing cases, e.g. "N7 Chi 9 two unrounded counts compared do not build" | case writer only |
| f60 | N3 Rnd 1 | a rounding whose whole result is dropped builds (must_use removed) | build_failure_cases::build_failure_cases -- 2 failing cases, e.g. "N3 Rnd 1 a rounding whose whole result is dropped does not build" | case writer only |
| f61 | N7 Chi 9 | an unrounded count's field read builds (a public top reached through Deref) | build_failure_cases::build_failure_cases -- 2 failing cases, e.g. "N7 Chi 9 an unrounded count's field read does not build" | case writer only |

## Automatic fault planting (cargo-mutants), 2026-12-10

Command, from the copy's root:

    cargo mutants -p verity-numbers --test-tool nextest --output target --no-shuffle

Everything was covered: no `--shard`, no `-f`. cargo-mutants 27.1.0, 349 faults found. The
copy's `.cargo/mutants.toml` skips only faults in the gate program; none matches Numbers.

- Planted: 349. Caught: 104. Missed: 8. Unviable (would not build): 237. Timed out: 0.
- Time: 272 s by the clock (start 1796951293, end 1796951565, in seconds since 1970), build
  and tests together; cargo-mutants' own line per fault was "1s build + 0s test". The tests
  alone take 0.85 s, so the time is the builds. The Deep gate's budget is 180 s (gate-budget.txt
  of the copy); this run is 92 s over it. The whole crate was planted (all 349), as the gate would
  on a first run of new code.

Every missed fault, with what it means (from reading the code at that line; none is a hole):

| File and line | Fault | What it means |
|---|---|---|
| decimal.rs:347:13 | replace < with <= in with_tens (`if tens < 0`) | Equivalent. At `tens` of 0 the power is 1, so either branch gives the same pair. |
| bits.rs:111:13 | delete field is_below_zero from struct Product expression in Product::without_whole_turns | Equivalent. `..self` supplies the field; it differs only when the reduced size is 0, and `exact` answers 0/1 for a size of 0 before the sign is read. |
| fraction.rs:65:57 | replace > with >= in Fraction::plus_whole (`above_floor > 0`) | Equivalent. With a remainder of 0 the step moved gives the same size and the same sign. |
| fraction.rs:93:26 | replace \|\| with && in Fraction::times (`self.top == 0 \|\| ratio_top == 0`) | Equivalent as seen from outside. A zero top, run through the cancelling, still comes out as 0/1; only a bottom's overflow could differ, and a zero cancels every bottom to 1. |
| fraction.rs:96:39 | replace < with <= in Fraction::times (`self.top < 0`) | Unreachable. A top of 0 has returned two lines above. |
| fraction.rs:96:58 | replace < with <= in Fraction::times (`ratio_top < 0`) | Unreachable. A ratio top of 0 has returned two lines above. |
| working.rs:49:15 | replace < with <= in lowest_terms (`if bottom < 0`) | Unreachable. A bottom of 0 has returned at the top of the function. |
| working.rs:86:36 | replace > with >= in round_fraction (`Ordering::Equal => top > 0`) | Unreachable. An exact half needs a remainder above 0, so the top is never 0 there. |

The 237 unviable faults (68 per cent) were not looked at one by one.

## Holes

Faults nothing caught, and faults only the builder's cases caught.

Only the builder's cases caught: none.

Nothing caught:

- **f24** (N7). The 1,000 of a grid change is multiplied into the count's top before the
  cancelling (the top times 1,000, checked), the other tops left to cancel. The fault is
  invisible to every case. Brief statement left unguarded: Chi 10 ("refused ... for no other
  reason: the test is on the reduced result, never on a value met on the way to it") and the
  bounded method of 3.1 for a scale ("a product of x and y is formed only after checking that
  x is at most 2^127 - 1 divided by y"). No case has a top above about 2^117 on a step to the
  child grid, which is where this fault refuses a step that fits. The brief's own form of the
  fault (all the tops multiplied before any cancelling, f24b) is caught, by the one case
  "the 1,000 cancels", and by nothing else.
- **f50** (I5). A mark decided before the double's whole number and the measure's bottom are
  reduced against each other (the common odd factors left uncancelled; the powers of two are
  still cancelled). Invisible to every case. Brief statement left unguarded: Dbl 4 ("the test is
  on the bottom in lowest terms"), for any bottom that shares an odd factor with the double's
  whole number. The cases reach only the powers of two (f50b is caught by "2^-127 times 2/1").

Thin: caught by one failing case only, so that case alone guards the statement: f24b ("the
1,000 cancels", Chi 10), f30 (0.35 times 0.35 to 1 place, N8 Dec 4: rounding the inputs of a
multiply), f37 ("1 divided by 0 to 19 places is divide_by_zero", R10), f38 (1/2^62 plus 1/2^62,
C3), f52 (the scan for a double type, H3). The faults f22, f23, f26, f27 (all of N7's Chi 12
range faults) are caught by `fallback_cases` alone, which is two to three cases.

Not planted, and why: the case writer's list of cases that can never fail (the 33 "is caused
in" rows of K-Gen7, the two wildcard-free guards, the three scanner controls of K-Gen6, the
control of K-Build) was not attacked: a fault in the table those rows read is not a fault in
the crate. The rows that call the crate do fail under faults (f01, f09, f34 and f35 fail
`every_refusal_caused_cases`).

## Second round, 2026-12-10, after the amendment

Planted in a new throwaway copy (`faults2`) of the joined, amended work: 50 tests, 1,318 cases,
the owner's ruling C16 (`working_fault`) in. Nothing was committed. This proposes; the gate
decides. Nothing here says the cases are sufficient.

Starting point, before any change: `cargo nextest run -p verity-numbers --no-fail-fast` gave
`Summary [   0.498s] 50 tests run: 50 passed, 0 skipped`. After the last fault the same command
was run again and passed (see the end of this section).

Method as in the first round: each fault is one exact text replacement written by hand, applied
by a script, run with nextest, the bytes put back, and the SHA-256 of every changed file checked
after each fault. The raw output of each run is kept in the planter's scratchpad.

The code moved a good deal (`Fraction::times` is `scale`, `Product` is `Measured`, `Exact` is
`Worth`, `Division` replaces pairs of `top` and `bottom`, `round_from` is gone, and every
`Option` that held an impossible failure is now a `Result`). Replacement text was kept as it was
for 22 of the first 66 faults (f09, f11, f16, f17, f19, f20, f28, f29, f33, f34, f36, f37, f42,
f43, f47, f49, f56 to f61) and re-derived for the others: f01 to f08, f10 to f10b, f12 to f15,
f18, f21 to f27, f30 to f32, f35, f38 to f41, f44 to f46, f48, f50 to f55. The fault planted is
the same in each; only the text changed. Where a first draft would not build (`unused` is
denied: `without_whole_turns` is never used in n05, and `cancel` in f24b) an `allow` was added;
the row names the fault as run. All 74 faults of this part built.

### The holes and the thin catches of the first round

| Id | Before | Now | State |
|---|---|---|---|
| f24 | nothing caught it | `cancel_cases::thousand_against_a_large_top_cases`, 4 failing cases ("the 1,000 cancels against both bottoms", "against the ratio's bottom", down, up). The builder's `build_cases` does not fail. | closed |
| f50 | nothing caught it | `double_cases::double_cases`, 5 failing cases ("an odd factor cancels first: 3 x 2^-126 times 5/3", "7 x 2^-124 times 1/21", each in its directions). The builder's test does not fail. | closed |
| f24b | 1 case | 3 tests (`cancel_cases`, `fallback_cases`, `build_cases`), 5 failing cases | closed |
| f30 | 1 case | `decimal_rounding_cases`, 2 failing cases ("0.35 times 0.35 to 1 place", "1.45 times 1.45 to 1 place") | closed |
| f37 | 1 case | `refusal_name_cases` and `build_cases`, 2 failing cases ("1 divided by 0 to 19 places", "-5.5 divided by 0.00 to 255 places") | closed |
| f38 | 1 case | `ratio_cases` and `build_cases`, 2 failing cases ("1/2^62 plus 1/2^62", "(2^62+1)/2^62 minus 1/2^62") | closed |
| f52 | 1 case | `no_double_cases`, still 1 failing case | still thin: the scan is one case. The same one case catches a double type in `lib.rs` (n01) as well as in `skew.rs`. |

The rows as run:

| Id | Rule | Fault planted | Caught by | Case writer's cases |
|---|---|---|---|---|
| f24 | N7 | hole f24: the 1,000 multiplied into the count's top before cancelling (scale) | cancel_cases::thousand_against_a_large_top_cases -- 4 failing cases, e.g. "N7 Chi 10 the 1,000 cancels against both bottoms: T/125 to the child grid b"; "N7 Chi 10 the same, down, is 7,720,456,504,063,706, lost -4/7" | case writer only |
| f50 | I5 | hole f50: a mark decided before the double's whole number and the bottom are reduced | double_cases::double_cases -- 5 failing cases, e.g. "I5 Dbl 4 an odd factor cancels first: 3 x 2^-126 times 5/3, nearest, is 0, "; "I5 Dbl 4 3 x 2^-126 times 5/3, down, is 0, lost -5/2^126" | case writer only |
| f24b | N7 | thin f24b: the 1,000 multiplied before cancelling (tops formed whole, cancelled after) | cancel_cases::thousand_against_a_large_top_cases, fallback_cases::fallback_cases -- 5 failing cases, e.g. "N7 Chi 10 the 1,000 cancels against both bottoms: T/125 to the child grid b"; "N7 Chi 10 the same, down, is 7,720,456,504,063,706, lost -4/7" | case writer and builder |
| f30 | N8 | thin f30: round the inputs of a multiply (multiply_to_places) | decimal_rounding_cases::decimal_rounding_cases -- 2 failing cases, e.g. "N8 Dec 4 0.35 times 0.35 to 1 place, nearest, is 0.1, lost -9/40; rounding "; "N8 Dec 4 1.45 times 1.45 to 1 place, nearest, is 2.1, lost -1/40; inputs ro" | case writer only |
| f37 | R10 | thin f37: name 1 by 0 to 19 places decimal_range (places checked before the divisor) | general_cases::refusal_name_cases -- 2 failing cases, e.g. "R10 Gen 4 1 divided by 0 to 19 places is divide_by_zero, not decimal_range"; "R10 Gen 4 -5.5 divided by 0.00 to 255 places is divide_by_zero, not decimal" | case writer and builder |
| f38 | C3 | thin f38: check a ratio sum's limits before cancelling | ratio_cases::ratio_cases -- 2 failing cases, e.g. "C3 Rat 5 1/2^62 plus 1/2^62 is 1/2^61, cancelled before the limits"; "C3 Rat 5 (2^62+1)/2^62 minus 1/2^62 is 1/1, though 2^124/2^124 before cance" | case writer and builder |
| f52 | H3 | thin f52: a double type named in a source file | no_double_cases::no_double_cases -- 1 failing cases, e.g. "H3 Gen 6 X8 no source file of the part names f32 or f64" | case writer only |

### The eight faults the amended section 5 adds

H3 (a second source file, `lib.rs`; the first is f52), Rnd 1, and six for the ruling.

| Id | Rule | Fault planted | Caught by | Case writer's cases |
|---|---|---|---|---|
| n01 | H3 | a double type named in a source file, in the second place the scan must read (lib.rs) | no_double_cases::no_double_cases -- 1 failing cases, e.g. "H3 Gen 6 X8 no source file of the part names f32 or f64" | case writer only |
| n02 | Rnd 1 | the must_use taken off Rounded | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N3 Rnd 1 a rounding whose `Rounded` is dropped after `?` does not build" | case writer only |
| n03 | R10 (C16) | Length::scale returns its range refusal as working_fault | crossing_cases::one_level_cases, fallback_cases::fallback_cases, fault_sample_cases::no_working_fault_cases and 3 more -- 11 failing cases, e.g. "N7 Chi 13 the same scale by Len 5 is length_range"; "N7 Chi 11 unit to unit, Nearest: made unrounded, scaled and rounded equals " | case writer and builder |
| n04 | R10 (C16) | the double's range refusal returned as working_fault (length_from_bits, 2^53 units) | double_cases::double_cases, fault_sample_cases::no_working_fault_cases, refusal_cases::every_refusal_caused_cases -- 3 failing cases, e.g. "I5 Dbl 4 2^53 units is length_range"; "N2 Gen 7 R10 Dbl 1 refuses with length_range" | case writer and builder |
| n05 | R10 (C16) | angle_from_bits refuses a finite double (whole turns not taken out) | double_cases::double_cases, fault_cases::largest_double_angle_cases, fault_sample_cases::no_working_fault_cases -- 14 failing cases, e.g. "N5 Dbl 4 the double nearest 10^308 in degrees is -64,000,000,000, nothing l"; "N5 Dbl 1 C16 the largest finite double, sign 1, by 1000000000/1 nanodegrees" | case writer and builder |
| n06 | Gen 3 (C16) | Decimal::to_ratio refuses a valid decimal of 18 places as working_fault | fault_cases::refused_for_no_input_cases, fault_sample_cases::no_working_fault_cases, ratio_cases::ratio_cases -- 45 failing cases, e.g. "I6 Rat 7 C16 999999999999999999 with 0 places is Ok as a ratio, never worki"; "I6 Rat 7 C16 -999999999999999999 with 0 places is Ok as a ratio, never work" | case writer and builder |
| n07 | Gen 3 (C16) | ChildSteps::to_length refuses at the end of the range (LIMIT) | child_grid_cases::child_step_cases, fault_cases::refused_for_no_input_cases, fault_sample_cases::no_working_fault_cases -- 8 failing cases, e.g. "N7 Chi 4 the largest count goes up, never refused"; "N7 Chi 4 C16 9007199254740991 child steps to units, Nearest, is Ok, never w" | case writer only |
| n08 | Gen 3 (C16) | Decimal::to_angle refuses a typed 180 degrees as working_fault | decimal_rounding_cases::typed_decimal_cases, fault_cases::angle_never_refused_cases, fault_sample_cases::no_working_fault_cases -- 26 failing cases, e.g. "N5 Dec 7 180 degrees is stored as -180,000,000,000"; "N5 Dec 7 180.0000000005, nearest, is stored as -179,999,999,999, lost +1/2" | case writer and builder |

n03 to n08 are each also caught by the K-Fault cases (`fault_cases`, `fault_sample_cases`):
n05 by `fault_cases::largest_double_angle_cases`, n06 and n07 by
`fault_cases::refused_for_no_input_cases`, n08 by `fault_cases::angle_never_refused_cases`.
n01 and n02 are caught by one case each, the scan and the build-failure case.

### The first 66 faults, planted again against the amended code

All 59 were caught again (all 74 of this part: 58 by the case writer's tests and the builder's
test together, 16 by the case writer's tests alone, none by the builder's test alone, none by
nothing). The 59 are the first round's faults other than the seven above, with the variants
f03b, f10a, f10b and f50b.

| Id | Rule | Fault planted | Caught by | Case writer's cases |
|---|---|---|---|---|
| f01 | N1 | drop the range check on add (Length::plus) | length_cases::length_cases, refusal_cases::every_refusal_caused_cases -- 3 failing cases, e.g. "N1 Len 3 largest plus 1 is length_range"; "H7 Len 3 largest plus largest is length_range" | case writer and builder |
| f02 | N2 | form the length times the top in 64 bits (Length::scale) | crossing_cases::one_level_cases, length_cases::length_scale_cases, rounding_cases::loss_sample_cases -- 9 failing cases, e.g. "N7 Chi 11 unit to unit, Nearest: made unrounded, scaled and rounded equals "; "N7 Chi 11 unit to unit, Down: made unrounded, scaled and rounded equals Chi" | case writer and builder |
| f03 | N3 | halves go toward zero | angle_cases::flip_cases, child_count_cases::unrounded_cases, child_grid_cases::child_step_cases and 12 more -- 43 failing cases, e.g. "N6 Ang 7 1 times -1/2, nearest, is -1, lost -1/2"; "N6 Ang 7 the mirror of it: 1 times 1/2, nearest, is 1, lost +1/2" | case writer and builder |
| f03b | N3 | halves go toward minus infinity | angle_cases::flip_cases, child_count_cases::unrounded_cases, child_grid_cases::child_step_cases and 12 more -- 26 failing cases, e.g. "G1 Dbl 4 1.5, nearest, is 2, lost +1/2"; "G1 Dbl 4 0.5, nearest, is 1: halves go away from zero" | case writer and builder |
| f04 | N3 | halves go toward plus infinity | angle_cases::flip_cases, child_grid_cases::child_step_cases, decimal_rounding_cases::decimal_rounding_cases and 8 more -- 20 failing cases, e.g. "N8 Dec 5 -1.25 to 1 place, nearest, is -1.3, lost -1/2"; "N8 Dec 6 -1 by 8 to 2 places, nearest, is -0.13" | case writer and builder |
| f05 | N3 | lost has the wrong sign when rounding up | angle_cases::flip_cases, cancel_cases::thousand_against_a_large_top_cases, child_count_cases::unrounded_cases and 16 more -- 83 failing cases, e.g. "N5 Dec 7 C16 999999999999999999 with 18 places, by 1000000000/1 nanodegrees"; "N5 Dec 7 C16 999999999999999999 with 18 places, by 1000000000/1 nanodegrees" | case writer and builder |
| f06 | N3 | lost has the wrong sign when rounding down | angle_cases::flip_cases, cancel_cases::thousand_against_a_large_top_cases, child_grid_cases::child_step_cases and 14 more -- 85 failing cases, e.g. "G1 Dbl 4 1.5, down, is 1, lost -1/2"; "G1 Dbl 4 -0.5, nearest, is -1, lost -1/2" | case writer and builder |
| f07 | N3 | a different cause handed back (Length::rounded says typed) | angle_cases::flip_cases, child_count_cases::down_and_up_cases, child_grid_cases::child_step_cases and 7 more -- 131 failing cases, e.g. "N7 Chi 4 C16 9007199254740991 child steps to units, Nearest, is Ok, never w"; "N7 Chi 4 C16 9007199254740991 child steps to units, Down, is Ok, never work" | case writer and builder |
| f08 | N4 | skip the cancelling (lowest_terms divides by 1) | child_count_cases::down_and_up_cases, child_grid_cases::child_step_cases, crossing_cases::one_level_cases and 14 more -- 154 failing cases, e.g. "N5 Dec 7 C16 999999999999999999 with 18 places, by 1000000000/1 nanodegrees"; "N5 Dec 7 C16 999999999999999999 with 18 places, by 1000000000/1 nanodegrees" | case writer and builder |
| f09 | N4 | let a zero bottom through | fault_sample_cases::no_working_fault_cases, general_cases::refusal_name_cases, ratio_cases::ratio_cases and 1 more -- 23 failing cases, e.g. "R10 Gen 4 i64::MIN over 0 is zero_bottom, not ratio_range"; "N4 Rat 2 5/0 is zero_bottom" | case writer and builder |
| f10 | N4 | refuse a product that would fit (multiply cancels neither pair) | ratio_cases::ratio_cases -- 5 failing cases, e.g. "N4 Rat 3 (2^63-1)/1 times 1/(2^63-1) is 1/1"; "N4 Rat 1 N4 Rat 3 (2^63-1)/1 times 1/(2^63-1) is 1/1: sign on the top, bott" | case writer and builder |
| f10a | N4 | multiply does not cancel the first pair only | ratio_cases::ratio_cases -- 5 failing cases, e.g. "N4 Rat 3 (2^63-1)/1 times 1/(2^63-1) is 1/1"; "N4 Rat 1 N4 Rat 3 (2^63-1)/1 times 1/(2^63-1) is 1/1: sign on the top, bott" | case writer and builder |
| f10b | N4 | multiply does not cancel the second pair only | ratio_cases::ratio_cases -- 4 failing cases, e.g. "N4 Rat 3 (2^63-1)/2 times 4/(2^63-1) fits once cancelled: 2/1"; "N4 Rat 1 N4 Rat 3 (2^63-1)/2 times 4/(2^63-1) fits once cancelled: 2/1: sig" | case writer and builder |
| f11 | N5 | take 180,000,000,000 by Ang 2 | angle_cases::angle_cases, refusal_cases::every_refusal_caused_cases -- 2 failing cases, e.g. "N5 Ang 2 180,000,000,000 is angle_range"; "N2 Gen 7 R10 Ang 2 refuses with angle_range" | case writer and builder |
| f12 | N5 | take 90,000,000,000 as a skew | angle_cases::skew_cases, decimal_rounding_cases::typed_decimal_cases, double_cases::double_cases and 1 more -- 10 failing cases, e.g. "N5 Dec 7 skew 89.9999999995, nearest, is skew_range"; "N5 Dec 7 skew 89.9999999995, up, is skew_range" | case writer and builder |
| f13 | N5 | bring a rounded angle into range before rounding (to_angle) | decimal_rounding_cases::typed_decimal_cases -- 2 failing cases, e.g. "N5 Dec 7 180.0000000005, nearest, is stored as -179,999,999,999, lost +1/2"; "N5 Dec 7 -180.0000000005, nearest, is stored as 179,999,999,999, lost -1/2" | case writer and builder |
| f14 | N5 | count an angle's loss from the stored count (to_angle) | decimal_rounding_cases::typed_decimal_cases, fault_cases::angle_never_refused_cases -- 25 failing cases, e.g. "N5 Dec 7 180 degrees is stored as -180,000,000,000"; "N5 Dec 7 180.0000000005, nearest, is stored as -179,999,999,999, lost +1/2" | case writer and builder |
| f15 | N5 | check a skew's range before rounding (to_skew) | decimal_rounding_cases::typed_decimal_cases -- 2 failing cases, e.g. "N5 Dec 7 skew 89.9999999995, down, is 89,999,999,999, lost -1/2"; "N5 Dec 7 skew -89.9999999995, up, is -89,999,999,999, lost +1/2" | case writer and builder |
| f16 | N6 | send (x, y) to (y, -x) on One | placement_cases::one_level_check_cases, repeat_cases::repeated_turn_cases, turn_cases::quarter_turn_cases and 1 more -- 15 failing cases, e.g. "N6 X10 400 quarter turns from (9, 10) end there; the first three are (-10, "; "N6 Ang 6 One turns (9, 10) of lengths to (-10, 9)" | case writer and builder |
| f17 | N6 | do nothing on One | placement_cases::one_level_check_cases, repeat_cases::repeated_turn_cases, turn_cases::quarter_turn_cases and 1 more -- 15 failing cases, e.g. "N6 X10 400 quarter turns from (9, 10) end there; the first three are (-10, "; "N6 Ang 6 One turns (9, 10) of lengths to (-10, 9)" | case writer and builder |
| f18 | N7 | round to units before scaling (ChildSteps::scale_to_length) | child_grid_cases::child_step_cases, crossing_cases::one_level_cases, placement_cases::one_level_check_cases and 2 more -- 13 failing cases, e.g. "N7 Chi 6 child to unit: 1 child step times 1/3 is 0, lost -1/3,000 unit"; "N7 Chi 6 child to unit: the largest count times 1,000/1 is the largest leng" | case writer and builder |
| f19 | N7 | go down by 1,024 (Length::to_child_steps only) | child_count_cases::child_count_cases, child_count_cases::down_and_up_cases -- 7 failing cases, e.g. "N7 Chi 3 X9 9,007,199,254,740 units go down to 9,007,199,254,740,000 child "; "N7 Chi 3 X9 -9,007,199,254,740 units go down to -9,007,199,254,740,000" | case writer and builder |
| f20 | N7 | wrap past the limit going down (Length::to_child_steps) | child_count_cases::child_count_cases, refusal_cases::every_refusal_caused_cases -- 4 failing cases, e.g. "N7 Chi 3 X9 9,007,199,254,741 units is child_step_range"; "N7 Chi 3 X9 -9,007,199,254,741 units is child_step_range" | case writer and builder |
| f21 | N7 | round inside the scale of Chi 10 | cancel_cases::thousand_against_a_large_top_cases, child_count_cases::unrounded_cases, crossing_cases::one_level_cases and 6 more -- 43 failing cases, e.g. "N7 Chi 11 the origin is added after the rounding: 7/2 rounds to 4, lost +1/"; "N7 Chi 13 Rnd 4 L12 at the limit: nearest 1, its doubled remainder past 2^1" | case writer and builder |
| f22 | N7 | let a step through whose result does not fit (plus saturates) | fallback_cases::fallback_cases -- 2 failing cases, e.g. "N7 Chi 10 at the limit, the count +2 added is unrounded_range"; "N7 Chi 13 a failed add: adding 2 is unrounded_range though the level's resu" | case writer and builder |
| f23 | N7 | refuse a step that fits: origin times bottom in the add | fallback_cases::fallback_cases -- 2 failing cases, e.g. "N7 Chi 10 at the limit, the count -2 added fits though 2 times the bottom d"; "N7 Chi 10 at the limit, the count -2 added, nearest, is -1" | case writer and builder |
| f25 | N7 | leave an unrounded count out of lowest terms (cancel does nothing) | cancel_cases::thousand_against_a_large_top_cases, fallback_cases::fallback_cases, repeat_cases::chain_cases -- 6 failing cases, e.g. "N7 Chi 10 the 1,000 cancels against both bottoms: T/125 to the child grid b"; "N7 Chi 10 the same, down, is 7,720,456,504,063,706, lost -4/7" | case writer and builder |
| f26 | N7 | round by doubling the remainder (128 bits) | fallback_cases::fallback_cases, fault_sample_cases::no_working_fault_cases -- 7 failing cases, e.g. "N7 Chi 13 Rnd 4 L12 at the limit: nearest 1, its doubled remainder past 2^1"; "N7 Chi 10 at the limit, the count -2 added, nearest, is -1" | case writer and builder |
| f27 | N7 | check a rounded local distance's range before the origin (UnroundedLength::round) | child_count_cases::unrounded_cases, fallback_cases::fallback_cases -- 2 failing cases, e.g. "N7 Chi 13 a local distance past the range: the place is the largest length"; "N7 Chi 10 an add does not check a count's range: the largest plus the large" | case writer and builder |
| f28 | N8 | strip trailing zeros (Decimal::from_wide) | decimal_cases::decimal_compare_cases, decimal_cases::decimal_exact_cases, decimal_cases::decimal_making_cases and 2 more -- 21 failing cases, e.g. "N8 Dec 2 L31 1.20 is not the same value as 1.2"; "N8 Dec 2 0, 0.0 and 0.00 are three values" | case writer and builder |
| f29 | N8 | carry the smaller count of places on add | decimal_cases::decimal_exact_cases -- 4 failing cases, e.g. "N8 Dec 3 1.20 plus 1.2 is 2.40"; "N8 Dec 3 1.20 minus 1.2 is 0.00" | case writer and builder |
| f31 | N8 | refuse a product whose rounded result fits | decimal_rounding_cases::decimal_rounding_cases -- 2 failing cases, e.g. "N8 Dec 4 123456789.123456789 times 2.000000001 to 9 places, nearest"; "N8 Dec 4 0.0000000001 squared to 18 places, nearest, is 0, lost -1/100" | case writer and builder |
| f32 | N8 | let a quotient of 19 digits through | decimal_cases::decimal_exact_cases, decimal_cases::decimal_making_cases, refusal_cases::every_refusal_caused_cases -- 4 failing cases, e.g. "N8 Dec 3 18 nines minus -1 is decimal_range"; "N8 Dec 1 10^18 is decimal_range" | case writer and builder |
| f33 | G1 | store a sum of angles out of range | angle_cases::angle_cases, repeat_cases::repeated_turn_cases -- 6 failing cases, e.g. "G1 Ang 4 179,999,999,999 plus 1 is -180,000,000,000"; "G1 Ang 4 170 degrees plus 170 degrees is -20 degrees" | case writer and builder |
| f34 | H5 | let an out-of-range whole number become a length (Length::new) | fault_sample_cases::no_working_fault_cases, length_cases::length_cases, refusal_cases::every_refusal_caused_cases -- 13 failing cases, e.g. "H5 Len 2 one past the largest is length_range"; "H5 Len 2 one past the smallest is length_range" | case writer and builder |
| f35 | H7 | hand back the largest length for a sum out of range | length_cases::length_cases, refusal_cases::every_refusal_caused_cases -- 3 failing cases, e.g. "N1 Len 3 largest plus 1 is length_range"; "H7 Len 3 largest plus largest is length_range" | case writer and builder |
| f36 | R10 | refuse under the wrong fixed name (length range as child_step_range) | child_count_cases::unrounded_cases, child_grid_cases::child_step_cases, decimal_rounding_cases::typed_decimal_cases and 6 more -- 25 failing cases, e.g. "I5 Dbl 4 2^53 units is length_range"; "N7 Chi 13 the same scale by Len 5 is length_range" | case writer and builder |
| f39 | I4 | turn the ratio over in Len 6 (Length::scale) | angle_cases::flip_cases, child_grid_cases::child_step_cases, crossing_cases::one_level_cases and 9 more -- 51 failing cases, e.g. "N6 Ang 7 a pure flip: 9 times -1/1 is -9, nothing lost"; "N6 Ang 7 1 times -1/2, nearest, is -1, lost -1/2" | case writer and builder |
| f40 | I6 | 1.20 and 1.2 different ratios (to_ratio ignores places beyond the first) | fault_cases::refused_for_no_input_cases, ratio_cases::ratio_cases -- 37 failing cases, e.g. "I6 Rat 7 C16 999999999999999999 with 2 places is Ok as a ratio, never worki"; "I6 Rat 7 C16 -999999999999999999 with 2 places is Ok as a ratio, never work" | case writer and builder |
| f41 | Rnd 4 | double the remainder in 64 bits | crossing_cases::one_level_cases, double_cases::double_cases, fallback_cases::fallback_cases and 1 more -- 16 failing cases, e.g. "N3 Dbl 4 2^-126 unit, nearest, is 0, lost -1/2^126, still a fraction"; "I5 Dbl 4 the test is on the reduced bottom: 2^-127 times 2/1 is 0, lost -1/" | case writer and builder |
| f42 | X9 | go down and up by 1,024 (the grid constant) | cancel_cases::thousand_against_a_large_top_cases, child_count_cases::child_count_cases, child_count_cases::down_and_up_cases and 8 more -- 75 failing cases, e.g. "N7 Chi 10 the 1,000 cancels against both bottoms: T/125 to the child grid b"; "N7 Chi 10 the same, down, is 7,720,456,504,063,706, lost -4/7" | case writer and builder |
| f43 | X10 | bring an angle sum back one step too far | angle_cases::angle_cases, decimal_rounding_cases::typed_decimal_cases, double_cases::double_cases and 1 more -- 10 failing cases, e.g. "N5 Dec 7 180 degrees is stored as -180,000,000,000"; "N5 Dec 7 180.0000000005, down, is stored as -180,000,000,000, lost -1/2" | case writer and builder |
| f44 | G1 | the double: halves to even | double_cases::double_cases -- 3 failing cases, e.g. "G1 Dbl 4 0.5, nearest, is 1: halves go away from zero"; "G1 Dbl 4 2.5, nearest, is 3, not the even 2" | case writer and builder |
| f45 | T4 | take a not-a-number's bits as zero | double_cases::not_finite_cases, general_cases::refusal_name_cases, refusal_cases::every_refusal_caused_cases -- 6 failing cases, e.g. "T4 Dbl 2 an infinity times 0/1 is not_finite in all four functions"; "T4 Dbl 2 minus an infinity times 0/1 is not_finite in all four functions" | case writer and builder |
| f46 | T4 | read an exponent of 0 as an ordinary exponent with the implied one | double_cases::double_cases, double_cases::not_finite_cases -- 5 failing cases, e.g. "G1 Dbl 2 minus zero is 0, nothing lost, in all four functions"; "G1 Dbl 2 minus zero is 0, nothing lost" | case writer and builder |
| f47 | I5 | stop a huge double at the largest length (length_from_bits) | double_cases::double_cases, refusal_cases::every_refusal_caused_cases -- 2 failing cases, e.g. "I5 Dbl 4 2^53 units is length_range"; "N2 Gen 7 R10 Dbl 1 refuses with length_range" | case writer and builder |
| f48 | I5 | report nothing lost for the double 0.1 | double_cases::double_cases -- 15 failing cases, e.g. "G1 Dbl 4 1.5, nearest, is 2, lost +1/2"; "G1 Dbl 4 1.5, down, is 1, lost -1/2" | case writer and builder |
| f49 | I5 | just_below where almost_step_above is due | double_cases::double_cases -- 3 failing cases, e.g. "I5 Dbl 3 2^-127 unit, up, is 1, almost_step_above"; "T4 Dbl 2 the smallest double, up, is 1, almost_step_above" | case writer and builder |
| f50b | I5 | a mark by the bottom before it is reduced (powers of two not cancelled) | double_cases::double_cases -- 7 failing cases, e.g. "N3 Dbl 4 2^-126 unit, nearest, is 0, lost -1/2^126, still a fraction"; "I5 Dbl 4 the test is on the reduced bottom: 2^-127 times 2/1 is 0, lost -1/" | case writer and builder |
| f51 | I5 | a mark's side from the double's sign | double_cases::double_cases -- 3 failing cases, e.g. "I5 Dbl 4 the mark goes by the product: 2^-127 times -1/1, nearest, is 0, ju"; "I5 Dbl 4 2^-127 times -1/1, up, is 0, just_above" | case writer and builder |
| f53 | N7 decision 10 | a length plus child steps builds | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N7 decision 10 a length plus child steps does not build" | case writer only |
| f54 | N7 decision 10 | a length compared with child steps builds | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N7 decision 10 a length compared with child steps does not build" | case writer only |
| f55 | N7 decision 10 | an unrounded child-step count rounded with a length origin builds | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N7 decision 10 an unrounded child-step count rounded with a length origin d" | case writer only |
| f56 | N5 Skw 1 | an angle plus a skew builds | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N5 Skw 1 an angle plus a skew does not build" | case writer only |
| f57 | N1 Gen 2 | a length written as a struct literal builds | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N1 Gen 2 a length written as a struct literal does not build" | case writer only |
| f58 | N3 Gen 2 | an exact loss written as a struct literal builds | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N3 Gen 2 an exact loss written as a struct literal does not build" | case writer only |
| f59 | N7 Chi 9 | two unrounded counts compared builds | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N7 Chi 9 two unrounded counts compared do not build" | case writer only |
| f60 | N3 Rnd 1 | a rounding whose whole result is dropped builds (must_use removed) | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N3 Rnd 1 a rounding whose `Rounded` is dropped after `?` does not build" | case writer only |
| f61 | N7 Chi 9 | an unrounded count's field read builds | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N7 Chi 9 an unrounded count's field read does not build" | case writer only |

### Branches no input reaches, changed (step 4)

In 24 of the 27 functions that return `working_fault`, the branch was changed to a plausible
value or to another refusal's name. Expected result: nothing catches it, because no input
reaches the branch. All 24 built and all 50 tests passed on each. This is what the cases cannot
guard.

| Id | Rule | Fault planted | Caught by | Case writer's cases |
|---|---|---|---|---|
| u01 | unreachable | Division::lowest_terms: bottom not above zero returns the division as it is instead of working_fault | nothing caught it | - |
| u02 | unreachable | Division::round: bottom not above zero named divide_by_zero | nothing caught it | - |
| u03 | unreachable | common_factor: a factor that does not fit becomes 1 | nothing caught it | - |
| u04 | unreachable | with_sign: a failed negation named ratio_range | nothing caught it | - |
| u05 | unreachable | Ratio::multiply: a failed product named ratio_range | nothing caught it | - |
| u06 | unreachable | Ratio::plus: a failed sum of cross products becomes 0 | nothing caught it | - |
| u07 | unreachable | Length::plus: a failed sum becomes 0 | nothing caught it | - |
| u08 | unreachable | ChildSteps::minus: a failed difference named child_step_range | nothing caught it | - |
| u09 | unreachable | Length::scale_to_child_steps: a failed product named child_step_range | nothing caught it | - |
| u10 | unreachable | Length::to_child_steps: a failed product becomes 0 | nothing caught it | - |
| u11 | unreachable | ChildSteps::scale_to_length: a failed bottom named length_range | nothing caught it | - |
| u12 | unreachable | ChildSteps::to_length: any refusal of the rounding passed on under its own name | nothing caught it | - |
| u13 | unreachable | Angle::from_wide: a count that does not fit becomes 0 | nothing caught it | - |
| u14 | unreachable | Decimal::plus: a failed sum becomes 0 | nothing caught it | - |
| u15 | unreachable | Decimal::multiply: a failed sum of places named decimal_range | nothing caught it | - |
| u16 | unreachable | Decimal::to_ratio: a refused Ratio::new becomes the ratio 0/1 | nothing caught it | - |
| u17 | unreachable | Decimal::times_measure: ten to the places failing named decimal_range | nothing caught it | - |
| u18 | unreachable | recounted: the power of ten on the bottom failing named decimal_range | nothing caught it | - |
| u19 | unreachable | fraction cancel: a failed division of the top gives the top back | nothing caught it | - |
| u20 | unreachable | Fraction::scale: the top's size failing named unrounded_range | nothing caught it | - |
| u21 | unreachable | Measured::new: the whole number times the top failing named length_range | nothing caught it | - |
| u22 | unreachable | without_whole_turns: the turn's worth failing named angle_range | nothing caught it | - |
| u23 | unreachable | with_power_on_bottom: the twos left failing gives 0 | nothing caught it | - |
| u24 | unreachable | angle_from_bits: a count too large after whole turns named angle_range | nothing caught it | - |

Of the 27 functions, 24 are in the table. Three were not tried with a changed branch:
`Length::minus`, `ChildSteps::plus` (both the twins of a function that was) and the unreachable
lines of `Fraction::plus`. `ChildSteps::plus` and `Fraction::plus` were tried the other way
(o02, o07).

### The opposite: a reachable path made to return `working_fault`

Fourteen faults in 14 operations. Each was caught.

| Id | Rule | Fault planted | Caught by | Case writer's cases |
|---|---|---|---|---|
| o01 | reachable | Length::plus: a sum out of range returned as working_fault | fault_sample_cases::no_working_fault_cases, length_cases::length_cases, refusal_cases::every_refusal_caused_cases -- 4 failing cases, e.g. "N1 Len 3 largest plus 1 is length_range"; "H7 Len 3 largest plus largest is length_range" | case writer and builder |
| o02 | reachable | ChildSteps::plus: a sum out of range returned as working_fault | child_count_cases::child_count_cases, fault_sample_cases::no_working_fault_cases -- 2 failing cases, e.g. "N7 Chi 2 the largest plus 1 is child_step_range"; "R10 Gen 3 C16 X8 ChildSteps::plus returns working_fault for none of 1524 in" | case writer only |
| o03 | reachable | Decimal::plus: a sum past 18 digits returned as working_fault | decimal_cases::decimal_exact_cases, fault_sample_cases::no_working_fault_cases, refusal_cases::every_refusal_caused_cases -- 5 failing cases, e.g. "N8 Dec 3 0.1 plus 18 nines is decimal_range"; "N8 Dec 3 18 nines minus -1 is decimal_range" | case writer and builder |
| o04 | reachable | Decimal::multiply: a product past 18 digits returned as working_fault | decimal_cases::decimal_exact_cases, fault_sample_cases::no_working_fault_cases, refusal_cases::every_refusal_caused_cases -- 5 failing cases, e.g. "N8 Dec 4 exact: 0 with 18 places times 0.0 is decimal_range"; "N8 Dec 4 exact: 123456789.123456789 times 2.000000001 is decimal_range" | case writer and builder |
| o05 | reachable | Ratio::multiply: a product past the limits returned as working_fault | fault_sample_cases::no_working_fault_cases, ratio_cases::ratio_cases, refusal_cases::every_refusal_caused_cases -- 4 failing cases, e.g. "N4 Rat 3 (2^63-1)/1 times 2/1 is ratio_range"; "N4 Rat 3 1/(2^63-1) times 1/2 is ratio_range" | case writer and builder |
| o06 | reachable | Ratio::plus: a sum past the limits returned as working_fault | fault_sample_cases::no_working_fault_cases, ratio_cases::ratio_cases, refusal_cases::every_refusal_caused_cases -- 5 failing cases, e.g. "C3 Rat 5 1/(2^63-1) plus 1/(2^63-2) is ratio_range"; "C3 Rat 5 (2^63-1)/1 plus 1/1 is ratio_range" | case writer and builder |
| o07 | reachable | Fraction::plus: a top past the limit returned as working_fault | fallback_cases::fallback_cases -- 2 failing cases, e.g. "N7 Chi 10 at the limit, the count +2 added is unrounded_range"; "N7 Chi 13 a failed add: adding 2 is unrounded_range though the level's resu" | case writer and builder |
| o08 | reachable | Fraction product: a bottom or top past the limit returned as working_fault | fallback_cases::fallback_cases, fault_sample_cases::no_working_fault_cases, refusal_cases::every_refusal_caused_cases -- 11 failing cases, e.g. "N7 Chi 13 the fallback: the second scale is unrounded_range; 1,997 with wor"; "N7 Chi 13 two fallbacks: three losses handed on, in order" | case writer and builder |
| o09 | reachable | recounted: a top past 18 digits returned as working_fault | fault_sample_cases::no_working_fault_cases -- 3 failing cases, e.g. "R10 Gen 3 C16 X8 Decimal::multiply_to_places returns working_fault for none"; "R10 Gen 3 C16 X8 Decimal::to_places returns working_fault for none of 1524 " | case writer only |
| o10 | reachable | Length::to_child_steps: a count past the child grid returned as working_fault | child_count_cases::child_count_cases, fault_sample_cases::no_working_fault_cases, refusal_cases::every_refusal_caused_cases -- 5 failing cases, e.g. "N7 Chi 3 X9 9,007,199,254,741 units is child_step_range"; "N7 Chi 3 X9 -9,007,199,254,741 units is child_step_range" | case writer and builder |
| o11 | reachable | Measured::round: a double too large for any result returned as working_fault | double_cases::double_cases, fault_sample_cases::no_working_fault_cases -- 4 failing cases, e.g. "I5 Dbl 4 the double nearest 10^308 is length_range, not the largest length"; "R10 Gen 3 C16 X8 length_from_bits returns working_fault for none of 1524 in" | case writer and builder |
| o12 | reachable | ChildSteps::scale_to_length: a length out of range returned as working_fault | child_grid_cases::child_step_cases, crossing_cases::one_level_cases, fault_sample_cases::no_working_fault_cases and 1 more -- 6 failing cases, e.g. "N7 Chi 6 child to unit: the largest count times 2,000/1 is length_range"; "N7 Chi 11 child to unit, Nearest: made unrounded, scaled and rounded equals" | case writer and builder |
| o13 | reachable | Decimal::multiply_to_places: a range refusal returned as working_fault | decimal_rounding_cases::decimal_rounding_cases, fault_sample_cases::no_working_fault_cases -- 3 failing cases, e.g. "N8 Dec 4 to 19 places is decimal_range"; "N8 Dec 4 18 nines times 10 to no places is decimal_range" | case writer and builder |
| o14 | reachable | Fraction::scale: a count past the limit returned as working_fault (UnroundedLength::scale) | fault_sample_cases::no_working_fault_cases -- 1 failing cases, e.g. "R10 Gen 3 C16 X8 UnroundedLength::scale returns working_fault for none of 1" | case writer only |

Every one is caught by a case writer's test; o02, o09 and o14 only by the K-Fault test
`fault_sample_cases::no_working_fault_cases` (it names the operation that returned
`working_fault`), and the others by that test and by ordinary range cases together.

### Automatic planting again

Command, from the copy's root, over the whole crate (no shard, no file limit):

    cargo mutants -p verity-numbers --test-tool nextest --output target --no-shuffle

- Planted: 290. Caught: 87. Missed: 7. Unviable: 196. Timed out: 0.
- Time: 239 s by the clock (start 1796954155, end 1796954394, seconds since 1970). The first
  round took 272 s for 349 faults; the Deep gate's budget stays 180 s, so this run is 59 s over.
  The cargo-mutants line for each fault was "1s build + 0s test".
- Missed on a `working_fault` line: 0 of 7. Checked by reading the line each one sits on. Of
  the 290 faults, 12 sit on lines with `working_fault` or the local `fault`, all 12 unviable
  (they would not build); none was caught or missed there. cargo-mutants therefore plants
  nothing runnable on those lines, and the 24 hand-planted faults above are the only record of
  what they hide.

Every missed fault, with its meaning:

| File and line | Fault | What it means |
|---|---|---|
| bits.rs:128:13 | delete field is_below_zero from struct Measured expression in without_whole_turns | Equivalent. `..self` supplies the field; it differs only when the reduced top is 0, and `worth` answers 0/1 for a top of 0 before the sign is read. The same fault as the first round's bits.rs:111. |
| bits.rs:159:30 | replace < with <= in Measured::worth (`self.power < 0`) | Equivalent. At a power of 0 the twos on the bottom are 2^0, so the bottom route gives the same value as the top route, and rounding reduces it. New code, not in the first round's list. |
| fraction.rs:71:57 | replace > with >= in Fraction::plus (`above_floor > 0`) | Equivalent. With a remainder of 0 the step moved gives the same size and sign. |
| fraction.rs:103:26 | replace \|\| with && in Fraction::scale (`self.top == 0 \|\| ratio.top() == 0`) | Equivalent as seen from outside. A zero top still comes out as 0/1 after the cancelling. |
| fraction.rs:106:39 | replace < with <= in Fraction::scale (`self.top < 0`) | Unreachable. A top of 0 has returned above. |
| fraction.rs:106:60 | replace < with <= in Fraction::scale (`ratio.top() < 0`) | Unreachable. A ratio top of 0 has returned above. |
| working.rs:87:45 | replace > with >= in Division::round (`Ordering::Equal => self.top > 0`) | Unreachable. An exact half needs a remainder above 0, so the top is never 0 there. |

The first round's `decimal.rs` (`tens < 0`) and `working.rs` (`bottom < 0` in `lowest_terms`)
faults are gone: the code they sat in was rewritten. None of the 7 is a hole in the cases.

### Holes (second round)

Closed since the first round:

- **f24** (N7, Chi 10 and the bounded method of 3.1): closed. A top above about 2^117 on a step
  to the child grid is now met by `cancel_cases::thousand_against_a_large_top_cases`.
- **f50** (I5, Dbl 4 "the test is on the bottom in lowest terms"): closed, by the odd-factor
  cases in `double_cases`.
- **f24b, f30, f37, f38** (thin): closed, each now fails two or more cases.

Still open:

- **f52 and n01** (H3, Gen 6): one failing case guards each (`no_double_cases`, the scan of
  `src`). A double type named in any source file is caught, but by that one case; it is a scan,
  not a set of cases, so this is thin by form. A bare floating-point literal such as `1.5` is
  not looked for (the first round's case-writer note 8.3), and was not planted.
- No fault of the 74 went uncaught. None was caught only by the builder's test.

What no case can guard (the owner's ruling C16, item C22, made concrete): the 24
`working_fault` branches of the table above. Each can be changed to a made-up value or to
another refusal's name with all 50 tests passing, and cargo-mutants plants nothing runnable on
those lines. What guards them is the bound written in each function's comment and a reader. The
cases do guard the other direction: all 14 faults that make a reachable path return
`working_fault` were caught, by the K-Fault test and by range cases.

After the last fault the copy was run again:
`Summary [   0.589s] 50 tests run: 50 passed, 0 skipped`.

## Third round, 2026-12-10, after the review

Planted in a new throwaway copy (`faults3`) of the joined work after the other model family's
review: 54 tests, about 1,720 cases with the builder's, `working_fault` on 52 lines in 28
functions. Nothing was committed. This proposes; the gate decides. Nothing here says the cases
are sufficient.

Starting point, before any change: `cargo nextest run -p verity-numbers --no-fail-fast` gave
`Summary [   0.516s] 54 tests run: 54 passed, 0 skipped`. After the last fault the same command
was run again (last line of this section).

Method as before: each fault is one exact text replacement written by hand, applied by a script,
run, the bytes put back, and the SHA-256 of every changed file checked after each fault. Two
faults of this round change a test file (c11, c12); the script restores it the same way. The
review's own three builds were not available to me; each is my reading of the description given.

### 1. The review's three changed builds

| Id | Rule | Fault planted | Caught by | Case writer's cases |
|---|---|---|---|---|
| r1 | review (a) | Ratio::multiply returns working_fault for (2^63-1)/1 times 1/2 | fault_sample_cases::no_working_fault_cases -- 1 failing cases, e.g. "R10 Gen 3 C16 X8 Ratio::multiply returns working_fault for none of 1561 inp" | case writer only |
| r2 | review (b) | skew_from_bits first range-checks the nearest result | double_limit_cases::double_across_the_limit_cases -- 4 failing cases, e.g. "N5 Dbl 1 Dec 7 89,999,999,999.5 nanodegrees of skew, down, is 89,999,999,99"; "N5 Dbl 1 Dec 7 -89,999,999,999.5 nanodegrees of skew, up, is -89,999,999,99" | case writer only |
| r3 | review (c) | the unrounded count's fields made public (UnroundedLength::place, Fraction and its fields) | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N7 Chi 9 Gen 2 an unrounded length written by struct update does not build:" | case writer only |

### 2. The checkers' own plants

c01 to c04 are doubles in code that is not arithmetic (a comparison, an exponent form, a
constant, a constant with arithmetic). c05 and c06 are the sibling of the review's (b) for a
length and a count of child steps from a double. c07 to c10 are private fields made public. c11
and c12 are mistake crates changed to fail for another reason.

| Id | Rule | Fault planted | Caught by | Case writer's cases |
|---|---|---|---|---|
| c01 | checker (6a) | a double only compared, in a used function (Ratio::top) | no_double_cases::no_double_cases -- 1 failing cases, e.g. "H3 Gen 6 X8 no source file of the part holds a double literal written without [name cut short]" | case writer only |
| c02 | checker (6a) | a double written with an exponent, only compared (Ratio::top) | no_double_cases::no_double_cases -- 1 failing cases, e.g. "H3 Gen 6 X8 no source file of the part holds a double literal written without [name cut short]" | case writer only |
| c03 | checker (6a) | a constant `const IS_ABOVE: bool = 1.5 > 2.0;` used in Skew::count | no_double_cases::no_double_cases -- 1 failing cases, e.g. "H3 Gen 6 X8 no source file of the part holds a double literal written without [name cut short]" | case writer only |
| c04 | checker (6a) | the same constant with arithmetic: `1.5 * 2.0 > 2.0` | no_double_cases::no_double_cases -- 1 failing cases, e.g. "H3 Gen 6 X8 no source file of the part holds a double literal written without [name cut short]" | case writer only |
| c05 | checker (2) | length_from_bits first range-checks the nearest result (sibling of r2) | double_limit_cases::double_across_the_limit_cases -- 2 failing cases, e.g. "N1 Dbl 1 (2^54-1)/3 times 3/2 is the largest length and a half: down is the"; "N1 Dbl 1 minus the largest length and a half, up, is the smallest length, l" | case writer only |
| c06 | checker (2) | child_steps_from_bits first range-checks the nearest result | double_limit_cases::double_across_the_limit_cases -- 2 failing cases, e.g. "N7 Dbl 1 the largest count of child steps and a half, down, is the largest "; "N7 Dbl 1 minus the largest count and a half, up, is the smallest count, los" | case writer only |
| c07 | checker (3) | a private field of Length made public | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N1 Gen 2 a length written by struct update does not build: a field is priva" | case writer only |
| c08 | checker (3) | both private fields of ExactLoss made public | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N3 Gen 2 an exact loss written by struct update does not build: a field is " | case writer only |
| c09 | checker (3) | the private field of Angle made public | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N5 Gen 2 an angle written by struct update does not build: a field is priva" | case writer only |
| c10 | checker (3) | only one of ExactLoss's two fields made public (the struct-update probe needs all) | nothing caught it | - |
| c11 | checker (3) | a mistake crate fails for another reason (a misspelt type, not a private field) | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N1 Gen 2 a length written by struct update does not build: a field is priva" | case writer only |
| c12 | checker (3) | a mixing mistake fails for another reason (a misspelt item, not mismatched types) | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N7 decision 10 a length plus child steps does not build, for mismatched typ" | case writer only |

c11 and c12: the harness now says what it saw. For c11 the failing case reads "got (true, true,
["length_rebuilt\\src\\lib.rs:14:30: error[E0422]: cannot find struct, variant or union type
`Len-th` (a planted misspelling of the type) in this scope"]), want (true, true, [])": it fails,
and shows the compiler's own line
that does not hold "private". A mistake that fails for a different reason is reported, not
passed.

c10 is the one thing nothing caught: `ExactLoss` with only `top` public. The probe is
`T { ..value }`, which builds only when every field is public, so a type with two fields, one of
them public, passes. The same holds for `Ratio` and `Decimal` (two fields each); a type with one
field (`Length`, `ChildSteps`, `Angle`, `Skew`) has no such gap.

### 3. The whole hand table again (the 74 of round two)

Replacement text kept as it was for 71 and re-derived for 3: f14 and f48 (`ExactLoss::new` now
returns a `Result`, so each takes a `?` and f14's `lowest_terms` call moved inside it) and f29
(the places on an add are now read through `digits_beside`; the fault is planted on the places
the sum is made with). All 74 built.

Result: 73 caught, 1 not caught, which is a regression and is named plainly:

- **f61 (N7 Chi 9): nothing caught it.** In round two it was caught by the build-failure
  mistake "an unrounded count's field read" (`UnroundedLength::new(..).top`). That mistake is
  gone; the case writer replaced it with a struct-update probe (`UnroundedLength { ..x }`),
  which builds only if every field is public. f61 puts a public `top` on a type reached through
  `Deref` and leaves the private field private, so the probe still fails, for the right reason.
  The review's (c), made public as a field, is caught (r3). What is left unguarded is an
  accessor that reads an unrounded count back while the field stays private: Chi 9 ("nothing
  compares two or reads one back").

No other fault of the 74 lost a catch: none is caught by fewer failing cases than in round two
and none is caught by the builder's test alone. Counts: 58 caught by case writer's tests and
the builder's test together, 15 by case writer's tests only, 1 by nothing (f61).

| Id | Rule | Fault planted | Caught by | Case writer's cases |
|---|---|---|---|---|
| f24 | N7 | hole f24: the 1,000 multiplied into the count's top before cancelling (scale) | cancel_cases::thousand_against_a_large_top_cases -- 4 failing cases, e.g. "N7 Chi 10 the 1,000 cancels against both bottoms: T/125 to the child grid b"; "N7 Chi 10 the same, down, is 7,720,456,504,063,706, lost -4/7" | case writer only |
| f24b | N7 | thin f24b: the 1,000 multiplied before cancelling (tops formed whole, cancelled after) | cancel_cases::thousand_against_a_large_top_cases, fallback_cases::fallback_cases -- 5 failing cases, e.g. "N7 Chi 13 the 1,000 cancels: it fits, nearest 36,028,797,027,647 child step"; "N7 Chi 10 the 1,000 cancels against both bottoms: T/125 to the child grid b" | case writer and builder |
| f30 | N8 | thin f30: round the inputs of a multiply (multiply_to_places) | decimal_rounding_cases::decimal_rounding_cases -- 2 failing cases, e.g. "N8 Dec 4 0.35 times 0.35 to 1 place, nearest, is 0.1, lost -9/40; rounding "; "N8 Dec 4 1.45 times 1.45 to 1 place, nearest, is 2.1, lost -1/40; inputs ro" | case writer only |
| f37 | R10 | thin f37: name 1 by 0 to 19 places decimal_range (places checked before the divisor) | general_cases::refusal_name_cases -- 2 failing cases, e.g. "R10 Gen 4 1 divided by 0 to 19 places is divide_by_zero, not decimal_range"; "R10 Gen 4 -5.5 divided by 0.00 to 255 places is divide_by_zero, not decimal" | case writer and builder |
| f38 | C3 | thin f38: check a ratio sum's limits before cancelling | ratio_cases::ratio_cases -- 2 failing cases, e.g. "C3 Rat 5 1/2^62 plus 1/2^62 is 1/2^61, cancelled before the limits"; "C3 Rat 5 (2^62+1)/2^62 minus 1/2^62 is 1/1, though 2^124/2^124 before cance" | case writer and builder |
| f52 | H3 | thin f52: a double type named in a source file | no_double_cases::no_double_cases -- 1 failing cases, e.g. "H3 Gen 6 X8 no source file of the part names f32 or f64" | case writer only |
| f50 | I5 | hole f50: a mark decided before the double's whole number and the bottom are reduced | double_cases::double_cases -- 5 failing cases, e.g. "I5 Dbl 4 an odd factor cancels first: 3 x 2^-126 times 5/3, nearest, is 0, "; "I5 Dbl 4 3 x 2^-126 times 5/3, down, is 0, lost -5/2^126" | case writer only |
| n01 | H3 | a double type named in a source file, in the second place the scan must read (lib.rs) | no_double_cases::no_double_cases -- 1 failing cases, e.g. "H3 Gen 6 X8 no source file of the part names f32 or f64" | case writer only |
| n02 | Rnd 1 | the must_use taken off Rounded | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N3 Rnd 1 a rounding whose `Rounded` is dropped after `?` does not build: it" | case writer only |
| n03 | R10 (C16) | Length::scale returns its range refusal as working_fault | crossing_cases::one_level_cases, fallback_cases::fallback_cases, fault_sample_cases::no_working_fault_cases and 3 more -- 11 failing cases, e.g. "N7 Chi 13 the same scale by Len 5 is length_range"; "N7 Chi 11 unit to unit, Nearest: made unrounded, scaled and rounded equals " | case writer and builder |
| n04 | R10 (C16) | the double's range refusal returned as working_fault (length_from_bits, 2^53 units) | double_cases::double_cases, double_limit_cases::double_across_the_limit_cases, fault_sample_cases::no_working_fault_cases and 1 more -- 7 failing cases, e.g. "I5 Dbl 4 2^53 units is length_range"; "N1 Dbl 1 the largest length and a half, nearest, is length_range" | case writer and builder |
| n05 | R10 (C16) | angle_from_bits refuses a finite double (whole turns not taken out) | double_cases::double_cases, fault_cases::largest_double_angle_cases, fault_sample_cases::no_working_fault_cases -- 14 failing cases, e.g. "N5 Dbl 4 the double nearest 10^308 in degrees is -64,000,000,000, nothing l"; "N5 Dbl 1 C16 the largest finite double, sign 1, by 1000000000/1 nanodegrees" | case writer and builder |
| n06 | Gen 3 (C16) | Decimal::to_ratio refuses a valid decimal of 18 places as working_fault | fault_cases::refused_for_no_input_cases, fault_sample_cases::no_working_fault_cases, ratio_cases::ratio_cases -- 45 failing cases, e.g. "I6 Rat 7 C16 999999999999999999 with 0 places is Ok as a ratio, never worki"; "I6 Rat 7 C16 -999999999999999999 with 0 places is Ok as a ratio, never work" | case writer and builder |
| n07 | Gen 3 (C16) | ChildSteps::to_length refuses at the end of the range (LIMIT) | child_grid_cases::child_step_cases, fault_cases::refused_for_no_input_cases, fault_sample_cases::no_working_fault_cases -- 8 failing cases, e.g. "N7 Chi 4 the largest count goes up, never refused"; "N7 Chi 4 C16 9007199254740991 child steps to units, Nearest, is Ok, never w" | case writer only |
| n08 | Gen 3 (C16) | Decimal::to_angle refuses a typed 180 degrees as working_fault | decimal_rounding_cases::typed_decimal_cases, fault_cases::angle_never_refused_cases, fault_sample_cases::no_working_fault_cases -- 26 failing cases, e.g. "N5 Dec 7 180 degrees is stored as -180,000,000,000"; "N5 Dec 7 180.0000000005, nearest, is stored as -179,999,999,999, lost +1/2" | case writer and builder |
| f01 | N1 | drop the range check on add (Length::plus) | length_cases::length_cases, refusal_cases::every_refusal_caused_cases -- 3 failing cases, e.g. "N1 Len 3 largest plus 1 is length_range"; "H7 Len 3 largest plus largest is length_range" | case writer and builder |
| f02 | N2 | form the length times the top in 64 bits (Length::scale) | crossing_cases::one_level_cases, length_cases::length_scale_cases, rounding_cases::loss_sample_cases -- 9 failing cases, e.g. "N2 Len 7 the largest times (2^63-1)/(2^63-2), down"; "N2 Len 7 the largest times (2^63-1)/(2^63-2), nearest" | case writer and builder |
| f03 | N3 | halves go toward zero | angle_cases::flip_cases, child_count_cases::unrounded_cases, child_grid_cases::child_step_cases and 13 more -- 49 failing cases, e.g. "N7 Chi 11 the origin is added after the rounding: 7/2 rounds to 4, lost +1/"; "N8 Dec 5 1.25 to 1 place, nearest, is 1.3, lost +1/2" | case writer and builder |
| f03b | N3 | halves go toward minus infinity | angle_cases::flip_cases, child_count_cases::unrounded_cases, child_grid_cases::child_step_cases and 13 more -- 29 failing cases, e.g. "N7 Chi 11 the origin is added after the rounding: 7/2 rounds to 4, lost +1/"; "N8 Dec 5 1.25 to 1 place, nearest, is 1.3, lost +1/2" | case writer and builder |
| f04 | N3 | halves go toward plus infinity | angle_cases::flip_cases, child_grid_cases::child_step_cases, decimal_rounding_cases::decimal_rounding_cases and 9 more -- 23 failing cases, e.g. "N8 Dec 5 -1.25 to 1 place, nearest, is -1.3, lost -1/2"; "N8 Dec 6 -1 by 8 to 2 places, nearest, is -0.13" | case writer and builder |
| f05 | N3 | lost has the wrong sign when rounding up | angle_cases::flip_cases, cancel_cases::thousand_against_a_large_top_cases, child_count_cases::unrounded_cases and 17 more -- 87 failing cases, e.g. "N8 Dec 7 0.00001 point, nearest, is 1 unit, lost +123/250"; "N5 Dec 7 180.0000000005, nearest, is stored as -179,999,999,999, lost +1/2" | case writer and builder |
| f06 | N3 | lost has the wrong sign when rounding down | angle_cases::flip_cases, cancel_cases::thousand_against_a_large_top_cases, child_grid_cases::child_step_cases and 15 more -- 89 failing cases, e.g. "N8 Dec 7 0.00001 point, down, is 0 units, lost -127/250"; "N5 Dec 7 180.0000000005, down, is stored as -180,000,000,000, lost -1/2" | case writer and builder |
| f07 | N3 | a different cause handed back (Length::rounded says typed) | angle_cases::flip_cases, child_count_cases::down_and_up_cases, child_grid_cases::child_step_cases and 7 more -- 131 failing cases, e.g. "N6 Ang 7 a pure flip: 9 times -1/1 is -9, nothing lost"; "N6 Ang 7 a pure flip of the first axis leaves the second: 10 times 1/1 is 1" | case writer and builder |
| f08 | N4 | skip the cancelling (lowest_terms divides by 1) | child_count_cases::down_and_up_cases, child_grid_cases::child_step_cases, crossing_cases::one_level_cases and 14 more -- 154 failing cases, e.g. "N8 Dec 7 12.5 mm is 1,800,000 units, nothing lost"; "N8 Dec 7 L31 1.20 points is 60,960 units" | case writer and builder |
| f09 | N4 | let a zero bottom through | fault_sample_cases::no_working_fault_cases, general_cases::refusal_name_cases, ratio_cases::ratio_cases and 1 more -- 23 failing cases, e.g. "R10 Gen 4 i64::MIN over 0 is zero_bottom, not ratio_range"; "N4 Rat 2 5/0 is zero_bottom" | case writer and builder |
| f10 | N4 | refuse a product that would fit (multiply cancels neither pair) | ratio_cases::ratio_cases -- 5 failing cases, e.g. "N4 Rat 3 (2^63-1)/1 times 1/(2^63-1) is 1/1"; "N4 Rat 1 N4 Rat 3 (2^63-1)/1 times 1/(2^63-1) is 1/1: sign on the top, bott" | case writer and builder |
| f10a | N4 | multiply does not cancel the first pair only | ratio_cases::ratio_cases -- 5 failing cases, e.g. "N4 Rat 3 (2^63-1)/1 times 1/(2^63-1) is 1/1"; "N4 Rat 1 N4 Rat 3 (2^63-1)/1 times 1/(2^63-1) is 1/1: sign on the top, bott" | case writer and builder |
| f10b | N4 | multiply does not cancel the second pair only | ratio_cases::ratio_cases -- 4 failing cases, e.g. "N4 Rat 3 (2^63-1)/2 times 4/(2^63-1) fits once cancelled: 2/1"; "N4 Rat 1 N4 Rat 3 (2^63-1)/2 times 4/(2^63-1) fits once cancelled: 2/1: sig" | case writer and builder |
| f11 | N5 | take 180,000,000,000 by Ang 2 | angle_cases::angle_cases, refusal_cases::every_refusal_caused_cases -- 2 failing cases, e.g. "N5 Ang 2 180,000,000,000 is angle_range"; "N2 Gen 7 R10 Ang 2 refuses with angle_range" | case writer and builder |
| f12 | N5 | take 90,000,000,000 as a skew | angle_cases::skew_cases, decimal_rounding_cases::typed_decimal_cases, double_cases::double_cases and 2 more -- 18 failing cases, e.g. "N5 Dbl 1 Dec 7 89,999,999,999.5 nanodegrees of skew, nearest, is skew_range"; "N5 Dbl 1 Dec 7 89,999,999,999.5 nanodegrees of skew, up, is skew_range" | case writer and builder |
| f13 | N5 | bring a rounded angle into range before rounding (to_angle) | decimal_rounding_cases::typed_decimal_cases -- 2 failing cases, e.g. "N5 Dec 7 180.0000000005, nearest, is stored as -179,999,999,999, lost +1/2"; "N5 Dec 7 -180.0000000005, nearest, is stored as 179,999,999,999, lost -1/2" | case writer and builder |
| f14 | N5 | count an angle's loss from the stored count (to_angle) | decimal_rounding_cases::typed_decimal_cases, fault_cases::angle_never_refused_cases -- 25 failing cases, e.g. "N5 Dec 7 180 degrees is stored as -180,000,000,000"; "N5 Dec 7 180.0000000005, nearest, is stored as -179,999,999,999, lost +1/2" | case writer and builder |
| f15 | N5 | check a skew's range before rounding (to_skew) | decimal_rounding_cases::typed_decimal_cases -- 2 failing cases, e.g. "N5 Dec 7 skew 89.9999999995, down, is 89,999,999,999, lost -1/2"; "N5 Dec 7 skew -89.9999999995, up, is -89,999,999,999, lost +1/2" | case writer and builder |
| f16 | N6 | send (x, y) to (y, -x) on One | placement_cases::one_level_check_cases, repeat_cases::repeated_turn_cases, turn_cases::quarter_turn_cases and 1 more -- 15 failing cases, e.g. "N6 X10 400 quarter turns from (9, 10) end there; the first three are (-10, "; "N6 Ang 6 One turns (9, 10) of lengths to (-10, 9)" | case writer and builder |
| f17 | N6 | do nothing on One | placement_cases::one_level_check_cases, repeat_cases::repeated_turn_cases, turn_cases::quarter_turn_cases and 1 more -- 15 failing cases, e.g. "N6 X10 400 quarter turns from (9, 10) end there; the first three are (-10, "; "N6 Ang 6 One turns (9, 10) of lengths to (-10, 9)" | case writer and builder |
| f18 | N7 | round to units before scaling (ChildSteps::scale_to_length) | child_grid_cases::child_step_cases, crossing_cases::one_level_cases, placement_cases::one_level_check_cases and 2 more -- 13 failing cases, e.g. "N7 Chi 6 child to unit: 1 child step times 1/3 is 0, lost -1/3,000 unit"; "N7 Chi 6 child to unit: the largest count times 1,000/1 is the largest leng" | case writer and builder |
| f19 | N7 | go down by 1,024 (Length::to_child_steps only) | child_count_cases::child_count_cases, child_count_cases::down_and_up_cases -- 7 failing cases, e.g. "N7 Chi 5 X10 down then up, Nearest, gives back each of 1005 lengths, nothing [name cut short]"; "N7 Chi 5 X10 down then up, Down, gives back each of 1005 lengths, nothing l" | case writer and builder |
| f20 | N7 | wrap past the limit going down (Length::to_child_steps) | child_count_cases::child_count_cases, refusal_cases::every_refusal_caused_cases -- 4 failing cases, e.g. "N7 Chi 3 X9 9,007,199,254,741 units is child_step_range"; "N7 Chi 3 X9 -9,007,199,254,741 units is child_step_range" | case writer and builder |
| f21 | N7 | round inside the scale of Chi 10 | cancel_cases::thousand_against_a_large_top_cases, child_count_cases::unrounded_cases, crossing_cases::one_level_cases and 6 more -- 43 failing cases, e.g. "N7 Chi 10 the 1,000 cancels against both bottoms: T/125 to the child grid b"; "N7 Chi 10 the same, down, is 7,720,456,504,063,706, lost -4/7" | case writer and builder |
| f22 | N7 | let a step through whose result does not fit (plus saturates) | fallback_cases::fallback_cases -- 2 failing cases, e.g. "N7 Chi 10 at the limit, the count +2 added is unrounded_range"; "N7 Chi 13 a failed add: adding 2 is unrounded_range though the level's resu" | case writer and builder |
| f23 | N7 | refuse a step that fits: origin times bottom in the add | fallback_cases::fallback_cases -- 2 failing cases, e.g. "N7 Chi 10 at the limit, the count -2 added fits though 2 times the bottom d"; "N7 Chi 10 at the limit, the count -2 added, nearest, is -1" | case writer and builder |
| f25 | N7 | leave an unrounded count out of lowest terms (cancel does nothing) | cancel_cases::thousand_against_a_large_top_cases, fallback_cases::fallback_cases, repeat_cases::chain_cases -- 6 failing cases, e.g. "N7 Chi 10 the 1,000 cancels against both bottoms: T/125 to the child grid b"; "N7 Chi 10 the same, down, is 7,720,456,504,063,706, lost -4/7" | case writer and builder |
| f26 | N7 | round by doubling the remainder (128 bits) | fallback_cases::fallback_cases, fault_sample_cases::no_working_fault_cases -- 7 failing cases, e.g. "N7 Chi 13 Rnd 4 L12 at the limit: nearest 1, its doubled remainder past 2^1"; "N7 Chi 10 at the limit, the count -2 added, nearest, is -1" | case writer and builder |
| f27 | N7 | check a rounded local distance's range before the origin (UnroundedLength::round) | child_count_cases::unrounded_cases, fallback_cases::fallback_cases -- 2 failing cases, e.g. "N7 Chi 10 an add does not check a count's range: the largest plus the large"; "N7 Chi 13 a local distance past the range: the place is the largest length" | case writer and builder |
| f28 | N8 | strip trailing zeros (Decimal::from_wide) | decimal_cases::decimal_compare_cases, decimal_cases::decimal_exact_cases, decimal_cases::decimal_making_cases and 2 more -- 21 failing cases, e.g. "N8 Dec 3 1.20 plus 1.2 is 2.40"; "N8 Dec 3 1.20 minus 1.2 is 0.00" | case writer and builder |
| f29 | N8 | carry the smaller count of places on add | decimal_cases::decimal_exact_cases -- 4 failing cases, e.g. "N8 Dec 3 1.20 plus 1.2 is 2.40"; "N8 Dec 3 1.20 minus 1.2 is 0.00" | case writer and builder |
| f31 | N8 | refuse a product whose rounded result fits | decimal_rounding_cases::decimal_rounding_cases -- 2 failing cases, e.g. "N8 Dec 4 123456789.123456789 times 2.000000001 to 9 places, nearest"; "N8 Dec 4 0.0000000001 squared to 18 places, nearest, is 0, lost -1/100" | case writer and builder |
| f32 | N8 | let a quotient of 19 digits through | decimal_cases::decimal_exact_cases, decimal_cases::decimal_making_cases, refusal_cases::every_refusal_caused_cases -- 4 failing cases, e.g. "N8 Dec 1 10^18 is decimal_range"; "N8 Dec 1 -10^18 is decimal_range" | case writer and builder |
| f33 | G1 | store a sum of angles out of range | angle_cases::angle_cases, repeat_cases::repeated_turn_cases -- 6 failing cases, e.g. "G1 Ang 4 179,999,999,999 plus 1 is -180,000,000,000"; "G1 Ang 4 170 degrees plus 170 degrees is -20 degrees" | case writer and builder |
| f34 | H5 | let an out-of-range whole number become a length (Length::new) | fault_sample_cases::no_working_fault_cases, length_cases::length_cases, refusal_cases::every_refusal_caused_cases -- 13 failing cases, e.g. "H5 Len 2 one past the largest is length_range"; "H5 Len 2 one past the smallest is length_range" | case writer and builder |
| f35 | H7 | hand back the largest length for a sum out of range | length_cases::length_cases, refusal_cases::every_refusal_caused_cases -- 3 failing cases, e.g. "N1 Len 3 largest plus 1 is length_range"; "H7 Len 3 largest plus largest is length_range" | case writer and builder |
| f36 | R10 | refuse under the wrong fixed name (length range as child_step_range) | child_count_cases::unrounded_cases, child_grid_cases::child_step_cases, decimal_rounding_cases::typed_decimal_cases and 7 more -- 29 failing cases, e.g. "N7 Chi 6 child to unit: the largest count times 2,000/1 is length_range"; "N1 Dbl 1 the largest length and a half, nearest, is length_range" | case writer and builder |
| f39 | I4 | turn the ratio over in Len 6 (Length::scale) | angle_cases::flip_cases, child_grid_cases::child_step_cases, crossing_cases::one_level_cases and 9 more -- 51 failing cases, e.g. "N7 Chi 6 unit to unit: 3 times 1/2, the loss in units"; "N7 Chi 7 L20 and then 1 times 5/4 is 1, lost -1/4" | case writer and builder |
| f40 | I6 | 1.20 and 1.2 different ratios (to_ratio ignores places beyond the first) | fault_cases::refused_for_no_input_cases, ratio_cases::ratio_cases -- 37 failing cases, e.g. "I6 Rat 7 C16 999999999999999999 with 2 places is Ok as a ratio, never worki"; "I6 Rat 7 C16 -999999999999999999 with 2 places is Ok as a ratio, never work" | case writer and builder |
| f41 | Rnd 4 | double the remainder in 64 bits | crossing_cases::one_level_cases, double_cases::double_cases, fallback_cases::fallback_cases and 1 more -- 16 failing cases, e.g. "N7 Chi 11 unit to unit, Nearest: made unrounded, scaled and rounded equals "; "N7 Chi 11 unit to child, Nearest: made unrounded, scaled and rounded equals" | case writer and builder |
| f42 | X9 | go down and up by 1,024 (the grid constant) | cancel_cases::thousand_against_a_large_top_cases, child_count_cases::child_count_cases, child_count_cases::down_and_up_cases and 8 more -- 75 failing cases, e.g. "N7 Chi 3 X9 9,007,199,254,740 units go down to 9,007,199,254,740,000 child "; "N7 Chi 3 X9 -9,007,199,254,740 units go down to -9,007,199,254,740,000" | case writer and builder |
| f43 | X10 | bring an angle sum back one step too far | angle_cases::angle_cases, decimal_rounding_cases::typed_decimal_cases, double_cases::double_cases and 1 more -- 10 failing cases, e.g. "N5 Ang 3 180,000,000,000 gives -180,000,000,000"; "N5 Ang 3 -180,000,000,000 stays" | case writer and builder |
| f44 | G1 | the double: halves to even | double_cases::double_cases -- 3 failing cases, e.g. "G1 Dbl 4 0.5, nearest, is 1: halves go away from zero"; "G1 Dbl 4 2.5, nearest, is 3, not the even 2" | case writer and builder |
| f45 | T4 | take a not-a-number's bits as zero | double_cases::not_finite_cases, double_limit_cases::infinity_before_range_cases, general_cases::refusal_name_cases and 1 more -- 9 failing cases, e.g. "R10 Gen 4 Dbl 2 an infinity times (2^63-1)/1 is not_finite, not length_rang"; "R10 Gen 4 Dbl 2 an infinity times (2^63-1)/1 is not_finite, not child_step_" | case writer and builder |
| f46 | T4 | read an exponent of 0 as an ordinary exponent with the implied one | double_cases::double_cases, double_cases::not_finite_cases -- 5 failing cases, e.g. "G1 Dbl 2 minus zero is 0, nothing lost, in all four functions"; "G1 Dbl 2 minus zero is 0, nothing lost" | case writer and builder |
| f47 | I5 | stop a huge double at the largest length (length_from_bits) | double_cases::double_cases, double_limit_cases::double_across_the_limit_cases, refusal_cases::every_refusal_caused_cases -- 6 failing cases, e.g. "N1 Dbl 1 the largest length and a half, nearest, is length_range"; "N1 Dbl 1 the largest length and a half, up, is length_range" | case writer and builder |
| f48 | I5 | report nothing lost for the double 0.1 | double_cases::double_cases, double_limit_cases::double_across_the_limit_cases -- 23 failing cases, e.g. "N5 Dbl 1 Dec 7 89,999,999,999.5 nanodegrees of skew, down, is 89,999,999,99"; "N5 Dbl 1 Dec 7 -89,999,999,999.5 nanodegrees of skew, up, is -89,999,999,99" | case writer and builder |
| f49 | I5 | just_below where almost_step_above is due | double_cases::double_cases -- 3 failing cases, e.g. "I5 Dbl 3 2^-127 unit, up, is 1, almost_step_above"; "T4 Dbl 2 the smallest double, up, is 1, almost_step_above" | case writer and builder |
| f50b | I5 | a mark by the bottom before it is reduced (powers of two not cancelled) | double_cases::double_cases -- 7 failing cases, e.g. "N3 Dbl 4 2^-126 unit, nearest, is 0, lost -1/2^126, still a fraction"; "I5 Dbl 4 the test is on the reduced bottom: 2^-127 times 2/1 is 0, lost -1/" | case writer and builder |
| f51 | I5 | a mark's side from the double's sign | double_cases::double_cases -- 3 failing cases, e.g. "I5 Dbl 4 the mark goes by the product: 2^-127 times -1/1, nearest, is 0, ju"; "I5 Dbl 4 2^-127 times -1/1, up, is 0, just_above" | case writer and builder |
| f53 | N7 decision 10 | a length plus child steps builds | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N7 decision 10 a length plus child steps does not build, for mismatched typ" | case writer only |
| f54 | N7 decision 10 | a length compared with child steps builds | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N7 decision 10 a length compared with child steps does not build, for misma" | case writer only |
| f55 | N7 decision 10 | an unrounded child-step count rounded with a length origin builds | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N7 decision 10 an unrounded child-step count rounded with a length origin d" | case writer only |
| f56 | N5 Skw 1 | an angle plus a skew builds | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N5 Skw 1 an angle plus a skew does not build, for mismatched types" | case writer only |
| f57 | N1 Gen 2 | a length written as a struct literal builds | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N1 Gen 2 a length written by struct update does not build: a field is priva" | case writer only |
| f58 | N3 Gen 2 | an exact loss written as a struct literal builds | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N3 Gen 2 an exact loss written by struct update does not build: a field is " | case writer only |
| f59 | N7 Chi 9 | two unrounded counts compared builds | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N7 Chi 9 two unrounded counts compared do not build: == cannot be applied" | case writer only |
| f60 | N3 Rnd 1 | a rounding whose whole result is dropped builds (must_use removed) | build_failure_cases::build_failure_cases -- 1 failing cases, e.g. "N3 Rnd 1 a rounding whose `Rounded` is dropped after `?` does not build: it" | case writer only |
| f61 | N7 Chi 9 | an unrounded count's field read builds | nothing caught it | - |

### 4. The five new checked steps

The builder made five steps checked: a shift (`checked_shr` in `with_power_on_bottom`), two sign
checks (`u32::try_from` of the power in `with_power_on_top`, and `checked_neg` with
`u32::try_from` of the halvings in `with_power_on_bottom`), `ExactLoss::new` returning a
`Result`, and the renaming of a private function (`digits_at` to `digits_beside`, which has no
`working_fault` line). Each is tried the opposite way (a reachable path returns `working_fault`,
rows ending "a") and with the unreachable branch changed to a wrong value (rows ending "b" or
"d"; expected: nothing).

| Id | Rule | Fault planted | Caught by | Case writer's cases |
|---|---|---|---|---|
| s1a | step: shift | with_power_on_bottom: a shift made to return working_fault whenever a power of two is cancelled (reachable) | double_cases::double_cases, double_limit_cases::double_across_the_limit_cases, fault_sample_cases::no_working_fault_cases and 2 more -- 91 failing cases, e.g. "G1 Dbl 4 1.5, nearest, is 2, lost +1/2"; "G1 Dbl 4 1.5, down, is 1, lost -1/2" | case writer and builder |
| s1b | step: shift | with_power_on_bottom: the shift's working_fault branch gives 0 instead (unreachable) | nothing caught it | - |
| s2a | step: sign check (power on top) | with_power_on_top: working_fault returned for a power of 1 (reachable) | double_cases::double_cases, fault_sample_cases::no_working_fault_cases, refusal_cases::every_refusal_caused_cases -- 8 failing cases, e.g. "I5 Dbl 4 2^53 units is length_range"; "G1 Dbl 1 2^53 is child_step_range in child steps" | case writer and builder |
| s2b | step: sign check (power on top) | with_power_on_top: the sign check's branch gives 0 instead (unreachable) | nothing caught it | - |
| s3a | step: sign check (power on bottom) | with_power_on_bottom: working_fault returned for a power of -1 (reachable) | fault_sample_cases::no_working_fault_cases -- 4 failing cases, e.g. "R10 Gen 3 C16 X8 length_from_bits returns working_fault for none of 1561 in"; "R10 Gen 3 C16 X8 child_steps_from_bits returns working_fault for none of 15" | case writer only |
| s3b | step: sign check (power on bottom) | with_power_on_bottom: the negation's branch gives 0 instead (unreachable) | nothing caught it | - |
| s3c | step: sign check (power on bottom) | with_power_on_bottom: the u32 conversion of the halvings returns working_fault for 2 (reachable) | fault_sample_cases::no_working_fault_cases -- 4 failing cases, e.g. "R10 Gen 3 C16 X8 length_from_bits returns working_fault for none of 1561 in"; "R10 Gen 3 C16 X8 child_steps_from_bits returns working_fault for none of 15" | case writer only |
| s3d | step: sign check (power on bottom) | with_power_on_bottom: the u32 conversion's branch gives 0 instead (unreachable) | nothing caught it | - |
| s4a | step: ExactLoss::new | ExactLoss::new returns working_fault for a loss with a top of 1 (reachable) | angle_cases::flip_cases, child_count_cases::unrounded_cases, child_grid_cases::child_step_cases and 15 more -- 130 failing cases, e.g. "N5 Dbl 1 Dec 7 89,999,999,999.5 nanodegrees of skew, nearest, is skew_range"; "N5 Dbl 1 Dec 7 89,999,999,999.5 nanodegrees of skew, up, is skew_range" | case writer and builder |
| s4b | step: ExactLoss::new | ExactLoss::new: the lowest-terms failure gives the loss as it is (unreachable) | nothing caught it | - |
| s5 | step: digits_beside (renamed) | digits_beside scales by the wrong places (not a working_fault line) | decimal_cases::decimal_compare_cases, decimal_cases::decimal_exact_cases -- 8 failing cases, e.g. "N8 Dec 3 1.20 plus 1.2 is 2.40"; "N8 Dec 3 1.20 minus 1.2 is 0.00" | case writer and builder |

Every reachable-path plant was caught: s1a, s2a, s3a, s3c, s4a. s3a and s3c are caught only by
`fault_sample_cases::no_working_fault_cases` (it names the operation that returned
`working_fault`); s1a, s2a and s4a also by ordinary cases. Every unreachable-branch plant
(s1b, s2b, s3b, s3d, s4b) passed all 54 tests, as expected. The renamed function (s5) is
caught.

### 5. The round-two unreachable and reverse plants, again

The 24 unreachable-branch plants (u01 to u24) all built and all 54 tests passed on each (u23
re-derived, since the step is now written `ok_or(fault)`). The 14 reverse plants (o01 to o14)
were all caught. Rows:

| Id | Rule | Fault planted | Caught by | Case writer's cases |
|---|---|---|---|---|
| u01 | unreachable | Division::lowest_terms: bottom not above zero returns the division as it is instead of working_fault | nothing caught it | - |
| u02 | unreachable | Division::round: bottom not above zero named divide_by_zero | nothing caught it | - |
| u03 | unreachable | common_factor: a factor that does not fit becomes 1 | nothing caught it | - |
| u04 | unreachable | with_sign: a failed negation named ratio_range | nothing caught it | - |
| u05 | unreachable | Ratio::multiply: a failed product named ratio_range | nothing caught it | - |
| u06 | unreachable | Ratio::plus: a failed sum of cross products becomes 0 | nothing caught it | - |
| u07 | unreachable | Length::plus: a failed sum becomes 0 | nothing caught it | - |
| u08 | unreachable | ChildSteps::minus: a failed difference named child_step_range | nothing caught it | - |
| u09 | unreachable | Length::scale_to_child_steps: a failed product named child_step_range | nothing caught it | - |
| u10 | unreachable | Length::to_child_steps: a failed product becomes 0 | nothing caught it | - |
| u11 | unreachable | ChildSteps::scale_to_length: a failed bottom named length_range | nothing caught it | - |
| u12 | unreachable | ChildSteps::to_length: any refusal of the rounding passed on under its own name | nothing caught it | - |
| u13 | unreachable | Angle::from_wide: a count that does not fit becomes 0 | nothing caught it | - |
| u14 | unreachable | Decimal::plus: a failed sum becomes 0 | nothing caught it | - |
| u15 | unreachable | Decimal::multiply: a failed sum of places named decimal_range | nothing caught it | - |
| u16 | unreachable | Decimal::to_ratio: a refused Ratio::new becomes the ratio 0/1 | nothing caught it | - |
| u17 | unreachable | Decimal::times_measure: ten to the places failing named decimal_range | nothing caught it | - |
| u18 | unreachable | recounted: the power of ten on the bottom failing named decimal_range | nothing caught it | - |
| u19 | unreachable | fraction cancel: a failed division of the top gives the top back | nothing caught it | - |
| u20 | unreachable | Fraction::scale: the top's size failing named unrounded_range | nothing caught it | - |
| u21 | unreachable | Measured::new: the whole number times the top failing named length_range | nothing caught it | - |
| u22 | unreachable | without_whole_turns: the turn's worth failing named angle_range | nothing caught it | - |
| u23 | unreachable | with_power_on_bottom: the twos left failing gives 0 | nothing caught it | - |
| u24 | unreachable | angle_from_bits: a count too large after whole turns named angle_range | nothing caught it | - |

| Id | Rule | Fault planted | Caught by | Case writer's cases |
|---|---|---|---|---|
| o01 | reachable | Length::plus: a sum out of range returned as working_fault | fault_sample_cases::no_working_fault_cases, length_cases::length_cases, refusal_cases::every_refusal_caused_cases -- 4 failing cases, e.g. "N1 Len 3 largest plus 1 is length_range"; "H7 Len 3 largest plus largest is length_range" | case writer and builder |
| o02 | reachable | ChildSteps::plus: a sum out of range returned as working_fault | child_count_cases::child_count_cases, fault_sample_cases::no_working_fault_cases -- 2 failing cases, e.g. "N7 Chi 2 the largest plus 1 is child_step_range"; "R10 Gen 3 C16 X8 ChildSteps::plus returns working_fault for none of 1561 in" | case writer only |
| o03 | reachable | Decimal::plus: a sum past 18 digits returned as working_fault | decimal_cases::decimal_exact_cases, fault_sample_cases::no_working_fault_cases, refusal_cases::every_refusal_caused_cases -- 5 failing cases, e.g. "N8 Dec 3 0.1 plus 18 nines is decimal_range"; "N8 Dec 3 18 nines minus -1 is decimal_range" | case writer and builder |
| o04 | reachable | Decimal::multiply: a product past 18 digits returned as working_fault | decimal_cases::decimal_exact_cases, fault_sample_cases::no_working_fault_cases, refusal_cases::every_refusal_caused_cases -- 5 failing cases, e.g. "N8 Dec 4 exact: 0 with 18 places times 0.0 is decimal_range"; "N8 Dec 4 exact: 123456789.123456789 times 2.000000001 is decimal_range" | case writer and builder |
| o05 | reachable | Ratio::multiply: a product past the limits returned as working_fault | fault_sample_cases::no_working_fault_cases, ratio_cases::ratio_cases, refusal_cases::every_refusal_caused_cases -- 4 failing cases, e.g. "N4 Rat 3 (2^63-1)/1 times 2/1 is ratio_range"; "N4 Rat 3 1/(2^63-1) times 1/2 is ratio_range" | case writer and builder |
| o06 | reachable | Ratio::plus: a sum past the limits returned as working_fault | fault_sample_cases::no_working_fault_cases, ratio_cases::ratio_cases, refusal_cases::every_refusal_caused_cases -- 5 failing cases, e.g. "C3 Rat 5 1/(2^63-1) plus 1/(2^63-2) is ratio_range"; "C3 Rat 5 (2^63-1)/1 plus 1/1 is ratio_range" | case writer and builder |
| o07 | reachable | Fraction::plus: a top past the limit returned as working_fault | fallback_cases::fallback_cases -- 2 failing cases, e.g. "N7 Chi 10 at the limit, the count +2 added is unrounded_range"; "N7 Chi 13 a failed add: adding 2 is unrounded_range though the level's resu" | case writer and builder |
| o08 | reachable | Fraction product: a bottom or top past the limit returned as working_fault | fallback_cases::fallback_cases, fault_sample_cases::no_working_fault_cases, refusal_cases::every_refusal_caused_cases -- 11 failing cases, e.g. "N7 Chi 13 the fallback: the second scale is unrounded_range; 1,997 with wor"; "N7 Chi 13 two fallbacks: three losses handed on, in order" | case writer and builder |
| o09 | reachable | recounted: a top past 18 digits returned as working_fault | fault_sample_cases::no_working_fault_cases -- 3 failing cases, e.g. "R10 Gen 3 C16 X8 Decimal::multiply_to_places returns working_fault for none"; "R10 Gen 3 C16 X8 Decimal::to_places returns working_fault for none of 1561 " | case writer only |
| o10 | reachable | Length::to_child_steps: a count past the child grid returned as working_fault | child_count_cases::child_count_cases, fault_sample_cases::no_working_fault_cases, refusal_cases::every_refusal_caused_cases -- 5 failing cases, e.g. "N7 Chi 3 X9 9,007,199,254,741 units is child_step_range"; "N7 Chi 3 X9 -9,007,199,254,741 units is child_step_range" | case writer and builder |
| o11 | reachable | Measured::round: a double too large for any result returned as working_fault | double_cases::double_cases, fault_sample_cases::no_working_fault_cases -- 4 failing cases, e.g. "I5 Dbl 4 the double nearest 10^308 is length_range, not the largest length"; "R10 Gen 3 C16 X8 length_from_bits returns working_fault for none of 1561 in" | case writer and builder |
| o12 | reachable | ChildSteps::scale_to_length: a length out of range returned as working_fault | child_grid_cases::child_step_cases, crossing_cases::one_level_cases, fault_sample_cases::no_working_fault_cases and 1 more -- 6 failing cases, e.g. "N7 Chi 6 child to unit: the largest count times 2,000/1 is length_range"; "N7 Chi 11 child to unit, Nearest: made unrounded, scaled and rounded equals" | case writer and builder |
| o13 | reachable | Decimal::multiply_to_places: a range refusal returned as working_fault | decimal_rounding_cases::decimal_rounding_cases, fault_sample_cases::no_working_fault_cases -- 3 failing cases, e.g. "N8 Dec 4 to 19 places is decimal_range"; "N8 Dec 4 18 nines times 10 to no places is decimal_range" | case writer and builder |
| o14 | reachable | Fraction::scale: a count past the limit returned as working_fault (UnroundedLength::scale) | fault_sample_cases::no_working_fault_cases -- 1 failing cases, e.g. "R10 Gen 3 C16 X8 UnroundedLength::scale returns working_fault for none of 1" | case writer only |

### 6. Automatic planting again

Command, from the copy's root, over the whole crate (no shard, no file limit):

    cargo mutants -p verity-numbers --test-tool nextest --output target --no-shuffle

- Planted: 289. Caught: 86. Missed: 7. Unviable: 196. Timed out: 0.
- Time: 240 s by the clock (start 1796957231, end 1796957471, seconds since 1970); no other
  work ran on the machine meanwhile. The Deep budget is 180 s, so this run is 60 s over. Round
  two: 290 faults in 239 s; round one: 349 in 272 s.
- Missed faults on a `working_fault` line: 0 of 7. Of the 289, 14 sit on lines holding
  `working_fault` or the local `fault`, all 14 unviable; none caught or missed.

The seven missed are the round-two seven, moved by a few lines; none is new.

| File and line | Fault | What it means |
|---|---|---|
| bits.rs:131:13 | delete field is_below_zero from struct Measured expression in without_whole_turns | Equivalent. `..self` supplies the field; it differs only when the reduced top is 0, and `worth` answers 0/1 for a top of 0 before the sign is read. |
| bits.rs:162:30 | replace < with <= in Measured::worth (`self.power < 0`) | Equivalent. At a power of 0 the bottom route gives the same value as the top route. |
| fraction.rs:72:57 | replace > with >= in Fraction::plus (`above_floor > 0`) | Equivalent. With a remainder of 0 the step moved gives the same size and sign. |
| fraction.rs:106:26 | replace \|\| with && in Fraction::scale | Equivalent as seen from outside. A zero top still comes out as 0/1 after the cancelling. |
| fraction.rs:109:39 | replace < with <= in Fraction::scale (`self.top < 0`) | Unreachable. A top of 0 has returned above. |
| fraction.rs:109:60 | replace < with <= in Fraction::scale (`ratio.top() < 0`) | Unreachable. A ratio top of 0 has returned above. |
| working.rs:97:45 | replace > with >= in Division::round (`Ordering::Equal => self.top > 0`) | Unreachable. An exact half needs a remainder above 0, so the top is never 0 there. |

### Holes (third round)

Closed since round two:

- The review's (a), (b) and (c) are each caught (r1 by `no_working_fault_cases`; r2 by
  `double_limit_cases`, 4 cases; r3 by the struct-update probe of an unrounded length).
- The checkers' doubles c01 to c04 are each caught, by the one scan case in `no_double_cases`;
  the scan now reads a bare literal, an exponent form and a constant. This closes round two's
  "a bare floating-point literal is not looked for". The scan is still one case per run (thin by
  form), and still reads `src/` only.
- The sibling of (b) for a length and a child-step count (c05, c06) is caught by
  `double_limit_cases`, 2 cases each.
- Private fields made public: `Length`, `ExactLoss` (both fields) and `Angle` (c07 to c09) are
  caught. A mistake crate that fails for another reason is reported (c11, c12).

Still open:

- **f61** (a regression from round two): an accessor on an unrounded count that reads it back,
  with the field still private, builds and passes every test. Brief statement unguarded: Chi 9.
- **c10**: one public field of a type with two or more fields (`ExactLoss`, `Ratio`,
  `Decimal`) builds and passes every test, because the struct-update probe needs every field
  public. Brief statement unguarded: Gen 2 (a value is made only by its checked maker).
- The scan for doubles (c01 to c04, f52, n01) is one case per run, and reads `src/` only.

What no case can guard: the `working_fault` branches. All 24 round-two unreachable plants and
the five new ones (s1b, s2b, s3b, s3d, s4b), 29 in all, were made with every test passing, and
cargo-mutants plants nothing runnable on those lines (14 of its faults sit on them, all
unviable). Only the bound written in each function's comment and a reader guard them.

After the last fault the copy was run again:
`Summary [   0.558s] 54 tests run: 54 passed, 0 skipped`.

## Fourth round, 2026-12-10, the two source scans

Planted in a new throwaway copy (`faults4`) after the case writer added two scans of `src/`
(`interface_cases.rs`, `interface_scan.rs`): no struct of the part may have a public field, and
the public items of the part must equal the plan's list in both directions. Nothing was
committed. This proposes; the gate decides. Nothing here says the cases are sufficient.

Starting point: `Summary [   0.535s] 57 tests run: 57 passed, 0 skipped`. After the last
fault the same command gave `Summary [   0.486s] 57 tests run: 57 passed, 0 skipped`. Same
script method, with the SHA-256 of every changed file checked after each fault. Case names are
quoted in full. No automatic run this round.

### The two open holes

| Id | Fault planted | Cases that failed |
|---|---|---|
| f61 | the `Deref` that reaches a public `top`, as before (adds a public struct `Parts`) | `interface_cases::public_item_cases`: "M4 plan s2 the part makes nothing public that plan section 2 does not fix" (got `struct Parts`); `interface_cases::public_field_cases`: "N1 Gen 2 no struct of the part has a field visible outside the crate but those the plan makes public" (got `Parts.top`) |
| f61b | a public method `UnroundedLength::top` that reads the top back; the field stays private | `interface_cases::public_item_cases`: "N7 Chi 9 UnroundedLength has no public method the plan does not fix, so nothing reads one back" and "M4 plan s2 the part makes nothing public that plan section 2 does not fix" (both got `UnroundedLength::fn top`) |
| c10a | only `ExactLoss.top` made public | `interface_cases::public_field_cases`: the "N1 Gen 2 no struct of the part has a field visible outside the crate" case (got `ExactLoss.top`) |
| c10b | only `Ratio.top` made public | the same case (got `Ratio.top`) |
| c10c | only `Decimal.digits` made public | the same case (got `Decimal.digits`) |

### Trying to get past the scans

| Id | Plant | Result |
|---|---|---|
| b01 | an accessor declared `pub(crate)` and used inside the crate | nothing failed, as it should: it is no fault |
| b02 | `impl From<UnroundedLength> for i128` that returns the top | nothing caught it: all 57 tests passed |
| b03 | `impl Display for UnroundedLength` that prints the top | nothing caught it: all 57 tests passed |
| b04 | `pub use crate::length::Length as AlsoLength;` in `lib.rs` | caught by `public_item_cases`, "M4 plan s2 the part makes nothing public that plan section 2 does not fix" (got `use crate`) |
| b05 | a public method in a second `impl Ratio` block in another file (`measure.rs`) | caught by `public_item_cases`, the same M4 case |
| b06 | a public field written across two lines (`pub` then `top` on the next line) | caught by `public_field_cases` (got `ExactLoss.top`) |
| b07 | a public field with an attribute before it (`#[doc(hidden)]`) | caught by `public_field_cases` (got `ExactLoss.top`) |
| b08 | an extra public constant in `measure.rs` | caught by `public_item_cases`, the same M4 case |
| b09 | a public item removed from the plan's list (`NANODEGREES_PER_DEGREE` renamed) | the test program does not compile: "error: could not compile `verity-numbers` (test "cases") due to 6 previous errors", with `unresolved import` for the name in `decimal_rounding_cases.rs`. No test runs, so no case is named; the run is red. |

b09 shows the scan's other direction (a plan item missing from the source) only through a
compile failure, since a test already names that item. A plan item that no test names was not
tried, so whether the scan reports it, and by what case, is not shown here.

### Round three's builds again

| Id | Fault | Cases that failed |
|---|---|---|
| f58 | exact loss, both fields public | `build_failure_cases::build_failure_cases`: "N3 Gen 2 an exact loss written by struct update does not build: a field is private"; `public_field_cases` (got `ExactLoss.bottom`, `ExactLoss.top`) |
| f59 | two unrounded counts compared builds (`PartialEq` derived) | `build_failure_cases::build_failure_cases`, 2 cases |
| f60 | `#[must_use]` taken off `Rounded` | `build_failure_cases::build_failure_cases`, 2 cases |
| r1 | review (a): `Ratio::multiply` returns `working_fault` for (2^63-1)/1 times 1/2 | `fault_sample_cases::no_working_fault_cases`, 1 case |
| r2 | review (b): `skew_from_bits` range-checks the nearest result first | `double_limit_cases::double_across_the_limit_cases`, 4 cases |
| r3 | review (c): unrounded fields public | `build_failure_cases`, `public_field_cases` (got `Fraction.bottom`, `Fraction.top`, `UnroundedLength.place`) and `public_item_cases` (got `struct Fraction`) |

Nothing was lost.

### Holes (fourth round)

Closed:

- **f61**, an accessor that reads an unrounded count back with the field private: caught, as a
  public method (f61b) and as a public type reached through `Deref` (f61), by the item scan.
- **c10**, one public field of a type with two fields: caught for `ExactLoss`, `Ratio` and
  `Decimal`, and for a field written across two lines or after an attribute.
- Also closed in passing: a `pub use`, a public method in another file's `impl` block and an
  extra public constant are each caught by the item scan.

Still open:

- **b02 and b03**: an accessor added through a trait impl the plan does not fix (`From` to
  `i128`, `Display` printing the top) builds and passes all 57 tests. Brief statement left
  unguarded: Chi 9 ("nothing reads one back"). The scan passes over trait impl bodies by
  design, since the plan fixes which traits are implemented; it does not check that list.
- The double scan and the interface scan read `src/` only, and each is one case per rule.
- A plan item missing from the source with no test naming it was not tried (see b09).

What no case can guard: the `working_fault` branches, unchanged from round three (29 plants
made with every test passing; the bound in each function's comment is the only guard).

## Fifth round, 2026-12-14, the exact decimal cases

Planted by the lead, not the fault planter, in four throwaway copies of the worktree
`numbers-decimal-cases`, after the case writer's Part F (the scan's opening comment made
exact, and the scan split into `decimal_scan.rs` and `decimal_scan_pairs.rs`). Nothing was
committed. This proposes; the gate decides. Nothing here says the cases are sufficient.

**Why.** The named cases then on `main` caught 22 of these 134 faults in `plus`, `minus`
and `multiply` (brief 3.5, Dec 3 and Dec 4's exact multiply; guide N8). A case writer that
has never seen the build rewrote the exact decimal cases from the brief: written-out rows in
`decimal_cases.rs`, `decimal_sum_cases.rs` and `decimal_edge_cases.rs`, and a scan that
holds about 4.3 million pairs per operation against a rule computed in the test (X7, as
ruled on 2026-12-14). The orders, findings and checks are in
`docs/handoffs/NUMBERS_DECIMAL_CASES*.md` and `docs/reviews/NUMBERS_DECIMAL_CASES_*.md`.

**How.** Each fault is an exact text replacement in `crates/numbers/src/decimal.rs`, put back
after its run. Each run is `cargo test --locked --offline -p verity-numbers --test cases`,
the whole test program, and the failing tests and case names are taken from its output. Six
sound builds (controls) were run the same way and must pass. The faults come from the lead
(families `hand`, `shortcut`, `places`, `limit`, `power`, `multiply`, `name`,
`adversarial`) and from the other family's reviewer (`codex`, and `codex_own_minus`, the
same faults on a build whose `minus` does not call `plus`). The planting script is the
lead's review tooling and is not in the repository.

**Counts.** 134 faults planted, all built, all caught. Every one is caught by a scan and by
at least one written-out row. The six controls pass.

**Limits, stated plainly.**

- The 134 repeat one another on purpose: an earlier count found about 100 distinct
  behaviours.
- The case writer was told, in words, the families of faults that only the scan caught at
  first, and wrote rows aimed at them. So "caught by a written-out row" measures rows
  written to a described target; it says little about a fault nobody has thought of yet.
- A scan cannot catch a misreading of the brief that its rule shares with the build. The
  written-out rows are the guard for that. The nine experiments that plant such a shared
  misreading were not run against this scan.
- The Deep gate passed (13 s), but its automatic planting had nothing to plant: this change
  touches tests only, and the build is unchanged.
- Beyond these faults, the review rounds also planted wrong builds and weakenings of the
  scan's own guards; each failed at least one test. They are recorded in
  `docs/reviews/NUMBERS_DECIMAL_CASES_REVIEW_FINDINGS.md`, not here.

The rule column is the rule and brief statement the failing cases cite. The scan column
names the scan tests that failed (all in `decimal_scan.rs`). The last column names the
written-out tests that failed, with one failing case by name.

| Id | Rule | Fault planted | Caught by the scan | Caught by a written-out row |
|---|---|---|---|---|
| e001 | N8 Dec 3 | plus: two zeros return the first unchanged (`hand/both_zero_plus`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 6 failing cases, e.g. "N8 Dec 3 0 minus 0 with 18 places is 0 with 18 places" |
| e002 | N8 Dec 3 | plus: as lenient_zero_plus, for a zero first operand only (`hand/lenient_zero_first_plus`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 10 failing cases, e.g. "N8 Dec 3 0 with 18 places minus -1 is decimal_range: 10^18 at 18 places" |
| e003 | N8 Dec 3 | minus: where the difference will not fit and the second is zero, hand back the first (`hand/lenient_zero_minus`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 5 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e004 | N8 Dec 3 | plus: where the sum will not fit and one side is zero, hand back the other (`hand/lenient_zero_plus`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 16 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e005 | N8 Dec 3 | plus refuses a sum of exactly minus 18 nines (`hand/limit_strict_negative_plus`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 7 failing cases, e.g. "N8 Dec 3 -1 minus (18 nines less 1) is minus 18 nines" |
| e006 | N8 Dec 3 | plus refuses a sum of exactly 18 nines (`hand/limit_strict_plus`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_line_up_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 11 failing cases, e.g. "N8 Dec 3 -1 minus (18 nines less 1) is minus 18 nines" |
| e007 | N8 Dec 3 | minus on its own; plus: a zero first operand returns the second (`hand/native_minus_zero_first_plus`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 8 failing cases, e.g. "N8 Dec 3 0 with 18 places plus -1 is decimal_range: -10^18 at 18 places" |
| e008 | N8 Dec 3 | minus on its own; plus: a zero second operand returns the first (`hand/native_minus_zero_second_plus`) | decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 8 failing cases, e.g. "N8 Dec 3 -2.5 plus 0.000 is -2.500" |
| e009 | N8 Dec 3 | plus: a zero second operand returns a negative first unchanged (`hand/negative_zero_second_plus`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 9 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e010 | N8 Dec 3 | the largest power of ten used to line the digits up is 10^17 (`hand/power_one_short`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_line_up_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 13 failing cases, e.g. "N8 Dec 3 -1 minus -0.000000000000000001 is minus 18 nines at 18 places" |
| e011 | N8 Dec 3, N8: Dec 1 | plus carries the smaller count (brief X6 list) (`hand/smaller_count`) | decimal_minus_scan, decimal_plus_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_line_up_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 58 failing cases, e.g. "N8 Dec 3 -1 minus -0.000000000000000001 is minus 18 nines at 18 places" |
| e012 | N8 Dec 3 | minus: a zero first operand returns the second negated (`hand/zero_first_minus`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 9 failing cases, e.g. "N8 Dec 3 0 with 18 places minus -1 is decimal_range: 10^18 at 18 places" |
| e013 | N8 Dec 3 | plus: a zero first operand returns the second unchanged (`hand/zero_first_plus`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 17 failing cases, e.g. "N8 Dec 3 0 with 18 places minus -1 is decimal_range: 10^18 at 18 places" |
| e014 | N2 Gen 7, N8 Dec 4, N8: Dec 1 | multiply: a zero first operand returns itself (`hand/zero_first_times`) | decimal_multiply_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases, refusal_cases::every_refusal_caused_cases -- 9 failing cases, e.g. "N2 Gen 7 R10 Dec 4 refuses with decimal_range" |
| e015 | N8 Dec 3 | plus: a zero operand's places are left out of the count (`hand/zero_places_not_counted`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 15 failing cases, e.g. "N8 Dec 3 -2.5 minus 0.000 is -2.500" |
| e016 | N8 Dec 4 | multiply: a zero product that fits takes the first operand's places (`hand/zero_product_first_places`) | decimal_multiply_scan | decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases -- 6 failing cases, e.g. "N8 Dec 4 exact multiply X12 over the seeded sample: the number of pairs that differ from the rule; the first of them: ["(2468, 6) and (0, 1)" |
| e017 | N8 Dec 4 | multiply: a zero product that fits is given no places (`hand/zero_product_no_places`) | decimal_multiply_scan | decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases -- 6 failing cases, e.g. "N8 Dec 4 exact multiply X12 over the seeded sample: the number of pairs that differ from the rule; the first of them: ["(2468, 6) and (0, 1)" |
| e018 | N8 Dec 3 | minus: a zero second operand returns the first unchanged (`hand/zero_second_minus`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 8 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e019 | N8 Dec 3 | plus: a zero second operand returns the first unchanged (`hand/zero_second_plus`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 16 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e020 | N8 Dec 3 | plus: as zero_second_plus, but only where the true sum fits (`hand/zero_second_plus_if_fits`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 10 failing cases, e.g. "N8 Dec 3 -2.5 minus 0.000 is -2.500" |
| e021 | N2 Gen 7, N8 Dec 4, N8: Dec 1 | multiply: a zero second operand returns itself (`hand/zero_second_times`) | decimal_multiply_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases, refusal_cases::every_refusal_caused_cases -- 8 failing cases, e.g. "N2 Gen 7 R10 Dec 4 refuses with decimal_range" |
| e022 | N8 Dec 3, N8: Dec 1 | a zero sum is given no places (`hand/zero_sum_no_places`) | decimal_minus_scan, decimal_plus_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 18 failing cases, e.g. "N8 Dec 3 -0.1 plus 0.1 is 0.0" |
| e023 | N2 Gen 7, N8 Dec 4, N8: Dec 1 | multiply: a zero product carries the larger count, not the sum (`hand/zero_times_larger_count`) | decimal_multiply_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases, refusal_cases::every_refusal_caused_cases -- 9 failing cases, e.g. "N2 Gen 7 R10 Dec 4 refuses with decimal_range" |
| e024 | N8 Dec 3 | minus: zero both, other side any, taken always: hands back the other side unchanged (`minus/zero_both/any/always`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 3 failing cases, e.g. "N8 Dec 3 0 minus 0 with 18 places is 0 with 18 places" |
| e025 | N8 Dec 3 | minus: zero first, other side any, taken always: hands back the other side unchanged (`minus/zero_first/any/always`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 9 failing cases, e.g. "N8 Dec 3 0 with 18 places minus -1 is decimal_range: 10^18 at 18 places" |
| e026 | N8 Dec 3 | minus: zero first, other side any, taken where_it_does_not: hands back the other side unchanged (`minus/zero_first/any/where_it_does_not`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 6 failing cases, e.g. "N8 Dec 3 0 with 18 places minus -1 is decimal_range: 10^18 at 18 places" |
| e027 | N8 Dec 3 | minus: zero first, other side any, taken where_it_fits: hands back the other side unchanged (`minus/zero_first/any/where_it_fits`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 5 failing cases, e.g. "N8 Dec 3 0 with 18 places minus 0 is 0 with 18 places" |
| e028 | N8 Dec 3 | minus: zero first, other side negative, taken always: hands back the other side unchanged (`minus/zero_first/negative/always`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 5 failing cases, e.g. "N8 Dec 3 0 with 18 places minus -1 is decimal_range: 10^18 at 18 places" |
| e029 | N8 Dec 3 | minus: zero first, other side negative, taken where_it_does_not: hands back the other side unchanged (`minus/zero_first/negative/where_it_does_not`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 4 failing cases, e.g. "N8 Dec 3 0 with 18 places minus -1 is decimal_range: 10^18 at 18 places" |
| e030 | N8 Dec 3 | minus: zero first, other side negative, taken where_it_fits: hands back the other side unchanged (`minus/zero_first/negative/where_it_fits`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 3 failing cases, e.g. "N8 Dec 3 0.000 minus -2.5 is 2.500" |
| e031 | N8 Dec 3 | minus: zero first, other side positive, taken always: hands back the other side unchanged (`minus/zero_first/positive/always`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 5 failing cases, e.g. "N8 Dec 3 0 with 18 places minus 1 is decimal_range: -10^18 at 18 places" |
| e032 | N8 Dec 3 | minus: zero first, other side positive, taken where_it_does_not: hands back the other side unchanged (`minus/zero_first/positive/where_it_does_not`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 4 failing cases, e.g. "N8 Dec 3 0 with 18 places minus 1 is decimal_range: -10^18 at 18 places" |
| e033 | N8 Dec 3 | minus: zero first, other side positive, taken where_it_fits: hands back the other side unchanged (`minus/zero_first/positive/where_it_fits`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 3 failing cases, e.g. "N8 Dec 3 0.000 minus 2.5 is -2.500" |
| e034 | N8 Dec 3 | minus: zero second, other side any, taken always: hands back the other side unchanged (`minus/zero_second/any/always`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 8 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e035 | N8 Dec 3 | minus: zero second, other side any, taken where_it_does_not: hands back the other side unchanged (`minus/zero_second/any/where_it_does_not`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 5 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e036 | N8 Dec 3 | minus: zero second, other side any, taken where_it_fits: hands back the other side unchanged (`minus/zero_second/any/where_it_fits`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 5 failing cases, e.g. "N8 Dec 3 -2.5 minus 0.000 is -2.500" |
| e037 | N8 Dec 3 | minus: zero second, other side negative, taken always: hands back the other side unchanged (`minus/zero_second/negative/always`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 5 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e038 | N8 Dec 3 | minus: zero second, other side negative, taken where_it_does_not: hands back the other side unchanged (`minus/zero_second/negative/where_it_does_not`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 4 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e039 | N8 Dec 3 | minus: zero second, other side negative, taken where_it_fits: hands back the other side unchanged (`minus/zero_second/negative/where_it_fits`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 3 failing cases, e.g. "N8 Dec 3 -2.5 minus 0.000 is -2.500" |
| e040 | N8 Dec 3 | minus: zero second, other side positive, taken always: hands back the other side unchanged (`minus/zero_second/positive/always`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 4 failing cases, e.g. "N8 Dec 3 18 nines minus 0.0 is decimal_range: 19 digits at 1 place" |
| e041 | N8 Dec 3 | minus: zero second, other side positive, taken where_it_does_not: hands back the other side unchanged (`minus/zero_second/positive/where_it_does_not`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 3 failing cases, e.g. "N8 Dec 3 18 nines minus 0.0 is decimal_range: 19 digits at 1 place" |
| e042 | N8 Dec 3 | minus: zero second, other side positive, taken where_it_fits: hands back the other side unchanged (`minus/zero_second/positive/where_it_fits`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 3 failing cases, e.g. "N8 Dec 3 2.5 minus 0.000 is 2.500" |
| e043 | N8 Dec 3 | plus: zero both, other side any, taken always: hands back the other side unchanged (`plus/zero_both/any/always`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 6 failing cases, e.g. "N8 Dec 3 0 minus 0 with 18 places is 0 with 18 places" |
| e044 | N8 Dec 3 | plus: zero first, other side any, taken always: hands back the other side unchanged (`plus/zero_first/any/always`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 17 failing cases, e.g. "N8 Dec 3 0 with 18 places minus -1 is decimal_range: 10^18 at 18 places" |
| e045 | N8 Dec 3 | plus: zero first, other side any, taken where_it_does_not: hands back the other side unchanged (`plus/zero_first/any/where_it_does_not`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 10 failing cases, e.g. "N8 Dec 3 0 with 18 places minus -1 is decimal_range: 10^18 at 18 places" |
| e046 | N8 Dec 3 | plus: zero first, other side any, taken where_it_fits: hands back the other side unchanged (`plus/zero_first/any/where_it_fits`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 11 failing cases, e.g. "N8 Dec 3 0 with 18 places minus 0 is 0 with 18 places" |
| e047 | N8 Dec 3 | plus: zero first, other side negative, taken always: hands back the other side unchanged (`plus/zero_first/negative/always`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 10 failing cases, e.g. "N8 Dec 3 0 with 18 places minus 1 is decimal_range: -10^18 at 18 places" |
| e048 | N8 Dec 3 | plus: zero first, other side negative, taken where_it_does_not: hands back the other side unchanged (`plus/zero_first/negative/where_it_does_not`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 7 failing cases, e.g. "N8 Dec 3 0 with 18 places minus 1 is decimal_range: -10^18 at 18 places" |
| e049 | N8 Dec 3 | plus: zero first, other side negative, taken where_it_fits: hands back the other side unchanged (`plus/zero_first/negative/where_it_fits`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 7 failing cases, e.g. "N8 Dec 3 0 with 18 places plus -5 at 17 places is -50 at 18 places" |
| e050 | N8 Dec 3 | plus: zero first, other side positive, taken always: hands back the other side unchanged (`plus/zero_first/positive/always`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 9 failing cases, e.g. "N8 Dec 3 0 with 18 places minus -1 is decimal_range: 10^18 at 18 places" |
| e051 | N8 Dec 3 | plus: zero first, other side positive, taken where_it_does_not: hands back the other side unchanged (`plus/zero_first/positive/where_it_does_not`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 7 failing cases, e.g. "N8 Dec 3 0 with 18 places minus -1 is decimal_range: 10^18 at 18 places" |
| e052 | N8 Dec 3 | plus: zero first, other side positive, taken where_it_fits: hands back the other side unchanged (`plus/zero_first/positive/where_it_fits`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 6 failing cases, e.g. "N8 Dec 3 0.000 minus -2.5 is 2.500" |
| e053 | N8 Dec 3 | plus: zero second, other side any, taken always: hands back the other side unchanged (`plus/zero_second/any/always`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 16 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e054 | N8 Dec 3 | plus: zero second, other side any, taken where_it_does_not: hands back the other side unchanged (`plus/zero_second/any/where_it_does_not`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 10 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e055 | N8 Dec 3 | plus: zero second, other side any, taken where_it_fits: hands back the other side unchanged (`plus/zero_second/any/where_it_fits`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 10 failing cases, e.g. "N8 Dec 3 -2.5 minus 0.000 is -2.500" |
| e056 | N8 Dec 3 | plus: zero second, other side negative, taken always: hands back the other side unchanged (`plus/zero_second/negative/always`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 9 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e057 | N8 Dec 3 | plus: zero second, other side negative, taken where_it_does_not: hands back the other side unchanged (`plus/zero_second/negative/where_it_does_not`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 7 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e058 | N8 Dec 3 | plus: zero second, other side negative, taken where_it_fits: hands back the other side unchanged (`plus/zero_second/negative/where_it_fits`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 6 failing cases, e.g. "N8 Dec 3 -2.5 minus 0.000 is -2.500" |
| e059 | N8 Dec 3 | plus: zero second, other side positive, taken always: hands back the other side unchanged (`plus/zero_second/positive/always`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 9 failing cases, e.g. "N8 Dec 3 1 plus 0 with 18 places is decimal_range: 10^18 at 18 places" |
| e060 | N8 Dec 3 | plus: zero second, other side positive, taken where_it_does_not: hands back the other side unchanged (`plus/zero_second/positive/where_it_does_not`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 7 failing cases, e.g. "N8 Dec 3 1 plus 0 with 18 places is decimal_range: 10^18 at 18 places" |
| e061 | N8 Dec 3 | plus: zero second, other side positive, taken where_it_fits: hands back the other side unchanged (`plus/zero_second/positive/where_it_fits`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 6 failing cases, e.g. "N8 Dec 3 2 plus 0.0 is 2.0: the larger count, though that side is zero" |
| e062 | N8 Dec 3 | plus_with_own_minus: zero both, other side any, taken always: hands back the other side unchanged (`plus_with_own_minus/zero_both/any/always`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 3 failing cases, e.g. "N8 Dec 3 0.0 plus 0.000 is 0.000" |
| e063 | N8 Dec 3 | plus_with_own_minus: zero first, other side any, taken always: hands back the other side unchanged (`plus_with_own_minus/zero_first/any/always`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 8 failing cases, e.g. "N8 Dec 3 0 with 18 places plus -1 is decimal_range: -10^18 at 18 places" |
| e064 | N8 Dec 3 | plus_with_own_minus: zero first, other side any, taken where_it_does_not: hands back the other side unchanged (`plus_with_own_minus/zero_first/any/where_it_does_not`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 4 failing cases, e.g. "N8 Dec 3 0 with 18 places plus -1 is decimal_range: -10^18 at 18 places" |
| e065 | N8 Dec 3 | plus_with_own_minus: zero first, other side any, taken where_it_fits: hands back the other side unchanged (`plus_with_own_minus/zero_first/any/where_it_fits`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 6 failing cases, e.g. "N8 Dec 3 0 with 18 places plus -5 at 17 places is -50 at 18 places" |
| e066 | N8 Dec 3 | plus_with_own_minus: zero first, other side negative, taken always: hands back the other side unchanged (`plus_with_own_minus/zero_first/negative/always`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 5 failing cases, e.g. "N8 Dec 3 0 with 18 places plus -1 is decimal_range: -10^18 at 18 places" |
| e067 | N8 Dec 3 | plus_with_own_minus: zero first, other side negative, taken where_it_does_not: hands back the other side unchanged (`plus_with_own_minus/zero_first/negative/where_it_does_not`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 3 failing cases, e.g. "N8 Dec 3 0 with 18 places plus -1 is decimal_range: -10^18 at 18 places" |
| e068 | N8 Dec 3 | plus_with_own_minus: zero first, other side negative, taken where_it_fits: hands back the other side unchanged (`plus_with_own_minus/zero_first/negative/where_it_fits`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 4 failing cases, e.g. "N8 Dec 3 0 with 18 places plus -5 at 17 places is -50 at 18 places" |
| e069 | N8 Dec 3 | plus_with_own_minus: zero first, other side positive, taken always: hands back the other side unchanged (`plus_with_own_minus/zero_first/positive/always`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 4 failing cases, e.g. "N8 Dec 3 0.0 plus 18 nines is decimal_range: 19 digits at 1 place" |
| e070 | N8 Dec 3 | plus_with_own_minus: zero first, other side positive, taken where_it_does_not: hands back the other side unchanged (`plus_with_own_minus/zero_first/positive/where_it_does_not`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 3 failing cases, e.g. "N8 Dec 3 0.0 plus 18 nines is decimal_range: 19 digits at 1 place" |
| e071 | N8 Dec 3 | plus_with_own_minus: zero first, other side positive, taken where_it_fits: hands back the other side unchanged (`plus_with_own_minus/zero_first/positive/where_it_fits`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 3 failing cases, e.g. "N8 Dec 3 0.000 plus 2.5 is 2.500" |
| e072 | N8 Dec 3 | plus_with_own_minus: zero second, other side any, taken always: hands back the other side unchanged (`plus_with_own_minus/zero_second/any/always`) | decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 8 failing cases, e.g. "N8 Dec 3 -2.5 plus 0.000 is -2.500" |
| e073 | N8 Dec 3 | plus_with_own_minus: zero second, other side any, taken where_it_does_not: hands back the other side unchanged (`plus_with_own_minus/zero_second/any/where_it_does_not`) | decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 5 failing cases, e.g. "N8 Dec 3 1 plus 0 with 18 places is decimal_range: 10^18 at 18 places" |
| e074 | N8 Dec 3 | plus_with_own_minus: zero second, other side any, taken where_it_fits: hands back the other side unchanged (`plus_with_own_minus/zero_second/any/where_it_fits`) | decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 5 failing cases, e.g. "N8 Dec 3 -2.5 plus 0.000 is -2.500" |
| e075 | N8 Dec 3 | plus_with_own_minus: zero second, other side negative, taken always: hands back the other side unchanged (`plus_with_own_minus/zero_second/negative/always`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 4 failing cases, e.g. "N8 Dec 3 -2.5 plus 0.000 is -2.500" |
| e076 | N8 Dec 3 | plus_with_own_minus: zero second, other side negative, taken where_it_does_not: hands back the other side unchanged (`plus_with_own_minus/zero_second/negative/where_it_does_not`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 3 failing cases, e.g. "N8 Dec 3 minus 18 nines plus 0.000 is decimal_range: 21 digits at 3 places" |
| e077 | N8 Dec 3 | plus_with_own_minus: zero second, other side negative, taken where_it_fits: hands back the other side unchanged (`plus_with_own_minus/zero_second/negative/where_it_fits`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 3 failing cases, e.g. "N8 Dec 3 -2.5 plus 0.000 is -2.500" |
| e078 | N8 Dec 3 | plus_with_own_minus: zero second, other side positive, taken always: hands back the other side unchanged (`plus_with_own_minus/zero_second/positive/always`) | decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 5 failing cases, e.g. "N8 Dec 3 1 plus 0 with 18 places is decimal_range: 10^18 at 18 places" |
| e079 | N8 Dec 3 | plus_with_own_minus: zero second, other side positive, taken where_it_does_not: hands back the other side unchanged (`plus_with_own_minus/zero_second/positive/where_it_does_not`) | decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 4 failing cases, e.g. "N8 Dec 3 1 plus 0 with 18 places is decimal_range: 10^18 at 18 places" |
| e080 | N8 Dec 3 | plus_with_own_minus: zero second, other side positive, taken where_it_fits: hands back the other side unchanged (`plus_with_own_minus/zero_second/positive/where_it_fits`) | decimal_plus_scan | decimal_cases::decimal_exact_cases -- 3 failing cases, e.g. "N8 Dec 3 2 plus 0.0 is 2.0: the larger count, though that side is zero" |
| e081 | G1 Dec 3, G1 Gen 1, N8 Dec 3, N8: Dec 1 | negating a zero drops its places (`negate/zero_no_places`) | decimal_minus_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases, general_cases::one_spelling_cases -- 11 failing cases, e.g. "G1 Dec 3 0.00 negated is 0.00" |
| e082 | N8 Dec 3 | plus carries the first operand's count (`plus/count_first`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_line_up_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 32 failing cases, e.g. "N8 Dec 3 -1 minus -0.000000000000000001 is minus 18 nines at 18 places" |
| e083 | N8 Dec 3, N8: Dec 1 | plus carries the second operand's count (`plus/count_second`) | decimal_minus_scan, decimal_plus_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_line_up_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 30 failing cases, e.g. "N8 Dec 3 -1234.5678 plus 987.65 is -246.9178" |
| e084 | N8 Dec 3, N8: Dec 1 | plus carries the smaller count (`plus/count_smaller`) | decimal_minus_scan, decimal_plus_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_line_up_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 58 failing cases, e.g. "N8 Dec 3 -1 minus -0.000000000000000001 is minus 18 nines at 18 places" |
| e085 | N8 Dec 3 | a zero operand's places are left out of the count (`plus/zero_places_not_counted`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 15 failing cases, e.g. "N8 Dec 3 -2.5 minus 0.000 is -2.500" |
| e086 | N8 Dec 3, N8: Dec 1 | a zero sum is given no places (`plus/zero_sum_no_places`) | decimal_minus_scan, decimal_plus_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 18 failing cases, e.g. "N8 Dec 3 -0.1 plus 0.1 is 0.0" |
| e087 | N8 Dec 3, N8: Dec 1 | a zero sum carries the smaller count (`plus/zero_sum_smaller_count`) | decimal_minus_scan, decimal_plus_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 11 failing cases, e.g. "N8 Dec 3 0 minus 0 with 18 places is 0 with 18 places" |
| e088 | N8 Dec 3 | plus refuses a sum of exactly 18 nines (`plus/refuses_18_nines`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_line_up_cases -- 6 failing cases, e.g. "N8 Dec 3 18 nines less 1, plus 1, is 18 nines" |
| e089 | N8 Dec 3 | plus refuses a sum of 18 nines, either sign (`plus/refuses_18_nines_either_sign`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_line_up_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 11 failing cases, e.g. "N8 Dec 3 -1 minus (18 nines less 1) is minus 18 nines" |
| e090 | N8 Dec 3 | plus refuses a sum of exactly minus 18 nines (`plus/refuses_minus_18_nines`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 7 failing cases, e.g. "N8 Dec 3 -1 minus (18 nines less 1) is minus 18 nines" |
| e091 | N8 Dec 3 | plus takes a sum of exactly 10^18, either sign (`plus/takes_10_to_18`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 12 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e092 | N8 Dec 3 | plus takes any sum that fits 64 bits (`plus/takes_any_64_bits`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 16 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e093 | N8 Dec 3 | plus: a sum that will not fit drops trailing zeros and places until it does (`plus/trims_to_fit`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 17 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e094 | N8 Dec 3 | the largest power of ten used to line digits up is 10^1 (`line_up/power_stops_at_10_to_1`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_line_up_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 42 failing cases, e.g. "N8 Dec 3 -1 minus -0.000000000000000001 is minus 18 nines at 18 places" |
| e095 | N8 Dec 3 | the largest power of ten used to line digits up is 10^17 (`line_up/power_stops_at_10_to_17`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_line_up_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 13 failing cases, e.g. "N8 Dec 3 -1 minus -0.000000000000000001 is minus 18 nines at 18 places" |
| e096 | N8 Dec 3 | the largest power of ten used to line digits up is 10^2 (`line_up/power_stops_at_10_to_2`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_line_up_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 31 failing cases, e.g. "N8 Dec 3 -1 minus -0.000000000000000001 is minus 18 nines at 18 places" |
| e097 | N8 Dec 3 | the largest power of ten used to line digits up is 10^9 (`line_up/power_stops_at_10_to_9`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_line_up_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 22 failing cases, e.g. "N8 Dec 3 -1 minus -0.000000000000000001 is minus 18 nines at 18 places" |
| e098 | N2 Gen 7, N8 Dec 4, N8: Dec 1 | multiply carries the larger count, not the sum (`multiply/count_larger`) | decimal_multiply_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases, refusal_cases::every_refusal_caused_cases -- 18 failing cases, e.g. "N2 Gen 7 R10 Dec 4 refuses with decimal_range" |
| e099 | N2 Gen 7, N8 Dec 4, N8: Dec 1 | multiply: a product of too many places drops trailing zeros until it fits (`multiply/trims_to_fit`) | decimal_multiply_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, refusal_cases::every_refusal_caused_cases -- 6 failing cases, e.g. "N2 Gen 7 R10 Dec 4 refuses with decimal_range" |
| e100 | N2 Gen 7, N8 Dec 4, N8: Dec 1 | multiply: a zero product of more than 18 places is handed back at 18 (`multiply/zero_capped_at_18`) | decimal_multiply_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, refusal_cases::every_refusal_caused_cases -- 5 failing cases, e.g. "N2 Gen 7 R10 Dec 4 refuses with decimal_range" |
| e101 | N2 Gen 7, N8 Dec 4, N8: Dec 1 | multiply: a zero first operand returns itself (`multiply/zero_first_returns_itself`) | decimal_multiply_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases, refusal_cases::every_refusal_caused_cases -- 9 failing cases, e.g. "N2 Gen 7 R10 Dec 4 refuses with decimal_range" |
| e102 | N2 Gen 7, N8 Dec 4, N8: Dec 1 | multiply: any zero product carries the larger count, unchecked (`multiply/zero_larger_count_unchecked`) | decimal_multiply_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases, refusal_cases::every_refusal_caused_cases -- 9 failing cases, e.g. "N2 Gen 7 R10 Dec 4 refuses with decimal_range" |
| e103 | N2 Gen 7, N8 Dec 4, N8: Dec 1 | multiply: any zero product is plain 0, unchecked (`multiply/zero_no_places_unchecked`) | decimal_multiply_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases, refusal_cases::every_refusal_caused_cases -- 9 failing cases, e.g. "N2 Gen 7 R10 Dec 4 refuses with decimal_range" |
| e104 | N8 Dec 4 | multiply: a zero product that fits is given no places (`multiply/zero_product_no_places`) | decimal_multiply_scan | decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases -- 6 failing cases, e.g. "N8 Dec 4 exact multiply X12 over the seeded sample: the number of pairs that differ from the rule; the first of them: ["(2468, 6) and (0, 1)" |
| e105 | N8 Dec 4 | multiply: a zero product that fits is given the first places (`multiply/zero_product_the_first_places`) | decimal_multiply_scan | decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases -- 6 failing cases, e.g. "N8 Dec 4 exact multiply X12 over the seeded sample: the number of pairs that differ from the rule; the first of them: ["(2468, 6) and (0, 1)" |
| e106 | N8 Dec 4 | multiply: a zero product that fits is given the larger places (`multiply/zero_product_the_larger_places`) | decimal_multiply_scan | decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases -- 6 failing cases, e.g. "N8 Dec 4 exact multiply X12 over the seeded sample: the number of pairs that differ from the rule; the first of them: ["(2468, 6) and (0, 1)" |
| e107 | N8 Dec 4 | multiply: a zero product that fits is given the second places (`multiply/zero_product_the_second_places`) | decimal_multiply_scan | decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases -- 6 failing cases, e.g. "N8 Dec 4 exact multiply X12 over the seeded sample: the number of pairs that differ from the rule; the first of them: ["(2468, 6) and (0, 1)" |
| e108 | N8 Dec 4 | multiply: a zero product that fits is given the smaller places (`multiply/zero_product_the_smaller_places`) | decimal_multiply_scan | decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases -- 6 failing cases, e.g. "N8 Dec 4 exact multiply X12 over the seeded sample: the number of pairs that differ from the rule; the first of them: ["(2468, 6) and (0, 1)" |
| e109 | N2 Gen 7, N8 Dec 4, N8: Dec 1 | multiply: a zero second operand returns itself (`multiply/zero_second_returns_itself`) | decimal_multiply_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases, refusal_cases::every_refusal_caused_cases -- 8 failing cases, e.g. "N2 Gen 7 R10 Dec 4 refuses with decimal_range" |
| e110 | N2 Gen 7, N8 Dec 4, N8: Dec 1 | multiply refuses as ratio_range (`multiply/refuses_under_wrong_name`) | decimal_multiply_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases, refusal_cases::every_refusal_caused_cases -- 16 failing cases, e.g. "N2 Gen 7 R10 Dec 4 refuses with decimal_range" |
| e111 | N2 Gen 7, N8 Dec 3, N8: Dec 1 | plus refuses a sum that will not fit as length_range (`plus/refuses_under_wrong_name`) | decimal_minus_scan, decimal_plus_scan | build_cases::build_cases, decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_line_up_cases, decimal_sum_cases::decimal_zero_and_limit_cases, refusal_cases::every_refusal_caused_cases -- 31 failing cases, e.g. "N2 Gen 7 R10 Dec 3 refuses with decimal_range" |
| e112 | N8 Dec 3 | the power of ten for a gap of exactly 13 places is one too small (`line_up/power_wrong_at_gap_13`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_line_up_cases -- 5 failing cases, e.g. "N8 Dec 3 gap 13: 3 plus 7 at 13 places is 30000000000007 at 13 places" |
| e113 | N8 Dec 3 | the power of ten for a gap of exactly 5 places is one too small (`line_up/power_wrong_at_gap_5`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_line_up_cases -- 5 failing cases, e.g. "N8 Dec 3 gap 5: 3 at 1 place plus 7 at 6 places is 300007 at 6 places" |
| e114 | N8 Dec 3 | digits are lined up in 64 bits, wrapping (`line_up/scaled_in_64_bits_wrapping`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_line_up_cases -- 8 failing cases, e.g. "N8 Dec 3 Gen 3 -184467440737095516 minus 0.16 is decimal_range: -2^64" |
| e115 | N8 Dec 4 | multiply forms the product in 64 bits, wrapping (`multiply/product_in_64_bits_wrapping`) | decimal_multiply_scan | decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases -- 5 failing cases, e.g. "N8 Dec 4 Gen 3 exact: (2^32 - 1) squared is decimal_range: 20 digits" |
| e116 | N8 Dec 3 | plus is one too large where both sides have 4 to 12 digits (`plus/wrong_only_for_mid_sized_digits`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_line_up_cases -- 11 failing cases, e.g. "N8 Dec 3 -1234.5678 plus 987.65 is -246.9178" |
| e117 | N8 Dec 3 | Codex substitution, exactly as given: left scale (`codex/left scale`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 11 failing cases, e.g. "N8 Dec 3 0 with 18 places minus 0 is 0 with 18 places" |
| e118 | N8 Dec 3 | Codex substitution, exactly as given: negative nonzero (`codex/negative nonzero`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 9 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e119 | N8 Dec 3 | Codex substitution, exactly as given: place limit (`codex/place limit`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 7 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e120 | N8 Dec 3 | Codex substitution, exactly as given: right scale (`codex/right scale`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 10 failing cases, e.g. "N8 Dec 3 -2.5 minus 0.000 is -2.500" |
| e121 | N8 Dec 3 | Codex substitution, exactly as given: skip adding zero (`codex/skip adding zero`) | decimal_minus_scan, decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 16 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e122 | N8 Dec 3 | Codex substitution, exactly as given: subtract zero (`codex/subtract zero`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 8 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e123 | N8 Dec 3 | Codex substitution, exactly as given: zero minus (`codex/zero minus`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 9 failing cases, e.g. "N8 Dec 3 0 with 18 places minus -1 is decimal_range: 10^18 at 18 places" |
| e124 | N8 Dec 4 | Codex substitution, exactly as given: zero product (`codex/zero product`) | decimal_multiply_scan | decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases -- 6 failing cases, e.g. "N8 Dec 4 exact multiply X12 over the seeded sample: the number of pairs that differ from the rule; the first of them: ["(2468, 6) and (0, 1)" |
| e125 | N8 Dec 3 | Codex substitution, exactly as given: zero with zero (`codex/zero with zero`) | decimal_minus_scan, decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 6 failing cases, e.g. "N8 Dec 3 0 minus 0 with 18 places is 0 with 18 places" |
| e126 | N8 Dec 3 | the same fault on a build whose minus does not call plus: left scale (`codex_own_minus/left scale`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 6 failing cases, e.g. "N8 Dec 3 0 with 18 places plus -5 at 17 places is -50 at 18 places" |
| e127 | N8 Dec 3 | the same fault on a build whose minus does not call plus: negative nonzero (`codex_own_minus/negative nonzero`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 4 failing cases, e.g. "N8 Dec 3 -2.5 plus 0.000 is -2.500" |
| e128 | N8 Dec 3 | the same fault on a build whose minus does not call plus: place limit (`codex_own_minus/place limit`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 3 failing cases, e.g. "N8 Dec 3 1 plus 0 with 18 places is decimal_range: 10^18 at 18 places" |
| e129 | N8 Dec 3 | the same fault on a build whose minus does not call plus: right scale (`codex_own_minus/right scale`) | decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 5 failing cases, e.g. "N8 Dec 3 -2.5 plus 0.000 is -2.500" |
| e130 | N8 Dec 3 | the same fault on a build whose minus does not call plus: skip adding zero (`codex_own_minus/skip adding zero`) | decimal_plus_scan | decimal_cases::decimal_exact_cases, decimal_sum_cases::decimal_zero_and_limit_cases -- 8 failing cases, e.g. "N8 Dec 3 -2.5 plus 0.000 is -2.500" |
| e131 | N8 Dec 3 | the same fault on a build whose minus does not call plus: subtract zero (`codex_own_minus/subtract zero`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 8 failing cases, e.g. "N8 Dec 3 -1 minus 0 with 18 places is decimal_range: -10^18 at 18 places" |
| e132 | N8 Dec 3 | the same fault on a build whose minus does not call plus: zero minus (`codex_own_minus/zero minus`) | decimal_minus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 9 failing cases, e.g. "N8 Dec 3 0 with 18 places minus -1 is decimal_range: 10^18 at 18 places" |
| e133 | N8 Dec 4 | the same fault on a build whose minus does not call plus: zero product (`codex_own_minus/zero product`) | decimal_multiply_scan | decimal_cases::decimal_exact_cases, decimal_edge_cases::decimal_edge_cases -- 6 failing cases, e.g. "N8 Dec 4 exact multiply X12 over the seeded sample: the number of pairs that differ from the rule; the first of them: ["(2468, 6) and (0, 1)" |
| e134 | N8 Dec 3 | the same fault on a build whose minus does not call plus: zero with zero (`codex_own_minus/zero with zero`) | decimal_plus_scan | decimal_sum_cases::decimal_zero_and_limit_cases -- 3 failing cases, e.g. "N8 Dec 3 0.0 plus 0.000 is 0.000" |

| Control | What it is | Result |
|---|---|---|
| `control/sound_shortcut_times` | NOT a fault: a zero product is worked without multiplying | all tests passed |
| `control/none` | no fault | all tests passed |
| `control/own_minus` | NOT a fault: minus worked on its own | all tests passed |
| `control/plus_worked_in_64_bits` | NOT a fault: plus worked in checked 64 bits, refusing on overflow | all tests passed |
| `control/sound_shortcut` | NOT a fault: a zero with no more places returns the other side | all tests passed |
| `control/product_in_64_bits_checked` | NOT a fault: multiply forms the product in checked 64 bits | all tests passed |
