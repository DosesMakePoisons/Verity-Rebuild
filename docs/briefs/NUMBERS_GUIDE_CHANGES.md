# Numbers: wording the guide still needs

**Redrafted 2026-12-10 by the brief writer, after the owner ruled on the Numbers brief. What
is listed under "Still proposed" is not ruled and waits on the owner. This file changes
nothing in the guide.**

The owner asked on 2026-12-04 for the guide's gaps found by the Numbers brief to be drafted
as wording he can rule on, and the lead drafted this file that day. On 2026-12-10 he ruled
on every decision of the brief, and the lead wrote those rulings into the guide the same
day. This redraft says what is now in the guide and what is left. The brief writer may not
edit the guide, so decision 15 of `NUMBERS_BRIEF.md` points here. The change numbers are
those of the earlier drafts of this file, so that older notes still find them.

## Already in the guide

Written in by the lead on 2026-12-10, each labelled there as ruled. Nothing here repeats
their wording; the guide is the place to read it.

- **Change 1, N1** (decision 2): a length runs from -(2^53 - 1) to 2^53 - 1.
- **Change 2, N4 and section 24, item 1** (decision 3): a ratio's top and bottom stop at
  2^63 - 1.
- **Change 3, N3 and "Named rounding" in section 2** (decisions 4, 5, 6 and 20): the three
  directions; halves away from zero; a distance rounded before its origin is added; what a
  named rounding hands back; and the mark, which says the side and the size.
- **Change 4, N5** (decisions 12, 13 and 16): the ranges of an angle and a skew, and what
  becomes of a rounded one out of range.
- **Change 5, N7** (decisions 8 to 11, 17, 18, 19 and 21): the one child grid of 1,000 child
  steps; child steps as their own type; one rounding at the top wherever the working fits;
  what "fits" means and when it is tested; what happens where it does not, for nearest and
  for down and up; and that only the place, with its origin added, must be a count. The debt
  the owner flagged with the count is noted there.
- **Change 6, N8** (decision 1): the rule for decimals, with both kinds of multiplying.
- **Change 7, its ruled part, G1** (decision 14): the rounding from a double lives in
  Numbers and takes the double's raw 64 bits.
- **Change 9, N6 and the table of section 6** (decision 7): a flip is a scale ratio with a
  negative top and has a row of its own; a positive angle turns the first axis toward the
  second.
- **The words for section 2:** child grid, child step, step, unrounded count, level, local
  distance, digits, places, amount, lost, cause, direction, mark, measure, turning over,
  flip, first axis and second axis.

Left for the Document brief by decision 7, and not a matter for the guide yet: a mirror and
a half turn together equal the other mirror, so one placement has two spellings; and a flip
made at zero size is not held, as zero has no sign. I9 fixes one result for importers only.

## Still proposed

None of these is ruled, and none is in the guide. Each waits on the owner. The brief does
not depend on any of them to be built: it says how it reads the guide as the guide stands.

**7. Three things that follow from the rounding from a double (decision 14).**

- G1. Now, ruled: "That rounding lives in Numbers. A double reaches it as its raw 64 bits, a
  whole number, so no double enters the part." Proposed, added after it: "No other part
  turns a double into a whole number."
- Section 9, under the table, which is itself proposed. Now: "Any part may also use the
  plain types of Numbers and Document." Proposed: "Any part may also use the plain types of
  Numbers and Document, together with the operations of those types that read and change no
  document." The window and the importers call the rounding from a double directly, not
  through the door, and this is what lets them.
- The code standard, which is not ruled. Its lint against casting a double to a whole number
  covers the core only today. It would cover every crate. The wording is drafted when he
  rules.

**8. I5, which grid an imported number is rounded to (decisions 14 and 17).** The second
opinion found that I5 and I12 pull apart: I5 rounds each position "to the nearest unit", and
I12 gives a fine drawing the child grid. Rounding to a unit on the way in loses the detail
I12 is there to keep. I5 is proposed in the guide.

- Now: "Each position and size is rounded once by the importer, to the nearest unit, by a
  named rounding. That loses at most half a unit per number, about 3.5 nanometres."
- Proposed: "Each position and size is rounded once by the importer, to the nearest step of
  the grid it lands on, by a named rounding (N3). That loses at most half a unit per number,
  about 3.5 nanometres, or half a child step on a child page (I12)."

**10. The Numbers row of the parts table, section 9.** It leaves out what N5 and N7 put in
the part. Section 9 is proposed in the guide.

- Now: "Lengths, ratios, decimals, angles, named rounding"
- Proposed: "Lengths, ratios, decimals, angles and skews, the child grid, named rounding"

**11. Two smaller wordings.**

- T7, proposed in the guide, says "rounded outward". Outward is two directions: down on the
  low edges and up on the high ones. Proposed: "rounded outward, down on its low edges and
  up on its high ones".
- H14, proposed in the guide, says "Numbers uses no outside code" and does not say whether
  that covers the part's tests. The brief reads it as yes. Proposed: "Numbers uses no
  outside code, in its tests too."

## Not drafted here

These also wait on the owner, or on another part's brief. No wording is offered for them.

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
