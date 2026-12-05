# Numbers: look-backs for the seers

**Proposed 2026-12-04 by the brief writer. Approved by the owner on 2026-12-04, all four
cards ("Yes, all four").**

The owner asked on 2026-12-04 for step 1, the Numbers part, to start with the questions for
the seers (guide section 25, item 3). The brief writer asks them because the Numbers brief
must say what the old numbers did and where they went wrong, and the brief writer may not
read old code to find out (A2). No seer starts until the owner approves this list (A3). Each
answer is then written into the brief, so it is never asked twice (A5).

## How every card answers

- It says what the old system did, the numbers, the trap it fell into and the test that
  caught it (A4). It reports facts and gives no advice on the new design; the guide decides.
- Where the old code, tests and notes hold no answer, it says "not found" and where the seer
  looked. It never guesses. Each number is marked as read from code, a test or a note.
- A question about a limit has four possible answers, and the card says which: the number
  wrapped round, stopped at the limit, caused a panic, or came back as an error.

## Card A: the old `Length`, `Fraction` and `Rounding`

- **L1.** What was the old `Length`'s grid step, as a count to one point, and in what
  whole-number type was it held: how many bits, signed or not? *Feeds N1.*
- **L2.** At its largest and smallest values, what did `Length` do on add, subtract, negate
  and absolute value? *Feeds N1, N7, H7.*
- **L3.** When a `Length` was multiplied or divided, by a whole number or by a `Fraction`,
  how many bits wide was the working value, and what happened to a result too large for a
  `Length`? *Feeds N2, N4.*
- **L4.** How many bits were a `Fraction`'s top and bottom, which carried the sign, how was
  zero stored, and what happened when a bottom of zero was asked for? *Feeds N4.*
- **L5.** Was a `Fraction` always in lowest terms? If so, when were common factors cancelled:
  when it was made, after each operation, before multiplying, or only on request? Could code
  outside the type set its top and bottom directly? *Feeds N4, G1.*
- **L6.** Which operations did `Fraction` offer, and for each, what happened when the exact
  result's top or bottom did not fit: an error, a nearby fraction, a wrap-around or a panic?
  *Feeds N2, N4.*
- **L7.** Which rounding directions did `Rounding` offer, by name? What did each give for a
  value exactly halfway between two whole numbers, and for a negative one? *Feeds N3, I5, T7.*
- **L8.** Did a rounding hand back what was lost, or state its cause? In what form?
  *Feeds N3, T4, T5, I2.*
- **L9.** List every place where a number was rounded without the caller naming a direction:
  a default direction, a dividing operator, a conversion, a convenience function. Which
  direction did each use? *Feeds N3, H5.*
- **L10.** Which conversions existed between `Length` or `Fraction` and other number types,
  doubles included, and which could lose value without saying so? *Feeds H5, G1, I5, I6.*
- **L11.** Did `Length`, `Fraction` or `Rounding` use doubles anywhere inside their own
  arithmetic? Where, and for what? *Feeds F1, H3.*
- **L12.** Which faults do the old tests and notes trace to these three types? For each: the
  numbers that showed it, the trap, and the test that caught it, or that none did.
  *Feeds N1 to N4, X6.*
- **L13.** Does any old test or note show a repeated operation, such as scaling up and back,
  ending away from where it began? After how many repeats, and how far off?
  *Feeds X10, T2, T6.*
- **L14.** What were the largest `Length`, and the largest `Fraction` top and bottom, seen in
  the old tests and fixtures, and how near did each come to its limit? *Feeds N1, N4.*

**Must not hold:** any line of old code. A type or a test is named and described in words.
**Numbers as:** exact whole numbers with their bit width, never "about"; lengths in the old
grid step and also in units (50,800 to the point) if the two differ.

## Card B: the nesting prototype

- **L15.** What grid did a child page use? Was 1,024 steps to one parent step the only
  choice, was it fixed or chosen for each child, and what reason do the notes give for
  1,024? *Feeds N7.*
- **L16.** Did a child of a child get a grid finer again by 1,024? Was each level's fineness
  stored with that level or worked out from its depth? *Feeds N7, T3, D3.*
- **L17.** In what type and width was a child's position held on its own grid, and what was
  the largest child, measured in parent steps, that fitted? *Feeds N1, N7.*
- **L18.** How was a point carried from a child's grid to its parent's: the steps in order,
  the width of the working value, the rounding direction, and whether the loss was handed
  back? *Feeds N2, N3, N7.*
