# The causes of rounding: one list

**Drafted 2026-12-10 from the briefs' own rules. Six causes are ruled: the four of step 1,
`line_badness` and `line_place` (see below). The other six are proposed, and each is ruled with
the part that first uses it.** Amended 2026-12-20, when the owner ruled the two line operations
in Numbers ("yes, rule the eight, commit and push, but tech debt it"; guide N3, ruled
2026-12-19).

The owner ruled for this list on 2026-12-10 (`BRIEFS_RULING_SHEET.md`, questions 11 and 12). Every
rounding in Verity carries one cause: a short fixed name for the reason the caller rounded (guide
N3). This file gathers what the briefs say each cause means and which one a rounding carries where
two could both describe it. It adds no rule. Where the briefs' words differ, it says so and does
not choose. No cause goes into Numbers before the part that first uses it is built, with one
exception: `line_badness` goes in with the two line operations, which the guide's build order
(section 10, step 11, ruled 2026-12-20) extends Numbers with before the breaker is begun.
`line_place` is already in Numbers. Each of those two operations fixes its cause, so a caller
never names it.

Short names: "Numbers" is `NUMBERS_BRIEF.md`, ruled; "Document", "shape work", "seam" and
"placement" are those briefs as they stood on 2026-12-10 (drafts 4, 3, 2 and 2).

## The twelve causes

| Cause | What it is for | First used by | Step | Where its rule is | Ruled? |
|---|---|---|---|---|---|
| `typed` | A number the author typed, made a length or an angle | Numbers | 1 | Numbers decision 5, Rnd 5 | Yes |
| `scale` | A size or an offset times a scale ratio, where the result stays on its own page | Numbers | 1 | Numbers decision 5, Rnd 5 | Yes |
| `parent_grid` | A point brought onto its parent's grid, as when a thing is placed on a page | Numbers | 1 | Numbers decision 5, Rnd 5, Chi 12 | Yes |
| `working_limit` | The middle rounding of a walk whose exact working would not fit, and nothing else | Numbers | 1 | Numbers decision 5, Rnd 5, Chi 12 | Yes |
| `formula` | A rounding that a formula's own instruction orders | Document | 2 | Document decision 41, Val 6 | Proposed |
| `shown` | A rounding made only to show a value; the result is never stored | Document | 2 | Document decision 41, Val 13 | Proposed |
| `outer_box` | One edge of the upright box round a thing, moved outward to a whole number | Shape work | 7 | Shape work decision 14(b), Cau 2, Cau 5 | Proposed |
| `bake` | A number that a baking of shape work hands back to be stored | Shape work | 7 | Shape work decision 14(b), Cau 3, Cau 6 | Proposed |
| `line_place` | A position along a line, rounded to the nearest, once from the running total: where a text engine sets a letter, a caret stop or the start of a centred line, and each place when Numbers shares a length by weights | Already in Numbers, and in use by the text seam, the stand-in and the window (plan `NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`, 7.3); Numbers' sharing by weights is the new use | In use now; its ruling and wider meaning are of 2026-12-19 | Guide N3; Numbers Lin 7; seam decisions 10 and 23, Cau 1, Cau 2 | **Yes, 2026-12-19**; see below |
| `line_badness` | The badness of a line: one hundred times the cube of the size of its strain, rounded once to the nearest hundredth, never more than 10,000 | The breaker, in the text engine; Numbers holds it first | 11 (Numbers is extended before it) | Guide N3; Numbers Lin 2, Lin 3 | **Yes, 2026-12-19** (the cause); the operation 2026-12-20 |
| `room_size` | A size or a box edge brought from child steps to units, to ask the engine about text | Placement | 9 | Placement decision 17(b), Cau 1, Cau 3 | Proposed |
| `grid_move` | A stored number restated in units when its object leaves the child grid | Placement | 9 | Placement decision 17(b), Cau 1, Cau 3 | Proposed |

