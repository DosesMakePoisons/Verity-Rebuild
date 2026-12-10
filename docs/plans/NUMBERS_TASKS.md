# Numbers: the task list for step 1

**Written 2026-12-10 by the planner, with `docs/plans/NUMBERS_PLAN.md`, from
`docs/briefs/NUMBERS_BRIEF.md` as ruled that day.** Section 2 is the builder's and the twin
builder's ordered tasks. Section 3 holds what the lead must see: contradictions and open points.
Section 4 is the case writer's list. Section 5 maps the brief's planted faults to the cases that
must catch them. Section 6 is the agreement check of W2. Nothing here is ruled, and nothing here
says the part is done or right: the gate and the owner decide.

## 1. How to read this list

- A task names what is built, in which file, the brief statements and guide rules it serves,
  the tasks it needs, and how it is checked. Statement names are the brief's (Gen, Len, Rat,
  Rnd, Dec, Ang, Skw, Chi, Dbl); rule names are the guide's; "standard" is
  `docs/CODE_STANDARD.md`; "plan s3.5" is section 3.5 of the plan.
- **After every task** the crate builds, `cargo clippy -p verity-numbers --all-targets -- -D
  warnings` passes, `cargo fmt --check` passes, and `cargo nextest run -p verity-numbers` runs.
  So each task adds its own `pub mod` line to `lib.rs` and writes the item comments and the
  used-by lists of what it adds (H11, standard section 8), with an `# Errors` section on every
  function that returns a `Result`, and the bound of plan s7 beside each operation.
- "Checked by" names the case groups of section 4 (such as **K-Len3**). The builder cannot see
  the case writer's cases until both are done (roster step 4); it checks each task meanwhile
  with its own checks in `tests/cases/build_cases.rs` (item C8). The case groups are run
  against both builds at roster step 5.
- The two builds follow the same tasks, apart (W1). The order is the same for both; each may
  split a task further.

## 2. The tasks

**T1. The crate's frame.**
- Build: `crates/numbers/Cargo.toml` exactly as plan s1; the line `"crates/numbers"` in the top
  `Cargo.toml`'s `members`; `src/lib.rs` with its file comment, the three attributes of plan s6
  and no `pub mod` yet; `tests/cases.rs` holding only `mod build_cases;` by `#[path]`, and an
  empty `tests/cases/build_cases.rs` (item C8).
- Serves: H8, H14 (no dependencies, no dev-dependencies); H2, H3, H6 (the lint list and the
  three attributes); standard sections 2 and 7; X3; brief section 2 ("Uses").
- Needs: nothing.
- Checked by: the build and lint steps above; the gate's parts test and the gate program's
  existing case "H8 numbers' tests using nothing pass" (`xtask/tests/cases/test_use_cases.rs`),
  at the Quick gate of T22.

**T2. The one error type.** `src/refusal.rs`: `Refusal` with its ten variants in the plan's
order, `name()`, `Display` with the wording of plan s3.1, `std::error::Error`.
- Serves: Gen 4, Gen 7 (the names and what each means); H7; R10; standard sections 6 and 9.
- Needs: T1.
- Checked by: **K-Gen4**; every refusal case in section 4 checks a name.

