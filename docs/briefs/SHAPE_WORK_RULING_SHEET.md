# Shape work: the ruling sheet

**Written 2026-12-19 by the brief writer, on the lead's order; checked against the code the same
day by a role that may read it. A checklist only; the brief governs. Every row is checked; one,
5c, could not be settled from the code, and the rest are ready to rule on.**

**The count, from the code.** 58 rows. 12 are built as the brief proposes, and can stand.
14 are built differently from the brief. 8 are in the code with no decision in the brief.
4 conflict with a rule already ruled. 19 are not built. 1 (5c) could not be settled.

The owner said on 2026-12-19 "yes, start on the checked rules and the three ruling sheets".
`SHAPE_WORK_BRIEF.md` (draft 3, 2026-12-10) is still proposed and unruled, yet the
`crates/shapes` crate was built from it. This sheet puts the brief's decisions on one page so he
can rule in a line, such as "Yes to all but 4a and 9b". The reasons and the costs are in the
brief's section 1, under the same numbers.

**How the code was checked.** The brief writer may not read the builder's code (roster, section
3), so the brief writer left the code column reading "Not checked". A role that may read the code
then read every file of `crates/shapes/src` and `crates/shapes/tests`, with the parts of
`crates/numbers`, `crates/placement`, `crates/door` and `xtask` that bear on them. Nothing was
run: each value below was read from the code or its tests, or traced by hand where it says so.
File and line are in the checked branch, the same code as `main` at c3cf41d. Each row now has a
group: **1** built as the brief proposes; **2** built differently; **3** in the code with no
decision in the brief; **4** against a rule already ruled; or **not built**.

**What the code is, in short.** On a chain that is not upright the crate does not use the brief's
walk in doubles with an allowance (Wlk 3). It works with pairs of doubles that hold the true value
between them, each step widened outward by one double, and then rounds the two ends. Where the two
ends round to different whole numbers, placing a point is refused as uncertain. Boxes round the
low end down and the high end up, so they are never refused that way. Taking a matrix apart,
joining, baking, the door's requests and the refusal list of 3.11 are not built. The crate also
holds things the brief does not: text-wrap obstacles and strips, a fill rule, and a reverse from
a page point to a local point.

## 1. Where a later ruling bears on the brief

Both come from the documents alone. N6 was extended on 2026-12-19, nine days after draft 3.

| # | The point | The brief says | The ruled rule says | Recommended | The other choice | A change would touch | In the code today | Matches the brief? | Group |
|---|---|---|---|---|---|---|---|---|---|
| 7 | Is a box edge exact at a turn of 30 degrees? | Every edge on a turned chain is moved outward by the allowance. A 200 by 100 box turned 30 degrees has a true low edge of exactly -50, and its box says -51 (decision 7, cost i; Box 6) | N6: at an odd multiple of exactly 30 degrees the sine or the cosine is exactly a half, and at a skew of exactly 45 degrees the tangent is exactly one. It does not say whether a box edge must then be exact | He says whether the ruling reaches box edges. If it does: exact at those angles, the allowance everywhere else, which is the brief's other choice (b) for those angles | The allowance everywhere, as the brief has it; or no allowance at all, the brief's other choice (a) | Every box on a turned chain. The worked boxes of Box 5, Box 6, Crv 4 to Crv 6 and step 1 of the session; the saved bits of Box 2. Cost (iii) still holds: the formula is tested, not proved, and may move | No allowance is built. Each step works on a pair of doubles that holds the true value, widened by one double where a step is not exact (`interval.rs`, 1 to 3, 92 to 117). The sine of 30 degrees is set to exactly a half (`interval.rs`, 203 to 209) and the slant of 45 degrees to exactly one (219 to 226). A box edge is the low end rounded down or the high end rounded up (`bounds.rs`, 49 to 57; `interval.rs`, 139 to 145). Traced by hand (section 6), the 200 by 100 box at 30 degrees is -50, 0, 174, 187; the point (100, 0) at 30 degrees gives 86, 50, 87, 50, not Box 5's 86, 49, 87, 51 | Differs. The code already gives -50, which is the brief's other choice (b) at that angle. It is exact wherever its working is exact, not only at 30 and 45 degrees | 2 |
| U | May a turned point be refused as uncertain? | No. A turned point is always placed: rounded to nearest, with its allowance reported (Wlk 4). The list of refusals (3.11) has eight names, and none is for an uncertain result | N6: a result that is exactly a half "is not refused as uncertain". So the guide now speaks of a refusal the brief does not have | One placing that never refuses, as the brief has. A baking and a dissolving place points, and a refusal there would stop an ordinary edit over a difference no larger than the allowance | Two ways to place: one that refuses when the nearest whole number cannot be shown, and one that never does (see A in section 2) | A ninth published name in 3.11, with its sentence; what the door does with it (Dor 4); Bak 2's promise; step 2 of the session | Yes, it may. `Failure::Uncertain` (`transform.rs`, 41 and 42) is raised when the two ends of a pair round to different whole numbers (`interval.rs`, 146 to 154). Three public operations can return it: `Chain::place`, `Chain::inverse_candidate` and `place_across` (section 6). At the 30 and 45 degree family a half is exact and rounds away from zero (`tests/cases/exact_angles.rs`). Elsewhere a true half can still be refused: ratio 7/6, skew of one nanodegree, the point (3, 0), whose true place is exactly 3.5 | Differs. The brief has no such refusal | 2 |

