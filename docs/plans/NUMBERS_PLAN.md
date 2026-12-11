# Numbers: the plan for step 1

**Written 2026-12-10 by the planner, from `docs/briefs/NUMBERS_BRIEF.md` as ruled that day ("Yes
to all eighteen Numbers decisions").** It fixes the public interface of the Numbers crate. The
builder, the twin builder (W1) and the case writer each compile against what is fixed here and
nothing else. The task list is `docs/plans/NUMBERS_TASKS.md`; it also holds the cases owed and
the agreement check of W2. Nothing here is ruled: the plan proposes, and the gate and the owner
decide. Where this plan and the brief differ, the brief governs, and the difference is a fault
in this plan, to be reported to the lead.

**Amended 2026-12-10** for the owner's ruling C16 ("Yes, a refusal": a branch no input can
reach returns the refusal `working_fault`) and for two holes the fault planter found. Every
other name and signature is unchanged. Each change is listed in the last section, "Amended
2026-12-10", and marked "(amended)" where it stands.

Statements are cited by the brief's names (Gen 1, Len 5, Chi 12 ...), rules by the guide's (N3,
H11 ...). "Standard" is `docs/CODE_STANDARD.md`, and "decision n" is the brief's section 1.

## 1. The crate

- **Name:** `verity-numbers`, the name `xtask/src/parts.rs` gives the part. The library is
  `verity_numbers`.
- **Folder:** `crates/numbers/` (section 9, choice 5).
- **Workspace:** the folder is added to `members` in the top `Cargo.toml`. That one line is the
  builder's only edit outside the crate.
- **Manifest:** the box below, and nothing else. No `[dependencies]` table and no
  `[dev-dependencies]` table. The edition is the workspace's (2024).
- **Uses:** no other part and no outside code, in its build and in its tests (H8, H14; brief
  section 2). The gate already refuses a test use for Numbers (`ALONE_IN_TESTS`).
- **Tests:** one test program, `crates/numbers/tests/cases.rs`, with its case files under
  `crates/numbers/tests/cases/` (X3; section 8).

```toml
[package]
name = "verity-numbers"
edition.workspace = true
version.workspace = true
publish.workspace = true

[lints]
workspace = true
```

### 1.1 Files

One subject per file, at most 400 lines, one level of module below the crate (standard section
7). Each public module is a `pub mod` line in `lib.rs`, and its path is part of the interface:
a caller imports `verity_numbers::length::Length`, never a re-export (standard section 7; the
lint `unreachable_pub` also requires it).

| File | Holds | Serves |
|---|---|---|
| `src/lib.rs` | the crate comment, the attributes of section 6, twelve `pub mod` lines | Gen 6 |
| `src/refusal.rs` | `Refusal`, its fixed names, `Display`, `Error` | Gen 4, Gen 7 |
| `src/rounding.rs` | the seven types of named rounding (section 3.2) | Rnd 1-5 |
| `src/ratio.rs` | `Ratio` | Rat 1-6 |
| `src/measure.rs` | the seven measures, as `Ratio` constants | Len 1, Chi 1 |
| `src/length.rs` | `Length` | Len 1-8, Chi 3, 6 |
| `src/child_steps.rs` | `ChildSteps` | Chi 1, 2, 4-6 |
| `src/unrounded.rs` | `UnroundedLength`, `UnroundedChildSteps` | Chi 8-11 |
| `src/decimal.rs` | `Decimal` | Dec 1-7, Rat 7 |
| `src/angle.rs` | `Angle` | Ang 1-5 |
| `src/skew.rs` | `Skew` | Skw 1 |
| `src/quarter_turn.rs` | `QuarterTurns` and the exact turns | Ang 6, 7 |
| `src/double.rs` | the rounding from a double's bits | Dbl 1-4 |

A builder may add **private** modules (`mod name;`, not `pub mod`) for working that several
files share: cancelling common factors, the one exact division with a direction, reading a
double's bits. The 400-line limit is the likely reason; `decimal.rs` and `unrounded.rs` are the
files most likely to need one. A private module's name and contents are the builder's and may
differ between the two builds.

## 2. The public interface

Written as the signatures a builder copies. Bodies, private fields and item comments are left
out; section 3 says what each item promises. Every item listed is public and nothing else is.
Every signature here was compiled as a stub crate under the workspace's lint list, and called
from a separate test program, on 2026-12-10 (section 10).