**T3. What a named rounding takes and hands back.** `src/rounding.rs`: `Direction`, `Cause` with
`name()`, `Rounding`, `Mark` with `name()`, `ExactLoss` with `top()` and `bottom()`, `Loss`,
`Rounded<T>` with `result()`, `lost()`, `cause()` and `#[must_use]`. Their `pub(crate)` makers
come with T9, their first user (see T4).
- Serves: N3; Gen 5; Rnd 1, Rnd 2, Rnd 5; Dbl 3 (the mark's names); decisions 4, 5, 20;
  standard sections 4 and 6.
- Needs: T1.
- Checked by: **K-Rnd2**, **K-Rnd5**, **K-Dbl3**, **K-Build** (the dropped rounding).

**T4. The one exact rounding (private).** A private module, named by the builder, holding:
cancelling common factors of two 128-bit numbers; and the rounding of an exact fraction (a
signed top, a positive bottom, each at most 2^127 - 1 in size) in a `Direction`, handing back
the whole number and the loss in lowest terms. A half is found by comparing the remainder with
what is left of the divisor, never by doubling it.
- **Built with its first users, not alone.** The workspace denies `unused`, so a private or
  `pub(crate)` item that nothing uses yet fails the build as dead code. The cancelling lands
  with T5 (`Ratio::new` uses it); the rounding, and T3's `pub(crate)` makers of `Rounded` and
  `ExactLoss`, land with T9 (`Length::scale` uses them). T4 is written here so that both builds
  know it is one piece of working, shared by every rounding of the part.
- Serves: Rnd 3, Rnd 4; decision 6 (halves away from zero); N2, N3; Gen 7.
- Needs: T3.
- Checked by: through every rounding case, first **K-Rnd-table** and **K-Rnd4**.

**T5. A ratio is made.** `src/ratio.rs`: `Ratio::new`, `top`, `bottom`, `negate`, `turn_over`,
with T4's cancelling. The `pub(crate) const` maker the measures need lands with T7, its user.
- Serves: N4; Rat 1, Rat 2, Rat 4; decision 3; Gen 1, Gen 2.
- Needs: T2, T4 (cancelling).
- Checked by: **K-Rat1**, **K-Rat2**, **K-Rat4**, **K-Gen1**.

**T6. Ratio arithmetic.** `src/ratio.rs`: `multiply`, `plus`, `minus`, and `PartialOrd`/`Ord`
by cross products.
- Serves: Rat 3, Rat 5, Rat 6; C3; N2, N4; Gen 7 (rows Rat 3, Rat 5, Rat 6).
- Needs: T5.
- Checked by: **K-Rat3**, **K-Rat5**, **K-Rat6**.

**T7. The measures.** `src/measure.rs`: the seven constants of plan s3.4.
- Serves: Len 1, Chi 1; decision 17 (1,000 child steps to the unit, kept private).
- Needs: T5.
- Checked by: **K-Len1**, **K-Chi1**.

**T8. A length is made, added and compared.** `src/length.rs`: `Length::ZERO`, `new`, `count`,
`plus`, `minus`, `negate`; the derived order.
- Serves: N1; decision 2; Len 1 to Len 4; Gen 1 to Gen 3; H5, H7.
- Needs: T2.
- Checked by: **K-Len2**, **K-Len3**, **K-Len4**.

**T9. A length times a ratio.** `src/length.rs`: `Length::scale`.
- Serves: Len 5 to Len 8; N2, N3, N4; I4 (Len 6); decision 6; decision 7b (a flip as a negative
  ratio, Ang 7); Rnd 3; the table of brief section 3.4.
- Needs: T3, T4, T5, T8.
- Checked by: **K-Rnd-table**, **K-Rnd3**, **K-Len5**, **K-Len6**, **K-Len7**, **K-Len8**,
  **K-Ang7**, **K-Gen5**.

**T10. Child steps, and the exact step down and the rounded step up.** `src/child_steps.rs`:
`ChildSteps::ZERO`, `new`, `count`, `plus`, `minus`, `negate`, the derived order,
`ChildSteps::to_length`; and in `src/length.rs`, `Length::to_child_steps`.
- Serves: N7; decisions 8, 10, 17; Chi 1 to Chi 5; X9 (Chi 3 alone proves the step down).
- Needs: T4, T8.
- Checked by: **K-Chi1** to **K-Chi5**, **K-Build** (mixing the grids).

**T11. One rounding across a level.** `Length::scale_to_child_steps` in `src/length.rs`;
`ChildSteps::scale`, `ChildSteps::scale_to_length` in `src/child_steps.rs`.
- Serves: Chi 6, Chi 7; N7 ("a scale and a change of grid at one level are one named
  rounding"); Gen 7 (rows Chi 6).
- Needs: T9, T10.
- Checked by: **K-Chi6**, **K-Chi7**.

**T12. Angles and skews.** `src/angle.rs`: `Angle::new`, `new_by_whole_turns`, `count`, `plus`,
`minus`, `negate`, `quarter_turns`, the derived order. `src/skew.rs`: `Skew::new`, `count`,
`negate`, the derived order. `src/quarter_turn.rs`: the enum `QuarterTurns` alone, which
`quarter_turns` hands back.
- Serves: N5; decisions 12, 13; Ang 1 to Ang 5; Skw 1; G1 (one spelling of each direction);
  Gen 7 (row Ang 3).
- Needs: T2.
- Checked by: **K-Ang1** to **K-Ang5**, **K-Skw1**, **K-Build** (an angle plus a skew).

**T13. Quarter turns of counts.** `src/quarter_turn.rs`: `turn_lengths`, `turn_child_steps`.
- Serves: N6; decision 7a and 7c; Ang 6, Ang 7.
- Needs: T10, T12.
- Checked by: **K-Ang6**, **K-Ang7**.

**T14. Decimals, exactly.** `src/decimal.rs`: `Decimal::new`, `digits`, `places`, the derived
`Eq`, `compare_amount`, the hand-written `Ord`, `plus`, `minus`, `negate`, `multiply`,
`to_ratio`.
- Serves: N8; decision 1; Dec 1 to Dec 3; Dec 4 (exact multiply); Rat 7; I6; C3.
- Needs: T2, T5.
- Checked by: **K-Dec1**, **K-Dec2**, **K-Dec3**, **K-Dec4** (exact), **K-Rat7**.

**T15. Decimals, rounded.** `src/decimal.rs`: `multiply_to_places`, `to_places`, `divide`.
- Serves: Dec 4 (to places), Dec 5, Dec 6; N3, N8; Gen 4 (`divide_by_zero` before
  `decimal_range`); Gen 7 (the method of Dec 6).
- Needs: T4, T14.
- Checked by: **K-Dec4** (to places), **K-Dec5**, **K-Dec6**, **K-Gen4**.

**T16. A typed decimal becomes whole steps.** `src/decimal.rs`: `to_length`,
`to_child_steps`, `to_angle`, `to_skew`. If `decimal.rs` would pass 400 lines, the shared
working moves to a private module (plan s1.1).
- Serves: Dec 7; decision 16; N5 (a rounded angle into range, a rounded skew checked after);
  Rnd 4 (its cases go through Dec 7); L31.
- Needs: T8, T10, T12, T15.
- Checked by: **K-Dec7**, **K-Rnd4**.

**T17. Unrounded counts: made, turned and rounded.** `src/unrounded.rs`: both types with `new`,
`negate`, `round`; and in `src/quarter_turn.rs`, `turn_unrounded_lengths` and
`turn_unrounded_child_steps`.
- Serves: N7; decision 21; Chi 9, Chi 11; Ang 6 (unrounded counts); Rnd 4 (a bottom above
  2^126).
- Needs: T4, T10, T13.
- Checked by: **K-Chi9**, **K-Chi11** (with origin), **K-Ang6**.

**T18. Unrounded counts: the two exact operations.** `src/unrounded.rs`: `plus`, `scale`,
`scale_to_child_steps`, `scale_to_length`, by the *add* and *scale* methods of plan s7.
- Serves: N2, N7; decisions 9, 18, 19; Chi 8, Chi 10, Chi 11 (its equivalence with Chi 6), Chi
  12, Chi 13; Gen 7 (rows Chi 10).
- Needs: T6, T11, T17.
- Checked by: **K-Chi10**, **K-Chi11**, **K-Chi13**, **K-X10-chain**, **K-13000**.

**T19. The rounding from a double's bits.** `src/double.rs`: the four functions of plan s3.10,
and the private reading of the bits.
- Serves: G1; decisions 14, 20; Dbl 1 to Dbl 4; Gen 6; F1, H3; the Numbers side of T4, I5, T5
  and T7 (one named rounding for a double); L9, L10.
- Needs: T4, T8, T10, T12.
- Checked by: **K-Dbl1** to **K-Dbl4**, **K-Gen4** (`not_finite` first).

**T20. Every item said in words.** A pass over the whole crate: each file's opening comment
(what it is for, where it fits, what uses it); each public item's comment (what it promises,
what it rounds, what it refuses and by which name, and its used-by list, plan s3.11); one "why"
comment with the bound of plan s7 beside each operation, and beside each step that cannot fail
in an operation with no `Result` (plan s6). The owner writes or rewrites these comments; this
task gives him a true first draft.
- Serves: H11; standard section 8; Gen 7 ("the builder shows, for each operation, a bound").
- Needs: T2 to T19.
- Checked by: the reviewers (roster step 9); the used-by check when the map tool has one (item
  C3).

**T21. Every file inside its limits.** Each file at most 400 lines, each function at most 60
lines unless long but flat with its written reason, nesting at most three (H9; standard
sections 5 and 7). A file that has grown past 400 lines gives its private working to a private
module.
- Serves: H9; standard sections 5 and 7.
- Needs: T20.
- Checked by: the gate's hygiene step and the lints.

**T22. The Quick gate.** New files added to git first (B8), then `cargo xtask maps` and
`cargo xtask gate quick`. The builder stops when Quick passes (roster, builder role).
- Serves: B2, B8; M1, M2 (the maps); M4 (the new public items are pointed out to the owner).
- Needs: T21.
- Checked by: the gate.

## 3. For the lead: contradictions and open points

Each is listed, not settled. The plan takes the side named, so the builds can start; the lead
or the owner may turn any of them.

- **C1. The build-failure case runs inside the one test program.** The brief's section 5 (L24
  to L26) says a program that mixes the grids "cannot be a case in the one test program (X3)",
  and that "a second program needs his word". The plan makes it a case that runs
  `cargo check` on a throwaway workspace (plan s8), tried in a scratch folder on 2026-12-10.
  This keeps one test program and adds no outside code, but it starts the compiler from a
  test. If the lead will not have that, the brief's own route stands: a second program, on the
  owner's word.