## 2. Reports about the code, now checked

The lead's order listed these and asked that each be checked in the code first. The brief writer
could not; the checker has. The third column says what the code does. Where the report was wrong
or only half right, that column says so and the group follows the code.

| # | Reported in the order (file, about line) | Checked in the code, file and line | What the brief or a ruled rule says | Group | Recommended; and what a change would touch |
|---|---|---|---|---|---|
| A | Two ways to place a turned point. `place` refuses with `Uncertain`. `place_enclosed` never refuses and hands back a midpoint and a margin (`transform.rs`, 118 to 147) | Confirmed. `place` is at `transform.rs`, 114 to 127, and refuses with `Uncertain` through `interval.rs`, 152. `place_enclosed` is at 129 to 147. It is private to the crate, and its only caller is the text-wrap obstacle (`obstacle.rs`, 41). It hands back a point, a margin in whole steps and a flag that says whether the exact walk had to round part way | Wlk 4 has one placing, which always rounds. 3.11 has no such name. "Margin" and "midpoint" are not words of the brief or of guide section 2 (H10) | 3 | Row U of section 1 decides it |
| B | The never-refusing way halves with `div_euclid(2)`, which sends an exact half toward minus infinity (`transform.rs`, 172) | Confirmed, at `transform.rs`, 172. It is reached only when the two ends of a pair round to different whole numbers. Then the low end is rounded down to lo, the high end up to hi, and the point is (lo + hi) halved toward minus infinity. Worked with ratio 7/6, skew one nanodegree: the point (3, 0) has the true place 3.5; lo is 3, hi is 4, and it is placed at 3, where N3 gives 4. The point (-3, 0) has -3.5; lo -4, hi -3, placed at -4, as N3 gives. The margin is 1 in both, so the obstacle's padding still covers the true place. No outside caller sees the point; it moves the outline that text wraps round | N3, ruled: nearest sends an exact half away from zero, and every rounding is named | 4 | Follow N3, so a flipped object stays an exact mirror. The two differ only where the number halved is odd and above zero; there the result rises by one step. Touches the pinned values of that way of placing |
| C | A result that is certain still reports a margin of 1; only the upright path reports 0 (`transform.rs`, 167) | Confirmed. On a turned chain the margin is 1 whenever both ends round alike, even when the pair is one exact double (`transform.rs`, 166 to 168). On an upright chain it is 0 only when neither top rounding lost anything (141 to 144). The margin is private to the crate; it goes into an obstacle's padding (`obstacle.rs`, 45 and 97) and to no caller | Wlk 4 and Dor 5: a caller is told whether the allowance was zero. Wlk 5: zero means every operation was exact | 3 | Keep one meaning for zero: worked exactly. A margin counted in whole steps is a new thing and needs a word in section 2 first. Touches only the padding of text-wrap obstacles: the door does not use shape work and has no `allowance` line (corrected by the checker) |
| D | Child steps are made into a `Length` by their raw count (`grids.rs`, 28) | Confirmed, at `grids.rs`, 25 to 30. It is used only on a chain that is not upright: the start point and each child-grid offset become lengths (195 and 199), the walk runs on lengths, and the place is made child steps again by its count (201 to 205). So a place out of range on the child grid is refused as a length's, `length_range`. The upright path keeps the two types apart (56 to 114) | N7, ruled: a count of child steps is its own type and is never mixed with a length. H5: every conversion is named and checked. Dbl 4 says the same | 4 | Keep the two types apart, and convert only by a named operation of Numbers. Touches the turned branch of `place_across` (`grids.rs`, 180 to 218) and its refusal names |
| E | The upright fallback always rounds to nearest, while the exact walk keeps the direction asked for (`grids.rs`, 99; `exact.rs`, 15 to 41) | The facts are right; the conflict is not there today. `place_across` takes no direction: it always asks for nearest (`grids.rs`, 167 and 258), so its fallback's nearest is the side asked for. Box edges go through `exact.rs` with down and up (`bounds.rs`, 63 to 66), and `exact.rs`, 15 to 41 keeps the side asked for through each quarter turn and flip. No box edge passes through `grids.rs` | N7, ruled: a point asked for down or up stays on the side asked for. Wlk 2 and Wlk 11 say so; Box 2 rounds a low edge down and a high edge up | 1 | Struck as a conflict. Let it stand. If `place_across` ever takes down or up, its fallback must keep the side, as `exact.rs` does |
| F | A corner radius that is too large is kept as stored and clipped only when drawn | Confirmed. `Rectangle::new` keeps any radius not below zero (`lib.rs`, 38 to 47). The crate draws nothing; the box clips the radius to half the width and half the height (`bounds.rs`, 89). On an upright chain the radius is not read and the box is the corners' box (`bounds.rs`, 80). The brief's worked box, 200 by 100 with radius 30 at 30 degrees, is pinned: -40, 10, 163, 176 (`tests/cases/placement.rs`, 122 to 126) | Crv 6: a corner radius is drawn no larger than half the smaller side, whatever is stored | 1 | Let it stand |
| G | A path is limited to 65,536 points | Confirmed (`path.rs`, 44 and 50 to 62). The start, every control point and every end count, and a path past the limit is refused as `TooManyPoints` (`lib.rs`, 26) when it is made | Decision 14a and Bak 10. It rests on Document's decision 23, a default not yet ruled | 1 | Let it stand; see 14a |
| H | A stroke's radius rounds up, and padding is a square | Confirmed. Half the stroke is rounded up by whole-number working, not by a named rounding (`obstacle.rs`, 91). The padding, half stroke plus gap plus margin, is added the same on all four sides (97, 103 to 112; comment at 67 to 69). It is used only by text-wrap obstacles; an outer box holds no stroke (`bounds.rs`, 34 to 40) | Decision 8a: a box holds geometry and nothing of its paint. Bak 6: outlining a stroke waits for paint, which is unruled. The brief says nothing of a stroke's radius or of padding | 3 | He rules 8a first. The outer box already holds no paint, so 8a is not touched; the stroke is read by obstacles alone. The unnamed rounding up may also bear on N3 |
| I | The edges of a strip are half-open, and a hit on the boundary beats the fill rule | Confirmed. A piece that only touches a strip's top or bottom is left out (`strip.rs`, 113), and runs that only touch are allowed (`obstacle.rs`, 153 and 165 to 167). A point on an edge is `Boundary` before the fill rule is asked (`strip.rs`, 240 to 267). The caller picks the fill rule, even-odd or non-zero (`strip.rs`, 10 to 23) | The brief has no strips. Bak 4 says the rule for what is inside a shape that crosses itself is still waited for. The text seam brief has a line's strip, and says a box that only touches is not in the way (its Roo 5) | 3 | It belongs on the sheet of the brief that owns strips; the lead says which. A fill rule in code runs ahead of Bak 4 |
| J | An unknown tag ends a compact path silently | The fact is right, but no input reaches it. `pieces` stops at a tag other than 1, 2 or 3 (`compact.rs`, 54 to 65). The tags are private, the only maker is `from_path`, which writes only 1, 2 or 3 (19 to 32, 68 to 83), and the form is never stored or read (comment at 6) | The brief has no compact form of a path. H7: errors are values. The standard, section 5: a function returns a value or an error, and does not carry on | 3 | A branch no input reaches is `working_fault` by ruled 14d; make that branch say so. No stored path is touched, since none is stored in that form (corrected by the checker) |
| K | A range cap of plus or minus 1e150 | Confirmed (`interval.rs`, 76 to 82). Every pair in the doubles working is checked against it: the matrix, a walked point, a box edge, a curve. Past it the refusal is `Failure::Range`. There is no `walk_range` and no `matrix_range` | Wlk 6 and decision 14a: `walk_range` at 2^512, about 1.3 x 10^154. Decision 9c: `matrix_range` at 2^255, about 5.8 x 10^76. Neither is 10^150 | 2 | The brief's powers of two, unless a reason for 10^150 is shown. Touches which inputs are refused near the limit, and Wlk 6's worked case |
| L | A curve budget of 96 and a depth of 16 | Confirmed (`bounds.rs`, 158 to 167). Each axis of each curved piece is cut in halves, at most 96 times and 16 deep. When either runs out the box takes that piece's whole control hull: a looser box, never a refusal (175 to 211). The strip query cuts curves 23 deep, with no budget (`bend.rs`, 73 and 89) | The brief has no budget and no depth. Crv 3 cuts a cubic at most twice. Bak 4 says a curve is never cut by a fixed count | 3 | He is told first what happens when the budget is spent: the code's answer is a looser box, not a refusal |

