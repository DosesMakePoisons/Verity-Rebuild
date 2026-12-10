Not fully answered: L171 (tests on drive H:), L173 (pictures on a child page; pixels on the grid)

# Lesson card, placement 6: child pages walked

Date: 2026-12-10. Seer card for the Verity rebuild, placement part. Facts only; no design advice.
Repository: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9. Nothing was changed, built or run there.

This card holds no old code.

## What I read

- Nesting prototype, the copy on C: that card B used (`verity-builds\worktrees\
  codex-typst-child-r10\spikes\typst-child-r10`), whole: `cad-input\verity-engine\src\cad.rs`,
  `cad-input\verity-package\src\cad_prototype.rs`, `src\main.rs`, `scene.rs`, `proof.rs`,
  `draw.rs`, `check_qemu.py`, `prepare_cad.py`. Also the size limit in that copy's package
  `lib.rs`. Called "R10" below: the test program and its recorded runs.
- Its results in `verity-builds\typst-child-r10-evidence`: `verified\create.json`, `reopen.json`,
  `qemu-check.json`, `summary.json`, the saved package, `proof.json`, `proof.svg`,
  `summarize.py`, and the file list of `cad-input.patch`.
- Notes outside the repository, in `verity-audit-reports\simplicity-audit`: the R10 report;
  `CHATGPT_COMPOSER_BRIEF_REWRITE_2026-11-22.md` (the three layers section);
  `VERITY_ENGINE_TEXT_COMPOSER_BRIEF_2026-11-23.md` and `VERITY_ENGINE_TECH_DEBT.md` (the lines on
  nesting, grids and pictures); `DECISIONS.md` section F, item 5. I searched every .md, .txt,
  .html, .json and .patch file there, leaving out the rebuild plans.
- On main: `verity-engine/src/project.rs`, `chains.rs`, `pictures.rs`;
  `verity-shell/src/native/pixels.rs`, `view.rs`, `pictures.rs`, `words.rs`, `gpu.rs`, `model.rs`;
  `pubapp-doc/src/model.rs`, `model/grouping.rs`, `model/publication_read.rs`, `kinds/pages.rs`,
  `command/commands/set_page_parent.rs`; `pubapp-harness/src/derivatives.rs`,
  `core/picture.rs`, `web/paint.js`, `web/canvas-view.js`; `pubapp-import/src/idml/spread.rs`;
  the two hardware proposals; the ledger rows named below.
- Cards B, B2, E, G, J and Text card 3, cited and not repeated.

**Not read: the full prototype on drive H:, which this card's rules put out of reach.** A note
lists files there that the C: copy lacks: a test file for the geometry
(`verity-engine/tests/cad.rs`), a window (`cad_view.rs` in the shell), the proposal, and two
evidence folders [note, outside the repository:
CHATGPT_COMPOSER_BRIEF_REWRITE_2026-11-22.md]. **So "never tested" on this card, and on card B,
means "not in the C: copy or in R10". Tests may exist on H:.**

Sources: [code] read from code. [test] a test, a check in R10, or its recorded result. [note] a
note, comment, proposal, commit or ledger row. "Arithmetic" marks a sum done here on numbers read.

Units: a **parent step** is 1/50,800 of a point. A **child step** is one step of a child page's
own grid; in R10 there were 1,024 to a parent step (card B, L15).

## L171. How the walk to the top page went

**Short answer (nesting prototype).** A loop followed each page's stored parent upward and moved
the point one level at a time. The loop had no guard. It ended because a page could only be added
after its parent. No depth was refused. No combined map was worked or kept: every point was walked
afresh. R10 only ever walked one level.

**How it found the pages above.**
- Each child page stored the number of its parent, or nothing when it sat straight on the
  publication page. All child pages of one publication page were in one list. A page's number was
  its place in that list, counted from 1. [code: `DetailPage`, `DetailBook`]
- The walk took a page number and a point. At each turn it looked the page up by number, put the
  point through that page's own map, then moved to that page's stored parent. It stopped at a page
  with no parent. The order was the starting child first and the top last. [code: `to_root`]
- It was a loop, not a function calling itself. [code]
- It carried the point, as two exact fractions, and never a map. [code]
- Asked to start from no page, it gave the point back unchanged. Asked for a number not in the
  list, it gave an error: "The CAD detail page does not exist." [code]