```rust
// verity_numbers::refusal
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    NotFinite,       // not_finite
    ZeroBottom,      // zero_bottom
    DivideByZero,    // divide_by_zero
    RatioRange,      // ratio_range
    DecimalRange,    // decimal_range
    LengthRange,     // length_range
    ChildStepRange,  // child_step_range
    UnroundedRange,  // unrounded_range
    AngleRange,      // angle_range
    SkewRange,       // skew_range
    WorkingFault,    // working_fault (amended: C16, section 3.12)
}
impl Refusal {
    pub fn name(self) -> &'static str;
}
impl std::fmt::Display for Refusal { /* section 3.1 */ }
impl std::error::Error for Refusal {}

// verity_numbers::rounding
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction { Nearest, Down, Up }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause { Typed, Scale, ParentGrid, WorkingLimit }
impl Cause {
    pub fn name(self) -> &'static str;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rounding {
    pub direction: Direction,
    pub cause: Cause,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark { JustBelow, JustAbove, AlmostStepBelow, AlmostStepAbove }
impl Mark {
    pub fn name(self) -> &'static str;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactLoss { /* private: top, bottom */ }
impl ExactLoss {
    pub fn top(self) -> i128;
    pub fn bottom(self) -> i128;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loss {
    Exact(ExactLoss),
    Mark(Mark),
}

#[must_use]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rounded<T> { /* private: result, lost, cause */ }
impl<T: Copy> Rounded<T> {
    pub fn result(self) -> T;
    pub fn lost(self) -> Loss;
    pub fn cause(self) -> Cause;
}

// verity_numbers::ratio
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ratio { /* private: top, bottom */ }
impl Ratio {
    pub fn new(top: i64, bottom: i64) -> Result<Ratio, Refusal>;
    pub fn top(self) -> i64;
    pub fn bottom(self) -> i64;
    pub fn multiply(self, other: Ratio) -> Result<Ratio, Refusal>;
    pub fn turn_over(self) -> Result<Ratio, Refusal>;
    #[must_use]
    pub fn negate(self) -> Ratio;
    pub fn plus(self, other: Ratio) -> Result<Ratio, Refusal>;
    pub fn minus(self, other: Ratio) -> Result<Ratio, Refusal>;
}
impl PartialOrd for Ratio { /* by Ord */ }
impl Ord for Ratio { /* exact, by cross products (Rat 6) */ }

// verity_numbers::measure
pub const UNITS_PER_POINT: Ratio;             // 50_800 / 1
pub const UNITS_PER_INCH: Ratio;              // 3_657_600 / 1
pub const UNITS_PER_MILLIMETRE: Ratio;        // 144_000 / 1
pub const CHILD_STEPS_PER_POINT: Ratio;       // 50_800_000 / 1
pub const CHILD_STEPS_PER_INCH: Ratio;        // 3_657_600_000 / 1
pub const CHILD_STEPS_PER_MILLIMETRE: Ratio;  // 144_000_000 / 1
pub const NANODEGREES_PER_DEGREE: Ratio;      // 1_000_000_000 / 1

// verity_numbers::length
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Length { /* private: the count of units */ }
impl Length {
    pub const ZERO: Length;
    pub fn new(count: i64) -> Result<Length, Refusal>;
    pub fn count(self) -> i64;
    pub fn plus(self, other: Length) -> Result<Length, Refusal>;
    pub fn minus(self, other: Length) -> Result<Length, Refusal>;
    #[must_use]
    pub fn negate(self) -> Length;
    pub fn scale(self, ratio: Ratio, rounding: Rounding) -> Result<Rounded<Length>, Refusal>;
    pub fn scale_to_child_steps(self, ratio: Ratio, rounding: Rounding)
        -> Result<Rounded<ChildSteps>, Refusal>;
    pub fn to_child_steps(self) -> Result<ChildSteps, Refusal>;
}

// verity_numbers::child_steps
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ChildSteps { /* private: the count of child steps */ }
impl ChildSteps {
    pub const ZERO: ChildSteps;
    pub fn new(count: i64) -> Result<ChildSteps, Refusal>;
    pub fn count(self) -> i64;
    pub fn plus(self, other: ChildSteps) -> Result<ChildSteps, Refusal>;
    pub fn minus(self, other: ChildSteps) -> Result<ChildSteps, Refusal>;
    #[must_use]
    pub fn negate(self) -> ChildSteps;
    pub fn scale(self, ratio: Ratio, rounding: Rounding)
        -> Result<Rounded<ChildSteps>, Refusal>;
    pub fn scale_to_length(self, ratio: Ratio, rounding: Rounding)
        -> Result<Rounded<Length>, Refusal>;
    pub fn to_length(self, rounding: Rounding)              // amended: C16
        -> Result<Rounded<Length>, Refusal>;
}

// verity_numbers::unrounded
#[derive(Debug, Clone, Copy)]
pub struct UnroundedLength { /* private: top, bottom */ }
impl UnroundedLength {
    pub fn new(length: Length) -> UnroundedLength;
    #[must_use]
    pub fn negate(self) -> UnroundedLength;
    pub fn plus(self, count: Length) -> Result<UnroundedLength, Refusal>;
    pub fn scale(self, ratio: Ratio) -> Result<UnroundedLength, Refusal>;
    pub fn scale_to_child_steps(self, ratio: Ratio) -> Result<UnroundedChildSteps, Refusal>;
    pub fn round(self, origin: Length, rounding: Rounding) -> Result<Rounded<Length>, Refusal>;
}

#[derive(Debug, Clone, Copy)]
pub struct UnroundedChildSteps { /* private: top, bottom */ }
impl UnroundedChildSteps {
    pub fn new(steps: ChildSteps) -> UnroundedChildSteps;
    #[must_use]
    pub fn negate(self) -> UnroundedChildSteps;
    pub fn plus(self, count: ChildSteps) -> Result<UnroundedChildSteps, Refusal>;
    pub fn scale(self, ratio: Ratio) -> Result<UnroundedChildSteps, Refusal>;
    pub fn scale_to_length(self, ratio: Ratio) -> Result<UnroundedLength, Refusal>;
    pub fn round(self, origin: ChildSteps, rounding: Rounding)
        -> Result<Rounded<ChildSteps>, Refusal>;
}

// verity_numbers::decimal
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decimal { /* private: digits, places */ }
impl Decimal {
    pub fn new(digits: i64, places: u8) -> Result<Decimal, Refusal>;
    pub fn digits(self) -> i64;
    pub fn places(self) -> u8;
    pub fn compare_amount(self, other: Decimal) -> std::cmp::Ordering;
    pub fn plus(self, other: Decimal) -> Result<Decimal, Refusal>;
    pub fn minus(self, other: Decimal) -> Result<Decimal, Refusal>;
    #[must_use]
    pub fn negate(self) -> Decimal;
    pub fn multiply(self, other: Decimal) -> Result<Decimal, Refusal>;
    pub fn multiply_to_places(self, other: Decimal, places: u8, rounding: Rounding)
        -> Result<Rounded<Decimal>, Refusal>;
    pub fn to_places(self, places: u8, rounding: Rounding)
        -> Result<Rounded<Decimal>, Refusal>;
    pub fn divide(self, divisor: Decimal, places: u8, rounding: Rounding)
        -> Result<Rounded<Decimal>, Refusal>;
    pub fn to_ratio(self) -> Result<Ratio, Refusal>;          // amended: C16
    pub fn to_length(self, measure: Ratio, rounding: Rounding)
        -> Result<Rounded<Length>, Refusal>;
    pub fn to_child_steps(self, measure: Ratio, rounding: Rounding)
        -> Result<Rounded<ChildSteps>, Refusal>;
    pub fn to_angle(self, measure: Ratio, rounding: Rounding) // amended: C16
        -> Result<Rounded<Angle>, Refusal>;
    pub fn to_skew(self, measure: Ratio, rounding: Rounding)
        -> Result<Rounded<Skew>, Refusal>;
}
impl PartialOrd for Decimal { /* by Ord */ }
impl Ord for Decimal { /* by amount, then places, fewer first (Dec 2) */ }

// verity_numbers::angle
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Angle { /* private: the count of nanodegrees */ }
impl Angle {
    pub fn new(count: i64) -> Result<Angle, Refusal>;
    pub fn new_by_whole_turns(count: i64) -> Angle;
    pub fn count(self) -> i64;
    #[must_use]
    pub fn plus(self, other: Angle) -> Angle;
    #[must_use]
    pub fn minus(self, other: Angle) -> Angle;
    #[must_use]
    pub fn negate(self) -> Angle;
    pub fn quarter_turns(self) -> Option<QuarterTurns>;
}

// verity_numbers::skew
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Skew { /* private: the count of nanodegrees */ }
impl Skew {
    pub fn new(count: i64) -> Result<Skew, Refusal>;
    pub fn count(self) -> i64;
    #[must_use]
    pub fn negate(self) -> Skew;
}

// verity_numbers::quarter_turn
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuarterTurns { Zero, One, Two, Three }
impl QuarterTurns {
    pub fn turn_lengths(self, first: Length, second: Length) -> (Length, Length);
    pub fn turn_child_steps(self, first: ChildSteps, second: ChildSteps)
        -> (ChildSteps, ChildSteps);
    pub fn turn_unrounded_lengths(self, first: UnroundedLength, second: UnroundedLength)
        -> (UnroundedLength, UnroundedLength);
    pub fn turn_unrounded_child_steps(self, first: UnroundedChildSteps,
        second: UnroundedChildSteps) -> (UnroundedChildSteps, UnroundedChildSteps);
}

// verity_numbers::double
pub fn length_from_bits(bits: u64, measure: Ratio, rounding: Rounding)
    -> Result<Rounded<Length>, Refusal>;
pub fn child_steps_from_bits(bits: u64, measure: Ratio, rounding: Rounding)
    -> Result<Rounded<ChildSteps>, Refusal>;
pub fn angle_from_bits(bits: u64, measure: Ratio, rounding: Rounding)
    -> Result<Rounded<Angle>, Refusal>;
pub fn skew_from_bits(bits: u64, measure: Ratio, rounding: Rounding)
    -> Result<Rounded<Skew>, Refusal>;
```

**Counts.** 12 public modules. 17 public types: 10 structs and 7 enums, `Rounded` the one
generic. 9 public constants: the seven measures, `Length::ZERO` and `ChildSteps::ZERO`. 78 public
functions and methods, of which 18 are named roundings, each taking a `Rounding`. Four
hand-written trait impls: `Display` and `Error` for `Refusal`, and the `PartialOrd` and `Ord`
pair for `Ratio` and for `Decimal`. (Amended.) Of the 78, 43 return a `Result`, three more than
before the amendment: `ChildSteps::to_length`, `Decimal::to_ratio` and `Decimal::to_angle`. No
name, parameter or count of items changed. The amended signatures were compiled on 2026-12-10 as
section 10 says.

**Attributes on their own line.** Every `#[must_use]` and `#[derive]` stands on its own line
above its item, as `rustfmt` leaves it. The map tool misses a declaration that follows an
attribute on the same line (`xtask/tests/cases/item_cases.rs`, "known limit").

## 3. What each item promises

Every operation is a pure function of its inputs: no state, no cache, no global (brief section
4). "Never refused" means the signature has no `Result`. "Refused for no input" (amended) means
the signature has a `Result` whose one refusal is `working_fault`, which no input causes
(section 3.12). A refusal is always `Err(Refusal::...)`; nothing panics, wraps, stops at a
limit, or hands back a nearby or made-up value (Gen 3).

### 3.1 `Refusal` (Gen 4, Gen 7; R10, H7; standard section 6)

The one error type of the crate. No variant carries data: a refusal says what its name says and
no more (Gen 7). The variants are declared in the order of the brief's first table, and that
order is the precedence of Gen 4: where two causes hold, the earlier variant is returned. The
enum is not `#[non_exhaustive]`, so a new variant forces every `match` on it to be visited (the
lint `wildcard_enum_match_arm`).

(Amended.) `WorkingFault` is declared last, after the ten of the brief's table. It is not a
cause of the table: it says that the part's own working met a branch that no input can reach,
and nothing about the input (ruling C16; section 3.12). It stands below every cause of the
table: an operation returns `working_fault` only where it has met none of them, and never in
place of one. No input reaches it, so no case can show that order; it is fixed so the two builds
order their checks alike, and a check the brief puts "before anything else" (`zero_bottom`,
`divide_by_zero`, `not_finite`) stays first.

`name()` returns the fixed name: `not_finite`, `zero_bottom`, `divide_by_zero`, `ratio_range`,
`decimal_range`, `length_range`, `child_step_range`, `unrounded_range`, `angle_range`,
`skew_range`, and (amended) `working_fault`. The eleven strings are published (standard section
9). Every refusal case checks the name.

`Display` writes one plain sentence, kept on one line of source (standard section 6). The
wording is proposed here so the two builds agree; the owner may rewrite it, and no case checks
its words (amended: a case checks the form of the `working_fault` sentence, below).