## 3. The open decisions

Every row is proposed in the brief. The last three columns are the checker's.

| # | Question | Recommended (the brief's proposal) | The other choice | A change would touch | In the code today, file and line | Matches the brief? | Group |
|---|---|---|---|---|---|---|---|
| 1b | Where does a chain with one level that is not upright turn to doubles? | The whole chain is walked in doubles | Exact work up to the first level that is not upright, doubles from there | Every place and box with a scale below a turned level, by about one part in 2^53; the saved bits of the walk. The other choice needs a new conversion, fraction to double | One level that is not upright sends the whole chain to doubles (`transform.rs`, 92 to 101; the same in `grids.rs`, 174 to 179) | Yes | 1 |
| 1c | How is the exact walk kept apart from the doubles? | One crate. The exact walk has files of its own that hold no double, the lint of H3 is set for them, and a test reads the files | A second crate for the exact walk | No result. The crate's layout, one lint set file by file, one test, and the parts table of guide section 9 | One crate. The lint bars double arithmetic in every file (`lib.rs`, 6) and lets it in `interval.rs` alone (5 to 12). `exact.rs` holds no double. But no test reads the files, and the choice of working is made in three places (`transform.rs`, 92 to 101; `grids.rs`, 174 to 179; `bounds.rs`, 80), each in a file that uses both sides | Differs in part: the lint is the other way round and stricter; the reading test and the one choosing file are missing | 2 |
| 2b | What does each of the four new roundings do? | Round as the ruled rounding does and count the loss; then add the origin; then check the range on the sum alone (Org 1 to Org 6) | For a skew alone, check the range before the origin is added | Four public operations of Numbers and Org 7's cases. Under the other choice a skew of 90 degrees with the origin -1 is refused, where the proposal hands it back | Not built in Numbers: its four roundings from a double take no origin (`crates/numbers/src/double.rs`, 32 to 120). Shape work adds the origin itself after the ruled rounding, for lengths only, and halves a distance from 2^53 to 2^54 so the sum can fit (`interval.rs`, 157 to 172). It keeps the result and drops the loss (row M) | Not built | Not built |
| 2c | Are all four built at step 7, though shape work calls two? | All four, as ruled | The two for an angle and a skew wait for their first caller | Two operations of Numbers that only cases call; the standard, section 9, deletes what nothing uses | None of the four is built (see 2b) | Not built | Not built |
| 3a | What fixes the sine and the cosine? | The double nearest the true value, for every whole nanodegree | A fixed written method, with its results saved | Every double that follows: matrices, walks, boxes and the saved bits. The Quick gate's time | A fixed method, close to the other choice: the angle is folded into the first eighth of a turn in whole numbers, then a series to the 25th power is summed in widened pairs, with a tail of 10^-28 added (`interval.rs`, 174 to 217, 319 to 321). The result is a pair that holds the true value, not one nearest double. Exact at 0, the quarter turns and the 30 degree family | Differs | 2 |
| 3b | What proof is accepted for "every angle"? | The working's own written error bound; the gate checks a list and a sample | As well: one run over all 45,000,000,001 angles of an eighth of a turn | No result. Hours of machine time, once, outside any gate | The gate checks a list and a sample of 10,000 angles against one saved check number (`strict_bits.rs`, 54 to 107), in the Deep gate (`xtask/src/proofs.rs`, 52 to 61). The written bound is one comment (`interval.rs`, 174 and 175). No run over every angle. Since the result is a pair, not a nearest double, "nearest" is not what is proved | Differs | 2 |
| 4a | How is the slant number found? | The sine divided by the cosine, one division | A tangent of Verity's own, nearest the true value | Two entries of every matrix with a skew, by about 3 parts in 2^53; the saved bits of Trg 4 and Mat 3; a third function to prove | One division of the two pairs, and exactly one at plus or minus 45 degrees (`interval.rs`, 219 to 233) | Yes, worked on pairs | 1 |
| 4b | Which square root? | The one IEEE 754 fixes | None offered | Nothing | The IEEE 754 root of the upper end, then one double up (`interval.rs`, 315) | Yes, rounded outward | 1 |
| 4c | What fixes the arc tangent? | Verity's own, by a method fixed in the plan, within 2^-43 of a degree | The double nearest the true value, as the sine | Which nanodegree an imported angle or skew rounds to when it lies that close to a half; at the edge of a skew, whether it is refused. The method becomes a published thing | Not built: the crate has no arc tangent | Not built | Not built |
| 5a | What does strict forbid? | The list of Str 1 to Str 5 | None offered | The crate's lint list | In part. The lint bars double arithmetic outside `interval.rs` (`lib.rs`, 6). Nothing bars by name a fused multiply-add, the machine's sine, 32-bit doubles or casts: the root `clippy.toml` bars only two unordered collections. The language's smaller-of-two and larger-of-two are not used (`interval.rs`, 24 to 29). Minus zero is not made zero (`strict_bits.rs`, 156). It also uses "next double up" and "next double down", which Str 1 does not list | Differs | 2 |
| 5b | How is strict proved? | A lint that bars each thing by name; saved bits for a fixed list of inputs; and a second, fully optimised build that must give the same saved bits | The two builds compared with each other only, as X11 reads today | A saved file no person can judge by eye (X7); X11's wording | A check number over the bits of a fixed list and a sample, saved in the test (`strict_bits.rs`, 66 to 85, 106, 146), not the bits themselves. The same tests run in a debug and a release build (`xtask/src/proofs.rs`, 52 to 61). No build is set free to use every instruction of the processor | Differs | 2 |
| 5c | What is X11's time in the Deep gate? | The builder measures it and brings it before X11 joins Deep | He sets a figure now | The Deep budget (B3) | X11 already runs in Deep, in both builds (`xtask/src/proofs.rs`, 52 to 61). No timing is in the code, and whether one was brought cannot be told from it | Could not determine | Not settled |
| 6 | How does a whole number become a double? | Two named conversions: a count, which is exact, and the top or bottom of a ratio, which rounds to nearest with halves to even | None offered | Every ratio's double (Dbl 2, Dbl 3) | A count is exact up to 2^53; above it, the pair is the two doubles either side, not one rounded to even (`interval.rs`, 48 to 63). A ratio is one exact division where its bottom is a power of two, else a widened division (64 to 75). For a change of grid the ratio is first multiplied by 1,000 in Numbers, then divided once (`grids.rs`, 180 to 196), where Dbl 3 asks for a second operation | Differs | 2 |
| 8a | Does an outer box hold paint? | No. The object's geometry only | Wait for paint to be ruled | The box of anything with a wide stroke, half of which lies outside; how close text flows | Geometry only (`bounds.rs`, 29 to 40). The stroke is read only by text-wrap obstacles (row H) | Yes | 1 |
| 8b | What is a group's box? | The box of everything its members hold, each point sent through the whole chain | The box of its members' boxes | Every turned group's box, which grows with each turned level under the other choice; step 1 of the session | Not built: a shape is a rectangle, an ellipse or a path, and nothing holds members (`lib.rs`, 62 to 73) | Not built | Not built |
| 8c | In which level is a box given? | The level the caller names | Always the page | What the box operation takes in; the door's `read-outer-box` | The caller builds the chain, so the box is on the outside of whatever top level the caller gives (`transform.rs`, 87 to 101). A box is always lengths (`bounds.rs`, 10 to 18): there is no box on the child grid | Yes, in effect | 1 |
| 8d | What is a child page's box under each setting? | Cutting off: the box of its own size. Not cutting off: its size and everything it holds | Its own size under both | Box 8's worked boxes. Under the other choice text may run under what is drawn past the edge | Not built: the crate has no child page | Not built | Not built |
| 9a | How is a matrix taken apart? | One fixed order of steps (Apt 3). A mirror is a first scale below zero. Doubles are handed back and nothing is rounded | None offered | The six of every imported matrix; Apt 7's values. Rests on Document's decisions 3 and 6 | Not built | Not built | Not built |
| 9b | When is a matrix flat? | When its two products, each rounded to a double, are equal | Compare the two products exactly | Which matrices are refused as `flat_matrix`. Under the other choice a second scale can come out zero | Not built | Not built | Not built |
| 9c | What range may an entry have? | Zero, or from 2^-255 up to 2^255 in size; outside is `matrix_range` | No limit, with entries scaled by powers of two first | The published name `matrix_range` and Apt 8's cases | Not built. The only range is row K's | Not built | Not built |
| 9d | In what order is the six rounded? | By the caller: offsets, scales, angle, skew. The first refusal met is the one handed back | None offered | Which refusal an importer sees when two apply | Not built | Not built | Not built |
| 10 | Which joins of two sixes are exact? | The three cases of Bak 3, worked in whole numbers. Any other join is `join_not_exact` until step 12 | None left: the ruling of question 12 took it | Which groups can be dissolved before step 12; step 4 of the session | Not built | Not built | Not built |
| 11a | What does a baking report, and who keeps it? | The new numbers, every loss or mark, and the widest gap. Shape work keeps none of it, and no record keeps it | None here: it is Record's decision 14c, not yet ruled | The door's lines (Dor 5) | Not built: no baking | Not built | Not built |
| 11b | What baking does step 7 build? | Flattening a transform, into points or a joined six. Nothing else | Build combining, offsetting and outlining a stroke now, on guessed rules | The size of step 7 | Not built: neither flattening is there | Not built | Not built |
| 12 | What must a baking that makes new points promise? | No crossing that was not there; a shared point is rounded once. It binds nothing at step 7 | Leave it to the brief that first builds a combining | Nothing at step 7 | Not built | Not built | Not built |
| 13 | May a tolerance decide whether two numbers are equal? | No. Every stated bound is listed in the decision | None offered | Nothing. A tolerance found in the code would be against it | None found: every comparison is exact (`interval.rs`, `strip.rs`, `bend.rs`). The code's own bounds are not on the brief's list: the range of 10^150 (row K), the series tail of 10^-28 (`interval.rs`, 319 to 321), the curve budget (row L) and the margin (row C). None decides an equality | Yes; the list needs the code's four bounds | 1 |
| 14a | What are the limits? | A path holds at most 65,536 points. A chain has no limit of length. A walk in doubles is `walk_range` outside 2^-512 to 2^512 | A limit on a chain's length | The published names `too_many_points` and `walk_range`. Rests on Document's decision 23 | The path limit as proposed (row G), and no limit on a chain's length. No `walk_range`: the range is 10^150, refused as `Failure::Range`, with no lower limit (row K) | Differs in the walk's range | 2 |
| 14b | What do `outer_box` and `bake` mean, and which cause wins? | Cau 1 to Cau 6 | Reuse `parent_grid` for both | The cause on every loss from a box or a baking; the one list in `ROUNDING_CAUSES.md` | Not built. Numbers' causes have no `outer_box` or `bake` (`crates/numbers/src/rounding.rs`, 33 to 45). Box edges and placed points are rounded with `parent_grid` (`interval.rs`, 160 to 163; `exact.rs`, 98 to 101), as the other choice has it. See section 4, row 14b | Not built | Not built |
| 14c | Are the eight refusal names of 3.11 published? | Yes | None offered | Once published, changing a name needs a ruling on compatibility (the standard, section 9) | One of the eight is there, as `TooManyPoints` when a path is made (`lib.rs`, 26). The other seven are not. The crate has public names of its own instead (row P) | Differs | 2 |
| 14d | What can be in the way, and what are the sentences? | A thing, an entry of a matrix, a limit, or nothing. First wordings are in 3.11 | His own words | Words only. No case checks them | Not built: no refusal carries what is in the way or a sentence. See section 4, row 14d | Not built | Not built |
| 15 | Which words? | Widen three ruled words: "level", "upright" and "origin" | New words: "stage", "square-on" and "base" | Guide section 2, `docs/WORDS.md`, and names in code and comments (H10) | The code uses the three widened words: `Level` (`transform.rs`, 17 to 31), "upright" (93; `grids.rs`, 116), `origin` (`transform.rs`, 104). It adds its own words: chain, placement, bounds, margin, enclosure | Yes | 1 |
| 16a | How is a curve's box worked? | By the formulas of Crv 3 to Crv 6, in doubles on every chain | The box of its control points: exact on an upright chain, and far too large | The box of every curve, ellipse and rounded rectangle. An edge that is truly whole may lie one step out, even upright | Doubles on every chain, as proposed (`bounds.rs`, 149 to 153). But a curve is cut in halves within a budget (row L), not by Crv 3's formulas. An ellipse is its centre plus the exact reach of a turned ellipse (`interval.rs`, 297 to 317), and gives Crv 5's and Crv 6's worked boxes (`tests/cases/placement.rs`, 121 to 126). Upright, an ellipse or rounded rectangle has its size's box (`bounds.rs`, 80) | Differs in method; same worked boxes for an ellipse and a rounded rectangle | 2 |
| 16b | What of arcs and splines? | Two assumed answers on how each runs. Their boxes and bakings are `kind_not_built` until step 12 | Build them now, on a stored form not yet ruled | From step 2 to step 12 such a curve has no box, nor has a group that holds it. Rests on Document's decision 32 | Not built: a piece is a line, a quadratic or a cubic (`path.rs`, 6 to 17), so no arc or spline can come in and no `kind_not_built` is needed | Not built, as proposed | Not built |
| D | What does the door gain at step 7? (Section 2, Dor 1 to Dor 6; the brief gives it no number) | One read, `read-outer-box`; two bakings, `bake-group` and `bake-curve`; one cause, `not_in_holder`; the value `shape-work` | None offered | Published requests and lines of the door | Not built: the door crate does not use shape work at all (no `verity_shapes` in `crates/door`) | Not built | Not built |

