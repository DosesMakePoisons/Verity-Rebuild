# The breaker's checker: method note

**Written 2026-12-20 by the writer of the checker (roster W1), for a person to review before
the checker is trusted (guide X7).** The checker is `crates/breaker/tests/cases/checker.rs`. Its
own cases are `crates/breaker/tests/cases/checker_cases.rs`, with their rows in
`crates/breaker/tests/fixtures/checker.cases`. The order is `docs/handoffs/BREAKER_CHECKER.md`
("the order"), amended by addenda 1, 2 and 3. Addenda 1 and 2 changed nothing in the
checker; addendum 3 changed two things (section 4). "The brief" is
`docs/briefs/TEXT_ENGINE_BRIEF.md`. A "ruling" A1 to A5 is in section 2 of
`docs/plans/BREAKER_MILESTONE_1_TASKS_2026-12-20.md`. A "reading" with a number is one of the
order's.

This note proposes; it does not say the checker is right. Nothing here was compared with either
build of the breaker.

## 1. The method

For one set of breaks (`cost_of_set`):

1. The inputs are checked against the ranges of section 3 below.
2. The set's lines are cut from the list of pieces: line one from the first piece to the first
   end, each later line from the piece after an end to the next end, the last line to the last
   piece. A line that holds no box makes it no set, except the one line of a paragraph of no
   pieces.
3. Each line is added up from its own pieces alone, judged, and costed. Nothing is carried from
   one line to the next but the class of the line before.
4. The total is the sum of the lines' costs.

For the cheapest (`cheapest_set`): the break points the try allows are listed. Every set of them
is made, by taking each break point in turn and doubling the list of sets: each set so far once
without it and once with it. So `n` break points give 2^n sets. Each set is costed whole, as
above. A choice that is not a set, a set with a line that cannot be set, and a set with a line
past the ranges are dropped. Of the rest
the first by the tie order is kept. No set is costed from another set's work, nothing is pruned,
and no partial result is kept.

## 2. The reading of Exact, rule by rule

| Rule | The checker's reading | From |
|---|---|---|
| A line's width | The width of its slot in the list; the last width once the list runs out, also under "no more room". No widths and "no more room": no line is set, and the set of no lines, total nought, is given | The order; brief section 6, decision 61; addendum 3, point 10 |
| A set | Every line holds a box, except the one line of a paragraph of no pieces | Addendum 3, point 11; ruling A5 |
| Natural width | Boxes, glue that takes room, tabs' advances, what the end's break point adds, the standing give's natural width | The order; brief section 4 |
| Glue that takes no room | On a line, a glue piece takes room only if a box or a tab stands after it on the line, and, when the line follows a taken break, a box or a tab stands before it too | Reading 12; brief section 4, the small rules |
| Shortfall | Width less natural width | Guide section 2; brief section 4 |
| Give | Above nought shortfall: the stretch of the glue that takes room, and of the standing give. Below nought: their shrink, a glue's counting at most its natural width. At nought: none | The order; guide section 2; brief section 3 |
| Tabs | The standing give stands after the line's last piece. A tab starts at the place the pieces before it on the line reach, and moves to the first stop strictly after it; stops stand every tab interval from the line's start. An interval of nought takes no room. Glue with a tab after it on the line gives no stretch and no shrink | Ruling A5; readings 5 and 28 |
| Strain | Shortfall over give, when the give is above nought | Guide section 2 |
| Past the ranges | A line whose shortfall, or the give its shortfall selects, passes 2^37 units in size, also on a free last line | Brief section 4; the order; reading 27 |
| An exact fit | Shortfall nought: can be set, badness nought, normal, whatever the give | Brief section 6, decision 58 |
| A free last line that falls short | The line that ends at the paragraph's end, field 12 free, shortfall above nought: can be set, badness nought, normal, whatever its give and field 4 | Readings 8 and 26; task list 2.5.3; ruling A1 |
| Can it be set | Strain from minus one up to field 4's strain, both ends included; no upper end when field 4 is none | The order; brief 4a, question 1 (decision 41) |
| A lone word | Give nought, shortfall above nought, no glue that takes room: can be set; score 10,000.00 when field 4 is none, else the badness of field 4's strain; very loose | Reading 6; decision 58 |
| No give, some glue | Give nought, shortfall above nought, some glue that takes room: cannot be set; score 10,000.00; very loose | Reading 9 |
| Too wide, nothing to shrink | Give nought, shortfall below nought: cannot be set; score 10,000.00; tight | Reading 25 |
| Badness | `line::badness` of the strain, in hundredths | Decision 51; guide N3 |
| Class | On the strain: normal from -1/2 to 1/2, both included; loose above 1/2 up to 1; very loose above 1; tight below -1/2 | Brief 4a, question 3; the order |
| Cost | (100 x line charge + badness in hundredths) squared, in ten-thousandths; plus 10,000 x each charge | The order's units; task list 2.5.1; decision 42 |
| The break's own charge | Added once, not squared; nought at the paragraph's end | Decision 42; reading 20 |
| Uneven neighbours | Field 10, when the line's class and the class of the line before are more than one apart in the order tight, normal, loose, very loose. None on line one. A free last line pays it. A line that could not be set still hands on its class | Decision 57; ruling A1; brief 4a, question 3 |
| Lone last word | Field 11, when the paragraph's last line holds no glue that takes room, free or judged | Reading 7 |
| The try's break points | Spaces and typed hyphens | Ruling A1 |
| Tie order | Lower total; then fewer lines; then, at the first line end where the two differ: the later position; then the kind, a space before a typed hyphen before an added hyphen before a last-resort break; then the later in the list of pieces. A position is the count of pieces before the break point that are not break points | Decision 29; reading 15 |