- **C2. Rnd 1 holds only in part.** It says a caller "cannot throw away the whole of what a
  rounding hands back without the build failing". Tried: a bare dropped `Rounded` fails the
  build; `let _ = ...` on one builds. Standard section 6 forbids `let _ =` on a result but no
  lint in the workspace list enforces it. `clippy::let_underscore_must_use` does (tried). The
  plan turns it on in Numbers' own `lib.rs`; to bind the callers in later parts it must join
  `[workspace.lints.clippy]` in the top `Cargo.toml`, which is the lead's to propose.
- **C3. The used-by check is not built.** The brief's section 6 says "The tool checks each list,
  so a 'none yet' on an item that something calls fails". `xtask/src/maps.rs` says "the check
  that used-by lists are true is not built yet". Until it is, the lists of T20 are checked by
  reviewers only.
- **C4. "Over the function map" cannot see a double.** The brief's section 5 (L9, L10) asks that
  "no public item names a double type (X8, over the function map)". The map lists names, not
  signatures (`maps/ITEMS.md`). The plan's case reads the crate's source at run time instead
  (K-Gen6). The words "every public operation that can lose value takes a direction and a
  cause" are held by the signatures themselves: all 18 roundings take a `Rounding`.
- **C5. Two parameters of one plain type.** Standard section 5 says two parameters of the same
  plain type should get their own types. `Ratio::new(top: i64, bottom: i64)` keeps two `i64`s,
  as every statement of the brief writes a ratio as top over bottom. `QuarterTurns::turn_...`
  takes `first` and `second` of one type (not a plain one). Wrapping each would add a type per
  number with no check of its own.
- **C6. A near-duplicate operation.** `ChildSteps::to_length(rounding)` equals
  `scale_to_length` by 1/1, but cannot be refused, so its signature has no `Result` (Chi 4).
  Standard section 9 asks for no second helper under a new name. The plan keeps both.
- **C7. Never-refused operations and "no operation wraps round" (Gen 3).** Under the lint
  `arithmetic_side_effects` every step is a checked method that returns an `Option`. In an
  operation with no `Result`, the builder either uses a method that the bound shows never wraps,
  or handles a `None` that cannot arise; either way the bound is written beside it (plan s6).
  Reviewers should see this as deliberate, not as a hidden wrap.
- **C8. Who writes the builder's tests.** Guide section 18 says the builder "writes the part and
  its tests"; the roster, which governs, gives the cases to the case writer and keeps the
  builder from them. The plan gives the builder's own checks the file
  `tests/cases/build_cases.rs` and the case writer every other file of `tests/`, so they never
  write one file. Joining the two worktrees' `tests/cases.rs` (one `mod` line each) is the
  lead's, as is whether the builder's checks stay.
- **C9. The budgets are not measured.** B3 sets 60 seconds for Full and 180 for Deep, and Deep
  plants faults in all code changed since `main`, which at step 1 is the whole crate. The
  gate program's own run planted 127 faults in 88 seconds; Numbers will be larger, and every
  planted fault reruns the whole test program, the 13,000 check and the build-failure case
  among them. None of this has been timed; the planner could not run it. The lead should time
  the Full and Deep gates on the first build before trusting the budgets.
- **C10. The form of a used-by list.** The brief counts "the items of the part that call it";
  the gate program's comments also name their test cases. The plan follows the brief.
- **C11. New terms for guide section 2 (H10).** The plan uses these, which section 2 does not
  hold as headwords: **loss** and **exact loss** (section 2 has "lost", and uses "a loss" in
  defining "mark"); **rounding**, for the pair of a direction and a cause that every named
  rounding takes; **quarter turn** (the brief says it is the guide's "right angle");
  **negate**, for "changing the sign"; **bits**, for a double's raw 64 bits; and **origin**,
  which section 2 uses in "local distance" and "level" but does not define.
- **C12. Two guide rows the brief reads past.** Section 9's Numbers row says "Lengths, ratios,
  decimals, angles, named rounding" and leaves out skews and the child grid; H14 does not say
  whether it covers the tests. Both have proposed wording in `NUMBERS_GUIDE_CHANGES.md`
  (changes 10 and 11). The plan follows the brief, and the gate already refuses a test use.
- **C13. A refusal's wording.** The `Display` sentences of plan s3.1 are the planner's. R10 wants
  a refusal shown plainly, and the owner writes what users read.
- **C14. Writing files while a gate runs.** The build-failure case writes and removes a
  throwaway folder under `target/tmp` (`CARGO_TARGET_TMPDIR`) while the gate's test step runs.
  B7 says "no file changes while a gate runs"; the guard blocks edits to a worktree's source and
  inputs, which `target/` is not. Read strictly, B7 would forbid it.
- **C15. The card's four cases on an unrounded count from a top and a bottom** (brief section 5,
  L12) are not owed as such: the plan offers no such maker (plan s9, choice 8). Their point,
  rounding with a bottom above 2^126 and no doubled remainder, is proved by Chi 13 "at the
  limit" and by Dbl 3's fractions.

## 4. The cases owed (for the case writer)