## 4. Ruled already, on 2026-12-10

By `BRIEFS_RULING_SHEET.md`, whose question numbers are given. These are not asked again. What
the brief adds to each is proposed, and has a row in section 3. The last two columns are the
checker's, and say whether the code keeps the ruling.

| # | Ruled | Question | Still open, in section 3 | In the code today | Group |
|---|---|---|---|---|---|
| 1a | Shape work builds the exact walk through nested levels and first proves it at step 7; placement work calls it | 1 | 1b, 1c | Built in shape work (`exact.rs`, 80 to 109), with the fallback, the losses handed on in order, and the origin added after rounding. Placement work does not call it yet; it uses only obstacles and strips (`crates/placement/src/lib.rs`, 8 and 9). A second exact walk for chains that change grid is in `grids.rs` (row N) | 1 |
| 2a | The four ruled roundings from a double stay as they are; four that take an origin are added at step 7 | 12 | 2b, 2c | The four ruled roundings are unchanged (`crates/numbers/src/double.rs`, 32 to 120). The four that take an origin are not added (row 2b) | Not built |
| 8d | Everything a child page holds is kept and placed; past its edge it is drawn, unless set to cut off | 9 | 8d, the box under each setting | Not built: the crate has no child page | Not built |
| 10 | The rounding of a double to a ratio is step 12's; nothing is added to Numbers for it before then | 12 | 10, the three exact cases | Kept: Numbers has no rounding of a double to a ratio | 1 |
| 14b | `outer_box` and `bake` are shape work's causes, built at step 7 | 11, 12 | 14b, what each means | Neither cause is built (`crates/numbers/src/rounding.rs`, 33 to 45). Boxes are built and their edges carry `parent_grid` (`interval.rs`, 160 to 163; `exact.rs`, 98 to 101) | 4 |
| 14d | A refusal carries the part, the fixed name, what is in the way and one sentence; a branch no input reaches is `working_fault` | 5, 6 | 14d, the words | No refusal of the crate carries the part, what is in the way or a sentence: each is a bare name (`lib.rs`, 18 to 27; `transform.rs`, 36 to 47; `strip.rs`, 34 to 43; `obstacle.rs`, 11 to 20). Branches no input reaches give `Failure::Range` (`bounds.rs`, 83 and 114; `grids.rs`, 151 and 278; `exact.rs`, 59) or Numbers' `working_fault` under Numbers' name (`grids.rs`, 84 and 111) | 4 |