## 3. What is outside its reading

Each of these is refused as `OutsideItsReading`, by both functions:

- a step that is not exactly one guide unit;
- a line's width, or its standing give's natural width, stretch or shrink, outside nought to
  2^37 units, for every width in the list, reached or not;
- a box's width, a glue's natural width, stretch or shrink, what a break point adds, or the tab
  interval, outside nought to 2^37 units;
- a break point's charge outside nought to 1,000,000, of any kind of break point;
- a letter give outside nought to 2^37 (reading 39; until addendum 5 any but nought);
- a stretch of an infinite order that is not nought, on a glue or a standing give;
- field 9 outside 0 to 1,000; field 10 outside 0 to 1,000,000; field 11 outside 0 to
  10,000,000; field 4 not above nought, or with a top or a bottom above 2^37 (reading 29).

A line past the ranges: `cost_of_set` refuses the set as `OutsideItsReading`; `cheapest_set`
counts the set as not legal.

Where two refusals hold, the order is: `OutsideItsReading` for an input; `NoWidths`; then
`NotASet`; then `OutsideItsReading` for a line. For `cheapest_set`: `OutsideItsReading` for an
input; `NoWidths`; then `TooManyBreakPoints`; then `NoLegalSet`. This order is the checker's
own, and no rule of the breaker turns on it (addendum 3, point 12).

Not tested by itself: a natural width or a tab's place that passes 2^37 while the shortfall
does not. All sums are in checked 128-bit adding; one that did not fit would be refused as
`OutsideItsReading`, and no input inside the ranges can make one.

## 4. The points the rules left open, and how addendum 3 settled them

The writer listed thirteen points. Addendum 3 (`docs/handoffs/BREAKER_ADDENDUM_3.md`) answers
each. Eleven stand as the checker first read them. Two changed the checker.