**What stopped it on a page that reached itself, or had a later parent.**
- Nothing in the loop: no count, no list of pages already seen. [code]
- The guard was at the door. Adding a page first looked its parent up in the list as it stood. A
  page that named itself, or a page still to come, was refused with "The CAD detail page does not
  exist." So a parent's number was always smaller than its child's, and no ring could form. [code:
  `add_page`]
- Nothing could spoil that later. The list was handed out for reading only, and there was no way
  to change a parent, move a page or delete one. [code]
- Opening a file used the same door, page by page in saved order, so the same refusal met a file
  with a later parent or a page that was its own parent. A parent numbered 0 gave "The CAD
  attachment is invalid or belongs to another publication revision." [code: `cad_prototype.rs`]
- No test in the C: copy drives any of these refusals. Tests on H:: not read. [code]
- A trap that stayed open: the walk did not check that the point belonged to the page it started
  from (card B, L24).

**Was any depth refused?** No. No depth limit is in the code. Three other limits were there:
- The count of child pages: page numbers are 32-bit. Running out is an error: "The CAD detail
  page ID space is exhausted." [code]
- The saved child pages: at most 16,777,216 bytes. Over it is an error, on saving and on opening:
  "The package CAD attachment exceeds the supported size." R10's 200 children took 333,629 bytes.
  [code; test: size read from the saved package]
- The exact fraction, two signed 128-bit numbers: too large is an error, "The exact CAD
  calculation is out of range." [code]
  - Arithmetic on depth: if every level divides by 1,024 and nothing cancels, the lower number
    alone fits through 12 levels and not 13. A real walk would stop sooner, because the upper
    number also carries the position, and R10's points started with fractions of a child step.
  - No test in the C: copy reached any of the three.

