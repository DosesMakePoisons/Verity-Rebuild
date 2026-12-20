# Numbers: the brief for step 1

**Ruled 2026-12-10.** The owner ruled that day on every decision of this brief: first on
decisions 9, 14 and 17, each against draft 2's text, and then on all the rest, each as
recommended ("Yes to all eighteen Numbers decisions"). Numbers is step 1 of the build order.
The planner, the case writer and two builders working apart build from this text alone, so
whatever it leaves out or gets wrong is built twice. Its history: drafts 1 and 2 (2026-12-04),
the first answered by a blind read and the second by a second opinion from the other model
family (W4); draft 3 (2026-12-10, "Yes, write draft 3"), which wrote the first three rulings
through and worked every number again at 1,000 child steps to the unit; a revision the same day
after a second opinion on decisions 18 to 20; and this ruled text. Section 8 lists the changes.
The few things still labelled **proposed** here rest on a guide rule the owner has not ruled, or
on another part's brief, and each such place says which.

**Amended 2026-12-10 for the owner's ruling C16 ("Yes, a refusal").** A step that no input can
reach returns one refusal of its own, `working_fault`, never a made-up value and never another
cause's name. It is the eleventh name in the table of 3.1, stands last, and is returned only
where no other cause holds. So "never refused" in this brief means never refused for any
input: `Decimal::to_ratio`, `Decimal::to_angle` and `ChildSteps::to_length` can return
`working_fault`, and nothing else. Gen 4's "every name" now counts eleven. Gen 7's
"`unrounded_range` alone speaks of the working" means the working's size; `working_fault`
says the working itself failed. Where section 5 or 6 says every name in that table is caused
by a case, `working_fault` is the exception: no input causes it, and the cases owe instead
that no operation returns it (the task list's group K-Fault). Plan section 3.12 lists every
place that returns it.

**Amended 2026-12-20 for the owner's ruling on the two line operations** ("yes, rule the eight,
commit and push, but tech debt it"; guide N3, ruled 2026-12-19). Numbers is extended, before the
breaker is begun (guide section 10, step 11), with two operations: the badness of a line and a
length shared out by weights. Section 3.9 holds them as Lin 1 to Lin 8. Beside it, the same
ruling changes these places: three refusal names join the first table of 3.1, so Gen 4's "every
name" now counts fourteen; Gen 5 has two named exceptions; Gen 7's tables have the bounds of
the new operations; Rnd 5 and decision 5 list one new cause, `line_badness`, and record
`line_place`, already in Numbers, as ruled with a wider meaning; sections 2, 4, 5, 6 and 8
carry the new operations where they list what the part holds or rounds; and the paragraph of section 7 on sharing a length is marked REPLACED. Nothing else in
this brief changes, and no number in sections 1 to 3.8 is worked again. The debt for the ruling
is in `docs/TECH_DEBT.md`, "The two line operations in Numbers are ruled before either is
built". The plan and task list are
`docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`; the roles and W1 to
W4 are those of `docs/AGENT_ROSTER.md`. L1 to L35 are the look-backs in `NUMBERS_LOOKBACKS.md`,
answered by cards A, B, B2, C and D in `docs/lessons/`. "The second opinion" is Part A of
`docs/reviews/NUMBERS_BRIEF_SECOND_OPINION_REPLY.md`; "the second reply" is
`docs/reviews/NUMBERS_BRIEF_SECOND_OPINION_REPLY_2.md`, on decisions 18 to 20.

**Words.** A **child step** is one step of the **child grid**, a child page's finer grid (N7).
An **unrounded count** is a point's exact place on one grid, before any rounding (Chi 9). These
and the words that follow are now in guide section 2 (H10), and each is also defined here where
it is first used: step (Dec 7), digits and places (Dec 1), amount (Dec 2), lost (decision 4),
cause (decision 5), direction and local distance (decision 6), measure (Len 1), turning over
(Rat 4), flip and the first and second axis (decision 7), level (Chi 12), mark (Dbl 3). A
quarter turn is the guide's right angle. Added 2026-12-20, from guide section 2 and used in 3.9:
a **shortfall**, a **give**, a **strain** (the shortfall over the give, an exact ratio), a
**badness** and a **weight**. In 3.9 a **place** is a position along a line: the running
position after each share. It is not a decimal's count of places (Dec 1), and not the place
of a local distance (decision 6).

## 1. The decisions, as ruled

Every decision here was **ruled 2026-12-10**. Each item states the ruling, then the reason and
the cost, and last, in a clause, what was weighed and not taken. Decision 15 is a pointer. The
guide carries the rulings in G1, N1 to N8, section 2 and the table of section 6. Decisions 18 to
21 hold the detail that the rulings on 9 and 14 left open.

1. **A rule for decimals. Ruled 2026-12-10,** and now N8 in the guide: a decimal is a whole
   number of at most 18 digits with a count of decimal places from 0 to 18, so 1.20 and 1.2 are
   different values. Adding and subtracting are exact and carry the larger count of places.
   Multiplying is exact and carries the sum of the two counts, or it takes a count of places
   from the caller and is a named rounding of the exact product. Dividing, or going to fewer
   places, takes the count from the caller and is a named rounding. A result that will not fit
   is a refusal. Reason: the guide's definition keeps 1.20 apart from 1.2 where the old type did
   not (L31), and 18 digits keeps every working value inside 128 bits (N2). Cost: 6.02 x 10^23
   does not fit, nor does an exact product of more than 18 places, even zero; a power of ten
   beside the decimal would be the Document brief's, as C2 gives none. No other choice was
   offered.
2. **How far a length reaches. Ruled 2026-12-10** (N1): from -(2^53-1) to 2^53-1 units, about
   62,550 km, held in 64 bits; the same count for child steps, about 62.5 km. Reason: a limit
   can be widened later without stranding a document but never narrowed; and every length, and
   the unit on either side of it, is a double of its own as a count of units, so a double one
   unit past the top is seen as such and refused, where 2^53 + 1 has no double and reads as
   2^53. That promises nothing once doubles are multiplied or divided: the old collision at the
   top came from dividing a length into points (L9). Cost of any later widening: an older
   program needs a rule for the newly allowed lengths (Record's; E1). Not taken: plus or minus
   2^53, the old limit (L1); and the wide range, plus or minus 2^63 - 1.
3. **The exact limits of a ratio. Ruled 2026-12-10** (N4, narrowed; open ruling 1): a top from
   -(2^63-1) to 2^63-1 and a bottom from 1 to 2^63-1. The maker takes any two signed 64-bit
   whole numbers, each from -2^63 to 2^63-1, cancels first and then checks those limits (Rat
   2). Reason: with both ends alike, changing a ratio's sign always fits, and turning it over is
   refused for zero alone; every later part leans on that to divide and to flip. Cost: -2^63/1
   is refused, though -2^63 is a signed 64-bit whole number; and no bottom above 2^63-1 is held.
   Not taken: wider limits, with a change of sign and a turning over refused at the ends.
4. **The form of "what was lost". Ruled 2026-12-10** (N3): the result minus the exact value, as
   an exact fraction of one step of the grid or the place landed on: a signed whole number over
   a positive one, in lowest terms, with nothing lost written 0/1. For an angle it is counted
   from the rounded count before that comes into range (decision 16). The one exception is a
   loss from a double that is too fine to state (decisions 14 and 20). Reason: the old loss was
   a double (L8), which cannot enter a record without a second rounding (G1) and cannot be
   worked out without double arithmetic (F1, H3). Not taken: a double, as before.
5. **The form of the cause. Ruled 2026-12-10** (N3): the cause, the caller's reason for
   rounding, is one of a closed list in Numbers, each with a short fixed name. The list starts
   with the names a step-1 case can tell apart: `typed`, `scale`, `parent_grid` and
   `working_limit` (Rnd 5). A later part adds its own in its brief, with a rule for where it
   overlaps an older one, by changing Numbers, which the map points out (M4). Reason: a name is
   published and never taken back or given a new meaning, so one added before its caller exists
   cannot be mended; standard section 9 deletes a variant nothing uses; and a longer list
   overlaps, as an imported point brought to its parent's grid could be `import`, `scale` or
   `parent_grid` and nothing at step 1 says which. Cost: Numbers changes each time a part adds
   a cause, and the owner does not see every reason for rounding in one list at the start. Not
   taken: every cause the guide orders, named now (draft 2's list). The old free text is gone
   (L8). **Amended 2026-12-20:** the list gains `line_badness`, ruled by guide N3 and worked in
   3.9 (Rnd 5); `line_place`, already in Numbers, is ruled with its widened meaning. Each
   belongs to an operation that fixes it, so neither is chosen by a caller.
6. **Directions, and where halves go. Ruled 2026-12-10** (N3): nearest, down (toward minus
   infinity) and up (toward plus infinity), and no others; nearest sends an exact half away from
   zero; and a **local distance**, a place measured from its own origin, is rounded first, with
   its whole-number origin added after (Len 8). Reason: I5 needs nearest, and T7's "outward" is
   down on low edges and up on high ones; halves away from zero is what the old system and the
   prototype used (L7, L18); and it keeps a mirror exact: a length times a negative ratio is
   exactly the negative of the length times the positive one, so a flipped object is the exact
   mirror of the unflipped one, about its own origin, and a quarter turn may be taken before or
   after the rounding (7b). -0.5 rounded, plus 1, is 0; -0.5 plus 1, rounded, is 1. Costs: where
   a row of scaled copies crosses an origin the spacing is one unit uneven, about 7 nanometres:
   -1.5, -0.5, 0.5 and 1.5 round to -2, -1, 1 and 2, a gap of 2 across zero; and every half is
   pushed outward, a small steady bias. Not taken: halves toward plus infinity, which keep the
   spacing even and lose the mirror; and halves to the even neighbour. No rule keeps both the
   mirror and the even spacing: that would take a whole number equal to a half.
7. **Quarter turns, flips, and which way an angle turns. Ruled 2026-12-10** (N6), in three
   parts. (a) Numbers says whether an angle is exactly 0, 1, 2 or 3 quarter turns and turns two
   lengths by them exactly, and every other angle is shape work's. (b) A flip, a mirror in one
   axis, is a scale ratio with a negative top (N4), with no flip mark. (c) A positive angle
   turns the first axis toward the second, so (1, 0) goes to (0, 1); which way the second points
   on a page is the Document brief's. Reason: the newer of the old engines had exact quarter
   turns (L29), and a disagreement about direction was an old fault (L30). For (b): a pure flip,
   times -1/1, is exact; a flipped scale that is not whole rounds as any ratio does, and by
   decision 6 lands as the exact mirror (Ang 7). Costs of (b): zero has no sign, so a flip made
   at zero size is not remembered when the object is given a size again; and a negative ratio
   has two spellings, as a flip with a half turn is the other flip. Both are the Document
   brief's to settle, and I9's for an import. Not taken: for (b), two mirror marks on a picture,
   as the old system had (L29, corrected); for (c), the other way. The guide's table in section
   6 now gives the flip a row of its own.
8. **One child grid. Ruled 2026-12-10** (N7): one, as a constant: a page is on the unit grid or
   on the child grid of 1,000 child steps to the unit (decision 17), and a difference in size is
   the scale ratio's job (T1). A child of a child is on that same grid: depth gives no finer
   one. Every stored coordinate is a whole number of child steps, so detail finer than a child
   step is stored at no depth (D3, I12); an unrounded count carries parts of a step only while a
   point is being worked out (Chi 9). Reason: with one child grid the types can keep the two
   grids apart (decision 10). Not taken: a grid stored with each child, as the prototype's
   engine had (L15), which no type can tell from another.
9. **Rounding through several levels. Ruled 2026-12-10** (N7): the scales are combined first and
   the point is rounded once, at the top, wherever the working fits; it is rounded level by
   level only where it does not. Why: the second opinion showed that a rounding in the middle is
   not held to one unit, because whatever lies above multiplies it. One child step, times 1/2,
   rounded, is 1; times 4,000/1 to units that is 4, where the exact answer is 2 (Chi 13). And
   section 23 wants a drawing to measure true at depth. A stored number never grows with depth;
   the working value does, up to the limit of decision 18, and past it the point is rounded on
   the way up and the caller is told (Chi 12). Decisions 18, 19 and 21 hold the detail. Not
   taken: a rounding at every level crossed, always (draft 2).
10. **The types keep the grids apart. Ruled 2026-12-10** (N7): a count of child steps is its own
    type, nothing adds it to or compares it with a length, and it reaches a length only by a
    named move between grids. An unrounded count is kept to its grid in the same way (Chi 9).
    Reason: the prototype's types did not (L24), and its one measured trap was a child's number
    rounded to the parent's grid too soon (L20, L35). Not taken: one type for both.
11. **How far step 1 proves nesting. Ruled 2026-12-10** (N7): step 1 proves, with Numbers alone:
    one level; two levels, and fixed cases of three and four, followed by hand by the rule of
    Chi 12, its fallback included; a bound for every operation whatever its input (Gen 7); and
    one exact chain of 300 levels (section 6). That proves the operations. D3's "any depth", and
    placement work's own walk through more than two levels, are first proved at step 9. Reason:
    the prototype ran one level only, was never reviewed, and measured no limit (L21, L34, L35).
    No other choice was offered. **Amended by ruling, 2026-12-10** (the briefs' ruling sheet,
    question 1): the walk is shape work's, built and first proved at step 7; placement work
    calls the same walk at step 9. Nothing in what step 1 builds or proves changes.
12. **The range of a stored angle. Ruled 2026-12-10** (N5): from -180 degrees inclusive to +180
    exclusive, which is -180,000,000,000 to 179,999,999,999 nanodegrees; a sum comes back into
    range by whole turns. Reason: each direction then has one spelling, so equal turns compare
    and seal as equal (G1), and it is the old range (L28). Not taken: 0 inclusive to 360
    exclusive.
13. **Skew. Ruled 2026-12-10** (N5): its own type, strictly between -90 and +90 degrees:
    -89,999,999,999 to 89,999,999,999 nanodegrees. Reason: at a quarter turn a slant has no
    finite size (L30), and one type for the angle and the skew that sit side by side in T1
    invites a swap (standard section 5). A tighter range, and which axis slants, are the
    Document brief's. Not taken: one type with the angle.
14. **The rounding from a double. Ruled 2026-12-10** (G1, N3): a double reaches Numbers as its
    raw 64 bits, a whole number, so no double type enters the part at all; and the mark "too
    fine to state" also says which side of the exact value the result lies on, since 2^-127 of a
    unit rounded up is 1, a loss of almost a whole step, and rounded down is 0, a loss of almost
    nothing. So Numbers holds the one place where a double becomes a whole number of steps (G1;
    T4, I5, T5 and T7 all need one; callers that rounded for themselves were a found trap, L9),
    and its row in section 9 stays "Whole". The bits are passed as Dbl 1 says, and the form of
    the mark is decision 20. Not taken: a double type taken in by Numbers, and one mark for both
    sides (draft 2). Four things follow that are not this brief's to settle and are still
    **proposed**, in `NUMBERS_GUIDE_CHANGES.md`. G1 would also say that no other part turns a
    double into a whole number. Section 9 of the guide, itself proposed, would let any part use
    the operations of Numbers' plain types, as the window and the importers must to call this
    one directly and not through the door. I5, proposed, would round to the nearest step of the
    grid landed on and not always to a unit, or a drawing's fine detail is lost on the way in
    (I12). And the standard, not ruled, would forbid casting a double to a whole number in every
    crate, where its lint covers the core today.
15. **A pointer, not a decision.** The rulings are in the guide. What the guide and the standard
    still need because of this part is in `docs/briefs/NUMBERS_GUIDE_CHANGES.md`, and waits on
    the owner there.
16. **A rounded angle or skew out of range. Ruled 2026-12-10** (N5; Dec 7, Dbl 1): an angle is
    rounded, its loss counted, and then brought into range by whole turns as a sum is (decision
    12); it is never refused for any input: a typed 180 degrees is stored as -180,000,000,000. Its
    loss is the
    rounded count before it comes into range, minus the exact value; counted from the stored
    count it would be a whole turn out. A skew has no whole turns, and its range is checked
    after it is rounded: 89.9999999995 degrees of skew is refused nearest or up, and is
    89,999,999,999 down. Reason: the author who types or drags to a half turn gets one, and no
    caller brings an angle into range for itself before it rounds. Not taken: refusing both, as
    the plain maker does (Ang 2) and the old one did (L28).
17. **Child steps to the unit. Ruled 2026-12-10** (N7): **1,000, not 1,024.** Detail finer than a
    unit comes from drawings in decimal measures (I12). At 1,000 a nanometre is 144 child steps,
    a tenth of a micrometre 14,400 and a thousandth of an inch 3,657,600; at 1,024 none is a
    whole number (147.456, 14,745.6 and 3,745,382.4). The old main grid left 65,536 for 50,800
    for the same reason (L1; L12, fault 4). **Flagged as debt by the owner:** at 1,000 a unit
    halves exactly three times, to 500, 250 and 125 child steps, where 1,024 gave ten. This is
    to be looked at again when nested images and hand-offs at higher resolutions, such as deep
    zooms, are built, at steps 9 and 12. A later move to a finer grid that is a whole multiple
    of 1,000 would lose nothing, provided each count still fits: with the same limit on a count
    it shortens the reach, to about 31 km at 2,000 to the unit. A move to 1,024 would round most
    stored child coordinates but not all: a count passes over exactly when 125 divides it, as
    125 child steps of 1,000 are 128 of 1,024.
18. **How Numbers makes decision 9 possible. Ruled 2026-12-10** (N7): by an unrounded count, a
    point's exact place on one grid held as a fraction, which the caller carries up one level at
    a time and rounds once, at the top (Chi 9 to Chi 12). Its top and its bottom may each reach
    2^127 - 1, the whole of N2's working value. "The working fits" means exactly this: the
    fraction, in lowest terms, is within those limits. When it is not, the operation is refused
    as `unrounded_range`. Fit is tested for each coordinate after the exact adding of an origin,
    and again after the exact scale and change of grid, in that order; a later cancelling does
    not undo an earlier failure (Chi 12, step 2). Reason: carrying an exact fraction is what the
    prototype's engine did, and rounding once is what it measured (L18, L20); a middle level's
    origin enters exactly, as one more addition; each operation takes one level, so Numbers
    still knows nothing of depth; and one level alone is Chi 6, as before. Cost: a new type,
    with no caller before step 9; and whether the working fits can differ from point to point in
    one child page. Not taken: fit as the result of a whole level, under which "a failed add" in
    Chi 13 would hand on no loss; and combining the levels' scales and offsets first, apart from
    the point, which needs a form and a fit rule of its own.
19. **What the fallback does. Ruled 2026-12-10** (N7), in three parts. (a) Only the level where
    the working stops fitting rounds: the point is rounded onto the grid it has reached and
    carried on exactly from that whole number (Chi 12). (b) That rounding has a cause of its
    own, `working_limit`, so any list of losses shows that a fallback was taken; the refusal
    `unrounded_range` tells the caller first. (c) Down and up fall back as nearest does, and
    each middle rounding takes the direction that keeps the result on the side asked for: the
    asked direction where the scales still to come multiply to more than zero, the opposite
    where less. (Without that, 0.5 down is 0, and 0 times -1/1 is 0, above the exact -0.5.) The
    result is then never on the wrong side of the exact value. It is not always the closest
    whole number on that side: Chi 13 works a walk asked for down that gives 98 where the
    closest is 99. So under down or up a `working_limit` loss also tells the caller that the
    result is a bound. Reason: (a) rounds no more often than it must, which is fewer roundings
    but not the least error on every input, and one rule serves every level; (b) nothing is
    silent (N3, R10); (c) the guide's one stated use of down and up is T7's outer box, which
    needs a bound on the asked side and not the closest one; the ruling on decision 9 did not
    leave down and up out; and depth alone then never refuses a walk (D3). Cost: a walk with a
    fallback hands back more than one loss, and placement work must hand on all of them (step
    9); under (c) the walk must know the signs of the scales above it, and a caller that needs
    the true floor or ceiling cannot use a walk that fell back. Not taken: for (a), walking the
    whole chain again and rounding at every level (draft 2); for (b), reusing `parent_grid`; for
    (c), carrying a lower and an upper end, and refusing the walk (draft 3's first text).
20. **The form of the mark "too fine to state". Ruled 2026-12-10** (N3): one of four fixed
    names, which say the side and the size (Dbl 3): `just_below` and `just_above` for a loss
    smaller than 1/2,048 of a step; `almost_step_below` and `almost_step_above` for a loss
    within 1/2,048 of a whole step. Reason: the side alone does not say what the example in
    decision 14 wants said. 2^-127 up is 1 and -2^-127 up is 0: both results lie above the exact
    value, one almost a step away and one almost none. And the caller loses nothing by a mark,
    as it holds the bits and the ratio it gave, which state the loss exactly. Cost: four
    published names. Not taken: the side alone, in two names; and the second opinion's exact
    description of the loss in whole numbers, with no mark.
21. **A rounded local distance need not itself be a count. Ruled 2026-12-10** (N7), without a
    second opinion of its own, as the owner was told. The rounded local distance is a working
    whole number, and only its sum with the origin must be a count: at the top, the count handed
    back; in a fallback, the count the walk goes on from (Chi 11, Chi 12). Reason: the place is
    what is stored and what must fit (N7); an unrounded count may already lie beyond the range
    in the middle of a walk; and Gen 7 refuses nothing because a working value is large. The
    largest length, times 2/1, with a top origin of minus the largest length, is exactly the
    largest length, and is taken (Chi 13). Cost: the rounding of Chi 11 takes the origin as
    well, so that nothing out of range is handed out between the two steps; and Len 5 and Chi 6,
    which hand back the rounded distance itself, still refuse that case. A sum out of range in a
    fallback ends the walk, even where the scale above it would have brought the point back.
    Not taken: every rounded local distance being a count itself.

## 2. What the part holds

**Holds** (N1 to N8; G1; section 9): lengths; counts of child steps; unrounded counts; ratios;
decimals; angles and skews; named rounding, the rounding from a double's bits among them; the
badness of a line and a length shared by weights (3.9, added 2026-12-20); and the part's one
list of refusals (H7). **Uses** no other part and no outside code (H8, H14), in
its tests too. That is how this brief reads H14, which does not say; the wording that would say
so is proposed in `NUMBERS_GUIDE_CHANGES.md`, as is a fuller Numbers row for the table of
section 9.

**Not in this part, and why:**

- Matrices, sine, cosine, curves, outer boxes, baking, and any angle that is not a quarter turn:
  shape work, in strict doubles (section 9, F2).
- The six parameters as one thing, points, boxes and pages: Document (T1). Numbers supplies each
  kind of number in them and nothing that joins them.
- Values, formulas, a value's unit, uncertainty and significant figures: Document (C1 to C4).
- Double arithmetic, and any double type (F1, H3; decision 14). A double's 64 bits come in as a
  whole number and are worked as one.
- Records, and how the save writes a number: Record (G4, E1). The walk through nested levels:
  shape work, step 7; Chi 12 fixes the rule it follows. Any cache or kept state (standard
  section 4).

## 3. The behaviour

Statements are numbered so a case can cite them. Names of types and operations are the
planner's; a new term goes into guide section 2 first (H10).

### 3.1 Every type

- **Gen 1.** Equal values are stored the same way: a ratio and an unrounded count in lowest
  terms, an angle in range, no minus zero anywhere (G1). Decimals keep their places on purpose
  (Dec 2).
- **Gen 2.** A value is made only by a checked maker (standard section 4; L5).
- **Gen 3.** No operation wraps round, stops at a limit, panics, or hands back a nearby value
  unsaid. A result that will not fit is a refusal (N7, H7).
- **Gen 4.** A refusal is a returned value with a short fixed name (R10, standard section 6).
  The name is published, so a change needs a ruling (standard section 9). The first table gives
  every name at step 1 (three more from 2026-12-20: `strain_range`, `no_weight` and
  `weight_range`, Lin 5 and Lin 8); no two types share a range name. Where two causes hold,
  the one higher in the table is named: an infinity times 0/1 is `not_finite`, and 1 divided by
  0 to 19 places is `divide_by_zero`.
- **Gen 5.** Anything that can lose value is a named rounding: the caller gives the direction
  and the cause every time. There is no default, no dividing sign, no short form (N3; L9). The
  two operations of 3.9 are the only exceptions, ruled 2026-12-20: each takes neither, because
  the ruling fixes both (nearest, and the cause `line_badness` or `line_place`).
- **Gen 6.** A plain whole number becomes one of these types, or comes back out, only by a
  named, checked step (H5). No double type appears in the part: none comes in, none is handed
  out and none is used inside (decision 14; L10).
- **Gen 7.** Each whole-number operation the machine performs fits a signed 128-bit whole number
  (N2). A refusal says what its name says and no more. For operands that are themselves valid, a
  range refusal (`ratio_range`, `decimal_range`, `length_range`, `child_step_range`,
  `angle_range`, `skew_range`) means the result asked for is outside what its type allows.
  `zero_bottom`, `divide_by_zero` and `not_finite` name an operand, and so do `strain_range`,
  `no_weight` and `weight_range` (3.9). `weight_range` names the weights as given, taken
  together: one below nought, or a sum past 2^63 - 1. `unrounded_range` alone
  speaks of the working, and the ruled fallback follows it (Chi 12). No other operation is
  refused because a working value is large. The builder shows, for each operation, a bound or a
  method whose every step is bounded; the second table gives those this brief has worked.

| Name | Cause of refusal | Met in |
|---|---|---|
| `not_finite` | 64 bits that stand for not-a-number or an infinity | Dbl 1; Dbl 2 |
| `zero_bottom` | A ratio made with a bottom of zero | Rat 2 |
| `divide_by_zero` | Dividing by a zero ratio or a zero decimal | Rat 4; Len 5; Chi 6; Dec 6 |
| `ratio_range` | A ratio outside the limits of decision 3 | Rat 2; Rat 3; Rat 5 |
| `decimal_range` | A decimal above 18 digits, or places outside 0 to 18 | Dec 1; Dec 3 to 6 |
| `length_range` | A length out of range | Len 2, 3, 5; Chi 6; Chi 11; Dec 7; Dbl 1 |
| `child_step_range` | A child-step count out of range | Chi 2, 3, 6; Chi 11; Dec 7; Dbl 1 |
| `unrounded_range` | An unrounded count with a top or bottom past 2^127 - 1 | Chi 10 only |
| `angle_range` | An angle out of range | Ang 2 only (decision 16) |
| `skew_range` | A skew out of range | Skw 1; Dec 7; Dbl 1 |
| `strain_range` | A strain whose top, in size, or bottom is past 2^37 | Lin 5 only |
| `no_weight` | No weights to share by, or every weight nought | Lin 8 only |
| `weight_range` | A weight below nought, or weights that add to more than 2^63 - 1 | Lin 8 only |
| `working_fault` | A step of Numbers' own working that no input can reach was reached | No statement; no input causes it (ruling C16) |

| Operation | The largest working value, or the method |
|---|---|
| Len 3; Chi 2 | A sum of two counts: 54 bits |
| Len 5 | The count times the top: 116 bits |
| Rat 2 | -2^63 with its sign changed is 2^63, so the working is wider than 64 bits |
| Rat 3 | Cancelled across first; each product is then at most (2^63-1)^2: 126 bits |
| Rat 5 | At most 2 x (2^63-1)^2, which is below 2^127; the bottom is at most 126 bits |
| Rat 6 | Two cross products of 126 bits |
| Dec 3; Dec 4's exact multiply; comparing | Below 2 x 10^36: 121 bits |
| Dec 4's multiply to places; Dec 5 | The exact product is below 10^36. A power of ten put on the top is applied by checked steps up to 2^127 - 1; a step that would pass it means more than 18 digits or more than 18 places, so `decimal_range` is certain and nothing larger is formed. On the bottom, at most 10^36 (corrected 2026-12-10, review finding 4a) |
| Dec 6 | Powers of ten on the bottom: below 10^36. On the top: see Dec 6 |
| Dec 7 | The top at most (10^18-1) x (2^63-1), the bottom at most 10^18 x (2^63-1): each 123 bits (corrected 2026-12-10, review finding 4b) |
| Chi 3 | The count times 1,000: 63 bits |
| Chi 6 | The count times the top times 1,000: 126 bits. The bottom times 1,000: 73 bits |
| Chi 10, scale | Every factor cancelled across first, the 1,000 too; see below the table |
| Chi 10, add | By whole part and remainder; see below the table |
| Chi 11 | Top over bottom, each at most 2^127-1; the remainder is never doubled (Rnd 4) |
| Ang 3 | A signed 64-bit count plus a half turn is 65 bits, so wider than 64 |
| Dbl 1 | As Dbl 2 sets out |
| Lin 2 to Lin 4, badness | The ceiling test: the top cubed, at most 2^111, against 100 times the bottom cubed, below 2^118. The value in hundredths: 10,000 times the top cubed over the bottom cubed, a top part below 2^125. At the ceiling: 1,000,000 times the bottom cubed, at most that top part, formed only after the test has passed |
| Lin 7, a place | The total times the running sum of weights: below 2^116 |
| Every other | No product; at most a sum of two values that are inside their own limits |

The two methods for Chi 10. Each gives the test on the reduced result exactly, with the limit
at 2^127 - 1 on both sides of zero, so -2^127 is out.

- *Scale.* A zero ratio, or a zero count, gives 0/1. Otherwise the sign is kept apart, and
  every factor of the top (the count's top, the ratio's top, and the 1,000 where it multiplies)
  is cancelled against every factor of the bottom (the count's bottom, the ratio's bottom, and
  the 1,000 where it divides) before anything is multiplied. A product of x and y is formed only
  after checking that x is at most 2^127 - 1 divided by y. With everything cancelled, a failed
  check means the reduced result truly is past the limit. Witness: "the 1,000 cancels" in Chi
  13.
- *Add.* The top is divided by the bottom, giving a whole part and a remainder. The origin is
  added to the whole part. Where the new whole part and the remainder differ in sign, one whole
  step is moved from one to the other so that they agree. The new top is the whole part times
  the bottom, plus the remainder, formed with checks. Both have the sign of the result, so a
  failed check is a true failure; and the bottom is unchanged and shares no factor with the new
  top. The origin times the bottom is never formed. Witness: adding -2 in "at the limit" in Chi
  13.

In Chi 11 the origin is added to the rounded whole number with a check; a sum that would pass
128 bits is out of range in any case.

### 3.2 Length (N1, N2)

- **Len 1.** A length is a whole number of units from -9,007,199,254,740,991 to
  9,007,199,254,740,991 (decision 2). The part names its measures, each the ratio of steps to
  one of something typed, with a bottom of 1: 50,800 units to the point, 3,657,600 to the inch
  and 144,000 to the millimetre; 1,000 times each for child steps, which is 50,800,000,
  3,657,600,000 and 144,000,000; and 1,000,000,000 nanodegrees to the degree.
- **Len 2.** Made from a signed 64-bit whole number, or refused; its count reads back exactly
  (H5).
- **Len 3.** Add and subtract are exact. Out of range is a refusal: largest plus 1, smallest
  minus 1, largest plus largest, largest minus smallest. Largest plus smallest is zero (L2).
- **Len 4.** Changing the sign is exact and never refused. Compare and equal go by count.
- **Len 5.** Times a ratio is a named rounding: the length times the top, formed in 128 bits,
  divided by the bottom (N2, N3, N4). With a bottom of 1, or times 0/1, nothing is lost.
  Dividing by a ratio is multiplying by it turned over (Rat 4), so dividing by 0/1 is
  `divide_by_zero`. The range is checked on the rounded result.
- **Len 6.** 1,000 mm at 1:50 is 144,000,000 units times 1/50: exactly 2,880,000 units, which is
  20 mm, nothing lost (I4). 100 units times 1/3 is 33, lost -1/3; 33 times 3/1 is 99, not 100.
  The part does not hide this; it is why undo never multiplies back (T6).
- **Len 7.** At the top: 9,007,199,254,740,991 times
  9,223,372,036,854,775,807/9,223,372,036,854,775,806 gives, down or nearest, the same length,
  lost -9,007,199,254,740,991/9,223,372,036,854,775,806. Up is a refusal.
- **Len 8.** The origin comes after the rounding (decision 6). A caller that scales a local
  distance rounds it by Len 5 and then adds the whole-number origin by Len 3; Numbers has no
  operation that adds first. 1 unit times -1/2, nearest, is -1; with an origin of 1 the place is
  0. Adding first would round 0.5 to 1.

### 3.3 Ratio (N4)

- **Rat 1.** Top and bottom are within the limits of decision 3. The sign is on the top, the
  bottom is above zero, the ratio is in lowest terms, and zero is 0/1.
- **Rat 2.** It is made from two signed 64-bit whole numbers, each anywhere from -2^63 to
  2^63-1. A bottom of zero is a refusal. A negative bottom gives its sign to the top. Common
  factors are cancelled, then the limits are checked: 4/-6 is -2/3; 0/7 is 0/1; -2^63/2 is
  -4,611,686,018,427,387,904/1; -2^63/1 is a refusal. 1/-2^63 is a refusal and -2^63/-2^63 is
  1/1, so the working is wider than 64 bits.
- **Rat 3.** Multiply: factors are cancelled across, the product is formed in 128 bits, and only
  a result that will not fit in lowest terms is refused. (2^63-1)/1 times 1/(2^63-1) is 1/1.
  (2^63-1)/1 times 2/1, and 1/(2^63-1) times 1/2, are refusals.
- **Rat 4.** Turning over swaps top and bottom and keeps the sign on the top; zero is its one
  refusal. Changing the sign is never refused, and done twice gives back the same ratio.
- **Rat 5.** Add and subtract are exact, worked in 128 bits, then cancelled; only a result that
  will not fit is refused (C3). 1/6 plus 1/3 is 1/2; 1/2^62 twice is 1/2^61. 1/(2^63-1) plus
  1/(2^63-2) is a refusal.
- **Rat 6.** Compare is exact, by cross products in 128 bits. (2^63-1)/(2^63-2) is less than
  (2^63-2)/(2^63-3); the cross products differ by exactly 1, and as doubles the two are equal.
- **Rat 7.** A decimal becomes a ratio exactly and is never refused for any input (I6): digits and
  bottom are
  at most 10^18, inside decision 3. 0.02 is 1/50; 1.20 and 1.2 are both 6/5. No ratio operation
  rounds.

### 3.4 Named rounding (N3)

- **Rnd 1.** The directions are nearest, down and up, as in decision 6. A caller cannot throw
  away the whole of what a rounding hands back without the build failing (standard section 6:
  it must be used). It can still take the whole number and drop the loss; that a caller which
  must report a loss does so (T5, I2) is proved in that caller's part, not here.
- **Rnd 2.** It hands back three things: the whole number; what was lost, in the form of
  decision 4, its two numbers held in 128 bits, or from a double alone a mark (Dbl 3); and the
  cause it was given, unchanged (decision 5). The direction is not handed back: the caller named
  it, and keeps it if its record must say which rounding was used. (Clarified by the lead
  2026-12-20; Gen 5 and Lin 3 are the ruled statements.) The two line operations name their own
  cause; they are not given one (Gen 5).
- **Rnd 3.** Lost is 0/1 exactly when nothing was lost. Nearest keeps it from -1/2 to +1/2; down
  keeps it above -1 and at most 0; up keeps it at least 0 and below 1. (Clarified by the lead
  2026-12-20; Gen 5 and Lin 3 are the ruled statements.) A badness at its cap of 10,000.00
  carries its true loss, which may be far larger than a half (Lin 3).
- **Rnd 4.** Finding a half must not overflow (L12): the remainder is compared with what is left
  of the divisor and is never doubled. In the length and decimal operations the largest divisor
  is 10^18 times (2^63-1), a 123-bit number. A bottom may come up to 2^127 - 1 in two places,
  the loss from a double (Dbl 3) and an unrounded count (Chi 11), and a bottom above 2^126 is
  reached there (Chi 13), where a doubled remainder does pass 2^127 - 1. Cases, by Dec 7:
  0.500000000000000000 times (2^63-2)/(2^63-1) is just under a half: nearest 0, up 1. Times
  (2^63-1)/(2^63-2) it is just over: nearest 1, lost
  9,223,372,036,854,775,805/18,446,744,073,709,551,612.
- **Rnd 5.** The causes at step 1 (decision 5), with meanings that do not overlap: `typed`, a
  number the author typed (Dec 7); `scale`, a size or an offset times a scale ratio, where the
  result stays on its own page (T1); `parent_grid`, any rounding that brings a point onto its
  parent's grid, scaled on the way or not (N7); `working_limit`, the middle rounding of a
  fallback and nothing else (Chi 12; decision 19), which under down or up also says that the
  walk's result is a bound. Numbers does not check that a cause suits the operation.
  A later brief proposes a new name and its rule; no name is ever reused or given a new meaning.
  **Amended 2026-12-20:** one cause joins the list, and it overlaps none of the four.
  `line_badness` is the rounding of a line's badness to the nearest hundredth, and nothing
  else (Lin 2). `line_place` is already in Numbers and used by the stand-in, the seam and the
  window, so the code holds five causes where this paragraph names four; what is new is its
  ruling of 2026-12-19 and its widened meaning: the rounding of a position along a line, to the
  nearest, once from the running total, under which sharing a length by weights rounds
  (Lin 7). Both are named by the
  operation, not by a caller. The roundings the guide orders for later parts (C3, T4, T5, T7,
  S7, I5 to I7) have no name yet; each is named by its own part's brief.

| Exact value | Made by | Nearest | Down | Up |
|---|---|---|---|---|
| 1.5 | 3 units times 1/2 | 2, lost +1/2 | 1, lost -1/2 | 2, lost +1/2 |
| 0.5 | 1 unit times 1/2 | 1, lost +1/2 | 0, lost -1/2 | 1, lost +1/2 |
| -0.5 | -1 unit times 1/2 | -1, lost -1/2 | -1, lost -1/2 | 0, lost +1/2 |
| -1.5 | -3 units times 1/2 | -2, lost -1/2 | -2, lost -1/2 | -1, lost +1/2 |
| -1,587.5 | -50,800 units times 1/32 | -1,588, lost -1/2 | -1,588, lost -1/2 | -1,587, lost +1/2 |
| 1/3 | 1 unit times 1/3 | 0, lost -1/3 | 0, lost -1/3 | 1, lost +2/3 |
| -1/3 | -1 unit times 1/3 | 0, lost +1/3 | -1, lost -2/3 | 0, lost +1/3 |

### 3.5 Decimal (N8; C3)

- **Dec 1.** The digits are a whole number from -999,999,999,999,999,999 to
  999,999,999,999,999,999. The places are 0 to 18. Outside either is a refusal. Wherever a count
  of places is asked for, one outside 0 to 18 is `decimal_range`, below 0 as well as above 18
  if the planner's type can carry such a count.
- **Dec 2.** Two decimals are the same value only with the same digits and the same places: 1.20
  is not 1.2. Comparing by amount, what each is worth, is a separate, exact question, in which
  they are equal. 0, 0.0 and 0.00 are three values of one amount. There is no minus zero. The
  type's one order is by amount, then by places, fewer first: 1.2, then 1.20, then 1.3.
- **Dec 3.** Add and subtract are exact and carry the larger count: 1.20 plus 1.2 is 2.40; 1.20
  minus 1.2 is 0.00; 1.5 plus 2 is 3.5. 0.1 plus 999,999,999,999,999,999 is a refusal. Changing
  the sign is exact, keeps the places and is never refused.
- **Dec 4.** There are two kinds of multiplying (N8). *Exact multiply* carries the sum of the
  counts: 1.20 times 1.2 is 1.440. More than 18 places or 18 digits is a refusal, even for zero:
  0 with 18 places times 0.0. *Multiply to places* takes a count of places, a direction and a
  cause: the exact product, formed whole (below 10^36), is rounded once to that count, never the
  two inputs first, and only a rounded result above 18 digits is refused. It never calls the
  exact kind. Lost is counted in steps of the last place kept; at or above the sum of the counts
  nothing is lost. 123456789.123456789 times 2.000000001 has 27 digits, so the exact kind
  refuses it; to 9 places, nearest, it is 246913578.370370367, lost -123,456,789/1,000,000,000.
  0.0000000001 squared has 20 places, so the exact kind refuses it; to 18 places, nearest, it is
  zero, lost -1/100.
- **Dec 5.** To more places is exact (1.2 to 1.20), or a refusal when the digits would pass 18;
  to the same count is the same value. To fewer is a named rounding, never refused for any input:
  1.25 to one
  place, nearest, is 1.3, lost +1/2; 20.695475 to two places is 20.70 nearest or up, lost
  +181/400, and 20.69 down, lost -219/400. Lost is counted in steps of the last place kept.
- **Dec 6.** Divide takes the places, the direction and the cause from the caller, and lost is
  counted in steps of the last place asked for. 1 divided by 3 to four places: nearest 0.3333,
  lost -1/3; up 0.3334, lost +2/3. 1 divided by 8 to two places: nearest 0.13, down 0.12; minus
  1 divided by 8: nearest -0.13, up -0.12. A zero divisor, whether 0, 0.0 or 0.00, is
  `divide_by_zero`, named before anything else. A zero dividend gives zero, nothing lost. A
  rounded quotient above 18 digits is `decimal_range`: 999,999,999,999,999,999 divided by 0.1,
  to no places, is 9,999,999,999,999,999,990, which has 19. The working (Gen 7): where the
  powers of ten go on the top, the top is formed by checked steps; if it would pass 2^127 - 1
  then, the bottom being at most 10^18 - 1, the quotient is above 10^20, so `decimal_range` is
  already certain and nothing larger is formed.
- **Dec 7.** A decimal times a ratio becomes a whole number of steps (a length, a child-step
  count, an angle or a skew) by a named rounding. The ratio is the steps in one of what was
  typed. 12.5 mm is 1,800,000 units, nothing lost. 1.20 points and 1.2 points are both 60,960
  units: the decimals differ, the lengths are equal (L31). 0.00001 point is 0.508 unit: nearest
  1, lost +123/250. A rounded length, child-step count or skew out of range is refused under its
  own name; an angle comes back into range, and its loss is counted before it does (decision
  16): 180 degrees is -180,000,000,000, and 180.0000000005, nearest, rounds to 180,000,000,001
  and is stored as -179,999,999,999, lost +1/2. A skew is checked after it is rounded:
  89.9999999995 degrees is refused nearest or up and is 89,999,999,999 down, lost -1/2;
  -89.9999999995 is refused nearest or down and is -89,999,999,999 up, lost +1/2.

### 3.6 Angle and skew (N5, N6)

- **Ang 1.** An angle is a whole number of nanodegrees in the range of decision 12. One degree
  is 1,000,000,000; a whole turn is 360,000,000,000. Compare and equal go by count.
- **Ang 2.** The plain maker refuses a count outside the range: 180,000,000,000 and
  -180,000,000,001 are refused; -180,000,000,000 and 179,999,999,999 are taken.
- **Ang 3.** A second maker brings any signed 64-bit count into range by whole turns, exactly,
  never refusing: 180,000,000,000 gives -180,000,000,000; 360,000,000,000 gives 0;
  9,223,372,036,854,775,807 gives -43,145,224,193; -180,000,000,001 gives 179,999,999,999;
  -9,223,372,036,854,775,808 gives 43,145,224,192.
- **Ang 4.** Add, subtract and change of sign are exact, come back into range the same way, and
  are never refused. 179,999,999,999 plus 1 is -180,000,000,000. A half turn, sign changed, is
  itself.
- **Ang 5.** An angle says how many quarter turns it is: 0 is none, 90,000,000,000 is one,
  -180,000,000,000 is two, -90,000,000,000 is three. Every other angle, such as 90,000,000,001,
  answers "not a quarter turn" and is shape work's (N6).
- **Ang 6.** Two lengths, two child-step counts, or two unrounded counts of one grid, are turned
  by quarter turns exactly and never refused. The turn takes a count of 0, 1, 2 or 3 and nothing
  else, as Ang 5 answers; how the types say so is the planner's. One turn sends (x, y) to
  (-y, x); two, to (-x, -y); three, to (y, -x); none, or one done four times, gives back the
  start. So (9, 10) goes to (-10, 9) (N6).
- **Ang 7.** Numbers has no flip operation of its own. A flip of an axis is that axis's scale
  ratio with its sign changed (Rat 4), which is exact, and two flips undo each other. A length
  times -1/1 changes sign with nothing lost (Len 5), so a pure flip of the first axis sends
  (9, 10) to (-9, 10). A flipped scale that is not whole rounds as any ratio does: 1 unit times
  -1/2 is -1 nearest, lost -1/2, the exact mirror of 1 unit times 1/2. Zero has no sign: 0/1
  with its sign changed is 0/1, so a flip made at zero size is not held (N6; decision 7).
- **Skw 1.** A skew is a whole number of nanodegrees from -89,999,999,999 to 89,999,999,999
  (decision 13). 90,000,000,000 and -90,000,000,000 are refused. It can be made, compared and
  have its sign changed. Nothing mixes a skew with an angle.

### 3.7 The child grid (N7)

- **Chi 1.** A child step is 1/1,000 of a unit, so 50,800,000 to the point (decisions 8 and 17).
  A unit halves three times in whole child steps, to 500, 250 and 125; half of 125 is not a
  whole number of child steps (the debt flagged in decision 17).
- **Chi 2.** A count of child steps has the same limits as a length (decision 2), so it reaches
  about 62.5 km. It adds, subtracts, changes sign, compares and takes quarter turns as a length
  does, among its own kind only (decision 10).
- **Chi 3.** Down, from units to child steps, is times 1,000: exact, no rounding.
  9,007,199,254,740 units is 9,007,199,254,740,000 child steps; plus or minus 9,007,199,254,741
  units is refused (X9).
- **Chi 4.** Up, from child steps to units, is a named rounding and is never refused for any input.
  1,500 is
  1.5 units: nearest 2, down 1. Minus 500 is -0.5: nearest -1, up 0. 1 child step: nearest 0,
  lost -1/1,000; up 1, lost +999/1,000. 125 is an eighth: nearest 0, lost -1/8. 1,000 is 1 unit,
  nothing lost.
- **Chi 5.** Down then up gives back the same length, nothing lost, wherever down fits (X9, X10).
- **Chi 6.** A scale and a change of grid are one named rounding, never two. From either grid to
  either grid, the count is multiplied by the ratio, and multiplied or divided by 1,000 as the
  grids require, in one working value, then rounded once. Lost is in steps of the grid landed on
  (L23). The range check, a zero ratio and dividing are as in Len 5. This is the whole crossing
  of one level. One level needs an unrounded count only where the rounded distance is past the
  range and the place, with its origin, is not (decision 21).
- **Chi 7.** The trap, in numbers: 1,331 child steps times 5/4, to units, is exactly 1,331/800,
  nearest 2, lost +269/800. Rounded to units first it is 1, lost -331/1,000, and 1 times 5/4 is
  nearest 1, lost -1/4; that way takes two named roundings, each loss on show (L20).
- **Chi 8.** Through several levels a point is rounded once, at the top, wherever the working
  fits, and level by level only where it does not (decision 9). Numbers knows nothing of
  depth: it has no list of levels and no walk. It supplies the unrounded count (Chi 9), two
  exact operations on it (Chi 10) and its rounding (Chi 11); and this brief fixes the rule a
  walk follows (Chi 12), which shape work builds at step 7 and a step-1 case follows by hand
  for a few levels (decision 11).
- **Chi 9.** An unrounded count is a point's exact place on one grid: a fraction of that grid's
  steps, a signed whole number over a positive one, in lowest terms, each at most 2^127 - 1 in
  size, with zero as 0/1 (decision 18). There is one kind for each grid, kept apart as the
  counts are (decision 10). It is made from a length or from a child-step count, exactly, and
  that is never refused. Its sign can be changed, exactly, and that is never refused. It is a
  working value only: nothing stores one, the save has no form for one, and nothing compares two
  or reads one back (G1). A case sees its exact value as a rounded result minus the loss.
- **Chi 10.** Two exact operations, neither a rounding, so neither takes a direction or a cause.
  *Add a count:* an unrounded count plus a length, or plus a child-step count, of its own grid.
  *Scale:* an unrounded count times a ratio, landing on either grid, multiplied or divided by
  1,000 as the grids require. Each result is exact. Each is refused, as `unrounded_range`, when
  the result in lowest terms has a top or a bottom above 2^127 - 1 in size, and for no other
  reason: the test is on the reduced result, never on a value met on the way to it. A zero ratio
  gives zero. To divide, the caller turns the ratio over first (Rat 4). Neither checks the range
  of a count, so an unrounded count may lie beyond the largest length. From a whole count, one
  scale and then one add always fit: the top is at most 127 bits and the bottom at most 73. The
  bounded method for each is under the second table of 3.1.
- **Chi 11.** Rounding an unrounded count is a named rounding onto its own grid, with a
  direction and a cause, and hands back what Rnd 2 says. It also takes an origin, a count of the
  same grid, zero where there is none: the origin is added to the rounded whole number, and the
  range is checked on that sum alone, under the grid's own name (decision 21). It is never
  `unrounded_range`. Lost is the rounding's own, in steps of that grid, and is always the exact
  fraction, as its bottom is the count's own. A count made unrounded, scaled once and rounded
  with an origin of zero gives exactly what Chi 6 gives, result, loss or refusal, for every
  input.
- **Chi 12.** The rule a walk follows for one coordinate (decision 9; decisions 18, 19 and 21).
  A **level** is one child page set in its parent: it has a scale ratio, the child's grid, the
  parent's grid, and an origin, which is a count on the parent's grid. The walk carries a local
  distance: the point's exact place on the grid it has reached, measured from the origin of the
  level just crossed, which is not yet added.
  1. *Start.* The point's count is made unrounded and scaled by the deepest level's ratio onto
     the grid of that level's parent. This always fits.
  2. *Each level above.* First the origin of the level below is added, and the sum must fit.
     Then the sum is scaled by this level's ratio onto the grid of this level's parent, and that
     must fit (Chi 10). Each is tested where it stands: a cancelling in the scale does not undo
     a failure in the add. If both fit, nothing is rounded.
  3. *Fallback.* If either is refused (`unrounded_range`), then at this level and no other: the
     local distance as it stood before the add is rounded, with the cause `working_limit`, and
     the origin of the level below is added to the rounded whole number (Chi 11). The sum must
     be a count; if it is not, that range refusal ends the walk. The scale is then taken again,
     from that count. A scale from a count in range always fits, and that is all "always fits"
     covers. The walk goes on by step 2.
  4. *Top.* The local distance is rounded, with the cause `parent_grid`, and the top level's
     origin is added (Chi 11). The sum is the count handed back, and it alone must be in range.

  *Directions.* The top rounding takes the direction asked for. So does a fallback's rounding
  when nearest is asked. When down or up is asked, a fallback's rounding takes the asked
  direction if what is still to come multiplies the value by more than zero, and the opposite
  direction if by less (decision 19). What is still to come is this level's ratio and the ratio
  of every level above, with any change of sign a quarter turn gives that coordinate on the way
  (Ang 6); only its sign is needed. If any ratio still to come is zero, the choice cannot reach
  the result, and the asked direction is used. The result is then never above the exact value
  when down is asked, and never below it when up is asked. It need not be the closest whole
  number on that side.

  *What the caller is told.* Of each fallback, twice: by the refusal in step 2, which it cannot
  drop (standard section 6), and by the loss and the cause of the rounding that follows. A walk
  hands on every loss it met, in order, each with its level and its grid, not only the last.
  Under down or up a `working_limit` loss among them says that the result is a bound on the
  asked side. A caller that must have the closest whole number on that side stops at the
  refusal. How the author is told is placement work's (step 9).

  *How far out.* Every rounding is of a local distance, before its origin is added (decision 6).
  With no fallback the result is one rounding of the exact value. With fallbacks, asked for
  nearest, it is at most half a top step from the exact value and, for each fallback, half a
  step more times the size of what was still to come there, counted in top steps for each step
  of that fallback's grid. For one fallback on a child grid under scales to units that multiply
  to s, that is 1/2 + |s|/2,000 of a unit. Asked for down or up, each half is a whole.
- **Chi 13.** Worked; nearest unless a direction is named, and two levels unless more are
  given. "Level by level" is the way decision 9 ruled out.
  - *The second opinion's case.* 1 child step, times 1/2 onto a child grid, then times 4,000/1
    to units: the unrounded count is 1/2, then exactly 2; rounded 2, nothing lost. Level by
    level it is 1, lost +1/2, then 4: two units out, inside the 2.5 of Chi 12.
  - *A third.* 1,499 child steps, times 1/3 onto a child grid, then times 1/1 to units: exactly
    1,499/3,000, nearest 0, lost -1,499/3,000. Level by level: 500, lost +1/3, then 1, lost
    +1/2. With -1/3 in place of 1/3: 0, lost +1,499/3,000, the mirror; level by level, -1.
  - *Origins.* 7 child steps, times 1/3 onto a child grid, that level's origin 5; then times 5/4
    to units, the top origin -12. The local distance at the top is (5 + 7/3) times 5/4, over
    1,000: exactly 11/1,200, nearest 0, lost -11/1,200; with the origin, -12.
  - *A half across an origin.* -1 child step, times 1/2 onto a child grid, that level's origin
    1; then times 1/1 onto a child grid, the top origin 0: the local distance at the top is 1/2,
    nearest 1. (Level by level, -1/2 rounds to -1 and the place is 0.) And at a top level, where
    the origin comes after: -500 child steps, times 1/1 to units, the top origin 1: the local
    distance -1/2 rounds to -1, and the place is 0.
  - *Nothing to do.* 123,456 child steps, times 1/1 and times 1/1 on the child grid, origins 0:
    123,456, nothing lost.
  - *At the limit.* 997 child steps, times 9,223,372,036,854,775,781/9,223,372,036,854,775,783
    onto a child grid, origin 0; then times 9,999,999,999,999,997/9,999,999,999,999,999 to
    units. It fits: the unrounded count is
    91,957,019,207,442,086,949,464,237,767,365,639,029 over
    92,233,720,368,547,748,606,627,963,145,224,217,000, a bottom above 2^126. Nearest it is 1,
    lost 276,701,161,105,661,657,163,725,377,858,577,971 over that bottom; its remainder,
    doubled, passes 2^127 - 1 (Rnd 4). Adding the count -2 to it fits, with a top of
    -92,510,421,529,653,410,263,791,688,523,082,794,971, though 2 times the bottom passes
    2^127 - 1 on the way. Adding +2 is `unrounded_range`.
  - *The fallback.* The same with 1,997 child steps: the first scale fits, as
    18,419,073,957,598,987,234,657/9,223,372,036,854,775,783; the second would have a top past
    2^127 - 1 and is `unrounded_range`. So the first is rounded: 1,997, lost
    +3,994/9,223,372,036,854,775,783, cause `working_limit`; the origin 0 is added; 1,997 is
    scaled again, exactly, and rounded at the top: 2, lost
    +30,000,000,000,003,991/9,999,999,999,999,999,000, cause `parent_grid`.
  - *Two fallbacks (the second reply's case).* Write q for
    7,968,000,000,000,000,001/8,000,000,000,000,000,001, a little over 0.996. Four levels: 100
    child steps, times q onto a child grid three times, then times 1,000/1 to units; origins 0.
    The first scale fits, as 796,800,000,000,000,000,100/8,000,000,000,000,000,001, a little
    over 99.6. The second would have a top of 133 bits: `unrounded_range`. So the first is
    rounded: 100, lost +3,200,000,000,000,000,000/8,000,000,000,000,000,001, cause
    `working_limit`; and 100 is scaled again. The third level does the same, with the same loss
    and cause. The fourth fits, and the top rounds to 100 units, the same loss once more, cause
    `parent_grid`. Three losses are handed on, in that order. The exact value is 100 times q
    three times over, about 98.8047936, so the result is about 1.1952 units out. Chi 12 allows a
    half, plus half of q times q for the first fallback, plus half of q for the second: about
    1.494. One fallback alone would allow less than 1.
  - *Down, through a fallback.* 100 child steps, times q and times q on the child grid, asked
    for down. The second scale does not fit. What is still to come is above zero, so the middle
    rounding is down: 99, lost -4,800,000,000,000,000,001/8,000,000,000,000,000,001, cause
    `working_limit`. 99 times q, rounded down at the top: 98, lost
    -536,888,888,888,888,889/888,888,888,888,888,889, cause `parent_grid`. The exact value is
    about 99.2016: 98 is on the asked side, and the closest whole number on that side is 99.
  - *Down and up, with a scale below zero still to come.* The same with -q for the second ratio.
    The exact value is about -99.2016. Asked for down: what is still to come is below zero, so
    the middle rounding is up: 100, lost +3,200,000,000,000,000,000/8,000,000,000,000,000,001;
    the top, down: -100, lost -3,200,000,000,000,000,000/8,000,000,000,000,000,001. Down at
    both roundings would give -99, which is above the exact value. Asked for up: the middle
    rounding is down: 99, lost -4,800,000,000,000,000,001/8,000,000,000,000,000,001; the top,
    up: -98, lost +536,888,888,888,888,889/888,888,888,888,888,889. The closest whole number on
    that side is -99.
  - *A failed add (the second reply's case).* Three levels: those of "at the limit", but with
    an origin of 2 units for the level that lands on units, and above it a level with the ratio
    0/1 on the unit grid, origin 0. Adding the 2 does not fit: `unrounded_range`, though the
    whole level's result, that sum times zero, would be 0/1. So the local distance is rounded:
    1, lost +276,701,161,105,661,657,163,725,377,858,577,971 over the same bottom, cause
    `working_limit`; 1 plus 2 is 3; 3 times 0/1 is 0; the top rounds 0, nothing lost, cause
    `parent_grid`. Two losses are handed on, and the first is not zero.
  - *The 1,000 cancels.* 9,007,199,254,740,991 child steps, times
    1,000,000,000,001/1,000,000,000,003 to units, origin 0: the unrounded count is
    9,007,199,254,749,998,199,254,740,991/1,000,000,000,003,000. Then times
    4,000,000,001/1,000,000,000,007 onto a child grid. Multiplied out before the 1,000 of the
    grid is cancelled against the 1,000 in the bottom, the top would be 135 bits. Reduced, the
    result is 36,028,797,028,007,192,051,768,962,163,254,740,991 over
    1,000,000,000,010,000,000,000,021, and fits. Nearest it is 36,028,797,027,647 child steps,
    lost +95,918,508,264,441,482,839,596/1,000,000,000,010,000,000,000,021.
  - *A local distance past the range (the second reply's case).* One level on the unit grid:
    9,007,199,254,740,991 units, times 2/1, the top origin -9,007,199,254,740,991. The rounded
    local distance is 18,014,398,509,481,982, which is no length. The place is
    9,007,199,254,740,991, which is one, and it is handed back (decision 21). Len 5 alone, which
    hands back the rounded distance itself, refuses the same scale as `length_range`.

### 3.8 The rounding from a double (decision 14)

- **Dbl 1.** It takes four things: the double's 64 bits, as an unsigned 64-bit whole number laid
  out as the IEEE 754 standard lays out a 64-bit double (the top bit is the sign, the next 11
  the exponent, the low 52 the fraction); a ratio, the steps in one of what the double counts; a
  direction; and a cause. It gives a whole number of steps (a length, a child-step count, an
  angle or a skew) by a named rounding, with the range rule of Dec 7 (G1, T4, I5). The caller
  gets the bits by the language's own reading of a double's bits, which loses nothing and is not
  arithmetic. Whether the bits travel as a plain number or in a type of their own is the
  planner's.
- **Dbl 2.** The bits are read by whole-number work alone (F1, H3). An exponent of 2,047 is
  not-a-number or an infinity: `not_finite`, whatever the sign, the fraction or the ratio. An
  exponent of 0 is the fraction times 2^-1074, so all 64 bits clear, and the sign bit alone
  (minus zero), are zero. Any other exponent e is (2^52 + the fraction) times 2^(e - 1,075). The
  sign bit makes the value negative. So a finite double is a whole number below 2^53 in size
  times a power of two from 2^-1074 to 2^971, and its product with a ratio is always an exact
  fraction. Each operation stays inside 128 bits (Gen 7): the whole number times the top is at
  most 116 bits; a power of two above 1 is applied only where the result can still fit or, for
  an angle, with whole turns taken out as it goes; and the bottom times a power of two is formed
  only where it is at most 2^127 - 1. Where whole turns are taken out first, a half still goes
  by the sign of the exact value, not of what is left.
- **Dbl 3.** It hands back what Rnd 2 says. Lost is the exact fraction of decision 4 whenever
  its bottom, in lowest terms, is at most 2^127 - 1. Otherwise the fraction can need 1,137 bits.
  The exact value is then not zero and is less than 1/2,048 of a step from zero: its top is
  below 2^53 times 2^63 and its bottom at least 2^127, and that 2,048 has nothing to do with the
  child grid. The whole number is still the right one for its direction, and is 0, 1 or -1.
  Lost is then a **mark**, one of four fixed names (decision 20):

| Mark | The loss lies | It arises when |
|---|---|---|
| `just_below` | above -1/2,048 and below 0 | the value is above zero; nearest or down gives 0 |
| `just_above` | above 0 and below 1/2,048 | the value is below zero; nearest or up gives 0 |
| `almost_step_above` | above 2,047/2,048 and below 1 | the value is above zero; up gives 1 |
| `almost_step_below` | above -1 and below -2,047/2,048 | the value is below zero; down gives -1 |

- **Dbl 4.** Worked, the bits written in base 16. In units: 1.5 is 0x3FF8000000000000: nearest
  2, down 1. 0.5 is 0x3FE0000000000000 and 2.5 is 0x4004000000000000: nearest 1 and 3. Minus 0.5
  is 0xBFE0000000000000: up 0. Minus zero, 0x8000000000000000: 0, nothing lost. The double 0.1,
  0x3FB999999999999A, is not a tenth: in points it is nearest 5,080 units, lost
  -635/2,251,799,813,685,248, and nearest 5,080,000 child steps, lost
  -79,375/281,474,976,710,656, where the decimal 0.1 loses nothing. 2^-126 unit,
  0x3810000000000000: nearest 0, lost -1/2^126, still a fraction. 2^-127 unit,
  0x3800000000000000, and the smallest double, 0x0000000000000001: nearest and down 0,
  `just_below`; up 1, `almost_step_above`. Minus 2^-127, 0xB800000000000000: nearest and up 0,
  `just_above`; down -1, `almost_step_below`. The mark goes by the sign of the product, not of
  the double: 2^-127 times the ratio -1/1 gives those same three. And the test is on the bottom
  in lowest terms: 2^-127 times 2/1, nearest, is 0, lost -1/2^126, a fraction and not a mark,
  though the bottom before cancelling is 2^127. 9,007,199,254,740,992 units, 0x4340000000000000,
  and the double nearest 10^308, 0x7FE1CCF385EBC8A0, are refused (`length_range`). An infinity,
  0x7FF0000000000000 or 0xFFF0000000000000, or a not-a-number such as 0x7FF8000000000000, times
  0/1 is `not_finite`. In degrees: 180.0, 0x4066800000000000, is stored as -180,000,000,000, and
  the double nearest 10^308 as -64,000,000,000, nothing lost.

### 3.9 A line's badness, and a length shared by weights (N3)

**Ruled 2026-12-20.** Guide N3 ruled on 2026-12-19 that the badness of a line is worked in
Numbers by the cause `line_badness`, and that a length is shared out by weights in Numbers, each
place taken once from the running total, to nearest, by the cause `line_place`. For
`line_place` the owner's words were "yes, rule both, but tech debt it" (2026-12-19). For
`line_badness` and the formula his words were "yes, the exact form with line_badness in
Numbers" (2026-12-19). On
2026-12-20 he ruled the eight points the planner raised for the first build step, each as
recommended: "yes, rule the eight, commit and push, but tech debt it." The five words (shortfall,
give, strain, badness, weight) are in guide section 2, ruled the same day. The eight points are
Q1 to Q8 in section 4 of `docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`, the plan;
below, "point 3" is its Q3. Each statement says which points it rests on. Nothing calls either
operation yet, so their used-by lists say "none yet" (H11).

**The two public operations (point 1).** They are `line::badness` and `line::share_by_weights`,
both in one new module, `verity_numbers::line` (file `src/line.rs`, with `pub mod line;` in
`lib.rs`). They are the only public operations 3.9 adds, besides the one cause and the three
refusals named below. Neither takes a direction or a cause, since the ruling fixes both: a
parameter with one allowed value is code for later (standard, section 9). Badness takes a ratio
and hands back a rounded decimal. Sharing takes a length and a list of signed 64-bit whole
numbers, and hands back a list of rounded lengths.

The exact types, fixed on 2026-12-20 by a throwaway stub of the two signatures outside the
repository, built with a separate test program under the workspace's full lint list against the
real Numbers crate (task T5). They build clean in this form, and no other:

```rust
pub fn badness(strain: Ratio) -> Result<Rounded<Decimal>, Refusal>;
pub fn share_by_weights(total: Length, weights: &[i64])
    -> Result<Vec<Rounded<Length>>, Refusal>;
```

They use `verity_numbers::ratio::Ratio`, `verity_numbers::decimal::Decimal`,
`verity_numbers::length::Length`, `verity_numbers::refusal::Refusal` and
`verity_numbers::rounding::Rounded`. Neither carries `#[must_use]`: with it the lint list
refuses under `double_must_use`, since `Result` and `Rounded` are must-use already.

Two additions to Numbers' own lists could not be compiled outside Numbers, and are first
compiled by the builders: the cause `LineBadness`, named `line_badness`; and the refusals
`StrainRange`, `NoWeight` and `WeightRange`, named `strain_range`, `no_weight` and
`weight_range`, placed after `SkewRange` and before `WorkingFault`. For the builders: Numbers'
existing test program lists every cause and every refusal by name (the plan's section 7.3 names
`general_cases.rs`, `support.rs` and `fault_cases.rs`), so adding the new ones stops it
compiling until those lists are extended. That is part of tasks T10 and T11.

**The badness of a strain**

- **Lin 1. What badness takes. Ruled 2026-12-20** (points 1, 2 and 5). A strain: an exact ratio,
  the shortfall over the give (guide section 2). A ratio has a bottom above nought (Rat 1), so
  a give of nought cannot be asked of Numbers: the scheme settles a line that has no give before
  it asks (the text engine brief, decision 58). The top may be from -2^37 to 2^37 in size and the
  bottom from 1 to 2^37, ends included; 2^37 is 137,438,953,472. The limit is on the ratio as it
  is held, in lowest terms: 2^38 over 2 is held as 2^37 over 1 and is taken (worked here, not a
  separate ruling).
- **Lin 2. What it gives. Ruled 2026-12-19** (guide N3; "yes, the exact form with line_badness
  in Numbers") **and 2026-12-20** (point 3). A decimal
  with exactly two decimal places (Dec 1): one hundred times the cube of the size of the
  strain, rounded once to
  the nearest hundredth, an exact half away from zero (N3), and never more than 10,000.00. A
  strain below nought, a line being squeezed, has the badness of its size: -1/2 gives what 1/2
  gives, 12.50. The cause handed back is `line_badness`. The cube is worked on the top and the
  bottom apart and is never held as a ratio (N4).
- **Lin 3. What it hands back as lost. Ruled 2026-12-20** (point 4). The result minus the exact
  value, as Rnd 2 and decision 4 say, in steps of a hundredth, an exact fraction in lowest
  terms. Below the ceiling it lies strictly between -1/2 and +1/2. At the ceiling, where the
  cube of the strain's top is at least 100 times the cube of its bottom, the result is 10,000.00
  and the loss is the true loss: 1,000,000 minus 10,000 times the top cubed over the bottom
  cubed, in hundredths. It is below nought. (100 is not the cube of any ratio, so an exact
  equality never arises.) No separate answer is made for the ceiling.
- **Lin 4. The working, so that nothing passes 128 bits. Ruled 2026-12-20** (N2, with points 3
  to 5). The bounds are this brief's own reasoning from N2, not separate rulings. Let a be the
  size of the top and b the bottom, each at most 2^37.
  - The ceiling test is that a cubed is at least 100 times b cubed. a cubed is at most 2^111 and
    100 times b cubed is below 2^118. It is never made as 10,000 times a cubed against
    1,000,000 times b cubed: the second can pass 2^127 when b is near 2^37.
  - Below the ceiling, the exact value in hundredths is 10,000 times a cubed over b cubed. The
    top part is below 2^125. It is rounded once, by Rnd 4's method, which never doubles a
    remainder.
  - At the ceiling, b cubed is at most a cubed over 100, so 1,000,000 times b cubed is at most
    10,000 times a cubed, below 2^125. It is formed only after the test has passed.
  - The answer's digits are from 0 to 1,000,000, inside a decimal's 18 digits.
- **Lin 5. Refusals. Ruled 2026-12-20** (point 5). `strain_range` when the top's size, or the
  bottom, is past 2^37, checked before any working (that order is worked here, not a separate
  ruling). It is a new name (Gen 4); `unrounded_range`
  is not reused, as it would not say what was wrong. `working_fault` for a step no input can
  reach (ruling C16). No other refusal: a give of nought never arrives (Lin 1).

**No exact half, below the ceiling (worked here, not a separate ruling).** In hundredths the
value is 10,000 a cubed over b cubed, with a and b sharing no factor. For it to end in exactly
one half, 20,000 a cubed over b cubed must be an odd whole number. Then b cubed divides 20,000,
so b is 1, 2, 5 or 10; and 20,000 over b cubed is then 20,000, 2,500, 160 or 20, each even, so
the product with a cubed is even. The cases need not look for a half in badness. The halves of
both signs belong to sharing.

**Worked, badness.** Each row is a case. "Lost" is in hundredths.

| Strain | One hundred times the cube of its size | Answer | Lost |
|---|---|---|---|
| 0 | 0 | 0.00 | 0 |
| 1/2 | 12.5 | 12.50 | 0 |
| -1/2 | 12.5 | 12.50 | 0 |
| 3/8 | 5.2734375 | 5.27 | -11/32 |
| -3/8 | 5.2734375 | 5.27 | -11/32 |
| 13/6 | 1,017.1296... (100 times 2,197/216) | 1,017.13 | +1/27 |
| 1 | 100 | 100.00 | 0 |
| 9/2 | 9,112.5 | 9,112.50 | 0 |
| 3 | 2,700 | 2,700.00 | 0 |
| 4,641/1,000 | 9,996.1946721 | 9,996.19 | -46,721/100,000 |
| 4,642/1,000 | 10,002.6577288, at the ceiling | 10,000.00 | -3,322,161/12,500 |
| 4,442/957 | 9,999.9965301622..., just below the ceiling (4,442 cubed is below 100 times 957 cubed) | 10,000.00 | +304,120,000/876,467,493 |
| 5 | 12,500, at the ceiling | 10,000.00 | -250,000 |
| 2^37 | at the ceiling | 10,000.00 | -25,961,484,292,674,138,142,652,481,646,099,480,000 |
| -2^37 | at the ceiling | 10,000.00 | the same |
| (2^37 - 1)/2^37 | just under 100; its bottom is the largest allowed, so 1,000,000 times b cubed passes 2^127 | 100.00 | above nought, worked by the case writer |
| 2^37/(2^37 - 1) | just over 100 | 100.00 | below nought, worked by the case writer |
| 1/2^37 | almost nought | 0.00 | -625/162,259,276,829,213,363,391,578,010,288,128 |
| 2^37 + 1 | | refused | `strain_range` |
| 1/(2^37 + 1) | | refused | `strain_range` |
| -(2^37 + 1) | | refused | `strain_range` |

4,642/1,000 is held as 2,321/500. The row for 2^37 over 1 is the limit of Lin 1. The rows for
(2^37 - 1)/2^37 and its turning over catch a build that forms 1,000,000 times b cubed before the
test. The pair 4,641/1,000 and 4,642/1,000 stand either side of the ceiling. The row for
4,442/957 is below the ceiling by the test, so its answer is rounded, not capped: it also
answers 10,000.00, but its loss is above nought, where every loss at the ceiling is below.

**A length shared by weights**

- **Lin 6. What sharing takes. Ruled 2026-12-20** (points 1 and 7). A total, which is a length
  of either sign, and a list of weights in the order the caller gives. Each weight is a signed
  64-bit whole number; one below nought can be asked, and is refused (Lin 8). (The total's
  sign and the weights' type are worked here, not a separate ruling.) The order is the
  caller's; Numbers neither sorts the weights nor looks at what they stand for.
- **Lin 7. What it gives. Ruled 2026-12-19** (guide N3) **and 2026-12-20** (points 6 and 8). One
  place for each weight, in order, each with its own loss. A place is a position along the
  line: place i is the total times the sum of the first i weights, over the sum of all the
  weights, taken once from that running total, to the nearest unit, an exact half away from
  zero, by the cause `line_place`. Each place's loss is the result minus the exact value, in
  units, an exact fraction in lowest terms, from -1/2 to +1/2. The last place is the total, with
  nothing lost. A share is a place less the place before it, and the first share is the first
  place; the caller makes that one subtraction. So:
  - the shares add up to the total exactly;
  - a weight of nought has a share of nought;
  - equal weights give equal shares wherever the total divides by their count, and weights in
    the same proportion give the same places (5, 5, 5 as 1, 1, 1; worked here, not a separate
    ruling);
  - where the total does not divide, the spare units fall where the running rounding puts them,
    not at the largest leftover fractions: ten among three equal weights is places 3, 7 and 10
    and shares 3, 4, 3, where section 7's contract of 2026-12-10 gave 4, 3, 3 (it is
    REPLACED, section 7);
  - the places of the negative of a total are the negatives of its places, and so are their
    losses, since a half goes away from zero (worked here, not a separate ruling).
  - The working: the total is at most 2^53 - 1 in size and each running sum of weights at most
    2^63 - 1, so their product is below 2^116. Each place lies from nought to the total, so it
    is always a length, and no place is refused.
- **Lin 8. Refusals. Ruled 2026-12-20** (point 7). The weights are taken in order and summed,
  with the sum checked at each step: `weight_range` for a weight below nought, or for a sum
  that passes 2^63 - 1. After that: `no_weight` for no weights, or for weights that are all
  nought. A list with a weight below nought is `weight_range` even where every other weight is
  nought. (That order of the checks is worked here, not a separate ruling: the owner ruled the
  two names and their causes.) A weight of nought, among others above nought, is taken and
  has a share of nought.
  `working_fault` for a step no input can reach (ruling C16). All three new names are
  published names (Gen 4). The one plain sentence of each of the three new refusals (Lin 5,
  Lin 8) is the owner's to word (H7). Proposed, not ruled: "the strain's top or bottom is past
  2^37 in size";
  "there is no weight to share by, or every weight is nought"; "a weight is below nought, or
  the weights add up to more than 2^63 - 1".

**Worked, sharing.** Each row is a case. Places are in units, with each place's loss in
brackets.

| Total | Weights | Places (lost) | Shares |
|---|---|---|---|
| 9 | 6, 3, 3 | 5 (+1/2), 7 (+1/4), 9 (0) | 5, 2, 2 |
| -9 | 6, 3, 3 | -5 (-1/2), -7 (-1/4), -9 (0) | -5, -2, -2 |
| 10 | 1, 1, 1 | 3 (-1/3), 7 (+1/3), 10 (0) | 3, 4, 3 |
| -10 | 1, 1, 1 | -3 (+1/3), -7 (-1/3), -10 (0) | -3, -4, -3 |
| 10 | 5, 5, 5 | the same as 1, 1, 1 | 3, 4, 3 |
| 12 | 1, 1, 1 | 4, 8, 12, nothing lost | 4, 4, 4 |
| 1 | 1, 1, 1 | 0 (-1/3), 1 (+1/3), 1 (0) | 0, 1, 0 |
| 7 | 1, 1 | 4 (+1/2), 7 (0) | 4, 3 |
| -7 | 1, 1 | -4 (-1/2), -7 (0) | -4, -3 |
| 10 | 0, 1, 0, 1 | 0, 5, 5, 10, nothing lost | 0, 5, 0, 5 |
| 10 | 0, 0, 1 | 0, 0, 10, nothing lost | 0, 0, 10 |
| 0 | 2, 5 | 0, 0, nothing lost | 0, 0 |
| 10 | 7 | 10 (0) | 10 |
| 2^53 - 1 | 1, 2^63 - 2 | 0 (-9,007,199,254,740,991/9,223,372,036,854,775,807), 2^53 - 1 (0) | 0, 2^53 - 1 |
| 10 | 2^62, 2^62 | | refused, `weight_range` |
| 10 | 1, -1, 2 | | refused, `weight_range` |
| 10 | (none) | | refused, `no_weight` |
| 10 | 0, 0 | | refused, `no_weight` |
| 0 | 0 | | refused, `no_weight` |

The row "10 among 1, 1, 1" tells the ruled running rounding (3, 4, 3) from the contract of
section 7, which gave the spare unit to the largest leftover and so 4, 3, 3. The rows for 9 and
for 7 are exact halves of both signs.

**What these statements add to the proofs of section 6.** Every row of both tables is a case,
citing its statement (X4). Each new refusal name is caused by a case (Gen 4). A claim of "never"
here, that the badness is never above 10,000.00 and that the shares always add up to the total,
rests on the bounds of Lin 4 and Lin 7, the edge rows above and a fixed-seed sample (X8, X12).

**Worked here, and taken into the ruling on 2026-12-20.** These are the planner's and the
brief writer's workings, not the owner's own words. He said "yes, commit and push, but tech
debt it" to committing 3.9. That he read each working in this list is the lead's statement; he
did not say so himself. The debt is in `docs/TECH_DEBT.md` as
"Section 3.9 of the Numbers brief carries workings the owner did not word".

- The limit of Lin 1 is on the ratio as held, in lowest terms.
- `strain_range` is checked before any working (Lin 5).
- The bounds of Lin 4, and the form of the ceiling test, are reasoning from N2.
- Below the ceiling no strain gives an exact half, so badness needs no half rule (the proof
  after Lin 5).
- At the ceiling the true loss is always below nought, as 100 is not the cube of a ratio (Lin 3).
- The total of Lin 6 may be of either sign, and each weight is a signed 64-bit whole number.
- Weights in the same proportion give the same places, and a negated total gives negated places
  and losses (Lin 7).
- No place is ever refused, as each lies from nought to the total (Lin 7).
- A weight below nought is `weight_range` even where the others are nought, and the checks come
  in the order of Lin 8.
- The one-line sentences of the three new refusals are proposed, and the owner words them.
- The two rows added after review, for 4,442/957 and the (2^37 - 1)/2^37 note, are worked rows,
  not rulings.

## 4. The four questions (A6), and the author (A7)

1. **What goes in the journal?** Nothing: Numbers writes no record. But every record holds these
   numbers, so Gen 1 decides what compares and seals as equal (G1), and what a rounding hands
   back is whole numbers and fixed names a later part may save as they stand (T5, I2). An
   unrounded count never reaches a record (Chi 9).
2. **Where does it round?** Only in Len 5, Dec 4 to Dec 7, Chi 4, Chi 6, Chi 11 and Dbl 1, and
   each is a named rounding; and, from 2026-12-20, in Lin 2 and Lin 7, each a rounding whose
   direction and cause the ruling fixes. Everything else is exact or a refusal.
3. **What shows before it settles?** Nothing. Each operation finishes at once. A quick answer
   (P3) is the window's own and never passes through Numbers; a drag reaches it at release (T4).
4. **What does its cache depend on?** Nothing, because there is none. Every operation is worked
   from its inputs alone, and the part keeps no state. An unrounded count lives only as long as
   the walk that carries it.

**A7.** The author does not touch this part: it has no window, command or file. It is met only
through later parts, as a typed size (Dec 7), a refusal's wording, the losses an import lists,
or a note that a deeply nested point was rounded on its way up (Chi 12). So no editing session
is walked here; the Document, placement work and window briefs each owe one.

## 5. The look-backs, written in (A5)

Each line gives the old fact, the trap and the test that should catch it here, by card letter.

- **A: L1, L14.** A signed 64-bit count of units, 50,800 to the point, stopped at plus or minus
  2^53, both ends taken. Trap: a limit set for a double's sake and written in no rule. Every
  count up to it was a double of its own; it was dividing into points that made two neighbouring
  lengths one double at the top (L9). Here: decision 2; Len 1 to Len 3.
- **A: L2, L3, L6.** A failed add came back as a bare "no value": Gen 4, and every refusal case
  checks the fixed name. Working values were 128 bits, as N2 keeps. A length was scaled only by
  a fraction of at most one; an even split had no rounding, its first parts taking one unit more
  (section 7; replaced 2026-12-20 by 3.9, which takes each place once from the running total).
- **A: L4, L5.** The old `Fraction` was a share in steps of 1/2^32, from zero to one. True
  ratios lived in a layout file, as three types. Trap: the type named for ratios could not hold
  1:50, so exact ratios grew up elsewhere, three times. Here: one ratio (3.3). Test: Len 6.
- **A: L7, L8, L11.** Nearest, down and up, halves away from zero: decision 6 and the table in
  3.4. The loss came back as a double: decision 4. Test: every rounding case checks lost as two
  whole numbers, or as a mark by its name; H3's lint finds any double arithmetic.
- **A: L9, L10.** Rounding outside the named rounding: three window files used the language's
  own rounding and a cast; two rounded outward by hand; a length became a double for drawing
  with nothing said; a font file kept its own copy of the division. The old double doors read
  the double's bits and worked in whole numbers, as here. Here: Gen 5, Gen 6, decision 14. Test
  at step 1: every public operation that can lose value takes a direction and a cause, and no
  public item names a double type (X8, over the function map). The lint across crates comes
  later.
- **A: L12.** Nearest doubled the remainder and overflowed on a divisor above 2^126; found by
  review, not gated. Test: Rnd 4, and the case "at the limit" in Chi 13, which the public
  operations reach. If the plan offers a way to make an unrounded count from a top and a
  bottom, the card's cases as they stand: 2^126 over 2^127-1 is 1; one less on top is 0; 2^127-2
  over 2^127-1 is 1; minus 1 over 2^127-1 is 0. Also found by review: a share rounded with no
  direction named (Gen 5), and too many digits with no refusal of its own (Gen 4). Its fourth
  fault, the old grid: decision 17.
- **A: L13.** No drift was found; its repeats are reused in section 6. One length, shown to
  hundredths of a point and read back, moved 3 units (12,703 to 12,700): whatever shows a length
  must use a named rounding (section 7).
- **B, B2: L15, L16, L21, L33, L34.** No reason for 1,024 was found, and each child stored a
  grid of its own: decisions 8 and 17. One level only was run; the engine allowed a child of a
  child, its working fraction growing with every level; no limit on depth or size was stated or
  measured. Here: decisions 9, 11, 18 and 19; Chi 8 to Chi 13.
- **B: L17, L19, L22.** The largest child used was 112 by 52 points, 5,826,150,400 by
  2,704,998,400 of the prototype's child steps and already past 32 bits; here it is
  5,689,600,000 by 2,641,600,000. An overflow in the engine came back as an error. In the copy
  the seer read, no test tried the largest child that fits, took parent to child alone, though
  it was exact, or caused an overflow; the original held a test file that was not seen (L26,
  corrected). Tests: Chi 3 alone, at its limit (X9); every name in the first table of 3.1 is
  caused by a case in each statement listed for it, `unrounded_range` among them.
- **B, B2: L18, L20, L23, L35.** The engine carried exact fractions of two 128-bit numbers
  through every level; its test program rounded once at the top, nearest with halves away from
  zero, and threw the loss away. Scale and grid were one map. Trap: rounding in the child first
  moved 3,586 of 13,000 final positions. Here: Chi 6, Chi 7, Chi 9 to Chi 12 and the 13,000
  check. All 65 positions of drawn shapes fell between child steps, and each leftover was kept
  in a side file the save could not hold (section 7).
- **B: L24, L25, L26.** Nothing kept child and parent numbers apart; no fault from it was found.
  Here: decision 10, proved by a program that mixes the two and fails to build. That cannot be a
  case in the one test program (X3); the planner says how, with no outside code (H14), and a
  second program needs his word. The prototype's nesting used no doubles, and its test program
  split each double by its bits, as here. The copy of the engine the seer read had no tests of
  its own; a note names a test file in the original, and what it held was not seen (L26,
  corrected 2026-12-10). One habit of the test program's checks is kept: a control that must
  change something (X6).
- **C: L27, L28.** A picture's angle was signed 64-bit nanodegrees, clockwise, from minus 180
  inclusive to plus 180 exclusive; outside was refused; nothing added two angles; the panel cast
  a double into nanodegrees. The older system had four angle types, and four places turned
  tenths into degrees where one was promised. Here: one angle type; decisions 12, 14 and 16; Ang
  2 to 4.
- **C: L29.** Quarter turns were exact, by swapping and changing signs; four in a row were never
  tested. A flip was two mirror marks on a picture, left to right and top to bottom, saved as
  two bits, not a negative size or a turn (card corrected; decision 7). Other angles used a
  whole-number method, which here is shape work's (section 9). Test: Ang 6 and Ang 7, repeated
  (X10).
- **C: L30.** A gradient was painted a quarter turn from where its model said: test that one
  quarter turn sends (1, 0) to (0, 1). A second spelling of one transform: Gen 1. A skew of a
  quarter turn, refused by name: Skw 1. One nanodegree moved the box of a picture
  4,000,000,000,000 units wide and 2,000,000,000,000 tall by 18 units each side and 35 top and
  bottom, so it is not too fine.
- **D: L31, L32.** No type had a fixed count of places; the one decimal type stripped trailing
  zeros, so 1.20 was held as 1.2. Test: Dec 2. It had no multiply or divide and no test of its
  own. A label rounded to two places was posted back as the value: 20.695475 became 20.70 and a
  page lost a line. Test: Dec 5 reports that loss; reading no label back is the window's duty
  (F4).

**Answered "not found", so not asked again:** an absolute value or a multiply by a whole number
on the old length (L2, L3); arithmetic between two old fractions (L6); scaling up and back
(L13); the reason for 1,024, or any other value considered (L15, L33); the largest child that
fits, a failing depth, a fault from mixing grids (L17, L21, L24); a sum of angles and a stored
skew (L27, L28); a decimal multiply or divide (L32).

## 6. Proofs this part owes

**Rules that apply at step 1:** X1 to X10 and X12; each case cites its rule and its statement
here. X11 does not apply: the part does no double arithmetic and holds no double. The cases must
fit the gate budgets of B3: 30 seconds Quick, 60 Full, 180 Deep.

**X7.** The worked numbers in this brief are the expected results. The brief writer worked each
one with exact whole-number and fraction arithmetic, in a script kept outside the repository.
The second opinion had checked draft 2's numbers and changed none. The second reply worked Chi
4, Chi 7, Chi 13 and Dbl 4 as draft 3 had them and changed none. The rest of what draft 3 made
new, and the cases this revision adds to Chi 13 and Dbl 4, have had the script's check and, for
the second reply's own cases, the lead's; the agreement check (W2) or the case writer works them
again before they are trusted. The numbers of 3.9 (added 2026-12-20) were worked again by the
brief writer with exact fractions, in a script kept outside the repository, and agree with the
planner's; the case writer works each row again, apart.

**X8.** A "never" is checked against every item where items can be counted: each direction,
count of places, quarter-turn count, cause of refusal, mark and public operation. A claim over
every length cannot be. There the proof is the written bound for each operation (Gen 7), which
holds whatever the input; the cases then take both ends, zero, each side of zero and a
fixed-seed sample (X12). The sample guards against a later change. It proves no "never".

**H11.** Every public item carries its used-by list at step 1: the items of the part that call
it, or "none yet". The tool checks each list, so a "none yet" on an item that something calls
fails. Only the uses made by later parts wait for those parts.

**X6: faults the tests must catch.** At step 1 the whole part is changed code (B3). It is a
minimum: the case writer adds one for any other rule a case cites. No case cites T6 or D3.

- N1: drop the range check on add. N2: form the length times the top in 64 bits.
- N3: send halves toward zero, or toward plus infinity; give lost the wrong sign; hand back a
  different cause.
- N4: skip the cancelling; let a zero bottom through; refuse a product that would fit.
- N5: take 180,000,000,000 as an angle by Ang 2, or 90,000,000,000 as a skew; bring a rounded
  angle into range before rounding it; count an angle's loss from the stored count; check a
  skew's range before rounding it. N6: send (x, y) to (y, -x); do nothing on a turn.
- N7: round to units before scaling; go down by 1,024, the old count; wrap past the limit going
  down; round inside the scale of Chi 10; let a step through whose result does not fit; refuse a
  step whose reduced result fits, by forming the origin times the bottom in the add, or by
  multiplying by the 1,000 before it is cancelled in the scale; leave an unrounded count out of
  lowest terms; round an unrounded count by doubling its remainder; check a rounded local
  distance's range before its origin is added (decision 21).
- N8: strip trailing zeros; carry the smaller count on add; round the inputs of a multiply;
  refuse a product whose rounded result fits; let a quotient of 19 digits through.
- G1: store a sum of angles out of range. H5: let an out-of-range whole number become a length.
  H7: hand back the largest length for a sum out of range.
- R10: refuse under the wrong fixed name; name 1 divided by 0 to 19 places `decimal_range`.
- C3: check a ratio sum's limits before cancelling. I4: turn the ratio over in Len 6. I6: give
  1.20 and 1.2 different ratios. Rnd 4: double the remainder in 64 bits.
- X9: go down and up by 1,024, the old count, so Chi 5 still passes and Chi 3 must catch it. X10:
  bring an angle sum back one step too far.
- The rounding from a double. G1: round halves to even. T4: take the bits of a not-a-number as
  zero; read an exponent of 0 as an exponent of 1. I5: stop a huge double at the largest length;
  report nothing lost for the double 0.1; give `just_below` where `almost_step_above` is due;
  give a mark by the bottom before it is reduced; take a mark's side from the double's sign.
- The line operations (3.9, added 2026-12-20; the plan's task T20 fills in the list). N2: make
  the ceiling test as 10,000 times a cubed against 1,000,000 times b cubed, or form 1,000,000
  times b cubed before the test. N3: square the strain instead of cubing it; round down; send a
  half toward zero in sharing; keep the sign of a strain below nought; round each share alone;
  give the spare unit to the largest leftover; hand back `line_place` from badness; turn the
  sign of a loss. Lin 1, Lin 5: move the limit by one either way. Lin 7: take the running sum
  one weight late; skip a weight of nought. Lin 8: swap two refusal names.

**Worst-case numbers:** the limits in Len 1, Len 3, Len 7, Rat 2, Rat 3, Rat 5, Rat 6, Dec 1,
Dec 3, Dec 4, Dec 6, Dec 7, Ang 2, Ang 3, Skw 1, Chi 3, Chi 13 and Dbl 4; every row of the
table in 3.4 and of the table of marks in 3.8, and of both tables of 3.9 (Lin 1 to Lin 8);
Rnd 4.

**X10, by repetition.** A repetition that ends at its start would also pass if nothing were
done, so each has a single step checked beside it.

- 5,080 units added 10,000 times is exactly 50,800,000.
- 4,000 fixed-seed moves, each of at most 1,000,000,000,000 units so no partial sum leaves the
  range, in five orders give one total, and undone in reverse end at the start.
- 400 quarter turns end at the start; from (9, 10) the first three give (-10, 9), (-9, -10) and
  (10, -9). 1,000 flips end at the start; the first gives (-9, 10) (Ang 7).
- 90 degrees added 4,000 times is 0; the first three sums are 90,000,000,000, -180,000,000,000
  and -90,000,000,000.
- Chi 5 for 1,000 fixed-seed lengths that fit; Chi 3 alone proves the outward step (X9).
- A chain of 300 levels by Chi 12: 150 times over, a level with ratio 1/3 from the child grid to
  units and origin 5 units, then a level with ratio 3/1 from units to the child grid and origin
  -15,000 child steps. From 7 child steps it ends at 7, with one rounding, nothing lost and no
  refusal. (Level by level it ends at 0.) One pair alone must give 7 as well. A build that
  skipped each pair would pass both, so the first half of a pair is checked alone: 7 child steps
  times 1/3 to units is the local distance 7/3,000, which Chi 11 rounds, nearest, to 0, lost
  -7/3,000; with the origin 5 the place is 5.

The generator and its seeds are the case writer's, with no outside code (H14).

**The 13,000 check, as far as Numbers alone can take it.** A child of 5,689,600,000 by
2,641,600,000 child steps (112 by 52 points), with 65 fixed-seed positions. 200 placements, each
with an origin within 1,000,000,000,000 units, taking turns as natural size (1/1), widened (5/4)
and one quarter turn (the prototype's third kind, a 53.13 degree turn, is shape work's). That is
13,000 positions. The case fixes the order, as Numbers joins nothing: turn the pair (Ang 6),
bring each coordinate to units by Chi 6, nearest, add the origin (Len 3). Turning after rounding
gives the same, as halves go away from zero.

- Each position, and the loss of each of its two coordinates, must equal the answer worked a
  second way by the case writer, with whole-number division and no use of the part's rounding:
  0 of 13,000 may differ.
- The control: rounding to units first, then scaling, must differ somewhere; a count of 0 fails.
  Only the widened kind can differ.
- Two levels, which the prototype never ran. Each placement also has a fixed-seed middle origin
  within 1,000,000,000,000 child steps. Each coordinate is scaled by 1/3 onto a second child
  grid, that origin added, and brought to units by a top ratio taking turns as 125/1, 5/4 and
  1/1, with no turn, all by Chi 12, nearest. The working fits for every one, so no step may be
  refused, and each position and each loss must equal the case writer's own single rounding of
  the exact value: 0 of 13,000 may differ.
- The control for two levels: the same positions worked level by level, by Chi 6 twice, must
  differ somewhere; a count of 0 fails, and the count is logged. Under the 125/1 kind about one
  coordinate in 24 differs, so a part whose exact operations round on the way cannot pass by
  luck.
- The sample never meets the limit, so the fallback's cases are the fixed ones of Chi 13. Each
  is followed by hand by Chi 12 and checked whole against the case writer's own working of the
  same sequence: every refusal by its name, and every rounding's direction, result, loss and
  cause, in order. They are: "the fallback" (a scale fails); "a failed add" (an add fails, and a
  later zero must not hide it); "two fallbacks" (both middle losses, not only the last); "down,
  through a fallback" and "down and up, with a scale below zero still to come" (the direction
  turned, and not turned); "the 1,000 cancels" and the adding of -2 in "at the limit" (the two
  methods of Gen 7); and "a local distance past the range" (decision 21).
- At step 1 these prove the operations and fix the answers. A sequence followed by hand does not
  prove shape work's walk. At step 7 the same cases are run through the walk itself, where a
  walk that tested the fit of a whole level, kept only the last loss, or fell back in the asked
  direction every time would fail them.

**Not provable until a later part exists:** nesting to any depth, and that shape work's walk
follows Chi 12, turns each fallback's direction as it must, and hands on every loss in order
(step 7); that the breaker uses badness and sharing as 3.9 rules (step 11); that a caller
which takes a rounded number also reports its loss (T5, I2); X10's zooms, undos and redos
(steps 3, 4, 10); that I4's 20 mm
survives export (steps 12 to 14); that no other crate rounds for itself or casts a double (L9),
which needs other crates; the used-by lists of later callers (H11); that the list of causes is
the right one; T7's outward rounding of a box worked in doubles (step 7).

## 7. Left out on purpose

- **Absolute value, a length times a length, powers and roots.** No guide rule asks for them. A
  later step adds what it names (section 10). Except inside `line::badness` (Lin 2), which takes
  the size of a strain and cubes its top and bottom; none is a public operation.
- **Sharing a length among parts,** such as column widths or the space that justifies a line.
  **REPLACED by the ruling of 2026-12-19 (guide N3) and 2026-12-20 ("yes, rule the eight,
  commit and push, but tech debt it").** It is no longer left out: it is built at the first
  build step, before any caller, as `line::share_by_weights`, in 3.9 (Lin 6 to Lin 8). Equal
  shares are the case of equal weights. Each place is taken once from the running total, so
  ten among three equal weights is 3, 4, 3 and not 4, 3, 3. What stands from this paragraph:
  the caller gives the parts in a fixed order; the parts always add up to the whole exactly; no
  parts, or weights that add to zero, are refusals (now `no_weight`, and `weight_range` for a
  weight below nought or a sum past 2^63 - 1); the arithmetic belongs in Numbers and the order
  is placement work's. What is withdrawn is struck through, and kept as the record.
  Three shares of 10, each rounded alone, come to 9, whatever is done with halves.
  ~~It is added with its first caller, at step 9 or the text step, and this is its contract,
  so it is not asked again:~~ the caller gives the parts in a fixed order; the parts always
  add up to the whole exactly; ~~equal shares of 10 among three are 4, 3, 3 in that order, as
  the old even split did (L3), and of -10 are -4, -3, -3; shares by weight give the spare
  units to the largest leftover fractions, ties going by the caller's order;~~ no parts, or
  weights that add to zero, are refusals. The arithmetic belongs in Numbers; the order is
  placement work's.
- **An amount of ink, or an opacity.** Paint is not ruled, and nothing is built for it at step
  1. A bare decimal will not do for it: a decimal takes -0.1 and 1.1, and keeps 0.50 apart from
  0.5. When the paint brief comes, before step 10, it should ask for a type of its own, from
  nothing to the whole, equal by what it is worth, made by a checked maker on top of Numbers.
  Its grid, or an exact ratio with limits, is chosen then, from the formats paint must take in
  and give back: 1/255 from an 8-bit source is neither a finite decimal nor exact on a grid of
  halvings. Colour profiles and mixing stay out of Numbers.
- **The camera's subtraction.** The guide's table takes the camera away "in whole numbers
  first". Two lengths in range can differ by up to 18,014,398,509,481,982 units, which is no
  length, so Len 3 would refuse. The window's brief (step 10) owes a wider difference, or a
  limit on the camera. Nothing is built for it here.
- **Showing a number as a decimal, reading and writing numbers as text, and typed measures
  beyond point, inch and millimetre.** Record fixes how the save writes a number (step 3); the
  window shows and reads numbers (step 10). They will call Dec 1 and Dec 7.
- **A ratio from a double, and a rounded ratio.** I6's importers need them, at step 12.
- **Rounding toward zero, away from zero, or to the even neighbour.** No rule uses them.
- **Exact turns by other angles,** such as the prototype's 53.13 degree turn. N6 names none.
- **A leftover smaller than a child step.** The prototype kept one for each drawn shape (L18).
  In the guide the placer sets every shape in whole units (S7), so the text engine keeps none.
  That says nothing of an imported drawing: there the rounded count is the geometry that can be
  edited, and the source's own number is kept beside it as extension data (I11). Numbers holds
  neither leftover.
- **Timings.** No timing from the old machine is trusted (B3, P5).

## 8. Changes from draft 2

This section is history. Where it says "recommended" or "other choice" it speaks of the draft of
that day; section 1 is what was ruled, and the last part below says what the ruling changed.

Draft 1 to draft 2 answered the 27 findings of `docs/reviews/NUMBERS_BRIEF_BLIND_READ.md`; that
list is in draft 2, in the repository's history. Draft 2 to draft 3:

**The three rulings of 2026-12-10.**

- **Decision 17: 1,000.** Every number that rested on 1,024 is worked again: decisions 2, 8 and
  17; Len 1; Chi 1 to Chi 7; the limit in Chi 3; the fixture and the faults in section 6. New
  examples where the old made sense only at 1,024: a half is 500 child steps; the debt shows in
  Chi 1. Unchanged on purpose: the 1/2,048 of Dbl 3, which comes from 2^53, 2^63 and 2^127.
- **Decision 9: once, at the top.** Chi 8 is rewritten and Chi 9 to Chi 13 are new: the
  unrounded count, its two exact operations, its rounding, the rule of the walk and the worked
  cases, the second opinion's among them. New: `unrounded_range`; the cause `working_limit`; Ang
  6 on unrounded counts. Decisions 18, 19 and 21 hold what the ruling left open.
- **Decision 14: bits in, and a mark that says the side.** 3.8 is rewritten: Dbl 1 takes 64
  bits; Dbl 2 says how each bit pattern is read; Dbl 3 has four marks; Dbl 4 gives the bits of
  each case. Gen 6 and section 2 now say no double type is in the part. Decision 20 holds the
  form of the mark.

**From the second opinion, by its finding.**

- **4.** Decision 2's reason is corrected: 2^53 itself is an exact double; what 2^53 - 1 adds is
  said. Three limits are shown. "The full 64 bits" is gone. Section 5, L1.
- **5.** Gen 7 is reworded and has a table of bounds; Dec 6 carries its own. Decision 2's "136
  bits" is now a cost, not a proof of failure.
- **6.** Decision 6 gains the mirror reason, the cost across an origin, the bias, and the order:
  round the local distance, then add the origin. Len 8 is new.
- **7.** Ang 7 and decision 7: only a pure flip loses nothing; a flip at zero size is not held.
- **8.** Decision 3 and Rat 2 state both ends, the maker's inputs and the costs.
- **9.** Checked and found true on four points. N8 named one kind of multiplying where Dec 4 had
  two: N8 reworded, Dec 4 names both. Dec 6 had no sentence and no case for a quotient of too
  many digits: added. A count of places below 0 was not covered: Dec 1. Dec 6 did not say what
  its loss is counted in: added.
- **10.** Section 6: the two-level run must now equal the chosen sequence exactly, loss and all,
  with a control that must differ; each repetition has a single step beside it; fixed cases for
  a larger scale above, a negative scale, a half across an origin and nothing to do (Chi 13); a
  chain of 300 levels (X10); X8 says what a sample does not prove.
- **11.** Decision 16, Dec 7: an angle's loss is counted before it comes into range; a skew is
  checked after it is rounded, both signs and all directions worked.
- **12.** Decision 5: the recommendation is now the short list, with all the guide's causes as
  the other choice; the causes' meanings no longer overlap (Rnd 5). Rnd 1 no longer claims a
  loss cannot be dropped. Rnd 2 says the direction is not handed back.
- **13, 14.** Sharing a length, and an amount of ink or opacity, stay out; section 7 records the
  contract for each.
- **15.** Section 7 flags the camera's wider subtraction and parts the placer's leftover from an
  import's source number (I11). Section 6 has H11's used-by lists, "none yet" included.

**Also changed.** Decision 1 words N8's second kind of multiplying. Decision 4 says where an
angle's loss is counted from. Decision 8 no longer argues the count. Decisions 10 and 11 take in
the unrounded count. Rnd 4 says which bottoms come near 2^127. The X6 list has faults for each
new statement. Section 4 names Chi 11 among the roundings.

**Not acted on, and why:**

- Finding 12, in part: the result does not hand back the direction. The caller named it.
- Finding 3 was settled by the ruling on decision 17. Its point on I5 is taken, in decision 14
  and in `NUMBERS_GUIDE_CHANGES.md`; its picture and drawing cases are an importer's (step 12).
- The terms under "Words" are still not in guide section 2, which the brief writer may not edit.

**The revision of 2026-12-10, after the second reply, by its finding.** The lead worked the
reply's cases for findings 1, 2, 3, 6, 8 and 9 again, and the brief writer's script works all
of them.

- **1.** Chi 12's bound was wrong for more than one fallback and lacked a size for a scale below
  zero. It now adds half a step for each fallback, times the size of what was still to come.
  "Two fallbacks" is worked in Chi 13. Decision 19a's reason says fewer roundings, not the
  least error.
- **2.** Decision 18 and Chi 12, step 2: fit is tested after the add and again after the scale,
  and a later cancelling does not undo an earlier failure. "A failed add" is worked in Chi 13.
  Fit as the result of a whole level is decision 18's other choice (a).
- **3.** Decision 19c is changed. Draft 3 refused a walk asked for down or up that did not fit.
  It now recommends the fallback, with the middle direction turned where the scales still to
  come multiply to less than zero; carrying two ends, and refusal, are the other choices. Chi 12
  has the rule, what a zero still to come means, and what the caller is told. Two cases are
  worked in Chi 13.
- **4.** The second table of 3.1 has a row for each of Chi 10's two operations, and the method
  for each is written out under it. "The 1,000 cancels" is new in Chi 13.
- **5.** Decision 18's other choice (b) is fairer: a middle origin has an exact place when scale
  and offset are combined exactly, at the cost of a form and a fit rule of its own.
- **6.** New decision 21: whether a rounded local distance must itself be a count. Chi 11 takes
  the origin under the recommendation. Chi 12, step 3, says what "always fits" covers. "A local
  distance past the range" is worked in Chi 13.
- **7.** Section 6 lists the fixed cases for the walk, says they prove the operations and not
  placement work's walk, and checks the first half of the chain's pair alone.
- **8.** Dbl 4 has 2^-127 times 2/1 and 2^-127 times -1/1. Decision 20 is as it was.
- **9.** Decision 17's note on the debt is corrected: a move to 1,024 keeps a count that 125
  divides, and a finer multiple of 1,000 shortens the reach. Decision 8 says that only stored
  coordinates are whole child steps.

**Ruled 2026-12-10.** The owner ruled yes to every decision still open, each as recommended
("Yes to all eighteen Numbers decisions"). This pass changed no behaviour and no number. It
changed how the text reads:

- **The head and section 1.** The brief is headed as ruled. Each decision states its ruling,
  keeps its reason and cost, and names what was not taken in a clause; the argument for the
  choices not taken is cut, and is in draft 3 as revised, in the repository's history.
- **Sections 2 to 7.** Nothing hangs on a decision any more: N8 is a guide rule; the refusal
  names are no longer called proposed; Rnd 5 lists the four causes ruled; Chi 11 and Chi 13 no
  longer describe decision 21's other answer.
- **The guide.** The words under "Words" are in its section 2, and N1 to N8, G1 and the flip's
  row say what the decisions say. What is still proposed is named where it arises: four things
  under decision 14, and H14's reach and the Numbers row of section 9 in section 2 of this
  brief. All are in `NUMBERS_GUIDE_CHANGES.md`.
- **The lesson cards.** Card B was corrected on 2026-12-10: the copy of the prototype that the
  seer read had no tests of the engine's own, but the original held a test file that was not
  seen. Section 5 now says "in the copy the seer read" for L17, L19, L22 and L26. The
  corrections to card A (L9, where a line's height was rounded up) and card C (L28, how the old
  engine folded an angle) touch nothing this brief cites.

**Amended 2026-12-20: the two line operations.** The owner ruled the eight points of the plan,
each as recommended ("yes, rule the eight, commit and push, but tech debt it"). This pass added
behaviour and one new section; no number in sections 1 to 3.8 changed.

- **New: 3.9, Lin 1 to Lin 8.** The badness of a strain (`line::badness`) and a length shared
  by weights (`line::share_by_weights`), each with its worked rows. Neither takes a direction or
  a cause.
- **Refusals.** Three names join the first table of 3.1: `strain_range`, `no_weight` and
  `weight_range`. Gen 4's count is fourteen; Gen 7's operand names and second table are widened.
- **Causes.** Rnd 5 and decision 5 list the new cause `line_badness` and record `line_place`,
  already in Numbers, as ruled with a wider meaning. Gen 5 names the two operations as its
  only exceptions.
- **Section 7.** The paragraph on sharing a length (ruled 2026-12-10, 4, 3, 3 by largest leftover
  fractions) is REPLACED by 3.9. Its two refusals and its fixed order given by the caller stand.
- **Beside them.** The words of guide section 2; section 2's list of what the part holds;
  section 4, question 2; section 5, card A; section 6's X6, X7 and worst-case lists. The list
  in `docs/briefs/ROUNDING_CAUSES.md` has the new cause and the ruled `line_place`.
- **Debt.** `docs/TECH_DEBT.md`, "The two line operations in Numbers are ruled before either is
  built": revisit when both builds agree, and check that nothing still relies on 4, 3, 3.