- `NotFinite`: "the number is not finite: it is not-a-number or an infinity"
- `ZeroBottom`: "a ratio cannot have a bottom of zero"
- `DivideByZero`: "cannot divide by zero"
- `RatioRange`: "the ratio is outside the limits a ratio may hold"
- `DecimalRange`: "the decimal needs more than 18 digits, or places outside 0 to 18"
- `LengthRange`: "the length is out of range"
- `ChildStepRange`: "the count of child steps is out of range"
- `UnroundedRange`: "the exact working value is too large to carry"
- `AngleRange`: "the angle is not from -180 degrees up to but not including +180"
- `SkewRange`: "the skew is not strictly between -90 and +90 degrees"
- `WorkingFault` (amended): "a fault in Numbers itself: a step that no input can reach was
  reached" (one line of source; it is wrapped here only for this page)

The owner rewrites the wording of `working_fault`, as of every other refusal (ruling C16; task
list C13). A case checks only that it is one non-empty line, different from the other ten
(task list, K-Fault).

### 3.2 Named rounding (N3; Rnd 1 to Rnd 5; decisions 4, 5, 6, 20)

- **`Direction`:** `Nearest`, where an exact half goes away from zero; `Down`, toward minus
  infinity; `Up`, toward plus infinity; and no others (decision 6, Rnd 1).
- **`Cause`:** the four ruled causes (decision 5, Rnd 5). `name()` gives `typed`, `scale`,
  `parent_grid` and `working_limit`, published. Numbers never checks that a cause suits the
  operation (Rnd 5). A later part adds a variant by changing Numbers, which the map points out
  (M4).
- **`Rounding`:** the direction and the cause together. Every operation that can lose value
  takes one, so the caller names both every time (Gen 5). Its fields are public because every
  pairing is valid (standard section 4), and it is written as a struct literal at the call. It
  has no `Default` and no shorter maker.
- **`Rounded<T>`:** what a named rounding hands back (Rnd 2). `result()` is the whole number of
  steps; `lost()` is what was lost; `cause()` is the cause it was given, unchanged. The
  direction is not handed back (Rnd 2). It is `#[must_use]`, so dropping the whole of it fails
  the build under the workspace's `unused` lints (Rnd 1; standard section 6); section 6 says
  what `let _ =` does. Only Numbers makes one.
- **`Loss`:** `Exact(ExactLoss)` whenever the loss's bottom, in lowest terms, is at most
  2^127 - 1, and otherwise `Mark(Mark)`, which only a double can give (Dbl 3). Every rounding
  outside `double` hands back `Exact`.
- **`ExactLoss`:** the result minus the exact value, as a fraction of one step of the grid
  landed on (decision 4). `top()` is signed and `bottom()` above zero, in lowest terms, both
  held in 128 bits (Rnd 2). Nothing lost is exactly 0/1 (Rnd 3). Nearest keeps it from -1/2 to
  +1/2; down above -1 and at most 0; up at least 0 and below 1 (Rnd 3). For an angle it is
  counted from the rounded count before that comes into range (decision 16). It has no public
  maker; a case reads its two numbers.
- **`Mark`:** the four names of decision 20 and Dbl 3. `name()` gives `just_below`,
  `just_above`, `almost_step_below` and `almost_step_above`, published.

### 3.3 `Ratio` (N4; Rat 1 to Rat 7; decision 3)

The top is from -(2^63 - 1) to 2^63 - 1 and the bottom from 1 to 2^63 - 1, in lowest terms, with
the sign on the top and zero as 0/1 (Rat 1, Gen 1).

- `new(top, bottom)`: takes any two `i64`. A negative bottom gives its sign to the top; common
  factors are cancelled; then the limits are checked (Rat 2). Refuses `zero_bottom` for a
  bottom of 0, before anything else, and `ratio_range` when the reduced ratio is outside the
  limits.
- `top()`, `bottom()`: the two numbers as held. Never refused.
- `multiply(other)`: factors cancelled across first, the product formed in 128 bits (Rat 3).
  Refuses `ratio_range` only when the result in lowest terms does not fit.
- `turn_over()`: swaps top and bottom and keeps the sign on the top (Rat 4). Refuses
  `divide_by_zero` for 0/1, its one refusal.
- `negate()`: changes the sign; 0/1 stays 0/1; twice gives the same ratio (Rat 4, Ang 7). Never
  refused.
- `plus(other)`, `minus(other)`: exact, worked in 128 bits, then cancelled; the limits are
  checked after cancelling (Rat 5; C3). Refuse `ratio_range`.
- `Ord`: exact, by cross products in 128 bits (Rat 6).

There is no rounded ratio and no ratio from a double (brief section 7). A decimal becomes a
ratio by `Decimal::to_ratio` (Rat 7).

### 3.4 The measures (Len 1, Chi 1)

Seven `Ratio` constants, each the steps in one of what was typed, each with a bottom of 1:
`UNITS_PER_POINT` 50,800; `UNITS_PER_INCH` 3,657,600; `UNITS_PER_MILLIMETRE` 144,000;
`CHILD_STEPS_PER_POINT` 50,800,000; `CHILD_STEPS_PER_INCH` 3,657,600,000;
`CHILD_STEPS_PER_MILLIMETRE` 144,000,000; `NANODEGREES_PER_DEGREE` 1,000,000,000. The 1,000 child
steps to the unit (decision 17) is a private constant of the crate: a case that used it would
agree with a build that had it wrong.

### 3.5 `Length` and `ChildSteps` (N1, N2, N7; Len 1 to Len 8, Chi 1 to Chi 7)

Both hold a whole count from -9,007,199,254,740,991 to 9,007,199,254,740,991 (decision 2, Chi
2). They have the same methods, each among its own kind only (decision 10). Nothing adds a
`ChildSteps` to a `Length` or compares the two: the compiler refuses it (section 8).

- `ZERO`: the count 0, for an origin where there is none (Chi 11).
- `new(count)`: made from an `i64` (Len 2, Chi 2). Refuses `length_range` or
  `child_step_range`.
- `count()`: reads the count back exactly (Len 2; H5).
- `plus(other)`, `minus(other)`: exact (Len 3, Chi 2). Refuse the type's range name.
- `negate()`: exact (Len 4, Chi 2). Never refused.
- `Eq`, `Ord`: by count (Len 4, Chi 2).
- `scale(ratio, rounding)`: the count times the top, in 128 bits, divided by the bottom and
  rounded once; the range is checked on the rounded result; a bottom of 1, or 0/1, loses
  nothing (Len 5, Chi 6). Refuses the type's range name.
- `Length::scale_to_child_steps(ratio, rounding)`: as `scale`, and times 1,000 in the same
  working value, rounded once, the loss in child steps (Chi 6). Refuses `child_step_range`.
- `ChildSteps::scale_to_length(ratio, rounding)`: as `scale`, and divided by 1,000 in the same
  working value, rounded once, the loss in units (Chi 6, Chi 7). Refuses `length_range`.
- `Length::to_child_steps()`: times 1,000, exact (Chi 3). Refuses `child_step_range`.
- `ChildSteps::to_length(rounding)`: divided by 1,000, a named rounding, the loss in units (Chi
  4). Refused for no input (amended): a count over 1,000 is always inside a length's limits, so
  its one refusal is `working_fault` (section 3.12). It returns, for every input, exactly what
  `scale_to_length` by 1/1 returns (task list C6).

To divide a count by a ratio, the caller turns the ratio over first and then scales (Len 5, Chi
6, Chi 10), so dividing by 0/1 is `divide_by_zero`, from `turn_over`. Numbers has no operation
that adds an origin before rounding (Len 8).

### 3.6 `UnroundedLength` and `UnroundedChildSteps` (N7; Chi 8 to Chi 12; decisions 18, 21)

A point's exact place on one grid: a fraction in lowest terms, top and bottom each at most
2^127 - 1 in size, zero as 0/1, one type for each grid (Chi 9). It is a working value only. It
has no `PartialEq`, no `Ord` and no way to read its numbers back (Chi 9: nothing compares two or
reads one back); a case sees its value only as a rounded result minus the loss. It is made only
from a count (section 9, choice 8).

- `new(count)`: exactly the count, over 1 (Chi 9). Never refused.
- `negate()`: exact (Chi 9; Ang 6). Never refused.
- `plus(count)`: adds a count of its own grid exactly, by the *add* method of section 7 (Chi
  10). Refuses `unrounded_range`, and only when the reduced result does not fit.