Written as runnable checks in `crates/numbers/tests/`, using only the public interface of the
plan and the standard library. Each case's name starts with its rule and statement (X4), such
as `"N1 Len 3 largest plus 1 is length_range"`. A failing run names every failing case (X2).
The expected numbers are the brief's: where this list says "as the brief", the case writer
copies them from the brief, works them again with exact arithmetic of its own, as X7 asks, and
writes them out in the case. The planner's own working of the same numbers agreed with the
brief on all 140 it checked (plan s10); that is no reason for the case writer to skip its own.

`LIMIT` below is 9,007,199,254,740,991. `r(direction, cause)` is a `Rounding` literal. "Lost
a/b" means `Loss::Exact` with `top() == a` and `bottom() == b`. Every refusal case checks
`Err(refusal)` and `refusal.name()`.

### 4.1 Every type (Gen)

- **K-Gen1** (G1). `Ratio::new(4, -6)` equals `Ratio::new(-2, 3)` and has top -2, bottom 3;
  `Ratio::new(0, 7)` is 0/1; `Ratio::new(0, 1).negate()` is 0/1; `Decimal::new(0, 2)?.negate()`
  equals `Decimal::new(0, 2)?`; every sum of angles in K-Ang4 is in range; nothing lost is
  exactly 0/1 in every rounding case that loses nothing.
- **K-Gen4** (R10). The ten names, each from `name()`, exactly as plan s3.1. Precedence: an
  infinity's bits times 0/1, by `double::length_from_bits`, is `not_finite`; `1 / 0` to 19
  places by `Decimal::divide` is `divide_by_zero`; `Ratio::new(i64::MIN, 0)` is `zero_bottom`.
- **K-Gen5** (N3, X8). For each of the 18 named roundings, called once with each `Direction`
  and once with each `Cause`, the `cause()` handed back is the one given. The 18:
  `Length::scale`, `Length::scale_to_child_steps`, `ChildSteps::scale`,
  `ChildSteps::scale_to_length`, `ChildSteps::to_length`, the two `round`s,
  `Decimal::multiply_to_places`, `to_places`, `divide`, `to_length`, `to_child_steps`,
  `to_angle`, `to_skew`, and the four functions of `double`. A `match` with no wildcard over
  `Direction` and over `Cause` in the case makes a new variant fail to build until the case is
  visited.
- **K-Gen6** (H3, X8). Every file under `env!("CARGO_MANIFEST_DIR")/src` is read; none holds
  the word `f32` or `f64`. A control: the same scan over a string holding `f64` finds it.
- **K-Gen7** (N2). One case per row of the brief's first table and each statement listed for
  it, so every refusal name is caused in each statement that names it (brief section 5,
  L17): the refusal cases of 4.2 to 4.9 cover them; this group holds a table that names, for
  each (refusal, statement) pair, the case that causes it, and fails if any pair has none.
- **K-Build** (N7 decision 10, Gen 2, Chi 9, Skw 1, Rnd 1, X6). The build-failure case of plan
  s8: nine mistake crates, each named in a "could not compile" line; the control not named.

### 4.2 Length (N1, N2)

- **K-Len1** (N1). The seven measures read back: `UNITS_PER_POINT` 50,800/1,
  `UNITS_PER_INCH` 3,657,600/1, `UNITS_PER_MILLIMETRE` 144,000/1, `CHILD_STEPS_PER_POINT`
  50,800,000/1, `CHILD_STEPS_PER_INCH` 3,657,600,000/1, `CHILD_STEPS_PER_MILLIMETRE`
  144,000,000/1, `NANODEGREES_PER_DEGREE` 1,000,000,000/1.
- **K-Len2** (N1, H5). `Length::new` of `LIMIT`, `-LIMIT`, 0 is taken and `count()` gives it
  back; of `LIMIT + 1`, `-LIMIT - 1`, `i64::MAX`, `i64::MIN` is `length_range`.
- **K-Len3** (N1, H7). Largest plus 1, smallest minus 1, largest plus largest, largest minus
  smallest: `length_range`. Largest plus smallest is 0.
- **K-Len4** (N1). `negate` of largest is smallest, never refused; order and equality by count.
- **K-Len5** (N2, N3). Times 1/1 and times 0/1: nothing lost. `Ratio::new(0, 1)?.turn_over()`
  is `divide_by_zero`. `LIMIT` times 2/1 is `length_range`, and `LIMIT` times 1/2 is taken: the
  range is checked on the rounded result.
- **K-Rnd-table** (N3). Every row of the brief's table in 3.4, in all three directions, by
  `Length::scale`, results and losses as the brief.
- **K-Len6** (I4). 144,000,000 times 1/50 is 2,880,000, nothing lost. 100 times 1/3 is 33, lost
  -1/3; 33 times 3/1 is 99.
- **K-Len7** (N2). `LIMIT` times (2^63 - 1)/(2^63 - 2): down and nearest give `LIMIT`, lost as
  the brief; up is `length_range`.
- **K-Len8** (N3). 1 times -1/2, nearest, is -1, lost -1/2; `plus` the origin 1 gives 0.

### 4.3 Ratio (N4)

- **K-Rat1** (N4). Every ratio made in 4.3 has its sign on the top, a bottom above 0, lowest
  terms.
- **K-Rat2** (N4). 4/-6 is -2/3; 0/7 is 0/1; -2^63/2 is -4,611,686,018,427,387,904/1; -2^63/1
  and 1/-2^63 are `ratio_range`; -2^63/-2^63 is 1/1; 5/0 is `zero_bottom`.
- **K-Rat3** (N4). (2^63 - 1)/1 times 1/(2^63 - 1) is 1/1. (2^63 - 1)/1 times 2/1, and
  1/(2^63 - 1) times 1/2, are `ratio_range`.
- **K-Rat4** (N4). 0/1 turned over is `divide_by_zero`; -2/3 turned over is -3/2; `negate`
  twice gives the same ratio; 0/1 negated is 0/1.
- **K-Rat5** (C3). 1/6 plus 1/3 is 1/2; 1/2^62 plus 1/2^62 is 1/2^61; 1/(2^63 - 1) plus
  1/(2^63 - 2) is `ratio_range`.
- **K-Rat6** (N4). (2^63 - 1)/(2^63 - 2) is less than (2^63 - 2)/(2^63 - 3).
- **K-Rat7** (I6). 0.02 is 1/50; 1.20 and 1.2 both give 6/5; the largest decimal with 18
  places gives a ratio, never refused.

