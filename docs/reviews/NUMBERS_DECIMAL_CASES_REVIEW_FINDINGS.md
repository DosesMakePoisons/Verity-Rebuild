# The exact decimal cases: the review's findings, checked

**Written 2026-12-14 by the lead. It records what the finding checkers and the lead found when
they tried to disprove the other model family's review of the case writer's exact decimal
cases (Job 1) and of the comparison of the decimal's forms (Job 2). The review's two reports
are `Numbers-Job-1-Cases.md` and `Numbers-Job-2-Representation.md`, as the owner gave them.
Nothing here is committed, and no ruling is changed.**

All runs were made in throwaway copies holding the baseline Numbers tree
`7215ce381ac042db43105bedd91ff6936b4d0896` and the case writer's final test files. Each copy
was restored afterwards. No gate was run.

## Job 1: confirmed

Every Job 1 finding was confirmed. None was disproved. The review found no fault in the
build, and none was found here.

| # | Finding | Checked by | The case |
|---|---|---|---|
| 1 | A `minus` that subtracts same-place digits in 32 bits, saturating or wrapping, passes all 70 tests | Finding checker | (2147483647, 0) minus (-1, 0) must be (2147483648, 0). Saturating gave (2147483647, 0); wrapping gave (-2147483648, 0). With the row added: 69 passed, 1 failed, for each; the sound build passed |
| 2 | The same wrong reading of a zero product in the build and in the scan's rule passes all 70 tests | The lead, before the report was seen; the fault alone again by a finding checker | (0, 1) times (0, 2) must be (0, 3). Both gave (0, 0). With one written-out row added: 69 passed, 1 failed; the sound build passed |
| 3 | A square that checks its digits fit `u32` and then reads them as `i32` passes all 70 tests | Finding checker | (4294967295, 0) squared must be `decimal_range`. The fault gave (1, 0). With the row added: 69 passed, 1 failed; the sound build passed |
| 4a | Leaving the power 10^8 out of the scan's end digits leaves all 70 green | Finding checker | Nothing checks how many end digits there are, or which |
| 4b | Cutting the scan's sample from 20,000 to 1,000 leaves all 70 green | Finding checker | Nothing checks the sample's size |
| 4c | With the limit on shown examples set to 0, the scan passes a build it should fail | Finding checker | With the zero-product fault planted in the build alone, the scan failed (189 end pairs and 41 sampled pairs differ). With the limit at 0 it passed, 70 of 70. `Tally::report` checks the list of shown examples, and the count of differing pairs appears only in the case's name |
| 5 | Three sentences in the headers are untrue or incomplete | The lead, by reading | `cases.rs` says the scan is the one file whose results are computed, but `fault_cases.rs`, `placement_cases.rs`, `ratio_cases.rs` and `rounding_cases.rs` compute theirs through `exact`. The scan's opening comment names `decimal_cases.rs` as the independent examples and omits `decimal_sum_cases.rs`. The comment on `drawn` says small values are drawn as often as large; it draws a ceiling evenly, not a length |

Why the first and third escaped: the scan's end digits are 0 and the numbers one each side
of every power of ten. The largest that fits 32 signed bits is 1,000,000,001 and the next is
9,999,999,999, so no walked pair lies across a 32-bit edge, and the seeded sample did not
land on one. The walk was built around decimal edges; these are binary ones.