**The one rule behind every line below.** A cause names the question that asked Numbers for one
rounding, and one rounding carries one cause (shape work Cau 1; Document decision 41; seam Cau 1;
placement Cau 2). Where two parts round one after the other there are two roundings, each with its
own cause and its own loss, and neither wins.

## Pairs where one rounding could be called either

Twelve pairs. The second column is the one it carries.

| The pair | Which wins | Why | From |
|---|---|---|---|
| `scale`, `parent_grid` | `parent_grid` where the result lands on the parent's grid; `scale` where it stays on its own page | The ruled meanings say so, "scaled on the way or not" | Numbers Rnd 5 |
| `scale`, `working_limit` | `working_limit` | It is the middle rounding of a fallback and nothing else is | Numbers Rnd 5, Chi 12 |
| `scale`, `outer_box` | `outer_box` | The ratios are worked inside the walk, and nothing is rounded for their sake | Shape work Cau 5 |
| `scale`, `bake` | `bake` | A baking works the ratio into a stored number; `scale` is for scaling with no baking | Shape work Cau 6 |
| `scale`, `line_place` | `line_place` | A letter's width is a size times a ratio, but is not rounded by itself | Seam Cau 2 |
| `scale`, `room_size` | `room_size` | No ratio is in a question about text | Placement Cau 3 |
| `scale`, `grid_move` | `grid_move` | One in 1,000 is the grid's, and is not a scale | Placement Cau 3 |
| `parent_grid`, `outer_box` | `outer_box` | An edge is also a place on the grid, but `parent_grid` is left to placed points | Shape work Cau 5 |
| `parent_grid`, `bake` | `bake` | The place is the same, but a baked one is stored | Shape work Cau 6 |
| `parent_grid`, `room_size` | `room_size` | It is a size or an edge, not a place | Placement Cau 3 |
| `parent_grid`, `grid_move` | `grid_move` | The result is stored | Placement Cau 3 |
| `bake`, `grid_move` | `bake` if any level is worked into the number; `grid_move` if none is | A change of grid on the way through a level is part of that one rounding | Shape work Cau 6; placement Cau 3 (they agree) |

## Pairs that round the same thing in turn

Nine pairs. Each is two roundings, and neither wins.

| The pair | What each has | From |
|---|---|---|
| `parent_grid`, `working_limit` | The middle of a walk is `working_limit`; the top is `parent_grid` | Numbers Chi 12 |
| `outer_box`, `working_limit` | The middle is `working_limit`; the edge at the top is `outer_box` | Shape work Cau 5 |
| `bake`, `working_limit` | The middle is `working_limit`; the baked number is `bake`; the report shows both | Shape work Cau 6 |
| `outer_box`, `room_size` | Shape work rounds the edge first; on the child grid placement work then takes it to units | Shape work Cau 5; placement Cau 3 (they agree) |
| `line_place`, `room_size` | The room is rounded before the question; the letters after it | Seam Cau 2; placement Cau 3 (they agree) |
| `line_place`, `parent_grid` | The letter is set in its line; the line is then carried to its page | Seam Cau 2 |
| `line_place`, `bake` | The letter is set in its line; if text is ever baked, each outline point is `bake` | Seam Cau 2; shape work Cau 6 (they agree) |
| `formula`, `shown` | A formula's own roundings first; then the one that shows its answer | Document decision 41 |
| `shown`, `line_place` | The digits are rounded first; then each letter of them is set | Document decision 41; seam Cau 2 (they agree) |

## Pairs that never meet

The other 45. No rounding could be called either, so no rule is needed; each is here so that all 66
are counted.

