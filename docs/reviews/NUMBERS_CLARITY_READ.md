# Numbers: the clarity read

**Read 2026-12-10 by the clarity reader (roster step 6), of the build in the `numbers-build`
worktree. The reader has no write tool, so the lead wrote its findings down here, one line
each, keeping its numbering. It proposes; nothing here is ruled or yet acted on.**

The reader read every file in `crates/numbers/src/`, the manifest, the code standard, guide
sections 2 and 19, and section 2 of the plan. It ran no tool, read no test and did not judge
the arithmetic. Line numbers are those of the files as it read them. 28 findings, and five
points about names the plan fixed.

## A. Arms that are never reached

- **A1. `Decimal::to_angle`, decimal.rs 257-265.** The arm hands back an angle of 0 with
  nothing lost, which is the true answer for a typed 0 degrees. Its comment gives a reason
  that is not the one that makes the arm unreachable.
- **A2. `Decimal::to_ratio`, decimal.rs 214-218.** The arm hands back 0/1, a valid ratio. The
  reason is given but leaves out its key step: 10^18 is below 2^63.
- **A3. `ChildSteps::to_length`, child_steps.rs 124-134.** The arm hands back a zero length
  with nothing lost, the true answer for a count of 0. The reason can be followed.
- **A4. `Angle::from_wide`, angle.rs 121-125.** The arm hands back 0. The count is brought
  into range twice, which a reader will question.
- **A5. `double::angle_from_bits`, double.rs 85-89.** A refusal named `angle_range` that no
  input reaches, joined to a second source of failure so the reader cannot tell them apart.
- **A6. One failure handled five ways.** The same "no value" from the private rounding
  helper becomes a made-up value in `to_angle` and four different refusals elsewhere. All
  five are unreachable for the same reason. No rule says which form is meant.
- **A7. Unreachable `?` with no comment:** bits.rs 143, 152, 154. A hit at bits.rs 74, 77 or
  85 would be reported as `not_finite`, against the doc of `Product::new`.

## B. Names and words

- **B1. "Working value" is used more widely than guide section 2 defines it,** for any
  128-bit middle value. "Wide" (`from_wide`, `wide_product`) is not in section 2 (H10).
- **B2. "Walk" is not in section 2,** yet the doc of the cause `WorkingLimit` rests on it.
- **B3. `QUARTER_TURN` in angle.rs is 90 degrees in nanodegrees,** while the guide's quarter
  turn is a count. "Whole turn" and "half turn" are not in section 2.
- **B4. One thing under two names:** `Loss::Exact` and a private `Exact`; `Product` and
  `wide_product`; `times`/`scale`, `plus_whole`/`plus`, `round_from`/`round`; `LARGEST` used
  for two different things.
- **B5. Names that do not say what the thing is:** `size` (a top), `Rounded::exact` (nothing
  lost), `tens` (a power of ten), `held`, `wanted`, `in_steps`.
- **B6. Pairs of `(top, bottom)` as two plain parameters** in several private functions
  (standard section 5). Lowest of the name findings.

## C. Comments that mislead or are missing

- **D1. bits.rs 94-98:** says "power above 1" where it means the exponent above 0, and uses
  a bound that rests on a value it never states.
- **D2. bits.rs 61-63:** the "1/2,048 of a step" bound cannot be followed from the page.
- **D3. ratio.rs 78-100, length.rs 114-131, child_steps.rs 118-120:** a bound in the doc
  beside a checked step whose failure that bound rules out; `# Errors` does not say so.
- **D4. decimal.rs 202-204:** a bound claim with its middle steps missing.
- **D5. refusal.rs 4-6:** says the order of the list decides which cause is returned; it
  does not, each operation does. Line 74's wording uses words not in section 2.
- **D6. rounding.rs 103-106, 152-167:** "nothing lost is exactly 0/1" reads oddly; `result`
  is called a whole number where it can be a decimal, an angle or a skew.
- **D7. Brief codes as the only reason** (working.rs 39, 58, 77, 85; fraction.rs 48, 81;
  bits.rs 62; decimal.rs 204; grid.rs 25-26). The standard wants the reason in the comment.
- **D8. angle.rs 107-108:** two local constants with no reason given, and names that say
  "turns" for values stored as -90 and -180 degrees.
- **D9. `Length::ZERO` and `ChildSteps::ZERO`:** the doc does not say what they are for.
- **D10. `saturating_` methods used where no value can reach a limit,** in about thirty
  places. A reader takes "saturating" as a silent clamp by design. One sentence in `lib.rs`
  saying why they are used would close it. The one gap that spans the whole part.
- **D11. rounding.rs 25-27:** a note about what a later part will do (standard sections 8
  and 9).

## D. Breaks of the standard a lint would not catch

- **E1.** No `Debug` on the private `Exact`, bits.rs 57-64 (standard section 4).
- **E2.** The check "no larger than the limit" is written four ways.
- **E3.** unrounded.rs: six bodies of one shape; one private helper would do.
- **E4.** Small ordering points in bits.rs, ratio.rs and decimal.rs.

Nothing to report: `Cargo.toml`, `measure.rs`, `quarter_turn.rs`.

## Names fixed by the plan, for the planner and the owner

1. `Angle::new_by_whole_turns`: the name does not say that it brings a count into range.
2. `UnroundedLength::plus` and `UnroundedChildSteps::plus` call their parameter `count`,
   though it is a length or a count of child steps.
3. `Decimal::to_ratio`, `Decimal::to_angle` and `ChildSteps::to_length` are fixed as never
   refused, which is why A1 to A3 need a made-up value. The choice is between that and a
   `Result` with an honest refusal; and one rule for A6.
4. `Rounded::result` reads like Rust's `Result` in speech.
5. The module `quarter_turn` holds the type `QuarterTurns`.
