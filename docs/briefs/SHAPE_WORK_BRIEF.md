# Shape work: the brief for step 7

**Draft 1, 2026-12-10. Proposed; not ruled.** The owner asked the lead on 2026-12-10 to start the
briefs ahead ("Yes, commit and start tracks B, C and D"). Shape work is step 7 of the build order:
the part that does strict-double geometry. A planner, a case writer and a builder will build from
this text alone, and nothing is built before he rules, so every decision that is his is in
section 1. The brief waits for a second opinion from the other model family (W4), then for his
ruling. Whatever the guide has not already ruled is **proposed** here.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`. L106 to L125 are the
look-backs in `SHAPE_WORK_LOOKBACKS.md`, answered by cards 1 to 6 (`docs/lessons/LESSON_SHAPE_1.md`
to `6`). "Gap 1" to "gap 15" are `SHAPE_WORK_GUIDE_GAPS.md`. Statements of the Numbers brief (draft
3) and the Document brief (draft 1) are cited by their own names: Len 5, Chi 12, Dbl 1, Six 3, Grp
3. Only Numbers decisions 9, 14 and 17 are ruled; section 2 lists every other place this brief
rests on them. Both briefs were redrafted by others on the day this was written (Numbers draft 3
revised, Document draft 2); every name cited here is still in them, and section 8 says what of
the newer text this draft has not yet taken in.

**Words.** These are not in guide section 2 and would go there first (H10). A **path** is a run of
**pieces**, each a straight line or a curve, each starting where the last ended. A **level** is one
object's six together with the grid inside it and the grid outside it (the Numbers brief's word,
widened from child pages to every object). A **chain** is the list of levels a point crosses,
deepest first, from an object's own space up to the space asked for. A level is **upright** when
its angle is a whole count of quarter turns and its skew is zero; a chain is upright when every
level is. A **whole move** is an upright level whose ratios are 1/1 and 1/1, or -1/1 and 1/1, with
no change of grid: it sends whole numbers to whole numbers. The **slant number** of a skew is its
sine over its cosine. A matrix is **flat** when it squeezes the page onto a line or a point. The
**allowance** is a bound on what a working in doubles may have lost (decision 7). An **unrounded
six** is six doubles found by taking a matrix apart, before Numbers rounds them. The **widest gap**
is the greatest distance between a curve and what a baking put in its place. **Saved bits** are
expected doubles kept in the repository, written in base 16.

A matrix is written as six numbers a, b, c, d, e, f. It sends the point (x, y) to
(a x + c y + e, b x + d y + f). Doubles are written by their 64 bits in base 16.

## 1. Decisions for the owner

Every item is **proposed**. Each gives the recommended answer, the reason, the cost and the other
choice.

1. **Shape work answers for every chain (gap 1).** Whatever asks where a point or a box lands asks
   shape work, for any chain. An upright chain is worked in whole numbers and exact fractions
   through Numbers, by the rule of Chi 12, and no double is used (Wlk 2). Any other chain is worked
   in strict doubles (Wlk 3). Reason: N6 promises that quarter turns and flips are exact, and one
   part must decide which working a chain gets, or two parts decide it twice (card 3, L115, item
   5). In doubles, a 100 by 50 box at ratios 1/3 turned a quarter turn gets the box -7, 19, 11, 54;
   exactly it is -7, 20, 10, 54 (Wlk 8). Cost: shape work holds whole-number work; the walk the
   Numbers brief gives placement work at step 9 (Chi 8, its decision 11) is built here at step 7,
   and placement work asks for it. Other choices: shape work takes only chains with a real turn or
   a skew, and placement work the rest; or, as the triage of steps 4 to 7 recommends (its shape
   gap 6), exact work up to the first level that is not upright and doubles from there. This
   brief walks the whole of such a chain in doubles, because an exact fraction would need a
   rounding of its own to become a double.
2. **The six, as the Document brief proposes them (gap 2).** Assumed here, none of it ruled: own
   space with the first axis to the right and the second down; the order scale, slant, turn, move;
   a slant adds to the first coordinate the second times the slant number; a positive angle turns
   the first axis toward the second; a turn and a scale act about the origin of the object's own
   space; the second ratio is above zero and a mirror is a first ratio below zero (Document
   decisions 3, 4 and 6). Mat 2 and Apt 3 are those words as arithmetic. Cost if he rules another
   order or another axis: Mat 2, Apt 3, Bak 3 and every worked matrix here change; nothing else
   does. If he rules two mirror marks in place of a ratio below zero, Apt 3 hands back the marks.
3. **Sine and cosine are fixed by the true value (gap 4).** For every whole number of nanodegrees,
   Verity's sine is the double nearest the true sine, and its cosine likewise. No true value lies
   exactly half way between two doubles, so "nearest" never needs a second rule (Trg 1). How it is
   worked is the planner's and the builder's. Reason: any sound working gives the same bits, so the
   case writer can work every expected value alone with a tool that carries more places, which no
   old test did (card 2, L109); and a faster working later changes no box and no baked point, so
   the method needs no version number (card 1, L108). Cost: the builder must carry more places than
   a double holds, in whole numbers, and show that no angle is rounded wrongly; it is slower than a
   table. The script behind this brief does it with 320-bit whole numbers. Other choice: a fixed
   method, every step and constant written in the plan, its generating program kept in the
   repository, its results saved, and its distance from the true value measured over a stated list.
   Then the method is a published thing: changing it needs a ruling (standard section 9).
4. **The other functions (gap 3).** Exactly three more. The slant number is one division, sine by
   cosine (Trg 4). The square root is the one IEEE 754 fixes, the double nearest the true root (Trg
   5). The arc tangent of two numbers, in degrees, is Verity's own, by a method fixed in the plan,
   within 2^-43 of a degree of the true direction, about 0.00011 of a nanodegree, with saved bits
   (Trg 6). Nothing else of the machine or the language is used. Reason: taking a matrix apart
   needs all three (card 2, L111), and its angle is rounded to a whole nanodegree straight after,
   so a fixed method is enough there. Cost: the arc tangent's method is published, as in decision
   3's other choice. Other choice: the arc tangent by the true value as well; its two inputs make
   that far harder to show.
5. **What strict forbids, and how the crate proves it (gap 5).** Str 1 to Str 6 are the list. The
   proof is three things: a lint list that bars each forbidden thing by name; a second build, fully
   optimised and free to use every instruction of the test machine's processor; and saved bits
   that both builds must equal, for a fixed list of inputs to every operation that hands back a
   double (section 6). Reason: neither old system set or tested any of this (card 1, L106), and two
   builds that agree with each other can both be wrong. Cost: a saved file that a person cannot
   judge by eye (X7); the case writer's own working stands in for the eye. "Every machine" stays
   unproved until a second machine runs the list. Other choice: the two builds compared with each
   other only, as X11 reads today.
6. **How a whole number becomes a double, and comes back.** A count goes in as the double of that
   count, which is exact. A ratio goes in as the double of its top divided by the double of its
   bottom. A change of grid multiplies or divides by 1,000. A double comes back to a whole number
   only through Numbers, as its bits (Dbl 1 to Dbl 4). Reason: these are the only conversions, and
   H5 wants each named. Cost: a ratio's double can be up to 3 parts in 2^53 from the ratio. Other
   choice: Numbers hands out the double nearest a ratio; that is a new Numbers operation.
7. **The walk in doubles, and its allowance (gap 9e).** Wlk 3 fixes every operation and its order.
   Beside each point the walk carries an allowance, a bound on the distance between the double and
   the true place, and a box edge is moved outward by it before Numbers rounds it. Where the
   working was exact the allowance is exactly zero. Reason: with it, "the box holds the object" is
   true whatever the doubles lost; without it, a box can fall short of its own object. Costs: an
   edge can lie one step further out than the true edge needs: a 200 by 100 box turned 30 degrees
   has its true low edge at exactly -50, and its box says -51 (Box 6). The formula is this brief's;
   a sample has tested it, and no proof has been written (section 8). Other choices: (a) no
   allowance: each edge is rounded outward from the double as it stands; a box may then miss its
   object by the working's error, about 10^-9 of a unit on an A4 page; (b) track which entries are
   exact, so 30 degrees gives -50: more code for the same promise.
8. **What an outer box holds (gap 9a, b, d).** The object's geometry and nothing of its paint. A
   group's box is the box of everything its members hold, each point sent through the whole chain,
   never the box of its members' boxes. The caller names the level the box is wanted in. Reason:
   paint is unruled; and a box of boxes grows with every turned level. Cost: text flows round the
   geometry, so half of a wide stroke lies outside (card 5, L119, had the same). Other choice: wait
   for paint.
9. **Taking a matrix apart (gap 7; I7 to I9).** One fixed order of steps (Apt 3), so one matrix
   gives one unrounded six. A mirror is a first scale below zero. A flat matrix is refused as
   `flat_matrix`, judged exactly, with no tolerance. An entry too large or too small to be any
   stored ratio is refused as `matrix_range`. A skew that rounds to a quarter turn is refused by
   Numbers as `skew_range`. Shape work hands back doubles and rounds nothing; the caller rounds
   each through Numbers. Reason: I9 wants one fixed result, and Document stores no scale of zero.
   The old systems judged "flat" and "upright" by 10^-9, 10^-6, 16 machine epsilons and exact zero,
   in different places (card 3, L115). Cost: an importer cannot bring in a flattened object as an
   object; what it does instead is its own brief's. Other choice: a fixed six for a flat matrix,
   which needs Document to store a ratio of zero.
10. **Joining two sixes (gap 8).** When a group is dissolved (Grp 3), a member's new six is worked
    in whole numbers where that is exact: when the group's own six has no skew and ratios of one
    size, or when both sixes are upright (Bak 3). Ratios, angle and skew then lose nothing, and
    only the two offsets are rounded. Any other join is refused as `join_not_exact` until Numbers
    can round a double to a ratio, at step 12. Reason: a 1:50 scale stays 1:50; a ratio made from a
    double does not (the double nearest a third is 6,004,799,503,160,661 over
    18,014,398,509,481,984). Cost: until step 12 a group that was stretched unevenly or slanted,
    with a turned or slanted member, cannot be dissolved. Other choice: bring that Numbers
    operation forward to step 7.
11. **What a baking reports, and what is built at step 7 (gaps 10 and 12).** Every baking hands
    back the new whole numbers, each rounding's loss as Numbers gives it, and, where a curve was
    replaced by another kind, the widest gap (Bak 9). Step 7 builds one kind in full: flattening a
    transform, into points (Bak 2) and into a joined six (Bak 3). For combining shapes, offsetting
    a path, outlining a stroke and turning text into outlines this brief fixes what each must keep
    and what each waits for (Bak 4 to Bak 8). Reason: a stroke, a shape with a hole and a letter's
    outline have no rule yet. Cost: those four are not usable after step 7. Other choice: build
    them now on a guessed stroke and a guessed rule for what is inside a shape.
12. **Two promises for a baking that makes new points (gap 11).** Rounding makes no crossing that
    was not there, and a point two pieces share is rounded once. Whether two edges cross, and
    which side of an edge a point lies on, are judged exactly in whole numbers, never by a
    tolerance. The method named for the rounding is snap rounding. Reason: the old combining
    judged by 10^-9, skipped crossings near an end, and refused with "nudge a shape a hair" (card
    6, L124). Cost: a crossing point may move more than half a step, since it must be moved again
    when its rounding would make a crossing. It binds Bak 4 to Bak 6, so nothing at step 7.
13. **No tolerance judges anything.** No two numbers are called equal, no number zero, and no
    matrix upright or flat, by a tolerance. Three stated bounds exist and none of them judges: the
    allowance (decision 7), the arc tangent's bound (decision 4), and the widest gap a caller
    allows when curves are cut into lines (Bak 4). Reason: card 3 lists some forty old tolerances
    and six faults from them. No other choice is offered.
14. **Limits, causes and refusals.** A path holds at most 65,536 points (Document decision 23); a
    chain has no limit of length; a walk in doubles is refused when a number on the way leaves the
    range 2^-512 to 2^512 (Wlk 6). Numbers gains two causes, `outer_box` and `bake`, as its
    decision 5 asks of a later part: a rounding asked for by a box or by a baking always carries
    that cause, whatever grid it lands on. A matrix taken apart is rounded by its caller, under
    the caller's cause; an importer's is named in its own brief. The refusals of 3.10 are
    published names. Other choice for the causes: reuse `parent_grid`; a list of losses then
    cannot tell a baking from a placing.
15. **New terms for section 2.** Those under "Words" above. The triage of steps 4 to 7 (finding
    8.5) proposes words for "shape", "outline" and a drawn letter; this brief needs "outline" only
    in Bak 7 and says "path" and "piece" elsewhere. The brief writer may not edit the guide. Guide
    wording that would follow these decisions is in the gaps file, item by item.

## 2. What the part holds, and what it rests on

**Holds** (section 9; F2, F3, T2, T3, T5, T7, I7 to I9): Verity's own sine, cosine and arc
tangent; the matrix of a level; the walk of a point through a chain, exact or in doubles; outer
boxes; the boxes of curves; taking a matrix apart; joining two sixes; baking; its one list of
refusals (H7). **Uses** Numbers and the plain types of Document, and no outside code (H8, H14). It
keeps no state: every operation is worked from its inputs alone (T2).

F2 names "T7 and baking" as the part's jobs. Building and taking apart matrices are neither (gap
6); this brief takes them as meant.

**Not in this part, and why:**

- Any rounding: Numbers (ruled, decision 14). Shape work never turns a double into a whole number.
- What is stored, and any change to it: Document. A baking's result reaches the document as a
  change the door carries; the earlier values are that change's to keep (T6).
- Which chain to walk, where frames and lines sit, the order of work: placement work (step 9).
- Drawing, dragging, snapping, quick answers: the window, in free doubles (F4, F7).
- Fonts and letter outlines: the text engine (S3; gap 13). Importers' choices: step 12.

| Rests on (unruled) | What here leans on it | If he rules the other way |
|---|---|---|
| Numbers 2: lengths within 2^53 - 1 | Dbl 1: a count is an exact double | At 2^63, Dbl 1 rounds |
| Numbers 5: causes | Decision 14 adds two | Under the long list both exist already |
| Numbers 6: halves away; local first | Wlk 4, Box 2, Bak 2 | The worked halves change |
| Numbers 7: a flip is a ratio | Mat 2, Apt 3, Bak 3 | Marks beside the six (decision 2) |
| Numbers 12, 13, 16: angle and skew | Trg 1, Apt 5 | Other ranges, same rules |
| Numbers 18, 19: unrounded counts | Wlk 2 | Wlk 2 scales by joined ratios instead |
| Numbers 20: marks | A box edge's loss may be a mark | Nothing else |
| Numbers 21 (new): the origin's sum | Wlk 4, Box 2 round, then add | See section 8 |
| Document 3, 4, 6: the six | Decision 2 | As decision 2 says |
| Document 5, 25C: what stores a size | Box 3 | The list of Box 3 changes |
| Document 23: 65,536 points | Bak 10 | Another number |

Ruled, and used as ruled: 1,000 child steps to the unit (Dbl 3); a double reaches Numbers as its
bits (Dbl 4); a point is rounded once at the top where the working fits (Wlk 2).

## 3. The behaviour

Statements are numbered so a case can cite them. Names of types and operations are the planner's.

### 3.1 Strict (F3, F7, X11; decision 5)

- **Str 1.** The crate's only operations on doubles are add, subtract, multiply, divide, square
  root, change of sign, size (absolute value) and compare. Each is the IEEE 754 result for 64-bit
  doubles, rounded to nearest with halves to even, of its two operands as written. Where this
  brief gives an order of operations, that order is the behaviour; elsewhere the plan gives one.
- **Str 2.** Forbidden, each barred by name in the crate's lint list where a lint can see it:
  - any compiler setting or mark that lets double operations be reordered, merged, dropped or
    worked with less care (fast-math, in any form);
  - a fused multiply-add, whether called or made by the compiler from a multiply and an add;
  - every function of the machine or the language on doubles beyond Str 1: sine, cosine, tangent
    and their inverses, powers, exponents, logarithms, hypotenuse, cube root, the turning of
    degrees into radians, and the language's own smaller-of-two and larger-of-two, whose answer
    for zero against minus zero is not fixed;
  - 32-bit floating point, and any working wider than 64 bits;
  - the language's cast from a double to a whole number, and its floor, ceiling and rounding of
    doubles: a double becomes a whole number in Numbers alone (Dbl 4);
  - threads started by the crate, unordered collections (H4), and any reading of the clock, the
    machine's settings or a random source.
- **Str 3.** A sum of several numbers is taken in the order written; a loop over points, pieces or
  levels runs in the caller's order (F3). The same call gives the same bits from any thread, since
  no operation reads anything but its inputs.
- **Str 4.** Not-a-number and the infinities never come out of an operation whose inputs are valid
  whole numbers and sixes: Wlk 6 refuses first. They can come in only as a matrix's entries, and
  are refused as `not_finite` (Apt 1). Minus zero is taken as zero wherever a double comes in and
  is never handed out: a matrix entry, an unrounded six and a written-out double hold zero.
- **Str 5.** The crate holds no free-double code, and no crate that holds free-double code is
  built with it under one set of compiler settings (F7).
- **Str 6.** The proof, each part in the gate. The lint list of Str 2 fails the build. The crate's
  cases run against two builds, the ordinary one and one fully optimised with every instruction of
  the test machine's processor allowed, and each must give the saved bits for the whole fixed list
  (X11, section 6). The lint against casting a double to a whole number covers the crate, so no
  whole number it hands out was made here from a double.

### 3.2 Numbers in and out (H5; decision 6)

- **Dbl 1.** A length's count, a child-step count, and a half of one, become doubles exactly: every
  whole number up to 2^53 - 1 in size is a double (Numbers decision 2), and so is its half. This is
  the one place the language's cast from a whole number is allowed, with its reason written there.
- **Dbl 2.** A ratio becomes the double of its top divided by the double of its bottom: two casts,
  each rounding to nearest with halves to even when the number is above 2^53, and one division.
  1/2 is 0x3FE0000000000000; 2/3 is 0x3FE5555555555555.
- **Dbl 3.** Where a level's inside is on the child grid and its outside on the unit grid, each of
  its two ratio doubles is then divided by 1,000; in the reverse case, multiplied by 1,000. 1/1
  with child steps inside is 0x3F50624DD2F1A9FC. Nothing else in a level depends on its grids.
- **Dbl 4.** A double becomes a whole number only by Numbers' rounding from a double (its Dbl 1):
  shape work passes the bits, the ratio 1/1 of the grid landed on, a direction and a cause. The
  result, the loss or mark, and any refusal (`length_range`, `child_step_range`, `not_finite`) come
  back as Numbers gives them. An angle and a skew never become doubles of degrees on the way in:
  Trg 1 takes the whole number.

### 3.3 Sine, cosine and the rest (F3; decisions 3 and 4)

- **Trg 1.** Sine and cosine take an angle or a skew, a whole number of nanodegrees (N5), and hand
  back a double. Under decision 3 each is the double nearest the true value. Of the 360,000,000,000
  angles the true value is itself a double only where it is 0, 1/2, 1 or their negatives; nowhere
  is it half way between two doubles.
- **Trg 2.** Exact facts, required whatever decision 3 becomes, and held for every angle because
  the turning into the first eighth of a turn is whole-number work:
  - at 0, 90, -90 and -180 degrees the sine and cosine are exactly 0, 1 or -1, never a small
    number beside them;
  - the sine of 30 degrees and the cosine of 60 are exactly 1/2; at 45 degrees the two are equal;
  - the sine of an angle with its sign changed (Ang 4) is the sine with its sign changed, and the
    cosine is the same; the cosine of an angle is the sine of that angle plus a quarter turn; the
    sine of a half turn less an angle is the sine of the angle. Each is equality of bits;
  - no result is minus zero, and none is above 1 in size.
- **Trg 3.** Worked under decision 3, each from 320-bit whole-number working checked a second way
  to 80 places. At 15 degrees: sine 0x3FD0907DC1930690, cosine 0x3FEEE8DD4748BF15. At 30: sine
  0x3FE0000000000000, cosine 0x3FEBB67AE8584CAA. At 45: both 0x3FE6A09E667F3BCD. At 10: sine
  0x3FC63A1A7E0B738A, cosine 0x3FEF838B8C811C17. At 1 nanodegree: sine 0x3DB330AA445BE653, cosine
  exactly 1 (0x3FF0000000000000). The cosine is exactly 1 for every angle up to 603 nanodegrees in
  size; at 604 it is 0x3FEFFFFFFFFFFFFF. At 89,999,999,999: sine exactly 1, cosine
  0x3DB330AA445BE653. So the squares do not sum to exactly one: over 20,000 fixed-seed angles, sine
  squared plus cosine squared, in that order in doubles, was within 2^-52 of one and exactly one
  for 15,573. No operation may assume that sum is one.
- **Trg 4.** The slant number of a skew is its sine divided by its cosine, one division. At 0 it is
  exactly 0; at 45 degrees exactly 1; at 10 degrees 0x3FC691E1EBC5CBBD. The largest, at
  89,999,999,999, is 0x422AAE306D722A26, about 57,295,779,513.
- **Trg 5.** The square root of a double is the double nearest the true root. Whatever supplies it,
  a case proves it in whole numbers: the root's square and its two neighbours' squares stand on
  the right sides of the input. The root of 2 is 0x3FF6A09E667F3BCD.
- **Trg 6.** The arc tangent takes two doubles, x and y, not both zero, and gives the direction of
  the point (x, y) in degrees, above -180 and at most 180, positive from the first axis toward the
  second. It is within 2^-43 of a degree of the true direction of those two doubles. Exact, by
  folding before any division: y zero gives 0 for x above zero and 180 for x below; x zero gives
  90 or -90; x and y of equal size give 45, 135, -45 or -135; changing the sign of y changes the
  sign of the result, except that y zero with x below zero is always 180. Its method is fixed in
  the plan (decision 4).
- **Trg 7.** How these are fixed. Any constant a working uses is made by a program kept in the
  repository, which states the places it carried; card 2 found neither old generator. The saved
  bits hold, for sine and cosine: every whole degree; one nanodegree each side of every eighth of
  a turn; 1 to 1,000 nanodegrees; and 10,000 fixed-seed angles (X12). The case writer works each
  expected value alone, with more places, not with the builder's code and not with the machine's
  own sine (card 2, L109: the old test held a table against the machine's, on one machine).

### 3.4 The matrix of a level (T1, T2; decision 2)

- **Mat 1.** It takes one level: a six as Document stores it (Six 1 to Six 3: no ratio of zero, the
  second ratio above zero) and the two grids. It gives four doubles a, b, c, d. The offsets are not
  part of it: they stay whole numbers (Wlk 4).
- **Mat 2.** The fixed order (decision 2). f1 and f2 are the ratio doubles (Dbl 2, Dbl 3); co and
  si the cosine and sine of the angle; sl the slant number of the skew.
  1. a = co x f1. b = si x f1.
  2. p = sl x f2.
  3. c = (co x p) - (si x f2). d = (si x p) + (co x f2).
  4. Any of the four that is minus zero is made zero.
- **Mat 3.** Worked. Ratios 3/2 and 2/3, 30 degrees, skew 10 degrees: a 0x3FF4C8DC2E423980, b
  0x3FE8000000000000 (exactly 3/4), c 0xBFCDA2CDFD649A0C, d 0x3FE45B24C3E0AEC1. Ratios 1/1, 15
  degrees, no skew: a and d 0x3FEEE8DD4748BF15, b 0x3FD0907DC1930690, c 0xBFD0907DC1930690. A half
  turn at ratios 1/1: -1, 0, 0, -1, where step 3 gives minus zero for c before step 4. Ratios -1/1
  and 1/1 at -180 degrees, the stored mirror top to bottom (Six 3): 1, 0, 0, -1.
- **Mat 4.** At a limit: every valid six gives four finite doubles. The largest entry in size is
  below 2^110, from the largest ratio, the largest slant number and a change of grid.
- **Mat 5.** Combined matrices for writing out (V2, F5), and a matrix sent on a double point, are
  added with their first caller, at step 13 or 15. No whole number is ever worked from a combined
  matrix: boxes and baked points come from the walk alone, so one question has one working.

### 3.5 The walk (T2, T3, N7; decisions 1 and 7)

- **Wlk 1.** A walk takes a point in the own space of the deepest level, as whole or half steps of
  that level's inside grid, and a chain of one or more levels. It lands on the outside grid of the
  top level. It hands back the top level's local distance (Numbers decision 6) and that level's two
  offsets apart, so the caller's rounding comes before the origin is added (Len 8).
- **Wlk 2.** An upright chain is walked exactly, with no double. Each level scales the two
  coordinates by its ratios with the change of grid (Chi 6, Chi 10), turns the pair by its quarter
  turns (Ang 6), and adds its offsets (Chi 10), in that order. One level alone is Chi 6. Several
  are carried as unrounded counts and rounded once at the top, by the rule of Chi 12. For nearest,
  Chi 12's fallback applies as it stands. For down or up, where Numbers refuses with
  `unrounded_range`, the chain is walked by Wlk 3 instead, whose allowance keeps the direction
  true.
- **Wlk 3.** Any other chain is walked in strict doubles. The point's coordinates x and y start as
  exact doubles and the allowance E starts at 0. For each level, deepest first, with a, b, c, d of
  Mat 2 and that level's f1, f2 and sl:
  1. g = the larger of (|a| + |c|) and (|b| + |d|). m1 = |f1|. m2 = (|sl| + 1) x |f2|.
  2. w = 0 for a whole move; otherwise w = 2^-48 x ((m1 x |x|) + (m2 x |y|)).
  3. E = ((g + (2^-48 x (m1 + m2))) x E) + w.
  4. lx = (a x x) + (c x y). ly = (b x x) + (d x y).
  5. At the top level: if E is not zero, E = (E + (2^-52 x (|lx| + |ly|))) x (1 + 2^-50). The walk
     ends, handing back lx, ly and E.
  6. Below the top: x = lx + the first offset and y = ly + the second, each with the exact error of
     that addition, found by the error-free sum: s = v + o; v' = s - o; o' = s - v'; error =
     (v - v') + (o - o'). Then E = (E + the larger of the two errors' sizes) x (1 + 2^-50).
- **Wlk 4.** A point is placed by rounding lx and ly to nearest, each by Dbl 4, and then adding the
  top level's offsets as whole numbers (Len 3 or Chi 2). The allowance is handed back beside the
  result: the true place lies within it of the double that was rounded.
- **Wlk 5.** What the allowance promises: the true local distance, worked without error from the
  stored whole numbers and the true sine and cosine, differs from lx and from ly by at most E.
  Where E is exactly zero, every operation of the walk was exact. 2^-48 is 32 times 2^-53, the
  most one rounding loses in proportion; the brief writer's tally of one level's roundings comes
  to 14 of those, so the rest is head-room. Checked
  on 6,000 fixed-seed chains of one to four levels: the true value was never outside; the largest
  true error was 0.0944 of the allowance; the allowance was zero for 366, all of them exact. That
  is a sample and not a proof; the planner owes the bound (section 8).
- **Wlk 6.** Below the top level, a coordinate that is not zero and is smaller than 2^-512 or
  larger than 2^512 in size ends the walk with the refusal `walk_range`. Inside that range no
  operation of a level overflows or loses bits at the small end. A walk's results are therefore
  always finite.
- **Wlk 7.** Sizes of the allowance. For a corner of an A4 page through one level at ratios 1/1 it
  is about 3 x 10^-7 of a unit. It reaches a hundredth of a unit about 9 km out. At the far
  end of a length, 2^53 units, it is 32 units and more: the point (9,007,199,254,740,991, 0) turned
  45 degrees has lx 0x4336A09E667F3BCC, 6,369,051,672,525,772, and an allowance of about 35.
- **Wlk 8.** Worked, exact (Wlk 2). A 9 by 10 box turned one quarter turn: its corners go to (0,
  0), (0, 9), (-10, 9) and (-10, 0), nothing lost. A 100 by 50 box at ratios 1/3 and 1/3, one
  quarter turn, offsets 10 and 20: local distances run from -50/3 to 0 and from 0 to 100/3; the
  box is -7, 20, 10, 54, with -1/3 lost on the first low edge and +2/3 on the second high edge.
- **Wlk 9.** Worked, in doubles. Ratios 3/2 and 2/3, 30 degrees, skew 10 degrees, offsets 100 and
  -200: the point (1,000, 1,000) has lx 1,067.507202120751 and ly 1,386.1259294257807; it is placed
  at 1,168 and 1,186, lost +2,167,347,993,511/4,398,046,511,104 and
  -138,460,867,925/1,099,511,627,776. At a limit: the point (9,007,199,254,740,991,
  9,007,199,254,740,991) turned 45 degrees has ly above 2^53 - 1 and is refused by Numbers as
  `length_range`. The origin of any level's own space walks to lx 0, ly 0, E 0.

### 3.6 Outer boxes (T7; decisions 7 and 8)

- **Box 1.** It takes an object's geometry, a chain from the object's own space, and nothing else.
  It gives four whole numbers on the top level's outside grid: the low and high edge along each
  axis. It is a rebuildable answer and is never stored (T7).
- **Box 2.** How it is rounded outward. For each walked point the low candidate is lx - E and the
  high candidate lx + E, one subtraction and one addition. The lowest low candidate is rounded
  down and the highest high candidate rounded up, each once, by Dbl 4, with the cause `outer_box`;
  the top level's offset is then added as a whole number. The second axis is alike. On an upright
  chain the candidates are exact fractions and are rounded the same two ways.
- **Box 3.** Geometry, by kind (Document 4.4). A frame, a rectangle and a child page: the four
  corners of the size. A placement: the four corners of its crop. A line and a free curve: Crv 2
  to Crv 4. An ellipse and a rectangle with a corner radius: Crv 5 and Crv 6. A group, and
  anything else that holds objects as a group does: every point of every member, each through the
  member's own level and then the group's chain (decision 8).
- **Box 4.** The promises. The true object lies inside the box, edges included. Every point Wlk 4
  places for that object by that chain lies inside it. On an upright chain each edge is the exact
  edge rounded outward, and is the exact edge when that is whole. On any other chain an edge
  passes the true edge by less than one step plus twice the allowance.
- **Box 5.** Degenerate inputs. An object of no size, or a path whose points coincide, has a box
  whose low and high edges are equal. A scale of zero cannot come in (Six 2). No input is refused
  for being thin.
- **Box 6.** Worked. A 10 by 10 box at 45 degrees: -8, 0, 8, 15. A 200 by 100 box at 30 degrees:
  -51, 0, 174, 187, where the true low edge is exactly -50 and the true high edges are 173.205...
  and 186.602... (the cost in decision 7). A box 4,000,000,000,000 by 2,000,000,000,000 turned 1
  nanodegree: -35, 0, 4,000,000,000,001, 2,000,000,000,070; the true high first edge falls short of
  4,000,000,000,000 by 6.1 x 10^-10, the cosine's double there is exactly 1, and the allowance,
  about 0.015, carries the edge to the next whole number. A box 100 by 100 turned 30 degrees at
  offsets
  500 and 700, inside a group that is only moved by 1,000 and 2,000: its own origin lands exactly,
  with a zero allowance, and its box's low second edge is exactly 2,700.
- **Box 7.** At a limit. An edge outside the range of a length is refused by Numbers
  (`length_range`, or `child_step_range` on the child grid), and no box is handed back. An edge's
  loss may be a mark (Numbers decision 20).
- **Box 8.** Open, carried from gap 9c: whether what a child page holds can show outside it. Until
  Document says, a child page's box is the box of its own size.

### 3.7 Curves (D7)

- **Crv 1.** Shape work reads the kinds Document stores (Obj 7) and changes none except by a
  baking. At step 7 it answers for straight lines, quadratic curves and cubic curves, for whole
  ellipses, and for rectangles with a corner radius.
- **Crv 2.** The box of a line is the box of its two walked ends.
- **Crv 3.** The box of a quadratic or a cubic curve is the box of the true curve, not of its
  control points. The two ends are candidates as the chain's own working walks them (Wlk 2 or Wlk
  3), with their own allowances. Along each axis the curve is cut where its slope is zero. Those
  places need the square root of Trg 5, so on every chain, upright or not, the cut pieces are
  worked in doubles from control points walked by Wlk 3, and the control points next to each cut
  are candidates with a curve allowance. The plan fixes the order of operations and that
  allowance and shows its bound (section 8).
- **Crv 4.** Three promises bind whatever the plan fixes: the true curve lies inside the box; no
  edge lies outside the box of the walked control points taken with their allowances; and a curve
  with no place of zero slope along an axis gets its ends' edges on that axis. Worked: the cubic
  with points (0, 0), (0, 100), (100, 100), (100, 0) reaches 75 along the second axis, where its
  control points reach 100. Turned 30 degrees it runs from -15.032 to 86.603 and from 0 to 95.096:
  its box is -16, 0, 87, 96, where its control points' box is -50, 0, 87, 137. A cubic whose first
  coordinates are 0, 120, 90, 100 has no place of zero slope and runs from 0 to 100.
- **Crv 5.** An ellipse fills its size: its centre is at half the size, in half steps. On an
  upright chain its box is its size's box, exactly. On any other chain the box is worked from the
  walked centre and the walked ends of its two half-axes, with a square root. Worked: the ellipse
  in a 200 by 100 size, turned 30 degrees: -29, 27, 152, 160.
- **Crv 6.** A corner radius is drawn no larger than half the smaller side, whatever is stored (Obj
  8; card 4, P8-89). The box of a rectangle with a corner radius is the box of its four corner
  circles, each of the drawn radius and taken whole, as Crv 5: together they reach every edge the
  rounded shape reaches. On an upright chain that is the box of the rectangle, exactly.
- **Crv 7.** Open, carried from gap 14: the box of an arc and of a spline. Document draft 2,
  written the same day, proposes what each stores (its decision 32, Obj 7, Obj 9) and leaves to
  shape work whether an arc's radii reach its end and where a spline runs. This draft does not
  yet answer for either; draft 2 of this brief owes both. Until then shape work answers
  `kind_not_built` for them, by name.

### 3.8 Taking a matrix apart (I7 to I9; decision 9)

- **Apt 1.** It takes six doubles a, b, c, d, e, f. Not-a-number or an infinity anywhere is
  `not_finite`. Minus zero is taken as zero. A matrix and the same matrix times a constant are two
  different matrices, as in every format an importer reads (card 3, L116).
- **Apt 2.** Refusals, in this order after Apt 1. Any of a, b, c, d that is 2^64 or more in size, or
  not zero and below 2^-64 in size: `matrix_range`. The products a x d and b x c compared exactly,
  as whole numbers and powers of two, never as rounded doubles: equal is `flat_matrix`. A matrix of
  zeros, a zero column and a zero scale are all flat. a x d below b x c is a mirror.
- **Apt 3.** The fixed order (decision 2). r = the square root of ((a x a) + (b x b)).
  1. First scale: r, or -r for a mirror.
  2. Angle, in degrees: the arc tangent of (a, b); for a mirror, of (-a, -b).
  3. n = (a x c) + (b x d). t = (a x d) - (b x c).
  4. Second scale: t divided by the first scale. It is always above zero.
  5. Skew, in degrees: the arc tangent of (t, n); where t is below zero, of (-t, -n).
  6. Offsets: e and f.
- **Apt 4.** It hands back the unrounded six: two offsets, two scales, an angle and a skew, as
  doubles. It rounds nothing and stores nothing.
- **Apt 5.** The caller rounds each by name through Numbers (I7): the offsets to steps; the angle
  and the skew with the ratio 1,000,000,000/1; the scales by the rounding of a double to a ratio,
  which Numbers gains at step 12. An angle of 180 is stored as -180,000,000,000 (Numbers decision
  16). A skew that rounds to 90,000,000,000 in size is refused there as `skew_range`: that is I9's
  one result for an extreme skew. The true slant number at the edge is about 1.145915590 x 10^11.
- **Apt 6.** One matrix, one answer: the steps have no branch but the mirror's sign and no
  tolerance. Every six Document can store gives, by Mat 2 and then Apt 3, an angle and a skew that
  round back to the stored ones. Tried on 1,500 fixed-seed sixes: all came back; the first scale
  was within 2.8 parts in 2^53 of its ratio, the second within 5 parts in 10^13 (it is a
  difference of two products, and loses most near a quarter turn of skew).
- **Apt 7.** Worked, the angle and skew given as the nanodegrees they round to. (1, 0, 0, 1): 1, 1,
  0, 0. Mirror top to bottom (1, 0, 0, -1): -1, 1, 180 degrees stored as -180,000,000,000, 0, which
  is Six 3's own example. Mirror left to right (-1, 0, 0, 1): -1, 1, 0, 0. Half turn (-1, 0, 0,
  -1): 1, 1, -180,000,000,000, 0. A quarter turn stretched by 2 and 3, (0, 2, -3, 0): 2, 3,
  90,000,000,000, 0. A slant, (1, 0, 1, 1): 1, 1, 0, 45,000,000,000. The matrix of Mat 3's first
  case: first scale exactly 0x3FF8000000000000, second 0x3FE5555555555555, 30,000,000,000 and
  10,000,000,000.
- **Apt 8.** Worked refusals. (1, 2, 2, 4) and (0, 0, 0, 0): `flat_matrix`. (1, 0, 0, 10^-20) and
  10^180 on the diagonal: `matrix_range`. (1, 0, 10^12, 1) and (1, 0, 1.1460 x 10^11, 1): the skew
  rounds to 90,000,000,000 and Numbers refuses it; (1, 0, 1.1459 x 10^11, 1) gives 89,999,999,999.
- **Apt 9.** I8's comparing of where points land is the importer's, with Wlk 4 for the rebuilt six;
  which points it compares, and what it reports, are its brief's (step 12).

### 3.9 Baking (T5, T6; decisions 10 to 12)

- **Bak 1.** A baking takes stored whole numbers and hands back new whole numbers, with its report
  (Bak 9). It changes no document. Each new number comes from one named rounding by Numbers, with
  the cause `bake`; on an upright chain through several levels, Chi 12 may add its own
  `working_limit` rounding, which is reported too.
- **Bak 2.** Flattening a transform into points. It takes a path of lines, quadratic and cubic
  curves, or the four corners of a size, and a chain. Every point, control points too, is walked
  and placed by Wlk 4. Kinds are kept: the true image of such a curve is the curve of its walked
  points. Each new point lies within half a step, plus the allowance, of the true image along each
  axis, and so does every point of the curve. Points that were equal stay equal. Rounding may make
  two edges touch or cross that did not: this kind makes no new points and decision 12 does not
  bind it. An ellipse, a corner radius, an arc and a spline are `kind_not_built` here (Crv 7).
- **Bak 3.** Flattening a transform into a joined six (Grp 3): the six that does what the inner six
  and then the outer six did. Exact in two cases.
  - *The outer six has no skew and ratios of one size s.* Ratios: s times the inner ratios (Rat
    3), the first with its sign changed if the outer first ratio is below zero. Angle: the outer
    plus the inner; for an outer mirror, the outer minus the inner (Ang 4). Skew: the inner; for an
    outer mirror, the inner with its sign changed.
  - *Both sixes are upright.* Angle: the sum. Ratios: where the inner angle is 0 or 2 quarter
    turns, outer first times inner first and outer second times inner second; where it is 1 or 3,
    outer second times inner first and outer first times inner second. Six 3 then gives the stored
    spelling.

  In both, the joined offsets are the inner offsets sent through the outer level by Wlk 2 or Wlk
  3 and placed by Wlk 4, the only rounding. A ratio product that will not fit is Numbers'
  `ratio_range`. Any other pair is `join_not_exact` (decision 10).
- **Bak 4.** Combining shapes. Not built at step 7. It waits for: a shape of several closed runs,
  for a result with a hole; a rule for what is inside a shape that crosses itself; and the list of
  combinings (gap 12). Fixed now: it keeps Bak 8; a curve it cuts into lines is cut so that the
  widest gap is at most a length the caller gives, never by a fixed count (the old 12 pieces to a
  curve, card 4, L117, measured no gap); it refuses by name, changes nothing when it refuses, and
  never asks the author to nudge a shape.
- **Bak 5.** Offsetting a path. Not built at step 7. It waits for a rule for corners. Fixed now:
  Bak 8; an offset that makes a path cross itself is mended or refused by name, never posted as it
  falls (card 6, L124).
- **Bak 6.** Outlining a stroke. Not built at step 7. It waits for paint: a stroke's width, joins
  and ends. Fixed now: Bak 8, and the stroke's instruction is kept by the change that bakes it.
- **Bak 7.** Turning text into outlines. Open, carried from gap 13. Shape work will bake an outline
  it is handed, by Bak 2, and asks no part for one. Which part hands it over waits for the seam.
- **Bak 8.** The two promises, for every baking that makes new points (decision 12). No two edges
  of the result cross or overlap unless their true edges did. A point that two pieces share, or
  that two results of one baking share, is rounded once and has the same whole numbers wherever it
  is used. The side of an edge a point lies on, and whether two edges cross, are worked exactly:
  lengths differ by less than 2^54 and a product of two differences is below 2^108, inside
  Numbers' 128 bits.
- **Bak 9.** The report. Every rounding's loss or mark, in the order of the points, each with its
  cause; the largest of them along each axis; the largest allowance; and the widest gap, zero when
  no kind was replaced. The widest gap is a length, rounded up by name from the double that bounds
  it. What the author is shown and what a record keeps are the door's and Record's (T5, T6).
- **Bak 10.** Limits. A result of more than 65,536 points is refused as `too_many_points`, and
  nothing is cut short (card 6, L123: the old count was checked only after the work). A result out
  of a length's range is refused by Numbers. A refused baking hands back nothing.

### 3.10 Refusals

A refusal is a returned value with a short fixed name (R10, H7, standard section 6). The names are
published. A refusal of Numbers is handed on under Numbers' own name, unchanged.

| Name | Cause | Met in |
|---|---|---|
| `not_finite` | A matrix entry that is not-a-number or an infinity | Apt 1 |
| `matrix_range` | A matrix entry too large or too small for any stored ratio | Apt 2 |
| `flat_matrix` | A matrix that squeezes the page onto a line or a point | Apt 2 |
| `walk_range` | A number on a walk's way outside 2^-512 to 2^512 | Wlk 6 |
| `join_not_exact` | Two sixes that do not join in whole numbers | Bak 3 |
| `kind_not_built` | An arc, a spline, or a kind a baking cannot yet take | Crv 7; Bak 2 |
| `too_many_points` | A baking's result above 65,536 points | Bak 10 |
| Numbers' own | A length, a child-step count or a ratio out of range | Dbl 4; Box 7; Bak 3 |

## 4. The four questions (A6), and the author (A7)

1. **What goes in the journal?** Nothing: shape work writes no record. A box, a matrix and an
   unrounded six are rebuildable answers (T7). A baking's whole numbers reach a record only inside
   the change that carries them, with the earlier values beside them (T6); its report is whole
   numbers, fractions and fixed names a record may keep as they stand.
2. **Where does it round?** Nowhere itself. It asks Numbers, in three places: a box edge, down or
   up, cause `outer_box` (Box 2); a placed or baked point, nearest, with the cause `bake` when
   baking and the caller's cause otherwise (Wlk 4, Bak 1); and a widest gap, up (Bak 9). The
   caller of Apt 4 rounds the unrounded six.
3. **What shows before it settles?** Nothing of its own: every operation finishes at once. A turn
   in progress is the window's, in free doubles, and stores nothing (T4). The window's quick
   answer may differ from the settled box by a hair, since its sine is not this one (gap 15); the
   settled box replaces it (P3).
4. **What does its cache depend on?** It has none. A caller's kept box depends on exactly: the
   object's own geometry (size, points and kinds, corner radius, crop); for a group, the same for
   every member at every depth, with each member's six; every six and both grids of every level
   of the chain; and nothing else. Not the camera, the selection, the page's other objects or the
   order of work. Under decision 3 it does not depend on the program's version.

**A7 applies in part.** The author never calls this part, but sees two of its answers at once:
the box of a turned thing, and what a dissolving did. The session is the Document brief's, taken
on from its step 7. Group [10] on page [3] has offsets 2,880,000 and 2,880,000; it holds frame [4]
at 0 and 0, 14,400,000 by 7,200,000, and placement [9] at 0 and 8,640,000, ratios 1/2 and 1/2, crop
left 7,315,200, top 0, 14,630,400 by 14,630,400.

1. **Types 15 degrees for the group.** Sees both turn about the group's corner, and the selection
   box grow. Shape work gives: frame [4]'s box 1,016,502, 2,880,000, 16,789,332, 13,561,661; the
   picture's box 2,283,460, 12,172,255, 11,242,715, 21,131,510; the group's box 1,016,502,
   2,880,000, 16,789,332, 21,131,510, which is 15,772,830 by 18,251,510 units. The low second edge
   is exactly the group's offset, since the frame's corner sits on the group's origin. The other
   edges are the true edges rounded outward; their allowances are below 10^-6 of a unit.
2. **Dissolves the group.** Sees nothing move. The group's six has no skew and ratios of one size,
   so both joins are exact (Bak 3). Frame [4]: ratios 1/1, 15,000,000,000 nanodegrees, offsets
   2,880,000 and 2,880,000, nothing lost. Placement [9]: ratios 1/2 and 1/2, 15,000,000,000
   nanodegrees; its offsets walk to the local distance -2,236,196.549685779 and
   8,345,599.13913755, placed at -2,236,197 and 8,345,599, lost -483,521,213/1,073,741,824 and
   -149,397,807/1,073,741,824, so its offsets are 643,803 and 11,225,599. The report names those
   two losses. The picture now sits up to half a unit from where it was: its box is 2,283,460,
   12,172,255, 11,242,714, 21,131,510, the high first edge one unit lower.
3. **Undoes.** Sees the group back. The earlier sixes come back from the record (T6); nothing is
   multiplied back, and the picture's box is again the one of step 1.
4. **Stretches a group to ratios 2/1 and 1/1, turns a member 15 degrees, and dissolves it.** Sees a
   refusal that names the group: the join is not exact (`join_not_exact`, decision 10).

## 5. The look-backs, written in (A5)

Each line gives the old fact, the trap, and what holds it here.

- **Card 1: L106.** The old precision note named none of fast-math, fused multiply-add, sum order,
  the machine's functions or threads; no build setting, lint or test held any of them, and one
  comment assumed IEEE arithmetic was enough. No fault from a varying order was found. Here: Str 1
  to Str 6; the faults of section 6.
- **Card 1: L107.** No geometry answer was ever compared across two machines; one hand-run trial
  compared two targets; debug and release were compared for one digest only. A browser and a
  server did one conversion in two spellings and disagreed on 116 of 601 page edges, which moved a
  hash (P8-140). Minus zero made one geometry two (P8-199, P8-226, P8-237). Here: one working for
  one question (Mat 5, decision 1); Str 4; Str 6; and "every machine" said to be unproved.
- **Card 1: L108.** The newer engine numbered its outer-box method, at 1; the number never moved,
  nothing read it, and no test covered a changed one. Here: decision 3 leaves no method to number;
  a kept box is rebuilt, never compared with a saved one (T7).
- **Card 2: L109.** A table of 901 doubles from a 60-digit series, and 59 whole-number constants:
  neither generating program is in the old tree, neither was tested against more places, and
  neither worst error is known. Open in the card and carried as open: those two errors will never
  be known and nothing here needs them. Here: decision 3; Trg 7.
- **Card 2: L110.** Tests held quarter turns, a rising sine over 901 angles and whole turns added;
  not the sign of a negative angle, not the squares, not the mirrors. Here: Trg 2 over every
  listed angle and a fixed-seed sample; Trg 3 says what the squares do.
- **Card 2: L111.** A tangent as sine over cosine, refused at a quarter turn; the machine's square
  root and hypotenuse in importers; the machine's arc tangent in the window. Here: decision 4;
  Trg 4 to Trg 6.
- **Card 2: L112.** Drawing, export and the box took one sine, and no drawn point left its box; no
  test said so. Here: Box 4's second promise, tested; the window's own sine is gap 15.
- **Card 3: L113.** The older matrix type bounded every entry at 10^6 and was used by nothing; an
  importer kept two running matrices that read a bad operand two ways; a rewritten form lost its
  matrix and drew a hundred times too large (P8-509). Open in the card: no test measured where a
  point landed through written-out levels. Here: Wlk 5 measures it; Mat 5 leaves combined matrices
  to their first caller.
- **Card 3: L114.** The one old take-apart split a matrix into a turn-or-mirror part and a
  stretch, with two cut-offs of 16 and 64 machine epsilons, and never met a slant near a quarter
  turn (open in the card). Here: Apt 2 and Apt 3, with no cut-off; Apt 5 and Apt 8 for that slant.
- **Card 3: L115.** Some forty tolerances, and one question judged by 10^-6 in one place and exact
  zero in another. Here: decision 13.
- **Card 3: L116.** Minus zero folded in some places and not others; not-a-number refused on
  entry, with 27 cases tested; a matrix times a constant made one. Open in the card: the old
  window. Here: Str 4; Apt 1.
- **Card 4: L117.** Boxes came from control points, called "a theorem", and could be looser than
  the curve; a bevel fell 0.31 point short by sampling; combining cut each curve into 12 lines.
  Open in the card: no box from true extremes, no length, no true crossing existed. Here: Crv 3
  and Crv 4; Bak 4.
- **Card 4: L118.** Three constants for a quarter circle, and the gap measured nowhere. Worked
  here, as arithmetic: one cubic curve with the constant 0.5522847498 lies outside the true
  quarter circle by 0.00027253 of the radius, 83.1 units on a radius of 6 points and 3,924 units,
  27 micrometres, on a radius of 100 mm. Here: Bak 9's widest gap; Crv 5 works an ellipse's box
  without replacing it.
- **Card 5: L119, L120.** The older box ignored the turn, in the page check, collisions, picking
  and a group's box; no ledger row and no test. The newer box took no stroke. Here: Box 3 for
  every kind through every chain; decision 8.
- **Card 5: L121.** The newer box passed its own turned rectangle by less than a unit, but against
  the true sine nothing was bounded (open in the card). A 9 by 10 picture turned a quarter turn
  about its middle got an uneven box. A turn was refused when an edge passed 2^53. Here: Box 4; Wlk
  8, where the turn is about the origin and the box is exact; Box 7.
- **Card 6: L122, L123.** Stored results kept no instruction and reported no loss but a word on
  screen; points were rounded to four decimals at each edit; a result past 4,096 points was
  refused after the work. Open in the card: no gap was measured. Here: Bak 1, Bak 9, Bak 10.
- **Card 6: L124.** Touching edges gave no crossing; an odd count of crossings was refused with
  "nudge a shape a hair"; a path crossing itself was unchecked (open in the card). Here: decision
  12; Bak 4, Bak 5, Bak 8.
- **Card 6: L125.** Geometry was held bit for bit only on squares; no seeds; no second tool for
  shapes. Here: section 6.
- **Earlier cards.** C, L29: a quarter turn of 9 by 10 as -6, -5, 5, 5 (Wlk 8). C, L30: a skew of a
  quarter turn refused (Apt 5). G, L47: an ellipse stored as four curves (Crv 5). H, L49 to L52:
  importers refused or dropped a turned matrix (Apt 3 takes one).

**Answered "not found", so not asked again:** either generating program, and either method's
worst error (L109); a test of the squares (L110); a comparison across browsers (L106); a second
machine (L107); a slant near a quarter turn (L114); a box from true extremes, a curve's length, a
true crossing of two curves (L117); a measured gap (L118, L123); a fault row for an unturned box
(L120); outlining a stroke, anywhere (L122); a self-crossing input (L124); a seed (L125).

## 6. Proofs this part owes

**Rules that apply at step 7:** X1 to X12. Each case cites its rule and its statement here. The
cases must fit the budgets of B3; the sine by long working is slow, and the planner says how the
Quick gate stays inside 30 seconds.

**X7.** The worked numbers here are expected results. The brief writer worked each by script
(section 8). Those that are true values (Trg 3, Wlk 8, the boxes of Box 6 other than their
allowances, Crv 4, Crv 5, Apt 7) hold for any sound working. Those that are doubles of the fixed
order (Mat 3, Wlk 7, Wlk 9, the session's losses) hold only under decisions 2, 3, 6 and 7 as
recommended.

**X8.** "Never" is checked against every item that can be listed: every kind of geometry, every
refusal name, every direction, each of the 360 whole degrees, every exact fact of Trg 2 at every
eighth of a turn. A claim over every angle or every chain cannot be listed: there the proof is
the definition (decision 3) or the bound (Wlk 5), and a fixed-seed sample only guards a later
change.

**X11.** As Str 6. The saved bits cover every operation that hands back a double: sine, cosine,
slant number, arc tangent, the four entries of Mat 2, and lx, ly and E of Wlk 3. The second build
has a build folder of its own inside the worktree's (B5). X11 joins the Deep gate at this step
(B2); its time cannot be known before the crate exists, so the builder brings a measured time for
the budget ruling (B3), as the triage of steps 4 to 7 asks (its shape gap 3).

**X6: faults the tests must catch.** A minimum; the case writer adds one for any other rule cited.

- F3: use a fused multiply-add in Mat 2, step 3; take the machine's sine; sum Wlk 3's step 4 in
  the other order; return the sine of 180 degrees as a small number instead of 0.
- F7, X11: make the second build differ from the first in one entry's last bit.
- N6: walk an upright chain in doubles. N7: round at a middle level of an upright chain.
- T1, I7: slant the second axis; turn before the slant; swap c and b.
- T2: keep a box from an earlier call. T3: apply a group's six to a member twice.
- T5: round a baked point twice; drop a loss from the report; give two equal points two places.
- T6: change the path that was handed in.
- T7: round a high edge down; drop the allowance; take a curve's box from its control points; take
  a group's box from its members' boxes; add the top offset before rounding.
- I9: judge "flat" by a tolerance; give a mirror a second scale below zero; let (1, 2, 2, 4)
  through.
- H7, R10: hand back an infinity instead of `walk_range`; refuse under the wrong name.
- G1: hand out minus zero in a matrix entry.

**X10, by repetition.** 400 quarter turns of a box by Wlk 2 end at its start, the first three
checked beside it. A box worked 1,000 times gives the same four numbers. For 1,000 fixed-seed
sixes, Mat 2 then Apt 3 then the nearest nanodegree gives back the angle and the skew, and the
outward step is proved apart by Mat 3's saved bits (X9). 400 joins of a quarter turn by Bak 3 end
at the first six.

**X12.** Seeds are fixed and written in the cases. This brief's own samples used 20261210.

**Not provable until a later part exists:** that "every machine" gives the saved bits, until a
second machine runs them; that placement work asks for the walk and builds none of its own (step
9); that the window's drawn points lie in the settled box (step 10); that an importer rounds the
unrounded six and reports (step 12); Bak 4 to Bak 8; that a record keeps what T6 asks.

## 7. Left out on purpose

- **A point along a curve, a split, a length, the nearest point to a click.** The window's, in free
  doubles, until a strict caller needs one (card 4, L117 lists where the old ones ran).
- **Text flowing round an outline, not a box.** T7 gives the seam a box.
- **A fixed point other than the origin.** Document decision 4; a turn about the middle is the
  window's arithmetic at release (T4).
- **A box that takes in paint; a hit test; whether a thing is on its page.** Decision 8; the window;
  D4 keeps an object wherever it lies.
- **A simple ratio for a scale found from a double.** I6, step 12.
- **Timings.** No timing from the old machine is trusted (B3, P5).

## 8. What this draft has not verified

- **The script.** Every worked number came from scripts kept outside the repository, run with
  `python -I` on 2026-12-10: `trig.py` (sine and cosine in 320-bit whole numbers), `walk.py` and
  `numbers.py` (Mat 2, Wlk 3, boxes, the sample), `apart.py` (Apt 3, curves, the quarter circle)
  and `ellipse.py`. Python's doubles stand in for the crate's; no Rust was written or run.
- **The allowance is tested, not proved.** Wlk 5's sample is 6,000 chains. The planner owes a
  written bound for Wlk 3, and a method with its bound for Crv 3, Crv 5 and Crv 6. If the bound
  needs a larger constant than 2^-48, the worked allowances of Wlk 7 and Box 6 change, and an edge
  that lies within the allowance of a whole number may change by one step.
- **No angle is shown to round wrongly, and none is shown not to.** Decision 3 rests on the builder
  carrying enough places and checking the margin for each angle; the brief writer checked the
  angles of Trg 3 and two samples of 20,000, not all 360,000,000,000.
- **The language.** Not checked here: that the compiler never fuses a multiply and an add unasked,
  that its square root is the IEEE one on every target, and that its cast of a large whole number
  rounds halves to even. Str 6's two builds and Trg 5's case are the checks.
- **The newer drafts.** Written against Numbers draft 3 and Document draft 1, as ordered. Both
  changed in the working tree meanwhile. Not yet taken in: Numbers decision 21 (new), under which
  a rounded local distance need not itself be a count, while Wlk 4 and Box 2 here ask Numbers for
  a count and add the origin after, so a local distance out of range is refused even where its
  sum would fit; and Document decision 32, Obj 7 and Obj 9, which give arcs and splines a stored
  form (Crv 7). The triage of steps 4 to 7 was found after drafting; its eight shape gaps are
  matched to this brief at the end of the gaps file.
- **Not run:** the gate, the map tool, and any check but `typos` on this file and the gaps file.