| Point | How it stands | By |
|---|---|---|
| 1. A line too wide with nothing to shrink | Cannot be set; 10,000.00; tight | Reading 25 |
| 2. The paragraph's end | A taken break: glue just before it takes no room | Brief section 6; ruling A5 |
| 3. Glue at the paragraph's beginning | Takes room | Ruling A5 |
| 4. "No give" | The give the shortfall selects is nought | Brief section 4 |
| 5. A free last line that falls short | Comes before readings 6 and 9; can be set whatever field 4 says | Example C; reading 26 |
| 6. `settable` and the kind of break | By the strain and the give alone | Brief section 4a |
| 7. Which give is tested against the ranges | The one the shortfall selects, also on a free last line; none at a shortfall of nought | Reading 27 |
| 8. The standing give | After the line's last piece; it moves no tab's start | Reading 28 |
| 9. Field 4 past 2^37 in its top or bottom | Refused | Reading 29 |
| 10. No widths and "no more room" | **Changed.** No lines and a total of nought, where the checker had refused | Brief section 6 |
| 11. A line that holds no box | **Changed.** Not a line of any set: `cost_of_set` gives `NotASet`, and `cheapest_set` drops the choice. The checker had costed it as a lone word. The empty paragraph's one line is the exception | Task list 4.4, as addendum 3 cites it; ruling A5 |
| 12. The order of refusals | The checker's own | |
| 13. The headline's fields 10 and 11 | Held for the owner. The rows now use the plan's table, 0 and 2,500, where they had 3,000 and 2,500. 68.45 does not move | Addendum 3 |

**Held for the owner.** Whether a paragraph's only line pays the charge for a lone last word.
Until he rules, reading 7 stands as written, and the checker charges it. Four rows depend on
it, and their names start `waiting`: the box 9, the hyphen of 2 and the box 1 left on one line
(2,600; 100 if an only line does not pay); one box alone on a judged line (100,202,600;
100,200,100); and the empty paragraph, twice (2,600; 100). Every other row either has glue
that takes room on its last line or has more than one line, so it does not move.

**Still the checker's own,** in applying point 11 by its letter: a line that holds a tab and no
box is not a line of a set; a paragraph that has pieces but no box has no set, so
`cost_of_set` gives `NotASet` and `cheapest_set` gives `NoLegalSet`. And with no widths and "no
more room": `cost_of_set` still refuses ends that are not a set, and `cheapest_set` gives the
set of no lines whatever the count of break points.

**Corrected 2026-12-26, by the lead.** The checker let a glue shrink by more than its natural
width. The brief says glue "never closes up past nought" (section 3), and both the build and the
reader of the early stop took it so. The first joined run differed from the build on such glue
alone. With the one line in `add_glue` corrected, every difference went, on 1,000 draws from the
pinned seed and on 1,000 more from each of 40 other seeds. No written row of the checker moved.

## 5. Where the order and the brief differed

- **64,128.76.** Exactly, (10 + 237.04) squared is 61,028.7616, and the total is 64,128.7616.
  The checker gives 641,287,616 ten-thousandths. Addendum 3 says the brief now shows both.
- **"It would cost only the line charge."** Example A with a free last line costs the square
  of the line charge, 100. Addendum 3 agrees.
- **No widths and "no more room".** Settled as point 10 above.
- **"Very tight".** The plan's example C calls a strain of -5/6 "very tight". It is the class
  tight (addendum 3).

## 6. The worked examples, in exact fractions

Worked by hand before the checker ran. Unless a row says otherwise: the step is 1, the tab
interval 0, the line charge 10, uneven neighbours 3,000, a lone last word 2,500, the last line
free, no loosest strain. "Space" is glue 12 wide that stretches 6 and shrinks 4. A cost is
written as in the brief; the checker holds it times 10,000. With a line charge of 10, a line of
badness b costs (10 + b) squared.

Squares used: 22.5 squared = 506.25. 19.11 squared = 365.1921. 125.76 squared = 15,815.5776.
1,027.13 squared = 1,054,996.0369. 1,280.37 squared = 1,639,347.3369. 67.87 squared =
4,606.3369. 52.19 squared = 2,723.7961. 10,010 squared = 100,200,100. 2,710 squared =
7,344,100. 16.4 squared = 268.96. 7.4 squared = 54.76. 3.7 squared = 13.69. 247.04 squared =
61,028.7616. 110 squared = 12,100. 810 squared = 656,100.

### Examples A, B and E (one line each, width 200)