## 5. Choices in the code that no row covered

Found by the checker. The recommendations are the checker's, for the lead to weigh.

| # | In the code today, file and line | What the brief or a ruled rule says | Group | Recommended; and what a change would touch |
|---|---|---|---|---|
| M | A turned chain hands back no losses. `Chain::place` gives the point alone, with no top roundings and no middle ones (`transform.rs`, 67 to 78 and 115 to 123), because the rounding drops the loss Numbers hands back (`interval.rs`, 169 to 171). A box hands back four numbers and no loss on any chain (`bounds.rs`, 10 to 18) | Section 2's table: placing a point and an outer box hand back whole numbers "with every loss". Wlk 4, Box 1. N3: a named rounding hands back what was lost | 2 | Hand on each loss as Numbers gives it. Touches `Placement` and `Bounds`, and every caller of them |
| N | Two exact walks. `exact.rs`, 80 to 109 walks a chain on one grid; `grids.rs`, 116 to 162 walks a chain that changes grid, by its own code, with its own fallback (231 to 249). Each has its own test of whether a chain is upright (`transform.rs`, 93 to 95; `grids.rs`, 174 to 177) | Wlk 1 and Wlk 2: one walk, whoever asks; card 3, L115, item 5: with two, one test is made twice. The ruling of question 1 gives the walk one home | 2 | One walk that takes both grids. Touches `grids.rs` and its cases |
| O | A reverse from a page point to a local point. `Chain::inverse_candidate` (`transform.rs`, 150 to 163) undoes each level in doubles (`interval.rs`, 331 to 357), then checks it by placing the answer again. It refuses `Singular`, `OffGrid` and `Uncertain` | The brief has no such operation. Taking a matrix apart (Apt) is another thing. The refusals are not in 3.11 | 3 | He is told what it is for and who calls it; then it needs a brief's decision and its names in 3.11, or it goes |
| P | Sixteen public refusal names of the crate's own, none in 3.11: `EmptySize`, `NegativeRadius`, `EmptyPath` (`lib.rs`, 18 to 27); `Number`, `Range`, `Uncertain`, `Singular`, `OffGrid` (`transform.rs`, 36 to 47); `EmptyStrip`, `OpenPath`, `CurvedPoint`, `Range` (`strip.rs`, 34 to 43); `Transform`, `Intermediate`, `Negative`, `Open` (`obstacle.rs`, 11 to 20). The seventeenth, `TooManyPoints`, is 3.11's `too_many_points` | 3.11 lists eight names, and decision 14c would publish them. H7: one list of refusals | 3 | One list, as 3.11 proposes. Rule 14c before any of these is published. Touches every refusal of the crate and the cases that check them |