- `scale(ratio)`, `scale_to_child_steps(ratio)`, `scale_to_length(ratio)`: times the ratio, and
  times or divided by 1,000 as the grids require, exactly, by the *scale* method of section 7
  (Chi 10). 0/1 gives zero. Refuse `unrounded_range`, and only when the reduced result does not
  fit.
- `round(origin, rounding)`: rounds onto its own grid, adds the origin to the rounded whole
  number, and checks the range on that sum alone; the loss is the rounding's own and always
  `Exact` (Chi 11, decision 21). Refuses the grid's range name, never `unrounded_range`.

Neither `plus` nor a `scale` checks a count's range (Chi 10). For every count and ratio,
`new(c)`, then the matching `scale`, then `round(ZERO, rounding)` gives exactly what the matching
`scale` of section 3.5 gives: result, loss or refusal (Chi 11). Numbers has no walk (Chi 8); the
caller follows Chi 12.

### 3.7 `Decimal` (N8; Dec 1 to Dec 7, Rat 7; decision 1)

Digits from -999,999,999,999,999,999 to 999,999,999,999,999,999, and places from 0 to 18 (Dec
1). A count of places is a `u8` everywhere, so a count below 0 cannot be written, and one above
18 is `decimal_range` wherever it is asked for. Lost, in every rounding here, is in steps of the
last place kept or asked for.

- `new(digits, places)`: (Dec 1). Refuses `decimal_range`.
- `digits()`, `places()`: as held; 1.20 keeps its 2 places (Dec 2).
- `Eq`: the same digits and the same places (Dec 2).
- `compare_amount(other)`: exact, by what each is worth; 1.20 and 1.2 are `Equal` (Dec 2).
- `Ord`: by amount, then by places, fewer first: 1.2, then 1.20, then 1.3 (Dec 2).
- `plus(other)`, `minus(other)`: exact, carrying the larger count of places (Dec 3). Refuse
  `decimal_range`.
- `negate()`: exact, places kept (Dec 3). Never refused.
- `multiply(other)`: exact, carrying the sum of the counts (Dec 4). Refuses `decimal_range` for
  more than 18 places or 18 digits, even for zero.
- `multiply_to_places(other, places, rounding)`: the exact product, formed whole, rounded once to
  `places`; it never rounds the inputs first and never calls `multiply` (Dec 4). Refuses
  `decimal_range` for `places` above 18 or a rounded result above 18 digits.
- `to_places(places, rounding)`: to more places is exact; to the same is the same value; to
  fewer is a named rounding; lost is 0/1 where nothing is lost (Dec 5). Refuses `decimal_range`
  for `places` above 18, or for more places that pass 18 digits; to fewer is never refused.
- `divide(divisor, places, rounding)`: the quotient rounded once to `places`; a zero dividend
  gives zero, nothing lost (Dec 6). Refuses `divide_by_zero` for a zero divisor (0, 0.0, 0.00
  ...) before anything else, then `decimal_range`.
- `to_ratio()`: exact (Rat 7). Refused for no input (amended): the digits and ten to the places
  are each at most 10^18 in size, inside a ratio's limits, so its one refusal is
  `working_fault`. The `zero_bottom` or `ratio_range` of `Ratio::new`, if a build makes the ratio
  that way, never passes through: it becomes `working_fault` (section 3.12).
- `to_length`, `to_child_steps`, `to_skew`, each `(measure, rounding)`: the decimal times the
  measure, rounded once to whole steps; a skew is checked after it is rounded (Dec 7). Refuse
  the type's range name.
- `to_angle(measure, rounding)`: the same, and the rounded count is brought into range by whole
  turns after its loss is counted (Dec 7, decision 16). Refused for no input (amended): its one
  refusal is `working_fault`, never `angle_range` (section 3.12).

### 3.8 `Angle` and `Skew` (N5, N6; Ang 1 to Ang 5, Skw 1; decisions 12, 13, 16)

An angle is from -180,000,000,000 to 179,999,999,999 nanodegrees, a skew from -89,999,999,999 to
89,999,999,999. They are different types and nothing mixes them (Skw 1).

- `Angle::new(count)`: (Ang 2). Refuses `angle_range`, the name's only use.
- `Angle::new_by_whole_turns(count)`: any `i64` brought into range by whole turns, exactly (Ang
  3). Never refused.
- `Angle::plus`, `minus`, `negate`: exact, brought into range the same way (Ang 4). Never
  refused.
- `Angle::quarter_turns()`: `Some(Zero)` for 0, `Some(One)` for 90,000,000,000, `Some(Two)` for
  -180,000,000,000, `Some(Three)` for -90,000,000,000, and `None` for every other angle (Ang 5).
- `Skew::new(count)`: (Skw 1). Refuses `skew_range`.
- `count()`, `negate()`, `Eq`, `Ord` on both: by count (Ang 1, Skw 1). Never refused.

### 3.9 `QuarterTurns` (N6; Ang 6, Ang 7; decision 7)

`Zero`, `One`, `Two` and `Three` are the only counts a turn takes (Ang 6). Each `turn_...` method
takes the first and second coordinates of one kind and hands them back turned. One turn sends
(x, y) to (-y, x); two to (-x, -y); three to (y, -x); zero to (x, y). Exact and never refused,
for all four kinds. There is no flip operation (Ang 7): a flip is `Ratio::negate` on that axis's
scale.

### 3.10 `double` (G1; Dbl 1 to Dbl 4; decisions 14, 20)

Each function takes the double's 64 bits as a `u64` laid out as IEEE 754 lays out a 64-bit
double (the caller gets them by the language's own reading of a double's bits), a measure (the
steps in one of what the double counts), and a `Rounding`. The bits are read by whole-number
work alone (Dbl 2). The result follows the range rule of Dec 7: a length, child-step count or
skew out of range is refused under its own name, and an angle is brought into range after its
loss is counted. `lost()` is `Exact` whenever its bottom in lowest terms is at most 2^127 - 1,
and otherwise a `Mark`, chosen by the sign of the product and never of the double (Dbl 3, Dbl
4).

- `length_from_bits`: refuses `not_finite` for an exponent of 2,047, whatever else is true,
  first; then `length_range`.