- **L19.** How was a point carried the other way, from parent to child, and was that exact?
  Did any test check each direction alone, not only there and back? *Feeds N7, X9.*
- **L20.** Through several levels, was a point rounded once at each level or once in all? In
  the worst case measured, how far from the exact answer did it land, at what depth?
  *Feeds N7, T2, X10.*
- **L21.** What was the deepest nesting tried, did any stored number grow with depth, and at
  what depth, if any, did something fail? *Feeds N7, D3.*
- **L22.** When a number did not fit, what did the prototype do? Give the numbers of any
  wrap-around that was seen. *Feeds N7, H7, R10.*
- **L23.** When a child had a scale as well as a finer grid, in what order were the two
  applied, and how many roundings did one point pass through? *Feeds N4, N7, I12.*
- **L24.** Could a number on a child's grid be added to, or compared with, a number on the
  parent's grid by mistake, or did the types keep them apart? Name any fault that came from
  mixing them. *Feeds N7, H5.*
- **L25.** Did the prototype use doubles anywhere in its nesting arithmetic? Where?
  *Feeds F1, G1.*
- **L26.** Which tests did the prototype have, what did each catch, and which known faults
  did no test catch? *Feeds N7, X6.*

**Must not hold:** any line of the prototype's code. It says which copy of the prototype was
read and whether that copy was whole. **Numbers as:** limits as exact whole numbers; errors
as whole steps of a named grid (parent's or child's), each with the depth it was seen at.

**Follow-up, approved by the owner on 2026-12-04 ("Yes, ask Seer 1").** Card B's seer could
not find the prototype's two notes, the proposal and the R10 report. These go to the seer in
the old main repository, and are answered in `LESSON_NUMBERS_B2.md`.

- **L33.** What reason do the proposal and the report give for a child grid of 1,024 steps to
  one parent step? Was 1,024 meant as fixed, or as one choice among several, and were other
  values considered? *Feeds N7.*
- **L34.** What do the notes say about nesting deeper than one level: was a child of a child
  intended, was each level meant to be finer again, and what limit on depth or on the size
  of numbers do they state or measure? *Feeds N7, D3.*
- **L35.** What faults, risks or open questions about the prototype's numbers do the notes
  record, and which test or measurement goes with each? *Feeds N7, X6.*

## Card C: angles and skews

Why a third card: N5 and N6 are built in Numbers, and neither card above covers an angle.

- **L27.** In what type and unit did the old system store an object's angle and its skew?
  Were they whole numbers or doubles? *Feeds N5, G1, T1.*
- **L28.** What range did a stored angle keep, and what happened when a sum passed a full
  turn or fell below zero? *Feeds N5.*
- **L29.** Were right angles, half turns and flips worked in whole numbers, or through sine
  and cosine? Did four quarter turns bring every point back exactly? *Feeds N6, X10.*
- **L30.** Which faults do the old tests and notes trace to angles or skews: the numbers, the
  trap, and the test that caught each? *Feeds N5, N6, X6.*

**Must not hold:** any line of old code. **Numbers as:** angles in the old unit and also in
nanodegrees; drift as a whole number of units of length.

## Card D: decimals

Why a fourth card: section 9 puts decimals in Numbers and C3 computes with them, but section
4 has no rule for them, so the brief has nothing else to go on.

- **L31.** Did the old system have a number with a fixed count of decimal places? How was it
  held, and did it keep 1.20 distinct from 1.2? *Feeds section 2 (Decimal), C2.*
- **L32.** If it did: how many places did the results of add, multiply and divide carry,
  where did it round and in which direction, and which faults were traced to it?
  *Feeds C3, N3.*

**Must not hold:** any line of old code. **Numbers as:** values written out with their
places, such as 1.20; counts of places as whole numbers.

## Considered and left out

- **Timings of the old arithmetic.** B3 and P5 trust no timing from the old machine.
- **How the old save file wrote a number.** R11 (open 14). A Record look-back, at step 3.
- **Old matrices, and how exact sine and cosine were.** Shape work (step 7) and I7 to I9.
- **How the prototype placed or drew a child page.** Placement work, step 9. Card B asks
  only for its numbers.
- **How a drag was rounded on release.** L7 and L8 cover T4's rounding. The drag is step 10.
- **Which tests the new part should have, and what its types should look like.** The guide,
  the brief and the case writer decide. A seer reports what was, not what should be.