## 6. The brief writer's two questions, answered

**(a) Decision 7: does the code give -50 or -51 for the 200 by 100 box turned 30 degrees?** It gives
-50. The box does not go through `place_enclosed`, as the question supposed: `bounds.rs` never
calls it. A box on a turned chain sends each corner through the matrix as a pair of doubles and
rounds the low end down and the high end up (`bounds.rs`, 59 to 76; `interval.rs`, 139 to 145).
Traced by hand, ratios 1/1, no skew, offsets 0:

- The sine of 30 degrees is set to the pair 0.5, 0.5 (`interval.rs`, 205 to 209). The cosine stays
  a narrow pair about 0.866. The skew of 0 gives a slant of exactly 0.
- The matrix's third entry is then exactly -0.5 (`interval.rs`, 270): the cosine times a slant of
  0 is exactly 0, and 0 less 0.5 is exact.
- The corner (0, 100) goes to -0.5 times 100. A product with a power of two is kept exact
  (`interval.rs`, 109 and 110), so the first coordinate is the pair -50, -50.
- Rounded down by Numbers, -50 exactly is -50. The other corners give 0, about 173.2 and about
  123.2, so the low first edge is -50.
- The same trace gives 0 for the low second edge, 174 for the high first and 187 for the high
  second: the box is -50, 0, 174, 187, where Box 6 has -51, 0, 174, 187.

