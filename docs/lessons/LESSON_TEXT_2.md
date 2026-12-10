# Not found: L131 word overruns, half-unit test, rounded-up height case; L133 older edge test

Lesson card Text 2: Typst's doubles and the placer. Everything else is answered. In full, the
parts not found are: L131, by how many units each too-wide word ran past; a test of the half unit
the simple placer allows; a case where a line's height rounded up moved it to the next frame.
L133, a test in the older system of where a justified line ends. (L132 also reports that no file
saved under numbers 4 to 7 was found.)

Date: 2026-12-10

Repository: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9. Nothing there was changed.

## What I read

- Newer engine, code: `verity-engine/src` `distributor.rs`, `spacing.rs`, `rounding.rs`,
  `length.rs`; all of `verity-layout/src` except the preview's difference count; all of
  `verity-placer/src`; `verity-fonts/src` `width.rs`, `joined.rs` and the head of `widths.rs`;
  `verity-witness/src` `page_diary.rs` (in part), `recovery_inputs.rs`, `checked_frame.rs`;
  `verity-package/src/diary.rs`; `verity-shell/src/native` `poured.rs`, `saved_pour.rs`,
  `route.rs`, `typst_text.rs`, and the routing, diary, opening and choice parts of
  `new_engine.rs` and `inspector.rs`.
- Newer engine, tests: `verity-engine/tests` `spacing.rs`, `ligatures.rs`, `division.rs` and
  `distributor.rs` (in part); `verity-layout/tests` `checked_pour.rs`, `line_agreement.rs`,
  `settled.rs` (in part); `verity-fonts/tests` `unrounded.rs`, `joined.rs`;
  `publication_cases.rs`, `tide_register.rs`, `route_census.rs` in the shell (in part).
- History on main: every commit that changed the rules number (2b23bd708, dd5b5f02c, 2629da342,
  8ca89cd54, b11fe7812, e19e4c9ec, 57b934a97, 6240c924a), and the line check's life: b780062ea,
  fea7f05fa, e8cfec3b6 (made) and 28c231951 (removed).
- Older system: `pubapp-validation/src` `typst_adapter.rs`, `rebreak.rs`, `emit.rs`,
  `composer.rs`, `result.rs` (in the parts on numbers); `pubapp-vocabulary/src` `layout.rs`,
  `unit.rs`; ledger rows P8-315, P8-448, P8-454, P8-696, P8-772.
- Nesting prototype: `spikes/typst-child-r10/src/proof.rs` and `scene.rs`; card B (L18, L26).
- Outside notes, in `verity-audit-reports\simplicity-audit`: the first, second, R1 and R9
  reports and the blinded review of PROTOTYPE_WHOLE_UNIT_COMPOSER; the build and repair reports
  VERITY_ENGINE_COMPOSER_SLICE2 and SLICE3; VERITY_ENGINE_TYPST_T1_MEASUREMENTS;
  VERITY_FIRST_FIT_BOUNDARY_COMPARISON; VERITY_TYPST_ONLY_NATIVE_WINDOW_BRIEF.

This card holds no old code.

Sources: [code], [test], [note]. "[note, outside: X]" is a note outside the repository, by the
start of its file name. A unit is 1/50,800 point (the old notes also say qEMU). "Nearest" always
means a half goes away from zero.

## Words needed first: the newer engine had two placers and three ways to set text

- **The simple placer** (old name: the distributor; its rules are named simple-1). It breaks
  lines itself and places letters in whole numbers. It never calls Typst. The rules number 1 to 8
  belongs to it alone. [code: `distributor.rs`]
- **The line placer** (`verity-placer`). It took line breaks from Typst, shaped the letters again
  itself with another library (Rustybuzz 0.20.1) and placed them by exact sums. It had no rules
  number. [code]
- **The line check** compared the line placer with Typst. Commits of 2026-11-23 added
  it and one of 2026-11-24 took it out. [note: b780062ea, e8cfec3b6, 28c231951]
- At this commit the window sets text by Typst's own places, rounded to units (the "pour"). The
  simple placer is kept for text with a widening, an adjustment or a line-start mark, for a
  colour change inside letters the font joins, and for an edited PDF text with a tab. [code:
  `place_by_route`, `engine_mark_reason`]
- `verity-placer` is still a crate and its own tests still run in the gate, but no product crate
  depends on it. [code: whole tree searched for its name; only the workspace list, `VERIFY.bat`,
  one dependency test and its own manifest name it]

## L130. What Typst handed back, where it became whole, and what was worked afresh

### Newer engine: what Typst handed back

Typst returns a tree of placed items. Every distance in it is a double. [code: `lib.rs`,
`derive.rs`]

