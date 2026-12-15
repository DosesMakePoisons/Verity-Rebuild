# Numbers: the two builds run against each other (W1)

Run 2026-12-10. The builds are the copies in `first/` and `twin/`. Neither copy was changed: the
checksum of every file in each was the same before and after.

**Result: no difference.** On 81,712,059 inputs to single operations and 100,000 chains the two
builds gave the same answer every time. No input made either return `working_fault`, and
neither panicked. 355,992 of those inputs were worked a third way, and all agree with both.

## 1. What was run

- **Seed:** 20261210 (SplitMix64, with its own start for each operation and each piece of work),
  so the run repeats exactly.
- **Single operations:** 11,711,819 paired limits, 240 sums aimed at 2^127, and 1,000,000 draws
  for each of 70 entries: 62 operations, 6 orders and 2 equalities. The 62 operations had
  71,528,130 inputs.
- **Chains:** 100,000, with 10,848,035 levels; 20,139 have the full 300 levels, and 12,218 of
  those ran to the top with nothing refused on the way.
- The same inputs were run again with the language's overflow checks on in both builds. The
  counts were the same and nothing panicked.

**What was compared.** The value; the loss, as top and bottom or as the mark's name; the cause;
the refusal's name and its whole wording. Equality, order, `max` and `min` were compared as
operations of their own. The closed lists were compared in full (335 lines, none different):
the nine constants, the eleven refusals with their wording, the twelve roundings, the marks and
the quarter turns, each with its equality table. The plan fixes no `Debug` text (section 4).

**How an unrounded count was compared.** Nothing public reads one back (Chi 9). So its top and
bottom were read from the `Debug` text of each build, where both name the fields `top` and
`bottom`, and compared as numbers. Counts were also rounded, which is the public way to see one.

**Inputs.** The paired limits are 0, 1, -1, 2^53-1, 2^53, 2^62, 2^63-1, the smallest i64, 18
digits and 19, 18 places and 19, the quarter and half turns, each with neighbours. The draws
spread over every size in bits. Some were bent toward halves and one part to a side of a half,
toward the ends of each type, toward shared odd factors, and toward 2^127.
For a double: every exponent, subnormals, both zeros, infinities, not-a-numbers, halves, values
at each type's end, measures that share factors with the double, and bottoms close to 2^127.

**Full pairing has a limit.** Where every pairing would pass a million inputs, a shorter list was
paired. It is shortest for the ten unrounded operations that take six or seven numbers: there
19 chosen ratios stand for all the pairs of tops and bottoms. The draws cover the rest.

### 1.1 The 62 operations

"An operand refused" counts inputs where a ratio, count or decimal could not be made, so the
operation itself was not reached; that refusal was compared too. "Halves" counts losses of 1/2
or -1/2. "At a limit" counts results exactly at an end of their type. The last column is the
number of inputs also worked the third way. Every row had 0 differences, 0 `working_fault` and
0 panics.