| Row | Natural | Shortfall | Give | Strain | Badness | Class | Cost |
|---|---|---|---|---|---|---|---|
| A, judged: five boxes of 30, four glue 10+5-3 | 190 | 10 | 20 | 1/2 | 100 x 1/8 = 12.50 | normal | 506.25 |
| A, free | 190 | 10 | | | 0 (reading 8) | normal | 100 |
| B, judged: boxes 25 x 5 and 24, five spaces | 209 | -9 | 20 | -9/20 | 100 x 729/8,000 = 9.1125, 9.11 | normal | 365.1921 |
| B, cannot be set: boxes 27 x 5 and 26, five spaces, no break point | 221 | -21 | 20 | -21/20 | 100 x 9,261/8,000 = 115.7625, 115.76 | tight | 15,815.5776, not settable |
| E, judged: boxes 85 and 85, one space | 182 | 18 | 6 | 3 | 2,700.00 | very loose | 7,344,100 |

B's paragraph that cannot be set has no break point, so it has one set, and `cheapest_set`
gives `NoLegalSet`. E with letters that give was refused until addendum 5.

### Example C (every line 134 wide)

Words a to i: 30, 28, 26, 24, 30, 28, 26, 24, 20. Word k (from 0) is piece 3k, its space 3k+1,
its break point 3k+2.

First fit, ends 8 and 17:

| Line | Natural | Shortfall | Give | Strain | Badness | Class | Cost |
|---|---|---|---|---|---|---|---|
| a b c | 108 | 26 | 12 | 13/6 | 100 x 2,197/216 = 1,017.1296, 1,017.13 | very loose | 1,054,996.0369 |
| d e f | 106 | 28 | 12 | 7/3 | 100 x 343/27 = 1,270.3704, 1,270.37 | very loose | 1,639,347.3369 |
| g h i | 94 | 40 | | | 0, free | normal | 100 + 3,000 |

Total 2,697,443.3738.

The cheapest, ends 11 and 23:

| Line | Natural | Shortfall | Give | Strain | Badness | Class | Cost |
|---|---|---|---|---|---|---|---|
| a b c d | 144 | -10 | 12 | -5/6 | 100 x 125/216 = 57.8704, 57.87 | tight | 4,606.3369 |
| e f g h | 144 | -10 | 12 | -5/6 | 57.87 | tight | 4,606.3369 |
| i | 20 | 114 | | | 0, free | normal | 100 + 2,500 |

Total 11,812.6738. Why no set is cheaper: five words on a line are at least 176 wide and shrink
by 16, so no line holds five. A line that is not the last and holds three words has a shortfall
of at least 26 over a give of 12, and costs at least 1,054,996.0369; with fewer words it costs
more. So every line but the last holds four words, and nine words leave 4, 4 and 1.

### Example D (widths 134, 96, then 134)

Words a to h: 30, 28, 26, 24, 22, 30, 26, 24.

| Set | Line | Width | Natural | Shortfall | Give | Strain | Badness | Class | Cost |
|---|---|---|---|---|---|---|---|---|---|
| First fit, ends 8, 14 | a b c | 134 | 108 | 26 | 12 | 13/6 | 1,017.13 | very loose | 1,054,996.0369 |
| | d e | 96 | 58 | 38 | 6 | 19/3 | 100 x 6,859/27 is above 10,000: 10,000.00 | very loose | 100,200,100 |
| | f g h | 134 | 104 | 30 | | | 0, free | normal | 100 + 3,000 |
| Cheapest, ends 11, 20 | a b c d | 134 | 144 | -10 | 12 | -5/6 | 57.87 | tight | 4,606.3369 |
| | e f g | 96 | 102 | -6 | 8 | -3/4 | 100 x 27/64 = 42.1875, 42.19 | tight | 2,723.7961 |
| | h | 134 | 24 | 110 | | | 0, free | normal | 100 + 2,500 |
| Next best, ends 8, 17 | a b c | 134 | 108 | 26 | 12 | 13/6 | 1,017.13 | very loose | 1,054,996.0369 |
| | d e f | 96 | 100 | -4 | 8 | -1/2 | 12.50 | normal | 506.25 + 3,000 |
| | g h | 134 | 62 | 72 | | | 0, free | normal | 100 |