| Thing | Type and measure from Typst | What the engine did with it |
|---|---|---|
| Where a piece of text starts, across and down | double, points | start of the pen |
| A drawn shape's advance | double, part of the text size | times the size, summed as doubles |
| A drawn shape's offset, across and up | double, part of the text size | added to the pen |
| A shape's number in its font | whole number, 16 bits | kept |
| The text a shape stands for | 16-bit byte range | checked against the typed text |
| Text size | double, points | settled lane only; the pour used the typed size |
| A font's axis setting | 32-bit float | kept by its bits |
| Height of the laid-out area | double, points | settled lane only |
| Where a line breaks | not a number | worked out, see below |
| Where a line's letters stand | double, points | pour: only to take away, see below |

- Line breaks: Typst gave a marker at the start of each line, and each shape carried a link to
  the piece of text it came from plus a 16-bit offset. The engine rebuilt each line's range of
  typed text from those, and refused a line whose shapes did not cover the text without a gap.
  [code: `recorded.rs`, `prove_lines`]

### Newer engine: where doubles became units

- One door, named `to_length`, took every double. It rounded to the nearest unit, with the cause
  "settled Typst geometry". The rounding was decided on the exact binary value, in 128-bit whole
  numbers, not on a product of doubles. [code: `lib.rs`, `length.rs`]
- The pen was kept as a double for the whole piece of text. Each shape's left edge, its height,
  and the pen before and after it were each rounded once from the running double. So roundings did
  not add up along a line. [code: `collect_runs`, `Proof::item`]
- **Was the loss handed back? No, dropped.** The length door hands back the part rounded off and
  the cause; `to_length` keeps only the value. [code]
- In the pour's first step each place was held twice, as the double and as units
  (`Coordinate`). The next step copied only the units. The doubles are read by one test fixture.
  [code: `typst_line`; test: `continuation_fixture.rs`]
- From 2026-11-23 to 11-24 a line that failed the line check had its doubles saved, bit for bit,
  in the page diary. New diaries leave that list empty; the reader still accepts it. [note:
  e8cfec3b6, 28c231951; code: `checked_frame.rs`, `saved_pour.rs`]
- Going in: a frame's width and each indent went from units to points as a double by one
  division. [code: `to_abs`] Not every unit count is exact as a double (card A, L10).
- Letter spacing and word spacing are held as exact ratios of the text size. For Typst each
  became a double: the size in points times the ratio worked as a double. No record was kept.
  [code: `paragraph_content`]

### Newer engine: heights of lines

Two different answers, by lane:

- **The pour did not use Typst's line heights.** Each line's letters stand 4/5 of its largest
  text size below the line's top, and the next line's top is 7/5 of that size below this one.
  Each is an exact fraction rounded to the nearest unit. A line fits a frame when the place its
  letters stand is at or above the frame's bottom, to the unit. [code: `line_box`, `slot_for`]
- The only vertical numbers the pour took from Typst were each shape's height less the height of
  its own line, both rounded first and then subtracted. [code: `typst_line`]
- **The settled lane** (at this commit only table cells reach it; the code for short texts and
  their typing preview is still there) used Typst's own places down the frame and its area
  height, each rounded to nearest. [code]

### Newer engine: what was not taken from Typst but worked afresh

The simple placer took nothing from Typst. It worked out [code: `distributor.rs`, `width.rs`,
`joined.rs`, `spacing.rs`]:

- A letter's width: the font's whole-number advance times the size in units, divided by the
  font's units per em. The rounded width and the part rounded off are both kept, and the placer
  uses the exact value.
- Letters joined into one shape: which letters, and the shape's advance, read from the font's own
  list of standard ligatures (the feature `liga` only).
- Line breaks, each left edge, tab stops (every 1,828,800 units, 36 points).
- A line's height: the largest size and a fifth again, rounded **up**. The fifths of a unit added
  are kept with the line. Letters stand one full size below the line's top.
- It did no kerning. [code]

The line placer took Typst's breaks and chosen fonts and worked out every advance, offset, left
edge and space itself, in exact fractions. [code: `verity-placer`]

Tests for the widths before rounding: `a_width_rounded_down_is_that_much_more_before_rounding`,
`a_width_rounded_up_is_that_much_less_before_rounding`, `a_width_that_needed_no_rounding_is_itself`,
`a_width_in_a_font_of_2048_units_keeps_its_own_parts` (verity-fonts `tests/unrounded.rs`).
A width of 0.556 of 457,200 units is 254,203.2, kept as 254,203 and 1/5. [test]

### Older system

- It read the same things from Typst: a text piece's place (double, points), its size (double,
  points), each shape's advance and offset (double, part of the size), the font's height above
  and depth below the line, page width and height (doubles, points). [code: `typst_adapter.rs`]
- **None of them became a whole number.** The layout result holds doubles in points and parts of
  the size. A run's width is the sum, in doubles, of its advances in points. The layout's
  fingerprint reads the bits of each double. [code: `layout.rs`]
- Whole numbers appear only as keys for comparing, and the loss is dropped each time [code]:
  - runs are grouped into lines by their height rounded to a millionth of a point;
  - the "did this paragraph change shape" check rounds heights and left edges to a thousandth of
    a point (`rebreak.rs`).