| What was run | Inputs | An operand refused | `Ok` | Refused | Lost something | Halves | At a limit | Third working |
|---|---|---|---|---|---|---|---|---|
| `Ratio::new` | 1,008,836 | 0 | 1,005,648 | 3,188 | 0 | 0 | 39,256 | 4,982 |
| `Ratio::multiply` | 1,331,776 | 52,648 | 510,456 | 768,672 | 0 | 0 | 19,300 | 5,104 |
| `Ratio::turn_over` | 1,008,836 | 3,178 | 985,615 | 20,043 | 0 | 0 | 39,364 | 4,916 |
| `Ratio::negate` | 1,008,836 | 3,193 | 1,005,643 | 0 | 0 | 0 | 39,486 | 4,984 |
| `Ratio::plus` | 1,331,776 | 52,551 | 415,824 | 863,401 | 0 | 0 | 8,567 | 4,900 |
| `Ratio::minus` | 1,331,776 | 52,626 | 415,763 | 863,387 | 0 | 0 | 8,586 | 4,942 |
| `Length::new` | 1,000,094 | 0 | 905,439 | 94,655 | 0 | 0 | 3,694 | 4,997 |
| `Length::plus` | 1,001,225 | 2,348 | 906,119 | 92,758 | 0 | 0 | 1,592 | 4,973 |
| `Length::minus` | 1,001,225 | 2,225 | 906,772 | 92,228 | 0 | 0 | 1,573 | 5,051 |
| `Length::negate` | 1,000,035 | 1,101 | 998,934 | 0 | 0 | 0 | 25,131 | 4,989 |
| `Length::scale` | 1,927,780 | 74,273 | 1,489,705 | 363,802 | 1,317,806 | 113,527 | 13,988 | 5,078 |
| `Length::scale_to_child_steps` | 1,927,780 | 74,253 | 1,347,100 | 506,427 | 1,167,717 | 105,166 | 9,803 | 4,916 |
| `Length::to_child_steps` | 1,000,035 | 1,111 | 742,047 | 256,877 | 0 | 0 | 0 | 5,029 |
| `ChildSteps::new` | 1,000,094 | 0 | 905,397 | 94,697 | 0 | 0 | 3,680 | 5,052 |
| `ChildSteps::plus` | 1,001,225 | 2,341 | 906,470 | 92,414 | 0 | 0 | 1,629 | 5,011 |
| `ChildSteps::minus` | 1,001,225 | 2,338 | 906,424 | 92,463 | 0 | 0 | 1,585 | 5,104 |
| `ChildSteps::negate` | 1,000,035 | 1,124 | 998,911 | 0 | 0 | 0 | 25,190 | 5,036 |
| `ChildSteps::scale` | 1,927,780 | 74,325 | 1,490,784 | 362,671 | 1,318,659 | 114,305 | 14,045 | 5,000 |
| `ChildSteps::scale_to_length` | 1,927,780 | 74,257 | 1,618,422 | 235,101 | 1,535,309 | 7,155 | 10,619 | 5,002 |
| `ChildSteps::to_length` | 1,000,105 | 1,153 | 998,952 | 0 | 938,406 | 1,578 | 0 | 4,904 |
| `UnroundedLength::new` | 1,000,035 | 1,054 | 998,981 | 0 | 0 | 0 | 0 | 5,022 |
| `UnroundedLength::negate` | 1,111,537 | 158,714 | 952,823 | 0 | 0 | 0 | 0 | 4,961 |
| `UnroundedLength::plus` | 1,043,801 | 72,774 | 928,366 | 42,661 | 0 | 0 | 24 | 5,068 |
| `UnroundedLength::scale` | 1,075,449 | 86,705 | 867,213 | 121,531 | 0 | 0 | 0 | 5,026 |
| `UnroundedLength::scale_to_child_steps` | 1,075,449 | 83,233 | 848,570 | 143,646 | 0 | 0 | 0 | 5,038 |
| `UnroundedLength::round` | 1,131,043 | 92,931 | 658,515 | 379,597 | 605,398 | 4,197 | 127,258 | 4,944 |
| `UnroundedChildSteps::new` | 1,000,035 | 1,086 | 998,949 | 0 | 0 | 0 | 0 | 4,990 |
| `UnroundedChildSteps::negate` | 1,111,537 | 158,694 | 952,843 | 0 | 0 | 0 | 0 | 5,069 |
| `UnroundedChildSteps::plus` | 1,043,801 | 72,952 | 927,657 | 43,192 | 0 | 0 | 24 | 4,948 |
| `UnroundedChildSteps::scale` | 1,075,449 | 87,092 | 866,347 | 122,010 | 0 | 0 | 0 | 5,045 |
| `UnroundedChildSteps::scale_to_length` | 1,075,449 | 91,448 | 874,807 | 109,194 | 0 | 0 | 0 | 4,965 |
| `UnroundedChildSteps::round` | 1,131,043 | 93,710 | 658,597 | 378,736 | 605,630 | 4,220 | 127,457 | 4,933 |
| `Decimal::new` | 1,001,034 | 0 | 890,239 | 110,795 | 0 | 0 | 12 | 5,001 |
| `Decimal::compare_amount` | 1,131,769 | 35,669 | 1,096,100 | 0 | 0 | 0 | 0 | 4,880 |
| `Decimal::plus` | 1,131,769 | 35,669 | 734,358 | 361,742 | 0 | 0 | 298 | 4,895 |
| `Decimal::minus` | 1,131,769 | 35,669 | 747,472 | 348,628 | 0 | 0 | 296 | 5,073 |
| `Decimal::negate` | 1,000,363 | 53 | 1,000,310 | 0 | 0 | 0 | 20 | 4,919 |
| `Decimal::multiply` | 1,131,769 | 35,669 | 677,526 | 418,574 | 0 | 0 | 464 | 5,041 |
| `Decimal::multiply_to_places` | 1,200,772 | 61,347 | 705,505 | 433,920 | 467,775 | 9,868 | 360 | 4,977 |
| `Decimal::to_places` | 1,011,979 | 1,749 | 756,933 | 253,297 | 391,836 | 9,093 | 36 | 5,120 |
| `Decimal::divide` | 1,200,772 | 61,347 | 819,555 | 319,870 | 703,322 | 79,875 | 268 | 4,802 |
| `Decimal::to_ratio` | 1,000,363 | 53 | 1,000,310 | 0 | 0 | 0 | 0 | 5,192 |
| `Decimal::to_length` | 1,134,784 | 31,336 | 890,731 | 212,717 | 720,670 | 36,704 | 50,614 | 4,999 |
| `Decimal::to_child_steps` | 1,134,784 | 31,344 | 889,925 | 213,515 | 720,364 | 36,586 | 51,035 | 5,085 |
| `Decimal::to_angle` | 1,134,784 | 31,359 | 1,103,425 | 0 | 832,165 | 60,977 | 70,071 | 4,974 |
| `Decimal::to_skew` | 1,134,784 | 31,346 | 716,657 | 386,781 | 604,250 | 24,715 | 71,537 | 5,083 |
| `Angle::new` | 1,000,094 | 0 | 734,904 | 265,190 | 0 | 0 | 10 | 5,028 |
| `Angle::new_by_whole_turns` | 1,000,094 | 0 | 1,000,094 | 0 | 0 | 0 | 686 | 5,005 |
| `Angle::plus` | 1,000,289 | 93 | 1,000,196 | 0 | 0 | 0 | 22 | 4,986 |
| `Angle::minus` | 1,000,289 | 93 | 1,000,196 | 0 | 0 | 0 | 22 | 5,060 |
| `Angle::negate` | 1,000,017 | 3 | 1,000,014 | 0 | 0 | 0 | 2 | 5,047 |
| `Angle::quarter_turns` | 1,000,017 | 3 | 1,000,014 | 0 | 0 | 0 | 0 | 4,992 |
| `Skew::new` | 1,000,094 | 0 | 703,459 | 296,635 | 0 | 0 | 2 | 5,131 |
| `Skew::negate` | 1,000,011 | 2 | 1,000,009 | 0 | 0 | 0 | 2 | 5,022 |
| `QuarterTurns::turn_lengths` | 1,004,900 | 2,719 | 1,002,181 | 0 | 0 | 0 | 50,911 | 5,094 |
| `QuarterTurns::turn_child_steps` | 1,004,900 | 2,782 | 1,002,118 | 0 | 0 | 0 | 50,494 | 5,002 |
| `QuarterTurns::turn_unrounded_lengths` | 1,174,724 | 40,982 | 1,133,742 | 0 | 0 | 0 | 24,385 | 5,112 |
| `QuarterTurns::turn_unrounded_child_steps` | 1,174,724 | 41,101 | 1,133,623 | 0 | 0 | 0 | 24,607 | 4,998 |
| `length_from_bits` | 1,518,400 | 40,221 | 1,066,619 | 411,560 | 932,421 | 137,178 | 25,852 | 5,178 |
| `child_steps_from_bits` | 1,518,400 | 40,186 | 1,066,586 | 411,628 | 932,309 | 136,998 | 26,086 | 5,146 |
| `angle_from_bits` | 1,518,400 | 40,215 | 1,459,941 | 18,244 | 1,201,299 | 188,381 | 37,483 | 4,946 |
| `skew_from_bits` | 1,518,400 | 40,185 | 900,597 | 577,618 | 817,668 | 101,298 | 26,592 | 5,078 |

