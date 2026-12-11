# Numbers: the word read

**Read 2026-12-10 by the word keeper (roster section 4), first pass, of the build in the
`numbers-build` worktree. It proposes; nothing here is ruled or acted on. It changes nothing
but `docs/WORDS.md` and this file.**

It read guide sections 2 and 19, the code standard (sections 3 and 8), roster section 4, the
clarity read (findings B1 to B5, D5 to D9 only), plan section 2, and every file in
`crates/numbers/src/`. It read no test and no other brief, and ran no gate, no map and no
build. It did not judge the arithmetic. The "Used by" lists in `docs/WORDS.md` come from reading
and a small matching script, not from a gate check. Paths below are under
`crates/numbers/src/`. 50 findings.

**Who acts.** "To: lead and owner" means a line for guide section 2. "To: builder" means a word
in a name or a comment. The plan fixed every public name and path (plan section 2), and it
proposed the wording of each `Display` text (plan 3.1). So a public name is not the builder's
to change; the comments, the private names and the `Display` wording are. Where a finding
touches a plan-fixed name, it says so.

**The worst five, in order:** B1 "working value" (four meanings, two of them in the guide);
C1 "point" (a length and a position, both in section 2); C2 "parent" (a child page's parent is
not section 2's parent page); C4 "down" and "up" (a rounding direction and a move between
grids, in the same sentences); C7 "exact" (`Loss::Exact` is nearly every loss, `Rounded::exact`
is no loss).

Each section is ordered most misleading first.

## U. Words used with no written meaning

