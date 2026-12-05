# Numbers: the brief for step 1

**Draft 2, 2026-12-04. Proposed; not ruled.** The owner asked for this brief on 2026-12-04 ("Yes,
draft it"), with a proposed rule for decimals in it, because Numbers is step 1 of the build order
and nothing is built before he rules. The planner, the case writer and two builders working apart
will build from this text alone. It waits for a second opinion from the other model family (W4),
then for his ruling. Whatever the guide has not already ruled is **proposed** here. Draft 2 answers
a blind read of draft 1; no label has moved, and section 8 lists the changes.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`; the roles and W1 to W4
are those of `docs/AGENT_ROSTER.md`. L1 to L35 are the look-backs in `NUMBERS_LOOKBACKS.md`,
answered by cards A, B, B2, C and D in `docs/lessons/`.

**Words.** A **child step** is one step of the **child grid**, a child page's finer grid (N7). These
other words are not in guide section 2 either and would go there first (H10); each is defined where
it is first used: step (Dec 7), digits and places (Dec 1), amount (Dec 2), lost (decision 4), cause
(decision 5), direction (decision 6), measure (Len 1), turning over (Rat 4), flip and the first and
second axis (decision 7). A quarter turn is the guide's right angle.

## 1. Decisions for the owner

Every item is **proposed**. Each gives the recommended answer, then the reason.

1. **A rule for decimals, new N8.** Add to guide section 4: "N8. A decimal is a whole number of at
   most 18 digits with a count of decimal places from 0 to 18, so 1.20 and 1.2 are different values.
   Adding and subtracting are exact and carry the larger count of places; multiplying is exact and
   carries the sum of the two counts. Dividing, or going to fewer places, takes the count from the
   caller and is a named rounding. A result that will not fit is a refusal." Reason: the guide's
   definition keeps 1.20 apart from 1.2 where the old type did not (L31), and 18 digits keeps every
   working value inside 128 bits (N2). Cost: 6.02 x 10^23 does not fit; a power of ten beside the
   decimal would be the Document brief's (C2).
2. **How far a length reaches (N1).** From -(2^53-1) to 2^53-1 units, about 62,550 km, held in 64
   bits; the same for child steps. Reason: a limit can be widened later without stranding a document
   but never narrowed, and every position then passes to shape work and to drawing as a double with
   nothing lost. **The guide and card A differ:** N1 says "64 bits"; the old length stopped at plus
   or minus 2^53 to fit a double (L1). The other choice is the full -(2^63-1) to 2^63-1. It reopens
   all of section 3: Chi 6's working value becomes 136 bits (63 + 63 + 10), so Gen 7 fails; every
   limit from Len 1 to Dbl 4 moves; and not every length fits a double.
3. **The exact limits of a ratio (N4, ruled).** Read N4 as a top from -(2^63-1) to 2^63-1 and a
   bottom from 1 to 2^63-1. Reason: without -2^63, and without bottoms above 2^63-1, changing a
   ratio's sign or turning it over always fits. This narrows a ruled rule, so it needs his word.
4. **The form of "what was lost" (N3).** The result minus the exact value, as an exact fraction of
   one step: a signed whole number over a positive one, in lowest terms, with nothing lost written
   0/1. Reason: the old loss was a double (L8), which cannot enter a record without a second
   rounding (G1) and cannot be worked out without double arithmetic (F1, H3).
5. **The form of the cause (N3).** The cause, the caller's reason for rounding, is one of a closed
   list in Numbers, each with a short fixed name; Rnd 5 proposes nine for step 1, one for each
   rounding the guide orders. A later part adds its own in its brief, by changing Numbers, which the
   map points out (M4). Reason: the old cause was any text the caller chose (L8); a closed list
   shows the owner every reason for rounding. Cost: none of the nine has a caller at step 1, which
   standard section 9 calls code for later. The other choice: start with `typed` and `scale`.
6. **Directions, and where halves go (N3).** Nearest, down (toward minus infinity) and up (toward
   plus infinity), and no others; nearest sends an exact half away from zero. Reason: I5 needs
   nearest, and T7's "outward" is down on low edges and up on high ones; half away from zero is what
   the old system and the prototype used (L7, L18), and it gives the same answer before and after a
   flip. Other choices for halves: toward plus infinity, or to the even neighbour.
7. **N6, still only proposed.** Accept it, with three points he may rule apart: (a) Numbers says
   whether an angle is exactly 0, 1, 2 or 3 quarter turns and turns two lengths by them exactly, and
   every other angle is shape work's; (b) a flip, a mirror in one axis, is a scale ratio with a
   negative top (N4), with no flip mark; (c) a positive angle turns the first axis toward the
   second, so (1, 0) goes to (0, 1); which way the second points on a page is the Document brief's.
   Reason: the newer of the old engines had exact quarter turns (L29), and a disagreement about
   direction was an old fault (L30). For (b) the other choice is the old way: two mirror marks on a
   picture, no negative size (L29, corrected). A mark is a seventh stored thing beside T1's six. A
   negative ratio has two spellings, as a flip with a half turn is the other flip; so have two
   marks, for the Document brief to settle. **The guide differs with itself:** the table in section
   6 stores a flip in the "Angle", but T1's six parameters can hold one only in a scale ratio.
8. **N7: is 1,024 fixed, or chosen per child?** Fixed, as one constant: a page is on the unit grid
   or on the child grid of 1,024 child steps to the unit, and a difference in size is the scale
   ratio's job (T1). A child of a child is on that same grid: depth gives no finer one, so detail
   finer than a child step is rounded at any depth (D3, I12). Reason: with one child grid the types
   can keep the two grids apart, and N7 and I12 both say "the finer grid"; the prototype's engine
   stored a grid per child (L15). Whether the constant is 1,024 or 1,000 is decision 17.
9. **N7: does "depth never makes a number larger" cover the working value?** Yes: a point goes up
   one level at a time, each level crossed is one named rounding onto that parent's own grid, and no
   working value passes 128 bits at any depth. Reason: it is N7 read word for word, and depth alone
   then never causes a refusal (D3). Cost: across two levels a point is rounded twice and can land
   one unit from where one rounding of the exact value would (Chi 8). The other choice is the
   prototype's: an exact fraction carried through every level and rounded once at the top (L18,
   L20), whose working value grows with each level until it must refuse.
10. **N7: do the types keep the grids apart?** Yes: a count of child steps is its own type, nothing
    adds it to or compares it with a length, and it reaches a length only by a named move between
    grids. Reason: the prototype's types did not (L24), and its one measured trap was a child's
    number rounded to the parent's grid too soon (L20, L35).
11. **N7: deeper nesting is untested.** Accept that step 1 proves one level and two, with Numbers
    alone, and that D3's "any depth" is first proved at step 9. Reason: the prototype ran one level
    only, was never reviewed, and measured no limit (L21, L34, L35).
12. **The range of a stored angle (N5).** From -180 degrees inclusive to +180 exclusive, which is
    -180,000,000,000 to 179,999,999,999 nanodegrees; a sum comes back into range by whole turns.
    Reason: each direction then has one spelling, so equal turns compare and seal as equal (G1), and
    it is the old range (L28). The other choice is 0 inclusive to 360 exclusive.
13. **Skew (N5).** Its own type, strictly between -90 and +90 degrees: -89,999,999,999 to
    89,999,999,999 nanodegrees. Reason: at a quarter turn a slant has no finite size (L30), and one
    type for the angle and the skew that sit side by side in T1 invites a swap (standard section 5).
    A tighter range, and which axis slants, are the Document brief's.
14. **A rounding from a double** (draft 1 said "a door", which the guide uses for another thing).
    Numbers holds the one place where a double becomes a whole number, built at step 1; it reads the
    double's bits and does no double arithmetic, so F1 and H3 hold if reading bits is not computing.
    Reason: G1 lets a double into a record only through one named rounding; the window (T4), the
    importers (I5) and shape work (T5, T7) all need one; old callers that rounded for themselves
    were a found trap (L9). A yes costs three things: a double enters the one part whose row in
    section 9 says "Whole", though none leaves (Gen 6); the window and the importers call Numbers
    directly, not through the door, which reads section 9's "plain types of Numbers" as types with
    their operations; and a loss too fine to hold is said to be so, not stated (Dbl 3). The other
    choice: no double in Numbers, and each rounds for itself. If yes, the standard should forbid
    turning a double into a whole number outside Numbers; today that lint covers the core only.
15. **A pointer, not a decision.** The guide wording that would follow these rulings is the lead's,
    in `docs/briefs/NUMBERS_GUIDE_CHANGES.md`, and is ruled on there.
16. **A rounded angle or skew out of range (Dec 7, Dbl 1).** An angle is rounded, its loss counted,
    and then brought into range by whole turns as a sum is (decision 12); it is never refused: a
    typed 180 degrees is stored as -180,000,000,000. A skew has no whole turns, so 90 degrees of
    skew is refused. Reason: the author who types or drags to a half turn gets one, and no caller
    brings an angle into range for itself before it rounds. The other choice: refuse, as the plain
    maker does (Ang 2) and the old one did (L28); 180 is then refused while 179.999999999 is taken.
17. **N7: 1,024 or 1,000 child steps to the unit?** Decision 8 argued it without asking.
    Recommended: 1,000, unless he knows a reason for 1,024 that the cards did not find (L15, L33).
    Reason: detail finer than a unit comes from drawings in decimal measures (I12). At 1,000 a
    nanometre is 144 child steps, 0.1 micrometre 14,400 and a thousandth of an inch 3,657,600; at
    1,024 they are 147.456, 14,745.6 and 3,745,382.4. The old main grid left 65,536 for 50,800 for
    this reason (L1; L12, fault 4). The other choice, 1,024, is N7's and the prototype's, and holds
    ten halvings of a unit where 1,000 holds three. Cost of 1,000: N7 is reworded, and every number
    here that rests on 1,024 is worked again.

## 2. What the part holds

**Holds** (section 9; N1 to N7; N8 as proposed): lengths; counts of child steps; ratios; decimals;
angles and skews; named rounding; and the part's one list of refusals (H7). **Uses** no other part
and no outside code (H8, H14), in its tests too, as this brief reads H14.

**Not in this part, and why:**

- Matrices, sine, cosine, curves, outer boxes, baking, and any angle that is not a quarter turn:
  shape work, in strict doubles (section 9, F2).
- The six parameters as one thing, points, boxes and pages: Document (T1). Numbers supplies each
  kind of number in them and nothing that joins them.
- Values, formulas, a value's unit, uncertainty and significant figures: Document (C1 to C4).
- Double arithmetic (F1, H3). Decision 14 would add one rounding that takes a double in and reads
  its bits without doing arithmetic on it. Nothing here hands a double out.
- Records, and how the save writes a number: Record (G4, E1). The walk through nested levels:
  placement work, step 9. Any cache or kept state (standard section 4).

## 3. The behaviour

Statements are numbered so a case can cite them. Names of types and operations are the planner's; a
new term goes into guide section 2 first (H10).

### 3.1 Every type

- **Gen 1.** Equal values are stored the same way: a ratio in lowest terms, an angle in range, no
  minus zero anywhere (G1). Decimals keep their places on purpose (Dec 2).
- **Gen 2.** A value is made only by a checked maker (standard section 4; L5).
- **Gen 3.** No operation wraps round, stops at a limit, panics, or hands back a nearby value
  unsaid. A result that will not fit is a refusal (N7, H7).
- **Gen 4.** A refusal is a returned value with a short fixed name for the limit met (R10, standard
  section 6). The name is published, so a change needs a ruling (standard section 9). The table
  gives every name at step 1, each proposed; no two types share a range name. Where two causes hold,
  the one higher in the table is named: 1 divided by 0 to 19 places is `divide_by_zero`.
- **Gen 5.** Anything that can lose value is a named rounding: the caller gives the direction and
  the cause every time. There is no default, no dividing sign, no short form (N3; L9).
- **Gen 6.** A plain whole number becomes one of these types, or comes back out, only by a named,
  checked step (H5). Nothing in the part hands out a double (L10).
- **Gen 7.** Every working value fits a signed 128-bit whole number (N2). No operation is refused
  because a working value is large: a refusal always means the result itself does not fit. The
  builder shows this for each operation. Where a working value would pass 128 bits, the sizes
  already show that the result cannot fit, before the value is formed (Dec 4 to Dec 6; Dbl 2).

| Name | Cause of refusal | Met in |
|---|---|---|
| `not_finite` | A double that is not a number, or is an infinity | Dbl 1 (decision 14) |
| `zero_bottom` | A ratio made with a bottom of zero | Rat 2 |
| `divide_by_zero` | Dividing by a zero ratio or a zero decimal | Rat 4; Len 5; Chi 6; Dec 6 |
| `ratio_range` | A ratio outside the limits of decision 3 | Rat 2; Rat 3; Rat 5 |
| `decimal_range` | A decimal above 18 digits or 18 places, made or asked for | Dec 1; Dec 3 to 6 |
| `length_range` | A length out of range | Len 2; Len 3; Len 5; Chi 6; Dec 7; Dbl 1 |
| `child_step_range` | A child-step count out of range | Chi 2; Chi 3; Chi 6; Dec 7; Dbl 1 |
| `angle_range` | An angle out of range | Ang 2 only (decision 16) |
| `skew_range` | A skew out of range | Skw 1; Dec 7; Dbl 1 |

### 3.2 Length (N1, N2)

- **Len 1.** A length is a whole number of units from -9,007,199,254,740,991 to
  9,007,199,254,740,991 (decision 2). The part names its measures, each the ratio of steps to one of
  something typed, with a bottom of 1: 50,800 units to the point, 3,657,600 to the inch, 144,000 to
  the millimetre; 1,024 times each for child steps; and 1,000,000,000 nanodegrees to the degree.
- **Len 2.** Made from a signed 64-bit whole number, or refused; its count reads back exactly (H5).
- **Len 3.** Add and subtract are exact. Out of range is a refusal: largest plus 1, smallest minus
  1, largest plus largest, largest minus smallest. Largest plus smallest is zero (L2).
- **Len 4.** Changing the sign is exact and never refused. Compare and equal go by count.
- **Len 5.** Times a ratio is a named rounding: the length times the top, formed in 128 bits,
  divided by the bottom (N2, N3, N4). With a bottom of 1, or times 0/1, nothing is lost. Dividing by
  a ratio is multiplying by it turned over (Rat 4), so dividing by 0/1 is `divide_by_zero`. The
  range is checked on the rounded result.
- **Len 6.** 1,000 mm at 1:50 is 144,000,000 units times 1/50: exactly 2,880,000 units, which is 20
  mm, nothing lost (I4). 100 units times 1/3 is 33, lost -1/3; 33 times 3/1 is 99, not 100. The part
  does not hide this; it is why undo never multiplies back (T6).
- **Len 7.** At the top: 9,007,199,254,740,991 times
  9,223,372,036,854,775,807/9,223,372,036,854,775,806 gives, down or nearest, the same length, lost
  -9,007,199,254,740,991/9,223,372,036,854,775,806. Up is a refusal.

### 3.3 Ratio (N4)

- **Rat 1.** Top and bottom are within the limits of decision 3. The sign is on the top, the bottom
  is above zero, the ratio is in lowest terms, and zero is 0/1.
- **Rat 2.** It is made from two signed 64-bit whole numbers. A bottom of zero is a refusal. A
  negative bottom gives its sign to the top. Common factors are cancelled, then the limits are
  checked: 4/-6 is -2/3; 0/7 is 0/1; -2^63/2 is -4,611,686,018,427,387,904/1; -2^63/1 is a refusal.
  1/-2^63 is a refusal and -2^63/-2^63 is 1/1, so the working is wider than 64 bits.
- **Rat 3.** Multiply: factors are cancelled across, the product is formed in 128 bits, and only a
  result that will not fit in lowest terms is refused. (2^63-1)/1 times 1/(2^63-1) is 1/1.
  (2^63-1)/1 times 2/1, and 1/(2^63-1) times 1/2, are refusals.
- **Rat 4.** Turning over swaps top and bottom and keeps the sign on the top; zero is a refusal.
  Changing the sign is never refused.
- **Rat 5.** Add and subtract are exact, worked in 128 bits, then cancelled; only a result that will
  not fit is refused (C3). 1/6 plus 1/3 is 1/2; 1/2^62 twice is 1/2^61. 1/(2^63-1) plus 1/(2^63-2)
  is a refusal.
- **Rat 6.** Compare is exact, by cross products in 128 bits. (2^63-1)/(2^63-2) is less than
  (2^63-2)/(2^63-3); the cross products differ by exactly 1, and as doubles the two are equal.
- **Rat 7.** A decimal becomes a ratio exactly and is never refused (I6): digits and bottom are at
  most 10^18, inside decision 3. 0.02 is 1/50; 1.20 and 1.2 are both 6/5. No ratio operation rounds.

### 3.4 Named rounding (N3)

- **Rnd 1.** The directions are nearest, down and up, as in decision 6. A caller cannot drop what a
  rounding hands back without the build failing (standard section 6: it must be used).
- **Rnd 2.** It hands back three things: the whole number; what was lost, in the form of decision 4,
  its two numbers held in 128 bits; and the cause it was given, unchanged (decision 5; see Dbl 3).
- **Rnd 3.** Lost is 0/1 exactly when nothing was lost. Nearest keeps it from -1/2 to +1/2; down
  keeps it above -1 and at most 0; up keeps it at least 0 and below 1.
- **Rnd 4.** Finding a half must not overflow (L12). The largest divisor the part forms is 10^18
  times (2^63-1), a 123-bit number, or 2^127 - 1 under decision 14 (Dbl 3). Cases, by Dec 7:
  0.500000000000000000 times (2^63-2)/(2^63-1) is just under a half: nearest 0, up 1. Times
  (2^63-1)/(2^63-2) it is just over: nearest 1, lost
  9,223,372,036,854,775,805/18,446,744,073,709,551,612.
- **Rnd 5.** The causes at step 1 (decision 5): `typed`, a number the author typed (Dec 7); `scale`,
  a size or an offset times a scale ratio (T1); `parent_grid`, a point brought to its parent's grid
  (N7); `value`, value arithmetic (C3); `release` (T4); `bake` (T5); `outer_box` (T7); `placer`
  (S7); `import` (I5 to I7). Numbers does not check that a cause suits the operation. A later brief
  proposes a new name and its rule; no name is ever reused or given a new meaning.

| Exact value | Made by | Nearest | Down | Up |
|---|---|---|---|---|
| 1.5 | 3 units times 1/2 | 2, lost +1/2 | 1, lost -1/2 | 2, lost +1/2 |
| 0.5 | 1 unit times 1/2 | 1, lost +1/2 | 0, lost -1/2 | 1, lost +1/2 |
| -0.5 | -1 unit times 1/2 | -1, lost -1/2 | -1, lost -1/2 | 0, lost +1/2 |
| -1.5 | -3 units times 1/2 | -2, lost -1/2 | -2, lost -1/2 | -1, lost +1/2 |
| -1,587.5 | -50,800 units times 1/32 | -1,588, lost -1/2 | -1,588, lost -1/2 | -1,587, lost +1/2 |
| 1/3 | 1 unit times 1/3 | 0, lost -1/3 | 0, lost -1/3 | 1, lost +2/3 |
| -1/3 | -1 unit times 1/3 | 0, lost +1/3 | -1, lost -2/3 | 0, lost +1/3 |

### 3.5 Decimal (N8 as proposed; C3)

- **Dec 1.** The digits are a whole number from -999,999,999,999,999,999 to 999,999,999,999,999,999.
  The places are 0 to 18. Outside either is a refusal.
- **Dec 2.** Two decimals are the same value only with the same digits and the same places: 1.20 is
  not 1.2. Comparing by amount, what each is worth, is a separate, exact question, in which they are
  equal. 0, 0.0 and 0.00 are three values of one amount. There is no minus zero. The type's one
  order is by amount, then by places, fewer first: 1.2, then 1.20, then 1.3.
- **Dec 3.** Add and subtract are exact and carry the larger count: 1.20 plus 1.2 is 2.40; 1.20
  minus 1.2 is 0.00; 1.5 plus 2 is 3.5. 0.1 plus 999,999,999,999,999,999 is a refusal. Changing the
  sign is exact, keeps the places and is never refused.
- **Dec 4.** Multiply is exact and carries the sum of the counts: 1.20 times 1.2 is 1.440. More than
  18 places or 18 digits is a refusal, even for zero: 0 with 18 places times 0.0. A second form
  takes a count of places from 0 to 18, a direction and a cause: the exact product, formed whole
  (below 10^36), is rounded once to that count, never the two inputs first, and only a rounded
  result above 18 digits is refused (Gen 7). At or above the sum of the counts nothing is lost.
  123456789.123456789 times 2.000000001 has 27 digits, so the exact form refuses it; to 9 places,
  nearest, it is 246913578.370370367, lost -123,456,789/1,000,000,000. 0.0000000001 squared has 20
  places, so the exact form refuses it; to 18 places, nearest, it is zero, lost -1/100.
- **Dec 5.** To more places is exact (1.2 to 1.20) or a refusal; to the same count is the same
  value; a count above 18 is a refusal. To fewer is a named rounding, never refused: 1.25 to one
  place, nearest, is 1.3, lost +1/2; 20.695475 to two places is 20.70 nearest or up, lost +181/400,
  and 20.69 down, lost -219/400. Lost is counted in steps of the last place kept.
- **Dec 6.** Divide takes the places and the direction from the caller. 1 divided by 3 to four
  places: nearest 0.3333, lost -1/3; up 0.3334, lost +2/3. 1 divided by 8 to two places: nearest
  0.13, down 0.12; minus 1 divided by 8: nearest -0.13, up -0.12. A zero divisor, whether 0, 0.0 or
  0.00, is a refusal. A zero dividend gives zero, nothing lost. A count above 18 is a refusal.
- **Dec 7.** A decimal times a ratio becomes a whole number of steps (a length, a child-step count,
  an angle or a skew) by a named rounding. The ratio is the steps in one of what was typed. 12.5 mm
  is 1,800,000 units, nothing lost. 1.20 points and 1.2 points are both 60,960 units: the decimals
  differ, the lengths are equal (L31). 0.00001 point is 0.508 unit: nearest 1, lost +123/250. A
  rounded length, child-step count or skew out of range is refused under its own name; an angle
  comes back into range (decision 16): 180 degrees is -180,000,000,000, and 180.0000000005, nearest,
  rounds to 180,000,000,001 and is stored as -179,999,999,999, lost +1/2.

### 3.6 Angle and skew (N5, N6)

- **Ang 1.** An angle is a whole number of nanodegrees in the range of decision 12. One degree is
  1,000,000,000; a whole turn is 360,000,000,000. Compare and equal go by count.
- **Ang 2.** The plain maker refuses a count outside the range: 180,000,000,000 and -180,000,000,001
  are refused; -180,000,000,000 and 179,999,999,999 are taken.
- **Ang 3.** A second maker brings any signed 64-bit count into range by whole turns, exactly, never
  refusing: 180,000,000,000 gives -180,000,000,000; 360,000,000,000 gives 0;
  9,223,372,036,854,775,807 gives -43,145,224,193; -180,000,000,001 gives 179,999,999,999;
  -9,223,372,036,854,775,808 gives 43,145,224,192.
- **Ang 4.** Add, subtract and change of sign are exact, come back into range the same way, and are
  never refused. 179,999,999,999 plus 1 is -180,000,000,000. A half turn, sign changed, is itself.
- **Ang 5.** An angle says how many quarter turns it is: 0 is none, 90,000,000,000 is one,
  -180,000,000,000 is two, -90,000,000,000 is three. Every other angle, such as 90,000,000,001,
  answers "not a quarter turn" and is shape work's (N6).
- **Ang 6.** Two lengths, or two child-step counts, are turned by quarter turns exactly and never
  refused. The turn takes a count of 0, 1, 2 or 3 and nothing else, as Ang 5 answers; how the types
  say so is the planner's. One turn sends (x, y) to (-y, x); two, to (-x, -y); three, to (y, -x);
  none, or one done four times, gives back the start. So (9, 10) goes to (-10, 9) (N6).
- **Ang 7.** Numbers has no flip operation of its own. A flip of an axis is that axis's scale ratio
  with its sign changed (Rat 4); a length times it changes sign, nothing lost (Len 5). Flipping the
  first axis sends (9, 10) to (-9, 10); two flips undo each other (N6; decision 7).
- **Skw 1.** A skew is a whole number of nanodegrees from -89,999,999,999 to 89,999,999,999
  (decision 13). 90,000,000,000 and -90,000,000,000 are refused. It can be made, compared and have
  its sign changed. Nothing mixes a skew with an angle.

### 3.7 The child grid (N7)

- **Chi 1.** A child step is 1/1,024 of a unit, so 52,019,200 to the point (decision 8).
- **Chi 2.** A count of child steps has the same limits as a length (decision 2), so it reaches
  about 61 km. It adds, subtracts, changes sign, compares and takes quarter turns as a length does,
  among its own kind only (decision 10).
- **Chi 3.** Down, from units to child steps, is times 1,024: exact, no rounding. 8,796,093,022,207
  units is 9,007,199,254,739,968 child steps; plus or minus 8,796,093,022,208 units is refused (X9).
- **Chi 4.** Up, from child steps to units, is a named rounding and is never refused. 1,536 is 1.5
  units: nearest 2, down 1. Minus 512 is -0.5: nearest -1, up 0. 1 child step: nearest 0, lost
  -1/1,024; up 1, lost +1,023/1,024. 1,024 is 1 unit, nothing lost.
- **Chi 5.** Down then up gives back the same length, nothing lost, wherever down fits (X9, X10).
- **Chi 6.** A scale and a change of grid are one named rounding, never two. From either grid to
  either grid, the count is multiplied by the ratio, and multiplied or divided by 1,024 as the grids
  require, in one working value, then rounded once. Lost is in steps of the grid landed on (L23).
  The range check, a zero ratio and dividing are as in Len 5.
- **Chi 7.** The trap, in numbers: 1,331 child steps times 5/4, to units, is exactly 6,655/4,096,
  nearest 2. Rounded to units first it is 1, and 1 times 5/4 is nearest 1; that way takes two named
  roundings, each loss on show (L20).
- **Chi 8.** Numbers knows nothing of depth (decision 9). Across two levels: 1,535 child steps times
  1/3 onto a child grid is 512, lost +1/3; 512 up to units is nearest 1. The exact value,
  1,535/3,072, is nearest 0. With a ratio of size r applied after the first rounding, the result is
  at most 1/2 + r/2,048 of a unit from the exact value.

### 3.8 The rounding from a double (only if decision 14 is yes)

- **Dbl 1.** A double times a ratio (the steps in one of what the double counts) becomes a whole
  number of steps by a named rounding, with the three directions and the range rule of Dec 7 (G1,
  T4, I5). Not a number, or either infinity, is a refusal whatever the ratio. Minus zero is zero.
- **Dbl 2.** The double is taken apart by its bits and worked exactly in whole numbers (F1, H3). A
  finite double is a whole number below 2^53 in size times a power of two from 2^-1074 to 2^971, so
  its product with a ratio is always an exact fraction. No working value passes 128 bits (Gen 7):
  the whole number times the top is at most 116 bits; a power of two above 1 is applied only where
  the result can still fit or, for an angle, with whole turns taken out as it goes; and the bottom
  times a power of two is formed only where it is at most 2^127 - 1.
- **Dbl 3.** It hands back what Rnd 2 says, and no double (Gen 6): G1 and T5 ask for a named
  rounding, which by guide section 2 hands back what was lost. Lost is the exact fraction of
  decision 4 whenever its bottom, in lowest terms, is at most 2^127 - 1. Otherwise the fraction can
  need 1,137 bits, and the exact value is less than 1/2,048 of a step from zero; lost is then one
  fixed mark, "too fine to state", and the whole number is still the right one for its direction.
- **Dbl 4.** 1.5 units: nearest 2, down 1. 0.5 and 2.5 units, nearest: 1 and 3. Minus 0.5 unit, up:
  0. The double 0.1, in points, is not a tenth: nearest 5,080 units, lost
  -635/2,251,799,813,685,248, where the decimal 0.1 loses nothing. 2^-126 unit: nearest 0, lost
  -1/2^126. 2^-127 unit and the smallest double, 2^-1074: nearest and down 0, up 1, lost too fine to
  state. 9,007,199,254,740,992 units, and the double nearest 10^308, are refused (`length_range`);
  an infinity times 0/1 is `not_finite`. In degrees that double is -64,000,000,000.

## 4. The four questions (A6), and the author (A7)

1. **What goes in the journal?** Nothing: Numbers writes no record. But every record holds these
   numbers, so Gen 1 decides what compares and seals as equal (G1), and what a rounding hands back
   is whole numbers a later part may save as they stand (T5, I2).
2. **Where does it round?** Only in Len 5, Dec 4 to Dec 7, Chi 4, Chi 6 and Dbl 1, and each is a
   named rounding. Everything else is exact or a refusal.
3. **What shows before it settles?** Nothing. Each operation finishes at once. A quick answer (P3)
   is the window's own and never passes through Numbers; a drag reaches it at release (T4).
4. **What does its cache depend on?** Nothing, because there is none. Every operation is worked from
   its inputs alone, and the part keeps no state.

**A7.** The author does not touch this part: it has no window, command or file. It is met only
through later parts, as a typed size (Dec 7), a refusal's wording or the losses an import lists. So
no editing session is walked here; the Document and window briefs owe one.

## 5. The look-backs, written in (A5)

Each line gives the old fact, the trap and the test that should catch it here, by card letter.

- **A: L1, L14.** A signed 64-bit count of units, 50,800 to the point, stopped at plus or minus
  2^53. Trap: a limit set for a double's sake and written in no rule; at the top, two neighbouring
  lengths became one double. Here: decision 2; Len 1 to Len 3.
- **A: L2, L3, L6.** A failed add came back as a bare "no value": Gen 4, and every refusal case
  checks the fixed name. Working values were 128 bits, as N2 keeps. A length was scaled only by a
  fraction of at most one; an even split had no rounding.
- **A: L4, L5.** The old `Fraction` was a share in steps of 1/2^32, from zero to one. True ratios
  lived in a layout file, as three types. Trap: the type named for ratios could not hold 1:50, so
  exact ratios grew up elsewhere, three times. Here: one ratio (3.3). Test: Len 6.
- **A: L7, L8, L11.** Nearest, down and up, halves away from zero: decision 6 and the table in 3.4.
  The loss came back as a double: decision 4. Test: every rounding case checks lost as two whole
  numbers; H3's lint finds any double arithmetic.
- **A: L9, L10.** Rounding outside the named rounding: three window files used the language's own
  rounding and a cast; two rounded outward by hand; a length became a double for drawing with
  nothing said; a font file kept its own copy of the division. Here: Gen 5, Gen 6, decision 14. Test
  at step 1: every public operation that can lose value takes a direction and a cause (X8, over the
  function map). The lint across crates comes later.
- **A: L12.** Nearest doubled the remainder and overflowed on a divisor above 2^126; found by
  review, not gated. Test: Rnd 4; and if the plan offers a wider division, the card's cases as they
  stand: 2^126 over 2^127-1 is 1; one less on top is 0; 2^127-2 over 2^127-1 is 1; minus 1 over
  2^127-1 is 0. Also found by review: a share rounded with no direction named (Gen 5), and too many
  digits with no refusal of its own (Gen 4). Its fourth fault, the old grid: decision 17.
- **A: L13.** No drift was found; its repeats are reused in section 6. One length, shown to
  hundredths of a point and read back, moved 3 units (12,703 to 12,700): whatever shows a length
  must use a named rounding (section 7).
- **B, B2: L15, L16, L21, L33, L34.** No reason for 1,024, and a grid per child: decisions 8 and 17.
  One level only was run; the engine allowed a child of a child, its working fraction growing with
  every level; no limit on depth or size was stated or measured. Here: decisions 9 and 11; Chi 8.
- **B: L17, L19, L22.** The largest child used was 5,826,150,400 by 2,704,998,400 child steps (112
  by 52 points), already past 32 bits; the largest that fits was never tested. Parent to child was
  exact but never tested alone. No test ever caused an overflow error. Tests: Chi 3 alone, at its
  limit (X9); every name in the table of 3.1 is caused by a case in each statement listed for it.
- **B, B2: L18, L20, L23, L35.** The engine carried exact fractions; its test program rounded once
  at the top, nearest with halves away from zero, and threw the loss away. Scale and grid were one
  map. Trap: rounding in the child first moved 3,586 of 13,000 final positions. Here: Chi 6, Chi 7
  and the 13,000 check. All 65 positions of drawn shapes fell between child steps, and each leftover
  was kept in a side file the save could not hold (section 7).
- **B: L24, L25, L26.** Nothing kept child and parent numbers apart; no fault from it was found.
  Here: decision 10, proved by a program that mixes the two and fails to build. That cannot be a
  case in the one test program (X3); the planner says how, with no outside code (H14), and a second
  program needs his word. The prototype's nesting used no doubles, as here. Its engine had no tests
  of its own; one habit of its checks is kept: a control that must change something (X6).
- **C: L27, L28.** A picture's angle was signed 64-bit nanodegrees, clockwise, from minus 180
  inclusive to plus 180 exclusive; outside was refused; nothing added two angles; the panel cast a
  double into nanodegrees. The older system had four angle types, and four places turned tenths into
  degrees where one was promised. Here: one angle type; decisions 12, 14 and 16; Ang 2 to 4.
- **C: L29.** Quarter turns were exact, by swapping and changing signs; four in a row were never
  tested. A flip was two mirror marks on a picture, left to right and top to bottom, saved as two
  bits, not a negative size or a turn (card corrected; decision 7). Other angles used a whole-number
  method, which here is shape work's (section 9). Test: Ang 6 and Ang 7, repeated (X10).
- **C: L30.** A gradient was painted a quarter turn from where its model said: test that one quarter
  turn sends (1, 0) to (0, 1). A second spelling of one transform: Gen 1. A skew of a quarter turn,
  refused by name: Skw 1. One nanodegree moved the box of a picture 4,000,000,000,000 units wide and
  2,000,000,000,000 tall by 18 units each side and 35 top and bottom, so it is not too fine.
- **D: L31, L32.** No type had a fixed count of places; the one decimal type stripped trailing
  zeros, so 1.20 was held as 1.2. Test: Dec 2. It had no multiply or divide and no test of its own.
  A label rounded to two places was posted back as the value: 20.695475 became 20.70 and a page lost
  a line. Test: Dec 5 reports that loss; reading no label back is the window's duty (F4).

**Answered "not found", so not asked again:** an absolute value or a multiply by a whole number on
the old length (L2, L3); arithmetic between two old fractions (L6); scaling up and back (L13); the
reason for 1,024, or any other value considered (L15, L33); the largest child that fits, a failing
depth, a fault from mixing grids (L17, L21, L24); a sum of angles and a stored skew (L27, L28); a
decimal multiply or divide (L32).

## 6. Proofs this part owes

**Rules that apply at step 1:** X1 to X10 and X12; each case cites its rule and its statement here.
X11 does not apply: the part does no double arithmetic. The cases must fit the gate budgets of B3:
30 seconds Quick, 60 Full, 180 Deep.

**X7.** The worked numbers in this brief are the expected results. The brief writer checked each by
a separate calculation, those new in draft 2 as well; the second opinion should check them again.

**X8.** A "never" is checked against every item where items can be counted: each direction, count of
places, quarter-turn count, cause of refusal and public operation. A claim over every length cannot
be; there the cases take both ends, zero, each side of zero and a fixed-seed sample (X12).

**X6: faults the tests must catch.** At step 1 the whole part is changed code (B3). It is a minimum:
the case writer adds one for any other rule a case cites. No case cites T6 or D3.

- N1: drop the range check on add. N2: form the length times the top in 64 bits.
- N3: send halves toward zero; give lost the wrong sign; hand back a different cause.
- N4: skip the cancelling; let a zero bottom through; refuse a product that would fit.
- N5: take 180,000,000,000 as an angle by Ang 2, or 90,000,000,000 as a skew; bring a rounded angle
  into range before rounding it. N6: send (x, y) to (y, -x).
- N7: round to units before scaling; go down by 1,000; wrap past the limit going down.
- N8: strip trailing zeros; carry the smaller count on add; round the inputs of a multiply; refuse a
  product whose rounded result fits.
- G1: store a sum of angles out of range. H5: let an out-of-range whole number become a length. H7:
  hand back the largest length for a sum out of range.
- R10: refuse under the wrong fixed name; name 1 divided by 0 to 19 places `decimal_range`.
- C3: check a ratio sum's limits before cancelling. I4: turn the ratio over in Len 6. I6: give 1.20
  and 1.2 different ratios. Rnd 4: double the remainder in 64 bits.
- X9: go down and up by 1,000, so only Chi 3 fails. X10: bring an angle sum back one step too far.
- Decision 14 only. G1: round a double halves to even. T4: take a double that is not a number as
  zero. I5: stop a huge double at the largest length; report nothing lost for the double 0.1.

**Worst-case numbers:** the limits in Len 1, Len 3, Len 7, Rat 2, Rat 3, Rat 5, Rat 6, Dec 1, Dec 3,
Dec 4, Dec 7, Ang 2, Ang 3, Skw 1, Chi 3 and Dbl 4; every row of the table in 3.4; Rnd 4.

**X10, by repetition:** 5,080 units added 10,000 times is exactly 50,800,000. 4,000 fixed-seed
moves, each of at most 1,000,000,000,000 units so no partial sum leaves the range, in five orders
give one total, and undone in reverse end at the start. 400 quarter turns and 1,000 flips (Ang 7)
end at the start. 90 degrees added 4,000 times is 0. Chi 5 for 1,000 fixed-seed lengths that fit.
The generator and its seeds are the case writer's, with no outside code (H14).

**The 13,000 check, as far as Numbers alone can take it.** A child of 5,826,150,400 by 2,704,998,400
child steps, with 65 fixed-seed positions. 200 placements, each with an origin within
1,000,000,000,000 units, taking turns as natural size (1/1), widened (5/4) and one quarter turn (the
prototype's third kind, a 53.13 degree turn, is shape work's). That is 13,000 positions. The case
fixes the order, as Numbers joins nothing: turn the pair (Ang 6), bring each coordinate to units by
Chi 6, nearest, add the origin (Len 3). Turning after rounding gives the same, as halves go away
from zero.

- Each must equal the answer worked a second way by the case writer, with whole-number division and
  no use of the part's rounding: 0 of 13,000 may differ.
- The control: rounding to units first, then scaling, must differ somewhere; a count of 0 fails.
- Two levels, which the prototype never ran: each coordinate goes onto a second child grid times
  1/3, then to units times 1/1, or 4/5 for the widened kind, each by Chi 6, nearest. Under decision
  9 every coordinate must equal one exact rounding or be one unit from it; the count that differs is
  logged and may be 0, as Chi 8 is the case that must differ. Under the other choice none may.

**Not provable until a later part exists:** nesting to any depth, and the walk through levels (step
9); X10's zooms, undos and redos (steps 3, 4, 10); that I4's 20 mm survives export (steps 12 to 14);
that no other crate rounds for itself (L9), which needs other crates; true used-by lists (H11),
since nothing uses Numbers yet; that the list of causes is the right one; T7's outward rounding of a
box worked in doubles (step 7).

## 7. Left out on purpose

- **Absolute value, an even split, a length times a length, powers and roots.** No guide rule asks
  for them. A later step adds what it names (section 10).
- **Showing a number as a decimal, reading and writing numbers as text, and typed measures beyond
  point, inch and millimetre.** Record fixes how the save writes a number (step 3); the window shows
  and reads numbers (step 10). They will call Dec 1 and Dec 7.
- **A ratio from a double, and a rounded ratio.** I6's importers need them, at step 12.
- **Rounding toward zero, away from zero, or to the even neighbour.** No rule uses them.
- **Exact turns by other angles,** such as the prototype's 53.13 degree turn. N6 names none.
- **A leftover smaller than a child step.** The prototype kept one for each drawn shape (L18). In
  the guide the placer sets every shape in whole units (S7), so nothing smaller is kept.
- **Timings.** No timing from the old machine is trusted (B3, P5).

## 8. Changes from draft 1

One line per finding of `docs/reviews/NUMBERS_BRIEF_BLIND_READ.md`. New: decisions 16, 17; Rnd 5.

- **F1.** A rounded angle comes back into range; a rounded skew is refused. Decision 16; Dec 7.
- **F2.** The nine causes are written out, each with its fixed name. Decision 5; Rnd 5.
- **F3.** Only the rounded result must fit; both of the reader's cases are worked. Dec 4; Gen 7.
- **F4.** Nine refusal names, their order, and a count of places above 18. Gen 4; table in 3.1.
- **F5.** Meaning changed: Numbers has no flip operation; a flip is a ratio's change of sign. Ang 7.
- **F6.** The turn takes a count of 0 to 3 and nothing else. Ang 6.
- **F7.** "Or is refused" is removed; the table names statements, not "every operation". Rat 7.
- **F8.** The fault list is a minimum; faults added for G1, H7, C3, I4, I6, X9, X10 and Dbl. X6.
- **F9.** Moves, origins and lengths are bounded; the generator is the case writer's. X10.
- **F10.** The order of steps and the two-level pass mark are fixed. The 13,000 check.
- **F11.** Decimals have one order: by amount, then by places. Dec 2.
- **F12.** "Whether that is exact" is gone; the loss itself is handed back. Dbl 3.
- **F13.** A measure is a ratio; those for child steps and degrees are named. Len 1; Words.
- **F14.** The directions are named, and down is worked. Dec 5.
- **F15.** The negative end is worked. Ang 3.
- **F16.** A decimal's sign can be changed. Dec 3.
- **F17.** Angles are equal and ordered by count. Ang 1.
- **F18.** The far ends are worked, and the working sizes are set against Gen 7. Dbl 2; Dbl 4.
- **F19.** Each small case is worked. Rat 2; Chi 3; Dec 4 to Dec 6; Len 5; Chi 6; table in 3.4.
- **F20.** "Door" gives way to "the rounding from a double". Decision 14; 3.8; section 2.
- **F21.** Terms are listed under "Words" and defined at first use; roles point to the roster.
- **F22.** Meaning changed: no double is handed back; lost is Rnd 2's, or one mark. Dbl 3; Rnd 2.
- **F23.** A yes puts a double into a "Whole" part, called directly; said plainly. Decision 14.
- **F24.** L12 was right but short: the grid change is its fault 4, and L1. Decision 17.
- **F25.** The cost of the wider range is stated; the 136 bits were confirmed. Decision 2.
- **F26.** 1,024 against 1,000 is its own choice; no finer grid at depth. Decisions 17 and 8.
- **F27.** Decision 15 is a pointer to the lead's file and asks for nothing.
- **Unlabelled.** X3 named (section 5, L24); decision 7 in three parts; L30's sides; Rnd 1; Rnd 4.
- **Card C, L29, a correction and not a finding.** A flip was two marks. Decision 7; section 5.

**Not acted on, and why:**

- N1, N4 and the flip cell against the guide: the brief already says so; see decisions 2, 3, 7.
- F8, in part: no fault is listed for T6 or D3, which this part cites only to explain.
- F9, in part: no generator or seed is named, because any fixed one gives a definite result.
- F21, in part: the terms are not added to guide section 2, which the brief writer may not edit.
