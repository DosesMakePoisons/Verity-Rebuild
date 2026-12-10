# Shape work brief, draft 1: blind read

**2026-12-10.** Read blind, as a builder would: only `docs/BUILD_GUIDE.md`,
`docs/CODE_STANDARD.md`, `docs/briefs/SHAPE_WORK_BRIEF.md` (draft 1) and
`docs/briefs/SHAPE_WORK_GUIDE_GAPS.md`. No other brief, no lesson card, no review, no old code.
Where the brief leans on another brief, only its own account of that brief was judged.

Scripts are in `C:\Users\John\AppData\Local\Temp\claude\s\890688619113\scratchpad\blind_shape\`:
`lib.py` (true sine and cosine, and the brief's Mat 2, Wlk 3 and Box 2 as written),
`check_trig.py`, `check_worked.py`, `break_allowance.py`, `worst_case.py`, `apart_extremes.py`.
All were run with `python -I`. Python's doubles stand in for the crate's.

**Verdict: needs another draft.** The arithmetic is sound and every worked number came out
the same. The draft is behind the guide as ruled on 2026-12-10, and that changes how a double
reaches Numbers, which every box and every placed point goes through.

Findings are numbered by section, so a redraft can answer each.

## The ten most harmful, in order

1. **3.1.** Wlk 4, Box 2 and Dbl 4 ask Numbers for a count and add the origin after. The guide
   now says the rounded distance need not be a count (N3, N7). The brief refuses places the
   guide accepts, and its call to Numbers carries no origin, so it cannot be mended in place.
2. **1.1.** The brief says in one place that the caller rounds what a walk hands back, and in
   another that shape work asks Numbers itself. One reading hands doubles to placement work,
   a whole-number part (F1, H3).
3. **6.1.** "The nearest double for every angle" has no proof named. The saved bits are about
   11,400 angles of 360,000,000,000. A sine wrong at one angle in a million passes the gate.
4. **2.6.** `matrix_range` at 2^-64 refuses ordinary matrices: a quarter turn made by another
   program's cosine, at any scale below about 1/1,130. It also refuses matrices Mat 2 itself
   makes, so Apt 6's "every six" is false.
5. **3.2, 3.3, 3.4.** The brief still calls ruled things unruled. Decision 1 moves a walk
   that a ruled Numbers decision gave to placement work, without saying it overturns a ruling.
   Wlk 2 has Numbers refuse where N7 now says it gives a bound.
6. **1.9, 2.4.** A curve's box has no order of operations, no formula and no allowance here;
   all are left to the plan. Three people cannot build Crv 3, Crv 5 and Crv 6 "from this text
   alone", and a curve with coincident points has no stated result.
7. **3.11.** Bak 3 refuses joins that are exact. A plain frame in a group that is stretched
   and turned cannot be dissolved, though decision 10's cost says only a turned or slanted
   member is held up.
8. **2.2.** Box 5 says a single point's box has equal edges. By Box 2 a point at (100, 0)
   turned 30 degrees gets the box 86, 49, 87, 51.
9. **2.5, 1.7.** Two of Apt 8's worked refusals lie inside the arc tangent's own stated
   error, so the brief does not decide them. A near-flat matrix gives a second scale of zero,
   which Apt 3 says cannot happen, and no order is given for the refusals that follow.
10. **6.3, 1.2.** The saved bits leave out the unrounded six, the ratio doubles and every curve
    working, so a fused multiply-add in Apt 3 passes. Str 1's list of allowed operations leaves
    out taking a double's bits and making a double from bits, which four statements need.

## 1. Statements two builders could read two ways

**1.1. Who rounds, and what leaves the crate.** Wlk 1: the walk "hands back the top level's
local distance ... and that level's two offsets apart, so the caller's rounding comes before
the origin is added". Wlk 3 step 5: "handing back lx, ly and E". Wlk 4 and Box 2: shape work
rounds "by Dbl 4" and adds the offsets itself. Section 2: "It asks Numbers".
- Reading A: the walk is a public operation that hands out three doubles; the caller passes
  their bits to Numbers. Placement work then holds doubles, against F1 and H3.
- Reading B: no double leaves the crate except from Mat 1 and Apt 4; a walk is private and
  only placed points and boxes come out.
The same doubt covers Mat 1 ("It gives four doubles": to whom?). Say which operations are
public and what type each hands back.

**1.2. What strict allows.** Str 1: "The crate's only operations on doubles are add, subtract,
multiply, divide, square root, change of sign, size (absolute value) and compare." Not in the
list: taking a double's 64 bits, making a double from 64 bits, and asking whether a double is
finite. Dbl 4 passes bits. Apt 1 tests for not-a-number. Apt 2 compares products "as whole
numbers and powers of two", which needs the bits. Decision 3 needs a double made from a long
whole number. Str 6 adds "no whole number it hands out was made here from a double", and G1
calls a double's bits "a whole number".
- Reading A: the list is complete, and those four statements cannot be built.
- Reading B: bits are not "operations on doubles", and anything on bits is allowed.
Also unsaid: the remainder of two doubles (IEEE fixes it; is it barred?), and whether the
machine may treat very small numbers as zero (a processor setting the crate cannot see).

**1.3. The cast from a whole number.** Dbl 1: "This is the one place the language's cast from a
whole number is allowed." Dbl 2: "two casts, each rounding to nearest". The gaps file says
"the one place ... (Dbl 1 to Dbl 3 there)". One place or three; and Dbl 2's cast rounds, which
Dbl 1's reason ("which is exact") does not cover (H5 wants each named and checked).

**1.4. What Wlk 6 tests, and when.** Wlk 6: "a coordinate that is not zero and is smaller than
2^-512 or larger than 2^512". Decision 14 and the table of 3.10: "a number on the way".
- Reading A: only x and y after step 6. An lx of 10^-200 that meets an offset of 5 passes.
- Reading B: every number, lx and ly included. The same walk is refused.
Wlk 3 has no step for the test. Say the step, and whether the allowance is tested (see 2.1).

**1.5. Minus zero in a walk.** Str 4: minus zero "is never handed out: a matrix entry, an
unrounded six and a written-out double hold zero". lx and ly are not in that list. Run by the
brief's order, the point (-5, 0) through a quarter turn at ratios 1/3, in a doubles chain,
has lx 0x8000000000000000. X11 saves "lx, ly and E", so two builders save two files. The low
candidate "lx - E" can be minus zero too.

**1.6. The order of a box's four numbers.** Box 1: "the low and high edge along each axis".
That reads low first, high first, low second, high second. Every worked box is low first, low
second, high first, high second (Wlk 8's -7, 20, 10, 54). Say it once.

**1.7. Apt 3, step 5 and step 4.** Step 5: "where t is below zero, of (-t, -n)". Apt 2 judges
a mirror exactly; t is a rounded double. They differ when t rounds to zero. Step 4: "It is
always above zero." Run: a = 1 + 2^-52, b = 1, c = 1, d = 1 - 2^-53. Exactly, a x d is above
b x c, so the matrix is neither flat nor a mirror. In doubles t is 0, the second scale is 0
and the skew is 90 degrees.
- Reading A: the caller rounds the skew first and gets `skew_range`.
- Reading B: the caller rounds the scale first and meets a ratio of zero, which Document
  refuses under another name.
Apt 5 gives no order for the caller's five roundings, so "one matrix, one answer" (Apt 6)
does not cover which refusal comes back.

**1.8. Apt 2's exact comparison.** "The products a x d and b x c compared exactly, as whole
numbers and powers of two". Each product is up to 106 bits of digits, and the two powers of
two can differ by 256, so a plain shift does not fit N2's 128 bits. It can be done by
comparing the powers first. The brief does not say that, nor which part does it: Numbers
(which takes no double) or shape work (see 1.2).

**1.9. Curves: the working is not here.** Crv 3: "The plan fixes the order of operations and
that allowance and shows its bound." Crv 5: "worked from the walked centre and the walked ends
of its two half-axes, with a square root". Crv 6: "as Crv 5". No formula, no order, no
allowance. The brief opens: "A planner, a case writer and a builder will build from this text
alone". A case writer cannot write an expected box for any curve whose true edge lies near a
whole number, and X11's saved bits for these workings cannot be made. "The control points next
to each cut are candidates" also reads two ways: the cut point, or its two neighbours. They
agree in true arithmetic and differ in doubles.

**1.10. Crop corners.** Box 3: "A placement: the four corners of its crop." In which space? The
session's picture box comes out only if the corners are (left, top) to (left + width, top +
height) in the placement's own space. With corners at (0, 0) to (width, height) the same
picture gets -1,249,510, 11,225,599, 7,709,745, 20,184,853. The brief rests this on Document 5
and 25C but does not say which it assumed.

**1.11. The arc tangent.** Trg 6 gives a bound, "within 2^-43 of a degree", and says "Its
method is fixed in the plan". Until the plan exists, the case writer can state an expected
angle only where the true angle is further than 0.00011 nanodegree from a half. The brief's
own cases are not all that far (2.5). Say that cases for Apt 3 wait for the plan, or give the
method here.

**1.12. Largest of the losses.** Bak 9: "Every rounding's loss or mark ...; the largest of them
along each axis". A mark is not a number (N3). Is a mark that says "almost a whole step"
larger than a loss of 2/3? Two builders will order them differently.

**1.13. Levels and grids in a join.** Bak 3 says nothing of grids. "Words" gives every object's
level two grids. If the inner and outer levels sit on different grids, are the joined ratios
multiplied by 1,000, and on which grid are the joined offsets? One line would settle it.

**1.14. Str 5.** "No crate that holds free-double code is built with it under one set of
compiler settings." One reading: a separate crate is enough (F7). Another: a separate build
profile, which the language's build tool sets for a whole workspace. Say what the builder sets.

## 2. Results not stated at a limit or on a degenerate input

**2.1. The allowance can become infinite.** Wlk 6: "A walk's results are therefore always
finite." Str 4: an infinity never comes out of valid inputs. Decision 14: "a chain has no limit
of length". Run: the point (3, 0); a level at ratios 1/3 with first offset -1, so x lands on
exactly 0 with a small allowance; then levels at ratios (2^63 - 1)/1 onto the child grid; then
a turn of 30 degrees. With 14 magnifying levels E is 1.56 x 10^293. With 15, E is infinite and
the low candidate is minus infinity. The true place is exactly 0. Wlk 6 tests coordinates
only, and both are zero. Numbers would then refuse the box as `not_finite`, a name Str 4 says
a walk cannot cause. The chain is far-fetched; the claim is "always".

**2.2. A single point.** Box 5: "An object of no size, or a path whose points coincide, has a
box whose low and high edges are equal." By Box 2 the edges are lx - E rounded down and lx + E
rounded up. Run: the point (100, 0) turned 30 degrees has the box 86, 49, 87, 51; the point
(0, 100) has -51, 86, -49, 87. On an upright chain at ratios 1/3 the edges differ by one as
well. The edges are equal only where the place is whole and the allowance zero.

**2.3. Nothing at all.** No box is stated for a path with no points, or for a group with no
members (Box 3's "every point of every member" is then no point). A refusal, or no box?

**2.4. Degenerate curves.** Crv 3 cuts "where its slope is zero" and needs a square root. Not
stated: a cubic whose control points all coincide; a cubic that is a quadratic in disguise,
where the usual root formula divides by zero; a slope that only touches zero; a root exactly
at an end. Str 4 promises no not-a-number comes out, so each needs a stated result. Decision
13 bars judging by tolerance, yet whether a cut exists is judged on rounded doubles here; the
brief should say the curve allowance must cover a cut that rounding hid.

**2.5. A slant at the edge.** Apt 8: (1, 0, 1.1460 x 10^11, 1) "rounds to 90,000,000,000" and
(1, 0, 1.1459 x 10^11, 1) "gives 89,999,999,999". Worked to 60 places, the true skews lie
0.0000368 and 0.0000068 of a nanodegree from the half. Trg 6 allows the arc tangent an error
of 2^-43 degree, 0.000114 of a nanodegree. Both cases are inside it: an arc tangent that
meets Trg 6 may give either answer. So I9's "one fixed result" for an extreme skew rests on a
method the brief does not hold. Decision 13 says the arc tangent's bound "judges" nothing;
here it decides between a stored skew and a refusal. Choose cases well clear of the half, or
tighten the bound.

**2.6. `matrix_range` refuses ordinary matrices.** Apt 2: an entry "not zero and below 2^-64
in size" is refused, as "too large or too small to be any stored ratio" (3.10). An entry is
a ratio times a cosine, not a ratio. 2^-64 is 5.42 x 10^-20. The machine cosine of a quarter
turn is 6.12 x 10^-17, so the commonest turned matrix in any file, times a scale below about
1/1,130, is refused: at 1/1,200 the entry is 5.10 x 10^-20. Mat 2's own output is refused as
well: ratio 1/2^40 at 89,999,999,999 nanodegrees gives a = 1.59 x 10^-23; second ratio 2^40
with a skew of 89,999,999,999 gives c = 6.3 x 10^22, above 2^64 (Mat 4 allows entries to
2^110). Of 1,500 fixed-seed sixes with a small first ratio and an angle within 100
nanodegrees of a quarter turn, 1,480 were refused. So Apt 6's "Every six Document can store
gives, by Mat 2 and then Apt 3, an angle and a skew that round back" is false, and X10's
round trip depends on its seeds. Decision 9 states no cost for these two limits.

**2.7. The second scale near the edge.** Apt 6: the second scale came back "within 5 parts in
10^13". With skews within 100 nanodegrees of a quarter turn it came back within 5.9 parts in
10^6 (1,500 fixed-seed sixes; all angles and skews still rounded back). No limit is stated
for it, and I8's check of where points land will see it.

**2.8. The largest length, with an origin.** Wlk 9: the point (2^53 - 1, 2^53 - 1) turned 45
degrees "has ly above 2^53 - 1 and is refused". ly is 1.27 x 10^16. With a top offset of
-5 x 10^15 the place is 7.7 x 10^15 and fits a length. The brief refuses it; N7 as ruled does
not (3.1). The worked case should state its offsets.

**2.9. Where the exact working does not fit.** Wlk 2: "For nearest, Chi 12's fallback applies
as it stands." By N7 that rounds at a middle level and carries on exactly. Box 2 on the same
chain goes by Wlk 3 and bounds the true place. A point rounded half a child step low at a
middle level and then scaled up by 1,000 is placed 500 steps from the true place. Box 4's
second promise ("Every point Wlk 4 places for that object by that chain lies inside it") then
fails. No result is stated for it.

**2.10. Stated, and nothing to add.** A scale of zero (Six 2, Apt 2). Not-a-number and an
infinity coming in (Apt 1). An angle at a quarter turn (Trg 2, Mat 3). The largest slant
number (Trg 4, Mat 4). A corner radius above half the side (Crv 6).

## 3. Contradictions

### Between the brief and the guide

**3.1. N3 and N7 as ruled: round first, add the origin after, and the rounded distance need
not be a count.** Wlk 4: "rounding lx and ly to nearest, each by Dbl 4, and then adding the
top level's offsets as whole numbers". Box 2 the same. Dbl 4 passes "the bits, the ratio 1/1
of the grid landed on, a direction and a cause" and takes back `length_range`. Box 7: "An edge
outside the range of a length is refused". Section 8 admits it: "a local distance out of range
is refused even where its sum would fit". The guide (N7): "A rounded distance need not itself
be a count; the place, once its origin is added, must be." Touches Dbl 4, Wlk 1, Wlk 4, Wlk
9, Box 2, Box 7, Bak 2, Bak 3 and the table of section 2. The call to Numbers must carry the
origin, or take back something that is not yet a length.

**3.2. What is ruled.** The brief's head: "Only Numbers decisions 9, 14 and 17 are ruled". The
gaps file says the same. The guide's first lines: on 2026-12-10 the owner "ruled on every
decision of the Numbers brief (draft 3)". Section 2's table "Rests on (unruled)" is stale in
at least these rows: lengths within 2^53 - 1 (N1); halves away and local first (N3); a flip
is a ratio (N6); angle and skew ranges (N5); marks (N3); the origin's sum (N7). Decision 2
still offers "two mirror marks in place of a ratio below zero"; N6 has ruled that out. It
also lists "a positive angle turns the first axis toward the second" as unruled; N6 rules it.
Decision 6's other choice, "Numbers hands out the double nearest a ratio", is closed by G1 as
ruled: "no double enters the part".

**3.3. N7 as ruled, down and up.** Wlk 2: "For down or up, where Numbers refuses with
`unrounded_range`, the chain is walked by Wlk 3 instead". N7: where the working does not fit,
"the point is rounded at that level ... A point asked for down or up is then rounded so that
the result stays on the side asked for; it is a bound". By the guide Numbers gives a bound
and does not refuse. If the brief wants doubles there for a tighter box, it must say it sets
N7's bound aside and why.

**3.4. N7 and a ruled Numbers decision.** N7: "Nesting deeper than two levels is first proved
at step 9." Decision 1 builds the walk for chains of any length at step 7 and Wlk 5 tests one
to four levels. The brief says the Numbers brief "gives placement work" the walk "at step 9
(Chi 8, its decision 11)". By the guide that decision is ruled. Decision 1 therefore asks the
owner to change a ruling and a line of N7, and should say so in those words.

**3.5. N3's fixed list of causes.** N3: the cause "is one of a fixed list kept in Numbers".
Decision 14: "Numbers gains two causes, `outer_box` and `bake`". That changes a part built at
step 1 and a published list (standard, section 9). The brief should say whether the two
exist already under the ruling of Numbers decision 5, or ask for the change by name.

**3.6. N6 and T7 against the working on an upright chain.** N6: right angles, half turns and
flips "are worked in whole numbers and are exact". Crv 3: "on every chain, upright or not, the
cut pieces are worked in doubles from control points walked by Wlk 3". Wlk 2 sends an upright
chain to Wlk 3 for down and up when the working does not fit. And an upright level inside a
chain with one turned level is worked in doubles (decision 1 says so). The gaps file's new
words for T7 (gap 1: "Where every level is a quarter turn with no skew, the box is worked in
whole numbers and is exact") are untrue for a curve and for the fallback.

**3.7. T5.** T5: a baking is "worked in strict doubles, rounded once". Bak 1: on an upright
chain no double is used, and "Chi 12 may add its own `working_limit` rounding", a second
rounding. Gap 11 offers new words for the side-of-edge test only. The gaps file needs a line
for T5 on both points.

**3.8. I8 and Mat 5.** Mat 5: "a matrix sent on a double point" is "added with [its] first
caller, at step 13 or 15". I8 has the importer compare "where points land" at step 12, which
sends the source's matrix on a point. Apt 9 gives the importer Wlk 4 for the rebuilt six and
nothing for the source's side. Either the importer does that arithmetic itself, a second
working for one question, which Mat 5 exists to prevent, or Mat 5's step is 12.

**3.9. Section 2 of the guide.** "Level: one child page set in its parent, with its scale ratio
and its origin." The brief widens the word to "one object's six together with the grid inside
it and the grid outside it". N7 as ruled uses the narrow sense. "Upright" is in the guide's
"Outer box: the smallest upright rectangle"; the brief gives it a second sense, a level at a
whole count of quarter turns. Decision 15 should name both as changes to ruled words.

### Within the brief

**3.10. Decision 7 against itself.** "Where the working was exact the allowance is exactly
zero." Its own cost: a box at 30 degrees whose true low edge is exactly -50, worked exactly
(the sine is exactly 1/2), gets -51 because the allowance is not zero. What holds is the other
way round, as Wlk 5 has it: where the allowance is zero the working was exact.

**3.11. Decision 10's cost against Bak 3.** Decision 10: "until step 12 a group that was
stretched unevenly or slanted, with a turned or slanted member, cannot be dissolved". Bak 3:
exact in two cases, and "Any other pair is `join_not_exact`". A group stretched 2/1 and 1/1
and turned 15 degrees, holding a plain frame (ratios 1/1, no turn), fits neither case and is
refused. That join is exact: the member takes the group's ratios, angle and skew. So is any
outer six with an inner six that has no turn, no skew and ratios of one size. So is an outer
six with no skew and an inner quarter turn (the ratios swap, as in Bak 3's second case). The
brief refuses three exact families, and the cost told to the owner is smaller than the cost.

**3.12. Box 4 against Crv 3 and Bak 2.** Box 4: "Every point Wlk 4 places for that object by
that chain lies inside it." Bak 2 places control points by Wlk 4. Crv 3's box is "the box of
the true curve, not of its control points". Crv 4's own cubic, turned 30 degrees, has the box
-16, 0, 87, 96 and a control point placed at (-50, 87).

**3.13. A fault that is also the design.** Section 6, X6: "N6: walk an upright chain in
doubles" is a fault the tests must catch. Wlk 2's fallback and Crv 3 walk an upright chain in
doubles on purpose (3.6). The fault needs narrowing to a point on a chain whose working fits.

**3.14. "No method to number."** Decision 3: "a faster working later changes no box and no
baked point, so the method needs no version number". Section 4, question 4: "Under decision 3
it does not depend on the program's version." Section 5, L108: "decision 3 leaves no method
to number". But decision 4 fixes a method for the arc tangent and calls it published; Wlk 3's
order and constants are a method; section 8 says a larger constant would move "an edge ... by
one step"; and Crv 3 leaves a method to the plan. A kept box depends on all of these. The
gaps file repeats the claim (gap 4: "Under (a) there is no method to change").

**3.15. Decision 11, "in full".** "Step 7 builds one kind in full: flattening a transform".
Bak 2 answers `kind_not_built` for an ellipse and a corner radius, and Bak 3 refuses joins
until step 12. A turned group that holds an ellipse cannot be flattened into points.

**3.16. One name, two owners.** 3.10 lists `not_finite` as shape work's own (Apt 1). Dbl 4
lists `not_finite` among refusals that "come back as Numbers gives them". With one error type
per crate (H7), which is handed back from Apt 1?

**3.17. Rules cited that do not say it.** X6: "G1: hand out minus zero in a matrix entry"; G1
says nothing of minus zero (the statement is Str 4, under F3). "T6: change the path that was
handed in"; T6 is about a record keeping earlier values. X4 wants each case to name the rule
it proves.

### Between the brief and its gaps file

**3.18.** Gap 1's new words for T7 against Crv 3 and Wlk 2: see 3.6.

**3.19.** Gap 7's new words for I9 name a flat matrix and a skew that rounds to a quarter turn.
The brief has two more fixed results for one matrix, `matrix_range` and `not_finite`.

**3.20.** "Smaller points" and Dbl 1 disagree on where the cast is allowed: see 1.3.

## 4. Worked numbers

All recomputed with `python -I`. Doubles follow the brief's stated order of operations and
are compared as bit patterns (`struct.pack`). **No bit pattern and no whole number differed.**

**4.1. Sine and cosine: checked, all agree.** Each was worked two ways of my own: a 420-bit
whole-number series (Machin's pi, Taylor's series, the angle folded into the first eighth of
a turn in whole numbers), and Python's `decimal` at 70 places with its own pi. Both were
rounded to the nearest double and both gave the brief's bits for all fourteen:
- 15 degrees: sine 0x3FD0907DC1930690, cosine 0x3FEEE8DD4748BF15.
- 30 degrees: sine 0x3FE0000000000000, cosine 0x3FEBB67AE8584CAA.
- 45 degrees: both 0x3FE6A09E667F3BCD.
- 10 degrees: sine 0x3FC63A1A7E0B738A, cosine 0x3FEF838B8C811C17.
- 1 nanodegree: sine 0x3DB330AA445BE653, cosine 0x3FF0000000000000.
- 603 nanodegrees: cosine exactly 1. 604: 0x3FEFFFFFFFFFFFFF. Every angle from 0 to 603
  was run and gave exactly 1.
- 89,999,999,999: sine exactly 1, cosine 0x3DB330AA445BE653.
Trg 2's identities held as equal bits on 1,440 angles (every whole degree, one nanodegree
each side, and one odd offset). Not checked: any angle not listed here.

**4.2. Other bit patterns: all agree.** Slant number at 10 degrees 0x3FC691E1EBC5CBBD; the
largest 0x422AAE306D722A26 (57,295,779,513.08); root of 2; 1/2; 2/3; 1/1 with child steps
inside 0x3F50624DD2F1A9FC; the double nearest a third. Mat 3: both sets of four entries; the
half turn; the stored mirror; the minus zero before step 4. Wlk 7's lx 0x4336A09E667F3BCC
and allowance 34.83. Apt 7's 0x3FF8000000000000 and 0x3FE5555555555555.

**4.3. Whole numbers and fractions: all agree.** Decision 1's two boxes. Wlk 8 (corners,
extents, losses). Wlk 9 (lx, ly, 1,168 and 1,186, both lost fractions). Box 6, all four
cases; the shortfall of 6.09 x 10^-10; the allowance 0.0151. Crv 4 (75; -15.032, 86.603,
95.096; the curve with no zero slope). Crv 5's ellipse. The quarter circle of L118
(0.00027253; 83.07 units; 3,924 units; 27.25 micrometres). The session: all three boxes,
15,772,830 by 18,251,510, the walked offsets, both losses, the new offsets, and the box after
dissolving. Apt 7's seven matrices and Apt 8's two flat ones (the machine's arc tangent stood
in for Verity's; none of these is near a half).

**4.4. Loose figures that did not come out the same.** None is a bit pattern.
- Wlk 7: the allowance "reaches a hundredth of a unit about 9 km out". Turned 30 degrees it
  reaches 0.01 at 18 km along an axis and at 13 km along the diagonal (9.2 km each way).
- Decision 7: a box may miss "by the working's error, about 10^-9 of a unit on an A4 page".
  The largest true error at an A4 corner over 2,000 angles was 1.06 x 10^-8.
- Wlk 5: "the largest true error was 0.0944 of the allowance". Found: 0.7243 (section 5).
- Apt 6: second scale "within 5 parts in 10^13". Found: 5.9 parts in 10^6 (2.7).
- Apt 6: first scale "within 2.8 parts in 2^53". Found: 3.30 over sixes with large ratios.

**4.5. Could not be recomputed.** The counts from the brief's own samples: 15,573 of 20,000
(Trg 3; my draw from the same seed gave 15,528, and the brief does not say how its angles were
drawn); 366 zero allowances of 6,000 (Wlk 5); the 1,500 sixes of Apt 6. The brief should say
how a sample is drawn if a count from it is to be checked. Apt 8's two near-edge slants could
be worked only as true values (2.5).

## 5. The allowance: an attempt to break it

**5.1. What was run.** `break_allowance.py` works Wlk 3 exactly as written and, beside it, the
true place in exact fractions with sine and cosine good to 400 bits. It counts a break when
the true place differs from lx or ly by more than E, or lies outside lx - E to lx + E as
Box 2 forms them. Five runs, 42,000 chains, plus 6,000 aimed single levels:
- 6,000 ordinary chains of one to four levels.
- 12,000 ordinary chains where three offsets in ten are chosen to cancel the point.
- 12,000 with ratios near 2^63, both changes of grid, slants within 2,000 nanodegrees of a
  quarter turn, angles one nanodegree from each eighth of a turn, and angle equal to skew.
- 6,000 of up to twelve levels, six offsets in ten cancelling.
- 6,000 of two levels where the first offset always cancels the point.
- 6,000 single levels with the skew within 50 nanodegrees of a quarter turn and the angle
  within 2 of the skew, where entry c is a difference of two nearly equal numbers.

**5.2. What was found: no break.** In no chain did the true place fall outside the allowance.
One chain in the long run was refused as `walk_range`. E was exactly zero 26 times and the
working was exact each time.

**5.3. The head-room is not what Wlk 5 says.** Wlk 5: the tally of roundings "comes to 14 ...
so the rest is head-room", and the largest true error was 0.0944 of the allowance. The second
run found 0.7243, with ordinary sixes. The chain (`worst_case.py`): a level adds offsets near
57,000,000, and step 6 catches the addition's error exactly, 3.7 x 10^-9; the next level is a
whole move whose offsets cancel the point, so w is zero; the top level then multiplies that
caught error by g. There the bound is tight by design: the error is exact, and g is a sum of
sizes where the truth is a sum with signs. The ratio can come close to 1. It stays under 1
only by the small terms 2^-48 x (m1 + m2) and 1 + 2^-50. A written bound must treat this path
by itself; the "14 of 32" argument does not reach it.

**5.4. E can overflow.** See 2.1: fifteen magnifying levels after a point that lands on zero
make E infinite. The box is then refused, not wrong, so "the box holds the object" is not
broken; "always finite" is.

**5.5. What the search could not reach.** The allowances of Crv 3, Crv 5 and Crv 6 are not in
the brief, so no curve's box could be tried. Numbers' own rounding was taken as exact. The
search is a sample and proves nothing (X8); it only failed to find a break.

**5.6. Where the promise fails without any arithmetic fault.** A placed point can lie outside
the box (2.9, 3.12), and a point's box is not a point (2.2). Neither is a fault of Wlk 3.

## 6. The proofs it owes

**6.1. The sine, for every angle.** Decision 3 claims the nearest double "for every whole
number of nanodegrees". Trg 7's saved bits are every whole degree, sixteen angles beside the
eighths, 1 to 1,000 nanodegrees and 10,000 drawn angles: about 11,400 of 360,000,000,000. A
working that is one double out at one angle in a million passes. Section 6 says "there the
proof is the definition (decision 3)"; a definition does not show that a build meets it.
Section 8 says "No angle is shown to round wrongly, and none is shown not to". The brief
should name the proof it will accept. Two would do: a working that widens its own precision
until the rounding is decided, with its error bound written out (it always ends, because no
true value is half way); or one full run over every angle, kept with its program. Trg 1's
"nowhere is it half way between two doubles" is true (the only rational sines of rational
angles are 0, 1/2 and 1 and their negatives), but the brief gives no reason; X8 asks for one.

**6.2. The square root's case passes a wrong root.** Trg 5: "the root's square and its two
neighbours' squares stand on the right sides of the input". That shows the root is within one
double of the truth, not that it is the nearest. A root rounded always down passes. The case
must test the two half-way points between the root and its neighbours.

**6.3. The saved bits miss operations.** Section 6, X11: the bits cover "sine, cosine, slant
number, arc tangent, the four entries of Mat 2, and lx, ly and E of Wlk 3", and decision 5
says "every operation that hands back a double". Missing: Apt 3's unrounded six; the ratio
doubles of Dbl 2 and Dbl 3; the candidates of Box 2; every working of Crv 3, Crv 5 and Crv 6.
A fused multiply-add in Apt 3's step 3, or a ratio divided by (bottom x 1,000) in one step,
passes both builds.

**6.4. What the second build can catch.** Str 6's second build is "fully optimised with every
instruction of the test machine's processor allowed". As far as I know the language's
compiler never merges a multiply and an add unless told to, whatever the processor offers, so
the second build will not differ on that account and cannot fail for it. The lint and the
saved bits carry that proof. The brief should say what fault the second build is there to
catch, or X6's "make the second build differ ... in one entry's last bit" is a fault only a
hand can plant.

**6.5. The round trip checks half of the six.** X10: "Mat 2 then Apt 3 then the nearest
nanodegree gives back the angle and the skew". The two scales are not compared, so a wrong
second scale passes (only Apt 7's seven matrices guard it). And the case fails or passes by
its seeds (2.6).

**6.6. "Every" and "never" on a sample (X8).**
- Apt 6: "Every six Document can store gives ... an angle and a skew that round back", on
  1,500 sixes. It is false as written (2.6).
- Box 4: "The true object lies inside the box", on 6,000 chains. The brief says so and owes
  the bound; but decision 7 goes to the owner before the bound exists, and section 8 says the
  constants may change. He should be told he is ruling on a formula that may move.
- Wlk 6: "always finite" (2.1). Str 4: "never come out" (2.1).
- Apt 3: "always above zero" (1.7).

**6.7. A repetition that cannot fail.** X10: "A box worked 1,000 times gives the same four
numbers." X6 plants "T2: keep a box from an earlier call". A kept box for the same inputs is
the same four numbers, so this case cannot catch that fault. The inputs must change between
calls.

**6.8. Faults with no test named.** X6's list is "a minimum", but nothing is planted for:
Dbl 2 and Dbl 3's order; Wlk 6; the error-free sum of step 6 (drop it, and only the tight
path of 5.3 would show); Trg 6's folding; Bak 3's signs for an outer mirror; halves away
from zero in Wlk 4.

## 7. The decisions list

**7.1. Decision 1.** Not rulable as a fresh choice: it overturns ruled Numbers decision 11 and
a line of N7 (3.4) and does not say so. Its cost is otherwise plain.

**7.2. Decision 2.** Not this brief's decision. It restates the Document brief's proposals,
and two of its parts are already ruled by N6 (3.2). It should be a line in "rests on".

**7.3. Decision 3.** Rulable. The cost leaves out the hard part: how "no angle is rounded
wrongly" is shown (6.1), and what the long working costs the Quick gate (B3).

**7.4. Decision 4.** Three rulings in one item (slant number, square root, arc tangent). The
arc tangent's bound has a cost not stated: it decides refusals at the edge (2.5).

**7.5. Decision 5.** Two rulings (the list; the proof). Rulable.

**7.6. Decision 6.** Its other choice is closed by G1 as ruled (3.2).

**7.7. Decision 7.** The owner cannot weigh it from what is written. Not said: a point's box
is one or two steps wide (2.2); every edge that is truly whole on a turned chain moves out,
not only at 30 degrees; the formula is unproved and may change (6.6). Choice (b) is called
"more code for the same promise", but it changes answers (-50 for -51).

**7.8. Decision 8.** Three rulings (no paint; a group's box; the level named). One other
choice is given, for paint only.

**7.9. Decision 9.** Six rulings (the order; the mirror; flat; range; the skew; who rounds).
The two limits of `matrix_range` have no cost and no other choice (2.6).

**7.10. Decision 10.** The cost is understated (3.11).

**7.11. Decision 11.** Two rulings. "In full" is not (3.15).

**7.12. Decision 12.** No other choice is given. It binds nothing at step 7, so it could wait
for the brief that builds a combining. Its words do not match Bak 8: the decision promises
"no crossing that was not there"; Bak 8 promises no two edges "cross or overlap unless their
true edges did". Snap rounding, the method named, can bring two close edges onto one line, so
it keeps the first promise and not the second.

**7.13. Decision 13.** Says it offers no other choice; fair. But "Three stated bounds exist
and none of them judges" is not so: the arc tangent's bound decides a refusal (2.5), and
2^-64, 2^64, 2^-512 and 2^512 are four more stated bounds.

**7.14. Decision 14.** Five rulings (points in a path; no limit on a chain; `walk_range`; two
causes; the refusal names). Only the causes have another choice. The causes change ruled
Numbers (3.5).

**7.15. Decision 15.** Widens "level" and re-uses "upright", both words of the ruled guide
(3.9), without saying so.

**7.16. Pairs that cannot both be ruled as recommended.**
- 7 and 14: "no limit of length" for a chain, and a walk whose results are "always finite"
  (2.1).
- 3 with 4 and 7: decision 3's reason is that no method needs a version; 4 fixes a published
  method and 7 fixes a formula that may change (3.14).
- 9 with Apt 6 and X10: the limits of `matrix_range`, and the promise that every stored six
  comes back (2.6).
- 1 with section 6: an upright chain is exact, and walking one in doubles is both a planted
  fault and the stated fallback (3.13).
- 10 with Bak 3: the cost as told, and the refusals as written (3.11).
- 12 with Bak 8: "no crossing" and "no crossing or overlap" (7.12).
- 1 with ruled Numbers decision 11 and N7 (3.4); 6's other choice with G1 (3.2); 14 with N3's
  fixed list (3.5). These are a decision against the guide, not against another decision.

## Sections that gave nothing to report

- **Mat 2 (building a matrix).** Every product and sum is bracketed; multiplication and
  addition of two doubles do not depend on which operand comes first. Both worked cases came
  out bit for bit. It is the order decision 2 names: scale, slant, turn.
- **Apt 3 as the reverse of Mat 2.** Worked by hand: n is f1 x f2 x the slant number and t is
  f1 x f2, so steps 1 to 5 give back the six, mirror included. The only doubts are at the edge
  (1.7, 2.5, 2.6).
- **Wlk 3's order of operations.** Fully bracketed; the error-free sum is the standard one and
  is written out. Run as written, it gave every worked number.
- **Trg 1 to Trg 4.** Nothing beyond 6.1.
- **Bak 3's two cases.** The algebra is right, the outer mirror's signs included.
- **Bak 2's bound** ("within half a step, plus the allowance ... and so does every point of
  the curve"). True: a curve's point is a weighted mean of its control points.
- **Crv 6's four circles.** True: together they reach every edge the rounded shape reaches.
- **Bak 8's 128 bits.** A product of two differences is below 2^108, and their difference
  below 2^109.
- **Str 2, Str 3.** Clear apart from 1.2.
- **Section 4, the four questions (A6).** Answered; only question 4's last line is in doubt
  (3.14).
- **Section 5, the look-backs.** Cannot be judged blind.
- **Section 7, left out on purpose.** Clear.
- **The gaps file, gaps 3, 5, 6, 9, 10, 12, 13, 14, 15.** Each agrees with the brief.