No operation was mostly refused unseen: the fewest `Ok` answers is 415,763 (`Ratio::minus`).

### 1.2 The 16 readers

These hand back what an answer holds, so they were called on the answers above. The counts are
for each build, and leave out the chains.

| Reader | Times called |
|---|---|
| `Refusal::name` | 14,845,990 |
| `Cause::name` | 18,638,549 |
| `Mark::name` | 1,174,372 |
| `ExactLoss::top` | 17,464,177 |
| `ExactLoss::bottom` | 17,464,177 |
| `Rounded::result` | 18,638,549 |
| `Rounded::lost` | 18,638,549 |
| `Rounded::cause` | 18,638,549 |
| `Ratio::top` | 5,339,259 |
| `Ratio::bottom` | 5,339,259 |
| `Length::count` | 11,442,389 |
| `ChildSteps::count` | 10,914,359 |
| `Decimal::digits` | 6,331,898 |
| `Decimal::places` | 6,331,898 |
| `Angle::count` | 7,298,770 |
| `Skew::count` | 3,320,722 |

62 and 16 make the plan's 78.

### 1.3 Orders and equalities

| What was run | Inputs | An operand refused | `Ok` | Refused | Lost something | Halves | At a limit | Third working |
|---|---|---|---|---|---|---|---|---|
| `Ratio order` | 1,331,776 | 52,752 | 1,279,024 | 0 | 0 | 0 | 0 | 5,167 |
| `Length order` | 1,001,225 | 2,315 | 998,910 | 0 | 0 | 0 | 0 | 5,059 |
| `ChildSteps order` | 1,001,225 | 2,325 | 998,900 | 0 | 0 | 0 | 0 | 5,031 |
| `Decimal order` | 1,131,769 | 35,669 | 1,096,100 | 0 | 0 | 0 | 0 | 5,027 |
| `Angle order` | 1,000,289 | 93 | 1,000,196 | 0 | 0 | 0 | 0 | 5,014 |
| `Skew order` | 1,000,121 | 40 | 1,000,081 | 0 | 0 | 0 | 0 | 4,987 |
| `Rounded equality` | 1,842,724 | 779,737 | 1,062,987 | 0 | 0 | 0 | 0 | 4,949 |
| `Rounded equality, from bits` | 1,874,800 | 672,361 | 1,202,439 | 0 | 0 | 0 | 0 | 4,913 |