**Was the combined map kept?** No. [code]
- Every walk built each map entry's fraction again and multiplied it out for that one point.
- Counts for the run that made the file (arithmetic on the code's loops): 26,000 walks in the
  drift check (13,000 positions, each with and without its leftover fraction), 13,000 for the final
  whole steps, and 609 for drawing. That is 39,609 walks for 200 children at depth 1.
- The nearest thing to a combined map was in drawing. For each child, on each draw, three points
  were walked to the top: its corner and one point along each side. Their differences made one
  six-number map in 32-bit floats, used for the whole drawing of the letters. It was made again on
  each draw and not kept. [code: `draw.rs`]
- The 512 pan and zoom cycles did not walk again. They used 195 top-page points worked once (3
  children of 65 letters). [code: `scene.rs`]

**The two old systems on main: a page inside a page.**
- **Newer engine: none.** A page stores its number, its docket (its group of pages) and its width
  and height. It names no parent and no other page. A text frame and a picture name one page each.
  A search of the `verity-*` crates on main for "parent", "nested" and "child page" found no link
  from a page to a page. [code: `project.rs`, `chains.rs`, `pictures.rs`]
- **Older system: none, but two things look like it.**
  - The parent page (card E) is a pattern, not a nesting. The parent's shapes are drawn beneath the
    wearing page's own, at the same places, with no map. It is one level only, so the read takes one
    step and has no loop. [code: `model/publication_read.rs`]
  - Its refusals, by command: "{page} cannot wear itself as a parent"; "{page} wears a parent of
    its own; a parent stands alone"; "{page} is worn as a parent by {page}; undress the wearer
    first". On opening a file: "page {n} wears itself as a parent"; "page {n} wears {n}, which wears
    a parent of its own"; "page {n} is worn as a parent and wears one; a parent stands alone"; "page
    {n} wears missing parent {n}". [code: `command/errors.rs`, `persistence/refusal.rs`]
  - Tests: `a_page_wearing_a_parent_holds_the_parent_until_it_is_taken_off` drives the last two
    command refusals;
    `a_checkpoint_whose_page_wears_a_missing_or_a_wearing_parent_is_refused_by_the_reader`
    drives two on opening. Both are in `pubapp-doc/tests/uses.rs` and neither is ignored. [test]
  - A group may hold a group, but it has no rectangle, no grid and no map (card G). [code]
- An InDesign file can hold a page placed in a frame. The older importer made it a picture frame
  with a link, and not a page inside a page. [code: `pubapp-import/src/idml/spread.rs`]

## L172. What a child page was to placing

**Short answer (nesting prototype).** To the engine's own placing it was nothing: no placing code
knew of child pages. A child was a map to its parent, a region and a list of points. R10 made 200
such pages. It had one paragraph broken into lines once, by Typst, in points, then gave each child
a copy of the same 65 letter places.

**What a child held.** A parent, a map, a region of two corners, and whole-number points. It held
no text, frame, line or picture. [code: `DetailPage`]
- The engine's distributor (the piece that put letters on lines in frames) never names child
  pages. [code: search of the C: copy's engine]
- R10 never called the distributor. It took letter places from Typst. [code: `proof.rs`]

**Was its content cut off at the region?** No.
- When a page was added, each stored point had to lie in the region. One outside refused the whole
  page: "A stored CAD point lies outside its detail region." [code: `add_page`]
- That judged the point where a letter starts, not its ink. Nothing compared ink with the region.
- Drawing was given the letter outlines and the map, and never the region. The saved drawing holds
  no clipping of its own. [code: `draw.rs`; `proof.svg`]
- The sentence fitted, so nothing needed cutting. The letter starts lay from 3 to about 97.2 points
  across a width of 112, and from about 9.4 to 34.4 down a height of 52. [test: read from the
  saved package]

**Was the region tested against the parent's page?** No. [code: `add_page`]
- Only these were checked: the parent exists; the map can be undone ("The CAD detail transform
  cannot be inverted."); the region has size ("A CAD detail region must have positive width and
  height."); the points lie in it.
- A child could lie partly or wholly off its parent, and two children could overlap. Neither was
  noticed or refused.
- In R10 the children fitted because their places were chosen by hand: a page of 1,580 by 2,600
  points, cut in 10 columns and 20 rows of 158 by 130. [code: `scene.rs`]
- R10 checked the result by ink. Every one of the 200 cells had some, from 853 to 1,020 dark
  pixels. It did not check that no ink crossed into the next cell. [test: create.json]
- The parent page also held an ordinary text frame of 112 by 52 points at its top left corner with
  the same sentence, kept as the source. The first child lay over it. Nothing noticed, and R10 never
  drew that frame. [code: `fixture` in `scene.rs`]

**200 pages, or one page 200 times?** 200 pages. Each had its own number, map, region and copy of
the 65 points, in memory and on disk. The 200 saved copies of the points are identical. [code;
test: read from the saved package]
- What was shared: one outline drawing of the paragraph, read once and drawn 200 times; and one
  list of letter names and leftover fractions, in the companion file. [code: `draw.rs`, `main.rs`]
- There was no way to say "this page again in another place". A repeat was a whole new page.
  [code]

**Was the paragraph broken into lines once or 200 times?** Once in each run of the program. [code]
- Making the file broke it once. Reopening broke it once more, from the saved text, and compared
  the letters, fractions and outlines with the saved ones (card B, L26). [code: `main.rs`]
- It made 3 lines and 65 letter shapes. [test: create.json]
- The children stretched to 125 percent and the turned ones were mapped after the lines were set,
  so their line ends did not move. [code; note: R10 report]

**On which grid was the line breaker asked?** On none. [code: `compose` in `proof.rs`]
- Typst was given a page of 112 by 52 points with margins of 3 points, so a line had 106 points
  (arithmetic). It answered in doubles. The answers were put on the child grid afterwards (card B,
  L18).
- The child's region was never read to make that request. The two sizes agreed because the same
  figures were written in both places. [code: `proof.rs`, `scene.rs`]
- A text that ran past one page was an error: "paragraph did not fit its single slot". [code]

**Did anything work the outer box of a turned child?** No. [code]
- Neither the engine file, the package file nor R10 works an upright box round a turned child.
- Two tasks that might have used one did without. Drawing used the three mapped points. The search
  for children at a point turned the point back into the child's own grid (L173).
- Turned children were set 44 points to the right of the others. By arithmetic, the turn carries
  the far corner 41.6 points left of the child's origin, so the whole child stayed in its cell. The
  44 was written by hand. [code: `placement` in `scene.rs`]

**Did any text flow round a child?** No. Neither the engine file nor R10 has any text round a
shape. The parent's one text frame did not know that a child lay over it. [code: search of both
for wrapping and bounds]

**The two old systems on main.** They had no child page, so these parts do not arise for them.

## L173. Going down, and pictures at a finer scale

**A correction to the question first.** Card B's two unrun queries are "children at a point" and
"stored points in a region". The plain test of a point against a region is a third thing, and it
did run: adding a page tests each of its points, so it ran 13,000 times on making the file and
13,000 on each opening (arithmetic). Every answer was "inside". No check in the C: copy makes it say
"outside". [code: `add_page`, `open`]

### Nesting prototype: the three in words

**1. Children at a point** (`children_at`). It takes a parent and a point on that parent's grid.
[code]
- If the parent is itself a child page, the point is first tested against its region. Outside, the
  answer is an empty list. If the parent is the publication page, there is no such test: the page's
  own size is not looked at.
- Then each child of that parent is tried, in ascending number, which is the order they were
  added. For each, the point is turned into that child's own grid and tested against its region.
  So a turned child is tested by its true shape.
- **Every** child that holds the point is given, lowest number first. It picks no topmost one.
- It goes down one level only, and gives numbers without the turned points. To go deeper, the
  caller would have to turn the point again and ask again.
- Every child is tried; there is no index of places. One sum that does not fit fails the whole
  question, with no partial list.

**2. A point tested against a region** (`contains`). [code]
- All four edges count as inside, and so do the corners. Two children that share an edge would
  both claim a point on it.
- The point may be an exact fraction. One that passes the far edge by any fraction is outside.

**3. Stored points in a region** (`points_in`). [code]
- It finds a page's own points inside a given region, in whole child steps. All four edges count
  as inside.
- The order is by x from the left, and points with the same x come in stored order. Each comes with
  its place in the stored list.
- A list sorted by x, made when the page is added, gives the starting place. From there it reads
  along until x passes the far edge and leaves out points too high or too low.
- The region asked for is not checked: one turned inside out gives nothing.

**Was anything rounded on the way down?** No. The turn into the child's grid is exact (card B,
L19). The region test takes the whole part of a fraction only to compare it, and looks at the
remainder when the point is on the far edge, so no point is moved. [code]

**Tests.** None of the three has a test of its own in the C: copy, and R10 never asks the first or
the third. Whether H:'s test file or window does: not found, as H: was not read. [code]

### Was a picture ever set on a child page?

**Not in what could be read; on H:, not found.**
- The C: copy has no place for one. A child page stores points only, and neither the engine file
  nor the package file names a picture or an image. [code]
- R10 set letters alone. It refused anything else Typst drew: "unexpected drawable in text-only
  proof". The letters were drawn from outlines, not pixels. [code: `proof.rs`]
- The owner's words say the work was for "pictures and cad imports" (card B2, L33). The notes place
  that work, its window and its evidence on H:. [note, outside the repository]

### A picture's pixels on the finer grid

**Not found**, beyond the owner's one sentence in card B2. No note or code read says how many child
steps make a pixel, how a coarse picture was lined up with a finer one, or what was compared to
call them "pixel perfect". Looked in: the C: copy and its evidence; every .md, .txt, .html, .json
and .patch file in `simplicity-audit` (rebuild plans left out) for nested, child page, detail page,
pixel perfect, deep zoom, pyramid and halving; and the whole tree on main for the same words.

What the two systems on main did with a picture's pixels, with no child grid:
- **Newer engine.** A picture's place and size are in whole units; its crop is in whole source
  pixels. A picture may instead have a "fit": the place and size of the whole image against its
  frame, in units, so that the frame's edge may fall within a pixel. [code: `pictures.rs` in
  `verity-engine`]
  - On screen, each screen pixel took the one source pixel under its centre. Nothing was averaged
    or blended between source pixels. [code: `words.rs`]
  - An upright picture with no fit had its four edges rounded to whole screen pixels first. One
    with a fit did not. [code: `pictures.rs` in the shell]