| Cause | Never meets | From |
|---|---|---|
| `typed` (11) | Any other. A typed number is rounded when it is typed, before anything is worked from it | Numbers Rnd 5 for the three of step 1; Document decision 41; shape work Cau 5, Cau 6; seam Cau 2; placement Cau 3; and `line_badness` below |
| `formula` (8) | `scale`, `parent_grid`, `working_limit`, `outer_box`, `bake`, `line_place`, `room_size`, `grid_move` | Document decision 41, and each of the other three briefs for its own |
| `shown` (7) | The same, but `line_place`, which is above | The same |
| `outer_box` (3) | `bake`, `line_place`, `grid_move` | Shape work Cau 5; seam Cau 2 and placement Cau 3 agree |
| `working_limit` (3) | `line_place`, `room_size`, `grid_move` | Seam Cau 2; placement Cau 3 |
| `room_size` (2) | `bake`, `grid_move` | Shape work Cau 6; placement Cau 3 |
| `line_place` (1) | `grid_move` | Seam Cau 2; placement Cau 3 |
| `line_badness` (10) | Every other: `scale`, `parent_grid`, `working_limit`, `formula`, `shown`, `outer_box`, `bake`, `line_place`, `room_size`, `grid_move`. A badness is a score, not a length, and no brief has another cause rounding it | Guide N3; Numbers Lin 2. No other brief names a pair with it; the brief writer reads them as never meeting, and the owner has not ruled that reading |

## Where the briefs' words differ, or are silent

- **`line_place` is ruled, with a wider meaning (2026-12-19).** The owner ruled that it is the
  name for rounding a position along a line, to the nearest, taken once from the running total,
  and that sharing a length by weights rounds under it ("yes, rule both, but tech debt it";
  guide N3; Numbers Lin 7). The seam's own meaning, a letter, a caret stop or the start of a
  centred line, is one use of it. The text seam's ruling sheet (`TEXT_SEAM_RULING_SHEET.md`,
  rows 11 and 12) had recorded `line_place` as waiting, to be ruled with that brief and built
  with step 8, with nothing added to Numbers before. That is overtaken: `line_place` was already
  in Numbers and in use by the text seam, the stand-in and the window (plan
  `NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`, 7.3). What is new is its ruling and its widened
  meaning, and sharing by weights as a use. The seam brief's pair rules above stay as that
  brief states them.
- **`line_badness` is new on this list (2026-12-20).** Its name is the text engine brief's
  decision 52, and guide N3 rules the cause. It is for no other rounding.
- **No pair has two different winners, and no pair of the 66 is without an answer.**
- **Eight pairs were worded two ways, with one outcome, and the wording now agrees** (2026-12-10,
  after the second cross-read). They are `formula` and `shown` against each of `outer_box`, `bake`,
  `room_size` and `grid_move`. Document decision 41 had put the other cause in a column "Which
  wins", where shape work Cau 5 and Cau 6 and placement Cau 3 said the two never meet. Document's
  table now says "never meet" for these and for every other pair that the table above lists so, and
  placement Cau 3 uses the same two words. No outcome changed.
- **The ruled words of `parent_grid` are wider than its use.** Numbers Rnd 5 gives it "any rounding
  that brings a point onto its parent's grid", and Numbers Chi 12 names it for the top of every
  walk. Shape work gives the top rounding of a box edge `outer_box` and of a baked point `bake`.
  Numbers decision 5 allows a later cause to bring such a rule, so this is no conflict; but Rnd 5
  and Chi 12 need the words "unless a later cause in this list takes it" at step 7. Both are ruled,
  so the change of words needs his yes with the shape work brief.
- **For `typed` against `scale`, `parent_grid` and `working_limit` the only source** is Numbers Rnd
  5, which says that the four meanings do not overlap. It does not take the pairs one by one.
- **Roundings that have no cause yet.** Not on this list, and each for its own part's brief (Numbers
  Rnd 5 says so): the one rounding when a drag or a turn is let go (guide T4; the window, step 10),
  which Document decision 4 and placement's session step 8 both lean on; and an importer's (guide
  I5 to I7, step 12), which shape work Apt 5 leaves to its caller.