### 4.4 Named rounding (N3)

- **K-Rnd2** (N3). `result()`, `lost()` and `cause()` are read on one rounding of each kind of
  result: `Length`, `ChildSteps`, `Decimal`, `Angle`, `Skew`.
- **K-Rnd3** (N3, X12). On a fixed-seed sample of lengths and ratios, and on both ends: nearest
  keeps lost in [-1/2, +1/2], down in (-1, 0], up in [0, 1); lost is 0/1 exactly when
  `result` times the bottom equals the exact product, worked by the case writer.
- **K-Rnd4** (N3). By Dec 7 (`Decimal::to_length`), with the ratio as the measure:
  0.500000000000000000 times (2^63 - 2)/(2^63 - 1) is nearest 0 and up 1; times
  (2^63 - 1)/(2^63 - 2) it is nearest 1, lost as the brief. And "at the limit" in K-Chi13,
  whose bottom is above 2^126.
- **K-Rnd5** (N3). The four cause names: `typed`, `scale`, `parent_grid`, `working_limit`.

### 4.5 Decimal (N8, C3)

- **K-Dec1** (N8). `new(999_999_999_999_999_999, 18)` and its negative are taken;
  `new(10^18, 0)` is `decimal_range`; places 0 to 18 are taken, and 19 and 255 are
  `decimal_range` (X8: every count of places a `u8` can hold, 0 to 255).
- **K-Dec2** (N8, L31). 1.20 is not equal to 1.2; `compare_amount` gives `Equal`; 0, 0.0 and
  0.00 are three values of one amount; the order is 1.2, 1.20, 1.3.
- **K-Dec3** (N8). 1.20 plus 1.2 is 2.40; 1.20 minus 1.2 is 0.00; 1.5 plus 2 is 3.5; 0.1 plus
  999,999,999,999,999,999 is `decimal_range`; `negate` keeps the places.
- **K-Dec4** (N8). Exact: 1.20 times 1.2 is 1.440; 0 with 18 places times 0.0 is
  `decimal_range`; 123456789.123456789 times 2.000000001 is `decimal_range`; 0.0000000001
  squared is `decimal_range`. To places: the first, to 9 places nearest, is
  246913578.370370367, lost -123,456,789/1,000,000,000; the second, to 18 places nearest, is
  0, lost -1/100; 1.20 times 1.2 to 3 and to 5 places loses nothing.
- **K-Dec5** (N8, L32). 1.2 to 2 places is 1.20, nothing lost; to 1 place the same value; 1.25
  to 1 place nearest is 1.3, lost +1/2; 20.695475 to 2 places: nearest and up 20.70, lost
  +181/400; down 20.69, lost -219/400; 999,999,999,999,999,999 to 1 place is
  `decimal_range`; any value to 19 places is `decimal_range`.
- **K-Dec6** (N8). 1 by 3 to 4 places: nearest 0.3333, lost -1/3; up 0.3334, lost +2/3. 1 by 8
  to 2 places: nearest 0.13, down 0.12; -1 by 8: nearest -0.13, up -0.12. Divisors 0, 0.0 and
  0.00 are `divide_by_zero`; 0 by 7 is 0, nothing lost; 999,999,999,999,999,999 by 0.1 to no
  places is `decimal_range`.
- **K-Dec7** (N8, N5, L31). As the brief: 12.5 by `UNITS_PER_MILLIMETRE` is 1,800,000, nothing
  lost; 1.20 and 1.2 by `UNITS_PER_POINT` are both 60,960; 0.00001 point is 1, lost +123/250;
  180 by `NANODEGREES_PER_DEGREE` is -180,000,000,000; 180.0000000005, nearest, is
  -179,999,999,999, lost +1/2; skew 89.9999999995 is `skew_range` nearest and up, and
  89,999,999,999 down, lost -1/2; -89.9999999995 is `skew_range` nearest and down, and
  -89,999,999,999 up, lost +1/2. 999,999,999,999,999,999 millimetres is `length_range` by
  `to_length` and `child_step_range` by `to_child_steps`.

### 4.6 Angle, skew and quarter turns (N5, N6)

- **K-Ang1** (N5). One degree is 1,000,000,000; order and equality by count.
- **K-Ang2** (N5). `Angle::new` of 180,000,000,000 and -180,000,000,001 is `angle_range`; of
  -180,000,000,000 and 179,999,999,999 is taken.
- **K-Ang3** (N5). `new_by_whole_turns` gives, for 180,000,000,000, 360,000,000,000, `i64::MAX`,
  -180,000,000,001 and `i64::MIN`, the five results of the brief.
- **K-Ang4** (N5, G1). 179,999,999,999 plus 1 is -180,000,000,000; the half turn negated is
  itself; `minus` comes back into range the same way.
- **K-Ang5** (N6, X8). 0, 90,000,000,000, -180,000,000,000 and -90,000,000,000 give `Zero`,
  `One`, `Two`, `Three`; 90,000,000,001 gives `None`.
- **K-Ang6** (N6, L30). From (9, 10): `One` gives (-10, 9), `Two` (-9, -10), `Three` (10, -9),
  `Zero` (9, 10); `One` four times gives the start; (1, 0) by `One` is (0, 1). The same for
  lengths and child steps; for unrounded counts, seen through `round`. At the ends: (`LIMIT`,
  `-LIMIT`) turns without refusal.
- **K-Ang7** (N6). A pure flip: 9 times -1/1 is -9, nothing lost, so (9, 10) gives (-9, 10). 1
  times -1/2 nearest is -1, lost -1/2, the mirror of 1 times 1/2. `Ratio::negate` twice undoes
  itself; 0/1 negated is 0/1.
- **K-Skw1** (N5). 90,000,000,000 and -90,000,000,000 are `skew_range`; 89,999,999,999 and its
  negative are taken; `negate`; order by count.

### 4.7 The child grid (N7)

- **K-Chi1** (N7). The child measures of K-Len1. 500, 250 and 125 child steps to units, nearest
  and up, give the halves, quarters and eighths of the brief; 125 nearest is 0, lost -1/8.
- **K-Chi2** (N7). `ChildSteps::new` at `LIMIT` and `-LIMIT` taken, one past refused as
  `child_step_range`; plus, minus, negate and order among child steps.
- **K-Chi3** (N7, X9). 9,007,199,254,740 units go down to 9,007,199,254,740,000 child steps;
  9,007,199,254,741 and its negative are `child_step_range`.