The trace stops at one point it does not prove: that Numbers rounds the exact double -50 down to
-50. That is its ruled behaviour, and the pinned case that places (1, 0) at (1, 1) at 30 degrees
shows an exact half from the same sine going through (`tests/cases/placement.rs`, 73 to 80). No test pins this box, so a
case should be added before it is trusted.

**(b) Where is "refused as uncertain" defined and raised, and which public operations can return
it?** It is `Failure::Uncertain`, defined at `transform.rs`, 41 and 42. It is raised in one place:
`Band::nearest` (`interval.rs`, 146 to 154, at 152), when the two ends of a pair round to
different whole numbers. Three public operations can return it: `Chain::place`, on a chain that is
not upright (`transform.rs`, 118); `Chain::inverse_candidate`, through the reverse
(`interval.rs`, 353 to 356) and through its own check by `place` (`transform.rs`, 157); and
`place_across`, on a chain that is not upright (`grids.rs`, 200). These cannot return it:
`Chain::bounds` and `Chain::packed_bounds`, which round outward; `Obstacle::new`, which catches it
in `place_enclosed` (`transform.rs`, 166); the exact walk; and the strip queries.

## 7. The rows by group

- **1, built as the brief proposes (12):** E, F, G; 1b, 4a, 4b, 8a, 8c, 13, 15; 1a and 10 of
  section 4.
