# Verity: the word list for the code

This list holds every word the code, its comments and its descriptions lean on as if it had a
fixed meaning, with each meaning and the public items that use the word. First pass: Numbers
only (build step 1), read 2026-12-10 by the word keeper (roster section 4).

**The rule.** A word may have several meanings. No two meanings of one word may conflict. A
word is defined in guide section 2 before code uses it (H10). This list records; it defines
nothing. Where it says "not yet defined: proposed", the sentence is the word keeper's
proposal and the code may not lean on it until the lead and the owner rule on it.

**How to read an entry.** The word, then its meanings, numbered if there is more than one, each
with where it is defined: "guide s2" is section 2; "guide N7" is a rule elsewhere in the guide,
which does not count as a definition under H10. Then one line on whether the meanings
conflict. "CONFLICT" means two uses that a reader can confuse in one sentence; the finding
is in `docs/reviews/NUMBERS_WORD_READ.md`. Then "Used by", the public items whose name,
comment or description uses the word, shortened to `Type::method`. A type's module is:
`Refusal` in `refusal`; `Direction`, `Cause`, `Rounding`, `Mark`, `ExactLoss`, `Loss`, `Rounded`
in `rounding`; `Ratio` in `ratio`; the constants in `measure`; `Length` in `length`;
`ChildSteps` in `child_steps`; `UnroundedLength`, `UnroundedChildSteps` in `unrounded`;
`Decimal` in `decimal`; `Angle` in `angle`; `Skew` in `skew`; `QuarterTurns` in
`quarter_turn`. The four functions of `double` are written `double::length_from_bits` and so on.

**How the "Used by" lists were made.** From my reading of the doc comments, helped by a small
script of mine that matched each word in the comments and names of the public items. No gate
check has run on them. The count for a common word is the number of public items matched. "A
module" means the file's opening comment uses the word. Private items (`bits`, `fraction`,
`grid`, `working` and the helpers) are named only where a word lives nowhere else.

---

### amount
1. What a decimal is worth, whatever its places: 1.20 and 1.2 are one amount. Guide s2.

No conflict: one meaning.
Used by: `Decimal`, `Decimal::compare_amount`.

### angle
1. Not yet defined: proposed "A turn, as a whole number of nanodegrees, from -180 degrees up
   to but not including +180 degrees." Guide N5 says it; section 2 has no entry.

No conflict: one meaning.
Used by: `Angle` and its 7 methods, `QuarterTurns`, `Decimal::to_angle`,
`double::angle_from_bits`, `NANODEGREES_PER_DEGREE`, `ExactLoss`; 13 items.

### axis
1. First axis, second axis: the two a page is measured along; a positive angle turns the first
   toward the second. Guide s2.

No conflict: one meaning.
Used by: `Ratio::negate`, `QuarterTurns::turn_lengths` and its three siblings (as "first" and
"second"); modules `angle`, `quarter_turn`.

### bits
1. A double's raw 64 bits, read as a whole number. Guide s2.
2. How wide a whole number is, as a count of binary digits: "at most 116 bits", "128 bits".
   Not yet defined: proposed "Bits, with a figure before it: how many binary digits the
   number needs."

No conflict: 1 is the contents and carries the word "double"; 2 always has a figure before it.
Used by: meaning 1: the four functions of `double`, `Mark`. Meaning 2: `Length::plus`,
`minus`, `scale`, `scale_to_child_steps`, `to_child_steps`; `ChildSteps::plus`, `minus`,
`scale`, `scale_to_length`; `Ratio::multiply`, `plus`; 21 items in all.

### bottom
1. Not yet defined: proposed "The number under the line of a fraction or a ratio: the one it
   is divided by. It is always above zero."

No conflict: one meaning.
Used by: `Ratio`, `Ratio::bottom`, `new`, `plus`, `turn_over`; `ExactLoss`, `ExactLoss::bottom`;
`Loss`; `Refusal::ZeroBottom`; `UnroundedLength` and `UnroundedChildSteps` with their `scale`
methods; `Length::scale`, `scale_to_child_steps`; `ChildSteps::scale`, `scale_to_length`;
`Decimal::to_ratio`; 22 items.

### bound
1. A result known to lie on the side asked for (down or up) but not necessarily the closest
   whole number on that side. Guide N7 (not section 2).
2. A limit on how large a number can be, used in an argument: "no caller's bound allows
   either" (private `working`). Not defined.

No conflict today: 1 is a result, 2 is a limit on a size. Propose "limit" for 2, so "bound" is
only ever a result.
Used by: meaning 1: `Cause::WorkingLimit`. Meaning 2: no public item.