- Going in, a page's width and height were put on the older grid of 1/65,536 point, to the
  nearest, and written out to Typst exactly as a decimal. Text sizes, spacing and gaps were
  doubles written to six decimal places. [code: `exact_page_pt`, `emit.rs`]
- One number was worked apart from Typst's answer: the distance between two lines of body text,
  a double, from the font's capital height plus the leading, times the size. Test
  `the_emitters_body_line_is_the_engines_body_line` holds it within 0.001 pt of the commonest
  distance Typst laid out, over more than 100 gaps. [code, test]

### Nesting prototype

- It took each shape's final place, across and down, as a double in points, with advances and
  offsets summed as doubles first. Each was split exactly into a whole step, rounded down, and a
  leftover fraction that was kept in a side file. Nothing was lost on the way in. The rounding on
  the top page dropped its loss (card B, L18). [code: `proof.rs`, `scene.rs`]
- It read no advance or line height out, and worked none afresh. [code]

## L131. Did Typst's doubles and the units disagree?

Short answer: yes, by at most 1 unit on a left edge; never by a line that Typst accepted as
fitting and that the exact sums put past the edge by more than Typst's own tolerance; and by a
whole line in a frame in three measured cases. Nothing was ever squeezed or broken again because
of units. The disagreeing line was drawn at one side's places.

### A line Typst said fits, but too wide in units

- **Typst's own tolerance is 1/25 of a unit** (0.0001 of its inner step, 127 steps a point). The
  line check allowed the same 1/25 and no more. [note, outside: PROTOTYPE..R1_R9; code at
  fea7f05fa] Tests, removed with the check on 2026-11-24:
  `right_pen_at_the_allowance_agrees`, `right_pen_just_beyond_the_allowance_fails` (2/49 of a
  unit over), `right_pen_a_unit_beyond_the_frame_fails`. [test at fea7f05fa]
- **Punctuation that hangs past the edge.** With Typst's default settings, 92 of 587 measured
  lines ended past the frame, and both sides agreed on it. Typst does this on purpose. [note,
  outside: PROTOTYPE..R1_R9] Two of them, Times New Roman 12 pt, justified:

| First line | Frame, units | Past the edge, units | With hanging off |
|---|---:|---:|---|
| "A calm day." | 3,149,600 | 602,615/32 (about 18,832) | 3,298,825/32 short of the edge |
| "The mi" and an added hyphen | 3,048,000 | 7,145,655/64 (about 111,651) | exactly on the edge |

  The engine then turned hanging off for every paragraph; all 587 lines passed, with the same
  line breaks. [note, outside; code: `derive_geometry`]
- **Words wider than the frame.** With justifying and hyphenation off, 11 measured lines ran past
  the edge: a long word at three widths (3,048,000, 4,572,000 and 6,604,000 units) and 8 in
  other strings. Typst and the line placer both put them past. [note, outside:
  VERITY..SLICE2_REPORT] The overrun of each in units: **not found** in the report (it points to
  a file outside what this card may read).
- **Where whole-unit fitting broke a line differently.** Miriam Libre at a size of 513,001 units,
  frame 2,630,156 units, text "wide word fine enough": the first candidate line was 0.127 of a
  unit too wide. Typst refused it and ended the line at letter 5. The whole-unit prototype, which
  accepted a line when its *rounded* right edge fitted, ended it at letter 10. [note, outside:
  PROTOTYPE..ROUND2] That prototype is not on the main line.
- The simple placer uses that same rule: it compares the rounded right edge with the frame's
  width, so a line may be up to half a unit too wide by the exact sum. [code: `lay_line`] Test of
  the whole-unit side: `a_word_a_unit_too_wide_is_broken` (`tests/distributor.rs`). A test of the
  half unit: **not found** (searched `distributor.rs` and `spacing.rs` tests).

### Left edges

| Compared | Text and font | Result |
|---|---|---|
| Whole-unit prototype, ragged | 15,322 letters: the test magazine, 3 fonts | all 0 units apart |
| Exact sums, justifying on | 22,591 shapes: magazine and test strings | 12 were 1 unit right |
| Line placer in the product, 587 justified lines | the same | 582 exact, 5 within 1 unit |
| Line placer in the product, 615 ragged lines | the same | 603 exact, 1 within 1, 11 past edge |

[note, outside: PROTOTYPE reports, VERITY..SLICE2_REPORT; the ragged sums are arithmetic on its
table] No edge was ever 2 units off in these runs.

- The justified lines 1 unit off were: one line of the magazine story (met in each of three
  scripts), one of a mixed text with Candara, one of the sample paragraph about ovens. [test at
  fea7f05fa: the pinned counts in `line_agreement.rs`]
