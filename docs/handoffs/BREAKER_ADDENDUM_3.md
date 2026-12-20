# Addendum 3 to the breaker's first orders

**For all four agents of step B1b: the builder, the twin builder, the case writer and the writer
of the checker. The same text goes to each. Written 2026-12-20 by the planner, on the lead's
order, after the checker's writer listed thirteen points where the rules were silent. It amends
your order where it says so, after addenda 1 and 2; everything else stands.** Each new reading
is the lead's, not the owner's words. Where a source already settles a point, it is cited. Two
points are held open for the owner. No refusal, no word and no change to the interface is added.

## The points, one by one

1. **A line too wide with nothing to shrink** (its shortfall below nought, its give nought). The
   brief says such a line is "not possible in the ordinary search" and gives it no score. This
   is a gap, so it gets reading 25.
2. **The paragraph's end is a taken break.** Settled: the brief, section 6, "A forced break:
   always taken", and ruling A5, "spaces at a break that is taken take no room". So glue at the
   end of the last line takes no room (reading 12), and a last word followed by a space holds no
   glue that takes room.
3. **Glue at the paragraph's beginning takes room.** Settled by ruling A5: glue takes no room
   only at a taken break, and none stands before the paragraph's first piece. The task list's
   phrase "glue at the start of a line" means a line that starts after a taken break.
4. **"No give" is the give the shortfall selects.** Settled: the brief, section 4, defines a
   line's give as its stretch when the shortfall is above nought and its shrink when it is
   below. So a line that falls short, with shrink and no stretch, has no give (readings 6 and 9).
5. **A free last line that falls short comes before readings 6 and 9.** Settled by example C:
   its last line `i`, a lone word, costs 100 + 2,500 in the cheapest set, 11,812.6738, so it is
   scored as a free last line and not as a lone word. Whether such a line can be set whatever
   field 4 says is a gap, so it gets reading 26.
6. **Whether a line can be set does not depend on its break's kind.** Settled: the brief's
   section 4a gives Exact's answer to question 1 by the strain and the give alone. A break the
   try does not allow is never taken by the try, but a line ending there is still judged the
   same way.
7. **Which give is tested against the declared ranges.** This is a gap, so it gets reading 27.
8. **Where the standing give stands on a line.** This is a gap, so it gets reading 28.
9. **A field 4 past what Numbers' badness takes.** This is a gap, so it gets reading 29.
10. **No widths, and "no more room".** Settled: the brief, section 6, and the distributor brief's
    decision 13: "an empty list of widths with 'no more room' sets no line". The right answer
    is no lines and a total of nought.
11. **The lone-last-word charge.** Two parts:
    - Whether a paragraph's only line pays it is **held for the owner** (below). That covers
      the empty paragraph, a one-line paragraph, and the box 9, the hyphen of 2 and the box 1,
      whose one line costs 100 without the charge and 2,600 with it. Until he rules, reading 7
      stands as written, and no case pins any of these totals.
    - A line that holds no box is not a line of any set. Settled: the task list, section 4.4,
      says "every line takes at least one box". The one exception is the empty paragraph's one
      line (ruling A5).
12. **The order of the checker's own refusals** is the checker's. No rule of the breaker turns
    on it, and no case pins it.
13. **The headline preset's fields 10 and 11.** The brief gives the headline only a line charge
    of 1 and a judged last line. `TEXT_ENGINE_PLAN_2026-12-19.md`'s table of presets gives 0
    for uneven neighbours and 2,500 for a lone last word, as today's window has them. The
    preset itself waits for step P1, so it is **held for the owner**. Neither charge applies in
    the set that costs 68.45, so that figure stands either way.

Three more points from the same list:
- **64,128.76** is exactly 64,128.7616. A cost counts ten-thousandths, so it is
  `Cost(641_287_616)`, and the brief now shows both.
- **Example A with a free last line** costs the square of the line charge, 100, not the line
  charge alone.
- **"Very tight"** in the plan's example C is the class tight. There are four classes.

## The new readings

25. **A line too wide with nothing to shrink** (its shortfall below nought and its shrink
    nought) cannot be set. If first fit keeps it as an overrun, its score is 10,000.00 and its
    class tight.
26. **A free last line that falls short can be set**, whatever field 4 says and whether or not
    it holds glue. It scores nought and is classed normal (reading 8).
27. **The give tested against the declared ranges** is the one the shortfall selects: the
    stretch when the shortfall is above nought, the shrink when it is below, and none at a
    shortfall of nought. It is tested even on a free last line, whose stretch is not used.
28. **The standing give stands after the line's last piece**, as its place as the last weight in
    sharing already says. Its natural width moves no piece's place and no tab's start. It is
    counted only in the place where the line ends.
29. **Field 4 is an exact fraction above nought whose top and bottom are each at most 2^37.**
    `Exact::new` refuses a larger one with `setting_range`, since no strain past 2^37 can be
    scored by Numbers. This narrows the range ruled in A3 at Numbers' own limit, and the owner
    is told.

## Held for the owner

- **Does a paragraph's only line pay the lone-last-word charge?** Plainly: should a heading, or
  any paragraph that fits on one line, or an empty one, be charged for "a word alone on the last
  line"? The plan's definition says no: "the last line of a paragraph holds one word, and is not
  the only line". Reading 7, as written, says yes. A last line that is one hyphenated word, with
  no space in it, counts as one word under both, so it pays when the paragraph has more lines.
- **The headline preset's charge for uneven neighbours and for a lone last word:** 0 and 2,500,
  as the plan's table and today's window have them, or numbers of the owner's own.

## The cases this adds (case writer)

- Through Exact's trait: a line with a shortfall below nought and no shrink cannot be set,
  scores 10,000.00 and is `Class(0)` (reading 25).
- A paragraph of two lines whose last line is a word followed by a space: the space takes no
  room, and the lone-last-word charge applies.
- A paragraph that begins with glue: its first line's natural width includes that glue.
- A line that falls short, with shrink and no stretch: no give (readings 6 and 9).
- A free last line that falls short, with field 4 set: it can be set (reading 26).
- A line ending at an added hyphen, asked through the trait: judged by its strain alone.
- A free last line whose stretch passes 2^37 is ruled out alone. A line with a shortfall of
  nought whose stretch passes 2^37 is not (reading 27).
- A tab on a line with a standing give of natural width above nought: the tab's stop does not
  move, and only the end place counts that width (reading 28).
- Field 4 at 2^37 over 1 accepted, and at 2^37 + 1 over 1 refused with `setting_range`; and
  likewise for its bottom (reading 29).
- None that pins the lone-last-word charge on a paragraph's only line, or the box 9 case's
  total, until the owner rules.

## What it means for the checker

Every settled point above says what a right answer is. Two of them differ from the checker's
notes, and the checker's writer changes them:
- With no widths and "no more room", the right answer is a set of no lines and a total of
  nought, not a refusal.
- A set holding a line with no box, other than the empty paragraph's one line, is not a set:
  `cost_of_set` refuses it with `NotASet`.

Reading 11's held part stands as reading 7 is written, so the checker keeps its 2,600 for now,
and its writer marks it as held. The checker's fields 10 and 11 for the headline are held too.
They do not move 68.45.

## What to do now

Take these in as part of your current task, and say in your report that you took in addendum
3. Do not report a check you did not run.