- `child_steps_from_bits`: `not_finite`, then `child_step_range`.
- `angle_from_bits`: `not_finite` only. (Amended.) Any other failure in it is `working_fault`,
  never `angle_range`, which keeps its one use in `Angle::new` (the brief's table: Ang 2 only).
- `skew_from_bits`: `not_finite`, then `skew_range`.
- (Amended.) In all four, `not_finite` is returned for an exponent of 2,047 and for nothing
  else. A range name is returned only when the rounded result is outside its type, which
  includes a power of two that would carry the top past 2^127 - 1 (the value is then more than
  2^64 steps from zero). A power of two that would carry the bottom past 2^127 - 1 is no
  failure: it gives a mark (Dbl 3). Every other step is one of section 3.12's.

### 3.11 Used-by lists at step 1 (H11)

No other part exists, so no public item has a user outside the crate: for later parts every
list says "none yet". Inside the crate, the list names the part's own items that call or name
it (brief section 6), and that depends on how each build is written. So the plan fixes only the
form, and each builder writes its own truth:

```rust
/// Used by: `Length::scale`, `Decimal::to_length`.
/// Used by: none yet.
```

The test cases are not listed, as the brief counts "the items of the part" (section 6); section
9, choice 12, puts the difference from the gate program's comments to the lead. At the least,
each type is named by these items of the plan:

- `Refusal`: every operation that returns a `Result`.
- `Direction`, `Cause`: `Rounding`; `Cause` also by `Rounded::cause`.
- `Rounding`: the 18 named roundings.
- `Rounded`, `Loss`: the 18 named roundings. `ExactLoss` and `Mark`: `Loss`.
- `Ratio`: the measures, every `scale`, `Decimal::to_ratio` and the four `Decimal::to_...`, and
  the four functions of `double`.
- `Length`, `ChildSteps`: each other's grid changes, the unrounded counts, `QuarterTurns`,
  `Decimal`, `double`.
- `UnroundedLength`, `UnroundedChildSteps`: each other's `scale_to_...`, `QuarterTurns`.
- `Angle`, `Skew`: `Decimal::to_angle`, `Decimal::to_skew`, `double`.
- `QuarterTurns`: `Angle::quarter_turns`.
- `Refusal::WorkingFault` (amended): each operation that can return it (section 3.12).

### 3.12 `working_fault`: the branches no input reaches (amended; ruling C16; Gen 3, Gen 4, R10)

**The rule, as the owner ruled it on 2026-12-10.** A branch that no input can reach returns
`Err(Refusal::WorkingFault)`: never a made-up value, and never another cause's name. So a real
cause's name is returned only when that cause holds. "No input can reach" is shown by the bound
or the method of section 7 for that step, written beside it (Gen 7). The rule binds private
working too:

- A private step that can fail only where no input reaches keeps that failure apart from any
  failure that is real. No one `Option` or error carries both, so the operation can tell them
  apart and turn the first into `working_fault` and the second into its real name.
- An operation with no `Result` has no such branch at all (section 6). If a builder cannot write
  one without such a branch, it stops and reports to the lead; the signature is fixed.
- A refusal handed up from another operation of the part is passed on unchanged only where the
  outer operation's own cause is the same; otherwise it is a branch no input reaches and becomes
  `working_fault` (as in `Decimal::to_ratio`, below).

**Where it may stand, by item.** The plan fixes methods, not bodies, so whether a given step is
written as a branch at all is each build's own; a step that cannot fail may instead be written
with a method that has no failure branch, its bound beside it. The list below names, for each of
the 43 public operations that return a `Result`, the refusals a real cause gives and the steps
that the method of section 7 shows cannot fail. Where a build writes one of those steps as a
branch, that branch returns `working_fault`. Both builds then agree on every input: each real
name exactly where its cause holds, and `working_fault` on none.

Each line gives the item, its real refusals ("Real") and the steps that cannot fail
("Cannot fail"), where a branch, if a build writes one, returns `working_fault`.

- `Ratio::new`. Real: `zero_bottom`, a bottom of 0, first; `ratio_range`, the reduced ratio.
  Cannot fail: the cancelling in 128 bits.
- `Ratio::multiply`. Real: `ratio_range`, the result in lowest terms. Cannot fail: the
  cancelling across (each part stays in 64 bits); the two products (126 bits).
- `Ratio::plus`, `minus`. Real: `ratio_range`, after cancelling. Cannot fail: the cross products
  and their sum (below 2^127); the cancelling.
- `Ratio::turn_over`. Real: `divide_by_zero`, for 0/1. Cannot fail: none.
- `Length`, `ChildSteps`: `new`, `plus`, `minus`. Real: the type's range name. Cannot fail: the
  sum of two counts (54 bits).
- `Length::scale`, `ChildSteps::scale`. Real: the type's range name, on the rounded result.
  Cannot fail: the product (116 bits); the rounding of the fraction (Rnd 4).
- `Length::scale_to_child_steps`. Real: `child_step_range`, on the rounded result. Cannot fail:
  the product times 1,000 (126 bits); the rounding.
- `ChildSteps::scale_to_length`. Real: `length_range`, on the rounded result. Cannot fail: the
  bottom times 1,000 (73 bits); the rounding.
- `Length::to_child_steps`. Real: `child_step_range`. Cannot fail: the count times 1,000 (63
  bits).
- `ChildSteps::to_length`. Real: none; refused for no input. Cannot fail: the rounding; the
  range of a count over 1,000.
- `UnroundedLength::plus`, `UnroundedChildSteps::plus`. Real: `unrounded_range`: the sum's top
  in lowest terms past 2^127 - 1, which includes a whole part plus the count that passes 128
  bits. Cannot fail: the division into whole part and remainder; the step moved between them;
  putting the sign back.
- The four unrounded `scale`s. Real: `unrounded_range`: a product that fails its check once
  everything is cancelled. Cannot fail: finding a common factor; taking the size of a top or
  bottom (each at most 2^127 - 1); putting the sign back.
- `UnroundedLength::round`, `UnroundedChildSteps::round`. Real: the grid's range name, on the
  origin plus the rounded number, which includes a sum that would pass 128 bits. Cannot fail:
  the rounding of the fraction.
- `Decimal::new`. Real: `decimal_range`. Cannot fail: none.
- `Decimal::plus`, `minus`. Real: `decimal_range`. Cannot fail: the sum at the larger count of
  places (below 2 x 10^36).
- `Decimal::multiply`. Real: `decimal_range`. Cannot fail: the product of the digits (below
  10^36); the sum of the places.
- `Decimal::multiply_to_places`, `to_places`. Real: `decimal_range`: places above 18, or a
  result past 18 digits, which includes a power of ten that would carry the top past 2^127 - 1.
  Cannot fail: a power of ten on the bottom (at most 10^36); the rounding.
- `Decimal::divide`. Real: `divide_by_zero`, first; then `decimal_range`, as for `to_places`
  (Dec 6). Cannot fail: a power of ten on the bottom (below 10^36); the rounding.
- `Decimal::to_ratio`. Real: none; refused for no input. Cannot fail: making the ratio, whose
  limits the digits and 10^places are inside.
- `Decimal::to_length`, `to_child_steps`, `to_skew`. Real: the type's range name, on the rounded
  result. Cannot fail: the top and the bottom (each 123 bits); the rounding.
- `Decimal::to_angle`. Real: none; refused for no input. Cannot fail: the top and the bottom;
  the rounding; bringing into range by whole turns.
- `Angle::new`, `Skew::new`. Real: `angle_range`, `skew_range`. Cannot fail: none.
- `length_from_bits`, `child_steps_from_bits`, `skew_from_bits`. Real: `not_finite`, an exponent
  of 2,047, first; then the type's range name (section 3.10). Cannot fail: reading the exponent
  and the fraction; the whole number times the top (116 bits); the cancelling; putting the sign
  back; the rounding.
- `angle_from_bits`. Real: `not_finite`, an exponent of 2,047. Cannot fail: as the line above,
  and taking out whole turns and bringing into range; `angle_range` is never returned.

**What this replaces.** The three made-up values the clarity reader found (0/1 from
`Decimal::to_ratio`, an angle of 0 with nothing lost from `Decimal::to_angle`, a zero length
with nothing lost from `ChildSteps::to_length`); the `angle_range` that no input reaches in
`angle_from_bits`; the range names that a failed rounding of an exact fraction was turned into
(`length_range`, `child_step_range`, `decimal_range`, `skew_range`); the range names on the
working steps of the table's last column; and `not_finite` for any failure in reading the bits
other than the exponent of 2,047. The same holds for any private helper that hands back a
made-up value where no input reaches, such as a count brought into range with a stand-in for a
step that cannot fail.

**What the plan cannot list.** Which private helpers a build has, and which of their branches a
body reaches, depend on how each build is written. The plan cannot tell them from its own text,
so it fixes the rule above and leaves the list of private branches to each builder, who writes
the bound beside each (task list, T25). The reviewers check each against this section (task
list C22).

**What the cases owe in place of a cause (Gen 4; brief section 5, L17).** The brief asks that
every cause of refusal be caused by a case. `working_fault` is the one refusal that no input can
cause, so no case causes it, and the table of K-Gen7 lists it as caused by no input. In its
place the cases owe:

- its fixed name `working_fault`, its place as the last of the eleven, and the form of its
  wording (one non-empty line, different from the other ten), checked from the list of refusals
  (K-Gen4, K-Fault);
- that no public operation returns it: every one of the 43 that return a `Result` is called at
  the ends of each operand's range, at zero, each side of zero and on a fixed-seed sample, and
  none returns it (K-Fault). By X8 this guards and proves no "never"; the proof is the bound
  beside each step (Gen 7);
- that a real cause is never renamed: every refusal case already checks the name, so a range
  refusal turned into `working_fault` fails it.

A fault planted inside a branch that no input reaches cannot be caught by any case, so rule X6
cannot be met there by planting; the task list says what stands in its place (C22).

## 4. Derives and traits, and why

- **Every type: `Debug`** (standard section 4). Its text is not part of the interface, and no
  case compares it.
- **`Refusal`, `Direction`, `Cause`, `Mark`, `QuarterTurns`: `Clone, Copy, PartialEq, Eq`.**
  Small closed lists that cases compare. No `Ord`: their order means nothing to a caller (the
  declaration order of `Refusal` is a precedence inside the part, not an order to compare by).
  No `Default`: a default direction or cause is the silent decision N3 forbids.
- **`Rounding`: `Clone, Copy, PartialEq, Eq`.** No `Default`, for the same reason.
- **`ExactLoss`, `Loss`: `Clone, Copy, PartialEq, Eq`.** In lowest terms, equal fields mean
  equal values. No `Ord`: nothing ranks losses.
- **`Rounded<T>`: `Clone, Copy, PartialEq, Eq`, and `#[must_use]`.** `PartialEq` lets a case
  compare two whole results (Chi 11 against Chi 6). `#[must_use]` is Rnd 1 and standard
  section 6.
- **`Ratio`: `Clone, Copy, PartialEq, Eq`, with `PartialOrd` and `Ord` written by hand.** Lowest
  terms makes equal fields mean equal values (Gen 1); the order is by value, exactly (Rat 6).
- **`Length`, `ChildSteps`, `Angle`, `Skew`: `Clone, Copy, PartialEq, Eq, PartialOrd, Ord`.**
  Compare and equal go by count (Len 4, Chi 2, Ang 1, Skw 1). There is one field, so the derived
  order is the count's.
- **`Decimal`: `Clone, Copy, PartialEq, Eq`, with `PartialOrd` and `Ord` written by hand.** Equal
  means the same digits and places; the order is by amount, then places (Dec 2).
- **`UnroundedLength`, `UnroundedChildSteps`: `Clone, Copy` only.** A working value; nothing
  compares two (Chi 9).

No type has `Hash` (no unordered collections in the core, H4) or `Default` (standard section
4), and none is `#[non_exhaustive]`. `Display` and `std::error::Error` are written for `Refusal`
alone, as the API Guidelines ask of an error type. No other trait is defined or implemented:
there is no seam yet (standard section 5), and an operator such as `+` would hide a refusal.

## 5. What is not public

The two builds may differ freely in all of this, and no case may depend on it:

- the private fields' names and types, so long as the accessors hand back the values of section
  3 (an unrounded count may be an `i128` pair, or a sign and two `u128`s);
- private modules and helpers, and the `pub(crate)` makers every type needs (such as a
  `const fn` for the measures and a maker for `Rounded`);
- how common factors are found, how the one exact division with a direction is written, how a
  double's bits are taken apart, and how whole turns are taken out of an angle, within section 7;
- the order of checks inside an operation, except the precedence of section 3.1;
- the `Debug` text, and the wording of item and file comments, which the owner writes or
  rewrites (H11).

## 6. The lints, and what they bind in the interface

The crate takes the workspace list with `[lints] workspace = true` (standard section 2; a crate
that leaves it out fails the gate). It is in the core, so `lib.rs` opens with three attributes:

```rust
#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]
#![deny(clippy::let_underscore_must_use)]
```

- `forbid(unsafe_code)`: the core scope of standard section 2.
- `float_arithmetic`: H3, which the standard sets per crate. The workspace list does not hold it,
  and `[lints] workspace = true` cannot be mixed with a crate's own lint table, so it goes here.
  The crate holds no double type at all (Gen 6), and a case checks that (section 8).
- `let_underscore_must_use`: standard section 6 forbids `let _ =` on a result, and its section 1
  says a rule a tool can check is never left to a reviewer. Tried on 2026-12-10: `let _ =` on a
  `Rounded` builds under the workspace lints alone, and this lint refuses it. It binds this
  crate's own code only; to bind callers in later parts it must join the workspace list, which
  is the lead's to propose (task list, section 3, item C2).

What the workspace lints bind here:

- `as_conversions`, `cast_possible_truncation`, `cast_sign_loss`: no `as`. Every widening is
  `i128::from`, every narrowing `i64::try_from(...)` turned into the range refusal (H5), or
  into `working_fault` where the bound shows it cannot fail (amended; section 3.12).
- `arithmetic_side_effects`: no bare `+ - * / %` and no unary `-` on whole numbers; every step is
  a `checked_` method. See below.
- `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `indexing_slicing`: no hidden
  failure. An `Option` from a checked step becomes a refusal: its real name where its cause
  holds, and `working_fault` where no input reaches it (amended; section 3.12). No `[]`
  indexing (H7).
- `too_many_arguments` (4, `self` counted): why `Rounding` joins the direction and the cause.
  `multiply_to_places` and `divide` have four parameters with it and would have five without.
- `wildcard_enum_match_arm`: every `match` on `Direction`, `Cause`, `Mark`, `Refusal` or
  `QuarterTurns` lists every variant.
- `return_self_not_must_use` (pedantic): the `#[must_use]` on every method that hands back its
  own type with no `Result`, that is each `negate`, `Angle::plus` and `Angle::minus`. The trial
  compile found it.
- `missing_errors_doc` (pedantic): an `# Errors` section, naming the refusals, on every function
  that returns a `Result`. (Amended.) It now binds `ChildSteps::to_length`, `Decimal::to_ratio`
  and `Decimal::to_angle` too, whose section names `working_fault` as their one refusal and says
  that no input causes it. Elsewhere it names `working_fault` where the body has such a branch.
  No `#[must_use]` changes: a `Result` is must-use of itself, and `Rounded` keeps its own.
- `missing_docs`, `unreachable_pub`: a comment on every public item, and `pub mod` for every
  public module.
- `too_many_lines` (60), `excessive_nesting` (3), `cognitive_complexity` (15): the shape of every
  function (standard section 5).
- `disallowed-types`: no `HashMap` or `HashSet` (H4).

**Never-refused operations under `arithmetic_side_effects`** (amended). Some operations have no
`Result` by the brief, such as each `negate`, `Angle::new_by_whole_turns`, `Angle::plus` and
`Angle::minus`, yet each checked step returns an `Option`. Where the bound of section 7 shows
that a step cannot fail on any input the types allow, the builder uses a method that cannot
panic and that the bound shows never wraps, so the body has no branch that no input reaches
(ruling C16: such a branch would need a made-up value). It writes the bound beside the step as a
"why" comment (standard section 8), and it never uses `unwrap`, `expect`, `unreachable!` or
`panic!`. In an operation that returns a `Result`, a `None` that cannot arise becomes
`working_fault`, never a range name and never `not_finite` (section 3.12). `ChildSteps::to_length`
and `Decimal::to_angle`, named here before the amendment, now return a `Result`. The reviewers
should know this is deliberate (task list, section 3, items C7 and C22).

## 7. The 128-bit working, operation by operation (N2, Gen 7)

Every whole-number step fits a signed 128-bit number, and nothing is refused because a working
value is large, except as `unrounded_range` (Gen 7). The builder writes, beside each operation,
the bound or the method that keeps every step inside 128 bits. **Fixed** means the brief fixes
the method and the builder follows it; **free** means any method whose every step is bounded.
(Amended.) A step a bound below shows cannot fail, if a build writes it as a checked step,
returns `working_fault` should it ever fail, never another name (section 3.12).

- `Length` and `ChildSteps` `plus`, `minus`: a sum of two counts, 54 bits. Free.
- `scale` on one grid (Len 5, Chi 6): the count times the top, 116 bits. Free, with one rounding.
- `Length::scale_to_child_steps` (Chi 6): the count times the top times 1,000, 126 bits. Free,
  in one working value with one rounding.
- `ChildSteps::scale_to_length` (Chi 6): the bottom times 1,000, 73 bits. Free, in one working
  value with one rounding.
- `Length::to_child_steps` (Chi 3): the count times 1,000, 63 bits. Free.
- `ChildSteps::to_length` (Chi 4): a count over 1,000. Free. (Amended.) The count is at most
  2^53 - 1 in size, so the rounded result is inside a length's limits: refused for no input.
- `Ratio::new` (Rat 2): -2^63 with its sign changed is 2^63, so the working is wider than 64
  bits. Free.
- `Ratio::multiply` (Rat 3): each product at most (2^63 - 1)^2, 126 bits. **Fixed:** cancel
  across before multiplying.
- `Ratio::plus`, `minus` (Rat 5): at most 2 x (2^63 - 1)^2, below 2^127; the bottom at most 126
  bits. **Fixed:** work exactly, cancel, then check the limits. (The C3 fault checks first.)
- `Ratio` `Ord` (Rat 6): two cross products of 126 bits. **Fixed:** by cross products.
- `Decimal` `plus`, `minus`, `multiply`, `compare_amount`, `Ord` (Dec 2 to Dec 4): below
  2 x 10^36, 121 bits. Free.
- `Decimal` `multiply_to_places`, `to_places` (Dec 4, Dec 5): the exact product is below
  10^36. **Fixed** for `multiply_to_places`: the exact product is formed whole and rounded
  once. A power of ten on the top is applied by checked steps up to 2^127 - 1, and a failure
  there is `decimal_range`, as for `divide`; a power of ten on the bottom keeps it at most
  10^36. (Corrected 2026-12-10, review finding 4a: the row said below 2 x 10^36 for both.)
- `Decimal::divide` (Dec 6): powers of ten on the bottom stay below 10^36. On the top they are
  applied by checked steps, and if a step would pass 2^127 - 1 the answer is already
  `decimal_range` and nothing larger is formed. **Fixed.** (Amended.) A failure on the bottom
  cannot arise, so it is `working_fault`; only a failure on the top is `decimal_range`.
- `Decimal::to_length`, `to_child_steps`, `to_angle`, `to_skew` (Dec 7): the top at
  most (10^18 - 1) x (2^63 - 1), the bottom at most 10^18 x (2^63 - 1), each 123 bits
  (corrected 2026-12-10, review finding 4b). Free. (Amended.) For `to_angle` the
  rounded count is at most 123 bits and is brought into range by whole turns, so it is refused
  for no input.
- `Decimal::to_ratio` (Rat 7, amended): the digits and 10^places, each at most 10^18, are inside
  a ratio's limits, so it is refused for no input. Free.
- The unrounded `scale`s (Chi 10): a zero ratio or a zero count gives 0/1. Otherwise the sign is
  kept apart, and every factor of the top (the count's top, the ratio's top, and the 1,000 where
  it multiplies) is cancelled against every factor of the bottom (the count's bottom, the
  ratio's bottom, and the 1,000 where it divides) before anything is multiplied; a product of x
  and y is formed only after checking that x is at most (2^127 - 1) / y. **Fixed:** the brief's
  *scale* method.
- The unrounded `plus` (Chi 10): the top is divided by the bottom into a whole part and a
  remainder; the count is added to the whole part; where the two then differ in sign, one whole
  step moves from one to the other; the new top is the whole part times the bottom plus the
  remainder, formed with checks. The count times the bottom is never formed. **Fixed:** the
  brief's *add* method.
- The unrounded `round` (Chi 11): top over bottom, each at most 2^127 - 1; the origin is added
  to the rounded whole number with a check. **Fixed:** the remainder is never doubled (Rnd 4).
- Every rounding (Rnd 4): the remainder is compared with what is left of the divisor and is
  never doubled. **Fixed.**
- `Angle::new_by_whole_turns`, `plus`, `minus`, `negate` (Ang 3, Ang 4): an `i64` plus a half
  turn is 65 bits. Free.
- The four functions of `double` (Dbl 2): the whole number below 2^53 times the top is at most
  116 bits; a power of two above 1 is applied only where the result can still fit or, for an
  angle, with whole turns taken out as it goes; the bottom times a power of two is formed only
  where it is at most 2^127 - 1; where whole turns are taken out first, a half still goes by the
  sign of the exact value. **Fixed** as far as Dbl 2 says; the rest free. (Amended.) For a
  length, a child-step count or a skew, a power of two that cannot be applied on the top is the
  range name, as the value is then more than 2^64 steps from zero; for any of the four, one that
  cannot be applied on the bottom gives a mark; every other failed step is `working_fault`
  (sections 3.10 and 3.12).
- Everything else: no product, at most a sum of two values inside their own limits. Free.

## 8. Tests: where they live, and what the plan fixes for them

- **One test program,** `crates/numbers/tests/cases.rs`, which takes in its case files from
  `crates/numbers/tests/cases/` by `#[path]` modules, as `xtask/tests/cases.rs` does (X3). Each
  test walks a named list of cases, collects every failure by name and fails once at the end
  (X1, X2). Every case name starts with the rule and the statement it proves, such as
  `"N1 Len 3 largest plus 1 is length_range"` (X4).
- **Only Numbers and the standard library** (H14). The cases run beside every other test with
  no shared files (X5). Fixed-seed generators are written in the test program (X12). The tests
  take the same lint list (`cargo clippy --all-targets`), so a generator uses `wrapping_`
  methods on purpose and says why.
- **Decision 10, Gen 2, Chi 9, Skw 1 and Rnd 1, by builds that must fail.** The brief asks the
  planner how a program that mixes the two grids is shown not to build, with no outside code
  (section 5, L24 to L26). The plan's answer is a case in the one test program. It writes a
  throwaway workspace into its own folder under `env!("CARGO_TARGET_TMPDIR")`, named with the
  process id (X5), with one small member crate per mistake and one control crate, each using
  `verity-numbers` by path and opening with `#![deny(unused_must_use)]`. It runs
  `cargo check --workspace --keep-going --offline --message-format=short` once, and removes
  the folder. One crate per mistake, because the compiler stops at the first failing pass: a
  private field in a struct literal hides a type error, and a type error hides a lint.
  - *Mistakes*, each of which must be named in a "could not compile" line: a `Length` plus a
    `ChildSteps`; the two compared with `==`; an `UnroundedChildSteps` rounded with a `Length`
    origin (decision 10); an `Angle` plus a `Skew` (Skw 1); a `Length` written as a struct
    literal, and an `ExactLoss` written as one (Gen 2); an unrounded count's field read; two
    unrounded counts compared (Chi 9); a rounding whose `Rounded` is dropped (Rnd 1). (Amended.)
    Since `to_length` returns a `Result`, this mistake is written `steps.to_length(rounding)?;`
    in a function that returns `Result<(), Refusal>`: the `?` takes the `Result` apart and the
    `Rounded` itself is dropped. A dropped `Result` would be refused by the `Result`'s own
    must-use and would not show that `Rounded` has one. Tried on 2026-12-10 (section 10).
  - *The control*, every mistake put right, must not be named, or the case proves nothing
    (X6).
  Tried on 2026-12-10 against the stub crate (section 10): all nine mistake crates failed with
  the expected error, and the control built. This departs from the brief's word that such a
  check "cannot be a case in the one test program"; the task list (section 3, item C1) puts it
  to the lead.
- **No double type (Gen 6, X8).** A case reads every file under
  `env!("CARGO_MANIFEST_DIR")/src` at run time and fails on the word `f32` or `f64`. The brief
  asked for this "over the function map", which lists names and not signatures (task list,
  item C4).
- **The builder's own checks,** if it writes any while building, go in
  `crates/numbers/tests/cases/build_cases.rs`, a file the case writer never writes (task list,
  item C8).

## 9. The choices the brief left to the planner

1. **How a double's bits travel (Dbl 1): a plain `u64`.** Every `u64` is a valid input, so a type
   of its own would be a wrapper that only passes its argument on (standard section 9). No
   function takes another number of the same plain type beside it, so nothing can be swapped.
2. **How the types say a turn takes 0 to 3 (Ang 6): the enum `QuarterTurns`,** with
   `Angle::quarter_turns() -> Option<QuarterTurns>` and `None` for "not a quarter turn". Nothing
   else can be written. Its first variant is `Zero`, not `None`, so it never reads as
   `Option::None`.
3. **The type of a count of places (Dec 1): `u8`.** A count below 0 cannot be written; above 18
   is `decimal_range`.
4. **How to show that mixing grids does not build (brief section 5, L24 to L26):** a case that
   runs the compiler on throwaway crates (section 8). It stays in the one test program (X3)
   with no outside code (H14). It needs the lead's word, because the brief says this cannot be
   done in the one test program.
5. **The crate's folder: `crates/numbers/`.** The gate program's own cases place parts at
   `crates/{part}/src` and reach Numbers by `../numbers`.
6. **The error type's name: `Refusal`,** guide section 2's word for the thing.
7. **Joining the direction and the cause: `Rounding { direction, cause }`,** the last parameter
   of every named rounding. It keeps every function at four parameters or fewer (the lint),
   makes the caller state both every time (Gen 5), and gives all 18 roundings one form.
8. **An unrounded count from a top and a bottom (brief section 5, L12): not offered.** Chi 9
   makes one only from a count; no caller needs another maker, and one would be code for later
   (standard section 9). The card's four cases are reached instead through Chi 13 "at the
   limit", whose bottom is above 2^126.
9. **Dividing a count by a ratio (Len 5, Chi 6): no divide operation.** The caller turns the
   ratio over first, as Chi 10 says for the unrounded count. Gen 5 forbids a short form, and
   there is then one way to divide.
10. **A decimal to more places (Dec 5): one operation, `to_places`,** taking a `Rounding`
    whichever way it goes and handing back a `Rounded` with nothing lost when it widens. A
    caller never has to know in advance whether a change of places will round, and so can
    never narrow without naming a direction (Gen 5).
11. **Which plain items exist where the brief names only a behaviour:** `ZERO` for the two
    counts (Chi 11's "zero where there is none") and the seven measures (Len 1); no `MAX`, `MIN`
    or `ONE`. Every public item is named by a statement; a case writes its limits as numbers.
12. **The form of a used-by list (H11): the items of the part only, not the test cases,** as the
    brief's section 6 says. The gate program's comments also list their tests. Put to the lead.
13. **Never-refused operations have no `Result`.** The brief says they are never refused, and a
    `Result` would make every caller handle a refusal that cannot come (standard section 9).
    Section 6 says how the bodies stay inside the lints. (Amended, by ruling C16.) Three
    operations the brief calls never refused, `ChildSteps::to_length` (Chi 4),
    `Decimal::to_ratio` (Rat 7) and `Decimal::to_angle` (Dec 7), had a branch no input reaches
    that could only hand back a made-up value. They now return a `Result` whose one refusal is
    `working_fault`: refused for no input. Every other never-refused operation keeps no
    `Result`, and its body has no such branch (section 6).
14. **The `Display` wording of each refusal: section 3.1,** so the two builds agree. The owner
    may rewrite it; no case checks its words. (Amended: eleven sentences, with `working_fault`'s.)
15. **Where the rounding from a double lives: four free functions in `verity_numbers::double`,**
    not methods of the four count types. The double is not a type of this part (decision 14),
    and a reader of `Length` does not meet bits.
16. **`ChildSteps::to_length` kept beside `scale_to_length`** (restated, amended). It was kept
    because Chi 4 is its own statement and its signature, with no `Result`, showed that it is
    never refused. By ruling C16 it now returns `Result<Rounded<Length>, Refusal>`, as
    `scale_to_length` does, and for every input it returns exactly what `scale_to_length` by
    1/1 returns: neither is refused for any input. The signature no longer tells them apart;
    only Chi 4's own statement and cases do (standard section 9: no second helper under a new
    name). The plan keeps it, as one build and its cases already call it, and puts it to the
    lead again (task list C6, restated).
17. **Names for the brief's verbs:** `plus`, `minus`, `negate` (the brief's "changing the
    sign"), `multiply`, `scale` (Chi 10's own name for the operation), `turn_over` (section 2's
    "turning over"), `round`, `to_...` for a change of type or grid (standard section 3: `to_`
    costs something), `new` for the checked makers, `count` to read a count back.
18. **Names the clarity reader questioned (amended):** `Angle::new_by_whole_turns`, the
    parameter `count` of the two unrounded `plus` methods, `Rounded::result` and the module
    `quarter_turn` holding `QuarterTurns`. None is renamed; one build and its cases rest on
    them. Each is put to the owner with the reader's reason (task list C18 to C21).
19. **The name of the refusal for a branch no input reaches: `working_fault`** (amended), the
    lead's proposal under the owner's ruling C16, as `Refusal::WorkingFault`.

## 10. What was compiled and run to check this plan

On 2026-12-10, in a throwaway folder outside the repository,
`C:\Users\John\AppData\Local\Temp\claude\s\890688619113\scratchpad\plan_numbers\`, with the
repository's lint list (the top `Cargo.toml` with `members` pointed at the stub crate),
`clippy.toml`, `rustfmt.toml` and `rust-toolchain.toml` (1.98.1) copied in:

- **The interface as stubs:** every signature of section 2, with bodies that return a refusal
  or their input, in the files of section 1.1 (1,032 lines in all). `cargo fmt --check`
  passed. `cargo clippy --workspace --all-targets -- -D warnings` first failed with ten
  `return_self_not_must_use` errors, one for each `negate` and for `Angle::plus` and `minus`.
  With `#[must_use]` added to those methods, as section 2 now has them, it passed. `typos`
  found nothing.
- **A test program calling every public item from outside the crate,** by the module paths of
  section 2. It built, and `cargo nextest run --workspace` ran it: 3 tests, 3 passed.
- **The build-failure case of section 8,** as two of those three tests. The control built. The
  mixings failed, with `error[E0308]` on each of the four mixing lines. A dropped rounding put
  in the same crate was not reported, as lints do not run once type checking fails; alone in a
  crate of its own it failed as required. A rounding dropped by `let _ =` built. A further
  crate, checked by hand with `cargo clippy` under
  `#![deny(clippy::let_underscore_must_use)]`, refused that `let _ =`. The two tests took about
  one second together against the stubs; the real crate will take longer, which has not been
  measured.
- **The one-workspace form of that case,** run by hand: ten member crates, nine mistakes and
  the control of section 8, checked with `cargo check --workspace --keep-going`. Each of the
  nine failed with its expected error (`E0308` four times, `E0451` twice, `E0616`, `E0369`, and
  "unused `Rounded` that must be used"); the control built. Put in one crate together, the two
  struct literals had hidden the other errors, which is why section 8 keeps one crate per
  mistake.
- **The brief's worked numbers,** worked again with exact fractions in a Python script,
  `verify.py`, in the same folder, as section 6 of the brief (X7) asks of the agreement check
  or the case writer: 140 checks, covering the table of 3.4, Len 6 and 7, Rat 2, 5, 6 and 7,
  Rnd 4, Dec 4 to Dec 7, Ang 3 and 4, the X10 sum of quarter turns, Chi 3, 4 and 7, every case
  of Chi 13 followed by the rule of Chi 12, the chain of 300 levels, and every case of Dbl 4.
  All 140 agree with the brief. Three mismatches on the first run were the script's own
  copying errors and were put right; none was in the brief. The script is the planner's check,
  not a case: the case writer works the numbers again in the test program (X7).

Nothing was run in the repository: no gate, no maps, no `cargo` command, and no git command
that changes anything.

**For the amendment, 2026-12-10** (amended), in a second throwaway folder outside the
repository, `C:\Users\John\AppData\Local\Temp\claude\s\715464279992\scratchpad\amend_c16\`:

- **The amended interface as stubs.** The stub crate above was copied, with the repository's
  present lint list (which now holds `let_underscore_must_use`), and changed by
  `patch_stub.py`: the variant `WorkingFault` last, with its name and wording; the three
  signatures of section 2 now returning a `Result`, each with an `# Errors` section; the test
  program calling them with `?`, checking the name `working_fault`, and matching every variant
  of `Refusal` with no wildcard. `cargo fmt --check` passed after `cargo fmt`; `cargo clippy
  --workspace --all-targets -- -D warnings` passed; `typos` found nothing; `cargo nextest run
  --workspace` ran 3 tests, 3 passed.
- **The changed mistake of section 8.** `a.to_length(...)?;` in a function returning
  `Result<(), Refusal>`, under `#![deny(unused_must_use)]`, failed to build with a message
  naming `Rounded`. With the `#[must_use]` on `Rounded` taken out by hand, the same crate built
  and the test failed ("a bare dropped rounding built"); with it put back, all 3 passed again.
- **The numbers the task list adds** (sections 4 and 5 of the task list: the 1,000 against a
  top past 2^117, the odd factor in a double, and the second inputs for the thin catches) were
  worked by a separate script, `check_numbers.py`, with whole numbers and exact fractions only,
  no double formed: 54 checks, all agree. The case writer works them again (X7).

Nothing of the amendment was run in the repository either: no gate, no maps, no `cargo`
command, no git command.

## Amended 2026-12-10

For the owner's ruling C16 ("Yes, a refusal"; `docs/plans/NUMBERS_OPEN_POINTS.md`), the
clarity read (`docs/reviews/NUMBERS_CLARITY_READ.md`, A1 to A7 and its names) and the holes of
`docs/proofs/NUMBERS_FAULTS.md`. No section, task or case group was renumbered, and no name or
parameter changed.

- **Opening:** a note that the plan is amended, pointing here.
- **Section 2:** `Refusal::WorkingFault` added last; `ChildSteps::to_length`,
  `Decimal::to_ratio` and `Decimal::to_angle` now return a `Result`; the counts paragraph says
  43 of the 78 return a `Result`.
- **Section 3, opening:** the term "refused for no input"; "made-up" added to Gen 3's list.
- **Section 3.1:** `WorkingFault`, its meaning, its place last and below every cause of the
  table; its fixed name (eleven names now); its proposed wording, for the owner to rewrite; what
  a case checks of that wording.
- **Section 3.5:** `ChildSteps::to_length` refused for no input.
- **Section 3.7:** `Decimal::to_ratio` and `Decimal::to_angle` refused for no input; the
  refusal of `Ratio::new` never passes through `to_ratio`.
- **Section 3.10:** `angle_from_bits` gives `working_fault`, never `angle_range`; `not_finite`
  only for an exponent of 2,047; when a power of two is a range refusal and when a mark.
- **Section 3.11:** the used-by entry for `WorkingFault`.
- **Section 3.12, new:** the rule; where `working_fault` may stand, for each of the 43
  operations that return a `Result`; what it replaces; what is left to each builder; what the
  cases owe in place of a cause.
- **Section 6:** narrowing and checked steps turn into `working_fault` where no input reaches
  them; `missing_errors_doc` on the three; the paragraph on never-refused operations rewritten
  (no unreachable branch where there is no `Result`; `working_fault` where there is one).
- **Section 7:** the opening sentence on steps that cannot fail; `ChildSteps::to_length`,
  `Decimal::divide`, `Decimal::to_angle`, `Decimal::to_ratio` (new line) and the four
  functions of `double`.
- **Section 8:** the dropped-rounding mistake written with `?`, so `Rounded`'s own must-use is
  what refuses it.
- **Section 9:** choices 13, 14 and 16 amended (16 restates open point C6); choices 18 (the
  names put to the owner) and 19 (the name `working_fault`) added.
- **Section 10:** what was compiled, run and worked for the amendment.