### cause
1. The caller's reason for a rounding, one of a fixed list. Guide s2.
2. A reason an operation is refused: "where two causes hold the earlier one is returned"
   (module `refusal`). Not defined.

CONFLICT: `Cause` is a type of this part, and meaning 2 uses the same word for a different
thing. Meaning 2 should read "reasons to refuse".
Used by: `Cause`, `Cause::name`, `Rounding`, `Rounded`, `Rounded::cause` (meaning 1); module
`refusal` (meaning 2).

### change of grid
1. Going from the unit grid to the child grid, or back. Guide N7 uses the phrase ("a scale and
   a change of grid at one level are one named rounding"); section 2 does not define it. Not
   yet defined: proposed as that sentence.

No conflict: one meaning, but the code names it four other ways (finding C8).
Used by: `Length::scale_to_child_steps`, `Length::to_child_steps`,
`ChildSteps::scale_to_length`, `ChildSteps::to_length`, `UnroundedLength::scale_to_child_steps`,
`UnroundedChildSteps::scale_to_length`; modules `length`, `child_steps`.

### checked
1. Tested against the limits of the type: "the range is checked on the rounded result"; "it is
   not checked". Not yet defined: proposed "Checked: tested against the limits of the type,
   and refused if outside them."
2. Done by one calculation that gives no answer instead of overflowing: "a checked step fails"
   (private `fraction`). Not defined.

No conflict: 1 is a test of range, 2 is one calculation. A reader meets both in one file;
propose "checked calculation" for 2.
Used by: meaning 1: `Length::scale`, `ChildSteps::scale`, `UnroundedLength::plus`, `round`,
`UnroundedChildSteps::plus`, `round`, `Decimal::to_skew`, `double::skew_from_bits`.
Meaning 2: no public item.

### child grid
1. The one finer grid a child page may use. Guide s2. It has 1,000 child steps to the unit.

No conflict: one meaning.
Used by: `ChildSteps::scale`, `Length::scale_to_child_steps`, `Length::to_child_steps`,
`UnroundedLength::scale_to_child_steps`, `UnroundedChildSteps` with `scale` and `round`,
`QuarterTurns::turn_unrounded_child_steps`; module `child_steps`; 9 items.

### child page
1. A page placed inside another page, with its own origin and transform. Guide s2.

No conflict with "parent page" as such, but see "parent".
Used by: modules `child_steps`, `unrounded`, `length`.

### child step
1. One step of the child grid: 1/1,000 of a unit. Guide s2.

No conflict: one meaning.
Used by: `ChildSteps`, `UnroundedChildSteps` and their methods, `Length::scale_to_child_steps`,
`Length::to_child_steps`, `Decimal::to_child_steps`, `double::child_steps_from_bits`,
`QuarterTurns::turn_child_steps`, the three `CHILD_STEPS_PER_` constants, `Refusal::ChildStepRange`;
25 items.

### coordinate
1. Not yet defined: proposed "A distance along one axis. A position has a first coordinate and
   a second."

No conflict: one meaning.
Used by: `QuarterTurns::turn_lengths` and its siblings (private `turn`).

### count
1. A whole number of steps held by a type: units in a `Length`, child steps in `ChildSteps`,
   nanodegrees in `Angle` and `Skew`; also what `count()` gives. Not yet defined: proposed.
2. A whole number of decimal places ("a count of places"). Guide s2 (Digits, places).
3. How many quarter turns: "a right angle, as a count". Guide s2.
4. The `ChildSteps` type itself: "counts of child steps" (module docs of `lib`, `child_steps`).
5. The unrounded count: a fraction, not a whole number. Guide s2.

CONFLICT: 5 against 1 (a count is a whole number; an unrounded count is not). Also the
parameter `count` of `UnroundedLength::plus` is a `Length`.
Used by: types `Length`, `ChildSteps`, `Angle`, `Skew`, `Decimal`, `QuarterTurns`, `ExactLoss`,
`UnroundedChildSteps`; the four `double` functions; 52 items in all.

### decimal
1. A whole number together with a fixed count of decimal places. Guide s2.

No conflict: one meaning. ("Decimal point" is a separate word; see "point".)
Used by: `Decimal` and its 17 methods, `Refusal::DecimalRange`; 29 items.

### depth
1. Not yet defined: proposed "How many levels a page lies below the outermost page." Guide N7
   uses it ("at any depth"); section 2 does not.

No conflict: one meaning.
Used by: module `unrounded`.

### digits
1. The whole number of a decimal, written without its point: 120 for 1.20. Guide s2.
2. How many figures a decimal has: "more than 18 digits". Guide N8 and the refusal text; not in
   section 2.

CONFLICT as written: `Decimal::new` says "digits of more than 18 digits" and the type doc says
"a whole number of digits". The two become one meaning if section 2 defines digits as in the
proposal below.
Proposed for section 2: "Digits: the figures of a decimal read without its point as one whole
number, 120 for 1.20. A decimal has at most 18."
Used by: `Decimal`, `Decimal::new`, `digits`, `plus`, `minus`, `multiply`, `multiply_to_places`,
`to_places`, `divide`, `to_ratio`, `Refusal::DecimalRange`; 11 items.

### direction
1. Nearest, down or up. Guide s2.
2. A heading: "each direction has one spelling" (module `angle`). Not defined.

CONFLICT: `Direction` is a public type; meaning 2 should read "each angle has one count".
Used by: `Direction`, `Rounding`, `Rounded` (meaning 1); module `angle` (meaning 2).

### double
1. A 64-bit floating-point number. Guide s2.

No conflict. In Numbers no double is held: the code takes "a double, given as its bits".
Used by: the four functions of `double`, `Angle`, `Length`, `ChildSteps`, `Ratio`, `Skew`,
`Mark`, `Loss`, `Rounding`; 20 items.

### down
1. The direction toward minus infinity. Guide s2 names it, N3 lists it; the meaning is only
   in the plan. Not yet defined: proposed "Down: toward minus infinity."
2. To the finer grid: "goes down to the child grid". Not defined.

CONFLICT: both meanings sit in sentences that also name a rounding (`Length::scale_to_child_steps`
says "goes down ... as one named rounding"). Use "to the child grid".
Used by: `Direction::Down`, `Decimal::to_skew` (meaning 1); `Length::scale_to_child_steps`,
`Length::to_child_steps` (meaning 2).

### exact
1. Worked with no rounding, so nothing is lost: "adds exactly". Not yet defined: proposed.
2. The exact value: the number before any rounding. Guide s2 (Lost) uses it, undefined.
3. Exact loss: a loss stated as a fraction of one step, which may be any fraction, including
   one that is not 0/1. Guide s2.
4. Exact half: a number midway between two whole numbers. Guide N3.
5. "Exactly as held": unchanged, in the accessors (`count`, `digits`, `places`).
6. Nothing lost: the private `Rounded::exact`, and the private enum `Exact` of `bits`.

CONFLICT: 3 against 6. `Loss::Exact` is the loss of nearly every rounding, while
`Rounded::exact` makes a result that lost nothing. 5 is a loose use of 1.
Used by: 62 items: every operation of `Length`, `ChildSteps`, `Ratio`, `Decimal`, `Angle`,
`Skew`, `QuarterTurns`, `UnroundedLength`, `UnroundedChildSteps` whose comment says "exactly",
and `Loss`, `ExactLoss`, `Mark`, `Rounded::lost`, `double::length_from_bits`,
`double::child_steps_from_bits`.

### exponent
1. The 11 bits of a double's bits that say its power of two. Defined only in the opening
   comment of private `bits`. Not yet defined: proposed.

No conflict: one meaning; "power" is the other word beside it (see "power").
Used by: no public item.

### factor
1. A whole number that divides two numbers: "common factor", "cancelled". Not yet defined:
   proposed "Common factor: the largest whole number that divides both; cancelling divides
   both by it."
2. One of the numbers multiplied together: "every factor of the top" (private `fraction`).

No conflict (one maths word with two faces), but a sentence of `fraction` uses both; see the
finding on it.
Used by: `Ratio::new`, `Ratio::multiply`; module `ratio`.

### finite
1. Not yet defined: proposed "Not finite: the bits of not-a-number or of an infinity."

No conflict: one meaning.
Used by: `Refusal::NotFinite`, `Refusal` (its text), the four functions of `double`; module
`skew` uses "finite size" for a different thing: see "size".

### flip
1. A mirror in one axis. Guide s2.
2. A ratio with a negative top (module `ratio`; guide N6): the ratio makes the flip, it is not
   the flip. Used more broadly than section 2.

No conflict, but see the finding on 2.
Used by: `Ratio::negate`; modules `ratio`, `quarter_turn`.

### fraction
1. A top over a bottom, in lowest terms, the bottom above zero: "an exact fraction of one
   step". Not yet defined: proposed.
2. The low 52 bits of a double (private `bits`).
3. The private type `Fraction`: a point's exact place on one grid.

CONFLICT: 1 against 2, both in `bits`. The code is right about IEEE 754 (it calls that field
"fraction"), so the clash is for the builder to word around.
Used by: `ExactLoss`, `ExactLoss::top`, `bottom`, `Loss`, `Mark`, `Direction`, `Ratio`,
`UnroundedLength`, `UnroundedChildSteps` with their `round`, `double::length_from_bits`,
`double::child_steps_from_bits`; 18 items.

### grid
1. Not yet defined: proposed "Grid: the whole steps a point can be placed on. There are two,
   the unit grid and the child grid." Guide s2 defines "child grid" and "unit" ("the grid
   step") only.

No conflict. (The layout grid and guides of a page are never used in Numbers.)
Used by: 19 items: the `scale`, `scale_to_...`, `to_...` and `round` methods that change grid or
round onto one, `UnroundedLength`, `UnroundedChildSteps`, `ExactLoss`, `Direction`.

### half
1. An exact half: a number exactly midway between two whole numbers; nearest sends it away
   from zero. Guide N3. Not yet defined in section 2: proposed.
2. "Half turn": see that entry.

No conflict: different words in the full phrase.
Used by: `Direction::Nearest`, `Angle::new_by_whole_turns`, `Angle::negate`.

### half turn
1. Not yet defined: proposed "Half turn: 180 degrees." Guide N6 uses "half turns".

No conflict: one meaning.
Used by: `Angle::new_by_whole_turns`, `Angle::negate`, `QuarterTurns::Two`.

### held
1. In a value's own field: "exactly as held". Not yet defined: proposed "Held: kept in the
   value's own field."
2. "Stored as": the same, in "180 degrees is stored as -180,000,000,000" (`Decimal::to_angle`,
   `double::angle_from_bits`, `QuarterTurns`).
3. "Stored" in guide s2: saved in the document ("never stored", of an unrounded count; module
   `unrounded`: "nothing stores one").

CONFLICT risk: 2 and 3 are different words for different things (in memory against saved) yet
share "stored". Use "held" for the field and "stored" only for saved.
Used by: `Length::count`, `ChildSteps::count`, `Angle::count`, `Skew::count`, `Decimal::digits`,
`Decimal::places`; module `ratio`.

### level
1. One child page set in its parent, with its scale ratio and its origin. Guide s2.

No conflict: one meaning.
Used by: `UnroundedLength::plus`, `UnroundedChildSteps::plus`; module `unrounded`.

### limits
1. The smallest and the largest number a type may hold, which together make its range. Not yet
   defined: proposed with "range" below.

No conflict: "outside the limits" and "out of range" are one thing.
Used by: `Length::new`, `plus`, `minus`, `scale`; `ChildSteps` likewise; `Ratio::new`;
`Decimal::to_length`; with "range", 37 items.

### local distance
1. A place measured from its own origin, before the origin is added. Guide s2.

No conflict, but the code writes "rounded distance" and "rounded whole number" for it.
Used by: `UnroundedLength::round`, `UnroundedChildSteps::round`.

### loss (lost)
1. What a named rounding took: the result minus the exact value. Guide s2. It is below zero
   when the result is below the exact value, so a rounding up has a loss above zero.
2. Exact loss: a loss stated as a fraction of one step. Guide s2.
3. "Loss of value" in general (module `lib`, `rounding`). Not defined.

No conflict between 1 and 2. The sign of 1 runs against the plain sense of "lost"; see the
finding.
Used by: 24 items: every named rounding (18), `Mark`, `ExactLoss`, `Loss`, `Rounded`,
`Rounded::lost`, module `rounding`.

### lowest terms
1. A top and a bottom with no common factor above 1, the bottom above zero, the sign on the
   top, zero as 0/1. Not yet defined: proposed as that sentence.

No conflict: one meaning.
Used by: `Ratio`, `Ratio::new`, `multiply`, `plus`, `minus`, `ExactLoss`, `Loss`,
`UnroundedLength`, `UnroundedChildSteps` with `plus`, `scale`, `scale_to_...`,
`Decimal::to_ratio`; 17 items.

### mark
1. What stands for a loss too fine to state as a fraction. Guide s2.

No conflict inside Numbers. (Section 2 also has "format mark" and "note: a mark or comment":
other parts, other kind of thing.)
Used by: `Mark`, `Mark::name`, `Loss`, `double::length_from_bits`, `double::child_steps_from_bits`.

### measure
1. The ratio of steps to one of something typed, such as 144,000 units to the millimetre. Guide
   s2.
2. "Child measure": a measure whose steps are child steps (module `measure`). Not defined.

No conflict: 2 is 1 on the child grid.
Used by: the seven constants of `measure`, `Decimal::to_length`, `to_child_steps`, `to_angle`,
`to_skew`, the four functions of `double`, `Ratio`; 12 items.

### named rounding
1. A rounding that states its direction and its cause and hands back what was lost. Guide s2.
2. In comments, also an operation that does one: "is a named rounding". The 18 are listed on
   `Rounding`.

No conflict: the act and the operation that does it.
Used by: the 18 operations listed on `Rounding`.

### nanodegree
1. A billionth of a degree. Guide s2.

No conflict: one meaning.
Used by: `Angle` and its 6 methods, `Skew` and its 2 methods, `Decimal::to_angle`, `to_skew`,
`double::angle_from_bits`, `double::skew_from_bits`, `NANODEGREES_PER_DEGREE`; 14 items.

### nearest
1. The direction to the nearest whole number, where an exact half goes away from zero. Guide
   s2 lists the word; N3 gives the half rule. Not yet defined in section 2: proposed.

No conflict: one meaning.
Used by: `Direction::Nearest`, `Decimal::to_skew`.

### negate
1. Change a number's sign. Guide s2.
2. For `Angle`: change the sign, then bring into range, so a half turn negated is itself.

No conflict: 2 is 1 followed by the angle's own rule.
Used by: `Length`, `ChildSteps`, `Decimal`, `Ratio`, `Angle`, `Skew`, `UnroundedLength`,
`UnroundedChildSteps` (the `negate` of each); 15 items.

### never refused
1. The signature has no `Result`, so the operation always gives an answer. Plan section 3, not
   the guide. Not yet defined: proposed as that sentence.

No conflict: one meaning.
Used by: `Length::negate`, `ChildSteps::to_length`, `Decimal::negate`, `Decimal::to_ratio`,
`Decimal::to_angle`, `Angle::plus`, `minus`, `negate`, `new_by_whole_turns`, `Skew::negate`,
`UnroundedLength::new`, `negate`, `UnroundedChildSteps::new`, `negate`, `QuarterTurns::turn_*`.

### offset
1. Not defined; used in `Cause::Scale` ("a size or an offset"). Proposed: say "local distance".

No conflict: one use.
Used by: `Cause::Scale`.

### origin
1. The place a level's or an object's own distances are measured from. Guide s2.
2. A length, or a count of child steps, that is added to a rounded number: "the origin, a
   length, is added"; "`Length::ZERO`: the origin to give where there is none".

Not a clash of two meanings but one word for a place and for the distance to it. See the
finding; proposed sentence below.
Used by: `Length::ZERO`, `ChildSteps::ZERO`, `UnroundedLength::plus`, `round`,
`UnroundedChildSteps::plus`, `round`; module `unrounded`.

### parent
1. "Parent page": a page whose contents repeat on every page that points to it, such as running
   heads. Guide s2.
2. The page a child page sits in: "one child page set in its parent" (guide s2, Level);
   "its parent's grid" (`Cause::ParentGrid`).

CONFLICT, inside the guide: a child page's parent is not a parent page.
Used by: `Cause::ParentGrid`; module `unrounded`.

### part
1. One part of the program, such as Numbers. Guide s2 (The parts): "the part keeps no state".
2. "Whole part" of a fraction: its whole-number portion (private `fraction`).

No conflict: different kinds of thing.
Used by: modules `lib`, `refusal`.

### place
1. A position: "a point's exact place on one grid"; origin is "the place"; local distance is "a
   place measured from its own origin". Guide s2.
2. One decimal place: "the last place kept", "the place landed on". Guide s2 has only the
   plural.

CONFLICT: a position against a decimal place, both in section 2 and both in the doc of
`ExactLoss` ("one step of the grid or the place landed on"). Proposed: "position" for 1.
Used by: `UnroundedLength`, `UnroundedChildSteps` (meaning 1); `ExactLoss`,
`Decimal::multiply_to_places`, `to_places`, `divide`, `QuarterTurns::turn_lengths` (a
position, meaning 1); 9 items.

### places
1. A decimal's count of decimal places, 0 to 18. Guide s2 (Digits, places).

No conflict: one meaning.
Used by: `Decimal`, `Decimal::new`, `places`, `plus`, `minus`, `negate`, `multiply`,
`multiply_to_places`, `to_places`, `divide`, `Refusal::DecimalRange`; 17 items.

### point
1. A typographic point, 1/72 inch: 50,800 units. Guide s2 (Unit).
2. A position on a page: "a point's exact place" (guide s2); "brings a point onto its parent's
   grid" (`Cause::ParentGrid`).
3. The decimal point: "move the point" (private `decimal`).

CONFLICT: 1 against 2, both in section 2's Numbers block. Proposed: "position" for 2.
Used by: `UNITS_PER_POINT`, `CHILD_STEPS_PER_POINT` (1); `UnroundedLength`,
`UnroundedChildSteps`, `Cause::ParentGrid` (2); modules `length`, `unrounded`.

### power
1. A number raised to an exponent: "power of two", "power of ten", "ten to the power of the
   places". Not yet defined: proposed "Power: the exponent a number is raised to." The
   exponent of `bits` is the stored field; the power is what 2 is raised to.

No conflict: one meaning.
Used by: `Decimal`, module `double`.

### quarter turn
1. A right angle, as a count: none, one, two or three. Guide s2.
2. 90 degrees: "a quarter turn, in nanodegrees" (private constant in `angle`); "one short of a
   quarter turn" and "at a quarter turn a slant has no finite size" (module `skew`).

CONFLICT as written: a count and an amount. Proposed: "Quarter turn: a right angle, 90
degrees. Quarter turns: how many of them an angle is, none to three."
Used by: `Angle::quarter_turns`, `QuarterTurns`; modules `quarter_turn`, `skew`.

### range
1. The numbers a type may hold, from its smallest to its largest: `LengthRange`, "out of
   range", "brought into range". Not yet defined: proposed "Range: the numbers a type may
   hold, from its smallest to its largest. Its limits are those two."

No conflict: one meaning (see "limits").
Used by: 37 items: every operation that can refuse with a `*Range` refusal, `Refusal` and its
variants, `Angle` operations that bring a count into range.

### ratio
1. Not yet defined as a word: guide s2 uses "scale ratio" (Level) and "a ratio's top and
   bottom" (Turning over). Proposed "Ratio: an exact top over a bottom, in lowest terms, used
   as a scale or as a measure."

No conflict: one meaning. (`Fraction` is the same shape on a larger limit: see "fraction".)
Used by: `Ratio` and its 8 methods, every `scale` and `scale_to_...`, `Decimal::to_ratio`; 19 items.

### refusal
1. The program declining to do something, with the reason given. Guide s2.

No conflict. In Numbers a refusal carries its fixed name and no data.
Used by: `Refusal`, `Refusal::name`, and about 30 items whose comment says "refused" or names
a refusal.

### result
1. The rounded number a named rounding gives. Guide s2 (Lost: "the result minus the exact
   value"); `Rounded::result`.
2. What any operation gives: "declined to give a result". Plain English.

No conflict: 2 is the plain word; it can be read as Rust's `Result`.
Used by: `Rounded`, `Rounded::result`, `Rounded::lost`, `Refusal`.

### rounding
1. A direction together with a cause, as a thing handed to an operation (`Rounding`). Guide s2.
2. The act of rounding. Plain English.
3. `Rounded`: what a named rounding hands back.

No conflict: act, argument and answer.
Used by: 34 items: the 18 named roundings, `Direction`, `Cause`, `Rounding`, `Mark`, `ExactLoss`,
`Loss`, `Rounded` and its accessors, modules `rounding`, `unrounded`.

### saturating
1. Not yet defined: proposed "Saturating: stopping at the largest or smallest number of a type
   instead of failing." The comments say "never stops at a limit" for the same thing.

No conflict: one meaning, two words (finding C16).
Used by: no public item. It is in private bodies only.

### scale
1. Noun: an exact ratio ("a scale is an exact ratio", guide N4). "Scale ratio" in section 2.
2. Verb: multiply by a ratio (`scale`, `scale_to_...`).
3. `Cause::Scale`: a rounding of a size or an offset times a scale ratio, staying on its own page.

No conflict: noun, verb and a cause. A `scale` call may carry any cause, not only `Scale`.
Used by: `Length::scale`, `scale_to_child_steps`; `ChildSteps::scale`, `scale_to_length`;
`UnroundedLength::scale`, `scale_to_child_steps`; `UnroundedChildSteps::scale`,
`scale_to_length`; `Cause::Scale`, `Rounding`; 18 items.

### seal
1. A fingerprint of a record, chained to the record before it. Guide s2.
2. "Compare and seal as equal" (module `angle`): used for any value, not a record.

No conflict, but 2 is looser than 1.
Used by: module `angle`.

### shape work
1. The part that does strict-double geometry. Guide s2.

No conflict: one meaning.
Used by: `Angle::quarter_turns` ("shape work's"), module `quarter_turn`.

### size
1. How far a number is from zero, ignoring its sign: "past 2^127 - 1 in size". Not yet
   defined.
2. How big an object is: "a size or an offset" (`Cause::Scale`). Not defined.
3. How much slant: "a slant has no finite size" (module `skew`).
4. The private field `size` of `bits`: the magnitude of a numerator.

CONFLICT risk between 1 and 2 in one crate. Propose "absolute value" for 1.
Used by: `Ratio::new`, `Decimal::to_ratio`, `UnroundedLength` with `plus`, `scale`,
`scale_to_child_steps`, `UnroundedChildSteps` with `plus`, `scale`, `scale_to_length`
(meaning 1); `Cause::Scale` (2); module `skew` (3); 11 items.

### skew
1. The slant. Guide s2 (Transform). In Numbers: a whole number of nanodegrees, strictly
   between -90 and +90 degrees.

No conflict: one meaning.
Used by: `Skew` and its 3 methods, `Decimal::to_skew`, `double::skew_from_bits`,
`NANODEGREES_PER_DEGREE`; 7 items.

### step
1. One step of whatever a whole number counts: a unit, a child step, a nanodegree, or one of a
   decimal's last place. Guide s2.
2. One calculation in the code: "a checked step fails", "no step here passes 2^103", "a step
   that cannot be taken" (private files). Not defined.
3. A step of the build: "build step 2" (module `lib`).

CONFLICT risk between 1 and 2: one comment of `fraction` uses both in three lines. Propose
"checked calculation" for 2.
Used by: meaning 1: 31 items, among them `Mark`, `ExactLoss`, `Loss`, `Rounded`,
`Rounded::result`, `ChildSteps`, `UnroundedChildSteps` and their methods, the three
`CHILD_STEPS_PER_` constants, `Decimal::multiply_to_places`, `to_places`, `divide`. Meaning 3:
module `lib`.

### top
1. Not yet defined: proposed "The number above the line of a fraction or a ratio. It carries
   the sign."
2. The outermost level: "rounded once, at the top", "rounds at the top" (module `unrounded`;
   guide N7). Not defined.
3. The highest bit: "the top bit, which holds the sign" (private `bits`).

CONFLICT: 1 against 2 in `unrounded`, whose own doc also says "its top and bottom".
Used by: meaning 1: 22 items: `Ratio`, `Ratio::top`, `plus`, `turn_over`, `ExactLoss`,
`ExactLoss::top`, `UnroundedLength` and `UnroundedChildSteps` with their `plus`, `scale`,
`scale_to_...`, `Length::scale`, `ChildSteps::scale`. Meaning 2: module `unrounded`.

### too fine
1. A loss too fine to state as a fraction: its bottom, in lowest terms, would pass 2^127 - 1.
   Guide s2 (Mark).
2. A product too near zero to write as a fraction of 128 bits: the private `Exact::TooFine`.

No conflict: same limit, applied to a value in 2 and to a loss in 1.
Used by: `Mark`, `Loss`.

### turn
1. Rotate by quarter turns: `QuarterTurns::turn_lengths` and its three siblings.
2. A rotation as an amount: "equal turns compare and seal as equal" (module `angle`).
3. Swap a ratio's top and bottom: "turn the ratio over" (guide s2, Turning over).

No conflict: three kinds of thing (act, amount, swap), but `QuarterTurns::turn_*` and
`Ratio::turn_over` sit side by side in speech.
Used by: `QuarterTurns` and its 4 methods, `Angle::quarter_turns`, `Ratio::turn_over`; with
"whole turn", 8 items.

### turning over
1. Swapping a ratio's top and bottom. Guide s2.

No conflict: one meaning.
Used by: `Ratio::turn_over`; and "to divide, turn the ratio over first" in `Length::scale`,
`ChildSteps::scale`, `UnroundedLength::scale`, `UnroundedChildSteps::scale`.

### typed
1. Not yet defined: proposed "Typed: entered by the author as a number, such as 12.5 millimetres."
   Section 2 uses "something typed" in Measure without defining it.

No conflict: one meaning.
Used by: `Cause::Typed`, `Decimal::to_length`, `to_child_steps`, `to_angle`, `to_skew`; module
`measure`.

### unit
1. The grid step: 50,800 to the point. Guide s2.

No conflict inside the guide. The ordinary "unit of measurement" (millimetre, inch) is a
different thing; the code avoids it by writing "one of what was typed" (finding U5).
Used by: `Length` and its methods, `UnroundedLength`, `ChildSteps::scale_to_length`,
`to_length`, `Decimal::to_length`, `double::length_from_bits`, the three `UNITS_PER_` constants;
19 items.

### unit grid
1. Not yet defined: proposed "Unit grid: the grid whose step is the unit."

No conflict: one meaning.
Used by: `UnroundedLength`, `UnroundedLength::scale`, `round`,
`UnroundedChildSteps::scale_to_length`, `QuarterTurns::turn_unrounded_lengths`; module `length`.

### unrounded count
1. A point's exact place on one grid, held as a fraction of that grid's steps until it is
   rounded. It is a working value and is never stored. Guide s2.

No conflict, but it is not a count: it is a fraction (see "count").
Used by: `UnroundedLength`, `UnroundedChildSteps` and their 12 methods, `Refusal::UnroundedRange`,
`QuarterTurns::turn_unrounded_lengths`, `turn_unrounded_child_steps`; 9 items name it.

### up
1. The direction toward plus infinity. Same status as "down".
2. To the coarser grid: "goes up to units" (`ChildSteps::scale_to_length`, `to_length`).
3. "Up to" as plain English: "from 0 up to a whole turn".

CONFLICT: 1 against 2, as for "down".
Used by: `Direction::Up`, `Decimal::to_skew` (1); `ChildSteps::scale_to_length`,
`ChildSteps::to_length` (2); module `unrounded`.

### value
1. A named, typed piece of data in the document; a formula works one out; a live value is fed
   from outside. Guide s2 (The document).
2. In Numbers, loosely: a number's worth ("loss of value", "the exact value"); a decimal's
   digits and places ("1.2 are different values"); anything returned ("a returned value").
   Not defined.

CONFLICT: the guide's "value" is a datum of the document; Numbers uses the word for numbers.
Used by (meaning 2): `Decimal::to_places`, `Mark`, `ExactLoss`, `ExactLoss::top`,
`Rounded::lost`, modules `decimal`, `length`, `refusal`, `rounding`, `lib`.

### walk
1. Not yet defined: proposed "Walk: carrying one point up through the levels of nested pages,
   one level at a time, from the deepest to the outermost." Guide N7 uses it.

No conflict: one meaning in Numbers. (Guide X1 uses "walks" for a test; another kind.)
Used by: `Cause::WorkingLimit`; module `unrounded`.

### whole number
1. Not yet defined: proposed "Whole number: a number with no fraction part. It may be below
   zero, or zero."

No conflict: one meaning. Constructors `Ratio::whole` and `Fraction::whole` build from one.
Used by: about 25 items, among them `Length`, `ChildSteps`, `Angle`, `Skew`, `Mark`, `Rounded`,
`Rounded::result`, `Decimal::multiply_to_places`, `UnroundedLength::round`.

### whole turn
1. Not yet defined: proposed "Whole turn: 360 degrees." Guide N5 uses "whole turns".

No conflict: one meaning ("by whole turns" means by adding or taking away 360 degrees).
Used by: `Angle::new_by_whole_turns`, `Angle::plus`, `minus`, `Decimal::to_angle`,
`double::angle_from_bits`, module `angle`; 6 items.

### wide
1. Not yet defined: proposed "Wide number: a whole number held in 128 bits, used in the middle
   of a calculation and never kept." Appears only in private names (`from_wide`,
   `wide_product`).

No conflict: one meaning. It is today written "working value", which clashes (see "working
value").
Used by: no public item.

### working
1. The calculation done in 128 bits: "the working fits", "worked in whole numbers". Guide N2,
   N7; not section 2. Not yet defined: proposed.
2. The private module `working` and its helpers.
3. In `Cause::WorkingLimit`: the working that no longer fits the limit of 2^127 - 1.

No conflict: one thing, named three ways of speaking.
Used by: `Cause::WorkingLimit`, `Refusal::UnroundedRange` (its text), `UnroundedLength::
scale_to_child_steps`, `UnroundedChildSteps::scale_to_length`, `Direction`, `ExactLoss`;
modules `decimal`, `double`, `rounding`, `unrounded`.

### working value
1. An unrounded count: "a working value and is never stored". Guide s2. The text of
   `Refusal::UnroundedRange` uses it this way.
2. A 128-bit number used in multiplying and dividing. Guide N2 ("128-bit working values").
3. Any 128-bit number to be checked into a type: "makes a length from a working value"
   (private `from_wide`), "the working value as a count".
4. One calculation: "one working value, never two" (private `grid`); "in the same working value"
   (`UnroundedLength::scale_to_child_steps`, `UnroundedChildSteps::scale_to_length`).

CONFLICT: four meanings, 1 and 2 both in the guide. Proposed: keep 1; use "wide number" for 2
and 3, and "calculation" for 4.
Used by: `UnroundedLength::scale_to_child_steps`, `UnroundedChildSteps::scale_to_length`,
`Refusal::UnroundedRange`; modules `decimal`, `unrounded`, `length`.

### wrap-around
1. A number that passes a limit and comes back at the other end. It is refused instead. Guide
   N7 writes "wrap-around"; module `length` writes "wrap-round". Not yet defined: proposed
   "Wrap-around: passing a limit and coming back at the other end. Numbers refuses instead."

No conflict: one meaning, two spellings.
Used by: module `length`.

---

## Defined in section 2, not used by Numbers

Strict doubles, free doubles, transform, six parameters, matrix, baking, outer box, and every
word of the other blocks of section 2.

## Word count

This pass holds 80 words.
