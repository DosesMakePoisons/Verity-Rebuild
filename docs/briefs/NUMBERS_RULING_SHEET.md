# Numbers: the ruling sheet

**Written 2026-12-05 by the lead. A checklist only; the brief governs.**

The owner rules on `NUMBERS_BRIEF.md` (draft 2) after ChatGPT's second opinion. This sheet
puts its 17 decisions on one page so he can rule in a line, such as "Yes to all but 9 and
17". Each line gives the recommended answer and the other choice. The reasons and the
costs are in the brief's section 1, under the same numbers. Nothing here is ruled.

## The decisions

| # | Question | Recommended | The other choice |
|---|---|---|---|
| 1 | A rule for decimals (new N8) | 18 digits, 0 to 18 places, 1.20 is not 1.2 | None offered |
| 2 | How far a length reaches | Plus or minus 2^53 - 1 units, in 64 bits | The full 64 bits |
| 3 | A ratio's exact limits | Top and bottom stop at 2^63 - 1 | Allow -2^63 on top |
| 4 | What a rounding says was lost | An exact fraction of one step | A double, as before |
| 5 | The cause of a rounding | One of nine fixed names | Start with two names |
| 6 | Directions, and halves | Nearest, down, up; halves away from zero | Halves up, or to even |
| 7a | Quarter turns | Exact, in Numbers; other angles are shape work's | None offered |
| 7b | A flip | A scale ratio with a negative top | A mirror mark, as before |
| 7c | Which way a positive angle turns | First axis toward the second | The other way |
| 8 | One child grid, or one per child | One, the same at any depth | A grid per child |
| 9 | Rounding through nested levels | Once at each level crossed | Once, at the top |
| 10 | Child steps as their own type | Yes, never mixed with lengths | One type for both |
| 11 | How deep step 1 proves nesting | One and two levels; deeper at step 9 | None offered |
| 12 | The range of an angle | -180 inclusive to +180 exclusive | 0 to 360 |
| 13 | Skew | Its own type, strictly between -90 and +90 | One type with angle |
| 14 | A rounding from a double | Yes, one place, in Numbers | Each part rounds itself |
| 16 | A rounded angle out of range | Brought back by whole turns; a skew is refused | Refuse both |
| 17 | Child steps to the unit | 1,000 | 1,024 |

Decision 15 is a pointer to `NUMBERS_GUIDE_CHANGES.md`, not a decision.

## Which ones need the most thought

- **Decisions 2 and 3 change ruled rules** (N1 and N4), so they need his word and cannot be
  taken as read.
- **Decision 17 turns on something only he knows.** No card or note gave a reason for
  1,024. He described the feature as matching a picture or a CAD import "pixel perfect with
  a more precise one at a different scale". Pixels and zooms halve, which suits 1,024: it
  holds ten halvings of a unit, where 1,000 holds three. Drawings in decimal measures suit
  1,000: a nanometre and a thousandth of an inch are whole numbers of child steps. Every
  worked number in the brief is at 1,024, so a yes to 1,000 means two sections worked again
  before the plan.
- **Decision 9 costs exactness.** Rounding at each level can land a point one unit from
  where a single rounding of the exact value would. The other choice keeps exactness, as
  the prototype did, but must refuse at some depth. With decision 8 as recommended, a child
  of a child is on the same grid, so the cost only arises where a level also scales.
- **Decision 7b decides what is saved for every flipped object,** and the Document brief
  builds on it.
- **Decision 14 lets a double into the one part the guide calls "Whole".** None comes out.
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
