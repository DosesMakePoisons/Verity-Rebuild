# Numbers: wording the guide would need

**Drafted 2026-12-04 by the lead. Proposed; not ruled. The guide itself is unchanged.**

The owner asked on 2026-12-04 for the guide's gaps found by the Numbers brief to be drafted
as wording he can rule on together with the brief. The brief writer may not edit the guide,
so decision 15 of `NUMBERS_BRIEF.md` points here. Each change below says where it goes,
what the guide says now, what it would say, and which decision of the brief it waits on.
If he rules a decision another way, its wording here is redrafted before it goes in.

Changes 1 to 6 follow from decisions. Changes 7 to 9 are gaps that stand whatever he
decides.

## Where draft 2 of the brief has moved on (added 2026-12-05)

The wording below was drafted against draft 1. Draft 2 added decisions 16 and 17 and
changed 7 and 14. Until he rules, read the changes with these notes; each is redrafted
once its decision is ruled.

- **Change 3** says a rounding hands back the loss as an exact fraction. If decision 14 is
  yes as now drafted, one case differs: a loss from a double that is too fine to hold is
  marked "too fine to state". N3 and section 2 would say so.
- **Change 4** would also carry decision 16: a rounded angle comes back into range by whole
  turns and is never refused; a rounded skew out of range is refused.
- **Change 5** now waits on decision 17 as well. If he picks 1,000 child steps to the unit,
  N7 and "child step" read 1,000 and 1/1,000.
- **Change 6,** the flip, no longer stands whatever is decided. Decision 7 now offers the
  old engine's mirror mark as the other choice, and a mark would change T1 itself by
  adding a seventh stored thing.
- **Change 8** would also change the "Whole" cell of the Numbers row in section 9, and say
  whether "the plain types of Numbers" includes their operations, since the window and the
  importers would call Numbers directly.
- **Section 2** would gain more than "child step". The brief's "Words" paragraph lists the
  rest: child grid, step, digits, places, amount, lost, cause, direction, measure, turning
  over, flip, first and second axis.

## Changes that follow a decision

**1. N1, how far a length reaches (decision 2).** N1 is ruled, so this needs his word.

- Now: "A length is a whole number of units, held in 64 bits."
- Proposed: "A length is a whole number of units from -(2^53 - 1) to 2^53 - 1, held in 64
  bits, so every length passes to shape work and to drawing as a double with nothing lost.
  A length outside that range is a refusal."

**2. N4, the exact limits of a ratio (decision 3).** N4 is ruled, so this needs his word.

- Now: "with a signed 64-bit top and a positive 64-bit bottom"
- Proposed: "with a top from -(2^63 - 1) to 2^63 - 1 and a bottom from 1 to 2^63 - 1, so
  changing a ratio's sign or turning it over always fits"

**3. N3, what a named rounding hands back (decisions 4, 5 and 6).**

- Now: "There is no default rounding. Every rounding is a named rounding."
- Proposed, added after it: "The directions are nearest, down and up. Nearest sends an exact
  half away from zero. A named rounding hands back the result, what was lost as an exact
  fraction of one step, and its cause, which is one of a fixed list kept in Numbers."
- Section 2, "Named rounding", would change to match: "a rounding that states its direction
  and its cause and hands back what was lost, as an exact fraction of one step."

**4. N5, the ranges of an angle and a skew (decisions 12 and 13).**

- Now: "An angle or a skew is a whole number of nanodegrees, on every object that can be
  transformed."
- Proposed, added after it: "An angle runs from -180 degrees inclusive to +180 degrees
  exclusive, and a sum comes back into that range by whole turns. A skew lies strictly
  between -90 and +90 degrees. An angle and a skew are different types."

**5. N7, the child grid (decisions 8 to 11), and a new N8 for decimals (decision 1).**

- N7 now: "A child page may use a finer grid of 1,024 steps to the unit. Each level keeps
  its numbers on its own grid, so depth never makes a number larger. A point is rounded to
  the parent's grid only when it is needed there, by a named rounding. A number that will
  not fit is a refusal, never a wrap-around."
- N7 proposed: "A child page may use the child grid, which has 1,024 child steps to the
  unit; there is no other finer grid. A count of child steps is its own type and is never
  mixed with a length. Each level keeps its numbers on its own grid. A point goes up one
  level at a time, and each level crossed is one named rounding onto that parent's grid, so
  neither a stored number nor a working value grows with depth. A scale and a change of grid
  at one level are one named rounding, never two. A number that will not fit is a refusal,
  never a wrap-around. Nesting deeper than two levels is first proved at step 9."
- Section 2 would gain: "**Child step:** one step of the child grid, 1/1,024 of a unit."
- N8, new, as the brief words it: "A decimal is a whole number of at most 18 digits with a
  count of decimal places from 0 to 18, so 1.20 and 1.2 are different values. Adding and
  subtracting are exact and carry the larger count of places; multiplying is exact and
  carries the sum of the two counts. Dividing, or going to fewer places, takes the count
  from the caller and is a named rounding. A result that will not fit is a refusal."

## Gaps that stand whatever is decided

**6. The flip in the section 6 table (decision 7).** The table stores a flip in
the "Angle", but the six parameters of T1 have no flip mark, so a flip can only be a scale
ratio with a negative top.

- Now, one row: "Right angle, half turn, flip | Angle | Whole numbers; exact"
- Proposed, two rows: "Right angle, half turn | Angle | Whole numbers; exact" and
  "Flip | A scale ratio with a negative top | Whole numbers; exact"
- N6 would gain: "A flip is a scale ratio with a negative top. A positive angle turns the
  first axis toward the second."
- Left for the Document brief: a mirror and a half turn together equal the other mirror, so
  one placement has two spellings. I9 fixes one result for importers only.

**7. The Numbers row of the parts table, section 9.** It leaves out what N5 and N7 put in
the part.

- Now: "Lengths, ratios, decimals, angles, named rounding"
- Proposed: "Lengths, ratios, decimals, angles and skews, the child grid, named rounding"

**8. The home of the rounding from a double (decision 14).** G1 lets a double reach a
record "only through one named rounding", but no part is named as its home, and the
parts table calls Numbers "Whole".

- Proposed, added to G1 if decision 14 is yes: "That rounding lives in Numbers, which reads
  the double's bits and does no double arithmetic. No other part turns a double into a
  whole number."
- The code standard's lint against turning a double into a whole number covers the core
  only today. It would be widened to every crate but Numbers. That is a change to the
  standard, drafted when he rules.

**9. Three smaller wordings.**

- I5 says "to the nearest unit" and does not say where a half goes. With change 3 it needs
  no new words, only the reference: "by a named rounding (N3)".
- T7 says "rounded outward". Outward is two directions: down on the low edges and up on the
  high ones. Proposed: "rounded outward, down on its low edges and up on its high ones".
- H14 says "Numbers uses no outside code" and does not say whether that covers the part's
  tests. The brief reads it as yes. Proposed: "Numbers uses no outside code, in its tests
  too."

## Not drafted here

- **X8** ("never" checked against every item) cannot be met word for word for a claim over
  every length. The brief says what is done instead. Whether X8's wording changes is for the
  owner when he rules on section 20, not for this part alone.
- **Decimals too large for N8,** such as 6.02 x 10^23, and formulas sent out as script
  (E6): both belong to the Document brief and open ruling 7.
