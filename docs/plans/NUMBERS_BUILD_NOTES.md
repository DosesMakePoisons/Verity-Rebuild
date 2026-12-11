# Numbers: the builder's notes for step 1

**Written 2026-12-10 by the builder (Claude Fable 5.2), in the worktree `numbers-build`.** This
is a proposal: the gate, the case writer's cases, the reviewers and the owner decide. Nothing
is committed. The work is the crate `crates/numbers/`, one line in the top `Cargo.toml`, the
regenerated maps, `Cargo.lock`, and this file.

## 1. Tasks

Tasks T1 to T22 of `NUMBERS_TASKS.md` were worked in the plan's order. The public interface is
the plan's section 2: 12 public modules, 17 types, 9 constants and 78 functions and methods,
which is the plan's own count, and the item map now lists those 116 new public items (M4). A
throwaway program outside the repository held every public item to the plan's signature by
its module path, and it built. The comments are a first draft for the owner (H11).

After each task the four checks of the task list were run: the build, `cargo clippy -p
verity-numbers --all-targets -- -D warnings`, `cargo fmt --check` and `cargo nextest run -p
verity-numbers`. They did not all pass first time. What failed, and why:

- T2: `cargo fmt --check`, on one long line; the formatter's layout was taken.
- T5, T6, T17, T18: clippy, on my own case file (a test function over 60 lines, and once a
  rounding dropped with `let _ =`, which the lint is there to catch).
- T18: clippy, on the source: a loop nested too deep in `fraction.rs`, and an enum whose
  variants shared an ending. Both were rewritten, not allowed.
- T10, T11, T14, T17: my own case reader or case file was wrong (a word read as a direction; a
  row I had made unreadable on purpose; a closure that did not build; a pair turned twice).
- T15, T16: one expected number each was wrong. Both were numbers I had made up, not the
  brief's; worked again with exact fractions, the code's answers stood.

No worked number of the brief that I checked came out differently from the brief.

## 2. Where the build adds to the plan or the brief, or reads them one way