Totals 101,258,196.0369; 9,930.133; 1,058,602.2869. Why these are the two cheapest: line one
is a b c d, or it holds three words or fewer and costs at least 1,054,996.0369. After a b c d,
the second line is e f g (e alone and e f are at the ceiling; e f g h is 42 too wide with 12 to
shrink). After a b c, the second line is d e f (d and d e are at the ceiling; d e f g is too
wide), and then g h; g alone is at the ceiling.

### The box 9, the hyphen that adds 2, the box 1 (width 10)

| Set | Line | Natural | Shortfall | Give | Result | Cost |
|---|---|---|---|---|---|---|
| End 1 | 9 and the hyphen | 11 | -1 | 0 | cannot be set; 10,000.00, tight (reading 25) | 100,200,100 |
| | 1 | 1 | 9 | | free; lone last word | 100 + 2,500 |
| No end | 9 1 | 10 | 0 | | exact fit; lone last word, held for the owner | 100 + 2,500 |

`cheapest_set` gives the second, 2,600. That row is marked `waiting`: it is 100 if a
paragraph's only line does not pay. The first set has two lines, so its 2,500 does not wait.

### One line of room 10 wide; words 6, 3 and 3; glue 1 with no give

Pieces: box 6 (0), glue (1), space (2), box 3 (3), glue (4), space (5), box 3 (6). The ragged
give is the width's standing give. "No more room" follows the one width.

| Numbers | Set | Line | Natural | Shortfall | Give | Strain | Badness | Class | Cost |
|---|---|---|---|---|---|---|---|---|---|
| Review: standing stretch 10 | end 2 | 6 | 6 | 4 | 10 | 2/5 | 100 x 8/125 = 6.40 | normal | 268.96 |
| | | 3 3 | 7 | 3 | | | 0, free | normal | 100 |
| | end 5 | 6 3 | 10 | 0 | | 0 | 0 | normal | 100 |
| | | 3 | 3 | 7 | | | 0, free | normal | 100 + 2,500 |
| Headline: standing stretch 10, line charge 1, uneven neighbours 0, judged | end 2 | 6 | 6 | 4 | 10 | 2/5 | 6.40 | normal | 7.4 squared = 54.76 |
| | | 3 3 | 7 | 3 | 10 | 3/10 | 100 x 27/1,000 = 2.70 | normal | 3.7 squared = 13.69 |
| Body: standing stretch 3 | end 2 | 6 | 6 | 4 | 3 | 4/3 | 100 x 64/27 = 237.037, 237.04 | very loose | 61,028.7616 |
| | | 3 3 | 7 | 3 | | | 0, free | normal | 100 + 3,000 |
| | end 5 | 6 3 | 10 | 0 | | 0 | 0 | normal | 100 |
| | | 3 | 3 | 7 | | | 0, free | normal | 100 + 2,500 |

Totals: review 368.96 and 2,700; headline 68.45; body 64,128.7616 and 2,700. The other two
sets: all three words on one line are 14 wide with nothing to shrink; and 6, then 3, then 3
adds a second line 3 wide, which costs more than 1,000 under every one of the three. So the
cheapest is 368.96 under the review's numbers, 68.45 under the headline's, and 2,700 under the
body's.

### The other rows