- One case kept as a test: Antonio at 607,008 units, the alphabet and digits; the 24th shape
  (number 113) stood at 6,117,503 by the line placer and 6,117,502 by Typst. [note, outside:
  VERITY..SLICE3] Test now: `checked_draw_input_keeps_the_one_unit_origin_and_authored_ligature_
  stops` (shell `route_census.rs`), which since 11-24 asks for 6,117,502. [test]
- Along a long line it did not grow: "Wave " 120 times, Miriam Libre at 459,181 units, over 590
  edges, none more than 1 unit off. Test `a_long_line_does_not_drift`, removed 2026-11-24. [test
  at fea7f05fa]
- **Cause:** the two sums are the same to about 1/100,000,000 of a unit; a place that falls near
  a half rounds one way from the double and the other way from the exact fraction. [note,
  outside: PROTOTYPE..R1_R9 gives 1.12 times 10^-8 units as the largest gap at a line's end; the
  link to the 12 edges is this card's reading, the note does not say it]

### What was done with a disagreement

- 2026-11-23 to 11-24: a line was drawn at the **line placer's** places when every shape matched,
  no left edge was more than 1 unit off, the right end was inside the tolerance and no justified
  space was below two thirds of its natural width. Any other line was drawn at **Typst's** places
  [code at e8cfec3b6: `checked_line`] and marked in the window [note, outside: VERITY..SLICE3].
  The sentences the author could read [code at e8cfec3b6]:
  - "agrees with Typst to the unit."
  - "agrees within one unit at N edge(s)."
  - "glyph N differs from Typst."
  - "glyph N differs by +U units." (or minus)
  - "the right pen runs A/B units past the frame."
  - "space N is A/B units wide against C/D naturally, below two thirds."
- Since 2026-11-24: always Typst's places, rounded. The check, its sentences and its tests were
  taken out. Owner's direction: Typst alone chooses line ends and places letters. [note:
  28c231951; note, outside: VERITY_TYPST_ONLY_NATIVE_WINDOW_BRIEF]
- At this commit a pour line that is too wide is **let past the frame's edge, and the pour does
  not say so**: it neither measures a line against the width nor carries a flag. [code:
  `pour.rs`, `poured.rs`, searched for width checks and for the overflow flag]
- A table cell does carry a flag. The cell is tinted; the panel says "The cell text is wider than
  the column."; PDF export is refused with "row R, column C has incomplete text layout". [code:
  `table_panel.rs`, `words.rs`, `pdf_export.rs`]
- The simple placer cuts a word wider than the frame between letters, and places one letter
  wider than the frame alone, past the edge. A space at a line's end may stand past the edge.
  [code; test: `a_letter_wider_than_the_frame_is_placed_alone`]

### Line breaks: simple placer against Typst

- The test magazine, 42 texts, 369 lines each: 6 lines ended elsewhere. They are two lines, each
  met in three scripts: the standfirst, where Typst fitted "so" as well, and the next-issue note,
  where Typst fitted "jams," as well. [note, outside: VERITY..T1_MEASUREMENTS]
- Cause: Typst kerns and the simple placer does not, so Typst's lines are a little narrower. Not
  rounding. [note, outside: same]
- Nothing reconciled them. Which one placed a text depended on its marks, so adding one spacing
  mark could change the breaks. [code: `place_by_route`; the last sentence is a reading of it]

### A frame that held one line more or fewer

The question's premise fits only the simple placer: it rounds a line's height up. The pour rounds
to nearest (see L130).

- **Constant step against Typst's running sum.** Typst rounds each line's place once, so its
  steps vary by a unit within one paragraph (Times New Roman 12 pt: 799,862, then 799,861). A
  layout that adds one rounded step over and over drifted from it by up to 7 units over 14 lines
  (Georgia 24 pt). [note, outside: VERITY..T1, PROTOTYPE..REPORT]
- With frames exactly one first line and two steps high, 243 pt wide, one paragraph over two
  frames [note, outside: PROTOTYPE..ROUND2]:

| Font | Lines by frame, constant step | Lines by frame, Typst | Overflow starts at letter |
|---|---|---|---|
| Georgia 9 pt | 3 and 3 | 2 and 2 | 369 against 246 |
| Georgia 12 pt | 3 and 3 | 2 and 2 | 269 against 178 |
| Arial 12 pt | 3 and 3 | 2 and 2 | 269 against 178 |

  For Georgia 9 pt the frame was 1,544,701 units and Typst's third line stood at 1,544,702: **1
  unit** lost a line in each frame. The other six font and size pairs agreed. Frames 2 units
  taller agreed in all nine. [note, outside: PROTOTYPE..BLINDED_REVIEW, ROUND2]
- **In the product this could not arise from Typst's doubles**, because the pour never used
  Typst's heights. When Typst was given the pour's own first place and step, all 74 places
  compared were equal to the unit. [note, outside: PROTOTYPE..ROUND2]
- But the pour's frames then held other lines than Typst's own flow would give: the same line
  ends, yet 4 of 8 magazine frames and 60 of 120 long-prose frames held different lines. [note,
  outside: VERITY..SLICE3] That is the fixed line box and Typst's own paragraph and lone-line
  rules, not rounding. [note, outside: PROTOTYPE..ROUND2, said of the prototype]