1. **One refusal that cannot be reached.** Plan section 3.10 says `angle_from_bits` refuses
   `not_finite` only. Its code has one more arm, which would give `angle_range`, for a working
   value that does not fit. Whole turns are taken out first and no step passes 2^103, so no
   input reaches it. This follows plan section 6 ("a `None` that cannot arise becomes that
   operation's own range refusal"). The same rule is followed everywhere a function returns a
   `Result`. In `Product::new` of `bits.rs`, three checked steps that cannot fail would read as
   `not_finite`.
2. **Never-refused operations (open point C7).** Where an operation has no `Result`, a step that
   cannot fail is written in one of two ways, each with its bound beside it:
   - a method that cannot stop at a limit: `saturating_neg` in every `negate` and in
     `Ratio::turn_over`; `saturating_add` and `saturating_sub` in `Angle::plus`, `Angle::minus`,
     `Angle::new_by_whole_turns`, `Length::plus`, `Length::minus` and the same two of
     `ChildSteps`; `saturating_mul` and `saturating_pow` in `working::wide_product` and in
     `Decimal::digits_at`, `Decimal::in_steps` and `Decimal::to_ratio`; and the small sums of
     counts of places in `Decimal`;
   - a value for an arm that is never reached: `ChildSteps::to_length` (a zero length, nothing
     lost), `Decimal::to_angle` (a zero angle, nothing lost), `Decimal::to_ratio` (0/1), and
     `Angle::from_wide` (a count of 0).
3. **An unchecked maker inside the crate.** `Ratio::whole(steps)` is `pub(crate)` and `const`,
   for the seven measures and for 0/1 in `Decimal::to_ratio`. It is not checked, because a
   `const fn` cannot yet call the checked widening. Plan section 5 allows such a maker.
4. **`Decimal` places above 18.** No function tests `places > 18` at its top. The one place
   that makes a decimal, `Decimal::from_wide`, checks both limits, and a power of ten that will
   not form gives the same refusal. `divide` still names a zero divisor first.
5. **Bringing an angle into range.** The brief's table says "a signed 64-bit count plus a half
   turn is 65 bits". The build takes the remainder by a whole turn in 64 bits and never forms
   that sum. The plan leaves the method free.
6. **The builder's case file is cut to fit.** The gate's 400-line limit covers case files too.
   `tests/cases/build_cases.rs` is 396 lines and keeps 269 cases and the chain of 300 levels, in
   one test. Cases are held as text, one after another, to fit; earlier, longer forms of the
   file were run after each task and then replaced.
7. **Nothing in the plan or the brief was found that could not be built as written.**

## 3. Private modules

| Module | Holds | Why it is apart |
|---|---|---|
| `working` | `wide_product`, `common_factor`, `lowest_terms`, `round_fraction` | Task T4: the one rounding and the cancelling that every file shares |
| `grid` | the limits of a count, the 1,000 child steps to the unit, `GridChange` | The same for `Length` and `ChildSteps`, which must stay two types |
| `fraction` | the exact fraction behind both unrounded counts: the *add* and *scale* of Chi 10 | Written once for the two grids; `unrounded.rs` keeps the two types apart |
| `bits` | reading a double's 64 bits; the exact product; whole turns; the marks | Keeps `double.rs` to the four public functions |

## 4. Checks beyond the task list

- **Kept in the repository:** `tests/cases/build_cases.rs`, as section 2 says. With one fault
  planted by hand (an exact half sent toward zero) it failed and named the cases; with the file
  restored it passed.
- **Outside the repository, not kept:** a throwaway generator worked random cases with exact
  fractions in Python, apart from the crate, and the crate's answers were compared with them
  through the case file's own readers. 350,000 cases over eight runs, of ratios, counts,
  angles, decimals, decimal roundings, walks of unrounded counts and doubles: none differed.
  112,000 of them were run against the code as it stands. One wrong row put in on purpose was
  reported.
- **Outside the repository:** nine programs that must not build did not build (the grids mixed
  three ways, an angle with a skew, two struct literals, a field read, two unrounded counts
  compared, a rounding dropped), and their control built.
- `cargo doc -p verity-numbers --no-deps --document-private-items` with warnings refused: exit
  code 0.

## 5. The gates, as run

All from the worktree, on a warm build folder, with these notes in place and added to git,
after `cargo xtask maps` (exit code 0). The lines the gate wrote are quoted whole.

`cargo xtask gate quick`, budget 30 s, started 20:04:44 and ended 20:04:45:

```
layout: passed (0 s)
lints: passed (0 s)
spelling: passed (0 s)
quick gate: passed in 0 s
exit code 0
```

`cargo xtask gate full`, budget 60 s, started 20:04:48 and ended 20:04:53:

```
layout: passed (0 s)
lints: passed (0 s)
spelling: passed (0 s)
tests: passed (3 s)
unused outside code: passed (0 s)
outside code: passed (0 s)
full gate: passed in 4 s
exit code 0
```

The tests' 3 s are the gate program's own 51 cases; Numbers' one test takes about 0.02 s. An
earlier run of each gate, before these notes were written, also passed (Full in 3 s). Unwarmed,
clippy over the workspace took 6 s and the tests 5 s, outside a gate. Every build here printed
"did not finalize incremental compilation session directory: Access is denied"; none failed.

## 6. Not checked

- **The Deep gate was not run.** It was not in my order, it needs the network, and a running
  gate may not be stopped. `cargo mutants --list` over this change counts 349 faults it would
  plant; the gate program's own 127 took 88 s, so the 180 s budget looks too small (C9).
- The case writer's cases and the twin build: not seen, as ordered.
- The wording of `Display` for `Refusal`: copied from the plan; no kept case reads it.
- The used-by lists: written by hand from a search of the crate; no tool checks them (C3).
- The plan's build-failure case and its no-double-type case are the case writer's; I ran the
  first outside the repository only, and for the second only a search for the two type names.
- X6: one fault planted by hand, no more. The rest is the fault planter's.
- Nothing was timed beyond the gates above.

## Amendment of 2026-12-10

For the owner's ruling C16 ("Yes, a refusal") and the clarity read, on the lead's order. This
is a proposal, as before. Nothing is committed and nothing more is staged: the index still
holds the files as they were first added, and the working tree is ahead of it. No file was
added or removed. Sections 2 and 3 above are as they were written; where this section differs
from them, this section is the present state.

### A. Tasks T23 to T27

- **T23.** `Refusal::WorkingFault`, declared last; its name `working_fault`; its sentence, on
  one line of source, in the plan's words; a comment saying what it means and that no input
  causes it; and a used-by list.
- **T24.** `ChildSteps::to_length`, `Decimal::to_ratio` and `Decimal::to_angle` return a
  `Result`, as the amended plan has them. The three made-up values are gone, and so is the
  private maker `Rounded::exact` that built two of them. `Angle::from_wide` hands back
  `working_fault` and not a count of 0. In `to_ratio`, and in `to_length`, a refusal handed up
  by `Ratio::new` or by the rounding is not passed through: it becomes `working_fault`.
- **T25.** Every other step that a bound shows cannot fail returns `working_fault`; part C
  lists them. No `Option` or error now carries both a real failure and one no input reaches:
  - the one rounding, `Division::round`, has no real failure and returns `working_fault`
    itself, so its seven callers pass it on with `?` and none gives it a name of its own (A6);
  - `Fraction::plus` and `Fraction::scale` return `unrounded_range` for a top or a bottom past
    the limit and `working_fault` for the rest, each named where it arises;
  - the private `recounted` of `decimal.rs` returns `decimal_range` for a failed step on the
    top and `working_fault` for one on the bottom;
  - `Measured::round` of `bits.rs` hands back `Ok(None)` only for a count too large to be any
    result, and every other failure as `working_fault`; `Measured::new` returns `not_finite`
    for an exponent of 2,047, checked first, and for nothing else;
  - two `Option`s are left, and each holds a real answer only: `grid::count_in_range` (out of
    range) and that `Ok(None)`.
- **T26.** The bound for each such step stands in the comment of the function that holds it;
  every `# Errors` section says which refusals are real and when, and names `working_fault`
  "for no input" where the body can return it. The used-by lists were made again.
- **T27.** The gates, part E. The task says the map difference shows the new variant and the
  three changed return types. It does not: the item map lists names, not variants or
  signatures. It holds the same 116 items, with `Ratio`'s methods in their new order.

**An operation I could not write without a branch no input reaches: none.** The 35 public
operations with no `Result` have no such branch. Where a step of one rests on a bound, it uses
a `saturating_` method with the bound beside it: every `negate`; `Angle::plus`, `minus` and
`new_by_whole_turns`; and `Decimal::digits_at`, which `compare_amount` and the order call.

### B. The clarity read, finding by finding

| Finding | What was done |
|---|---|
| A1 | `to_angle` returns a `Result`; its `# Errors` gives the reason the fault is not reached |
| A2 | `to_ratio` returns a `Result`; the step "10^18 is below 2^63" is written |
| A3 | `to_length` returns a `Result`; the range refusal of the rounding becomes `working_fault` |
| A4 | `Angle::from_wide` returns `working_fault`, not 0; a comment says why it takes two steps |
| A5 | `angle_from_bits` never returns `angle_range`; its two sources of failure are apart |
| A6 | One form: the rounding returns `working_fault` itself (T25) |
| A7 | Each step in `bits.rs` returns `working_fault`, with its bound; `not_finite` comes first |
| B1, B2, B3 | Left alone, as ordered: the owner is ruling on those words |
| B4 | `Exact` is now `Worth`; `Product` is `Measured`; `Fraction::times`, `plus_whole` and `round_from` are `scale`, `plus` and `round`; `LARGEST` is `LARGEST_TOP` and `LARGEST_SKEW` |
| B5 | The field `size` is `top`; `Rounded::exact` is deleted; `tens` is gone (`ten_to_more`, `ten_to_fewer`); `in_steps` is `times_measure`; `held` and `wanted` are now the two named fields of a private `Places`, each with its comment |
| B6 | A private `Division { top, bottom }` replaces every pair of plain `top`, `bottom` parameters; `Ratio::new` keeps its two, by the plan (C5) |
| D1 | The comment says "`power` above zero" and states the 2^102 it rests on |
| D2 | `Worth::TooFine` gives the steps to 1/2,048: a top below 2^116 over a bottom past 2^127 |
| D3 | Each such step is checked and returns `working_fault`; `# Errors` says so with the bound |
| D4 | The middle steps are written, in `recounted` |
| D5 | The file comment now says each operation's own order of checks names the earlier cause. The second half is not changed: the sentence at line 74 is the plan's wording (C13) |
| D6 | "When nothing was lost it is 0/1 and nothing else"; `result` is "what the rounding gave" |
| D7 | The codes are kept, each with its reason in a sentence beside it |
| D8 | The two constants are `MINUS_HALF_TURN` and `MINUS_QUARTER_TURN`, with the reason |
| D9 | `ZERO` says it is the origin to give `round` for a point with none |
| D10 | `lib.rs` says once where `saturating_` is used and why it never clamps |
| D11 | The note about a later part is removed |
| E1 | `Debug` on `Worth`, and on the new `Places` |
| E2 | One check, `Limit::holds`, for the four limits that are the same both ways |
| E3 | The six bodies are two lines each: the shared shape went into `Fraction` |
| E4 | The read named no lines. Each file's public type now stands before its private constants, `Ratio`'s methods are in the plan's order, and private helpers come last |

No public name, path or signature changed beyond the amended plan's three and the new variant.

### C. Every place that returns `working_fault`

48 lines in 27 functions. Each line's bound is in the comment of its function.

- `working.rs`: `Division::lowest_terms` (a bottom not above zero; the two dividings by the
  common factor); `Division::round` (a bottom not above zero; the two dividings; what is left
  of the divisor; one more on the whole part; the sign of the remainder); `common_factor` (a
  factor that does not fit); `with_sign`.
- `ratio.rs`: `multiply` (the two products, 126 bits); `plus` (the sum of the cross products).
- `length.rs`, `child_steps.rs`: `plus`, `minus` (54 bits); `Length::scale_to_child_steps`
  (126 bits); `Length::to_child_steps` (63 bits); `ChildSteps::scale_to_length` (73 bits);
  `ChildSteps::to_length` (any refusal of the rounding).
- `angle.rs`: `Angle::from_wide` (a count within one turn that does not fit 64 bits).
- `decimal.rs`: `plus` (121 bits); `multiply` (the sum of the places); `to_ratio` (ten to the
  places; any refusal of `Ratio::new`); `times_measure` (ten to the places; the bottom, 123
  bits); `recounted` (the power of ten on the bottom, and the bottom).
- `fraction.rs`: `plus` (the two dividings; the step moved; the remainder's size); `scale` (the
  top's size); `cancel` (the two dividings by the common factor).
- `bits.rs`: `Measured::new` (the exponent in 32 bits; less 1,075; the whole number times the
  top, 116 bits); `without_whole_turns` (the turn's worth; the remainder; the doubling; the
  remainder again); `with_power_on_bottom` (the twos left).
- `double.rs`: `angle_from_bits` (a count too large after whole turns are taken out).

Of the 43 public operations that return a `Result`, 37 can reach one of these lines in their
text. The six that cannot are `Ratio::turn_over` and the makers `Length::new`,
`ChildSteps::new`, `Decimal::new`, `Angle::new` and `Skew::new`.

### D. Checks

- After T23, T24, T25 and T26 the four checks were run. After T24 clippy failed once, on two
  missing `# Errors` sections, which came with T25. After T25 it failed once, on a block nested
  too deep in `bits.rs`, which was split in two functions. The tests passed each time.
- `tests/cases/build_cases.rs` is updated for the three signatures and checks the new name and
  its sentence: 275 cases and the chain of 300 levels, 399 lines. A case that met
  `working_fault` would fail, as each expects its own text. With the same fault planted by hand
  as before it failed; restored, it passed.
- Outside the repository, with the same generator as before: 280,000 random cases against the
  amended code, none differing and none returning `working_fault`; 112,000 of them against the
  code as it stands. The nine programs that must not build did not, the dropped rounding now
  written with `?` as the amended plan has it, and the control built. Every public item was
  again held to the amended plan's signature.
- `cargo doc` with warnings refused: exit code 0.

### E. The gates, as run

From the worktree, on a warm build folder, after `cargo xtask maps` (exit code 0). No file was
staged for them. The lines the gate wrote are quoted whole.

`cargo xtask gate quick`, budget 30 s, started 20:54:42 and ended 20:54:42:

```
layout: passed (0 s)
lints: passed (0 s)
spelling: passed (0 s)
quick gate: passed in 0 s
exit code 0
```

`cargo xtask gate full`, budget 60 s, started 20:54:45 and ended 20:54:49:

```
layout: passed (0 s)
lints: passed (0 s)
spelling: passed (0 s)
tests: passed (3 s)
unused outside code: passed (0 s)
outside code: passed (0 s)
full gate: passed in 3 s
exit code 0
```

### F. Not checked, and for the lead

- The Deep gate was not run, for the reasons given in section 6.
- No case can reach a line of part C, so none shows that it returns `working_fault` (C22).
  The bounds were read by me alone.
- The case writer's updated cases: not seen.
- T27 says to add new files to git, and the order says to stage nothing further. There was no
  new file, so the two did not meet; but the index is behind the working tree.
- `decimal.rs` is 390 lines and `build_cases.rs` 399. A further comment of any length in
  either needs room made first.
- A guard blocked two of my commands, each for text that held the letters of a history
  command the lead alone may run, in a search pattern and in these notes. Neither command
  changed history. I ran the read without the pattern and wrote this section another way.

## Review fixes of 2026-12-10

For findings 5a, 5b, 5c and 8 of `docs/reviews/NUMBERS_REVIEW_FINDINGS.md`, on the owner's
"Yes, fix them". Only comments changed: no name, signature, body or test file. This is a
proposal. Nothing is committed and nothing is staged.

### A. Finding 5: the three comments

- **5a, `double::angle_from_bits`.** The comment said the top is below 2^102, which is false at
  a power of 0 or less. It now gives the true reason, by the power: after
  `without_whole_turns` the power is never above 0; a power that was above 0 has been worked
  into a top below 2^102; at 0 the top is as it was, under 2^116, and is multiplied by 1; below
  0 it goes on the bottom, which can make the count too fine but never too large. The
  `# Errors` text no longer says whole turns are taken out for every input, and
  `without_whole_turns` now says a count whose power is 0 or less is handed back as it is.
- **5b, `Measured::new`.** The subtraction lies from -1,075 to 971; an exponent of 0 then takes
  -1,074, so the power kept lies from -1,074 to 971. Both are now said, and "at most 2^63" is
  "at most 2^63 - 1".
- **5c, `working::common_factor`.** The bound "no larger than either number's size" is gone,
  and so is the clause "no number of the part is -2^127", which I could not prove. The function
  now states its condition, a second number above zero, and that both callers pass a bottom
  there. The reason given is the one that holds: the factor fails to fit only at 2^127, and with
  a second number above zero it is at most that number.

### B. Every other comment beside a `working_fault` line

All 27 functions were read again for two faults: a bound not true for every input of the
function, and a guarantee that rests on the callers without saying so.

**Changed, because the guarantee rested on a caller or a maker and did not say so:**

- `Division::lowest_terms`, `Division::round`: each said "no input causes" the fault, but a
  bottom that is not above zero does. They now say the fault is for exactly that, which breaks
  the maker's promise, and for nothing else. `round` also says why the remainder has a negative
  and why the loss's lowest terms cannot fail.
- `working::with_sign`: now states that the size must be from zero up, as every caller's is.
- `fraction::cancel`: now states that the bottom's factor must be above zero, as each one
  `Fraction::scale` passes is.
- `Length::rounded`, `ChildSteps::rounded`, `Decimal::rounded`: each now says the fault is only
  for a division whose bottom is not above zero, which no caller passes.
- `decimal::recounted`: its bounds (a bottom below 10^18, at most 36 places dropped) are true
  only for its three callers. It now names them and what each passes.
- `Measured::with_power_on_bottom`: see part C.

**Changed, to say what the bound rests on, though it was true:**

- `Measured::without_whole_turns` (the turn's worth is above zero, so each remainder can be
  taken); `Measured::round` (every division `worth` hands back has a bottom above zero);
  `Measured::with_power_on_top` (the top is from zero up).
- `Fraction::plus`, `Fraction::scale`, `Fraction::round`: each now names the fact about every
  `Fraction` it rests on: a bottom above zero, a top of at least -(2^127 - 1).
- `Ratio::new`, `Ratio::multiply`, `Ratio::plus`; `Length::scale`,
  `Length::scale_to_child_steps`; `ChildSteps::scale`, `ChildSteps::scale_to_length`,
  `ChildSteps::to_length`: each now says why the bottom it rounds or cancels is above zero.
- `Decimal::to_ratio` (the bottom is from 1 up); `Decimal::times_measure` (the bottom is above
  zero); the two `round`s of `unrounded.rs` (they now point at `Fraction::round`).

**Read and left as they were, the bound being true for every input:** `Length::plus`,
`Length::minus`, `ChildSteps::plus`, `ChildSteps::minus` (54 bits); `Length::to_child_steps`
(63 bits); `Angle::from_wide`; `Decimal::plus` (121 bits); `Decimal::multiply` (the places);
the `plus` and the `scale`s of `unrounded.rs`; and the public operations of `decimal.rs` and
`double.rs` whose `# Errors` point at the private functions above.

### C. One thing found that is not a comment, and not changed

`Measured::with_power_on_bottom` shifts the top right by the count of twos it cancels. For a
top of zero that count would be 128, and a shift by 128 bits stops a debug build and is wrong
in a release build. No input reaches it: `Measured::worth`, its one caller, answers a top of
zero before it calls. But the guard is the caller's, and what it guards is not a
`working_fault` line, so the list of 48 did not hold it. The comment now states the
condition. I did not change the body, as the order was for comments only. One checked shift
that returns `working_fault` would make it like the rest; that is for the lead to decide.

### D. Finding 8: the used-by lists

Every list in the crate was set against a search of the source: for each function, the
names it writes and the methods it calls, with each method call's receiver read by hand. A
type's own methods are not listed for it, and a function that calls itself is not listed.

Lists changed:

- `Direction`: `Measured::round_too_fine` added.
- `ExactLoss`: `Fraction::round` added.
- `Loss`: the eight items of the finding added, and `Rounded::lost` and `Rounded::new`.
- `Cause`: `Rounded::cause` and `Rounded::new` added.
- `Rounding`: the three private `Length::rounded`, `ChildSteps::rounded` and
  `Decimal::rounded` added, and the four functions of `double` named one by one.
- `Rounded`: now "the same 21 items as `Rounding`".
- `Ratio`: `Decimal::times_measure` added, and each user named in place of "every `scale`".
- `Length`, `ChildSteps`: the three methods of the unrounded count named in place of its type.
- `GridChange`: the four methods of `unrounded.rs` named one by one.
- `working::Division`: each user named in place of types and modules, 26 in all.
- `Fraction`: "and the `new` of each" added.
- `Refusal`, and its file: "every function ... public or private" in place of "every
  operation".

The other lists were checked and are unchanged.

### E. Checks and gates

With the case writer's files joined, as the lead left them, and not touched:
`cargo clippy -p verity-numbers --all-targets -- -D warnings`, exit code 0; `cargo fmt --check`,
exit code 0; `cargo nextest run -p verity-numbers`, exit code 0, "50 tests run: 50 passed, 0
skipped"; `cargo doc` with warnings refused, exit code 0. The largest files are `decimal.rs`
at 394 lines and `build_cases.rs` at 399.

After `cargo xtask maps` (exit code 0), with nothing staged:

`cargo xtask gate quick`, budget 30 s, started 21:41:28 and ended 21:41:28:

```
layout: passed (0 s)
lints: passed (0 s)
spelling: passed (0 s)
quick gate: passed in 0 s
exit code 0
```

`cargo xtask gate full`, budget 60 s, started 21:41:31 and ended 21:41:36:

```
layout: passed (0 s)
lints: passed (0 s)
spelling: passed (0 s)
tests: passed (3 s)
unused outside code: passed (0 s)
outside code: passed (0 s)
full gate: passed in 4 s
exit code 0
```

### F. Not checked

- No case can show that a comment is true. The bounds were read by me; the three of finding 5
  follow the checker's working.
- The used-by lists were made by a search and by reading, not by a tool (C3).
- The Deep gate was not run.

### G. The shift of part C, made a checked step, and the search for others like it

On the lead's decision under ruling C16, after part C. Private bodies changed here; no public
name, signature or behaviour did, and no test file was touched.

**The shift.** In `Measured::with_power_on_bottom` the top is now shifted by `checked_shr`, and
a shift that cannot be taken is `working_fault`. `Measured::worth` still answers a top of zero
before it calls. The comment gives the bound (a top that is not zero has at most 127 low zero
bits) and says the function rests on `worth` for the answer only, not for safety.

**The search.** Every shift, remainder, division, negation, absolute value, power and use of a
`saturating_` method in `src/` was read again, with every private maker; there is no index.
The question for each: is it right for any value of its own inputs, or only for what a caller
or a maker passes?

Found and changed:

1. `Measured::with_power_on_bottom`, the shift: above.
2. `Measured::with_power_on_bottom` and `Measured::with_power_on_top`, the power's sign. Each
   took the size of the power and was right only because `worth` had looked at its sign; with
   the wrong sign each would have multiplied where it should divide, and given a wrong count.
   Each now checks the sign itself, and the wrong one is `working_fault`.
3. `ExactLoss::new`. It took a division "already in lowest terms" on the caller's word. It now
   brings the division to lowest terms itself and returns a `Result`; `Division::round` calls
   it with `?`. The used-by list of `Division::lowest_terms` is changed to match.
4. `Decimal::digits_at(places)`. It was right only for a count of places at least its own and
   at most 18, as its two callers pass. It has no `Result` to refuse with, as
   `compare_amount` has none, so it could not be made checked. It is now
   `digits_beside(other)`, which takes the other decimal and works out the larger count of
   places itself; for any two decimals that is at most 18 places more. A private name changed.

Found and not changed:

5. `Ratio::whole(steps)`, the `const` maker for the measures. For `steps` of -2^63 it makes a
   ratio that breaks what `Ratio::negate` rests on. Its seven callers are constants in
   `measure.rs`, each far inside the limits. I could not make it checked: a `const fn` cannot
   yet call the checked steps, a `Result` would change its signature and each constant, and an
   assertion would be a step that stops. Its comment now says it is the one unchecked maker.
   This one is for the lead to decide.

Read and left, as each cannot fail for any value of its own inputs:

- `Angle::new_by_whole_turns` and `Angle::from_wide`: a remainder by a whole turn, a constant
  that is not zero; the subtraction that follows is from a count known, from the line above,
  to lie from a half turn up to a whole one.
- `Measured::new`: a shift of 64 bits by the constant 52; the constants of `bits.rs` are
  worked when the crate is built.
- Every `negate`, and `Angle::plus` and `minus`: each rests on the limits of its own type,
  whose field is private and whose makers all check, `Ratio::whole` aside (item 5).
- `Ratio::new` and `Decimal::divide`: each takes a sign with `signum` after it has itself
  refused a zero.
- `working::wide_product` and `decimal::places_sum`: right by the types of their two numbers.
- `working::common_factor`: its remainder ends the loop where the smaller number is zero.
- `Limit::holds`, `grid::count_in_range`, `GridChange::factor`, `QuarterTurns::turn`,
  `Fraction::whole`, `Rounded::new`: no step that can fail.
- `decimal::recounted`: its steps are all checked. Which name a failed step on the top gets
  rests on its callers, as its comment says since part B.
- `Measured::round_too_fine`: no step that can fail. Its answer is right only for a count that
  `worth` found too fine, which is what it is for.

**Checks.** `cargo clippy -p verity-numbers --all-targets -- -D warnings`, exit code 0;
`cargo fmt --check`, exit code 0, and no file was formatted; `cargo nextest run -p
verity-numbers`, exit code 0, "54 tests run: 54 passed, 0 skipped", with the case writer's 30
files joined; `cargo doc` with warnings refused, exit code 0. Outside the repository, 112,000
more generated cases, none differing. `bits.rs` is 229 lines and `decimal.rs` 396.

After `cargo xtask maps` (exit code 0), with nothing staged:

`cargo xtask gate quick`, budget 30 s, started 21:46:03 and ended 21:46:04:

```
layout: passed (0 s)
lints: passed (0 s)
spelling: passed (0 s)
quick gate: passed in 0 s
exit code 0
```

`cargo xtask gate full`, budget 60 s, started 21:46:06 and ended 21:46:11:

```
layout: passed (0 s)
lints: passed (0 s)
spelling: passed (0 s)
tests: passed (3 s)
unused outside code: passed (0 s)
outside code: passed (0 s)
full gate: passed in 4 s
exit code 0
```

No case can reach the new `working_fault` lines, so none shows what they return (C22). They
bring the count to 52 lines in 28 functions.
