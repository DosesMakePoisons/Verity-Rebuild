# Numbers: the review's findings, checked

**Review by ChatGPT, pasted by the owner on 2026-12-10 (`NUMBERS_REVIEW_REPLY.md`). Each finding
then went to its own finding checker (Opus 5.5), which tried to disprove it in a throwaway copy
of the joined build. Written by the lead from the checkers' replies. The owner said "Yes, fix
them" the same day.**

The review found no input that returns `working_fault` and no wrong result, on 42,000 inputs
checked against its own exact arithmetic. Every finding below was confirmed. None is a fault in
the build: each is a gap in the cases, a wrong figure in a document, or a wrong comment. None
was disproved.

| # | What | Verdict | Size | Who fixes |
|---|---|---|---|---|
| 1 | The `working_fault` sample reaches 128 of 256 pairs of ratios, 36 of 144 of decimals | Confirmed | A gap in the cases | Case writer |
| 2 | No case rounds a double to a skew in a direction across the 90-degree limit | Confirmed | A gap in the cases | Case writer |
| 3 | The privacy probe reads a field that does not exist; the harness accepts any failure | Confirmed | A gap in the cases | Case writer |
| 4a | Dec 3 to 5 bound of 2 x 10^36: the build forms 10^38 before refusing | Confirmed | A wrong figure in the brief and plan | Lead (done) |
| 4b | Dec 7 bound: the bottom is 10^18 x (2^63-1), not (10^18-1) x (2^63-1) | Confirmed | A wrong figure in the brief and plan | Lead (done) |
| 5a | `angle_from_bits`: the comment's "top below 2^102" is false | Confirmed; branch still unreachable | A wrong comment beside an unguarded branch | Builder |
| 5b | `Measured::new`: the comment's range leaves out -1,075 | Confirmed; branch still unreachable | A wrong comment | Builder |
| 5c | `common_factor`: the comment's bound is false for a first number of 0 | Confirmed; branch still unreachable | A wrong comment; the guard is the callers' | Builder |
| 6a | The scan for doubles misses a bare literal | Confirmed, and wider than reported | A gap in the cases | Case writer |
| 6b | The "last of eleven refusals" check reads the test's own list | Confirmed, low | A case that cannot fail | Case writer |
| 8 | `Direction`'s used-by list omits a caller | Confirmed; more found | A wrong comment | Builder |

## What each checker found beyond the review

- **1.** The brief and the task list promise only the ends of each operand and a fixed-seed
  sample, and the sample meets that. The claim that failed was the test file's own comment,
  "every pairing". Tried and working: the second ratio at f+4s and the divisor at f+6s reach
  all 256 and all 144 pairs, and the planted fault is then caught.
- **2.** The typed-decimal path to a skew already has these cases; only the double path lacks
  them. A sibling not tested: a length or a child-step count from a double at plus and minus
  (2^53 - 1), where nearest is out of range and the asked direction is the last legal count.
- **3.** The field is private today. The other probes fail for the right reason, but
  `length_literal` and `exact_loss_literal` name private fields too and would pass for the
  wrong reason against a build with other private names. A struct-update probe names no
  private field; it shows at least one field is private, not that none is public.
- **4.** The code's own comments already give the right figures, and every step is checked.
  The Dec 7 row also contradicted Rnd 4 in the same brief. `to_places` breaks the old bound
  too, with an out-of-range count of places, and is refused as it should be.
- **5.** 91,680 rows through the four functions that read a double's bits matched an exact
  model, with no `working_fault`. About twenty other functions that return `working_fault`
  were worked by hand: every bound follows from what is written, with one exception: the
  clause "no number of the part is -2^127" in `common_factor` is not established, and is not
  needed once the callers' condition is stated.
- **6a.** A double that is only compared passes the tests and the lints. So does a double in
  a constant, with or without arithmetic: the lint against float arithmetic does not fire in
  a constant, and never on a comparison. No double is in the crate today.
- **6b.** Callers cannot see the order of declaration. Which refusal comes back when two
  causes hold is proved by four cases; a planted fault was caught by two of them.
- **8.** Eight more used-by lists were checked. `ExactLoss` omits `Fraction::round`. `Loss`
  omits eight items that build a `Loss`: `Measured::round_too_fine`, `Length::rounded`,
  `ChildSteps::rounded`, `Decimal::rounded`, `Decimal::to_angle`, `Decimal::to_skew`,
  `UnroundedLength::round` and `UnroundedChildSteps::round`. No tool checks these lists yet.

## The corrected comments for finding 5, as the checker proposes them

The comments are first drafts for the owner to rewrite (H11). What matters is that each
states the reason that is true.

- **5a, `angle_from_bits`.** "After `without_whole_turns` the power is never above 0. A
  positive power has been worked into the top, which is then below one whole turn's worth,
  under 2^102. At a power of 0 the top is left as it was, under 2^116, and is multiplied by
  1. A power below 0 goes on the bottom, which can make the count too fine but never too
  large. So `None` here is a working fault, not a range." The `# Errors` text above it also
  says whole turns are taken out for every input; at a power of 0 or less none are.
- **5b, `Measured::new`.** "It gives `working_fault` for no input. An exponent of at most
  2,046 fits 32 bits and, less 1,075, lies from -1,075 to 971. An exponent of 0 then takes
  the power -1,074 instead, so the power kept lies from -1,074 to 971. A whole number below
  2^53 times a top of at most 2^63 - 1 in size is below 2^116."
- **5c, `common_factor`.** "`working_fault`, which no input causes. The factor fails to fit
  only when it would be 2^127, which needs one number to be -2^127 and the other to be 0 or
  -2^127. Both callers pass, as the second number, a bottom above zero. A common factor is no
  larger than any number that is not zero, so the factor is at most that bottom and fits."
  The guard is now a condition on the callers, so the comment must state it, or a later
  caller is unguarded.

## Not settled by this round

- The scan for doubles reads `src/` only, not the tests.
- Whether the whole Deep gate fits its budget (the record keeper's point; the owner's).
- No public input was sought that forms -2^127 in `Fraction::plus`, which that function
  refuses as `unrounded_range`.
- The review's own three changed builds were not available; each checker made its own
  equivalent change.