### 1.4 Chains

A chain is a count carried through up to 300 levels, each an origin added, perhaps a change of
sign, and a scale on or between grids, then rounded at the top twice: with an origin and
without. Every place on the way was compared, not only the end.

| What | Count |
|---|---|
| Chains | 100,000 |
| Reached the top with nothing refused on the way | 75,002 |
| Reached the top with at least one fallback | 10,023 |
| Ended early: no fallback asked for, its sum out of range, or an origin that is no count | 14,975 |
| Fallbacks taken, by the rule of Chi 12 | 434,068 |
| Top roundings that gave a count | 151,575 |
| Differences | 0 |

## 2. Differences

None. So there is no fault in one build, no faulty case and no question left open by the brief
to report from this comparison.

Two things differ that the plan leaves free (section 5), and neither is an answer: the `Debug`
text of the two unrounded counts, and the private working.

## 3. The proof that the harness can see a difference

A third copy (made from `first`) was given 16 faults, one at a time, and run against `twin` with
the same harness: 100,000 draws for each operation and 20,000 chains. With no fault on, nothing
differed. Each fault was reported, with a smaller input found for it.

**One was missed at first.** Fault 13 was not seen in the first trial, because no input landed
exactly on +180 degrees. The inputs were widened to land on each type's ends, the column "at a
limit" was added, and faults 15 and 16 were added to test that. All the counts in this file are
from after the change.

| Fault planted | Entries that differ | Chains that differ |
|---|---|---|
| 1. Length::scale, nearest: an exact half goes toward zero | 2 | 0 |
| 2. every rounding, nearest: an exact half goes up, not away from zero | 20 | 28 |
| 3. Decimal::divide: the loss of a rounded-up quotient has the wrong sign | 1 | 0 |
| 4. unrounded add: a sum of exactly 2^127 - 1, which fits, is refused | 2 | 0 |
| 5. unrounded scale: the 1,000 is not cancelled before multiplying | 10 | 3,109 |
| 6. from bits: a mark is given one power of two too soon | 4 | 0 |
| 7. from bits: the mark goes by the sign of the double, not of the product | 5 | 0 |
| 8. angle from bits: one doubling too few when the power is above 900 | 1 | 0 |
| 9. Decimal order: equal amounts are not told apart by places | 1 | 0 |
| 10. Decimal::divide: places above 18 named before a zero divisor | 1 | 0 |
| 11. the wording of length_range has one letter changed | 21 | 976 |
| 12. ChildSteps::to_length hands back the cause `scale` whatever it was given | 1 | 0 |
| 13. Decimal::to_angle: an angle that lands on +180 degrees is refused as angle_range | 1 | 0 |
| 14. Ratio::plus refuses when the bottom before cancelling passes 64 bits | 2 | 0 |
| 15. angle from bits: an angle that lands on +180 degrees is refused as angle_range | 1 | 0 |
| 16. Decimal::to_skew: -90 degrees exactly is let in as -89,999,999,999 | 1 | 0 |

Fault 4 was caught only by the sums aimed at 2^127, which random draws do not reach.

## 4. The third working

`harness/data/third.py` works each answer from the brief with Python's exact fractions, and
reads doubles with Python's own `struct`. It shares no code with either build or the harness.