- **Older system.** The window drew from a smaller copy of a wide picture (below). Export read the
  original. [code: `derivatives.rs`; note: P8-167]

### Halving a size again and again

**For nested pages: not found.** No note or code read halves a child's grid or size level by level.
Card B found no level below the first in any run.

**On main, what was halved was a picture of a whole page, for the screen:**
- The native window drew a page, then made smaller copies of it, each half the last on each side,
  down to 1 pixel. Halves rounded down. An odd last row or column was joined to its neighbour's
  block, so no pixel was dropped. Colours were averaged as light, not as stored values. [code:
  `pixels.rs`]
- A page of 1,224 by 1,584 pixels has 11 levels, counting the page itself. [test]
- Tests: `a_halving_keeps_a_thin_dark_pixels_share_of_the_area`,
  `a_pages_texels_are_the_page_and_each_halving_down_to_one_pixel` (both in `pixels.rs`), and
  `thin_rules_survive_a_page_shown_smaller_on_a_real_adapter` (`gpu.rs`). The last one prints "NOT
  EXERCISED" and passes where there is no graphics card. [test]
- Trap: the halving ran on the window's own thread and froze it: P8-705, closed 2026-11-13. A blind
  review found it. The repair is held by a scan of the source in `window.rs`,
  `the_windows_thread_does_no_pixel_work_and_does_not_spin_on_a_failing_surface`. The copy to the
  graphics card stayed on the window's thread: P8-743, open in the ledger and in the sweep. [note;
  test]