| Row | Working | Expected |
|---|---|---|
| A very loose first line | a b c of example C, then d: line one 1,054,996.0369 with no charge for a line before it; d is free, lone and two classes from very loose: 100 + 2,500 + 3,000 | 1,060,596.0369 |
| No give, fits exactly | 4, glue 2 with no give, 4, in 10: shortfall 0. Judged, with glue | 100 |
| Tie step 2 | Box 10, space, box 9, hyphen that adds 1, box 1; width 10; every charge nought. End 1: 10, then 9 1 = 10. Ends 1 and 3: 10, then 9 and the hyphen = 10, then 1, free. Both total 0. No end, and end 3 alone, are 20 wide | End 1 |
| Tie step 3 | Box 10, space (1), glue 1, space (3), box 5; width 10. Either end gives lines 10 and 5: 100, then 100 + 2,500. Positions 1 and 2. Both ends together leave a line of glue alone, which is no set | End 3 |
| Step 3 before step 5 | The same with a typed hyphen at 3 | End 3 |
| Tie step 5 | Box 10, space (1), typed hyphen (2), box 5: one position | End 1, the space |
| Step 5, hyphen first | Box 10, typed hyphen (1), space (2), box 5 | End 2, the space |
| Reading 15 | Box 10, space (1), space (2), box 5: one position, one kind | End 2 |
| Lone word, no field 4 | Box 6, space, box 4, end 1: 6 in 10, no glue: 10,000.00, very loose, settable: 100,200,100. Then 4: free, lone, two classes apart: 5,600 | 100,205,700 |
| Lone word, field 4 of 2 | Badness of 2 is 800.00: 810 squared = 656,100. Then 5,600 | 661,700 |
| Lone last word, judged | Box 10, space, box 4, judged: 100; then 4 as a lone word, 100,200,100 + 2,500 + 3,000 | 100,205,700 |
| One box alone (waiting) | Box 9 in 10, judged: lone word, settable: 100,200,100 + 2,500 | 100,202,600 |
| Two boxes and rigid glue | 4, glue 1, 4 in 10, judged: reading 9, not settable, no lone charge | 100,200,100 |
| Reading 9 before a break | 4, glue 1, 4, space, 1; end 3: not settable 100,200,100; then 5,600 | 100,205,700 |
| Free last, no give | 4, glue 1, 4 in 10, free: reading 8 | 100, settable |
| Free last, squeezed | 6, glue 2 that shrinks 2, 4 in 10: shortfall -2, give 2, strain -1: badness 100.00, tight, settable: 110 squared | 12,100 |
| Reading 26 | 4, glue 1 that stretches 1, 4 in 10; field 4 of 1/2: shortfall 1, give 1, strain 1. Free: set at its natural width, 100, settable. Judged: 100.00, 110 squared, not settable | 100; 12,100 |
| Field 4, at and above | 5, glue 1 that stretches 4, 2 in 10, judged: strain 1/2, 506.25. Settable with field 4 of 1/2; not with 49/100 | 506.25 |
| Class edges | Line one: 4, glue 2+2-0, 2: strain 1, 100.00, loose: 12,100. Line two: 4, glue 4+0-4, 4: strain -1/2, 12.50, normal: 506.25, no charge after loose. Line three: 1: 2,600 | 15,206.25 |
| Own charge and adds | 9, typed hyphen with charge 50 that adds 1, 3; end 1: exact fit, 100 + 50; then 2,600 | 2,750 |
| Charge of 1,000,000 | 10, space with that charge, 5; end 1: 100 + 1,000,000; then 2,600 | 1,002,700 |
| 2^37 inside | Width 2^37; two boxes of nought and glue that stretches 2^37, judged: strain 1 | 12,100 |
| Shortfall past 2^37 | Width nought, boxes 2^37 and 1 | Refused; not legal |
| Give past 2^37 | Stretch of 2^37 + 1 on a line 5 wide that falls short, judged; and free (reading 27) | Refused, both |
| Reading 27, shortfall nought | The same pieces in a width of nought: exact fit, with glue; no give is tested | 100 |
| Glue at a taken break | 10, glue 2, space, glue 2, 5; widths 10 then 5; end 2: both exact; the last is lone | 2,700 |
| Glue at the paragraph's end | 10, space, 5, glue 2; widths 10 then 5; end 1: 10 exact, 100; then 5 exact, the glue taking no room, lone: 2,600 | 2,700 |
| Glue at the beginning | Glue 2, 5, in 7: exact, with glue | 100 |
| Standing natural width | 2, glue 1, 1; width 10 with a standing give 6 wide: 4 + 6, exact, with glue | 100 |
| Empty paragraph (waiting, twice) | No pieces, width 10: free, lone | 2,600 |
| Tab interval nought | 3, tab, 2, glue 1, 1 in 7: exact, with glue | 100 |
| Tab to the next stop | The same in 8; stops every 4: the tab starts at 3 and moves 1; 4 + 2 + 1 + 1 | 100 |
| Tab on a stop | 4, tab, 2, glue 1, 1 in 12; stops every 4: the tab starts at 4 and moves 4; 8 + 4 | 100 |
| Glue before a tab | 3, glue 2+6-0, tab, 2, glue 2+4-0, 1; stops every 8; width 16: the tab starts at 5 and moves 3; natural 13; shortfall 3; give 4 only; strain 3/4; 42.19; 52.19 squared | 2,723.7961 |
| Standing give and a tab | Tab, 2, glue 1, 1; stops every 4; width 11 with a standing give 3 wide (reading 28): the tab moves 4; 4 + 4 + 3 | 100 |
| Last-resort break | 6, last-resort break with charge 1,000,000, 6; width 6; end 1: 100 + 1,000,000; then 2,600. The try: one set, 12 wide | 1,002,700; `NoLegalSet` |
| Added hyphen | 9, added hyphen that adds 1, 3; end 1: 100; then 2,600. The try: one set, 12 wide | 2,700; `NoLegalSet` |
| A line with no box | Box 10, space, glue 1, space, box 5 with ends 1 and 3; box 10, space, space, box 5 with ends 1 and 2; box 5, glue, space with end 2; box 5, space, tab with end 1; glue alone | `NotASet`; glue alone has no legal set |
| Seventeen break points | Box 1, glue 1, then seventeen spaces between eighteen boxes of 1: `cheapest_set` refuses; `cost_of_set` with no end: 19 in 19, with glue | Refused; 100 |
| No widths, no more room | Box 6, asked for the cheapest; box 6, space, box 4 with end 1 | No lines, total 0 |
| Field 4 at 2^37 | 5, glue 1 that stretches 4, 2 in 10, judged, field 4 of 2^37: strain 1/2 | 506.25, settable |
| Fields at their ends | Box 6, space, box 6; width 6; judged; line charge 1,000, lone 10,000,000; end 1: 100,000 squared hundredths = 1,000,000; then 1,000,000 + 10,000,000 | 12,000,000 |