- 355,992 inputs: about 5,000 for each of the 70 entries, chosen at random from all the inputs,
  and 5,000 chains (971 of them 300 levels long; 481,125 answers inside chains).
- 298,864 of them reached an `Ok`. **Wrong: 0.**
- In the chains it also checked the promise of Chi 12: with no fallback the result is one
  rounding of the exact value (6,677 roundings), and with one, down is never above the exact
  value (296) and up is never below it (320).
- It can see a fault both builds share: given fault 2's answers in a short trial, it called 47
  wrong.
- Two slips in this script were found and mended on the way. Both were about which bad operand
  the harness names first, and neither touched an answer of a build.

## 5. `working_fault`

No input returned it, from either build, in any of the 81,712,059 inputs or the 100,000 chains.
By X8 this guards and does not prove "never"; the proof is the bound beside each step.

## 6. Speed and size

This machine only: Intel Core Ultra 7 270K Plus, Windows 11, rustc 1.98.1, release build, one
thread. The middle of five runs. A million calls at 50 ns each take 50 ms, so the figures
are also milliseconds for a million calls. These five ran a million calls each, on mixed
everyday sizes:

| Operation | first, ns a call | twin, ns a call |
|---|---|---|
| Length::scale | 50.0 | 52.3 |
| Ratio::plus | 58.4 | 80.1 |
| Decimal::to_length | 30.9 | 38.4 |
| UnroundedChildSteps::scale | 202.1 | 262.2 |
| length_from_bits | 167.1 | 197.4 |

The inputs most likely to make a loop run long, 20,000 calls each:

| Operation and input | first, ns a call | twin, ns a call |
|---|---|---|
| Length::plus | 0.9 | 0.8 |
| Ratio::new, Fibonacci neighbours | 559.6 | 583.3 |
| Ratio::plus, Fibonacci and 2^63-2/2^63-1 | 1043.5 | 1426.3 |
| Length::scale, Fibonacci neighbours | 276.9 | 292.5 |
| Decimal::to_length, 18 digits, Fibonacci | 931.8 | 1250.0 |
| UnroundedChildSteps::scale, large | 1713.3 | 2415.7 |
| angle_from_bits, power 0 | 52.8 | 48.0 |
| angle_from_bits, power 100 | 970.5 | 966.2 |
| angle_from_bits, power 971 | 8954.8 | 9071.1 |
| angle_from_bits, power 971, large bottom | 14617.6 | 14824.1 |
| length_from_bits, power 971 | 5.5 | 9.1 |
| length_from_bits, smallest double | 25.1 | 12.3 |
| Angle::new_by_whole_turns | 0.8 | 0.9 |

- **One loop grows in both builds:** `angle_from_bits` doubles once for each power of two above
  1, up to 971 times. The worst seen is about 15 microseconds, nearly 300 times an everyday angle.
  It is bounded and happens only for doubles of 2^53 and above. The brief allows the method (Dbl 2).
- The other loop is the search for a common factor. Its worst inputs, neighbours in the
  Fibonacci run, take under 3 microseconds. Nothing else was found to grow.

| Size | first | twin |
|---|---|---|
| Lines in `src` | 2,592 | 1,781 |
| Lines that are not blank or comment | 1,154 | 1,058 |
| Compiled library, bytes | 297,966 | 255,326 |

## 7. What was not compared

- **What must fail to build:** mixing the grids, a dropped `Rounded`, a private field, the traits
  a type must not have. The same harness source compiles against both, which shows that every
  name and signature it uses is the same in both, and nothing more.
- **Every input.** The space is far too large; this is a sample with its limits chosen.
- **The `Debug` text of the unrounded counts,** except the two numbers in it.
- **Comments, lints, the gate and how clearly each build reads.**
- **Other machines,** and a full debug build.

## 8. How it was built, and running it again

Cargo will not take two packages of one name and version in one workspace ("package collision
in the lockfile"). So the harness has a small manifest for each build, named `first` and `twin`,
whose library path is that copy's own `src/lib.rs`. The sources compiled are the copies as they
stand, under the harness's settings and not the copies' lint lists.

From `harness/`:

```text
cargo build --release --offline
target/release/harness compare 1000000 100000 5000   (writes data/sample.txt)
target/release/harness planted 100000 20000
python data/third.py data/sample.txt
target/release/timing
```

The outputs kept are `compare.txt`, `checked.txt`, `planted.txt`, `third.txt` and `timing.txt`
in `harness/data/`.