**Smaller copies of one picture:**
- Older browser window: a fixed ladder of widths, 256, 512, 1,024 and 2,048 pixels. A request went
  up to the next step, and above the last it got the original. Each step was made from the original,
  not from the step above. Tests: `the_ladder_never_serves_fewer_pixels_than_asked_for`,
  `a_derivative_is_byte_stable`, `the_derivative_ladder_is_stated_once_per_side` (all in
  `pubapp-harness/src/tests.rs`). [code; test]
- The older page drawer behind the native window added a step of 4,096 and a cap of 16,777,216
  pixels, stepping down until under it. Test:
  `a_screen_step_covers_the_place_within_the_width_and_area_bounds`. [code; test]
- Newer engine: one small copy, at most half the size and at most 512 pixels on a side, shown when
  the original could not be, or on some pages out of view. There was no ladder of sizes. [code:
  `pictures.rs` in the shell]

### A deep zoom

- **Nesting prototype.** Its exact camera took any scale above 0: "The CAD camera scale must be
  positive." R10 worked letter places at 2, 5, 16 and 64 times, and drew pixels at 1 and 2 times
  only. [code; test: create.json] What the window on H: reached: not found.
- **On main there was none.** Both windows' zoom steps stopped at 300 percent. [code: `view.rs`,
  `canvas-view.js`]
  - A page picture in the newer window held at most 16,777,216 pixels, and no side longer than the
    graphics card allowed. Past that, the page was drawn at the largest scale that fitted and shown
    enlarged, and this was said once. Test:
    `a_page_over_a_limit_is_shown_magnified_and_that_is_said`
    (`model.rs`). [code; test]
  - No page or picture was cut into tiles. Searched the whole tree for tile, tiled, tiling, pyramid
    and deep zoom: only plans and archived notes name such a thing. Where the window's own comments
    say "deep zoom" they mean only a large scale. [code]
- **What the plans say; none of it was built.**
  - Two hardware proposals put off "a deterministic tiled pyramid" for very large pictures until
    real files show the need. [note: `proposals/hardware/`, the future-proofing plan and the
    Chromebook amendment]
  - The owner, 2026-11-14: "we can both mip map and bitmap in tiers depending on the resolution of
    the screen and how zoomed in we are". "Mip map" means the chain of halved copies. [note, outside
    the repository: DECISIONS.md]
- **One number, two meanings.** The newer window's zoom also counts in steps of 1/1,024: 1,024
  steps to one screen pixel per point. It has nothing to do with the child grid's 1,024. [code:
  `Scale` in `view.rs`]

## Not found, in one place

- L171: whether tests on H: drive a page that reaches itself, a later parent, or depth above 1.
- L173: whether a picture was ever set on a child page in the full prototype; anything on a
  picture's pixels on the finer grid; any halving of a child's grid or size; the zoom reached by
  the window on H:.
