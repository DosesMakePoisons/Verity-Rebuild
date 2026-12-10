# Numbers: the ruling sheet

**Written 2026-12-05 by the lead. A checklist only; the brief governs.**

The owner rules on `NUMBERS_BRIEF.md` (draft 3, 2026-12-10). This sheet
puts its 20 decisions on one page so he can rule in a line, such as "Yes to all but 9 and
17". Each line gives the recommended answer and the other choice. The reasons and the
costs are in the brief's section 1, under the same numbers. Only the three decisions under
"Ruled so far" are ruled.

## Ruled so far

The owner ruled on three decisions on 2026-12-10, after ChatGPT's second opinion and the
lead's check of it ("that is a yes to all three recommendations"). The other fourteen are
still unruled, and so are decisions 18 to 20, which draft 3 added for the detail the three
rulings left open. Draft 3 has every worked number at 1,000.

| # | Ruled | In place of |
|---|---|---|
| 9 | The scales of the levels are combined first and the point is rounded once, at the top, wherever the working fits. It is rounded level by level only where it does not. | Once at each level crossed, always |
| 14 | A double reaches Numbers as its raw bits, a whole number, so no double enters the part. The mark "too fine to state" also says which side of the exact value the result lies on. | A double taken in by Numbers; one mark for both sides |
| 17 | 1,000 child steps to the unit. | 1,024 |

**Flagged as debt with decision 17** ("we will document and flag this as tech debt"). At
1,000 a unit halves exactly three times, where 1,024 gave ten. That is to be looked at again
when nested images and hand-offs at higher resolutions, such as deep zooms, are built
(steps 9 and 12). A later change to a finer grid that is a whole multiple of 1,000 loses
nothing; a change to 1,024 rounds every stored child coordinate finer than a unit.

## The decisions

| # | Question | Recommended | The other choice |
|---|---|---|---|
| 1 | A rule for decimals (new N8) | 18 digits, 0 to 18 places, 1.20 is not 1.2 | None offered |
| 2 | How far a length reaches | Plus or minus 2^53 - 1 units, in 64 bits | Plus or minus 2^53; or the wide range, plus or minus 2^63 - 1 |
| 3 | A ratio's exact limits | Top and bottom stop at 2^63 - 1 | Allow -2^63 on top |
| 4 | What a rounding says was lost | An exact fraction of one step | A double, as before |
| 5 | The cause of a rounding | A short list now: `typed`, `scale`, `parent_grid` (and `working_limit` with 19); later parts add theirs | All of the guide's causes now (draft 2's recommendation) |
| 6 | Directions, and halves | Nearest, down, up; halves away from zero | Halves up, or to even |
| 7a | Quarter turns | Exact, in Numbers; other angles are shape work's | None offered |
| 7b | A flip | A scale ratio with a negative top | A mirror mark, as before |
| 7c | Which way a positive angle turns | First axis toward the second | The other way |
| 8 | One child grid, or one per child | One, the same at any depth | A grid per child |
| 9 | Rounding through nested levels | **Ruled 2026-12-10:** once, at the top, wherever the working fits | |
| 10 | Child steps as their own type | Yes, never mixed with lengths | One type for both |
| 11 | How deep step 1 proves nesting | One and two levels; deeper at step 9 | None offered |
| 12 | The range of an angle | -180 inclusive to +180 exclusive | 0 to 360 |
| 13 | Skew | Its own type, strictly between -90 and +90 | One type with angle |
| 14 | A rounding from a double | **Ruled 2026-12-10:** one place, in Numbers, taking the double's raw bits; the mark says which side | |
| 16 | A rounded angle out of range | Brought back by whole turns; a skew is refused | Refuse both |
| 17 | Child steps to the unit | **Ruled 2026-12-10:** 1,000 | |
| 18 | How Numbers makes 9 possible | An exact fraction carried up one level at a time and rounded once (up to 127 bits) | Multiply the levels' ratios, then scale once (63 bits; a middle origin rounds apart) |
| 19a | What rounds when the working does not fit | Only the level where it stops fitting | The whole chain, level by level |
| 19b | The cause given to that rounding | Its own, `working_limit` | Reuse `parent_grid` |
| 19c | A walk asked for down or up that does not fit | Refused | Turn the middle direction round where the scales above are negative |
| 20 | The mark "too fine to state" | Four names: the side and the size | Two names, the side alone; or an exact description and no mark |

Decision 15 is a pointer to `NUMBERS_GUIDE_CHANGES.md`, not a decision.

## Which ones need the most thought

- **Decisions 2 and 3 change ruled rules** (N1 and N4), so they need his word and cannot be
  taken as read.
- **Decision 17 is ruled; this note is kept for the record.** No card or note gave a reason for
  1,024. He described the feature as matching a picture or a CAD import "pixel perfect with
  a more precise one at a different scale". Pixels and zooms halve, which suits 1,024: it
  holds ten halvings of a unit, where 1,000 holds three. Drawings in decimal measures suit
  1,000: a nanometre and a thousandth of an inch are whole numbers of child steps. Every
  worked number in the brief is at 1,024, so a yes to 1,000 means two sections worked again
  before the plan.
- **Decision 9 is ruled otherwise; this note is kept for the record.** Rounding at each level can land a point one unit from
  where a single rounding of the exact value would. The other choice keeps exactness, as
  the prototype did, but must refuse at some depth. With decision 8 as recommended, a child
  of a child is on the same grid, so the cost only arises where a level also scales.
- **Decision 7b decides what is saved for every flipped object,** and the Document brief
  builds on it.
- **Decision 14 is ruled:** no double enters Numbers; it takes the raw bits.
- **Decision 19c departs from the ruling's wording** (added 2026-12-10). The ruling says a
  point is rounded level by level where the working does not fit. The brief writer proposes
  that for down or up the walk is refused, because a middle rounding can land on the wrong
  side: 0.5 down is 0, and 0 times -1/1 is 0, above the exact -0.5.
- **Decisions 18 to 20 have had no second opinion** (roster W4), and draft 3's new numbers
  have had two checks: the brief writer's script and a sample recomputed by the lead.
- **Decision 6 has a cost the brief does not state** (added 2026-12-10). Halves away from
  zero keep a flip an exact mirror, but leave spacing one unit uneven where a row crosses an
  origin; halves toward plus infinity do the reverse. The recommendation stands. The worked
  case is gap 1 of `BLIND_PROPOSAL_GUIDE_GAPS.md`.

## What follows a ruling

1. The lead writes each ruling into the brief and the guide, with the date, and redrafts
   `NUMBERS_GUIDE_CHANGES.md` to match.
2. The gate program is tightened so that the tests of Numbers cannot use the stand-in
   engine, which the gate allows today and the brief forbids.
3. The planner fixes the public interface and the task list. The agreement check runs.
4. The case writer, the builder and the twin builder start, each apart from the others.