The rows of section 3's refusals each change one number of a small request and expect the
refusal.

**Controls.** Four rows are wrong on purpose, each in one way: example B's unsettable line
marked settable; example C's first-fit total one ten-thousandth too high; example D's cheapest
with its second end written 17 for 20; and ends out of order expected as `NoLegalSet` for
`NotASet`. The test fails if the checker agrees with any of them.

**A second test** costs each row's cheapest set again, alone, from its own ends, and holds the
two results equal.

## 7. Timings

Measured in the scratch project, in a debug build, on the owner's machine, 2026-12-20, after
the changes of addendum 3. Each paragraph is words of example C's widths in turn, a space and a
space break point between each pair, every line 134 wide, the body's numbers. Three runs.

| Break points | Choices | Pieces | Seconds, `cheapest_set` |
|---|---|---|---|
| 8 | 256 | 25 | 0.002 |
| 10 | 1,024 | 31 | 0.009 |
| 12 | 4,096 | 37 | 0.041 to 0.042 |
| 14 | 16,384 | 43 | 0.194 |
| 16 | 65,536 | 49 | 0.859 to 0.862 |
| 16, each word three boxes joined by two glue | 65,536 | 117 | 1.504 to 1.529 |

The rows for 8, 10 and 14 are from one of the three runs. By the order's count of lines
judged, that is about 1.5 microseconds a line at 12 and at 16 break points. The order's
estimate was one to two. Before addendum 3, without the test that every line holds a box, the
same runs took 0.035 seconds at 12, 0.73 at 16 and 1.40 for the last row. The time also grows
with the pieces on a line: for each glue piece the checker looks along the rest of its line.
The checker's own cases, both tests and every row, ran in 0.01 seconds; the largest paragraph
they try every choice of has eight break points.