- **K-Chi4** (N7). As the brief: 1,500 nearest 2, down 1; -500 nearest -1, up 0; 1 nearest 0,
  lost -1/1,000, up 1, lost +999/1,000; 125 nearest 0, lost -1/8; 1,000 is 1, nothing lost.
- **K-Chi5** (N7, X10). Down then up gives the same length, nothing lost, for 1,000 fixed-seed
  lengths that fit, and at 9,007,199,254,740 and its negative.
- **K-Chi6** (N7). One case for each crossing: unit to unit (`Length::scale`), unit to child
  (`Length::scale_to_child_steps`), child to child (`ChildSteps::scale`), child to unit
  (`ChildSteps::scale_to_length`), each with a loss in steps of the grid landed on; a zero
  ratio gives zero; each type's range refusal by an out-of-range result.
- **K-Chi7** (N7, L20). 1,331 child steps times 5/4 to units: 2, lost +269/800. The trap,
  shown: `to_length` nearest is 1, lost -331/1,000, and 1 times 5/4 nearest is 1, lost -1/4.
- **K-Chi9** (N7). An unrounded count made from `LIMIT`, `-LIMIT` and 0 of each grid, rounded
  with origin `ZERO`, gives the count back, nothing lost; negated, its negative.
- **K-Chi10** (N7). "At the limit" plus the count -2 fits (seen through `round`); plus +2 is
  `unrounded_range`. A zero ratio gives zero. A count's range is not checked: `LIMIT` units
  scaled by 2/1 is taken (seen in K-Chi13, "a local distance past the range").
- **K-Chi11** (N7, X12). For a fixed-seed sample of counts and ratios, both ends included, and
  every direction: `new`, the matching `scale`, then `round(ZERO, ...)` equals the matching
  `scale` of K-Chi6, as whole `Result`s. With an origin, the range is checked on the sum
  alone. No `round` ever gives `unrounded_range`.
- **K-Chi13** (N7, decisions 9, 18, 19, 21). Each case of the brief's Chi 13, followed by hand by
  the rule of Chi 12 with the public operations, checked whole against the case writer's own
  working: every refusal by name, and every rounding's result, loss and cause, in order. The
  calls each case makes:
  - *The second opinion's case*, *a third* and its mirror, *origins*, *a half across an
    origin* (both forms), *nothing to do*: `UnroundedChildSteps::new`, `scale` (child to
    child), `plus` (the middle origin, a `ChildSteps`), `scale_to_length` or `scale`, then
    `round` with the top origin and cause `parent_grid`. The level-by-level answers the brief
    gives are worked as controls with `ChildSteps::scale` and `scale_to_length`.
  - *At the limit*: `new(997)`, `scale` by the first ratio, `scale_to_length` by the second;
    `round(Length::ZERO, nearest)` is 1, lost as the brief; `plus(Length::new(-2))` fits and,
    rounded, shows the brief's top; `plus(Length::new(2))` is `unrounded_range`.
  - *The fallback*: as above from 1,997; `scale_to_length` is `unrounded_range`; the value
    before it is rounded with `working_limit` and origin `ChildSteps::ZERO`; `new` of that
    count, `scale_to_length`, `round` with `parent_grid`. Two losses, as the brief.
  - *Two fallbacks*: four levels with q, as the brief; three losses in order.
  - *Down, through a fallback*, and *down and up, with a scale below zero still to come*: the
    middle direction taken as Chi 12 says (asked, or turned when what is still to come is
    below zero); results and losses as the brief.
  - *A failed add*: `plus(Length::new(2))` is `unrounded_range` though a later 0/1 would give
    zero; the fallback rounds first; two losses, the first not zero.
  - *The 1,000 cancels*: `UnroundedChildSteps::new(LIMIT)`, `scale_to_length`, then
    `scale_to_child_steps` fits; nearest as the brief.
  - *A local distance past the range*: `UnroundedLength::new(LIMIT)`, `scale` by 2/1,
    `round(Length::new(-LIMIT))` gives `LIMIT`; `Length::scale` of the same is `length_range`.

### 4.8 The rounding from a double (G1, N3)

- **K-Dbl1** (G1). The cases write a double's bits as hexadecimal constants, never as an `f64`,
  so the test program holds no double either. Each range refusal caused once: 2^53,
  0x4340000000000000, times 1/1 is `length_range` by `length_from_bits` and
  `child_step_range` by `child_steps_from_bits`; 90.0, 0x4056800000000000, times
  `NANODEGREES_PER_DEGREE` is `skew_range` by `skew_from_bits` (90,000,000,000 nanodegrees).
  The planner worked these three by script; the case writer works them again (X7).
- **K-Dbl2** (G1). 0x7FF0000000000000, 0xFFF0000000000000 and 0x7FF8000000000000, each times
  0/1, are `not_finite` in all four functions; all bits clear and minus zero are 0, nothing
  lost; the smallest double, 0x0000000000000001, reads as 2^-1074.
- **K-Dbl3** (N3). The four mark names; and the table of marks, one row each, as K-Dbl4.
- **K-Dbl4** (G1, N3). Every case of the brief's Dbl 4, bits and results as the brief: 1.5,
  0.5, 2.5, -0.5, minus zero, 0.1 in points to units and to child steps, 2^-126, 2^-127 and the
  smallest double in all three directions with their marks, -2^-127, 2^-127 times -1/1,
  2^-127 times 2/1 (a fraction, not a mark), 2^53 and the double nearest 10^308 refused as
  `length_range`, and 180.0 and the double nearest 10^308 in degrees.

### 4.9 Repetition and the long checks (X10, X12)

Each repetition has a single step checked beside it, since a repetition that ends where it began
would pass if nothing were done (brief section 6).

- **K-X10-adds**. 5,080 units added 10,000 times is 50,800,000; the first sum is 5,080.
- **K-X10-moves**. 4,000 fixed-seed moves, each at most 1,000,000,000,000 units, in five orders
  give one total, and undone in reverse end at the start; one move alone is checked.
- **K-X10-turns**. 400 quarter turns from (9, 10) end there; the first three give (-10, 9),
  (-9, -10), (10, -9). 1,000 flips end there; the first gives (-9, 10).
- **K-X10-angles**. 90 degrees added 4,000 times is 0; the first three sums are 90,000,000,000,
  -180,000,000,000, -90,000,000,000.