- **U1. "Walk".** unrounded.rs 7-8 ("has no walk; the rule a walk follows is Chi 12"); the doc
  of `Cause::WorkingLimit`, rounding.rs 37-39 ("the middle rounding of a walk whose working did
  not fit"). Guide N7 also uses it (line 247). It is the one word on which a public cause rests.
  Propose: a line in section 2 (Walk). To: lead and owner. The name `WorkingLimit` is
  plan-fixed; its comment is not.
- **U2. "Wide".** `from_wide` in length.rs 139, child_steps.rs 140, angle.rs 121, skew.rs 62,
  decimal.rs 286; `wide_product`, working.rs 20 and its callers (length.rs 96, 114;
  child_steps.rs 99, 117; ratio.rs 81, 96, 189). The comments call the thing a "working
  value" (see B1). All are private or `pub(crate)`, so the plan did not fix them. Propose: a
  line in section 2 (Wide number). To: lead and owner. If the owner would rather not add a word,
  the builder renames `from_wide` and `wide_product` to say "128 bits".
- **U3. "Whole turn" and "half turn".** angle.rs 16-23 (the constants), 43, 50-64, 92-93;
  double.rs 69-71, 85; bits.rs 94-105; decimal.rs 252-254; guide N5 and N6. Section 2 has only
  "quarter turn". The clarity read B3 saw it for the constants; the words are also in the
  comments of five public items. Propose: lines in section 2 (Whole turn, Half turn). To:
  lead and owner.
- **U4. "Fraction", "top", "bottom", "lowest terms".** Used from the first file to the last
  (rounding.rs 103-106, 123-128, 139-141; ratio.rs 4-5; fraction.rs 1-8; unrounded.rs 1-2,
  21-22) as if fixed. Section 2 uses "top and bottom" (Turning over) but never says what they
  are, and has no entry for fraction or lowest terms. Propose: three lines in section 2.
  To: lead and owner.
- **U5. What a typed number counts.** measure.rs 1, 3; decimal.rs 221 ("one of what was
  typed"), 235, 252, 268; double.rs 20-21, 44-45, 68-69, 93-94 ("one of what the double
  counts"); section 2, Measure ("one of something typed"). The word "unit" is taken, so the
  code writes round-about phrases. "Typed" itself (rounding.rs 31, `Cause::Typed`) is also
  undefined. measure.rs 5 adds "child measure", undefined. Propose: a line for "Typed number"
  and one for the name of what it counts (the owner chooses the name: millimetre, inch, point
  and degree are examples); the builder then writes that name in the comments. To: lead and
  owner, then builder.
- **U6. "Exact".** In almost every comment ("adds exactly", "exact value", "exact fraction":
  rounding.rs 72, 103, 116, 173; bits.rs 57, 97, 159; working.rs 57) and in section 2 only as
  "exact loss". It has no meaning of its own, and the code uses it in six ways (see C7).
  Propose: a line in section 2 (Exact). To: lead and owner.
- **U7. "Range" and "limits".** refusal.rs 24-37 (every `*Range` refusal); length.rs 37, 55,
  66, 92 ("outside a length's limits"); child_steps.rs 39 ("outside the limits"); angle.rs 3-4
  ("runs from ... to ..."), 50 ("brought into range"). They are one thing in two words, and
  neither is in section 2. Propose: one line (Range, with its limits). To: lead and owner.
- **U8. "Grid", "unit grid", "change of grid", "depth".** grid.rs 1-8, 25; unrounded.rs 6-7
  ("depth"), 21, 66, 98; guide N7. Section 2 defines "child grid" and "unit" as "the grid step",
  but not the grid itself, the unit grid, or the crossing from one to the other. Propose:
  lines for Grid, Unit grid, Change of grid and Depth. To: lead and owner.
- **U9. Four words the types are named by.** "Ratio" (ratio.rs 1; section 2 only inside "scale
  ratio" and "a ratio's top and bottom"); "angle" (angle.rs 1; section 2 has nanodegree, quarter
  turn and skew, not angle); "count" (length.rs 44-47, and 51 more items; see C14); "whole
  number" (decimal.rs 1, 28; it includes zero and numbers below zero, which not every reader
  assumes). Propose: one line each. To: lead and owner.
- **U10. "Coordinate" and "offset".** quarter_turn.rs 31, 76 ("the first and the second
  coordinate of one place"); rounding.rs 33 ("a size or an offset"). Propose: define
  coordinate as a distance along one axis; in `Cause::Scale` say "local distance", which is
  defined. To: lead and owner for the first, builder for the second.
- **U11. Words that rest on the plan or a rule, not section 2.** "Nearest", "down" and "up"
  have their meaning only in plan 3.2 (section 2 lists the three); "half" (an exact half) only
  in N3; "never refused" only in plan section 3; "not finite" (refusal.rs 18; double.rs 26,
  50, 75, 99); "exponent" and "power" only in the opening comment of private bits.rs 4-8;
  "checked" (ratio.rs 151; fraction.rs 7); "saturating" (thirty private bodies, no comment).
  Propose: one line each, in the proposals list below. To: lead and owner.

## B. Words used against, or more broadly than, their meaning

- **B1. "Working value".** Section 2: an unrounded count, "never stored". The code uses it for
  any 128-bit number: child_steps.rs 136 ("from a working value"); length.rs 135; grid.rs 52
  ("the working value as a count"); decimal.rs 6 ("every working value stays below 2 x
  10^36"); and for "working count" and "working digits" in angle.rs 118, skew.rs 59,
  decimal.rs 285. grid.rs 26, unrounded.rs 83 and 180 use it for one calculation ("one working
  value, never two", "in the same working value"). Guide N2 gives a third sense ("128-bit
  working values"). Only unrounded.rs 8 and refusal.rs 74 (plan-fixed text) keep to section 2.
  Four meanings; see the entry in `docs/WORDS.md`. Propose: keep the section 2 meaning; use
  "wide number" (U2) for the 128-bit sense, "calculation" for the last. To: lead and owner
  for the sentence; builder for the comments.
- **B2. "Unrounded count" is not a count.** Section 2 holds a count to be a whole number (a
  decimal's "count of places"; a quarter turn "as a count"), and says an unrounded count is "held
  as a fraction". lib.rs 4-5 lists "counts of child steps, unrounded counts" side by side;
  unrounded.rs 32 and 129 ("Makes an unrounded count that is exactly the length"); refusal.rs
  32. A reader who has learnt "count" meets a fraction. `UnroundedLength`,
  `UnroundedChildSteps` and `UnroundedRange` are plan-fixed. Propose: one sentence in section 2
  saying an unrounded count is a fraction and not a whole number; the owner may prefer to
  rename it "unrounded place" in the guide. To: lead and owner.
- **B3. "Quarter turn" is a count in section 2 and an amount in the code.** angle.rs 13-14
  ("a quarter turn, in nanodegrees: 90 degrees"), 107-108; skew.rs 3 ("at a quarter turn a
  slant has no finite size"), 11. Section 2: "a right angle, as a count: none, one, two or
  three". The clarity read B3 saw the constant. Propose: "Quarter turn: a right angle, 90
  degrees. Quarter turns: how many of them an angle is, none to three." `QuarterTurns` and
  `quarter_turn` are plan-fixed. To: lead and owner; builder for the constants' names.
- **B4. "Lost" runs against its plain sense.** Section 2: "what a named rounding took: the
  result minus the exact value". rounding.rs 103-106, 116, 173; working.rs 57. A rounding down
  loses value, but its "lost" is below zero; a rounding up "loses" an amount above zero. The
  guide's word "took" does not say it, and the formula does. `Loss`, `lost()` and `ExactLoss`
  are plan-fixed, so the sentence must carry it. Propose: in section 2, "Lost: the result minus
  the exact value, so it is below zero when the result is below the exact value." To: lead and
  owner.
- **B5. "Origin": a place in section 2, a number in the code.** unrounded.rs 51, 98-100 ("the
  origin, a length, is added"), 148, 195-198; length.rs 28 ("the origin to give where there is
  none"); child_steps.rs 30. Section 2: "the place ... distances are measured from". The code
  holds it as the distance from the parent's origin and adds it. Propose: "Origin: where a
  level's own distances start. It is held as a distance from the origin of the page it sits
  in; adding it to a local distance gives the position on that page's grid." To: lead and
  owner.
- **B6. "Flip" is a mirror; the code says a ratio is one.** ratio.rs 5 ("A flip is a ratio with
  a negative top"), 137; quarter_turn.rs 5-6; guide N6. A ratio with a negative top also scales.
  Propose: "a flip is made by a ratio with a negative top". To: builder for the comments;
  lead for N6.
- **B7. "Seal" for a number.** angle.rs 4 ("equal turns compare and seal as equal"). Section 2:
  a seal is a fingerprint of a record. Propose: "so each angle has one count and equal angles
  are equal". To: builder.
- **B8. "Cause" is a reason; three docs name the thing rounded.** rounding.rs 31 ("A number the
  author typed"), 33 ("A size or an offset times a scale ratio ..."), 35 ("Any rounding that
  brings a point onto its parent's grid"; this one reads as a reason). Propose: "Rounding a
  number the author typed" and "Rounding a length times a scale ratio ...". To: builder.

## C. Conflicts, and one thing under two words

- **C1. "Point": CONFLICT.** (1) 1/72 inch: section 2, Unit; measure.rs 12. (2) A position:
  section 2, Unrounded count ("a point's exact place"); unrounded.rs 1, 4; rounding.rs 35.
  (3) The decimal point: decimal.rs 198. Propose: "position" for (2); "decimal point"
  written in full for (3). To: lead and owner; builder for the comments. `ParentGrid` is
  plan-fixed.
- **C2. "Parent": CONFLICT, inside the guide.** Section 2: "Parent page" is a page whose
  contents repeat on other pages (running heads). Section 2, Level, also says "one child page
  set in its parent", and rounding.rs 35-36 and unrounded.rs 6 say "its parent's grid". The two
  pages are not the same. Propose: write "the page it sits in" in the code and the Level line,
  and add "Parent grid: the grid of the page a child page sits in" (the name `ParentGrid` is
  plan-fixed). The owner decides whether "Parent page" keeps its name. To: lead and owner.
- **C3. "Place": CONFLICT.** (1) A position: section 2 (Unrounded count, Origin, Local
  distance); unrounded.rs 28, 109-114; fraction.rs 17. (2) A decimal place: rounding.rs 104
  ("the grid or the place landed on"), decimal.rs 133-134, 159-160, 200-201. Propose: "position"
  for (1); "decimal place" for (2). To: lead and owner; builder.
- **C4. "Down" and "up": CONFLICT.** Rounding directions (rounding.rs 17-23) and moves between
  grids in length.rs 100 ("goes down to the child grid, as one named rounding"), 120;
  child_steps.rs 103, 124 ("Goes up to units: a named rounding"). The rounding that goes
  "up to units" may be rounding down. Propose: "to the child grid", "to units". To: builder
  (the method names do not carry the words).
- **C5. "Digits": CONFLICT as written.** Section 2: the whole number (120 for 1.20).
  decimal.rs 46 ("`decimal_range` for digits of more than 18 digits") uses both in one
  phrase; also decimal.rs 28, 118-122, 139, 164, 181; refusal.rs 26, 70; guide N8. The two
  meanings become one if section 2 says: the figures of a decimal read as one whole number, at
  most 18. refusal.rs 70 is plan-fixed text. To: lead and owner; builder for decimal.rs 28, 46.
- **C6. "Top": CONFLICT.** (1) The upper number of a fraction. (2) The outermost level:
  unrounded.rs 4 ("rounded once, at the top"), 7 ("rounds at the top"), guide N7; the same
  file says "its top and bottom" at 21-22. (3) The highest bit: bits.rs 4, 17. Propose:
  "outermost level" for (2); "highest bit" for (3). To: builder; lead for N7.
- **C7. "Exact": CONFLICT.** `Loss::Exact` (rounding.rs 147) is the loss of almost every
  rounding, and it may be any fraction. `Rounded::exact` (rounding.rs 200-206) makes a result
  that lost nothing. The private enum `Exact` (bits.rs 57-64) is a product's value.
  "Exactly as held" (length.rs 44; child_steps.rs 46; decimal.rs 53, 60; angle.rs 66; skew.rs
  40) means unchanged. Propose: `Rounded::exact` becomes `nothing_lost`, the enum `Exact` becomes
  `ExactProduct`, and "as held" drops "exactly". `Loss::Exact` and `ExactLoss` are plan-fixed.
  To: builder.
- **C8. One grid-crossing, five names.** "change of grid" (grid.rs 25; guide N7), "named move
  between the grids" (length.rs 5; child_steps.rs 6), "goes down/up to" (C4), "lands on"
  (unrounded.rs 83, 180). Propose: "change of grid" everywhere. To: builder.
- **C9. "Cause": CONFLICT.** The rounding's reason, and in refusal.rs 5 ("where two causes
  hold the earlier one is returned") a reason to refuse. The clarity read D5 shows the sentence
  is also untrue. Propose: "where two refusals could be given". To: builder.
- **C10. "Direction": CONFLICT.** `Direction` (rounding.rs 11-23) and angle.rs 3 ("each
  direction has one spelling") for a heading. Propose: "each angle has one count". To:
  builder.
- **C11. "Fraction": CONFLICT.** In bits.rs, the low 52 bits of a double are "the fraction"
  (4-8, 20-24, 75, 81), and an exact fraction is `Exact::Fraction` (59-60, 121-127, 154). IEEE
  754 calls the field that, so keep it, but give it a second word. Propose: "fraction field",
  and rename the local `fraction` (bits.rs 75) to `fraction_bits`. To: builder.
- **C12. "Step": risk.** (1) A grid step, section 2. (2) One calculation: fraction.rs 7, 62-64
  (one comment uses both: "gives one whole step to the remainder ... a step that fails");
  working.rs 5; bits.rs 69, 97-98; angle.rs 56; decimal.rs 204. (3) A build step: lib.rs 12.
  Propose: "calculation" for (2). To: builder.
- **C13. "Value": CONFLICT.** Section 2 (The document): a named, typed piece of data. Numbers
  uses it for a number's worth and for anything given back. bits.rs 57, 97, 159; child_steps.rs
  136; decimal.rs 2, 6, 159; grid.rs 26, 52; length.rs 4, 135; lib.rs 5; refusal.rs 3, 74;
  rounding.rs 4, 72, 103, 116, 173; unrounded.rs 8, 83, 180; working.rs 25, 57. Propose: keep
  "exact value" (a line in section 2: "what the number was before it was rounded") and replace the
  rest, see V2, V3, V8, B1. To: lead and owner; builder.
- **C14. "Count": CONFLICT.** A whole number held by a type; a decimal's places; a quarter-turn
  number; the `ChildSteps` type ("counts of child steps": lib.rs 4); and an unrounded count,
  which is a fraction (B2). Also `UnroundedLength::plus(count: Length)`, unrounded.rs 59, and
  `plus(count: ChildSteps)`, 156 (plan-fixed; the clarity read lists it). Propose: define
  count (U9); say "a `ChildSteps`" for the type. To: lead and owner; builder.
- **C15. One thing, three names.** unrounded.rs 98-101 and 195-199: "the rounded whole number",
  "that sum", "the rounded distance": the first and third are one thing. Propose "the rounded
  local distance" (section 2 defines local distance). To: builder.
- **C16. "Saturating" and "stops at a limit".** One behaviour: working.rs 15, decimal.rs 297,
  plan section 3 ("stops at a limit"); and about thirty `saturating_` calls. The clarity read
  D10 asks for one explaining sentence in lib.rs. Propose: that sentence uses both words once.
  To: builder.
- **C17. "Wrap-round" and "wrap-around".** length.rs 4; guide N7; plan section 3 "wraps".
  Propose "wrap-around". To: builder.
- **C18. "Size": risk.** (1) Distance from zero, ignoring sign: "past 2^127 - 1 in size"
  (ratio.rs 40, 123; decimal.rs 210; unrounded.rs 22, 56, 72, 88, 119, 153, 169, 185;
  fraction.rs 5-8, 49, 62-63, 83, 131; angle.rs 78, 88, 98). (2) How big an object is: rounding.rs
  33. (3) How much slant: skew.rs 4. (4) The private field `Product::size` (bits.rs 41-50, 95-97,
  137-154), which the clarity read B5 also flags. Propose: "absolute value" for (1). To:
  builder; lead for the line.
- **C19. "Stored" and "held": risk.** Section 2 and unrounded.rs 9: "stored" means saved.
  double.rs 70, decimal.rs 253, quarter_turn.rs 24, 26: "stored as -180,000,000,000" means held
  in the field. "Held" is already used (length.rs 44). Propose: "held" for the field. To:
  builder.
- **C20. "Bound".** (1) A result on the asked side that need not be the nearest: rounding.rs 38,
  guide N7. (2) A limit on a size: working.rs 61-62. The clarity read D3 uses it a third way,
  for a stated limit. Propose: "limit" for (2). To: builder.
- **C21. `tens`, `power`, "exponent".** Private. decimal.rs 152, 168, 201: `tens` is the power
  (a count). decimal.rs 308: `tens` is 10 to that power (a number). Two things, one name; the
  clarity read B5 names only the first. bits.rs 94 says "power above 1" for what bits.rs 5
  calls the exponent (clarity D1). Propose: `ten_power` for the count, `tens` for the number;
  "exponent" only for the stored field, "power" for what 2 is raised to. To: builder.
- **C22. "Checked": risk.** Limits tested (ratio.rs 151 "it is not checked"; length.rs 87) and
  one calculation that gives no answer on overflow (fraction.rs 7 "a checked step fails";
  bits.rs 69). Propose: "checked calculation" for the second. To: builder.

## V. Vague words where a defined word would be exact

- **V1. refusal.rs 65** (plan 3.1; `Display` of `NotFinite`): "the number is not finite: it is
  not-a-number or an infinity". Exact word: "the double". To: lead and owner (the plan wording
  is proposed, no case checks it).
- **V2. lib.rs 5-6:** "the named rounding that every loss of value goes through". Exact:
  "every loss goes through" ("loss" is defined). rounding.rs 4: "Every operation that can lose
  value takes a `Rounding`". Exact: "Every operation that can have a loss". length.rs 3-4:
  "anything that can lose value is a named rounding". Same fix. To: builder.
- **V3. decimal.rs 2:** "1.2 are different values". Exact: "different decimals" (section 2,
  Decimal, says "values" too). decimal.rs 158-159: "to the same count is the same value".
  Exact: "to the same count of places gives the same decimal". To: builder; lead for section 2.
- **V4. rounding.rs 11 and 66:** "Which way a rounding goes", "Which way to round". Exact: "which
  direction". To: builder.
- **V5. ratio.rs 123:** "Both numbers are at most 2^63 - 1 in size". Exact: "The top and the
  bottom are each at most 2^63 - 1 in absolute value". ratio.rs 151: "each such number"
  becomes "each such top". decimal.rs 344: "or the number it multiplies" becomes "or the
  top or bottom it multiplies". To: builder.
- **V6. quarter_turn.rs 31:** "the first and the second coordinate of one place". Exact: "of
  one position". To: builder.
- **V7. rounding.rs 154:** "Dropping the whole of it fails the build." "It" is a `Rounded`.
  Exact: "Dropping a `Rounded` without reading it fails the build." To: builder.
- **V8. refusal.rs 3:** "A refusal is a returned value, never a panic." Exact: "A refusal is
  returned, never a panic." (the word "value" is taken; see C13). To: builder.
- **V9. working.rs 25:** "no value of the part reaches". Exact: "no number of the part
  reaches". To: builder.

No use of "thing" was found, and no stray "it" beyond V7.

## For the owner: the definitions proposed for section 2

Each is one sentence. Rule on them in one pass; "replace" means the section 2 line changes.

Add:

1. **Walk:** carrying one point up through the levels of nested pages, one level at a time, from
   the deepest to the outermost.
2. **Wide number:** a whole number held in 128 bits, used in the middle of a calculation and
   never kept.
3. **Whole turn:** 360 degrees. **Half turn:** 180 degrees.
4. **Fraction:** a top over a bottom. **Top, bottom:** the number above and the number under the
   line; the bottom is above zero.
5. **Lowest terms:** no common factor above 1, the bottom above zero, the sign on the top, zero
   as 0/1.
6. **Typed number:** a number the author enters, such as 12.5 millimetres; and a name (owner to
   choose) for what it counts.
7. **Exact:** worked with no rounding, so nothing is lost. **Exact value:** what the number was
   before it was rounded.
8. **Range:** the numbers a type may hold, from its smallest to its largest; its **limits** are
   those two.
9. **Grid:** the whole steps a point can sit on; there are two, the unit grid and the child
   grid. **Unit grid:** the grid whose step is the unit. **Change of grid:** going from the
   unit grid to the child grid or back.
10. **Depth:** how many levels a page lies below the outermost page.
11. **Ratio:** an exact top over a bottom, in lowest terms, used as a scale or a measure.
12. **Angle:** a turn, as a whole number of nanodegrees, from -180 degrees up to but not
    including +180 degrees.
13. **Count:** a whole number of steps held by a type, such as the units in a length.
14. **Whole number:** a number with no fraction part; it may be zero or below zero.
15. **Coordinate:** a distance along one axis.
16. **Position:** where something is on a page, as a first and a second coordinate.
17. **Nearest, down, up:** to the nearest whole number (an exact half goes away from zero);
    toward minus infinity; toward plus infinity.
18. **Not finite:** the bits of not-a-number or of an infinity.
19. **Never refused:** the operation has no refusal in its signature, so it always answers.
20. **Wrap-around:** passing a limit and coming back at the other end; Numbers refuses instead.
21. **Saturating:** stopping at the largest or smallest number of a type instead of failing.
22. **Checked:** tested against the limits of the type.
23. **Absolute value:** a number's distance from zero, ignoring its sign.
24. **Exponent:** the 11 bits of a double that say its power of two. **Power:** the exponent a
    number is raised to.
25. **Held:** kept in the value's own field; "stored" then means only saved.
26. **Parent grid:** the grid of the page a child page sits in.

Replace:

27. **Digits:** the figures of a decimal read without its point as one whole number, 120 for 1.20;
    a decimal has at most 18.
28. **Quarter turn:** a right angle, 90 degrees. **Quarter turns:** how many of them an angle is,
    none to three.
29. **Lost:** the result minus the exact value, so below zero when the result is below it.
30. **Origin:** where a level's own distances start, held as a distance from the origin of the
    page it sits in.
31. **Flip:** a mirror in one axis; it is made by a ratio with a negative top.
32. **Unrounded count:** a point's exact place on one grid, held as a fraction of that grid's
    steps until it is rounded. It is a fraction, not a whole number, and is never saved.
33. **Working value:** an unrounded count (the other uses are wide number, B1 and C13).
34. **Parent page:** keep, but say a child page's host is "the page it sits in", not its parent
    page (C2).