- **2, built differently from the brief (14):** 7, U; K; 1c, 3a, 3b, 5a, 5b, 6, 14a, 14c, 16a; M,
  N.
- **3, in the code with no decision in the brief (8):** A, C, H, I, J, L; O, P.
- **4, against a rule already ruled (4):** B (N3), D (N7); 14b and 14d of section 4 (questions
  11, 12, 5 and 6).
- **Not built (19):** 2b, 2c, 4c, 8b, 8d, 9a, 9b, 9c, 9d, 10, 11a, 11b, 12, 14b, 14d, 16b, D of
  section 3; 2a and 8d of section 4.
- **Not settled from the code (1):** 5c.

## Which ones need the most thought

- **Decision 7 and row U.** The ruling of 2026-12-19 on exact values at 30 and 45 degrees was made
  after the brief was written. He should say whether it reaches a box's edges, and whether a
  turned point may be refused at all. The brief's worked boxes at 30 degrees hang on the answer.
  The code already gives -50, and already refuses some turned points.
- **Rows B and D of section 2, and 14b and 14d of section 4.** Each is against a rule he has
  ruled (N3, N7, and questions 5, 6, 11 and 12). Row E, reported as a third, is not one today.
- **Row M.** A turned chain and every box hand back no losses, though the brief and N3 ask for
  them.
- **Decision 14c.** Eight names become published things. The code has sixteen others (row P),
  among them the one row A reports; each needs a row of its own before it is published.
- **Decision 7, cost (iii).** He rules on a formula that is tested and not proved, and may move.
  The code has no such formula; its pairs of doubles hold the true value by how they are made.
- **Rows H to L of section 2, and O.** They report things the brief does not hold at all: strokes,
  strips, a compact form of a path, a curve budget, a reverse. Each needs a brief to own it before
  it has a row.

## Rule these first

Shape work rests on decisions of the Document brief that `DOCUMENT_RULING_SHEET.md` does not show
as ruled: 3 (the order of the six), 4 (the point a turn acts about), 5 (what stores a size),
6 (one spelling of a mirror), 23 (the limits), 32 (what a curve stores) and 43 (a child page's
edge). Every matrix hangs on 3 and 6. Here, 3a comes before 4a, and 7 before 16a.

## What this sheet has not checked

- **Running the code.** Nothing was built or run. Every value is read from the code or its tests,
  or traced by hand where section 6 and row B say so.
- **Row 5c.** The time X11 takes in the Deep gate is not in the code.
- **The form of this file.** A gate was running in the main checkout, and a guard blocks shell
  commands while it runs, so `typos` and the line check were not run on this file.
- **The plan, the reviews and the hand-offs.** They were not read.

## What follows a ruling

1. The lead reads the groups of section 7 and asks the owner to rule.
2. The owner rules. The lead writes each ruling into the brief and the guide, with the date.
3. Where the code differs from a ruling, the builder changes the code, and the pinned values that
   move are looked at by a person before they are trusted (X7).