Seventeen break points were refused as `TooManyBreakPoints`, and sixteen were tried, in the
scratch timing. The delivered cases hold the row of seventeen. They hold no row of sixteen,
since the order keeps a case in the Full gate to twelve.

## 8. Names made from words not in guide section 2

Fixed by the order's interface: checker, set, end, total, settable, legal ("NoLegalSet"),
cheapest, reading, widths, paragraph.

The checker's own: most (`MOST_UNITS`, `MOST_BREAK_POINTS`), sums, natural, stretch and shrink
(the words of "glue" in section 2, not entries), judged and judge (the brief's "judging a
line"), reckon (the order's word), covered, range, kinds, allowed, takes room and holds
(reading 12's words), advance (the order's "tabs' advances"), position (reading 15), apart,
above, first, kept, alone, own, uneven, lone, loosest, free, fields, index, number, differing,
infinite orders, cut, choice (in comments).

In the cases: row, asked, given, want, control, waiting, read, finish, ten-thousandths.

Guide words used as defined: line, piece, box, glue, break point, tab, class, score, charge,
cost, shortfall, give, strain, standing give, badness, ceiling, size, unit, step, place (along a
line, in `tab_advance`), try, tie order, refusal, start, last-resort break.

## 9. What was run

The crate `verity_breaker` is not in the checker's worktree, so the two Rust files cannot be
built there. They were built in a scratch project outside every repository: a crate named
`verity-breaker` holding only the plain data types of the order, with no functions and no
derives; `crates/numbers` of the worktree by path; the two files taken in by `#[path]`,
unchanged; the root `Cargo.toml`'s `[workspace.lints]`, `clippy.toml`, `rustfmt.toml` and
`rust-toolchain.toml` copied in (cargo 1.98.1).

- `cargo test --test cases -- --nocapture --test-threads=1`, debug build, three times after
  the changes of addendum 3: "test result: ok. 5 passed; 0 failed" each time. Two of the five
  are the delivered tests, `checker_worked_cases` and `checker_cheapest_costed_alone_cases`,
  over 120 rows, 4 of them controls and 4 waiting; three are scratch timings. Every row agreed
  on the first run, both when the checker was first written and after addendum 3's changes.
- A scratch test costed every one of example D's 128 sets alone and listed the legal ones by
  total: 100 legal; 9,930.1330 at ends 11 and 20; then 1,058,602.2869 at ends 8 and 17; then
  100,203,300 at ends 5 and 14. So the plan's "next best" is the next best by the checker too.
- `cargo clippy --all-targets`: finished with no warning on the two delivered files.
- `rustfmt --check --edition 2024` with the worktree's `rustfmt.toml`, on the two files: exit
  0.
- `typos` with the worktree's `_typos.toml`, on the three files and this note: exit 0.

Not run: any gate (the order forbids it here, and the crate is not in the worktree); the map
tool; nextest; any comparison with a build. The count of code lines was taken with a search
for lines that are neither blank nor comment, not with the gate's counter: 493 in `checker.rs`
and 309 in `checker_cases.rs`. The first is above H9's aim of 400 and just below 500, where a
written reason is asked for.

## 10. What the writer had seen

The writer read what the order allows, and addenda 1 and 2 on the lead's word. It opened no
other worktree, no build's code and no case writer's file, and read none of the files the
order bars.

One thing reached it unasked. After the checker's design was settled and before
`checker.rs` was written, the twin builder's report of its stop at task T18 was copied into
the writer's session as background. It names the files the twin had changed, says only the
refusal module was built, and asks two questions about the scheme's interface, the ones
addendum 1 answers. It holds no code and nothing on how a build costs a line or finds its
answer. Addenda 1 and 2 show parts of the builds' interface (`LineFacts::glue_pieces`,
`is_set_at_natural_width`, `Place`, Exact's class numbers and memory). The checker uses none
of them. Whether this leaves the checker independent enough is for the lead and the owner.
Addendum 3, read on the lead's word, answers the writer's own thirteen points and shows no
build's work.
