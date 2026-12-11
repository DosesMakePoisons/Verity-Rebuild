# Shape work: the brief for step 7

**Draft 2, 2026-12-10. Proposed; not ruled.** The owner wants step 7 ready to rule ahead of its
turn, and the lead asked for this draft the same day. Draft 1 was read blind
(`docs/reviews/SHAPE_WORK_BRIEF_BLIND_READ.md`): its arithmetic held, but it was behind the guide
as ruled on 2026-12-10, and it left curves, one refusal and several proofs unfinished. Draft 2
builds on the ruled Numbers rules, gives the curve workings in full, and answers every numbered
finding (section 9). Shape work is the part that does strict-double geometry. A planner, a case
writer and a builder will build from this text alone, and nothing is built before he rules.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`. L106 to L125 are the
look-backs in `SHAPE_WORK_LOOKBACKS.md`, answered by cards 1 to 6 (`docs/lessons/LESSON_SHAPE_1.md`
to `6`). "Gap 1" to "gap 15" are `SHAPE_WORK_GUIDE_GAPS.md`. "The triage" is
`docs/reviews/GUIDE_BLIND_READ_TRIAGE_STEPS_4_7.md`. The Numbers brief is **ruled** (2026-12-10,
every decision); its statements are cited by name: Len 3, Chi 9 to Chi 12, Ang 6, Dbl 1. The
Document brief is draft 3 and unruled; its statements are cited by name too: Six 3, Grp 3, Obj 7.

**Words.** These are not in guide section 2 and would go there first (H10). A **path** is a run of
**pieces**, each a straight line or a curve, each starting where the last ended. A **chain** is the
list of levels a point crosses, deepest first, from an object's own space up to the space asked
for. A **whole move** is a level whose ratios are 1/1 and 1/1, or -1/1 and 1/1, whose angle is a
whole count of quarter turns, whose skew is zero, and which does not change grid: it sends whole
numbers to whole numbers. The **slant number** of a skew is its sine over its cosine. A matrix is
**flat** when it squeezes the page onto a line or a point. The **allowance** is a bound on what a
working in doubles may have lost (decision 7). An **unrounded six** is six doubles found by taking
a matrix apart, before Numbers rounds them. The **widest gap** is the greatest distance between a
curve and what a baking put in its place. **Saved bits** are expected doubles kept in the
repository, written in base 16. Two words here change words the guide has ruled, and decision 15
asks for them: a **level** here is any object's six with the grid inside it and the grid outside
it, where the guide's is a child page only; and **upright** here also names a level whose angle is
a whole count of quarter turns and whose skew is zero, and a chain of such levels.

A matrix is written as six numbers a, b, c, d, e, f. It sends the point (x, y) to
(a x + c y + e, b x + d y + f). Doubles are written by their 64 bits in base 16. A box is always
written low first edge, low second edge, high first edge, high second edge.

## 1. Decisions for the owner

Every item is **proposed**. Parts he may rule apart are lettered. Each gives the recommended
answer, the reason, the cost and the other choice. Decisions 1(a) and 2 ask him to change
something he has already ruled, and say so.

1. **Who answers for an upright chain (gap 1).**
   - (a) **This asks for a change to a ruled rule.** N7 says "placement work's own walk through
     nested levels is first proved at step 9", and ruled Numbers decision 11 and Chi 8 have
     placement work build the walk of Chi 12. Recommended: shape work builds that walk at step 7
     and answers for every chain; placement work asks it. N7's line would read "shape work's
     walk through nested levels is first proved at step 7". Reason: N6 promises that quarter
     turns and flips are exact, and one part must decide which working a chain gets, or two parts
     make one test twice (card 3, L115, item 5). In doubles, a 100 by 50 box at ratios 1/3 turned
     a quarter turn gets the box -7, 19, 11, 54; exactly it is -7, 20, 10, 54 (Wlk 8). Cost: a
     ruling is changed, and shape work holds whole-number work. Other choice, which changes
     nothing ruled: withdraw. Shape work then takes only a chain with a real turn or a skew and
     answers `chain_is_upright` for the rest; Wlk 2 leaves this brief for placement work's; and
     until step 9 nothing can give the box of an unturned object.
   - (b) **Where a chain with one level that is not upright turns to doubles.** Recommended: the
     whole chain is walked in doubles. The triage (its shape gap 6) recommends exact work up to
     the first level that is not upright, and doubles from there. Reason for the whole chain: an
     exact fraction must itself be rounded to become a double, one more rounding and one more
     conversion to prove; and whole moves below a turn are exact in doubles already (Wlk 5). Cost:
     a scale below a turned level is worked in doubles, about one part in 2^53 less true. Cost of
     the triage's answer: a new conversion, fraction to double, which G1 as ruled keeps out of
     Numbers.
2. **How a rounded double takes its origin (N3, N7). This asks for a change to a ruled
   statement.** N7 says a rounded distance need not itself be a count; only the place, with its
   origin added, must be. Ruled Chi 11 takes the origin for a fraction. Ruled Dbl 1 of Numbers,
   the rounding from a double, takes none and checks the rounded distance itself. Recommended:
   Dbl 1 gains an origin as Chi 11 has: the origin is added to the rounded whole number and the
   range is checked on that sum alone. Reason: N7's sentence then holds on a turned chain as on
   an upright one. Cost: a ruled statement of a part built at step 1 changes at step 7. Other
   choice: leave Dbl 1 as ruled. Shape work then rounds the distance and adds the origin by Len 3
   or Chi 2, and a place whose local distance is past a length's range is refused on a turned
   chain though the place would fit (Wlk 9); that is 62,550 km out.
3. **Sine and cosine are fixed by the true value (gap 4).**
   - (a) For every whole number of nanodegrees, Verity's sine is the double nearest the true
     sine, and its cosine likewise (Trg 1). Reason: any sound working gives the same bits, so the
     case writer can work every expected value alone with a tool that carries more places, which
     no old test did (card 2, L109). Cost: slower than a table; the long working's time in the
     Quick gate is not known until it is built (B3). Other choice: a fixed method, every step and
     constant written in the plan, its results saved; the method is then a published thing.
   - (b) **The proof accepted for "every angle".** Recommended: the working carries its own
     error bound, written out in the plan, and widens its places until that bound shows which
     double is nearest. It always ends, because no true value lies half way (Trg 1 gives the
     reason). The gate then checks a list and a sample (section 6); it does not prove every
     angle, the working's written bound does. Other choice, which he may ask for as well: one run
     over all 45,000,000,001 angles of the first eighth of a turn, against a second working, kept
     with its program. Cost: hours of machine time once, outside any gate.
4. **The other functions (gap 3).**
   - (a) **The slant number is one division, sine by cosine** (Trg 4). The triage proposes for F3
     "Verity's own sine, cosine, tangent and arc tangent": a tangent of its own. Reason for the
     division: it adds no method and no proof, and is within about 3 parts in 2^53 of the true
     tangent. Cost: it is not the nearest double to the true tangent. Cost of the triage's
     answer: a third function to define, prove and save.
   - (b) **The square root is the one IEEE 754 fixes,** the double nearest the true root (Trg 5).
   - (c) **The arc tangent of two numbers, in degrees, is Verity's own, by a method fixed in the
     plan,** within 2^-43 of a degree of the true direction, about 0.00011 of a nanodegree (Trg
     6). Reason: taking a matrix apart needs it (card 2, L111), and its angle is rounded to a
     whole nanodegree straight after. Costs: the method is published; and where a true angle lies
     within that bound of half a nanodegree, the method decides which neighbour is stored, and at
     the edge of a skew whether there is a refusal (Apt 8). Other choice: by the true value, as
     decision 3; its two inputs make that far harder to show.
5. **What strict forbids, and how the crate proves it (gap 5).**
   - (a) **The list:** Str 1 to Str 5.
   - (b) **The proof:** a lint list that bars each forbidden thing by name; saved bits for a
     fixed list of inputs to every working that makes a double (section 6); and a second build,
     fully optimised and free to use every instruction of the test machine's processor, which
     must give the same saved bits. The lint and the saved bits carry the proof. The second build
     guards against a compiler or a setting that later breaks Str 1; as far as is known the
     present compiler never fuses a multiply and an add unasked, so that build is expected never
     to differ. Cost: a saved file no person can judge by eye (X7); the case writer's own working
     stands in for the eye. "Every machine" stays unproved until a second machine runs the list.
     Other choice: the two builds compared with each other only, as X11 reads today.
   - (c) **X11's time in the Deep gate.** The triage (shape gap 3) asks the brief to bring a
     timing for the budget ruling (B3). Recommended: the builder measures it once the crate
     exists and brings it before X11 joins Deep. No timing can be given now: no code exists, and
     B3 trusts none from another machine. Other choice: the owner sets a figure now and the build
     is held to it.
6. **How a whole number becomes a double.** Two named conversions and no other: a count, which is
   exact (Dbl 1), and the top or bottom of a ratio, which rounds to nearest with halves to even
   above 2^53 (Dbl 2). Reason: H5 wants each conversion named. Cost: a ratio's double can be up to
   3 parts in 2^53 from the ratio. No other choice is offered: G1 as ruled lets no double into
   Numbers, so Numbers cannot hand one out.
7. **The walk in doubles, and its allowance (gap 9e).** Wlk 3 fixes every operation and its
   order. Beside each point the walk carries an allowance, a bound on the distance between the
   double and the true place, and a box edge is moved outward by it before Numbers rounds it.
   Where the allowance is zero the working was exact. Reason: with it, "the box holds the object"
   is true whatever the doubles lost. Costs, all of them: (i) an edge that is truly whole on a
   turned chain moves one step out wherever the working could not show itself exact: a 200 by 100
   box turned 30 degrees has its true low edge at exactly -50 and its box says -51; (ii) the box
   of a single point is one or two steps wide, not a point (Box 5); (iii) **the formula is tested
   and not proved, and may move:** if the plan's written bound needs a larger constant, an edge
   within the allowance of a whole number changes by one step. He rules on a formula that may
   still change. Other choices: (a) no allowance: each edge is rounded outward from the double as
   it stands, and a box may miss its object by the working's error, at most about 10^-8 of a unit
   at an A4 page's corner; (b) track which entries are exact, so that 30 degrees gives -50: more
   code, and it changes answers.
8. **What an outer box holds (gap 9).**
   - (a) The object's geometry and nothing of its paint. Reason: paint is unruled. Cost: half of
     a wide stroke lies outside the box text flows round (card 5, L119, had the same). Other
     choice: wait for paint.
   - (b) A group's box is the box of everything its members hold, each point sent through the
     whole chain. Other choice: the box of its members' boxes, which is simpler and grows with
     every turned level.
   - (c) The caller names the level the box is wanted in. Other choice: always the page.
9. **Taking a matrix apart (gap 7; I7 to I9).**
   - (a) One fixed order of steps (Apt 3), so one matrix gives one unrounded six; a mirror is a
     first scale below zero (N6). Shape work hands back doubles and rounds nothing.
   - (b) **Flat is judged on the doubles the steps themselves use.** A matrix is flat when the
     product a x d and the product b x c, each rounded to a double, are equal. Reason: the same
     number then decides flat, mirror and the second scale, so the second scale is never zero
     and the three never disagree. Cost: a matrix whose two products differ by less than one part
     in 2^53 is refused as flat though exactly it is not. Other choice: compare the two products
     exactly, as draft 1 had; a matrix that is not flat can then give a second scale of zero.
   - (c) **The range of an entry.** Each of a, b, c, d is zero or from 2^-255 up to but not
     2^255 in size; outside is `matrix_range`. Reason: inside it no square, product or quotient
     of Apt 3 overflows or loses bits at the small end, so no scaling is needed. Every matrix Mat
     2 can make lies between 2^-200 and 2^110 (Apt 2). Cost: an entry of 10^80 or 10^-80 is
     refused, which no drawing means. Other choice: no limit, with entries scaled by powers of
     two first; more working to fix and prove.
   - (d) The caller rounds the six in a fixed order, and the first refusal met is the one handed
     back (Apt 5). A skew that rounds to a quarter turn is Numbers' `skew_range`.
10. **Joining two sixes (gap 8).** When a group is dissolved (Grp 3), a member's new six is
    worked in whole numbers in three cases, each exact (Bak 3): the group's six has no skew and
    ratios of one size; or it has no skew and the member is upright; or the member has no skew,
    ratios of one size and an angle of 0 or a half turn. Ratios, angle and skew then lose
    nothing, and only the two offsets are rounded. Any other join is refused as `join_not_exact`
    until Numbers can round a double to a ratio, at step 12. Reason: a 1:50 scale stays 1:50; a
    ratio made from a double does not (the double nearest a third is 6,004,799,503,160,661 over
    18,014,398,509,481,984). Cost: until step 12 a group cannot be dissolved when it is slanted,
    or stretched unevenly, and holds a member that is turned by other than a quarter turn,
    slanted, or itself stretched unevenly; nor a group that is slanted and holds a member turned
    a quarter turn. Other choice: bring that Numbers operation forward to step 7.
11. **Baking (gaps 10 and 12).**
    - (a) **What it reports:** the new whole numbers, each rounding's loss or mark as Numbers
      gives it, and, where a curve was replaced by another kind, the widest gap (Bak 9).
    - (b) **What step 7 builds:** flattening a transform, for paths of lines, quadratic and cubic
      curves and for the corners of a size, into points (Bak 2), and into a joined six in the
      three cases of decision 10 (Bak 3). An ellipse or a corner radius cannot yet be flattened
      into points. Combining shapes, offsetting a path, outlining a stroke and turning text into
      outlines are not built: Bak 4 to Bak 7 say what each waits for. Other choice: build them
      now on a guessed stroke and a guessed rule for what is inside a shape.
12. **One promise for a baking that makes new points (gap 11).** Rounding makes no crossing that
    was not there, and a point two pieces share is rounded once (Bak 8). Sides and crossings are
    judged exactly in whole numbers. The method named is snap rounding; it may bring two close
    edges onto one line, so "no overlap that was not there" is not promised. It binds nothing at
    step 7. Other choice: leave it to the brief that first builds a combining.
13. **No tolerance decides whether two numbers are equal.** The stated bounds are all listed here
    so none is hidden: the allowance, which only moves a box edge outward (decision 7); the arc
    tangent's 2^-43 degree, which can decide between two neighbouring nanodegrees and, at the
    edge of a skew, a refusal (decision 4c); the 2^-48 by which a curve is called free of zero
    slope, whose only effect is how tight a box is (Crv 3); the ranges of `matrix_range` and
    `walk_range`; and flat judged on rounded products (decision 9b). Reason: card 3 lists some
    forty old tolerances and six faults from them. No other choice is offered.
14. **Limits, causes and refusals.**
    - (a) A path holds at most 65,536 points (Document decision 23). A chain has no limit of
      length; a walk in doubles is refused as `walk_range` when a number on its way, the
      allowance among them, leaves 2^-512 to 2^512 (Wlk 6). Other choice: a limit on length.
    - (b) Numbers gains two causes, `outer_box` and `bake`, by the way its ruled decision 5
      gives: "a later part adds its own in its brief ... by changing Numbers, which the map points
      out". A rounding asked for by a box or by a baking always carries that cause, whatever grid
      it lands on. A matrix taken apart is rounded under its caller's cause, named in that
      caller's brief. Other choice: reuse `parent_grid`; a list of losses then cannot tell a
      baking from a placing.
    - (c) The refusals of 3.11 are published names.
15. **Words.** Those under "Words" above. Two change ruled words of guide section 2. "Level"
    would read "one object set in its holder, with its six and its two grids; for a child page,
    its scale ratio and its origin". "Upright" gains its second sense. Other choice: new words,
    "stage" and "square-on", and the ruled words stay as they are. The triage (finding 8.5)
    proposes words for "shape", "outline" and a drawn letter; this brief needs "outline" only in
    Bak 7.
16. **Curves, arcs and splines (gap 14).**
    - (a) The box of a quadratic or a cubic curve, an ellipse and a rounded rectangle is worked
      by the formulas of Crv 3 to Crv 6, given here in full. Cost: such a box is worked in
      doubles on every chain, so an edge that is truly whole may lie one step out even on an
      upright chain; N6's exactness is kept for objects with straight edges. Other choice: the
      box of the control points, which is exact on an upright chain and far too large (Crv 4).
    - (b) Document draft 3 (its decision 32, Obj 7, Obj 9) gives an arc and a spline a stored
      form and asks shape work two questions. Assumed answers, both proposed: an arc piece whose
      radii cannot reach its end point has both radii enlarged by the one factor that just lets
      them reach; a spline runs where its degree, points, weights and knots put it, from the knot
      numbered by its degree to the knot numbered by its count of points, and shape work mends
      none of them. Their boxes and bakings are not built at step 7 (`kind_not_built`) and come
      with the importer that first needs them, at step 12. Other choice: build them now on a
      stored form that is not yet ruled.

## 2. What the part holds, what leaves it, and what it rests on

**Holds** (section 9; F2, F3, T2, T3, T5, T7, I7 to I9): Verity's own sine, cosine and arc
tangent; the matrix of a level; the walk of a point through a chain, exact or in doubles; outer
boxes; the boxes of curves; taking a matrix apart; joining two sixes; baking; its one list of
refusals (H7). **Uses** Numbers and the plain types of Document, and no outside code (H8, H14). It
keeps no state: every operation is worked from its inputs alone (T2). F2 names "T7 and baking" as
the part's jobs; building and taking apart matrices are neither (gap 6), and are taken as meant.

**What leaves the crate.** The plan names the operations; this fixes what each hands back.

| Operation | Hands back | For |
|---|---|---|
| Place a point (Wlk 4) | Whole numbers, with losses and causes | Any part |
| Outer box (Box 1) | Four whole numbers, with losses | Any part |
| Bake, join (Bak 2, Bak 3) | Whole numbers or a six, with a report | Any part |
| Walk a point (Wlk 3) | lx, ly and E, as doubles | Strict-double callers; the cases |
| Matrix of a level (Mat 1) | Four doubles | Strict-double callers; the cases |
| Take apart (Apt 4) | An unrounded six, as doubles | Strict-double callers; the cases |

A strict-double caller is the text engine or an outside item (section 9). Placement work and the
door hold whole numbers only (F1, H3) and call the first three alone. Sine, cosine, slant number
and arc tangent are reached by the cases through the last three, or made public for the cases if
the plan needs it.

**Not in this part, and why:** any rounding (Numbers; G1 as ruled); what is stored and any change
to it (Document; a baking's result reaches the document as a change the door carries, and the
earlier values are that change's to keep, T6); which chain to walk and where frames sit
(placement work, step 9); drawing, dragging, snapping and quick answers (the window, in free
doubles, F4, F7); fonts and letter outlines (the text engine, S3; gap 13); importers' choices
(step 12).

**Ruled, and used as ruled:** lengths within 2^53 - 1, so a count is an exact double (N1; Dbl 1);
halves away from zero, and a distance rounded before its origin is added (N3; Wlk 4, Box 2); a
flip is a ratio below zero and a positive angle turns the first axis toward the second (N6; Mat
2, Apt 3); the ranges of an angle and a skew (N5; Trg 1, Apt 5); marks (N3; Bak 9); 1,000 child
steps (N7; Dbl 3); a double reaches Numbers as its bits (G1; Dbl 4); one rounding at the top where
the working fits, and a bound on the asked side where it does not (N7; Wlk 2); a rounded distance
need not be a count (N7; decision 2).

| Rests on (unruled) | What here leans on it | If he rules the other way |
|---|---|---|
| Document 3: own space; the order of the six | Mat 2, Apt 3, Bak 3 | Those, and each matrix |
| Document 4: a turn acts about the origin | Wlk 8, the session | The worked boxes |
| Document 6: second ratio above zero | Mat 1, Apt 3, Bak 3 | Apt 3's step 4 and Bak 3's signs |
| Document 5, 25C, Fig 3: sizes and crops | Box 3 | The list of Box 3 |
| Document 23: 65,536 points | Bak 10 | Another number |
| Document 32, Obj 7, Obj 9: curves | Crv 1, Crv 7 | Decision 16(b) |

Assumed of Document decision 3, in full: the first axis runs right and the second down; a point
is scaled, then slanted (the first coordinate gains the second times the slant number), then
turned about the origin of the object's own space, then moved.

## 3. The behaviour

Statements are numbered so a case can cite them. Names of types and operations are the planner's.

### 3.1 Strict (F3, F7, X11; decision 5)

- **Str 1.** The crate's only arithmetic on doubles is add, subtract, multiply, divide, square
  root, change of sign, size (absolute value) and compare. Each is the IEEE 754 result for 64-bit
  doubles, rounded to nearest with halves to even, of its two operands as written. Where this
  brief gives an order of operations, that order is the behaviour; elsewhere the plan gives one.
  Also allowed, and not arithmetic: reading a double's 64 bits, making a double from 64 bits,
  and asking whether a double is finite. Whole-number work on those bits is allowed.
- **Str 2.** Forbidden, each barred by name in the crate's lint list where a lint can see it:
  - any compiler setting or mark that lets double operations be reordered, merged, dropped or
    worked with less care (fast-math, in any form);
  - a fused multiply-add, whether called or made by the compiler from a multiply and an add;
  - every function of the machine or the language on doubles beyond Str 1: sine, cosine, tangent
    and their inverses, powers, exponents, logarithms, hypotenuse, cube root, the remainder of
    two doubles, the turning of degrees into radians, and the language's own smaller-of-two and
    larger-of-two, whose answer for zero against minus zero is not fixed;
  - 32-bit floating point, and any working wider than 64 bits;
  - the language's cast from a double to a whole number, and its floor, ceiling and rounding of
    doubles: a double becomes a whole number in Numbers alone (Dbl 4);
  - threads started by the crate, unordered collections (H4), and any reading of the clock, the
    machine's settings or a random source.
- **Str 3.** A sum of several numbers is taken in the order written; a loop over points, pieces or
  levels runs in the caller's order (F3). The smaller or larger of two doubles is found by
  compare. The same call gives the same bits from any thread.
- **Str 4.** Not-a-number and the infinities never come out of an operation whose inputs are valid
  whole numbers and sixes: Wlk 6 refuses first. They can come in only as a matrix's entries, and
  are refused (Apt 1). Minus zero is taken as zero wherever a double comes in, and no double this
  brief names is handed out or saved as minus zero: each is made zero where its statement says.
  The crate never meets a number so small that a processor set to treat small numbers as zero
  would change it: Wlk 6 and Apt 2 keep every number far above that size.
- **Str 5.** The crate holds no free-double code (F7). The builder sets nothing more: a separate
  crate is the whole of it, and the workspace's compiler settings are the crate's.
- **Str 6.** The proof is decision 5(b), each part in the gate, as section 6 sets out.

### 3.2 Numbers in and out (H5; decisions 2 and 6)

- **Dbl 1.** A length's count, a child-step count, and a half of one, become doubles exactly: every
  whole number up to 2^53 - 1 in size is a double (N1), and so is its half. This is the first of
  two named conversions (decision 6).
- **Dbl 2.** A ratio becomes the double of its top divided by the double of its bottom. The
  conversion of a top or a bottom is the second named conversion: it rounds to nearest with
  halves to even when the number is above 2^53. Then one division. 1/2 is 0x3FE0000000000000; 2/3
  is 0x3FE5555555555555. The language's cast from a whole number is allowed in those two
  conversions and nowhere else, each with its reason written beside it.
- **Dbl 3.** Where a level's inside is on the child grid and its outside on the unit grid, each of
  its two ratio doubles is then divided by 1,000; in the reverse case, multiplied by 1,000. That
  is a second operation, never one division by the bottom times 1,000. 1/1 with child steps
  inside is 0x3F50624DD2F1A9FC. Nothing else in a level depends on its grids.
- **Dbl 4.** A double becomes a whole number only by Numbers' rounding from a double. Shape work
  passes the bits, the ratio 1/1 of the grid landed on, a direction, a cause and, under decision
  2, the origin: a count on that grid. Numbers adds the origin to the rounded whole number and
  checks the range on the sum. The result, the loss or mark, and any refusal (`length_range`,
  `child_step_range`) come back as Numbers gives them. An angle and a skew never become doubles
  of degrees on the way in: Trg 1 takes the whole number.

### 3.3 Sine, cosine and the rest (F3; decisions 3 and 4)

- **Trg 1.** Sine and cosine take an angle or a skew, a whole number of nanodegrees (N5), and hand
  back a double: the double nearest the true value. No true value lies half way between two
  doubles. The reason: such a half-way value is a fraction, and the sine of a whole number of
  nanodegrees is a fraction only where it is 0, 1/2, 1 or their negatives, which are doubles
  themselves (a known result on the sines of rational parts of a turn).
- **Trg 2.** Exact facts, required whatever decision 3 becomes, and held for every angle because
  the turning into the first eighth of a turn is whole-number work:
  - at 0, 90, -90 and -180 degrees the sine and cosine are exactly 0, 1 or -1;
  - the sine of 30 degrees and the cosine of 60 are exactly 1/2; at 45 degrees the two are equal;
  - the sine of an angle with its sign changed (Ang 4) is the sine with its sign changed, and the
    cosine is the same; the cosine of an angle is the sine of that angle plus a quarter turn; the
    sine of a half turn less an angle is the sine of the angle. Each is equality of bits;
  - no result is minus zero, and none is above 1 in size.
- **Trg 3.** Worked, each from 320-bit whole-number working checked a second way to 80 places; the
  blind read worked all of them again two ways of its own. At 15 degrees: sine
  0x3FD0907DC1930690, cosine 0x3FEEE8DD4748BF15. At 30: sine 0x3FE0000000000000, cosine
  0x3FEBB67AE8584CAA. At 45: both 0x3FE6A09E667F3BCD. At 10: sine 0x3FC63A1A7E0B738A, cosine
  0x3FEF838B8C811C17. At 1 nanodegree: sine 0x3DB330AA445BE653, cosine exactly 1
  (0x3FF0000000000000). The cosine is exactly 1 for every angle up to 603 nanodegrees in size; at
  604 it is 0x3FEFFFFFFFFFFFFF. At 89,999,999,999: sine exactly 1, cosine 0x3DB330AA445BE653. So
  the squares do not sum to exactly one. Sample S1 (section 6): sine squared plus cosine squared,
  in that order in doubles, was within 2^-52 of one and exactly one for 15,528 of 20,000 angles.
  No operation may assume that sum is one.
- **Trg 4.** The slant number of a skew is its sine divided by its cosine, one division. At 0 it is
  exactly 0; at 45 degrees exactly 1; at 10 degrees 0x3FC691E1EBC5CBBD. The largest, at
  89,999,999,999, is 0x422AAE306D722A26, about 57,295,779,513.
- **Trg 5.** The square root of a double is the double nearest the true root. Whatever supplies it,
  a case proves it in whole numbers: the input lies between the squares of the two half-way
  points, the one between the root and the double below it and the one between the root and the
  double above. The root of 2 is 0x3FF6A09E667F3BCD.
- **Trg 6.** The arc tangent takes two doubles, x and y, not both zero, and gives the direction of
  the point (x, y) in degrees, above -180 and at most 180, positive from the first axis toward the
  second. It is within 2^-43 of a degree of the true direction of those two doubles. Exact, by
  folding before any division: y zero gives 0 for x above zero and 180 for x below; x zero gives
  90 or -90; x and y of equal size give 45, 135, -45 or -135; changing the sign of y changes the
  sign of the result, except that y zero with x below zero is always 180. Its method is fixed in
  the plan. Until it is, a case can state an expected nanodegree only where the true direction
  lies further than 0.00012 of a nanodegree from a half; every case in this brief does.
- **Trg 7.** How these are fixed. Any constant a working uses is made by a program kept in the
  repository, which states the places it carried; card 2 found neither old generator. The case
  writer works each expected value alone, with more places, not with the builder's code and not
  with the machine's own sine (card 2, L109).

### 3.4 The matrix of a level (T1, T2)

- **Mat 1.** It takes one level: a six as Document stores it (Six 1 to Six 3: no ratio of zero, the
  second ratio above zero) and the two grids. It gives four doubles a, b, c, d. The offsets are not
  part of it: they stay whole numbers (Wlk 4).
- **Mat 2.** The fixed order. f1 and f2 are the ratio doubles (Dbl 2, Dbl 3); co and si the cosine
  and sine of the angle; sl the slant number of the skew.
  1. a = co x f1. b = si x f1.
  2. p = sl x f2.
  3. c = (co x p) - (si x f2). d = (si x p) + (co x f2).
  4. Any of the four that is minus zero is made zero.
- **Mat 3.** Worked. Ratios 3/2 and 2/3, 30 degrees, skew 10 degrees: a 0x3FF4C8DC2E423980, b
  0x3FE8000000000000 (exactly 3/4), c 0xBFCDA2CDFD649A0C, d 0x3FE45B24C3E0AEC1. Ratios 1/1, 15
  degrees, no skew: a and d 0x3FEEE8DD4748BF15, b 0x3FD0907DC1930690, c 0xBFD0907DC1930690. A half
  turn at ratios 1/1: -1, 0, 0, -1, where step 3 gives minus zero for c before step 4. Ratios -1/1
  and 1/1 at -180 degrees, the stored mirror top to bottom (Six 3): 1, 0, 0, -1.
- **Mat 4.** At a limit: every valid six gives four finite doubles, each zero or between 2^-200
  and 2^110 in size. The largest comes from the largest ratio, the largest slant number and a
  change of grid; the smallest from the smallest ratio, the smallest cosine and slant number that
  are not zero, and a difference that keeps one bit.
- **Mat 5.** A combined matrix for writing out (V2, F5) is added with its first caller, at step 13
  or 15. A matrix sent on a double point is added at step 12, for I8 (Apt 9). No whole number is
  ever worked from either: boxes and placed points come from the walk alone, so one question has
  one working.

### 3.5 The walk (T2, T3, N7; decisions 1, 2 and 7)

- **Wlk 1.** A walk takes a point in the own space of the deepest level, as whole or half steps of
  that level's inside grid, and a chain of one or more levels. It lands on the outside grid of the
  top level. The top level's offsets are its origin and are added after the rounding (N3).
- **Wlk 2.** An upright chain is walked exactly, with no double, by the ruled rule of Chi 12, here
  for two coordinates. The point's two counts are made unrounded (Chi 9). Each level scales each
  coordinate by its own ratio with the change of grid (Chi 10), turns the pair by its quarter
  turns (Ang 6), and, below the top, adds its offsets (Chi 10). At the top each coordinate is
  rounded once with the top offset as its origin (Chi 11). Where a step does not fit, Chi 12's
  fallback applies as ruled, for nearest and for down and up alike: the point is rounded at that
  level with the cause `working_limit`, on the side that keeps a down or an up true, a quarter
  turn above counting by its sign; the result is then a bound (N7). One level needs no fallback.
- **Wlk 3.** Any other chain is walked in strict doubles. The point's coordinates x and y start as
  exact doubles and the allowance E starts at 0. For each level, deepest first, with a, b, c, d of
  Mat 2 and that level's f1, f2 and sl:
  1. g = the larger of (|a| + |c|) and (|b| + |d|). m1 = |f1|. m2 = (|sl| + 1) x |f2|.
  2. w = 0 for a whole move; otherwise w = 2^-48 x ((m1 x |x|) + (m2 x |y|)).
  3. E = ((g + (2^-48 x (m1 + m2))) x E) + w.
  4. lx = (a x x) + (c x y). ly = (b x x) + (d x y). Either that is minus zero is made zero.
  5. The range test of Wlk 6, on lx, ly and E.
  6. At the top level: if E is not zero, E = (E + (2^-52 x (|lx| + |ly|))) x (1 + 2^-50). The walk
     ends with lx, ly and E.
  7. Below the top: x = lx + the first offset and y = ly + the second, each with the exact error of
     that addition, found by the error-free sum: s = v + o; v' = s - o; o' = s - v'; error =
     (v - v') + (o - o'). Then E = (E + the larger of the two errors' sizes) x (1 + 2^-50). Then
     the range test of Wlk 6, on x, y and E.
- **Wlk 4.** A point is placed by rounding lx and ly to nearest, each by Dbl 4 with the top
  level's offset as its origin. The allowance is handed back beside the result: the true local
  distance lies within it of the double that was rounded.
- **Wlk 5.** What the allowance promises: the true local distance, worked without error from the
  stored whole numbers and the true sine and cosine, differs from lx and from ly by at most E.
  Where E is exactly zero, every operation of the walk was exact; the reverse does not hold. **It
  is tested and not proved.** The bound has two paths, and the plan owes a written bound for each.
  - *The rounding path.* Step 2 allows 2^-48, which is 32 times 2^-53, for each level's own
    roundings; the brief writer's tally of them comes to 14. Sample S2: the largest true error
    was 0.0929 of the allowance. Sample S3, with offsets chosen to cancel the point: 0.1035.
  - *The tight path.* Step 7 catches an addition's error exactly, and a whole move adds nothing.
    Where a level's offsets cancel the point, a caught error is all that is left, and E equals
    the true error, with no head-room but the small terms of steps 3 and 7. Sample S4, with whole
    moves and cancelling offsets: the largest share was 1.0000 to four places, and in none of
    12,000 chains was the true error above E. The blind read found 0.7243 by the same path.
  In no sample, the blind read's 48,000 chains among them, was a true place outside its
  allowance.
- **Wlk 6.** The range test: each number tested must be zero or from 2^-512 to 2^512 in size, and
  E must be at most 2^512. A number outside ends the walk with the refusal `walk_range`. Inside
  that range no operation of a level overflows or loses bits at the small end, so a walk that is
  not refused hands back finite doubles. Worked: the point (3, 0); a level at ratios 1/3 with
  first offset -1, which lands on exactly 0 with a small allowance; then levels at ratios
  (2^63 - 1)/1 onto the child grid. The true place stays 0, and the allowance passes 2^512 at the
  ninth level: `walk_range`. Without the test it would be 1.56 x 10^293 after fourteen such
  levels and infinite after fifteen.
- **Wlk 7.** Sizes of the allowance, each through one level at ratios 1/1. For a corner of an A4
  page it is about 3 x 10^-7 of a unit. Turned 30 degrees it reaches a hundredth of a unit for
  a point 18.0 km out along the first axis, and for a point 9.27 km out along both axes, which
  is 13.1 km from the origin. At the far end of a length it is tens of units: the point
  (9,007,199,254,740,991, 0) turned 45 degrees has lx 0x4336A09E667F3BCC, 6,369,051,672,525,772,
  and an allowance of about 35.
- **Wlk 8.** Worked, exact (Wlk 2). A 9 by 10 box turned one quarter turn: its corners go to (0,
  0), (0, 9), (-10, 9) and (-10, 0), nothing lost. A 100 by 50 box at ratios 1/3 and 1/3, one
  quarter turn, offsets 10 and 20: local distances run from -50/3 to 0 and from 0 to 100/3; the
  box is -7, 20, 10, 54, with -1/3 lost on the low first edge and +2/3 on the high second edge.
- **Wlk 9.** Worked, in doubles. Ratios 3/2 and 2/3, 30 degrees, skew 10 degrees, offsets 100 and
  -200: the point (1,000, 1,000) has lx 1,067.507202120751 and ly 1,386.1259294257807; it is placed
  at 1,168 and 1,186, lost +2,167,347,993,511/4,398,046,511,104 and
  -138,460,867,925/1,099,511,627,776. At a limit: the point (9,007,199,254,740,991,
  9,007,199,254,740,991) turned 45 degrees has ly 0x4346A09E667F3BCC, 12,738,103,345,051,544. With
  offsets 0 and 0 the place is past a length's range: `length_range`. With offsets 0 and
  -5,000,000,000,000,000 the place is 7,738,103,345,051,544, which fits: it is handed back under
  decision 2, and refused under its other choice. The origin of any level's own space walks to lx
  0, ly 0, E 0.

### 3.6 Outer boxes (T7; decisions 7 and 8)

- **Box 1.** It takes an object's geometry, a chain from the object's own space, and nothing else.
  It gives four whole numbers on the top level's outside grid, in the order low first edge, low
  second edge, high first edge, high second edge. It is a rebuildable answer and is never stored.
- **Box 2.** How it is rounded outward. Each candidate is a double with its own allowance: for a
  walked point, lx with E. Along the first axis the low side of each candidate is its value less
  its allowance and the high side its value plus its allowance, one subtraction and one addition.
  The lowest low side is rounded down and the highest high side rounded up, each once, by Dbl 4,
  with the cause `outer_box` and the top level's offset as origin. The second axis is alike. On
  an upright chain the candidates are exact fractions, rounded the same two ways by Chi 11.
- **Box 3.** Geometry, by kind (Document 4.4). A frame, a rectangle and a child page: the four
  corners of the size, from (0, 0) to (width, height). A placement: the four corners of its crop,
  from (left, top) to (left + width, top + height) in the placement's own space, which is its
  source's (Fig 3). A line and a free curve: Crv 2 to Crv 4. An ellipse and a rectangle with a
  corner radius: Crv 5 and Crv 6. A group, and anything else that holds objects as a group does:
  every candidate of every member, each through the member's own level and then the group's
  chain. Every object has at least one point: a path has two or more (Obj 7) and a group one
  member or more (Grp 4), so "nothing at all" cannot come in.
- **Box 4.** The promises. The true object lies inside the box, edges included. On an upright
  chain whose working fits, each edge of an object with straight edges is the exact edge rounded
  outward, and is the exact edge when that is whole. Elsewhere an edge passes the true edge by
  less than one step plus twice its candidate's allowance; after a `working_limit` rounding it
  is a bound and may pass it by more (N7). Every corner and every end of a path that Wlk 4 places
  by the same chain lies inside the box, unless that placing took a `working_limit` rounding. A
  curve's control points may be placed outside its box: the box is of the curve (Crv 4).
- **Box 5.** Degenerate inputs. A single point, or a path whose points coincide, has a box one or
  two steps wide along each axis, unless its place is whole and its allowance zero, when the low
  and high edges are equal: the point (100, 0) turned 30 degrees has the box 86, 49, 87, 51. A
  scale of zero cannot come in (Six 2). No input is refused for being thin.
- **Box 6.** Worked. A 10 by 10 box at 45 degrees: -8, 0, 8, 15. A 200 by 100 box at 30 degrees:
  -51, 0, 174, 187, where the true low edge is exactly -50 and the true high edges are 173.205...
  and 186.602... (decision 7's first cost). A box 4,000,000,000,000 by 2,000,000,000,000 turned 1
  nanodegree: -35, 0, 4,000,000,000,001, 2,000,000,000,070; the true high first edge falls short of
  4,000,000,000,000 by 6.1 x 10^-10, the cosine's double there is exactly 1, and the allowance,
  about 0.015, carries the edge to the next whole number. A box 100 by 100 turned 30 degrees at
  offsets 500 and 700, inside a group that is only moved by 1,000 and 2,000: 1,449, 2,700, 1,587,
  2,837; its own origin lands exactly, with a zero allowance, so the low second edge is exact.
- **Box 7.** At a limit. An edge whose place is outside the range of a length is refused by
  Numbers (`length_range`, or `child_step_range` on the child grid), and no box is handed back.
  An edge's loss may be a mark.
- **Box 8.** Open, carried from gap 9c: whether what a child page holds can show outside it. Until
  Document says, a child page's box is the box of its own size.

### 3.7 Curves (D7; decision 16)

- **Crv 1.** Shape work reads the kinds Document stores (Obj 7, Obj 9) and changes none except by
  a baking. At step 7 it answers for straight lines, quadratic curves and cubic curves, for whole
  ellipses, and for rectangles with a corner radius.
- **Crv 2.** The box of a line is the box of its two ends, each walked as its chain asks (Wlk 2
  or Wlk 3).
- **Crv 3.** The box of a cubic curve, one axis at a time, on every chain. Its four points are
  walked by Wlk 3, upright chain or not. q0 to q3 are their values along the axis (lx or ly), E0
  to E3 their allowances, Ea the largest of the four, M the largest of the four values' sizes.
  1. d0 = q1 - q0. d1 = q2 - q1. d2 = q3 - q2. If none of the three is below zero, or none is
     above zero, the candidates are the smaller of q0 and q3 and the larger, each with Ea. End.
  2. p1 = d1 x d1. p2 = d0 x d2. k = p1 - p2. If k is below -(2^-48 x (p1 + |p2|)), the curve has
     no place of zero slope: the candidates are as in step 1. End.
  3. s = the square root of k where k is above zero; otherwise 0. A = (d0 - d1) + (d2 - d1).
     B = d1 - d0. Where A is zero: if B is not zero, one place, (d0 / B) x -0.5. Where A is not
     zero: h = -(B + s) if B is zero or above, otherwise s - B; if h is not zero, two places, h / A
     and d0 / h. Only places strictly between 0 and 1 are kept, equal ones once, the smaller
     first. If none is kept, the one place is 0.5.
  4. The curve is cut at the first place t. A cut of the points p0 to p3 at t is: i = p0 + (t x
     (p1 - p0)); j = p1 + (t x (p2 - p1)); m = p2 + (t x (p3 - p2)); n = i + (t x (j - i)); o = j +
     (t x (m - j)); v = n + (t x (o - n)). The pieces are (p0, i, n, v) and (v, o, m, p3). If a
     second place u was kept, the second piece is cut again at (u - t) / (1 - t), where that is
     strictly between 0 and 1.
  5. Ec = (Ea + (2^-46 x M)) x (1 + 2^-50).
  6. The candidates are q0 with E0 and q3 with E3; and, with Ec, the points of each piece other
     than q0 and q3 themselves: the piece's two ends where its own three differences pass the
     test of step 1, and all four of its points where they do not.
  A quadratic curve, with q0, q1, q2: e0 = q1 - q0; e1 = q2 - q1. If neither is below zero, or
  neither above, the candidates are the smaller and larger of q0 and q2, each with Ea. Otherwise
  t = e0 / (e0 - e1); i = q0 + (t x e0); j = q1 + (t x e1); v = i + (t x (j - i)); the candidates
  are q0 with E0, q2 with E2, and i, v and j with Ec. No candidate that is minus zero is kept so.
- **Crv 4.** What Crv 3 gives, and why it holds. A piece lies between the smallest and largest of
  its own points, and where its differences have one sign, between its ends; so the true curve
  lies inside the candidates whatever the square root lost, and a cut that rounding hid costs
  tightness only. No division is by zero and no square root is of a number below zero. Stated
  results: four points that coincide give one candidate, that point; a cubic that is a quadratic
  in disguise takes the branch "A is zero" or the two places of step 3; a slope that only touches
  zero gives one cut; a place of zero slope exactly at an end is not a cut. Worked: the cubic (0,
  0), (0, 100), (100, 100), (100, 0) through a whole move has the box 0, 0, 100, 76, the true high
  edge being exactly 75; turned 30 degrees it runs from -15.032 to 86.603 and from 0 to 95.096
  and its box is -16, 0, 87, 96, where its control points' box is -50, 0, 87, 137. A cubic with
  the values 0, 120, 90, 100 along an axis has no place of zero slope (step 2) and gets 0 and
  100. 0, 50, 50, 0 reaches 37.5; 0, 100, 0, 100 gets 0 and 100; the quadratic 0, 100, 0 reaches
  50. Tested, not proved: in samples S8 and S9, 12,000 axis boxes, the true curve was never
  outside; in S9 no candidate passed the true extreme by more than 0.00033 of a step.
- **Crv 5.** An ellipse fills its size: its centre is at half the size, in half steps. On an
  upright chain its box is its size's box, by Wlk 2. On any other chain three points are walked
  by Wlk 3: the centre, the end of the half-axis along the first axis (width, half the height),
  and the end of the other (half the width, height). Along one axis, with their values x0, x1,
  x2 and allowances E0, E1, E2: ax = x1 - x0; bx = x2 - x0; h = the square root of ((ax x ax) +
  (bx x bx)); Ee = ((3 x ((E0 + E1) + E2)) + (2^-49 x ((|x0| + |ax|) + |bx|))) x (1 + 2^-50). The
  low side is (x0 - h) - Ee and the high side (x0 + h) + Ee; Box 2 rounds them. Worked: the
  ellipse in a 200 by 100 size, turned 30 degrees: -29, 27, 152, 160. Sample S10 and S11, 12,000
  axis boxes: the true ellipse was never outside, and in S11 no side passed the true edge by
  more than 0.0041 of a step.
- **Crv 6.** A corner radius is drawn no larger than half the smaller side, whatever is stored (Obj
  8; card 4, P8-89); the drawn radius is a whole or half step. The box of a rectangle with a
  corner radius is the box of its four corner circles: each has the drawn radius, sits that far
  in from its corner along both sides, and is worked as Crv 5 from its centre and the ends of its
  two half-axes. Together they reach every edge the rounded shape reaches. On an upright chain
  it is the rectangle's box, by Wlk 2. Worked: 200 by 100, radius 30, turned 30 degrees: -40, 10,
  163, 176.
- **Crv 7.** An arc piece, an arc object and a spline are `kind_not_built` at step 7, by name, in
  a box and in a baking (decision 16b). Assumed of Document draft 3: an arc piece stores two
  radii, a turn, which arc and which way; an arc object a size, a start and a sweep; a spline a
  degree from 1 to 9, weights and knots as ratios, weights above zero.

### 3.8 Taking a matrix apart (I7 to I9; decision 9)

- **Apt 1.** It takes six doubles a, b, c, d, e, f. Not-a-number or an infinity anywhere is the
  refusal `entry_not_finite`. Minus zero is taken as zero. A matrix and the same matrix times a
  constant are two different matrices, as in every format an importer reads (card 3, L116).
- **Apt 2.** Refusals, in this order after Apt 1. Any of a, b, c, d that is not zero and is below
  2^-255 or at or above 2^255 in size: `matrix_range`. Then t = (a x d) - (b x c), in doubles:
  t zero is `flat_matrix`. A matrix of zeros, a zero column and a zero scale are all flat. t below
  zero is a mirror. Worked: (1 + 2^-52, 1, 1, 1 - 2^-53) is exactly not flat, and both its
  products are the double 1: `flat_matrix`.
- **Apt 3.** The fixed order. r = the square root of ((a x a) + (b x b)).
  1. First scale: r, or -r for a mirror.
  2. Angle, in degrees: the arc tangent of (a, b); for a mirror, of (-a, -b).
  3. n = (a x c) + (b x d).
  4. Second scale: t divided by the first scale. It is above zero: t is not zero and has the
     first scale's sign, and inside Apt 2's range the division cannot give zero.
  5. Skew, in degrees: the arc tangent of (t, n); for a mirror, of (-t, -n).
  6. Offsets: e and f.
  A minus zero made by changing a sign is made zero.
- **Apt 4.** It hands back the unrounded six: two offsets, two scales, an angle and a skew, as
  doubles. It rounds nothing and stores nothing.
- **Apt 5.** The caller rounds by name through Numbers (I7), in this order, and the first refusal
  met is the one result: first offset, second offset, first scale, second scale, angle, skew. The
  offsets go to steps; the angle and the skew with the ratio 1,000,000,000/1; the scales by the
  rounding of a double to a ratio, which Numbers gains at step 12. An angle of 180 is stored as
  -180,000,000,000 (N5). A skew that rounds to 90,000,000,000 in size is refused there as
  `skew_range`: that is I9's one result for an extreme skew. The true slant number at the edge is
  about 1.145915590 x 10^11.
- **Apt 6.** One matrix, one answer: the steps have no branch but the mirror's sign. What a
  six gives back by Mat 2 and then Apt 3 is tested, not proved, and no claim is made for every
  six. Three samples of 1,500 (S5, S6, S7): none was refused, and every angle, skew and mirror
  came back to the stored nanodegree. The first scale was within 2.88, 3.58 and 2.90 parts in
  2^53 of its ratio. The second scale was within 2.5 parts in 10^14 and 9.6 parts in 10^16 in S5
  and S6, and within 4.9 parts in 10^6 in S7, whose skews lie within 100 nanodegrees of a quarter
  turn: there t is a difference of two nearly equal products. No bound on the second scale is
  promised, and I8's comparing of where points land will see it.
- **Apt 7.** Worked, the angle and skew given as the nanodegrees they round to. (1, 0, 0, 1): 1, 1,
  0, 0. Mirror top to bottom (1, 0, 0, -1): -1, 1, 180 degrees stored as -180,000,000,000, 0, which
  is Six 3's own example. Mirror left to right (-1, 0, 0, 1): -1, 1, 0, 0. Half turn (-1, 0, 0,
  -1): 1, 1, -180,000,000,000, 0. A quarter turn stretched by 2 and 3, (0, 2, -3, 0): 2, 3,
  90,000,000,000, 0. A slant, (1, 0, 1, 1): 1, 1, 0, 45,000,000,000. The matrix of Mat 3's first
  case: first scale exactly 0x3FF8000000000000, second 0x3FE5555555555555, 30,000,000,000 and
  10,000,000,000.
- **Apt 8.** Worked at the edges. (1, 2, 2, 4) and (0, 0, 0, 0): `flat_matrix`. 10^180 on the
  diagonal, and an entry of 10^-80: `matrix_range`. A quarter turn made by another program's
  cosine, 6.123 x 10^-17, at a scale of 1/1,200 has the entry 5.103 x 10^-20 and is in range. (1,
  0, 0, 10^-20) is in range and not flat: scales 1 and 10^-20, for the caller to round. (1, 0, 1.14
  x 10^11, 1) gives a skew of 89,999,999,999; (1, 0, 1.15 x 10^11, 1) gives 90,000,000,000, which
  Numbers refuses. Their true skews lie 0.0026 and 0.0018 of a nanodegree from the half, well
  clear of the arc tangent's bound; nearer the half than that bound, the plan's method decides.
- **Apt 9.** I8's comparing of where points land is the importer's: Wlk 4 for the rebuilt six, and
  the matrix sent on a double point (Mat 5, step 12) for the source's side, so the importer does
  no arithmetic of its own. Which points it compares, and what it reports, are its brief's.

### 3.9 Baking (T5, T6; decisions 10 to 12)

- **Bak 1.** A baking takes stored whole numbers and hands back new whole numbers, with its report
  (Bak 9). It changes no document and none of what it was handed. Each new number comes from one
  named rounding by Numbers, with the cause `bake`. On an upright chain no double is used, and
  Chi 12's fallback may add a `working_limit` rounding of its own, which is reported too.
- **Bak 2.** Flattening a transform into points. It takes a path of lines, quadratic and cubic
  curves, or the four corners of a size, and a chain. Every point, control points too, is walked
  and placed by Wlk 4. Kinds are kept: the true image of such a curve is the curve of its walked
  points. Each new point lies within half a step, plus the allowance, of the true image along each
  axis, and so does every point of the curve. Points that were equal stay equal. Rounding may make
  two edges touch or cross that did not: this kind makes no new points and decision 12 does not
  bind it. An ellipse, a corner radius, an arc and a spline are `kind_not_built` here.
- **Bak 3.** Flattening a transform into a joined six (Grp 3): the six that does what the inner six
  and then the outer six did. A group and its members are on one grid, so a join never crosses
  grids. Exact in three cases, tried in this order.
  - *The outer six has no skew and ratios of one size s.* Ratios: s times the inner ratios (Rat
    3), the first with its sign changed if the outer first ratio is below zero. Angle: the outer
    plus the inner; for an outer mirror, the outer minus the inner (Ang 4). Skew: the inner; for an
    outer mirror, the inner with its sign changed.
  - *The outer six has no skew and the inner six is upright.* Angle: the sum. Skew: zero. Ratios:
    where the inner angle is 0 or 2 quarter turns, outer first times inner first and outer second
    times inner second; where it is 1 or 3, outer second times inner first and outer first times
    inner second.
  - *The inner six has no skew, ratios of one size, and an angle of 0 or a half turn.* Ratios:
    outer first times inner first and outer second times inner second. Angle: the outer plus the
    inner. Skew: the outer.

  Six 3 then gives the stored spelling. In each, the joined offsets are the inner offsets sent
  through the outer level by Wlk 2 or Wlk 3 and placed by Wlk 4, the only rounding. A ratio
  product that will not fit is Numbers' `ratio_range`. Any other pair is `join_not_exact`
  (decision 10). Checked on sample S12: 3,000 joins, the joined six's matrix within 4.7 x 10^-16
  of the product of the two matrices, in proportion to the largest entry.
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
  One old test may serve as its measure when it is built: letters compared with the engine's own
  outlines, at most 8 pixels in 1,000 differing after a slight blur (card 6, L125, as corrected).
- **Bak 8.** The promise, for every baking that makes new points (decision 12). No two edges of the
  result cross unless their true edges did. A point that two pieces share, or that two results of
  one baking share, is rounded once and has the same whole numbers wherever it is used. The side
  of an edge a point lies on, and whether two edges cross, are worked exactly: lengths differ by
  less than 2^54 and a product of two differences is below 2^108, inside Numbers' 128 bits.
- **Bak 9.** The report. Every rounding's loss or mark, in the order of the points, each with its
  cause; the largest allowance, as a double's bits; and the widest gap, zero when no kind was
  replaced. The widest gap is a length, rounded up by name from the double that bounds it. No
  "largest loss" is worked out: a mark is not a number. What the author is shown and what a
  record keeps are the door's and Record's (T5, T6).
- **Bak 10.** Limits. A result of more than 65,536 points is refused as `too_many_points`, and
  nothing is cut short (card 6, L123: the old count was checked only after the work). A result out
  of a length's range is refused by Numbers. A refused baking hands back nothing.

### 3.10 What is proved, and what is only sampled (X8)

| Claim | Stands on |
|---|---|
| Trg 2's exact facts, every angle | Whole-number folding, by the code's form; a list checks it |
| No sine lies half way (Trg 1) | A known result; no test needed |
| Nearest double, every angle (Trg 1) | The working's own written bound, owed in the plan (3b) |
| Mat 2 gives finite entries (Mat 4) | Counting the largest and smallest factors; argued here |
| The allowance bounds the walk (Wlk 5) | **Sampled only:** 30,000 chains here, 48,000 blind |
| A walk not refused is finite (Wlk 6) | The range test; argued here |
| A curve lies inside its candidates (Crv 4) | Crv 4's argument; its allowance **sampled only** |
| An ellipse's box holds it (Crv 5) | **Sampled only;** bound owed in the plan |
| The arc tangent's bound (Trg 6) | Owed in the plan, with its method |
| Bak 3's three joins are exact | Algebra; checked on a sample |
| Bak 2's half step | A curve's point is a weighted mean of its control points |
| Apt 6's coming back | **Sampled only,** and claimed for the samples alone |

### 3.11 Refusals

A refusal is a returned value with a short fixed name (R10, H7, standard section 6). The names are
published. A refusal of Numbers is handed on under Numbers' own name, unchanged; `not_finite` is
Numbers' alone, and shape work never causes it.

| Name | Cause | Met in |
|---|---|---|
| `entry_not_finite` | A matrix entry that is not-a-number or an infinity | Apt 1 |
| `matrix_range` | A matrix entry below 2^-255 or at or above 2^255 in size | Apt 2 |
| `flat_matrix` | A matrix that squeezes the page onto a line or a point | Apt 2 |
| `walk_range` | A number on a walk's way, or its allowance, out of range | Wlk 6 |
| `join_not_exact` | Two sixes that do not join in whole numbers | Bak 3 |
| `kind_not_built` | An arc, a spline, or a kind a baking cannot yet take | Crv 7; Bak 2 |
| `too_many_points` | A baking's result above 65,536 points | Bak 10 |
| Numbers' own | A length, a child-step count or a ratio out of range | Dbl 4; Box 7; Bak 3 |

Under the other choice of decision 1(a) there is one more, `chain_is_upright`.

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
   of the chain; and the program's version, because Wlk 3's formula, the curve workings and the
   arc tangent's method are fixed methods that a later version may change by ruling. Not the
   camera, the selection, the page's other objects or the order of work.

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
   8,345,599.13913755, rounded to -2,236,197 and 8,345,599, lost -483,521,213/1,073,741,824 and
   -149,397,807/1,073,741,824, so with the group's offsets as origin they are 643,803 and
   11,225,599. The report names those two losses. The picture now sits up to half a unit from
   where it was: its box is 2,283,460, 12,172,255, 11,242,714, 21,131,510, the high first edge
   one unit lower.
3. **Undoes.** Sees the group back. The earlier sixes come back from the record (T6); nothing is
   multiplied back, and the picture's box is again the one of step 1.
4. **Stretches a group to ratios 2/1 and 1/1, turns a member 15 degrees, and dissolves it.** Sees a
   refusal that names the group: the join is not exact (`join_not_exact`, decision 10). Had the
   member been a plain frame, or turned a quarter turn, it would have dissolved.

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
  nothing read it, and no test covered a changed one. Here: a kept box is rebuilt, never compared
  with a saved one (T7); the sine has no method to number (decision 3), and the methods that are
  fixed are named as such (section 4, question 4).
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
  turn (open in the card). Here: Apt 2 and Apt 3, where flat is judged on the products' own
  doubles and not by a chosen cut-off; Apt 5 and Apt 8 for that slant.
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
  shapes, and one for letters, against the engine's own outlines (card as corrected 2026-12-10).
  Here: section 6; Bak 7.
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
cases must fit the budgets of B3; the sine by long working is slow, and the builder brings its
measured time (decisions 3a and 5c).

**The samples, so each can be drawn again.** Every sample is made by the script named, with
Python's `random.Random` freshly seeded, and the script is the definition of the draw.

| Sample | Script | Seed | What is drawn |
|---|---|---|---|
| S1 | `draft2.py` | 20261210 | 20,000 angles, each `randrange(-180e9, 180e9)` |
| S2 | `draft2.py` | 20261210 | 6,000 chains of 1 to 4 levels, plain |
| S3 | `draft2.py` | 20261211 | 12,000 chains of 1 to 4; 3 offsets in 10 cancel the point |
| S4 | `draft2.py` | 20261212 | 12,000 chains of 1 to 6; whole moves mixed in; half cancel |
| S5 | `draft2.py` | 20261214 | 1,500 sixes, ratios of whole numbers below 5,000 |
| S6 | `draft2.py` | 20261215 | 1,500 sixes, ratios of whole numbers below 2^62 |
| S7 | `draft2.py` | 20261216 | 1,500 sixes, skews within 100 nanodegrees of a quarter turn |
| S8 | `draft2_curves.py` | 20261219 | 3,000 cubics, some degenerate, through the levels of S2 |
| S9 | `draft2_curves.py` | 20261221 | 3,000 cubics through 1 or 2 calm levels |
| S10 | `draft2_curves.py` | 20261220 | 3,000 ellipses through the levels of S2 |
| S11 | `draft2_curves.py` | 20261222 | 3,000 ellipses through 1 or 2 calm levels |
| S12 | `draft2.py` | 20261218 | 3,000 joins, 1,000 of each case of Bak 3 |

A level of S2 draws its offsets below one of 0, 10^3, 10^8, 10^12 and 2^52; its ratios from five
kinds, up to 2^62 over 2^62; its angle and skew anywhere, or at chosen hard values; its grids
alike or changing. A calm level has offsets below 10^8, ratios of whole numbers below 200 and a
skew within 80 degrees. Two more figures: the largest true error at an A4 page's corner, through
one level at ratios 1/1, over 2,000 angles drawn as S1 with seed 20261217, was 1.05 x 10^-8 of a
unit; and of 1,500 sixes with a first ratio from 1/2^30 to 1/2^62 and an angle within 100
nanodegrees of a quarter turn (seed 20261213), Apt 2 refused none.

**X7.** The worked numbers here are expected results. Those that are true values (Trg 3, Wlk 8,
the boxes of Box 6 other than their allowances, the true runs of Crv 4 and Crv 5, Apt 7) hold for
any sound working. Those that are doubles of the fixed order (Mat 3, Wlk 7, Wlk 9, the session's
losses) hold only under the Document brief's six and decisions 3, 6 and 7 as recommended.

**X8.** "Never" and "every" are checked against every item that can be listed: every kind of
geometry, every refusal name, every direction, each of the 360 whole degrees, every exact fact of
Trg 2 at every eighth of a turn. What cannot be listed is set out in 3.10, with what each claim
stands on; a sample there guards a later change and proves nothing.

**X11, and the saved bits.** They cover every working that makes a double: sine, cosine, slant
number and arc tangent; the ratio doubles of Dbl 2 and Dbl 3; the four entries of Mat 2; lx, ly
and E of Wlk 3; the low and high sides of Box 2; every candidate and allowance of Crv 3, Crv 5
and Crv 6; and the unrounded six of Apt 3. For sine and cosine the list is every whole degree,
one nanodegree each side of every eighth of a turn, 1 to 1,000 nanodegrees, and 10,000 angles
drawn as S1. That is about 11,400 of 360,000,000,000 angles: it catches a broken build, and it
does not prove decision 3 (3.10). Both builds must give the saved bits. The second build has a
build folder of its own inside the worktree's (B5).

**X6: faults the tests must catch.** A minimum; the case writer adds one for any other rule cited.

- F3: use a fused multiply-add in Mat 2, step 3, and in Apt 3, step 3; take the machine's sine;
  sum Wlk 3's step 4 in the other order; divide a ratio by its bottom times 1,000 in one step
  (Dbl 3); return the sine of 180 degrees as a small number; hand out minus zero in a matrix entry
  or in lx (Str 4); fold the arc tangent's sign the wrong way for y below zero (Trg 6); round a
  square root always down (Trg 5).
- F7, X11: compile a fused multiply-add into the optimised build alone, by hand, so the second
  build differs from the saved bits.
- N3: round halves toward zero in Wlk 4; add the top offset before rounding.
- N6: walk in doubles a point on an upright chain whose working fits. N7: round at a middle level
  of an upright chain whose working fits.
- T1, I7: slant the second axis; turn before the slant; swap c and b.
- T2: give a box worked for other inputs. T3: apply a group's six to a member twice.
- T5: round a baked point twice; drop a loss from the report; give two equal points two places;
  change the sign of the skew, or not, for an outer mirror in Bak 3.
- T7: round a high edge down; drop the allowance; drop the error-free sum of Wlk 3, step 7, which
  only a chain of the tight path shows (Wlk 5); take a curve's box from its control points; take a
  group's box from its members' boxes.
- I9: let (1, 2, 2, 4) through; give a mirror a second scale below zero.
- H7, R10: hand back an infinity instead of `walk_range`, for a coordinate and for the allowance
  (Wlk 6); refuse under the wrong name.

**X10, by repetition.** 400 quarter turns of a box by Wlk 2 end at its start, the first three
checked beside it. 1,000 boxes of 1,000 different fixed-seed objects, each worked twice with
other work between, agree pair by pair. For 1,000 fixed-seed sixes drawn as S5, Mat 2 then Apt 3
gives back the angle and the skew to the nanodegree, the first scale within 4 parts in 2^53 and
the second within one part in 10^12; the outward step is proved apart by Mat 3's saved bits (X9).
400 joins of a quarter turn by Bak 3 end at the first six.

**X12.** Seeds are fixed and written in the cases.

**Not provable until a later part exists:** that "every machine" gives the saved bits, until a
second machine runs them; that placement work asks for the walk and builds none of its own (step
9); that the window's drawn points lie in the settled box (step 10); that an importer rounds the
unrounded six in Apt 5's order and reports (step 12); Bak 4 to Bak 8; that a record keeps what T6
asks.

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

- **The scripts.** Every worked number came from scripts kept outside the repository, in the
  scratchpad folder `shape1`, run with `python -I` on 2026-12-10: `trig.py`, `walk2.py`,
  `curves2.py`, `draft2.py`, `draft2_curves.py`, and draft 1's `numbers.py`, `apart.py` and
  `ellipse.py`. Python's doubles stand in for the crate's; no Rust was written or run.
- **The bounds are tested, not proved.** 3.10 lists each. The plan owes a written bound for Wlk
  3 on both of its paths, for the allowances of Crv 3 and Crv 5, and for the arc tangent. If a
  bound needs a larger constant, an edge that lies within the allowance of a whole number may
  change by one step, and the worked allowances of Wlk 7 and Box 6 change.
- **The sine.** The brief writer checked the angles of Trg 3 and two samples of 20,000, not all
  360,000,000,000. Decision 3(b) names the proof.
- **The exact walk's down and up through a quarter turn.** Wlk 2 leans on the ruled Chi 12 for
  which side a middle rounding takes when a level above turns the pair. No case of it was worked
  here.
- **The language.** Not checked here: that the compiler never fuses a multiply and an add unasked,
  that its square root is the IEEE one on every target, and that its cast of a large whole number
  rounds halves to even. The saved bits and Trg 5's case are the checks.
- **The Document brief** is draft 3 and was being redrafted while this was written. Its names
  cited here were present when checked; Crv 7 says what is assumed of its curves.
- **Not run:** the gate, the map tool, and any check but `typos` on this file and the gaps file.

## 9. Changes from draft 1

Each numbered finding of the blind read, answered: taken, in part, or not taken.

**The ten most harmful.**

- **3.1, 2.8. Taken.** A rounding now carries its origin (Dbl 4, Wlk 4, Box 2, Wlk 9). The upright
  walk uses the ruled Chi 11. For a double, ruled Dbl 1 of Numbers takes no origin, so decision 2
  asks for that change by name and gives the other choice.
- **1.1. Taken.** Section 2 has a table of what leaves the crate and to whom.
- **6.1. Taken.** Decision 3(b) names the proof; 3.10 and section 6 say what the saved bits do
  not prove; Trg 1 gives the reason no value lies half way.
- **2.6. Taken.** `matrix_range` is now 2^-255 to 2^255, with the reason and the search (decision
  9c, Apt 2, Mat 4, Apt 8). Apt 6 claims its samples only.
- **3.2, 3.3, 3.4. Taken.** The head and section 2 say what is ruled. Decision 1(a) says it
  changes a ruled rule and gives withdrawal as the other choice. Wlk 2 follows N7's bound.
- **1.9, 2.4. Taken.** Crv 3, Crv 5 and Crv 6 give formulas, orders and allowances; Crv 4 states
  each degenerate result.
- **3.11. Taken.** Bak 3 has a third exact case and a wider second; decision 10's cost is
  restated.
- **2.2. Taken.** Box 5 and decision 7.
- **2.5, 1.7. Taken.** Apt 8's cases are clear of the bound, and Trg 6 says what the bound
  decides. Flat is judged on t, so the second scale is never zero (decision 9b); Apt 5 gives the
  order of the caller's roundings.
- **6.3, 1.2. Taken.** Section 6 lists the saved bits in full; Str 1 allows a double's bits and
  the finite test, and Str 2 bars the remainder.

**Section 1.** 1.3 taken (decision 6; Dbl 1, Dbl 2). 1.4 taken (Wlk 3 steps 5 and 7; Wlk 6). 1.5
taken (Wlk 3 step 4; Crv 3; Apt 3; Str 4). 1.6 taken (the head; Box 1). 1.8 taken by removal:
no exact comparison is left. 1.10 taken (Box 3). 1.11 taken (Trg 6). 1.12 taken (Bak 9). 1.13
taken (Bak 3). 1.14 taken (Str 5).

**Section 2.** 2.1 taken: the allowance is tested too (Wlk 6), with its worked result. 2.3 taken
(Box 3). 2.7 taken (Apt 6). 2.9 taken (Box 4). 2.10 needed nothing.

**Section 3.** 3.5 taken (decision 14b quotes the ruled way). 3.6, 3.18 taken: curves are worked
in doubles on every chain, said as a cost (decision 16a), and the gaps file's words for T7 are
narrowed. 3.7 taken (gap 11's words for T5). 3.8 taken (Mat 5, Apt 9). 3.9 taken (Words; decision
15). 3.10 taken (decision 7; Wlk 5). 3.12 taken (Box 4). 3.13 taken (X6's N6 fault). 3.14 taken
(question 4; L108's line; gap 4). 3.15 taken (decision 11b). 3.16 taken (`entry_not_finite`).
3.17 taken: the minus-zero fault is under F3, and the T6 fault is gone (Bak 1 says a baking
changes nothing it was handed). 3.19 taken (gap 7). 3.20 taken (the gaps file's smaller points).

**Sections 4 and 5.** 4.4 taken: all five figures are worked again and their samples named
(Wlk 5, Wlk 7, decision 7, Apt 6). 4.5 taken (the table of samples; Trg 3's count is now 15,528).
5.3 taken (Wlk 5's two paths). 5.4 taken (Wlk 6). 5.5 taken in part: the curve allowances are now
here and sampled; none is proved. 5.6 taken (Box 4, Box 5).

**Section 6.** 6.2 taken (Trg 5). 6.4 taken (decision 5b; X6). 6.5 taken (X10 compares both
scales). 6.6 taken (3.10; decision 7's third cost). 6.7 taken (X10). 6.8 taken (X6).

**Section 7.** 7.1 taken. 7.2 taken: the six are now in section 2, and the number 2 holds a new
decision. 7.3 to 7.5, 7.7 to 7.11, 7.14 taken: parts are lettered and costs filled. 7.6 taken.
7.12 taken: the decision and Bak 8 promise the same thing, and waiting is its other choice. 7.13
taken. 7.15 taken. 7.16 taken pair by pair, through the findings above. **In part:** decisions
9(a) and (d) and 14(c) still offer no other choice, as none was found worth his time.

**Also changed.** The triage's three differences are now decisions with both answers: the
tangent (4a), where a chain turns to doubles (1b), and X11's timing (5c). Document draft 3's
curves are taken in (decision 16; Crv 7). The corrected card 6 gives Bak 7 its one old test.
The numbers of draft 1's decisions are kept, but for 2, which is new, and 16, which is added.