- **K-Chi5** above holds the 1,000 fixed-seed lengths down and up; K-Chi3 alone proves the step
  down (X9).
- **K-X10-chain**. 300 levels by Chi 12, as the brief: from 7 child steps the result is 7, one
  rounding, nothing lost, no refusal. One pair alone gives 7. The first half of a pair alone
  is 7/3,000 units, nearest 0, lost -7/3,000, and with the origin 5 the place is 5.
- **K-13000** (N7, L35). The brief's 13,000 check, in full: the child of 5,689,600,000 by
  2,641,600,000 child steps, 65 fixed-seed positions, 200 placements, the three kinds; one
  level by Chi 6 then Len 3; two levels by Chi 12; each against the case writer's own whole
  number division, 0 of 13,000 differing; the two controls, each with a count above 0, and the
  two-level control's count logged.

The generator and its seeds are the case writer's, with no outside code (H14). The case writer
keeps the whole test program inside the gate budgets (B3) or says it cannot (item C9).

## 5. The planted faults and the cases that must catch them (X6)

The fault planter plants these after the build (roster step 8) and writes the list in
`docs/proofs/NUMBERS_FAULTS.md`, in the form of `docs/proofs/XTASK_FAULTS.md`. Each line names
the brief's fault and the case group that should catch it. The fault planter adds a row for any
other rule a case cites.

| Rule | Fault (brief section 6) | Caught by |
|---|---|---|
| N1 | drop the range check on add | K-Len3 |
| N2 | form the length times the top in 64 bits | K-Len7 |
| N3 | halves toward zero, or toward plus infinity | K-Rnd-table |
| N3 | lost with the wrong sign | K-Rnd-table, K-Rnd3 |
| N3 | a different cause handed back | K-Gen5 |
| N4 | skip the cancelling | K-Rat2, K-Gen1 |
| N4 | let a zero bottom through | K-Rat2 |
| N4 | refuse a product that would fit | K-Rat3 |
| N5 | take 180,000,000,000 by Ang 2, or 90,000,000,000 as a skew | K-Ang2, K-Skw1 |
| N5 | bring a rounded angle into range before rounding | K-Dec7 |
| N5 | count an angle's loss from the stored count | K-Dec7 |
| N5 | check a skew's range before rounding | K-Dec7 |
| N6 | send (x, y) to (y, -x); do nothing on a turn | K-Ang6 |
| N7 | round to units before scaling | K-Chi7, K-13000 |
| N7 | go down by 1,024 | K-Chi3, K-Chi4 |
| N7 | wrap past the limit going down | K-Chi3 |
| N7 | round inside the scale of Chi 10 | K-Chi13, K-X10-chain |
| N7 | let a step through whose result does not fit | K-Chi10, K-Chi13 |
| N7 | refuse a step that fits: origin times bottom in the add | K-Chi10 ("at the limit", -2) |
| N7 | refuse a step that fits: the 1,000 multiplied before cancelling | K-Chi13 (the 1,000) |
| N7 | leave an unrounded count out of lowest terms | K-Chi13, K-Chi11 |
| N7 | round an unrounded count by doubling its remainder | K-Chi13 ("at the limit") |
| N7 | check a rounded local distance's range before the origin | K-Chi13 (past the range) |
| N8 | strip trailing zeros | K-Dec2, K-Dec3 |
| N8 | carry the smaller count on add | K-Dec3 |
| N8 | round the inputs of a multiply | K-Dec4 |
| N8 | refuse a product whose rounded result fits | K-Dec4 |
| N8 | let a quotient of 19 digits through | K-Dec6 |
| G1 | store a sum of angles out of range | K-Ang4, K-X10-angles |
| H5 | let an out-of-range whole number become a length | K-Len2 |
| H7 | hand back the largest length for a sum out of range | K-Len3 |
| R10 | refuse under the wrong fixed name | K-Gen4 |
| R10 | name 1 by 0 to 19 places `decimal_range` | K-Gen4 |
| C3 | check a ratio sum's limits before cancelling | K-Rat5 (1/2^62 twice) |
| I4 | turn the ratio over in Len 6 | K-Len6 |
| I6 | give 1.20 and 1.2 different ratios | K-Rat7 |
| Rnd 4 | double the remainder in 64 bits | K-Rnd4 |
| X9 | go down and up by 1,024, so Chi 5 still passes | K-Chi3 |
| X10 | bring an angle sum back one step too far | K-X10-angles |
| G1 | the double: halves to even | K-Dbl4 (2.5 gives 3) |
| T4 | take a not-a-number's bits as zero | K-Dbl2 |
| T4 | read an exponent of 0 as an exponent of 1 | K-Dbl2, K-Dbl4 |
| I5 | stop a huge double at the largest length | K-Dbl4 |
| I5 | report nothing lost for the double 0.1 | K-Dbl4 |
| I5 | `just_below` where `almost_step_above` is due | K-Dbl4 |
| I5 | a mark by the bottom before it is reduced | K-Dbl4 (2^-127 times 2/1) |
| I5 | a mark's side from the double's sign | K-Dbl4 (2^-127 times -1/1) |

No case cites T6 or D3 (brief section 6), so neither has a row.

## 6. The agreement check (W2)

Run by the planner on 2026-12-10, by reading the brief statement by statement against the
tasks of section 2 and the cases of section 4. It is the planner's reading, not a tool's.

### 6.1 Every statement of the brief, against the tasks

