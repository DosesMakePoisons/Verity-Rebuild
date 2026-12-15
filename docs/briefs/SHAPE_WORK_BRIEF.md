# Shape work: the brief for step 7

**Draft 3, 2026-12-10. Proposed; not ruled, except the cross-brief rulings it cites.** The owner
now has a brief for every part from step 1 to step 9. One reader took the eight unruled briefs
together and listed where two of them cannot both stand, and the owner then ruled twelve
cross-brief choices the same day ("Yes to all"). The lead asked each brief writer to revise its
brief against those rulings and its neighbours, all at once. Draft 3 does that for shape work and
changes nothing else: section 9 lists every ruling applied and every finding answered. Draft 2
(as committed, 71f06f3) answered the blind read of draft 1, and its list of those answers stays
there. Shape work is the part that does strict-double geometry, and from this draft it also holds
the exact walk through nested levels (N7, ruled). A planner, a case writer and a builder will
build from this text alone, and nothing is built before he rules.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`. L106 to L125 are the
look-backs in `SHAPE_WORK_LOOKBACKS.md`, answered by cards 1 to 6 (`docs/lessons/LESSON_SHAPE_1.md`
to `6`). "Gap 1" to "gap 15" are `SHAPE_WORK_GUIDE_GAPS.md`. "The triage" is
`docs/reviews/GUIDE_BLIND_READ_TRIAGE_STEPS_4_7.md`.

**The rulings and the cross-read.** "The ruling sheet" is `docs/briefs/BRIEFS_RULING_SHEET.md`,
ruled by the owner on 2026-12-10; its twelve choices are "question 1" to "question 12". "The
cross-read" is `docs/reviews/BRIEFS_CROSS_READ.md`. Its conflicts are written C1 to C40 here, and
are never the guide's rules C1 to C9, which this brief does not cite. A row of its first table is
written "row T14", a need "need 23" and a stale citation "stale 17", so that none is taken for a
guide rule. Where a neighbour's brief and the ruling sheet differ, this brief follows the ruling
sheet and says so. A statement is marked **ruled**, with its date, only where the ruling sheet or
the guide rules it; everything else is proposed.

**Citing another brief (C31).** A bare label, such as Dbl 4 or Str 2, is a statement of this
brief. A statement of another brief always carries that brief's name: Numbers Chi 12, Numbers
Dbl 1, Document Grp 3. A decision of another brief is cited by its subject as well as its number,
since seven neighbours are being revised as this is written and a number may move. The Numbers
brief is **ruled** (2026-12-10, every decision). The Document, Record, door, text seam and
placement work briefs are unruled; each was read only where a finding of the cross-read points.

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
repository, written in base 16. A child page **cuts off** when its stored setting says that what
lies past its edge is not drawn; the setting and its name are Document's (question 9). Three words
here widen words the guide has ruled, and decision 15 asks for them: a **level** here is any
object's six with the grid inside it and the grid outside it, where the guide's is a child page
only; **upright** here also names a level whose angle is a whole count of quarter turns and whose
skew is zero, and a chain of such levels; and the **origin** of a rounded angle or skew is the
stored angle or skew that the rounded turn is added to (Org 2), where the guide's origin is a
place.

A matrix is written as six numbers a, b, c, d, e, f. It sends the point (x, y) to
(a x + c y + e, b x + d y + f). Doubles are written by their 64 bits in base 16. A box is always
written low first edge, low second edge, high first edge, high second edge.

## 1. Decisions for the owner

Every item is **proposed** unless it is marked **ruled**, with its date. Parts he may rule apart
are lettered. Each proposed part gives the recommended answer, the reason, the cost and the other
choice. Draft 2's decisions 1(a) and 2 asked him to change something he had ruled. Both are now
ruled, by the ruling sheet, and no decision here asks for a ruled thing to change.

1. **Who answers for an upright chain, and who builds the walk (gap 1).**
   - (a) **Ruled 2026-12-10** (the ruling sheet, question 1; C1, row T14; guide N7 and Numbers
     decision 11, how far step 1 proves nesting, both reworded that day). Shape work builds the
     exact walk through nested levels and first proves it at step 7. Placement work calls that
     same walk at step 9 and builds none of its own. The walk keeps the ruled working: the
     fallback, the losses handed on, and the origin added after rounding (N7; Numbers Chi 12, the
     rule a walk follows). So shape work answers for every chain, upright or not, and one part
     decides which working a chain gets; with two, one test is made twice (card 3, L115, item 5).
     In doubles, a 100 by 50 box at ratios 1/3 turned a quarter turn gets the box -7, 19, 11, 54;
     exactly it is -7, 20, 10, 54 (Wlk 8). What the ruling asks of this brief: the walk stated as
     shape work's own (Wlk 1, Wlk 2); and one case that follows a point through both callers,
     shape work at step 7 and placement work at step 9, and gets the same place and the same
     losses (Wlk 10). Draft 2's other choice, to withdraw, is gone, and the refusal
     `chain_is_upright` with it.
   - (b) **Where a chain with one level that is not upright turns to doubles.** Recommended: the
     whole chain is walked in doubles. The triage (its shape gap 6) recommends exact work up to
     the first level that is not upright, and doubles from there. Reason for the whole chain: an
     exact fraction must itself be rounded to become a double, one more rounding and one more
     conversion to prove; and whole moves below a turn are exact in doubles already (Wlk 5). Cost:
     a scale below a turned level is worked in doubles, about one part in 2^53 less true. Cost of
     the triage's answer: a new conversion, fraction to double, which G1 as ruled keeps out of
     Numbers.
   - (c) **How the walk's whole-number work is kept apart from the part's doubles.** The ruling
     of question 1 has the walk stay "whole-number work, kept apart from shape work's doubles",
     and does not say how. Recommended: one crate, with the exact walk in files of its own. Those
     files use Numbers and Document's plain types and nothing else of the crate. The lint that
     bars double arithmetic in the rest of the core (H3) is set again for them, and no item in
     them takes, holds or hands back a double. One small file chooses a chain's working, by a
     test in whole numbers (Wlk 1), and calls one side or the other; the two sides never call
     each other. A test reads the crate's own files and fails on a double type in an exact file,
     or on a use between the sides, as H8's test does for the parts. Reason: F7 parts strict code
     from free code because a compiler setting can leak from one to the other; whole-number code
     has no such setting to leak, so F7 asks for no second crate, and section 9 gives one part
     one crate. The parts table's "Strict doubles" for shape work would then read "Strict doubles,
     and whole numbers through Numbers" (gap 11); the guide is the lead's to change. Cost: one
     lint set file by file, and one more test of the crate's own shape. Other choice: a second
     crate for the exact walk. Cost: a row in section 9's table that N7 does not name, and a
     third crate, or each caller, to choose between the two.
2. **How a rounded double takes its origin (N3, N7).**
   - (a) **Ruled 2026-12-10** (the ruling sheet, question 12 and its list; C2, row T28). The four
     roundings from a double that exist in Numbers are left exactly as ruled (Numbers decision
     14, the rounding from a double; Numbers Dbl 1 to Dbl 4). Four new ones that take an origin
     are added beside them at step 7, and are ruled and built with this brief. Nothing is added
     to Numbers before step 7. Draft 2 asked for ruled Numbers Dbl 1 to change; that is
     withdrawn.
   - (b) **What each new rounding does.** Org 1 to Org 6, proposed. In short: the double's bits
     and the measure are rounded exactly as the ruled rounding rounds them, and the loss is
     counted then; the origin, a whole number of the same kind, is added to the rounded whole
     number; and the range is checked on that sum alone. An angle's sum comes back into range by
     whole turns. With an origin of zero each gives what the ruled rounding gives. Reason: N7 says
     a rounded distance need not itself be a count, and only the place, with its origin added,
     must be; ruled Numbers Chi 11, the rounding of an unrounded count, already takes the origin
     for a fraction, and this makes the sentence hold on a turned chain too. The case that
     decides, by the second opinion on the ruling sheet: a rounded local distance outside a
     length's range whose place, with the origin added, fits. It must succeed: Org 3 says so, and
     Org 7 and Wlk 9 work it. Cost: Numbers, built at step 1, gains four public operations at
     step 7, which the map points out (M4). Other choice, for the skew alone: check the rounded
     skew before its origin is added. Cost: N7's sentence then holds for three kinds of number
     and not the fourth.
   - (c) **Which of the four shape work calls. For his eye.** Dbl 4 calls the two for a length
     and for a count of child steps. No statement of this brief calls the two for an angle and
     for a skew: the unrounded six of Apt 4 is rounded by its caller with the four ruled
     roundings (Apt 5). The ruling adds four, so all four are set out here, each with a worked
     case (Org 7), and until a later part calls them the cases are the only callers of two. The
     standard, section 9, deletes what nothing uses, and question 11 puts no unused cause into a
     build. Recommended: four, as ruled. Other choice, which would narrow the ruling: the two
     for an angle and a skew wait for the part that first calls them.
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
   - (d) **A child page's box (gap 9c). Ruled 2026-12-10** (the ruling sheet, question 9; C30, row
     T21): everything a child page holds is kept and placed, whatever its size (D4); what lies past
     its edge is drawn by default; and cutting off is a setting the author chooses. That the
     setting is stored follows from the ruling and is not itself ruled (Document's decision 43).
     **Proposed here:** what the box is under each setting (Box 8). Where the child page cuts off,
     its box is the box of its own size. Where it does not, its box is the box of its size together
     with everything it holds, as a group's is (b). The box of an object the child page holds is
     the same under either setting. Reason: an outer box is the smallest upright rectangle that
     holds an object, T7 has placement work and the seam use it to keep text clear, and what is
     drawn past the edge must be kept clear of too. Cost: under the default a child page's box
     depends on all it holds, at every depth, as a group's does. Other choice: the box of its own
     size under both settings, and a second question for all that shows. Cost: text may run under
     what is drawn.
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
10. **Joining two sixes (gap 8; C7, row T27).** When a group that is not plain is dissolved
    (Document Grp 3, dissolving any other group), a member's new six is worked in whole numbers
    in three cases, each exact (Bak 3): the group's six has no skew and ratios of one size; or it
    has no skew and the member is upright; or the member has no skew, ratios of one size and an
    angle of 0 or a half turn. Ratios, angle and skew then lose nothing, and only the two offsets
    are rounded. Any other join is refused as `join_not_exact` until Numbers can round a double
    to a ratio. **Ruled 2026-12-10** (the ruling sheet, question 12 and its list): that rounding
    is step 12's. The importers first use it, it is ruled with their brief, and nothing is added
    to Numbers for it before then. So draft 2's other choice, to bring it forward to step 7, is
    gone, and Bak 3 is extended at step 12 (section 10 of the guide lets a later step extend a
    part). Reason for the three cases: a 1:50 scale stays 1:50; a ratio made from a double does
    not (the double nearest a third is 6,004,799,503,160,661 over 18,014,398,509,481,984). Cost:
    until step 12 a group cannot be dissolved when it is slanted, or stretched unevenly, and
    holds a member that is turned by other than a quarter turn, slanted, or itself stretched
    unevenly; nor a group that is slanted and holds a member turned a quarter turn. Document Grp
    3 says shape work supplies each member's new six from step 7; it supplies them in the three
    cases and refuses the rest, so that change of Document's can be refused until step 12.
11. **Baking (gaps 10 and 12).**
    - (a) **What it reports:** the new whole numbers, each rounding's loss or mark as Numbers gives
      it, and, where a curve was replaced by another kind, the widest gap (Bak 9). Shape work hands
      the whole report to its caller and keeps nothing. No record keeps any of it: that is Record's
      answer, proposed and not ruled (the Record brief's decision 14c; C19). The answer to the
      request lists it (Dor 5).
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
    - (a) A path holds at most 65,536 points (the Document brief's decision 23, limits that are
      choices). A chain has no limit of length; a walk in doubles is refused as `walk_range`
      when a number on its way, the allowance among them, leaves 2^-512 to 2^512 (Wlk 6). Other
      choice: a limit on length.
    - (b) **The two causes. Ruled 2026-12-10** (the ruling sheet, questions 11 and 12; C37, row
      T15): `outer_box` and `bake` are shape work's. They are ruled with this brief and built at
      step 7, by the way Numbers decision 5, the form of the cause, gives; no cause goes into
      Numbers before the part that first uses it is built; and the brief writers draft one list
      of all the causes, saying which wins where two meet. **Proposed here:** what each of the
      two means (Cau 1 to Cau 4), and its rule against each of the other ten in the full list of
      eleven (Cau 5, Cau 6). In short: a cause names the question that asked Numbers for one
      rounding. `working_limit` keeps a fallback's middle rounding, as ruled. `outer_box` and
      `room_size` are two roundings by two parts and never one. `bake` names a rounding that a
      baking of shape work asks for, and `grid_move` one that placement work asks for when it
      restates stored numbers on the other grid and no six is taken in. A matrix taken apart is
      rounded under its caller's cause, named in that caller's brief. Other choice for both:
      reuse `parent_grid`; a list of losses then cannot tell a baking from a placing.
    - (c) The refusals of 3.11 are published names.
    - (d) **The form of a refusal. Ruled 2026-12-10** (the ruling sheet, questions 5 and 6; C3,
      C8, rows T16 and T17). A branch no input reaches returns `working_fault`, the same name in
      every part, told apart by the part the refusal names. A refusal carries four things: the
      part, the fixed name, what is in the way, and one sentence made by the part that owns the
      cause. The first three stay fields a script can act on, so a caller tells a fault in
      Numbers from one in shape work without reading a sentence. The owner writes the words.
      **Proposed here:** what shape work can name as in the way, and a first wording of each
      sentence for him to rewrite (3.11).
15. **Words.** Those under "Words" above. Three widen ruled words of guide section 2. "Level"
    would read "one object set in its holder, with its six and its two grids; for a child page,
    its scale ratio and its origin". "Upright" gains its second sense. "Origin" gains "for a
    rounded angle or skew, the stored angle or skew it is added to". The ruling sheet lists the
    first two under question 12 as words only, for step 7, so they are ruled with this brief
    (C40, part f); the third is new in this draft. Other choice: new words, "stage",
    "square-on" and "base", and the ruled words stay as they are. The triage (finding 8.5)
    proposes words for "shape", "outline" and a drawn letter; this brief needs "outline" only in
    Bak 7.
16. **Curves, arcs and splines (gap 14).**
    - (a) The box of a quadratic or a cubic curve, an ellipse and a rounded rectangle is worked
      by the formulas of Crv 3 to Crv 6, given here in full. Cost: such a box is worked in
      doubles on every chain, so an edge that is truly whole may lie one step out even on an
      upright chain; N6's exactness is kept for objects with straight edges. Other choice: the
      box of the control points, which is exact on an upright chain and far too large (Crv 4).
    - (b) The Document brief's decision 32, what a curve stores, with Document Obj 7 and Obj 9,
      gives a curve two more kinds of piece, an arc of an ellipse and a spline, and asks shape
      work two questions. An arc is a curve of one arc piece and has no kind of its own (stale
      17). Assumed answers, both proposed: an arc piece whose radii cannot reach its end point
      has both radii enlarged by the one factor that just lets them reach; a spline runs where
      its degree, points, weights and knots put it, from the knot numbered by its degree to the
      knot numbered by its count of points, and shape work mends none of them. The box and the
      baking of a curve that has such a piece are not built at step 7 (`kind_not_built`) and
      come with the importer that first needs them, at step 12. So from step 2 to step 12 a
      document may hold a curve that has no box, and neither has a group that holds it, nor a
      child page that holds it and does not cut off (C32, need 29); what placement work does
      with that refusal is its brief's to say. Other choice: build them now on a stored form
      that is not yet ruled.

## 2. What the part holds, what leaves it, and what it rests on

**Holds** (section 9; N7; F2, F3, T2, T3, T5, T7, I7 to I9): Verity's own sine, cosine and arc
tangent; the matrix of a level; the walk of a point through a chain, which is the exact walk
through nested levels that N7 gives this part and the walk in doubles beside it; outer boxes; the
boxes of curves; taking a matrix apart; joining two sixes; baking; its one list of refusals (H7).
**Uses** Numbers and the plain types of Document, and no outside code (H8, H14). It keeps no
state: every operation is worked from its inputs alone (T2). F2 names "T7 and baking" as the
part's jobs; building and taking apart matrices are neither (gap 6), and are taken as meant.

**What leaves the crate.** The plan names the operations; this fixes what each hands back.

| Operation | Hands back | For |
|---|---|---|
| Place a point (Wlk 4) | Whole numbers, with every loss, in order (Wlk 2) | Any part |
| Outer box (Box 1) | Four whole numbers, with every loss | Any part |
| Bake, join (Bak 2, Bak 3) | Whole numbers or a six, with a report (Bak 9) | Any part |
| Walk a point (Wlk 3) | lx, ly and E, as doubles | Strict-double callers; the cases |
| Matrix of a level (Mat 1) | Four doubles | Strict-double callers; the cases |
| Take apart (Apt 4) | An unrounded six, as doubles | Strict-double callers; the cases |

A strict-double caller is the text engine or an outside item (section 9). Placement work and the
door hold whole numbers only (F1, H3) and call the first three alone. Sine, cosine, slant number
and arc tangent are reached by the cases through the last three, or made public for the cases if
the plan needs it.

**Not in this part, and why:** any rounding (Numbers; G1 as ruled); what is stored and any change
to it (Document; a baking's result reaches the document as a change the door carries, and the
earlier values are that change's to keep, T6); what a record holds, a baking's report among it
(Record; C19); which chain to walk and where frames sit (placement work, step 9); drawing,
dragging, snapping and quick answers (the window, in free doubles, F4, F7); fonts and letter
outlines (the text engine, S3; gap 13); importers' choices, and the rounding of a double to a
ratio (step 12; question 12).

**Ruled, and used as ruled:** lengths within 2^53 - 1, so a count is an exact double (N1; Dbl 1);
halves away from zero, and a distance rounded before its origin is added (N3; Wlk 4, Box 2); a
flip is a ratio below zero and a positive angle turns the first axis toward the second (N6; Mat
2, Apt 3); the ranges of an angle and a skew (N5; Trg 1, Apt 5); marks (N3; Bak 9); 1,000 child
steps (N7; Dbl 3); a double reaches Numbers as its bits (G1; Dbl 4); one rounding at the top where
the working fits, and a bound on the asked side where it does not (N7; Wlk 2); a rounded distance
need not be a count (N7; Org 3). **Ruled on 2026-12-10 by the ruling sheet, and used as ruled:**
the exact walk is this part's, and placement work calls it (question 1; Wlk 1, Wlk 2, Wlk 10);
the four ruled roundings from a double stay as they are, and four that take an origin are added
at step 7 (question 12; Org 1); `outer_box` and `bake` are this part's causes (questions 11 and
12; Cau 2, Cau 3); a child page keeps and places all it holds, and draws past its edge unless set
to cut off (question 9; Box 8); `working_fault`, and the four things a refusal carries
(questions 5 and 6; 3.11); the rounding of a double to a ratio is step 12's (question 12; Bak 3).

| Rests on (unruled) | What here leans on it | If he rules the other way |
|---|---|---|
| Document 3: own space; the order of the six | Mat 2, Apt 3, Bak 3 | Those, and each matrix |
| Document 4: a turn acts about the origin | Wlk 8, the session | The worked boxes |
| Document 6: second ratio above zero | Mat 1, Apt 3, Bak 3 | Apt 3's step 4 and Bak 3's signs |
| Document 5, 25C, Fig 3: sizes and crops | Box 3 | The list of Box 3 |
| Document 23: 65,536 points | Bak 10 | Another number |
| Document 32, Obj 7, Obj 9: what a curve stores | Crv 1, Crv 7 | Decision 16(b) |
| Document Grp 3: dissolving a group that is not plain | Bak 3, the session | Decision 10 |
| Document Grp 6: a child page's size and grid | Box 8 | Box 8's geometry |
| Document 43: the setting to cut off | Box 8 | The edge and the field Box 8 reads |
| Placement Nst 3: a place is asked nearest, `parent_grid` | Wlk 10, Cau 4 | Wlk 10's cause |

Every number in the first column is a decision of the Document brief, as draft 3 numbered it, but
for 43, which is new in its draft 4, being written beside this one; the labels are its statements.
Assumed of its decision 3, in full: the first axis runs right and the second down; a point is
scaled, then slanted (the first coordinate gains the second times the slant number), then turned
about the origin of the object's own space, then moved.

**What the door gains at step 7 (C39, C15; the door's decision 33 and table 4.14).** Proposed,
stated in the door's terms, and ruled with this brief. Document may use Numbers alone (section 9),
so it cannot ask shape work; the door may use both.

| Kind of request | Names a state | Outcomes |
|---|---|---|
| Read an outer box: a thing, in a holder the caller names | No | Done; refusal |
| Bake: dissolve a group that is not plain, or flatten a curve's own six | Yes, or its grouped edit | All three |

- **Dor 1.** *The box.* The holder is a page, a group or a child page that holds the thing at any
  depth. The door makes the chain and hands back the box (Box 1), the grid it counts on and each
  loss. It is worked afresh and never stored. Its written read is `read-outer-box`, with the fields
  `thing` and `holder`; it counts as read every thing whose stored values the door handed over (the
  door's Wfm 4). Whether a script may ask it is the host brief's decision 17, his to answer.
- **Dor 2.** *A dissolving* (Document Grp 3; row 29 of Document's 4.16). The caller names the group
  and no six. The door asks shape work for each member's joined six (Bak 3), puts them into
  Document's change, and works that as any change. Written, it is `bake-group`, with the field
  `group`.
- **Dor 3.** *A flattening* (Bak 2). The caller names a curve. Its points are walked through its
  own level, and the door then works two of Document's changes as one: the curve with its new
  points, and its six with offsets 0, ratios 1/1 and no turn or skew (rows 20 and 17). Written, it
  is `bake-curve`, with the field `curve`. The corners of a size have no request yet, since no
  change of Document's makes a rectangle a curve; the cases ask shape work for them.
- **Dor 4.** *How both are taken.* Each is a change wherever the door speaks of one: it can be
  tried, can be one member of a grouped edit, and adds one record and one undo step. An identity
  that is not there, or is of another kind, is Document's refusal and comes first; then a refusal
  of shape work's or Numbers', whole, under its own part; then Document's change.
- **Dor 5.** *Lines.* `box`, the four whole numbers in Box 1's order and then `unit` or
  `child-step`; `allowance`, which is `zero` or `above-zero`, for a box and for a baking (Wlk 4);
  and the door's own `lost` (its Cli 23), in the order of the report (Bak 9). The widest gap has no
  line: it is zero in every baking of step 7.
- **Dor 6.** *Names.* The published line `part` gains the value `shape-work`. The door gains one
  cause, `not_in_holder`, with the thing in the way: "That thing is not inside what was named as
  its holder." A thing in a line of text meets it for any holder above the line until step 9, when
  placement work gives its chain (Placement Dor 5). Nothing new is needed for what is in the way:
  at step 7 it is a thing or a limit, since the entries of a matrix (3.11) reach only strict-double
  callers.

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
- **Str 7.** The exact walk is kept apart from the doubles inside the one crate (decision 1c). Its
  files use Numbers and Document's plain types alone, hold no double type, and do no double
  arithmetic: the lint of H3 is set for them. The file that chooses a chain's working (Wlk 1) is
  the only one that uses both sides. A test reads the crate's files and fails on a double in an
  exact file, or on a use between the two sides. Str 1 to Str 4 bind the doubles side alone.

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
- **Dbl 4.** A double becomes a whole number only by a rounding from a double in Numbers. For a
  place or a box edge, shape work calls the new rounding that takes an origin (Org 2), for a
  length or for a count of child steps as the grid landed on asks. It passes the bits, the
  measure 1/1, a direction, a cause and the origin: a count on that grid. Numbers adds the origin
  to the rounded whole number and checks the range on the sum (Org 3). The result, the loss or
  mark, and any refusal (`length_range`, `child_step_range`) come back as Numbers gives them. An
  angle and a skew never become doubles of degrees on the way in: Trg 1 takes the whole number.

**The four roundings from a double that take an origin** (decision 2; C2). They are Numbers'
operations, stated here because step 7 is their first use. Their names are the Numbers planner's.

- **Org 1.** At step 7 Numbers gains four roundings from a double that take an origin, one each
  for a length, a count of child steps, an angle and a skew. They stand beside the four ruled ones
  (Numbers Dbl 1 to Dbl 4), which keep their inputs, their answers and their refusals.
- **Org 2.** Each takes what Numbers Dbl 1 takes (the double's 64 bits, a measure, a direction and
  a cause) and an origin: a whole number of the very kind it lands on, zero where there is none.
- **Org 3.** The order is fixed. First the bits times the measure are rounded exactly as Numbers
  Dbl 2 and Dbl 3 say, and the loss, a fraction or a mark, is counted then and never again. Then
  the origin is added to the rounded whole number. Then the range is checked, on that sum alone.
  The rounded distance before its origin is a working number and need not be a count (N7; Numbers
  decision 21, a rounded local distance): a length whose rounded distance is out of range and
  whose place is in range succeeds. The origin is never added to the double.
- **Org 4.** An angle's sum comes back into range by whole turns and is never refused (N5). A
  skew's sum must lie strictly between -90 and +90 degrees; the rounded skew before it need not.
- **Org 5.** Refusals, in this order: `not_finite`, whatever the origin; then the range name of
  the kind landed on (`length_range`, `child_step_range`, `skew_range`; an angle has none); and
  `working_fault` on no input. A sum can be in range only where the rounded distance is at most
  2^54 - 2 steps in size, or 179,999,999,998 nanodegrees for a skew, so no working grows.
- **Org 6.** With an origin of zero each gives what the ruled rounding of its kind gives, for every
  input: the same result, loss or mark, or refusal.
- **Org 7.** Worked, the bits in base 16; nearest, and with the measure 1/1, unless it says.
  - *A length, the case that decides.* 12,738,103,345,051,544 is 0x4346A09E667F3BCC. With the
    origin -5,000,000,000,000,000 the rounded distance is past a length's range and the place,
    7,738,103,345,051,544, is inside it: it is handed back, nothing lost. With the origin 0 it is
    `length_range`. The other way about: 1, 0x3FF0000000000000, with the origin
    9,007,199,254,740,991 is `length_range`, though the distance is in range.
  - *A length, the order.* -0.5, 0xBFE0000000000000, with the origin 1: rounded -1, lost -1/2,
    and the place is 0. Added first it would be 1. 1.5, 0x3FF8000000000000, with the origin 100:
    102, lost +1/2.
  - *A length, a mark.* 2^-127, 0x3800000000000000, up, with the origin 5: 6, and the mark
    `almost_step_above`.
  - *A count of child steps.* 9,007,199,254,740,994, 0x4340000000000001, with the origin -3:
    9,007,199,254,740,991, nothing lost; with the origin 0 it is `child_step_range`. A sixteenth of
    a unit, 0x3FB0000000000000, with the measure 1,000/1 and the origin 10: nearest 73, lost +1/2;
    down 72, lost -1/2.
  - *An angle.* 179.5 degrees, 0x4066700000000000, with the measure 1,000,000,000/1 and the origin
    1,000,000,000: -179,500,000,000, nothing lost. 1.5 nanodegrees, 0x3FF8000000000000, with the
    origin 179,999,999,999: rounded 2, lost +1/2, and stored as -179,999,999,999.
  - *A skew.* 90 degrees, 0x4056800000000000, with the measure 1,000,000,000/1 and the origin -1:
    89,999,999,999, nothing lost, where with the origin 0 it is `skew_range`. 89 degrees,
    0x4056400000000000, with the same measure and the origin 1,000,000,000: `skew_range`.
  - *Every kind.* An infinity, 0x7FF0000000000000, with any origin: `not_finite`.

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
  - the sine of an angle with its sign changed (Numbers Ang 4) is the sine with its sign changed,
    and the cosine is the same; the cosine of an angle is the sine of that angle plus a quarter
    turn; the sine of a half turn less an angle is the sine of the angle. Each is equality of bits;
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

- **Mat 1.** It takes one level: a six as Document stores it (Document Six 1 to Six 3: no ratio of
  zero, the second ratio above zero) and the two grids. It gives four doubles a, b, c, d. The
  offsets are not part of it: they stay whole numbers (Wlk 4).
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
  and 1/1 at -180 degrees, the stored mirror top to bottom (Document Six 3): 1, 0, 0, -1.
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
  top level. The top level's offsets are its origin and are added after the rounding (N3). Whether
  the chain is upright is asked in whole numbers, of every level: its angle is a count of quarter
  turns (Numbers Ang 5) and its skew is zero. An upright chain is walked by Wlk 2 and any other by
  Wlk 3, whoever asks (Str 7).
- **Wlk 2.** This is the exact walk through nested levels that N7 gives shape work: whole-number
  work of this part's own, built and first proved at step 7, and the same walk placement work
  calls at step 9 (question 1). An upright chain is walked exactly, with no double, by the ruled
  rule of Numbers Chi 12, here for two coordinates. The point's two counts are made unrounded
  (Numbers Chi 9). Each level scales each coordinate by its own ratio with the change of grid
  (Numbers Chi 10), turns the pair by its quarter turns (Numbers Ang 6), and, below the top, adds
  its offsets (Numbers Chi 10). At the top each coordinate is rounded once with the top offset as
  its origin (Numbers Chi 11). Where a step does not fit, Numbers Chi 12's fallback applies as
  ruled, for nearest and for down and up alike: the point is rounded at that level with the cause
  `working_limit`, on the side that keeps a down or an up true, a quarter turn above counting by
  its sign; the result is then a bound (N7). One level needs no fallback. Numbers Chi 12 is a rule
  for one coordinate, so a coordinate that does not fit is rounded and the other stays exact.
  Every loss is handed on, in the order of the levels where it was met and, at one level, the
  first coordinate before the second, each with its level, its grid and its cause.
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
- **Wlk 4.** A point is placed by rounding lx and ly to nearest, each by Dbl 4 with the top level's
  offset as its origin. The true local distance lies within the allowance of the double that was
  rounded. The allowance goes to a strict-double caller and to the cases; any other caller is told
  only whether it was zero. On an upright chain the rounding is Wlk 2's and there is no allowance,
  which counts as zero. On both, the top rounding carries the cause the caller names (Cau 4).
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
  -5,000,000,000,000,000 the place is 7,738,103,345,051,544, which fits: it is handed back (Org
  3). The origin of any level's own space walks to lx 0, ly 0, E 0.
- **Wlk 10.** One point through both callers (question 1). The point (1,997, 7) of an object on the
  child grid. The object's level: ratios 9,223,372,036,854,775,781/9,223,372,036,854,775,783 and
  1/3, no turn, offsets 0 and 5 child steps. It sits in a child page on the child grid, set on a
  page: ratios 9,999,999,999,999,997/9,999,999,999,999,999 and 5/4, one quarter turn, offsets -12
  and 40 units. Asked for nearest with the cause `parent_grid`, as placement work asks (Placement
  Nst 3), the place is -12, 42 and three losses are handed on, in this order:
  1. at the second level the first coordinate does not fit: it is rounded to 1,997 child steps,
     lost +3,994/9,223,372,036,854,775,783, cause `working_limit`;
  2. at the top, the first coordinate: exactly -11/1,200, rounded 0, lost +11/1,200, `parent_grid`;
  3. at the top, the second: 2, lost +30,000,000,000,003,991/9,999,999,999,999,999,000,
     `parent_grid`.

  Step 7 calls the walk with the two levels written out. Step 9 builds the same two levels as a
  document and asks placement work. The place, and every loss with its level, grid and cause, must
  be the same; so must those of Wlk 9's first point, whose chain is not upright. Flattened by a
  baking (Bak 2), the point has the same place and losses, with `bake` for `parent_grid`.
- **Wlk 11.** Worked, down and up through a fallback and a quarter turn. Write q for
  7,968,000,000,000,000,001/8,000,000,000,000,000,001, as Numbers Chi 13 does. A path whose points
  all lie at (100, 100), on the child grid; two levels on the child grid, each with ratios q and q
  and offsets 0, the second with one quarter turn. The true place is about -99.2016, 99.2016, and
  no second scale fits. Each edge of the box is a walk of its own. The second coordinate, which
  the turn leaves above zero: low, rounded down at the middle and at the top, 99 then 98; high, up
  and up, 100 then 100. The first, whose sign the turn changes: low, up at the middle and down at
  the top, 100 then -100; high, down and up, 99 then -98. The box is -100, 98, -98, 100. Each edge
  is on its asked side; two of them are one step further out than the closest (N7).

### 3.6 Outer boxes (T7; decisions 7 and 8)

- **Box 1.** It takes an object's geometry and a chain from the object's own space, each thing and
  each level with its Document identity, and nothing else. An identity is read for nothing but to
  say, in a refusal, which thing is in the way (3.11); no answer depends on it. It gives four whole
  numbers on the top level's outside grid, in the order low first edge, low second edge, high first
  edge, high second edge. It is a rebuildable answer and is never stored.
- **Box 2.** How it is rounded outward. Each candidate is a double with its own allowance: for a
  walked point, lx with E. Along the first axis the low side of each candidate is its value less its
  allowance and the high side its value plus its allowance, one subtraction and one addition. The
  lowest low side is rounded down and the highest high side rounded up, each once, by Dbl 4, with
  the cause `outer_box` and the top level's offset as origin. The second axis is alike. On an
  upright chain the candidates are exact fractions, rounded the same two ways by Numbers Chi 11.
- **Box 3.** Geometry, by kind (Document 4.4). A frame, a rectangle and a child page that cuts off:
  the four corners of the size, from (0, 0) to (width, height). A child page that does not cut off:
  Box 8. A placement: the four corners of its crop,
  from (left, top) to (left + width, top + height) in the placement's own space, which is its
  source's (Document Fig 3). A line and a free curve: Crv 2 to Crv 4. An ellipse and a rectangle
  with a corner radius: Crv 5 and Crv 6. A group, and anything else that holds objects as a group
  does: every candidate of every member, each through the member's own level and then the group's
  chain. Every object has at least one point: a path has two or more (Document Obj 7) and a group
  one member or more (Document Grp 4), so "nothing at all" cannot come in.
- **Box 4.** The promises. The true object lies inside the box, edges included. On an upright
  chain whose working fits, each edge of an object with straight edges is the exact edge rounded
  outward, and is the exact edge when that is whole. Elsewhere an edge passes the true edge by
  less than one step plus twice its candidate's allowance; after a `working_limit` rounding it
  is a bound and may pass it by more (N7). Every corner and every end of a path that Wlk 4 places
  by the same chain lies inside the box, unless that placing took a `working_limit` rounding. A
  curve's control points may be placed outside its box: the box is of the curve (Crv 4).
- **Box 5.** Degenerate inputs. A single point, or a path whose points coincide, has a box one or
  two steps wide along each axis, unless its place is whole and its allowance zero, when the low and
  high edges are equal: the point (100, 0) turned 30 degrees has the box 86, 49, 87, 51. A scale of
  zero cannot come in (Document Six 2). No input is refused for being thin.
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
- **Box 8.** A child page (decision 8d; D4). That everything it holds is kept and placed, whatever
  its size, that what passes its edge is drawn by default, and that cutting off is a setting the
  author chooses, are ruled (question 9); that the setting is stored follows. The setting is
  Document's decision 43, what shows past a child page's edge: the edge is the box of the child
  page's own size, in its own space. Shape work reads it.
  - *Not cutting off, the default:* the box holds the four corners of the child page's size and
    every candidate of everything it holds, each sent through the object's own level, then the
    child page's, then the chain, as for a group (Box 3).
  - *Cutting off:* the box is that of its size alone. What it holds is not read, so a thing in it
    that has no box yet (Crv 7) refuses nothing.
  - *One child page in another:* each goes by its own setting. One that cuts off gives the page
    around it, or a group, its own size and no more.
  - *An object a child page holds,* asked about itself, has the same box under either setting. The
    setting changes what is drawn, never where a thing sits.
  - *Worked.* A child page on the child grid of 288,000,000,000 by 144,000,000,000 child steps
    (2,000 by 1,000 mm), ratios 1/50 and 1/50, offsets 2,880,000 and 14,400,000 units, holds one
    rectangle at 216,000,000,000 and 72,000,000,000, of 144,000,000,000 by 36,000,000,000, which
    passes its right edge. Cutting off, the box is 2,880,000, 14,400,000, 8,640,000, 17,280,000.
    Not cutting off, it is 2,880,000, 14,400,000, 10,080,000, 17,280,000. The rectangle's own box
    is 7,200,000, 15,840,000, 10,080,000, 16,560,000 under both. Nothing is lost in any.

### 3.7 Curves (D7; decision 16)

- **Crv 1.** Shape work reads the kinds Document stores (Document Obj 7, Obj 9) and changes none
  except by a baking. At step 7 it answers for straight lines, quadratic curves and cubic curves,
  for whole ellipses, and for rectangles with a corner radius.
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
- **Crv 6.** A corner radius is drawn no larger than half the smaller side, whatever is stored
  (Document Obj 8; card 4, P8-89); the drawn radius is a whole or half step. The box of a rectangle
  with a corner radius is the box of its four corner circles: each has the drawn radius, sits that
  far in from its corner along both sides, and is worked as Crv 5 from its centre and the ends of
  its two half-axes. Together they reach every edge the rounded shape reaches. On an upright chain
  it is the rectangle's box, by Wlk 2. Worked: 200 by 100, radius 30, turned 30 degrees: -40, 10,
  163, 176.
- **Crv 7.** An arc piece and a spline are `kind_not_built` at step 7, by name, in a box and in a
  baking (decision 16b), and the refusal names the curve that has one. Assumed of Document Obj 7,
  what a curve stores: an arc piece stores two radii, a turn, which arc and which way; a spline a
  degree from 1 to 9, weights and knots as ratios, weights above zero. An arc is a curve of one arc
  piece, with no kind of its own (Document Obj 9).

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
  offsets go to steps; the angle and the skew with the ratio 1,000,000,000/1; these by the ruled
  roundings, which take no origin (decision 2c). The scales go by the rounding of a double to a
  ratio, which Numbers gains at step 12 (question 12). Each carries the cause the caller's own brief
  names (Cau 4). An angle of 180 is stored as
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
  is Document Six 3's own example. Mirror left to right (-1, 0, 0, 1): -1, 1, 0, 0. Half turn (-1,
  0, 0, -1): 1, 1, -180,000,000,000, 0. A quarter turn stretched by 2 and 3, (0, 2, -3, 0): 2, 3,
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
  Numbers Chi 12's fallback may add a `working_limit` rounding of its own, which is reported too.
- **Bak 2.** Flattening a transform into points. It takes a path of lines, quadratic and cubic
  curves, or the four corners of a size, and a chain. Every point, control points too, is walked
  and placed by Wlk 4. Kinds are kept: the true image of such a curve is the curve of its walked
  points. Each new point lies within half a step, plus the allowance, of the true image along each
  axis, and so does every point of the curve. Points that were equal stay equal. Rounding may make
  two edges touch or cross that did not: this kind makes no new points and decision 12 does not
  bind it. An ellipse, a corner radius, an arc and a spline are `kind_not_built` here.
- **Bak 3.** Flattening a transform into a joined six (Document Grp 3): the six that does what the
  inner six and then the outer six did. A group and its members are on one grid, so a join never
  crosses grids. Exact in three cases, tried in this order.
  - *The outer six has no skew and ratios of one size s.* Ratios: s times the inner ratios (Numbers
    Rat 3), the first with its sign changed if the outer first ratio is below zero. Angle: the outer
    plus the inner; for an outer mirror, the outer minus the inner (Numbers Ang 4). Skew: the inner;
    for an outer mirror, the inner with its sign changed.
  - *The outer six has no skew and the inner six is upright.* Angle: the sum. Skew: zero. Ratios:
    where the inner angle is 0 or 2 quarter turns, outer first times inner first and outer second
    times inner second; where it is 1 or 3, outer second times inner first and outer first times
    inner second.
  - *The inner six has no skew, ratios of one size, and an angle of 0 or a half turn.* Ratios:
    outer first times inner first and outer second times inner second. Angle: the outer plus the
    inner. Skew: the outer.

  Document Six 3 then gives the stored spelling. In each, the joined offsets are the inner offsets
  sent through the outer level by Wlk 2 or Wlk 3 and placed by Wlk 4, the only rounding. A ratio
  product that will not fit is Numbers' `ratio_range`. Any other pair is `join_not_exact`
  (decision 10), and one member that does not join refuses the whole dissolving, naming that
  member. That holds until step 12 (question 12). Checked on sample S12: 3,000 joins, the joined
  six's matrix within 4.7 x 10^-16 of the product of the two matrices, in proportion to the
  largest entry.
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
- **Bak 7.** Turning text into outlines. Not built at step 7. Shape work will bake an outline it is
  handed, by Bak 2, and asks no part for one. The text seam brief's decision 8, a glyph's outline
  as a second question, has the seam answer it. Proposed for who asks (need 27): the door, which
  may use both parts, asks the seam and hands shape work the outline. The door's brief agrees (Door
  Ltr 4). One old test may serve as its measure when it is built: letters compared with the
  engine's own outlines, at most 8 pixels in 1,000 differing after a slight blur (card 6, L125, as
  corrected).
- **Bak 8.** The promise, for every baking that makes new points (decision 12). No two edges of the
  result cross unless their true edges did. A point that two pieces share, or that two results of
  one baking share, is rounded once and has the same whole numbers wherever it is used. The side
  of an edge a point lies on, and whether two edges cross, are worked exactly: lengths differ by
  less than 2^54 and a product of two differences is below 2^108, inside Numbers' 128 bits.
- **Bak 9.** The report. Every rounding's loss or mark, in the order of the points, each with its
  cause; the largest allowance, which goes as a double's bits to a strict-double caller and to the
  cases, and to any other caller only as whether it was zero; and the widest gap, zero when no kind
  was replaced. The widest gap is a length, rounded up by name from the double that bounds it. No
  "largest loss" is worked out: a mark is not a number. It is handed over whole, with the baking's
  result, as whole numbers, fractions and fixed names, so every part of it can be spelled without a
  second rounding. Shape work keeps none of it. No record keeps it either, as the Record brief
  proposes (its decision 14c; C19); the door's answer lists it (Dor 5; T5), and the earlier values
  are kept in the record (T6).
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
| Both callers get one answer (Wlk 10) | One walk, called twice; two cases at step 9 |
| The exact walk at any depth (Wlk 2) | A loop over Numbers' bounded steps; cases to 100,000 |
| A walk not refused is finite (Wlk 6) | The range test; argued here |
| A curve lies inside its candidates (Crv 4) | Crv 4's argument; its allowance **sampled only** |
| An ellipse's box holds it (Crv 5) | **Sampled only;** bound owed in the plan |
| The arc tangent's bound (Trg 6) | Owed in the plan, with its method |
| Bak 3's three joins are exact | Algebra; checked on a sample |
| Bak 2's half step | A curve's point is a weighted mean of its control points |
| Apt 6's coming back | **Sampled only,** and claimed for the samples alone |

### 3.11 Refusals

A refusal is a returned value (R10, H7, standard section 6). **Ruled 2026-12-10** (questions 5 and
6; C3, C8): it carries four things. The **part** is `shape-work`. The **fixed name** is published.
**What is in the way** stays a field a script can act on. The **sentence** is made here, one for
each name, and the owner writes the words. What is in the way is nothing, or one of these: a thing,
by the identity it was handed over with (Box 1); an entry of a matrix, by its letter; or a limit,
by its name. So the door can pass a refusal on whole (Door Ref 3, what the door does with a lower
part's refusal).

| Name | Cause | In the way | Met in |
|---|---|---|---|
| `entry_not_finite` | An entry that is not-a-number or an infinity | The entry | Apt 1 |
| `matrix_range` | An entry below 2^-255 or at or above 2^255 in size | The entry | Apt 2 |
| `flat_matrix` | A matrix that squeezes the page onto a line or a point | Nothing | Apt 2 |
| `walk_range` | A number on a walk's way, or its allowance, out of range | The thing | Wlk 6 |
| `join_not_exact` | Two sixes that do not join in whole numbers | The member | Bak 3 |
| `kind_not_built` | A kind a box or a baking cannot yet take | The object | Crv 7; Bak 2 |
| `too_many_points` | A baking's result above 65,536 points | The limit | Bak 10 |
| `working_fault` | A branch no input reaches | Nothing | Below |

**A first wording,** proposed, for him to rewrite. No case checks the words, only that each is one
line, not empty, and different from the others.

- `entry_not_finite`: "the matrix holds an entry that is not a finite number"
- `matrix_range`: "the matrix holds an entry too large or too small to take apart"
- `flat_matrix`: "the matrix flattens everything onto a line or a point"
- `walk_range`: "the scales above this object are too large or too small to work with"
- `join_not_exact`: "this object's scale, turn and slant cannot be joined exactly to its group's"
- `kind_not_built`: "Verity cannot yet work this out for a shape of this kind"
- `too_many_points`: "the result would have more than 65,536 points"
- `working_fault`: "a fault in shape work itself: a step that no input can reach was reached"

**`working_fault`.** It is the same name in every part, told apart by the part (question 5). Here it
stands last, and is returned only where no other cause holds: for a scale from a count that does not
fit (Numbers Chi 12 says it always fits), a second scale of zero (Apt 3), an object with no point
(Box 3). No input causes it, so no case can; the cases owe instead that no operation returns it.

**Numbers' refusals.** `length_range` and `child_step_range` (Dbl 4, Box 7), `ratio_range` (Bak 3)
and Numbers' own `working_fault` are handed on whole, under the part Numbers and their own names, so
a caller tells a fault in Numbers from one here by the part alone. `unrounded_range` is met by the
walk and answered by its fallback (Wlk 2), never handed on. Any other refusal of Numbers would mean
that shape work had asked wrongly, `not_finite` among them: that is shape work's `working_fault`.

### 3.12 The two causes (N3; decision 14b)

Ruled 2026-12-10: the two causes are shape work's, ruled with this brief and built at step 7
(questions 11 and 12). Everything below is proposed. Cau 5 and Cau 6 are this part's lines of the
one list of eleven that the brief writers draft, so a neighbour's brief must give each pair the
same answer. The list is kept with Numbers.

- **Cau 1.** A cause names the question that asked Numbers for one rounding, and one rounding
  carries one cause. Two causes compete only where both could describe that one rounding. Where two
  parts each round, one after the other, there are two roundings, each with its own cause and its
  own loss, and neither wins.
- **Cau 2.** `outer_box` is the rounding of one edge of an outer box onto the grid the box is
  wanted in: down for a low edge, up for a high one (Box 2). Nothing else carries it.
- **Cau 3.** `bake` is the rounding of a number that a baking of shape work hands back: a flattened
  point or corner (Bak 2) and a joined offset (Bak 3), to nearest, and a widest gap, up (Bak 9).
- **Cau 4.** Two roundings near these carry neither. A point placed for a caller (Wlk 4) carries
  the cause the caller names, which is `parent_grid` for a place that is worked out and never
  stored (Placement Nst 3). A six taken from a matrix is rounded by its caller (Apt 5), under the
  cause its brief names.
- **Cau 5.** `outer_box` against each of the other ten.
  - `typed`: they never meet. A typed size is rounded when it is typed; the box is worked from the
    stored count.
  - `scale`: `outer_box` wins. The ratios are worked inside the walk, where nothing is rounded for
    their sake.
  - `parent_grid`: `outer_box` wins. An edge is also a place on the parent's grid, but that name is
    left to placed points.
  - `working_limit`: it keeps the middle rounding of a fallback, as ruled; `outer_box` has the
    rounding at the top. They are never one rounding.
  - `formula` and `shown`: they never meet. Those two round a value, and no edge is one.
  - `bake`: they never meet. A baking hands back no box, and a baked thing's box is worked after,
    from its new whole numbers.
  - `line_place`: they never meet. An inline object's box is worked, with `outer_box`, before the
    engine is asked; the engine then sets its place in the line, with `line_place`.
  - `room_size`: two roundings by two parts, and neither wins. Shape work rounds the edge onto the
    grid of the holder it was asked for, with `outer_box`. Only if that is the child grid does
    placement work round the whole number again, to units, with `room_size` (Placement Clr 2). An
    edge on the unit grid is never rounded twice. Worked: an object 1 child step wide, first ratio
    -1/2, first offset 1,500 child steps. Its low edge is at -1/2 of its own: -1, lost -1/2 of a
    child step, `outer_box`, so the edge is 1,499. For a frame at offset 0 it is then taken down
    to units: 1, lost -499/1,000 of a unit, `room_size`.
  - `grid_move`: they never meet. `grid_move` restates stored numbers and no box is stored. A moved
    object's box is worked after the move.
- **Cau 6.** `bake` against each of the other ten.
  - `typed`: they never meet. A typed angle or scale is rounded as `typed`; a baking starts from
    what is then stored.
  - `scale`: `bake` wins where a baking works a ratio into a stored number. `scale` is left to a
    size or an offset scaled with no baking.
  - `parent_grid`: `bake` wins. The place is the same, but a baked one is stored.
  - `working_limit`: as in Cau 5. It keeps the middle rounding, and the report shows both.
  - `formula` and `shown`: they never meet. A baking takes no value.
  - `outer_box`: they never meet, as in Cau 5.
  - `line_place`: two roundings, and neither wins. A glyph's place in its line was rounded by the
    engine; if text is ever baked into outlines (Bak 7), each point is rounded with `bake`.
  - `room_size`: they never meet. A room is put into a question and never stored.
  - `grid_move`: what is worked into the number decides. If a level is worked into it, whatever its
    ratios, turn, skew and offsets, it is `bake`, and a change of grid on the way is part of that
    one rounding (N7: a scale and a change of grid are one, never two). If a stored number is
    restated on the other grid and no level is worked into it, it is `grid_move`, and placement
    work asks for it (Placement Grd 3). One number never takes both. Worked: 1,500 child steps
    restated in units are 2, lost +1/2, `grid_move`. The same 1,500 flattened through a level with
    the ratio 1/3 onto the unit grid is exactly 1/2: 1, lost +1/2, `bake`.

## 4. The four questions (A6), and the author (A7)

1. **What goes in the journal?** Nothing: shape work writes no record. A box, a matrix and an
   unrounded six are rebuildable answers (T7). A baking's whole numbers reach a record only inside
   the change that carries them, with the earlier values beside them (T6). Its report is handed
   over as whole numbers, fractions and fixed names; the answer lists it, and no record keeps it
   (the Record brief's decision 14c, proposed).
2. **Where does it round?** Nowhere itself. It asks Numbers, in four places: a box edge, down or
   up, cause `outer_box` (Box 2); a placed or baked point, nearest, with the cause `bake` when
   baking and the caller's cause otherwise (Wlk 4, Bak 1); a widest gap, up, cause `bake` (Bak 9);
   and, on an upright chain whose working does not fit, the middle rounding of the fallback, cause
   `working_limit` (Wlk 2). The caller of Apt 4 rounds the unrounded six.
3. **What shows before it settles?** Nothing of its own: every operation finishes at once. A turn
   in progress is the window's, in free doubles, and stores nothing (T4). The window's quick
   answer may differ from the settled box by a hair, since its sine is not this one (gap 15); the
   settled box replaces it (P3).
4. **What does its cache depend on?** It has none. A caller's kept box depends on exactly: the
   object's own geometry (size, points and kinds, corner radius, crop); for a group, the same for
   every member at every depth, with each member's six; for a child page, its setting to cut off
   and, where it does not, the same for everything it holds (Box 8); every six and both grids of
   every level of the chain; and the program's version, because Wlk 3's formula, the curve
   workings and the arc tangent's method are fixed methods that a later version may change by
   ruling. Not the camera, the selection, the page's other objects or the order of work.

**A7 applies in part.** The author never calls this part, but sees two of its answers at once:
the box of a turned thing, and what a dissolving did. The session is the Document brief's, taken
on from its step 7. Group [12] on page [3] has offsets 2,880,000 and 2,880,000; it holds frame [4]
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
   11,225,599. The report names those two losses, each with the cause `bake`, and shape work keeps
   neither. The picture now sits up to half a unit from where it was: its box is 2,283,460,
   12,172,255, 11,242,714, 21,131,510, the high first edge one unit lower.
3. **Undoes.** Sees the group back. The earlier sixes come back from the record (T6); nothing is
   multiplied back, and the picture's box is again the one of step 1.
4. **Stretches a group to ratios 2/1 and 1/1, turns a member 15 degrees, and dissolves it.** Sees a
   refusal that names the member: its six does not join its group's exactly (`join_not_exact`, from
   shape work; decision 10). Nothing changes. Had the member been a plain frame, or turned a quarter
   turn, it would have dissolved. From step 12 such a join is to
   be rounded, not refused (decision 10).
5. **On another page, sets a drawing to cut off what passes its edge.** The drawing is the child
   page of Box 8, 40 mm wide on the page, with a rectangle that runs 10 mm past its right edge. Sees
   the part past the edge go, and the drawing's selection box shrink by those 10 mm: its box was
   2,880,000, 14,400,000, 10,080,000, 17,280,000 and is 2,880,000, 14,400,000, 8,640,000,
   17,280,000. The rectangle is still held, whole and where it was. Undone, all of it shows again.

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

**The exact walk, first proved here (N7, ruled; question 1).** Numbers proved the operations at
step 1; these prove the walk. (a) Every worked sequence of Numbers Chi 13 that ends in a place,
one to four levels, walked by Wlk 2 with a second coordinate of 0 and second ratios of 1/1: the
result, and every loss with its level, grid and cause, in order. Those asked for down or up are
asked as a box's edges. (b) Wlk 10 and Wlk 11. (c) The chain of 300 levels of the Numbers brief's
section 6, from 7 child steps to 7, with one rounding. (d) 100,000 levels of whole moves, each
with a first offset of 1: the point (0, 0) lands at 100,000 and 0, and no walk uses the machine's
own stack (H7; row T26). That case has no timing yet. (e) 1,000 fixed-seed upright chains of one
to four levels, checked against the case writer's own single rounding of the exact place. Each
must fit. Placement work proves at step 9 that a document's nesting gives the right chain.

**The four new roundings (question 12).** Every line of Org 7, for each kind of number; and, for
1,000 fixed-seed doubles of each kind, an origin of zero against the ruled rounding (Org 6). These
are cases of Numbers, and run in its test program.

**The refusals and the causes.** Every name of 3.11 is met by a case that checks its part, its name
and what is in the way, but for `working_fault`, which no case can cause. Every loss that any case
meets has its cause checked, and both worked pairs of Cau 5 and Cau 6 are cases.

**A child page's edge (question 9).** Box 8's worked case, under each setting, and once more with
the child page inside a group and inside another child page. The same document then serves drawing
(step 10) and export (step 13).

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
- N3: round halves toward zero in Wlk 4; add the top offset before rounding; add an origin to the
  double (Org 3); hand back a box edge under `parent_grid`, or a baked point under `grid_move`.
- N5, N7: check a rounded distance's range before its origin is added, for each kind of number
  (Org 3, Org 4); refuse an angle's sum that passes a half turn.
- N6: walk in doubles a point on an upright chain whose working fits. N7: round at a middle level
  of an upright chain whose working fits; round both coordinates where one does not fit; hand on
  the last loss alone; keep the asked direction at the middle under a turn that changes the sign
  (Wlk 11).
- H3: use a double in a file of the exact walk (Str 7).
- D4: leave what passes a child page's edge out of its box where it does not cut off; count it where
  it does (Box 8).
- T1, I7: slant the second axis; turn before the slant; swap c and b.
- T2: give a box worked for other inputs. T3: apply a group's six to a member twice.
- T5: round a baked point twice; drop a loss from the report; give two equal points two places;
  change the sign of the skew, or not, for an outer mirror in Bak 3.
- T7: round a high edge down; drop the allowance; drop the error-free sum of Wlk 3, step 7, which
  only a chain of the tight path shows (Wlk 5); take a curve's box from its control points; take a
  group's box from its members' boxes.
- I9: let (1, 2, 2, 4) through; give a mirror a second scale below zero.
- H7, R10: hand back an infinity instead of `walk_range`, for a coordinate and for the allowance
  (Wlk 6); refuse under the wrong name; hand on a refusal of Numbers as shape work's own.

**X10, by repetition.** 400 quarter turns of a box by Wlk 2 end at its start, the first three
checked beside it. 1,000 boxes of 1,000 different fixed-seed objects, each worked twice with
other work between, agree pair by pair. For 1,000 fixed-seed sixes drawn as S5, Mat 2 then Apt 3
gives back the angle and the skew to the nanodegree, the first scale within 4 parts in 2^53 and
the second within one part in 10^12; the outward step is proved apart by Mat 3's saved bits (X9).
400 joins of a quarter turn by Bak 3 end at the first six.

**X12.** Seeds are fixed and written in the cases.

**Not provable until a later part exists:** that "every machine" gives the saved bits, until a
second machine runs them; that placement work asks for the walk, builds none of its own, and gets
the place and the losses of Wlk 10 (step 9); that what passes a child page's edge is drawn, or is
not, as its setting says (steps 10 and 13); that the window's drawn points lie in the settled box
(step 10); that an importer rounds the unrounded six in Apt 5's order and reports (step 12); Bak 4
to Bak 8; that a record keeps what T6 asks; that `working_fault` is never met, which rests on the
bounds (3.11).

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
  `ellipse.py`. Python's doubles stand in for the crate's; no Rust was written or run. The numbers
  new in draft 3 (Org 5, Org 7, Wlk 10, Wlk 11, Box 8, Cau 5, Cau 6) were worked in whole numbers
  and fractions by `calc1.py`, `calc2.py` and `calc4.py`, and all again, in another language and
  with no shared code, by `third.js`, in the scratchpad folder `shape3`. Draft 2's numbers are
  unchanged and were not worked again.
- **The bounds are tested, not proved.** 3.10 lists each. The plan owes a written bound for Wlk
  3 on both of its paths, for the allowances of Crv 3 and Crv 5, and for the arc tangent. If a
  bound needs a larger constant, an edge that lies within the allowance of a whole number may
  change by one step, and the worked allowances of Wlk 7 and Box 6 change.
- **The sine.** The brief writer checked the angles of Trg 3 and two samples of 20,000, not all
  360,000,000,000. Decision 3(b) names the proof.
- **The language.** Not checked here: that the compiler never fuses a multiply and an add unasked,
  that its square root is the IEEE one on every target, and that its cast of a large whole number
  rounds halves to even. The saved bits and Trg 5's case are the checks.
- **The neighbours.** The Document brief's draft 4, the text seam brief's draft 2 and perhaps
  others were being written while this was. Their statements were read as they stood, only where a
  finding of the cross-read points. Document's decision 43 was read as first written; its statement
  under Document Grp 6 was not yet there.
- **The causes of the other briefs.** Cau 5 and Cau 6 were written from what those briefs say their
  causes mean. `ROUNDING_CAUSES.md` has since set all the briefs side by side and finds one outcome
  for every pair.
- **Not run:** the gate, the map tool, and any check but `typos` and the line form on this file
  and the gaps file.

## 9. Changes from draft 2

Draft 2's answers to the blind read of draft 1 are in draft 2, as committed (71f06f3). "C" numbers
are the cross-read's conflicts; "row", "need" and "stale" are its tables (the head says how).

**The rulings of 2026-12-10.**

- **Question 1** (C1, row T14, need 38). The exact walk is shape work's, built and first proved at
  step 7, and placement work calls it. Decision 1(a) is ruled; 1(c) and Str 7 keep it apart from the
  doubles; Wlk 1, Wlk 2 and Wlk 4 say it; Wlk 10 is the point through both callers; Wlk 11 and
  section 6 are the proofs that came with it. The refusal `chain_is_upright` is gone.
- **Question 5** (C3, row T16). `working_fault`, in 3.11.
- **Question 6** (C8, row T17). A refusal carries part, name, what is in the way and one sentence:
  decision 14(d) and 3.11. Box 1 takes each thing's identity, so a refusal can name it.
- **Question 9** (C30, row T21, need 25). Decision 8(d) and Box 8: the box under each setting.
- **Question 11** (C37, row T15). Cau 1 to Cau 6: each of the two causes against the other ten.
- **Question 12** (C2, row T28, need 23). The four ruled roundings stay as they are; four that take
  an origin stand beside them: decision 2, Dbl 4 and Org 1 to Org 7. Draft 2's request to change
  ruled Numbers Dbl 1 is withdrawn. Its list also settles decision 10: the rounding of a double to a
  ratio is step 12's (need 24).
- **Questions 2, 3, 4, 7, 8 and 10** ask nothing of this part.

**The cross-read's other items.**

- **C7, row T27, need 28.** Decision 10 and Bak 3: a dissolved group's new sixes are supplied in
  three exact cases and refused otherwise until step 12.
- **C15.** Section 2, Dor 6: the door's published line gains `shape-work`.
- **C19, need 26.** Decision 11(a) and Bak 9: what is handed over, in what form, and that no record
  keeps it.
- **C31.** The head's rule for citing another brief, and its brief's name on each such citation.
- **C32, need 29.** Decision 16(b) and Crv 7: what has no box until step 12, and the two assumed
  answers about arcs and splines.
- **C39.** Section 2: what the door gains at step 7.
- **C40, part (f).** Decision 15: "level" and "upright" are ruled with this brief; "origin" joins
  them.
- **Need 27.** Bak 7: the door is proposed as the part that asks for a letter's outline.
- **Row T26.** Section 6: the depths the walk is tested to, now that the walk is here.
- **Stale 17.** The arc object is gone from Crv 7, 3.11 and decision 16(b).
- **Stale 18.** The session's group is [12].

**Not settled here, and why.**

- **C31, the general rule.** A line in the rules for brief writers is the lead's.
- **Need 24.** No brief yet owns the rounding of a double to a ratio; by the ruling the importers'
  brief will.

**Also changed.** Wlk 2 now says that a coordinate that does not fit is rounded alone, and in what
order losses are handed on, since two callers cannot otherwise be compared. Labels are kept where
the meaning is unchanged; Str 7, Org 1 to Org 7, Wlk 10, Wlk 11 and Cau 1 to Cau 6 are new.

**After the second cross-read** (`docs/reviews/BRIEFS_SECOND_CROSS_READ.md`; F numbers are its
failures). New: Dor 1 to Dor 6, in section 2.

- F1: section 2 states what the door gains at step 7: a read of a box, two bakings, their written
  forms and lines, one cause and the value `shape-work`. The words "the requests are the door's
  brief to state" are struck.
- F3: Dor 1 points to the host brief's decision 17 for whether a script may read a box.
- F4: decision 11(a), Bak 9 and section 4 cite Record's decision 14(c), proposed. C19, C15 and C39
  leave the list of what is not settled.
- F13: Wlk 4 and Bak 9, who is handed the allowance.
- Question 9: decision 8(d) and Box 8 say that storing the setting follows from the ruling.
- Causes: Cau 5 and Cau 6 already say "never meet"; nothing changes.
- Old words: Bak 7 and need 27, on the door; section 8, on the neighbours' causes.