**The chronology in the headers** (finding 5's second half). The reviewer reads the code
standard's section 8 as keeping history out of an opening comment: it says what the file is
for. The lead asked the case writer to put "who wrote what, having seen what" there, on the
first review's advice to correct the old claim. The reviewer's reading is the better one.
The opening comment should state the method and its scope; the order of events belongs in
the notes.

## Job 1: not checked

- The reviewer's "conforming variant" of finding 1 (both sides widened before subtracting)
  was not run; the unchanged build stood as the passing control.
- The reviewer's own three suggested rows and its `suggested.patch` were not seen. The rows
  used here are the lead's and the checkers' renderings of the pairs the report names.
- The 134 planted faults were not replayed again, since no test file has changed.

## Job 2: the lead's reading

The lead wrote the comparison under review, so this is the author conceding or contesting,
not an independent check (roster rule A2). The arithmetic below was worked exactly.

**Conceded: the comparison was wrong.**

- **36 digits, not 37.** The largest lined-up sum is (10^18 - 1)(10^18 + 1) = 10^36 - 1.
- **The narrow form 1b needs no rule about zero.** The bounded loop that takes fractional
  zeros off any value brings zero to no places.
- **A later 1b is not transparent to a wide result.** 18 nines with 18 places kept, times
  itself, has a written coefficient of up to 72 digits. The comparison's section 5 says the
  wide type would be unaffected; it would not, unless it carried the reduced digits.
- **`digits()` cannot simply change meaning under 1b.** 18 nines at 18 places kept has no
  written coefficient that fits 64 bits, so no one accessor serves both. And a value that was
  a refusal becoming a result can change a saved formula's outcome on reopening, with no
  change to the file. The reviewer's advice to version the arithmetic apart from the storage
  follows.

**Conceded: the comparison understated or overstated.**

- **A wide result may take part in no arithmetic at all,** not even with an ordinary decimal
  (a product reaches 10^54), and raising it to more places must be refused by a check made
  before scaling, never by overflow.
- **The case against the packed form was too strong in three places.** An exact product
  bounded to 36 digits needs only checked 128-bit steps, since overflow there already proves
  the refusal. A wider value can be saved as more than one 64-bit whole. And not every case
  at the 18-digit edge turns: old successes stay successes. What stands is the rounding loss
  with a bottom up to 10^72 and the wider working for rounded multiply and for divide.
- **"The most common forced refusal" had no evidence behind it.** Nothing was measured.
- **Document decisions 19c and 29 are not marked ruled.** The comparison leaned on the
  separate power of ten as settled. It is a dependency still waiting on the owner.

**Not checked.**

- That 1b breaks the present early-refusal proof for `divide`. The reviewer's top of 10^53
  for 10^17 divided by 0.200000000000000001 to 18 places is right as arithmetic; whether a
  bounded method exists was not worked.
- That exact addition in the packed form can "often" settle its range early.
- Any claim about speed, size or alignment. Nothing was measured by either side.

**Nothing in Job 2 was disproved.**

## Revised recommendations

For the cases, before they go further:

1. The case writer adds three written-out rows from the pairs in findings 1 to 3, working
   each answer from the brief.
2. The scan's report fails on the count of differing pairs, whatever is shown, and the walk
   fails if an end digit or a sampled pair it promises is missing. A count alone does not
   prove membership, as the reviewer says.
3. The headers state method and scope, name `decimal_sum_cases.rs` beside `decimal_cases.rs`,
   claim nothing about other files, and describe the sample truthfully. The order of events
   moves to the notes.
4. Then a replay, the Full gate, and a clarity read.

For the decimal's form, in place of section 6 of the comparison:

1. **Keep N8 and the saved pair.** Ruled, and both reviews agree.
2. **Add no wide public type now.** When a first user needs an exact sum or difference that
   passes 18 digits, compare the reviewer's fourth form first: add and subtract to requested
   places, beside the present `multiply_to_places`. It answers that need with one explicit,
   reported step and no new type. Take the wide result only if a caller must keep or reuse
   it, and then opaque, 36 digits and 36 places, taking part in no arithmetic.
3. **1b is the only form that makes 18 nines with a kept zero a saved value.** Put it to a
   separate ruling on N8 only for a need an author actually has, before public compatibility
   is promised, with the arithmetic versioned apart from the storage.
4. **Defer the packed form and the free exponent** until a saved value of more than 18 real
   digits is shown to be needed.

The reviewer's five questions for the owner stand as written in its Job 2 report.

## Part D: the second reading, checked (2026-12-14)

The reviewer read Part D (`Numbers-Part-D-Review.md`). It keeps the twelve edge rows and the
five rule functions, finds no fault in the build, and closes its first three findings and
the three reproductions of its fourth. It makes three new findings. All three were
confirmed; none was disproved. Runs were in throwaway copies, each restored afterwards.

| # | Finding | Checked by | What was shown |
|---|---|---|---|
| D1 | The scan's counts cannot see the order of a pair. If the grid loop sorts each pair, 2,143,485 of its 4,289,041 ordered pairs are never walked and all 71 tests pass | Finding checker | With a `minus` that works on its own (a sound change: 71 pass) and a `plus` that returns zero with no places for equal places above 0 and exactly opposite digits, the unchanged scan fails (972 pairs differ; (1, 1) plus (-1, 1) gave (0, 0), not (0, 1)). With the sorted loop the same build passes 71 of 71 |
| D2 | The header of `cases.rs` says the later rows of `decimal_cases.rs` were aimed at described wrong builds | The lead, by reading | Those 21 rows are Part A's, written before any wrong build was described. The families came in Part C and the three pairs in Part D |
| D3 | The sample's size can stay at 20,000 while its range collapses, and the comment on `drawn` is untrue | Finding checker | Changing the ceiling of digits from 18 to 2 leaves all 71 green, with sampled digits then at most 99. "Every ceiling is drawn as often as any other" is false: 40,000 draws over 19 ceilings leave a remainder of 5, and the measured counts ran from 2,019 to 2,204 |

**The reviewer's guard for D1 works.** A count, kept inside `Tally::check` on the pair as
passed, of the walks whose first written pair is greater than the second, expected to be
2,143,485, passes on the normal loop and fails all three scans on the sorted one. Counted on
the loop's own variables it would catch nothing; the checker found this by trying.

**Two points the lead adds.**

- **D1 shows a gap in the written-out rows too.** In the checker's run of the wrong `plus`
  with the scan unchanged, only the plus scan failed. No hand-written row in any of the three
  files has two opposite amounts at equal places above 0 added together: the cancelling rows
  are a `minus` at different places and a `plus` at no places. One written-out row, 0.1 plus
  -0.1 is 0.0, would catch that build whatever the scan does.
- **D2's suggested wording needs one qualification.** The reviewer would say the 21 rows
  "come from the brief alone". For five of them the lead supplied the pairs, with the answers
  withheld. The header should not overstate in the other direction.

**Smaller points confirmed by reading.** `fault_sample_cases.rs` also limits the examples it
prints, so the scan is not "the exception" in `cases.rs`. `decimal_edge_cases.rs` says
`decimal_cases.rs` has no room left; it has 23 lines free, and the twelve rows would not fit.

**Not checked.** The reviewer's other probes of the safeguards (a same-size swap of an end
digit, the promised sample tied to the sample, reversing the inner walk) were not rerun.