- The pour's edge is pinned to the unit by `exact_bottom_fits_and_a_short_frame_consumes_no_
  source` (verity-layout `tests/checked_pour.rs`): text of 10 pt, a frame of 36 pt holds three
  lines; 1 unit less holds two, and the third starts the next frame. [test]
- A measured case where the simple placer's rounding up moved a line to the next frame: **not
  found** (searched the distributor's tests, the commit messages and the outside notes named
  above). It adds at most 4/5 of a unit a line; at 12 pt it adds nothing. [code]

### Older system

- It kept doubles throughout, so no unit could disagree. Its tolerances are in shape card 3
  (L115).
- Its own disagreement was between two layouts of one text. When a frame gave lines back to the
  next frame, the picture was set again from a shorter text: a justified line 142.006 pt wide in
  the text layer had its second word at 43.61 pt there and 42.40 pt in the picture; 31 lines in
  8 of 534 frames moved, with words about 10 pt left of their text layer. P8-696, open per the
  sweep, which also flags a closure signal. Found by a review; the drawing test
  `every_frame_is_drawn_where_its_text_layer_stands` checks where each run starts and not its
  advances (P8-772, open), so none caught it. [note]

### Nesting prototype

- Nothing to compare: it did not fit lines in units. Text that did not fit its one page was
  refused with "paragraph did not fit its single slot". [code: `proof.rs`]

## L132. The eight rules numbers of the simple placer

All eight are dated 2026-11-17 to 2026-11-21. Each rise is one commit. From 4 on each commit
says that no gate and no review had passed over it when made. [note: commit messages]

Two tests spell the whole name and number by hand, so any rise turned them red until they were
changed: the label cases and the label comparison cases in `tests/distributor.rs` (helpers
`fixed` and `label_of`). No test ties a number to a behaviour. [test]

| No. | Commit, date | What changed |
|---|---|---|
| 1 | 2b23bd708, 11-17 | the first simple placer |
| 2 | dd5b5f02c, 11-17 | spaces and accents after a cut word stay on its line |
| 3 | 2629da342, 11-19 | the unit went from 1/65,536 to 1/50,800 point |
| 4 | 8ca89cd54, 11-21 | letter spacing, word spacing, adjustment, widening |
| 5 | b11fe7812, 11-21 | exact sums along a line, each edge rounded once |
| 6 | e19e4c9ec, 11-21 | spacing as exact ratios; a line may start between units |
| 7 | 57b934a97, 11-21 | letters joined into one shape where a mark is on |
| 8 | 6240c924a, 11-21 | letters joined unless a mark is off |

**2. Faults:** a review found that a line could start with a space after a letter too wide for
its frame. In the test a letter 500 pt wide stands in a frame 100 pt wide and a space follows it.
An accent could also leave its letter. [note; test] Tests (all `tests/distributor.rs`):
`a_space_after_a_lone_letter_too_wide_hangs_on_its_line`,
`the_space_after_each_letter_too_wide_keeps_its_line`,
`an_accent_after_a_lone_letter_stays_with_it`,
`an_accent_that_does_not_fit_after_a_cut_hangs_with_its_letter`. Ledger row: none found.

**3. Fault named:** none; the commit's reason is to keep typed physical sizes exact. One number
it changed: at 12 pt a line's height was 943,718.4 old units, rounded up to 943,719; on the new
grid it is 731,520 with nothing to round. [note; test; the last is arithmetic] Tests:
`a_line_height_that_falls_on_a_unit_rounds_nothing`,
`a_line_height_between_units_rounds_up_and_says_by_how_much` (a size of 609,601 gives 731,522,
up 4/5), `each_line_keeps_how_much_its_height_was_rounded_up`.

**4 to 7** came from rebuilding one page of an imported PDF (NASA Spinoff 2023, page 6, 111
lines) and measuring it against its source. [note: commit messages]

| After number | Lines with marks | Equal to the source to the unit | Worst left edge |
|---|---:|---:|---|
| 4 | 98 | 2 | 23 units |
| 5 | 98 | 9 | 8 units |
| 6 | 98 | 98 | 0 |
| 7 | 111 | 111 | 0 |

- **4. Fault:** the placer moved each letter by its width alone, so a PDF's spacing was lost.
  Differing pixels of the page at 72 dots an inch fell from 158,315 to 20,882. [note] Tests in
  `tests/spacing.rs`: `letter_spacing_moves_every_later_letter_of_its_line`,
  `word_spacing_widens_the_space_and_leaves_the_letters`,
  `an_adjustment_on_one_letter_changes_the_gap_after_that_letter_only`,
  `a_widening_widens_each_letter_it_is_on`,
  `spacing_that_takes_away_more_than_a_letter_is_wide_is_refused_by_name`.
- **5. Fault:** each letter's width and spacing were rounded alone and the roundings added up: no
  width was more than 1 unit out, yet 5,321 of 6,196 letters stood 1 unit or more off and the
  worst stood 23. Tests: shape card 1 (L106) names three; also
  `a_tab_starts_the_adding_again_from_its_stop`.
- **6. Faults:** a frame's corner is a whole unit but the source's lines start between units, so
  letters stood 1 unit apart; and spacing held in millionths could not hold a widening of 9.039
  to 9, which cost up to 8 units. Tests: `a_line_starts_as_far_in_as_its_first_letter_says`,
  `the_part_of_a_unit_a_line_starts_in_is_added_to_every_letter_after`,
  `each_line_takes_its_start_from_its_own_first_letter`,
  `a_line_start_below_nothing_is_refused_by_name`,
  `a_widening_is_brought_to_lowest_terms`.
- **7. Fault:** 13 lines each held one shape standing for two letters, which the placer could not
  set. Tests in `tests/ligatures.rs`: `joined_letters_share_the_joined_shapes_width_equally`,
  `a_share_between_units_is_added_up_exactly`, `a_word_is_not_cut_inside_joined_letters`.

**8. Fault:** the same word was joined or not depending on which placer set it. Typst joined by
default; the simple placer joined only where a mark was on; and a mark set to off was ignored.
Found by a blinded review. The default was taken from InDesign: all 855 measured cases that set
no choice came out joined. [note] Tests: `letters_with_no_ligatures_mark_are_joined`,
`a_ligatures_mark_set_off_joins_nothing`.

### A page placed under an earlier number

What could exist:
- The page diary was first saved on 2026-11-20 (93a33c261), so nothing placed under 1 or 2 was
  ever kept in one on main. The rules number has been stored in it since 01fa1877e, the same day.
  [note: git history]
- One real file made under number 3 is in the tree: `verity-shell/tests/fixtures/diary-v2`. Its
  stored label says "simple-1 version 3". [code: the file's bytes] A real file made under 4 to 7:
  **not found** (the only diary file among the tracked files is that one).

What was compared on opening [code: `page_diary.rs`, `diary.rs`, `new_engine.rs`]:
- The text was placed afresh by the current rules, then compared with the diary: page size, each
  frame's rectangle, and one fingerprint of the frame's placed text (range, marks, each letter's
  left edge and width).
- Apart from that, the lists of ingredients were compared one by one: program, rules, line height
  rule, tab stop, default look, fonts. A changed number was reported **even when no letter
  moved**.

What the author was shown:
- A notice that begins "The page diary differs from the reopened result." and lists the changes.
  The Inspector, under "Last reopen verification", says "The saved page diary differs from the
  reopened result."
- Moved text: "Page P, frame F text placement changed." It did not say by how much.
- A changed number: "Page P, frame F layout input: the placing rules changed from "A" to "B"."
- The form of that last line is pinned for the tab stop, not for the rules, by
  `inspection_reports_a_reopened_layout_change_and_preserves_both_saves` (shell
  `new_engine.rs`). The comparison by name is pinned by
  `identifies_the_saved_program_rules_and_exact_face_that_need_to_be_located`. [test]

What the author was asked: **nothing, for text placed by the simple placer.** The new placing was
shown and the saved one was only reported. The choice below needs every drawn shape saved, which
these diaries did not hold. [code: `Snapshot::changed`] The number 3 file opens with a notice
that holds "has no saved checked glyph and source map for exact replay." and no choice: test
`publication_reads_the_real_v2_package_and_preserves_its_source`. [test]

### The pour's own rules name, and the choice it did offer

The pour carried its own rules text, apart from the eight numbers [code; note: e8cfec3b6,
28c231951]:
- 2026-11-23: "Verity checked placement and authored line box version 1".
- 2026-11-24: "Typst positions and authored line box version 2", when the line placer came out.
- It did not move on 2026-11-26, when breaks at a change of frame width and new indents were
  added (cfc9f22ab, 0386045f5). [note: git history of the text]

On opening a page whose pour had moved [code: `saved_pour.rs`, `new_engine.rs`, `inspector.rs`]:
- If only the rules name differed and every place, font and line was equal, the notice named both
  rules and nothing was asked. Test `publication_reports_a_rule_change_that_keeps_every_position`.
- If any place differed, **the saved placing was shown first**, not the new one. The notice ended
  "Open Last reopen verification in the Inspector to keep the recorded placement or fit the
  document anew."
- Two buttons: "Keep recorded placement" and "Fit document anew". The choice covered the whole
  document, not one text.
- Until the author chose, typing, every other edit and saving were refused with that same
  sentence.
- If the font's file was not the one recorded, the keep button was off and the notice added
  "Exact replay is unavailable." with the reason. The new placing was then shown. Test
  `publication_explains_an_unavailable_recorded_face_and_allows_refit`.
- The choice was an edit in the journal with the whole saved placing in it, so it could be undone
  and it lasted over a save. Test
  `publication_reopen_ruling_survives_save_history_and_reexport` (a shape at 6,117,504 kept
  against 6,117,502 fresh).
- The PDF export command opens a save with no window and asks nothing. If a place differs, it
  writes the PDF from the saved placing. If that cannot be rebuilt it stops, with "The saved
  placement cannot be exported faithfully." and the reason. (corrected 2026-12-10 by cross-check:
  this path was left out) [code: `export_pdf_as` in `new_engine.rs`]
- A kept placing held only while that text, its marks and its frames' rectangles were unchanged.
  After that the text was set by the current rules. [code: the input fingerprint in `restore`]
- **Fault:** a second "keep" could throw away a text kept by an earlier one. Found by a review.
  Test now: `publication_second_keep_retains_first_kept_chain`. Ledger row: none found. [note,
  outside: VERITY_TYPST_ONLY_NATIVE_WINDOW_BRIEF; test]

### Older system and nesting prototype

- Older: no placer, so no such number. It set the text again on opening (card P, L83) and kept no
  settled lines to compare.
- Nesting: no rules number. On reopening it set the paragraph again with Typst and asked for
  equal shapes and leftovers, or stopped with an error (card B, L26).

## L133. Sharing out extra space along a line

### Who did it, and in which type

| Space | Text set by the pour (ordinary text, since 11-24) | Text set by the simple placer |
|---|---|---|
| Justifying | Typst, doubles | never justified |
| Letter spacing | Typst, doubles, from an exact ratio | the placer, exact fractions |
| Word spacing | Typst, doubles, from an exact ratio | the placer, exact fractions |
| Adjustment, widening, line start | not given to Typst; such text goes right | exact fractions |
| A tab | refused: placing stops at the tab | the placer, whole units |
| Hanging punctuation | turned off | none |
| A space at a line's end | Typst trims its width to nothing | keeps its width, may pass the edge |
| Joined letters | Typst joins; the caret part divides | the placer joins and divides |

[code: `derive_geometry`, `paragraph_content`, `distributor.rs`, `spacing.rs`]

- Table cells ignore letter spacing, word spacing and the ligatures mark, and only list them as
  not applied; they are not justified. They do not turn Typst's hanging off. [code: `content`]
- "Placing stops" at a tab: the text before it is kept and the author reads "Text placement
  stopped at letter N." with a reason. [code: `description`; test:
  `a_refused_tab_and_an_overset_begin_at_distinct_proved_positions`]

### Justifying: the rule, and did the shares add up

Typst's rule, as the line placer rebuilt it in exact fractions and as a note measured it [code:
`verity-placer`, `Shaped`; note, outside: PROTOTYPE..R1_R9]:
1. The width to fill is the smaller of the frame's width and the widest natural line of the
   paragraph. So it is not always the frame.
2. Only spaces change: the plain space, the no-break space and the wide East Asian space. Thin
   and en spaces and letters keep their width.
3. Too little room: spaces shrink in proportion to their widths, never below two thirds. This
   happened on ragged lines too (13 of 177).
4. Spare room: spaces first grow in proportion to their widths, up to half again. What is still
   left is shared equally, the same amount for each space.

Example: spaces of 152,400 and 228,600 units on one line became 340,369.921875 and
454,669.921875; each had taken half again and then 111,769.921875. Font Times New Roman, text
"A B C D extraordinary observations follow." with one part at 18 pt, width 46 pt. [note, outside:
same; the text from the test]

- **Line placer: yes, exactly.** The fractions add up to the spare room. No shape took a
  left-over unit: the fractions were carried to the line's end and each left edge was rounded
  once. Tests that still run (verity-placer `tests.rs`):
  `unequal_spaces_share_by_width_then_by_count` (spaces of 6 and 12 become 12 and 21, and the line
  ends on 43 exactly), `a_space_keeps_two_thirds_of_its_natural_advance` (6 and 12 become 4 and 8;
  the line ends at 22 though asked for 0). [test]
- **Typst's own shares: to within rounding of doubles.** Its line ends differed from the exact sum
  by at most 1.12 times 10^-8 units in the measured run. [note, outside: same]
- **After rounding to units** each shape's width is the gap between two rounded pen places, so
  the widths add up exactly to the rounded end less the rounded start. Which shape is a unit
  wider falls out of the running sum; no rule picks one. [code: `derive.rs`; the rest is
  arithmetic]
- A prototype that was not merged shared the spare **whole** units equally between the spaces and
  gave the left-over units to the earliest ones. In its first run 98 of 247 lines had a space
  grown past half again. In its second, with lines that ended at the same place as Typst's, 4,443
  of 12,403 letters had the same left edge; the rest were off by up to 11,103,571 units. Those
  figures also include lines that began at another place. [note, outside: PROTOTYPE..REPORT,
  PROTOTYPE..ROUND2]

### Did a justified line end exactly on the frame's edge?

- **Not always, by Typst's own rule**, because of step 1 above. Measured with hanging off: 146 of
  415 justified lines ended inside the frame and none past it. [note, outside: PROTOTYPE..R1_R9]
- With hanging on: 203 of 415 exactly on the edge, 133 inside, 79 past it. [note, outside: same]
- Test that a justified line may end short: `a_justified_line_can_end_short`, removed 2026-11-24.
  No test at this commit checks where a justified line of the pour ends against the frame. [test:
  searched `verity-layout/tests` and the shell's native tests for "justif" and for the right end
  of a line]
- The lane for text round a shape told Typst to fill the whole width. There a full justified line
  ended on the frame's edge to the unit (132 pt, New Computer Modern 10 pt):
  `wrapped_picture_slots_compose_at_their_widths_and_translate_exactly_once` (`settled.rs`).
  Only tests used that lane (shape card 5, L119). [test]
- Right-aligned lines, for comparison: within 1 unit of the edge in
  `right_aligned_first_line_reserves_one_offset` (`checked_pour.rs`), and within 1.1 units in
  `tide_register_right_edges_survive_publication_across_the_spine`. [test]
- A justified text that crosses frames must give the same places when set afresh, after saving
  and in the PDF: `justified_spread_edit_and_publication`. It does not look at the edge. [test]

### Letter spacing and word spacing

- Simple placer: the share of the size is added after **every** letter, the line's last one
  included; word spacing after a plain space only. The exact advances are summed and each edge is
  rounded once. A letter 400 wide with half a unit of spacing, three times, gives edges at 0, 401
  and 801. Test `spacing_that_falls_between_units_is_added_up_along_a_line`. [code, test]
- Typst puts no letter spacing after the last shape of a piece it shapes afresh, such as at a
  line's end. Adding it there moved 101 of 936 shapes by 10,240 to 20,548 units. [note, outside:
  PROTOTYPE..ROUND2] The line placer followed Typst. [code: `shape_stretch`]
- A test that compares letter spacing given to Typst with exact sums at this commit: **none**;
  the 6 mixed texts of `line_agreement.rs` carry both spacings, but since 11-24 that test only
  compares the pour with Typst's own rounded places. [test]

### A tab

- Simple placer only: the stop is the next multiple of 1,828,800 units to the right of the place
  the line has reached, after that place was rounded. The tab's width is the exact distance, and
  the sums start again from the stop. The part of a unit the line held before the tab is dropped
  with no record. Test `a_tab_starts_the_adding_again_from_its_stop`. [code, test]
- A stop exactly on the edge stays: `a_tab_whose_stop_is_exactly_the_right_edge_stays`. [test]

### A hanging mark

- Typst lets a mark at a line's end pass the edge by a part of its own advance: full stop and
  comma 80 in 100, hyphen 55, colon and semicolon 30, en and em dash 20. [note, outside:
  PROTOTYPE..R1_R9] The pour turned this off, and the engine had none of its own. [code]

### Letters joined into one shape

- Simple placer: the shape's advance takes the letter spacing and the adjustment once, then the
  widening; each letter gets an equal exact share. A shape 501 wide for two letters gives 251 and
  250. At most 8 letters join. Tests `a_share_between_units_is_added_up_exactly`,
  `three_joined_letters_each_take_a_third`. [code, test]
- Pour: Typst drew one shape with one advance. For the caret, the rounded advance was divided in
  whole units: equal parts, and the left-over units one each to the **first** letters. The parts
  add up exactly. Hidden marks (soft hyphen, zero-width space) got none. [code: `project`,
  `divide_evenly`] Test for a shape 5 units wide, giving 3 and 2:
  `ligature_caret_divides_its_advance_without_using_its_ink_origin` (shell `typst_text.rs`; it
  tests the older one-line lane, which divides the same way). [test]

### Older system

- Typst did all of it, in doubles: justifying on or off, letter spacing in parts of the size,
  joining. [code: `emit.rs`] It had no setting for word spacing, hanging or joining, so Typst's
  defaults stood. [code: searched the three older crates that state settings, `pubapp-vocabulary`,
  `pubapp-validation`, `pubapp-doc`, for those words]
- A tab split the cells of a typed table. In other text it was handed to Typst as a character.
  [code: `emit.rs`]
- Joined letters: one box for the whole group, its width the sum of the advances; not divided in
  the layout result. [code: `typst_adapter.rs`]
- The advances it read already held the share each space got. Nothing checked that they added up
  to the frame's width. A test of where a justified line ends: **not found** (searched
  `pubapp-validation/tests`, its `src` tests and `pubapp-harness/src` tests for "justif").
- Its one fault here is P8-696 (see L131): lines justified in the text layer and drawn with
  natural spaces in the picture. Why Typst stopped justifying them "was not established". [note]

### Nesting prototype

- No justifying, spacing, tab or hanging setting was stated; its one paragraph was ragged under
  Typst's defaults. It shared nothing out itself. [code: `proof.rs`]