| Statement | Tasks | Statement | Tasks |
|---|---|---|---|
| Gen 1 | T5, T8, T12, T14 | Dec 1 | T14 |
| Gen 2 | T2 to T19 (each maker); K-Build | Dec 2 | T14 |
| Gen 3 | T8, T6, T11, T18 | Dec 3 | T14 |
| Gen 4 | T2, T15, T19 | Dec 4 | T14, T15 |
| Gen 5 | T3, T9 | Dec 5 | T15 |
| Gen 6 | T1, T19 | Dec 6 | T15 |
| Gen 7 | T2, T4, T6, T11, T12, T18, T20 | Dec 7 | T16 |
| Len 1 | T7, T8 | Ang 1 | T12 |
| Len 2 | T8 | Ang 2 | T12 |
| Len 3 | T8 | Ang 3 | T12 |
| Len 4 | T8 | Ang 4 | T12 |
| Len 5 | T9 | Ang 5 | T12 |
| Len 6 | T9 | Ang 6 | T13, T17 |
| Len 7 | T9 | Ang 7 | T9, T13 |
| Len 8 | T9 | Skw 1 | T12 |
| Rat 1 | T5 | Chi 1 | T7, T10 |
| Rat 2 | T5 | Chi 2 | T10 |
| Rat 3 | T6 | Chi 3 | T10 |
| Rat 4 | T5 | Chi 4 | T10 |
| Rat 5 | T6 | Chi 5 | T10 |
| Rat 6 | T6 | Chi 6 | T11 |
| Rat 7 | T14 | Chi 7 | T11 |
| Rnd 1 | T3 | Chi 8 | T18 (no walk is built) |
| Rnd 2 | T3 | Chi 9 | T17 |
| Rnd 3 | T4, T9 | Chi 10 | T18 |
| Rnd 4 | T4, T16, T17 | Chi 11 | T17, T18 |
| Rnd 5 | T3 | Chi 12 | T18 (the cases follow it by hand) |
| Dbl 1 | T19 | Chi 13 | T18 (its cases) |
| Dbl 2 | T19 | Dbl 3 | T3, T19 |
| Dbl 4 | T19 | | |

Decisions 1 to 21 are served through the statements that carry them: 1 (T14, T15), 2 (T8), 3
(T5), 4 and 5 (T3), 6 (T4, T9), 7 (T9, T13), 8 and 10 (T10), 9 (T18), 11 (section 4.9), 12 and
13 (T12), 14 (T19), 16 (T16), 17 (T7, T10), 18 and 19 (T18), 20 (T3, T19), 21 (T17). Decision
15 is a pointer and asks for no task.

**Statements with no task: none.** Chi 8 and Chi 12 fix a rule that placement work builds at
step 9; at step 1 they are served by T18's exact operations and by the cases that follow the
rule by hand (K-Chi13, K-X10-chain, K-13000), as decision 11 rules.

### 6.2 Every rule the brief cites, against the tasks

| Rule | Tasks or cases | Rule | Tasks or cases |
|---|---|---|---|
| G1 | T5, T12, T19; K-Gen1 | H11 | T20 (C3) |
| G4 | none (Numbers writes no record) | H14 | T1 |
| N1 | T8 | R10 | T2; K-Gen4 |
| N2 | T4, T6, T9, T11, T15, T18 | F1 | T1, T19 |
| N3 | T3, T4, T9 | C3 | T6, T14 |
| N4 | T5, T6 | I4 | T9 |
| N5 | T12, T16 | I6 | T14 |
| N6 | T13 | M4 | T22 |
| N7 | T10, T11, T17, T18 | X1 to X5 | section 4 |
| N8 | T14, T15, T16 | X6 | section 5 |
| H3 | T1, T19; K-Gen6 | X7 | section 4; plan s10 |
| H5 | T8 | X8 | K-Gen5, K-Gen6, K-Dec1, K-Ang5 |
| H7 | T2, T8 | X9 | T10; K-Chi3 |
| H8 | T1 | X10, X12 | section 4.9 |
| H10 | C11 | B3 | section 4.9; C9 |
| standard s4 to s9 | T1 to T21; plan s4 to s6 | W1, W2 | section 1; this section |

**Cited rules with no task at step 1, each by the brief's own word:** G4, A5, A6, A7 (the brief
answers them in its own text); F2, F4, T1, T4, T5, T6, T7, I2, I5, I9, I11, I12, S7, D3, C2,
E1, P3, P5 (the brief cites them to mark the edge of the part, or a later caller's duty; its
section 6 says T5, I2, T7, D3 and T6 are proved by later parts or by no case at step 1). T4,
T5, T7 and I5 are served on Numbers' side by T19 and the roundings; what their callers owe is
for steps 7, 10 and 12. X11 does not apply (brief section 6).

### 6.3 Every task, against its statements

| Task | Statements and rules |
|---|---|
| T1 | H8, H14, H2, H3, H6; standard s2, s7; X3; Gen 6 |
| T2 | Gen 4, Gen 7; H7; R10 |
| T3 | Gen 5; Rnd 1, 2, 5; Dbl 3; N3 |
| T4 | Rnd 3, Rnd 4; N2, N3; Gen 7 |
| T5 | Rat 1, 2, 4; Gen 1, Gen 2; N4 |
| T6 | Rat 3, 5, 6; C3; N2, N4 |
| T7 | Len 1, Chi 1 |
| T8 | Len 1 to 4; Gen 1 to 3; N1; H5, H7 |
| T9 | Len 5 to 8; Rnd 3; Ang 7; N2 to N4; I4 |
| T10 | Chi 1 to 5; N7; X9 |
| T11 | Chi 6, Chi 7; N7 |
| T12 | Ang 1 to 5; Skw 1; N5; G1 |
| T13 | Ang 6, Ang 7; N6 |
| T14 | Dec 1 to 4; Rat 7; N8; I6; C3 |
| T15 | Dec 4 to 6; Gen 4; N3, N8 |
| T16 | Dec 7; Rnd 4; N5 |
| T17 | Chi 9, Chi 11; Ang 6; Rnd 4; N7 |
| T18 | Chi 8 to 13; Gen 7; N2, N7 |
| T19 | Dbl 1 to 4; Gen 6; G1; F1, H3 |
| T20 | H11; Gen 7; standard s8 |
| T21 | H9; standard s5, s7 |
| T22 | B2, B8; M1, M2, M4 |

**Tasks with no statement or rule: none.**

### 6.4 Contradictions found

Listed in full in section 3; none is settled by choosing a side in secret. In short:

- with the brief: C1 (the build-failure case in the one test program), C2 (Rnd 1 holds only
  for a bare statement), C3 (the used-by tool is not built), C4 (the function map holds no
  signatures), C15 (the card's four cases are not owed as such);
- with the standard: C5 (two parameters of one plain type), C6 (a near-duplicate), C7 (bodies
  of never-refused operations under the lints), C10 (the used-by form);
- with the guide: C8 (who writes the builder's tests), C9 (the budgets, unmeasured), C11 (new
  terms, H10), C12 (two guide rows), C13 (a refusal's wording), C14 (B7 read strictly).

Nothing in the plan contradicts a ruled rule of the guide (G1, N1 to N8, H11, B3, B7) in what
it fixes, as far as the planner can see; C14 is the nearest.
