# Numbers: wording the guide would need

**Redrafted 2026-12-10 by the brief writer, with draft 3 of the brief. Proposed; not ruled,
except where a ruling of 2026-12-10 is quoted. This file changes nothing in the guide.**

The owner asked on 2026-12-04 for the guide's gaps found by the Numbers brief to be drafted
as wording he can rule on together with the brief, and the lead drafted this file that day.
On 2026-12-10 he ruled on decisions 9, 14 and 17 and asked for draft 3 ("Yes, write draft
3"). This redraft matches those rulings and adds what draft 3 newly proposes. The brief
writer may not edit the guide, so decision 15 of `NUMBERS_BRIEF.md` points here.

Each change says where it goes, what the guide says now, what it would say, and which
decision of the brief it waits on. If he rules a decision another way, its wording here is
redrafted before it goes in. "Now" is the guide as it stood on 2026-12-10, after the lead
wrote the three rulings into N7.

## Already in the guide

The lead wrote these into N7 on 2026-12-10, and nothing here repeats them: the count of
1,000 child steps to the unit (decision 17); the rule that a point is rounded once, at the
top, wherever the working fits (decision 9); and the debt the owner flagged with the count.

## Changes that follow a decision

**1. N1, how far a length reaches (decision 2).** N1 is ruled, so this needs his word.

- Now: "A length is a whole number of units, held in 64 bits."
- Proposed: "A length is a whole number of units from -(2^53 - 1) to 2^53 - 1, held in 64
  bits. Every length, and the unit on either side of it, is then a double of its own as a
  count of units. A length outside that range is a refusal."
- Draft 2's wording said every length "passes to shape work and to drawing as a double with
  nothing lost". That is true of the count alone, and it is as true at 2^53. It promises
  nothing once the double is multiplied or divided.
- If he picks plus or minus 2^53: "from -2^53 to 2^53", and the second sentence reads "Every
  length is then a double of its own as a count of units."

**2. N4, the exact limits of a ratio (decision 3).** N4 and open ruling 1 are ruled, so this
needs his word.

- Now: "with a signed 64-bit top and a positive 64-bit bottom"
- Proposed: "with a top from -(2^63 - 1) to 2^63 - 1 and a bottom from 1 to 2^63 - 1, so
  changing a ratio's sign always fits and turning it over is refused for zero alone"
- Section 24, item 1, says a ratio's limits "are as written in N4". It would gain the date
  on which N4 was narrowed, so the two do not differ.

**3. N3, what a named rounding hands back (decisions 4, 5, 6 and 20).**

- Now: "There is no default rounding. Every rounding is a named rounding."
- Proposed, added after it: "The directions are nearest, down and up. Nearest sends an exact
  half away from zero. A distance measured from an origin is rounded first, and the origin
  is added after. A named rounding hands back the result, what was lost as an exact fraction
  of one step, and its cause, which is one of a fixed list kept in Numbers. A loss from a
  double that is too fine to state as a fraction is handed back as a mark, which says which
  side of the exact value the result lies on (ruled 2026-12-10) and whether the loss is
  almost nothing or almost a whole step."
- The last clause, "and whether ... a whole step", is decision 20 and is proposed. Without
  it the sentence is the ruling alone.
- Section 2, "Named rounding", would change to match: "a rounding that states its direction
  and its cause and hands back what was lost, as an exact fraction of one step or, from a
  double alone, a mark."

**4. N5, the ranges of an angle and a skew (decisions 12, 13 and 16).**

- Now: "An angle or a skew is a whole number of nanodegrees, on every object that can be
  transformed."
- Proposed, added after it: "An angle runs from -180 degrees inclusive to +180 degrees
  exclusive. A sum, or a rounded angle, comes back into that range by whole turns and is
  never refused; a rounded angle's loss is counted before it does. A skew lies strictly
  between -90 and +90 degrees, and a rounded skew outside that is a refusal. An angle and a
  skew are different types."

**5. N7, the child grid (decisions 8, 10, 11, 18 and 19).**

- Now: "A child page may use a finer grid of 1,000 steps to the unit. Each level keeps its
  numbers on its own grid, so depth never makes a number larger. A point is rounded to the
  parent's grid only when it is needed there, by a named rounding. A number that will not
  fit is a refusal, never a wrap-around." Below it, the two rulings and the debt.
- Proposed, for those four sentences: "A child page may use the child grid, which has 1,000
  child steps to the unit; there is no other finer grid, at any depth. A count of child
  steps is its own type and is never mixed with a length. Each level keeps its numbers on
  its own grid, so depth never makes a stored number larger. A scale and a change of grid at
  one level are one named rounding, never two. A number that will not fit is a refusal,
  never a wrap-around. Nesting deeper than two levels is first proved at step 9."
- Proposed, added to the ruling on levels: "The working fits while the point's exact place,
  as a fraction in lowest terms, has a top and a bottom of at most 2^127 - 1. Where it does
  not, the point is rounded to nearest at that level, by a named rounding whose cause says
  so, and is carried on exactly from there. A point asked for down or up is refused
  instead." The first sentence is decision 18; the rest is decision 19.
- "So depth never makes a number larger" needs the word "stored" once decision 9 is ruled
  as it is: the working value does grow with depth, up to that limit.

**6. N8, new, for decimals (decision 1).**

- Proposed: "N8. A decimal is a whole number of at most 18 digits with a count of decimal
  places from 0 to 18, so 1.20 and 1.2 are different values. Adding and subtracting are
  exact and carry the larger count of places. Multiplying is exact and carries the sum of
  the two counts, or it takes a count of places from the caller and is a named rounding of
  the exact product. Dividing, or going to fewer places, takes the count from the caller and
  is a named rounding. A result that will not fit is a refusal."
- New in this redraft: the second kind of multiplying. The brief's Dec 4 always had it; the
  rule did not, and a builder working from the rule alone could have left it out.

**7. The home of the rounding from a double (decision 14, ruled 2026-12-10).** G1 lets a
double reach a record "only through one named rounding", but names no part as its home.

- Proposed, added to G1: "That rounding lives in Numbers. A double reaches it as its raw 64
  bits, a whole number, so no double type enters the part. No other part turns a double into
  a whole number." The middle sentence is the ruling.
- The Numbers row of the parts table keeps "Whole" in its Numbers column. Draft 2 would have
  had to change it; the ruling means it does not.
- Section 9, under the table. Now: "Any part may also use the plain types of Numbers and
  Document." Proposed: "Any part may also use the plain types of Numbers and Document,
  together with the operations of those types that read and change no document." The window
  and the importers call the rounding from a double directly, and this is what lets them.
- The code standard's lint against casting a double to a whole number covers the core only
  today. It would cover every crate. That is a change to the standard, drafted when he rules.

**8. I5, which grid an imported number is rounded to (decisions 14 and 17).** The second
opinion found that I5 and I12 pull apart: I5 rounds each position "to the nearest unit", and
I12 gives a fine drawing the child grid. Rounding to a unit on the way in loses the detail
I12 is there to keep.

- Now: "Each position and size is rounded once by the importer, to the nearest unit, by a
  named rounding. That loses at most half a unit per number, about 3.5 nanometres."
- Proposed: "Each position and size is rounded once by the importer, to the nearest step of
  the grid it lands on, by a named rounding (N3). That loses at most half a unit per number,
  about 3.5 nanometres, or half a child step on a child page (I12)."

**9. The flip in the section 6 table (decision 7).** The table stores a flip in the "Angle",
but the six parameters of T1 have no flip mark, so a flip can only be a scale ratio with a
negative top. This stands only if 7b is ruled as recommended. Under its other choice, a
mirror mark, T1 itself changes, by a seventh stored thing.

- Now, one row: "Right angle, half turn, flip | Angle | Whole numbers; exact"
- Proposed, two rows: "Right angle, half turn | Angle | Whole numbers; exact" and
  "Flip | A scale ratio with a negative top | Whole numbers; exact"
- N6 would gain: "A flip is a scale ratio with a negative top, and a pure flip is exact. A
  positive angle turns the first axis toward the second."
- Left for the Document brief: a mirror and a half turn together equal the other mirror, so
  one placement has two spellings; and a flip made at zero size is not held, as zero has no
  sign. I9 fixes one result for importers only.

## Gaps that stand whatever is decided

**10. The Numbers row of the parts table, section 9.** It leaves out what N5 and N7 put in
the part.

- Now: "Lengths, ratios, decimals, angles, named rounding"
- Proposed: "Lengths, ratios, decimals, angles and skews, the child grid, named rounding"

**11. Two smaller wordings.**

- T7 says "rounded outward". Outward is two directions: down on the low edges and up on the
  high ones. Proposed: "rounded outward, down on its low edges and up on its high ones".
- H14 says "Numbers uses no outside code" and does not say whether that covers the part's
  tests. The brief reads it as yes. Proposed: "Numbers uses no outside code, in its tests
  too."

## Words for section 2

H10 asks that a new term goes into section 2 before an interface is named, so these go in
before the planner starts. Each is used in the brief as defined here.

- **Child grid:** the one finer grid a child page may use. **Child step:** one step of it,
  1/1,000 of a unit.
- **Step:** one step of whatever a whole number counts: a unit, a child step, a nanodegree,
  or one of a decimal's last place.
- **Unrounded count:** a point's exact place on one grid, held as a fraction of that grid's
  steps until it is rounded. It is a working value and is never stored. (Decision 18.)
- **Level:** one child page set in its parent, with its scale ratio and its origin.
- **Local distance:** a place measured from its own origin, before the origin is added.
- **Digits, places:** the whole number of a decimal, and its count of decimal places.
- **Amount:** what a decimal is worth, whatever its places: 1.20 and 1.2 are one amount.
- **Lost:** what a named rounding took: the result minus the exact value.
- **Cause:** the caller's reason for a rounding, one of a fixed list.
- **Direction:** nearest, down or up.
- **Mark:** what stands for a loss too fine to state as a fraction. (Decisions 14 and 20.)
- **Measure:** the ratio of steps to one of something typed, such as 144,000 units to the
  millimetre.
- **Turning over:** swapping a ratio's top and bottom.
- **Flip:** a mirror in one axis. **First axis, second axis:** the two a page is measured
  along; a positive angle turns the first toward the second.

## Not drafted here

- **X8** ("never" checked against every item) cannot be met word for word for a claim over
  every length. The brief says what is done instead. Whether X8's wording changes is for the
  owner when he rules on section 20, not for this part alone.
- **Decimals too large for N8,** such as 6.02 x 10^23, and formulas sent out as script
  (E6): both belong to the Document brief and open ruling 7.
- **The camera row of the section 6 table.** "Camera subtracted in whole numbers first"
  needs a difference wider than a length, since two lengths in range can differ by twice
  the range. The brief flags it in its section 7 for the window's brief (step 10).
- **Sharing a length among parts, and an amount of ink or opacity.** Neither is built at
  step 1 and neither needs guide wording yet. The brief's section 7 records the contract
  for each, for the placement work and paint briefs.
