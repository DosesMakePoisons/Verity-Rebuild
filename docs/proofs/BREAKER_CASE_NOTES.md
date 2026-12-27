# The breaker's first cases: the method note

**Written 2026-12-20 by the case writer (Claude), for a person to review before the cases are
trusted (X7).** It covers tasks T12, T13, T14 (its first part) and T15 of
`docs/plans/BREAKER_MILESTONE_1_TASKS_2026-12-20.md`, as far as step B1b reaches, under the case
writer's order and its addenda 1 to 3. Nothing here has been run against a build: no build is in
this worktree, so the cases that call the breaker have not been compiled.

## Why the expected results stand apart from either build

The case writer has read neither build, the checker's file, nor the task list's section 4.4
(only its last paragraph, and addendum 1's change to it). Every expected result was worked from
the brief, the task list's permitted sections, the order and its addenda, by hand, and was then
held to two reckonings of the case writer's own: T12's first fit, which is in the cases, and a
second reckoning of Exact's costs and places, kept in a scratch program outside every repository
and never part of the cases. The scratch program uses Numbers and a copy of the plain data types
of `piece.rs` and `exact.rs` typed from the order, and nothing else of the breaker.

## How each kind of expected result is reckoned

- **Breaks** (`first_fit.cases`, the scans, the long cases): T12's rule, written at the head of
  `first_fit_reckoning.rs`: on each line the last end the first try allows at which the line fits
  with nothing shrunk and inside the declared ranges; for a word too wide, its last last-resort
  point that fits; else the first end, an overrun. T12 calls nothing of the breaker.
- **Costs**, in ten-thousandths: a line's cost is (100 × line charge + score) squared, plus
  10,000 × the break's charge, plus 10,000 × the neighbour charge when the line's class is more
  than one from the line before (never on line one), plus 10,000 × the lone-last-word charge on a
  last line with no glue that takes room. The score is the badness in hundredths: 10,000 × a³ / b³
  for a strain a/b in lowest terms, to the nearest, a half away from nought, at most 1,000,000.
  Readings 6 to 10, 25 and 26 decide the lines with no give. Each written cost was checked by the
  scratch reckoning; all 37 costed rows agree.
- **Places**: reading 16. A piece's natural place is the natural length before it; its shared
  place is the running sum of the weights before it, times the shortfall, over the sum of all
  weights, to the nearest. The loss is the shared place less that exact value. All 12 rows agree
  with the scratch reckoning.
- **Refusals**: copied from reading 3, reading 4, readings 13 and 21 to 22, reading 29, and the
  ruled names; each fault has its own row, and each pair of checks a row with both faults.
- **Long cases**: every line but the last costs the same, so the total is a product and a sum,
  worked by hand and checked by the scratch reckoning on the full lists.

## Three examples worked by hand, in exact fractions

**1. Example C's first line under first fit** (`first_fit.cases`, first row). Width 134; a b c
are 30 + 12 + 28 + 12 + 26 = 108 wide; adding d makes 108 + 12 + 24 = 144, too wide, so the line
ends at the space after c (piece 8). Shortfall 26; the space after c takes no room, so the give
is 6 + 6 = 12. Strain 26/12 = 13/6. Its cube is 2,197/216; one hundred times it is 219,700/216 =
1,017 + 28/216 = 1,017.1296…, so the score is 101,713 hundredths, a loss of 101,713 − 101,712.96…
= 1/27 of a hundredth. The strain is above 1, so the class is very loose; it is line one, so no
neighbour charge. Cost (1,000 + 101,713)² = 102,713² = 10,549,960,369, that is 1,054,996.0369.

**2. Example A's places** (`places.cases`, first row). Width 200, five boxes of 30 and five
spaces of 10 that stretch 5; the line ends at the fifth space, which takes no room, so the
natural width is 190, the shortfall 10 and the weights 5, 5, 5, 5. The running places are
10 × 5/20 = 5/2, 10 × 10/20 = 5, 10 × 15/20 = 15/2 and 10. Rounded to the nearest, a half away
from nought: 3 (lost +1/2), 5 (lost 0), 8 (lost +1/2), 10 (lost 0). So the box after the first
space has the natural place 40 and the shared place 3, written `40+3~1/2`, and the end of the
line has 190 and 10, nothing lost.

**3. A class edge through first fit** (`first_fit.cases`, "just below a strain of 1/2"). Width
100. Line one, boxes 41 and 40 and one space of 10 that stretches 20: shortfall 9, strain 9/20.
(9/20)³ = 729/8,000; one hundred times it is 72,900/8,000 = 9.1125, so the score is 911 hundredths,
lost −1/4 of one. 9/20 is not above 1/2, so it is normal: cost 1,911² = 3,651,921. Line two,
boxes 30 and 30: shortfall 30, give 20, strain 3/2; 100 × 27/8 = 337.5 exactly, 33,750; very
loose, three classes from normal, so it pays the neighbour charge: 34,750² + 30,000,000 =
1,207,562,500 + 30,000,000 = 1,237,562,500. Line three, a box of 70, is the free last line falling
short: score nought, normal, two classes from very loose, so 30,000,000, and a lone word, so
25,000,000: 1,000,000 + 55,000,000 = 56,000,000. Total 1,297,214,421. With the first box 40 the
strain is exactly 1/2, still normal, and the total is 1,298,625,000; with 39 it is 11/20, loose,
one class from line two, and the total is 1,270,659,396.

## What the cases do not claim

- A row marked `waiting`, and a scan draw of one line, holds its costs to nothing: whether a
  paragraph's only line pays the lone-last-word charge is held for the owner (addendum 3).
- The corner scan does not compare the findings of a line that both overruns and ends at a
  last-resort point; the brief does not settle them.
- No case pins work counts (reading 2), the whole-paragraph search (reading 1), or "no more room"
  (reading 14); two runs' work is compared only for being equal (addendum 1).
- The Deep run of the answer writer is marked `--ignored`, since no switch tells a test which
  gate runs it.

## The second order: the whole-paragraph search (added 2026-12-26)

This covers task T16 and the rest of T14. Where the sections above say that no case pins the
whole-paragraph search or "no more room", they speak of the first order only. The case writer
of this section has read neither build, nor the checker, nor the task list's section 4.4.

### How each expected result was reckoned

- **The table** (`whole_paragraph.cases`, 19 rows). Every set of each paragraph was listed, by
  hand for the small ones and by a scratch Python program for all, and sorted by the ruled tie
  order. Examples C and D are the plan's own figures. The test holds each row to the checker and
  T12 before it holds the build to the row, so a slip in the table shows as the case writer's.
- **First fit's rows, asked again.** The checker's cheapest set, or T12's lines at the checker's
  cost when no set is legal. Rows whose costs wait for the owner are left out; `one_line_cases`
  holds the lines, method and reason of three such paragraphs.
- **The scan** (`search_scan.rs`, seed 20,261,226): 600 spread draws, 100 coarse, 240 even and
  60 corners. It counts, among draws with a legal set, 438 with widths that differ, 288 with a
  tab, 228 with a standing give, 485 with a charge, 355 with a typed hyphen, 185 with field 4 and
  466 with a judged last line; 74 exact ties, found by listing every set; 80 draws with no legal
  set; and 139 cut by the end of the room. Another count fails the test.
- **The work limit.** No count is pinned. The work an answer reports is set as the next limit,
  where nothing may change; at one less, at 1 and at 0 the paragraph falls back.
- **Candidates.** A scheme that remembers every way makes 2 to the power k - 1 candidates at break
  k: 16,383 in all for 14 breaks and 131,071 for 17. The edge at exactly 50,000 is not tried.
- **Pieces.** 100,000 answers and 100,001 falls back.
- **The end of the room.** The brief's table for the words 6, 3 and 3, and its case of widths 10
  then 7 and 10 then 3. The first line's 268.96 is (10 + 6.40) squared; 54.76 is (1 + 6.40)
  squared.
- **The test schemes.** A line costs its shortfall plus its charge, so each cost is a sum by hand.
- **Long paragraphs.** The cheapest set is not known. The cases hold the method, that every line
  can be set at the checker's cost, that the total is no more than first fit's, and, for 400
  words, that moving any one break by one place gives nothing cheaper. That is not a proof that
  the answer is the cheapest.

### Two examples worked by hand

**Widths 100, 100, 40, 100.** The words A and B are each 17 + 10 + 25 = 52, and C is 90. On one
line A and B are 52 + 10 + 52 = 114, a shortfall of -14 against a shrink of 30: 100 x (7/15) cubed
is 10.16, and (10 + 10.16) squared is 406.4256. On two lines each has a shortfall of 48 against 450:
100 x (8/75) cubed is 0.12, and 10.12 squared is 102.4144, so 204.8288 for both. Two lines are
cheaper, and in the same class. But C then falls on line three, 40 wide, and cannot be set. So the
dearer way wins, at 406.4256 + 100 + 100 = 606.4256.

**Hyphens in a row, limit of two.** Width 10. By the breaks at 1 and 5: 4 - 3 = 1, then 2, so 3,
with two hyphens running. By 3 and 5: 1, then 5, so 6, with one. The next line can end only at a
hyphen, a third for the first way. So the second wins: 1 + 5 + 0 + 3 = 9.

### What was run

No build is in this worktree, so the cases were not compiled against one. They were compiled, linted
and run against a stand-in the case writer wrote in a scratch folder outside every repository: the
order's public interface typed out, a plain search, and a plain checker that lists every set.
All 21 new tests passed there, in half a second in debug. 27 faults were then planted in the
stand-in, one at a time. Three were missed or caught only by chance, rows were added for them, and
every one is now caught. This shows that the cases compile against the interface as written and
agree with the case writer's own reckoning. It shows nothing about either build.
