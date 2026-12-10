# Lesson card B: the nesting prototype (CAD detail pages, R10)

Date: 2026-12-04. Seer card for the Verity rebuild, Numbers part. Facts only; no design advice.

## What I read, and whether it was whole

- Drive H: is not attached. `H:\verity-ahead\codex-cad-detail-prototype` was not read.
- Read the C: copy in `verity-builds\worktrees\codex-typst-child-r10\spikes\typst-child-r10`:
  - `cad-input\`: the crates verity-engine, verity-journal and verity-package, made by
    `prepare_cad.py` as a git archive of base commit f3f5570d9 with the staged patch applied.
    The patch adds `verity-engine/src/cad.rs` and `verity-package/src/cad_prototype.rs`
    and adds one module line to each crate's `lib.rs`.
  - The R10 measurement program that uses them: `src/main.rs`, `scene.rs`, `proof.rs`,
    `draw.rs`, and the checker `check_qemu.py`.
- Read `verity-builds\typst-child-r10-evidence\`: `cad-input.patch`, `summarize.py`, the run
  results `verified\create.json`, `reopen.json`, `qemu-check.json`, `summary.json`.
- Unpacked `verified\r10-source-and-cad-input.zip` into my scratch folder only. Its patch is
  byte-for-byte the evidence patch. The `cad.rs` rebuilt from the patch matches `cad-input`.
  Its spike sources match the worktree's.
- **Whole or not:** whole for the patch. Every file the patch changes is present, in all three
  crates. Not whole for the prototype as a project: the rest of the repo on H: was not seen. A
  note names a test file and a window file there that the patch lacks (L26; corrected 2026-12-10
  by cross-check).
- **Notes not found:** I did not find the "nested CAD detail pages" proposal or the R10
  child-page prototype report (2026-11-22). Looked by file name (r10, nest, detail, child, cad)
  across `verity-builds` (skipping npm-cache and the publication corpus), and by text
  ("detail page", "nested CAD", "DetailBook", "typst-child", "1,024", "1024") in the `.md` files
  of `worktrees\codex-typst-child-r10\proposals` and `docs`. The R10 commit (21274a1e3, read
  through `git show --stat`) adds only spike files and no report. So every "[note]" answer
  below is "not found".

Source marks: **[code]** read from code. **[test]** a check in code, or its recorded result in
the evidence JSON. **[note]** from a note (none found). **[derived]** my arithmetic on numbers
from code, said as such.

Grids named below:
- **parent step**: one qEMU ("Quarter-EMU"), 50,800 per typographic point [code: `main.rs`
  constant Q; `cad.rs` header comment].
- **child step**: one tick on a child page's own grid.

## L15. What grid did a child page use?

- The engine type `Attachment` (in `cad.rs`) links a child to its parent with: an origin in
  parent steps; a 2×2 matrix of 64-bit signed numerators; one unsigned 32-bit denominator
  shared by all four entries. Its unit is "parent ticks per child tick". [code]
- No grid ratio is fixed in the engine. Each child stores its own `Attachment`, so the
  fineness was chosen per child. [code]
- 1,024 lives only in the R10 measurement program: the constant CHILD, reported as
  "local_ticks_per_qemu": 1024. [code; test create.json]
- The fixture used 1,024 for all 200 children, folding it into the denominator:
  - plain children: denominator 1,024;
  - wide children: 4,096 (1.25 wide);
  - rotated children: 5,120 (rotated by the 3-4-5 matrix). [code: `scene.rs` placement]
- Reason the notes give for 1,024: **not found**. Searched as listed above; no code comment
  gives one.

## L16. Did a child of a child get a grid finer again by 1,024?

- The engine allows grandchildren: each `DetailPage` has an optional parent page. The book adds
  a child only after its parent exists. [code]
- R10 never made one. All 200 children were attached straight to the publication page, and the
  drift check asserts that each has no parent. [code; test]
- So "finer again by 1,024" was **not tried**. Nothing in the code applies 1,024 per level.
- Fineness was **stored with each level**, as that level's own matrix and denominator relative
  to its direct parent. It was not worked out from depth. Total fineness at depth k would be
  the product of the k stored maps. That is how the walk to the top works; never run past
  depth 1. [code]

## L17. Type and width of a child's position; largest child that fitted

- A child point is the type `GridPoint`: two 64-bit signed integers in child steps. A child's
  region is two `GridPoint` corners. [code]
- Saved to disk as 64-bit integers in JSON, inside the sealed CAD payload (type `DiskPage`).
  [code]
- Exact intermediate values are the type `Ratio`: a reduced fraction of two 128-bit signed
  integers. [code]
- Largest child that fitted: **never measured or tested**.
- Limit worked out from the type [derived from code]: 64-bit child steps at 1,024 per parent
  step allow ±9,007,199,254,740,991 parent steps; the negative end reaches
  9,007,199,254,740,992.
- Largest child actually used [code + derived]:
  - 5,826,150,400 × 2,704,998,400 child steps, i.e. 5,689,600 × 2,641,600 parent steps
    (112 pt × 52 pt).
  - Its width is already above the 32-bit signed limit of 2,147,483,647.

## L18. Child grid to parent grid

Steps, in the engine's `Attachment` "to parent" method [code]:
1. Turn each child coordinate into an exact fraction.
2. Multiply x by (matrix entry / denominator) and y by (its row partner / denominator). Each
   product is exact and reduced.
3. Add the two products, then add the origin, which is in parent steps.
4. The result is an exact point (`ExactPoint`, two `Ratio`s) in parent steps. No rounding.

- Width of the working value: 128-bit signed numerator and denominator, every multiply and add
  checked. [code]
- The walk to the top page (`DetailBook` "to root") repeats this per level and stays exact.
  [code]
- Rounding happened only in the R10 program, once, after reaching the top page: to the nearest
  parent step, **ties away from zero** (the integer rounding function in `scene.rs`, on a
  128-bit unsigned magnitude). The result was converted to 64 bits with a checked conversion.
  [code]
- Was the loss handed back? The rounding function returned only the whole step and dropped
  the remainder. [code]
- Where the loss *was* kept: on the way in.
  - Typst gives each glyph position as a double. The R10 program split each double exactly
    into a child step, floored (toward minus infinity), plus a leftover fraction of a child
    step (the spike type `Remainder`: numerator and denominator). [code: `proof.rs`]
  - The CAD package cannot hold that fraction. It was saved in a separate sealed companion
    file, `proof.json`, bound to the package by hash. [code: `main.rs` Companion]
  - All 65 of 65 glyph positions had a nonzero leftover, even on the 1,024× grid. [test
    create.json]

## L19. Parent grid to child grid; was it exact; was each direction tested alone?

How the engine's "from parent" method works [code]:
1. Subtract the origin.
2. Multiply by the denominator.
3. Apply the matrix's swapped-and-negated form.
4. Divide by the determinant.

- All steps are exact `Ratio`s: no rounding. A matrix with determinant zero gives an error.
  [code]
- **Exact:** for all 13,000 glyph positions (200 children × 65 glyphs, depth 1),
  "from parent" of "to top" gave back the exact starting point. Recorded as 0 mismatches.
  [test: `scene.rs` drift; create.json, reopen.json]
- **Child to parent, tested alone:** yes, three ways. [test]
  - Against a closed-form double oracle that never calls the CAD code: largest gap
    4.687×10⁻¹³ px at 1 px per point, about 2.4×10⁻⁸ parent steps.
  - Against an exact-fraction Python oracle (`check_qemu.py`): 0 of 13,000 final parent steps
    differed.
  - By pixel comparison against a separately computed placement: 0 differing pixels.
- **Parent to child, tested alone:** **not found**. It was only checked inside the there-and-back
  test. Its other user, the book's "children at a point" query, is never called by R10. [code]

## L20. Rounded once per level or once in all; worst case

- Once in all. The engine carries an exact fraction through every level and never rounds.
  The R10 program rounds once, at the top page. [code]
- Only depth 1 was ever run. [code; test]
- Worst case measured, depth 1:
  - The final parent steps matched exact rounding of the true position for all 13,000
    positions: 0 mismatches. So each axis lands within ½ parent step, ties away from zero.
    [test qemu-check.json]
  - Gap to the double oracle before rounding: 4.687×10⁻¹³ px at most. This is double noise in
    the oracle; the exact path has no error. [test create.json]
- The early-rounding control showed what rounding too soon costs:
  - Rounding each child-local position to whole parent steps first, then mapping, gave a
    different final parent step for 3,586 of 13,000 positions (depth 1). [test
    qemu-check.json]
  - Dropping the leftover fraction (keeping only the floored child step) moved a position by
    up to 2.563×10⁻⁸ px. That is about 1.33 child steps of straight-line distance, i.e. under
    1 child step per axis, about 0.0013 parent steps. [test create.json; conversion derived]
- Deeper than depth 1: **not found** (never run).

## L21. Deepest nesting; numbers growing with depth; failure depth

- Deepest nesting tried: **depth 1** (200 children, no grandchildren). [code; test]
- Stored numbers do not grow with depth: each page stores only its own map to its parent.
  [code]
- The working fraction in the walk to the top does grow: each level multiplies in that level's
  denominator. That is in the code; it was never measured past depth 1. [code]
- Depth at which something failed: **not found**. No failure was seen, and no test went deeper.
- Other limit in code: page numbers are 32-bit. Running out returns the error "too many detail
  pages". Never tested. [code]

## L22. When a number did not fit

- Engine: **came back as an error**.
  - Every fraction multiply, add and reduction is checked. An overflow returns the CAD error
    "arithmetic range". A zero denominator, a zero-determinant matrix, a non-positive zoom and
    an exhausted page count each have their own named error. [code]
  - I found no path in `cad.rs` that wraps or panics. The determinant's unchecked products are
    64-bit values widened to 128 bits first, so they cannot overflow. [code]
- R10 program: converting the rounded top-page value to 64 bits **returns an error** if it does
  not fit. Splitting a Typst double also returns an error for a shift or multiply that does not
  fit. [code]
- Wrap-around seen: **none**. No test drove any value past its limit, so no overflow error was
  ever triggered either. [code; test]

## L23. Scale plus finer grid: order and number of roundings

- No order: the scale (or rotation) and the 1,024 grid were **one map**.
  - The fixture folded both into one numerator matrix over one denominator: 1/1,024;
    5/4 and 4/4 over 4,096; the 3-4-5 rotation over 5,120.
  - Each coordinate was multiplied once by its reduced exact fraction, then the origin was
    added. [code: `scene.rs`, `cad.rs`]
- Roundings one stored point passed through on the way to the saved parent steps:
  - **zero** inside the engine;
  - **one** at the end (nearest, ties away from zero);
  - before that, one floor into the child grid. Its leftover was kept exactly in the companion
    file and added back before the map. [code]
- The drawing path is separate. It projects three corner points exactly, turns each fraction
  into a double (an integer-to-double conversion on each part, then a divide), then turns the
  six numbers into 32-bit floats for the raster library. [code: `draw.rs`, `scene.rs`]

## L24. Could child-grid and parent-grid numbers be mixed by mistake?

- Yes. The types did not keep them apart. [code]
  - `GridPoint` holds both: the origin is in parent steps, and the stored points and region
    corners are in child steps.
  - `ExactPoint` holds any page's coordinates.
  - The "to top" walk takes a page number and a point. Nothing checks that the point belongs to
    that page.
- In the R10 program the grid constants are plain 64-bit integers (Q, CHILD), multiplied
  together by hand where needed. [code]
- A fault that came from mixing them: **not found** in the code, the tests or the evidence.
  The notes were not found.

## L25. Doubles in the nesting arithmetic

- Engine `cad.rs`: **no** doubles or floats. All integers and exact fractions. [code]
- Package `cad_prototype.rs`: **no** doubles. [code]
- R10 program, around the nesting arithmetic [code]:
  - `proof.rs`: Typst's glyph positions arrive as doubles. They are split by reading the
    double's bits, exactly, with no float arithmetic.
  - `scene.rs`: a helper turns each exact fraction into a double for the oracle comparisons and
    the drift sizes. The closed-form oracle and the camera oracle run in doubles.
  - `draw.rs`: drawing transforms go fraction → double → 32-bit float.
  - `check_qemu.py`: rebuilds each double exactly as a fraction, with no float arithmetic.
- Elsewhere in the engine (`length.rs`, `fraction.rs`, `rounding.rs`, `distributor.rs`)
  doubles appear, but not in the nesting code. [code]

## L26. Tests, what each caught, and what no test caught

Tests on the nesting code [code; test]:
- **`cad.rs`:** no unit tests in the file, and no file under `verity-engine/tests` uses it. This
  holds for the C: copy only (corrected 2026-12-10 by cross-check). A note outside the repository
  lists, in the original on H:, a test file `verity-engine/tests/cad.rs`, a window file
  `verity-shell/src/native/cad_view.rs` "and others". What those tests hold was not seen [note:
  `CHATGPT_COMPOSER_BRIEF_REWRITE_2026-11-22.md`].
- **`cad_prototype.rs`:** one test, "the sealed detail payload belongs to one publication
  revision". It saves a book with **no detail pages**.
  - Flipping one seal byte gives "metadata" on open.
  - Pairing the payload with a later journal also gives "metadata".
  - It checks no geometry.

Checks in the R10 program, run by `create` and `reopen` [code; test]:
- **drift (`scene.rs`):**
  - Every reopened child's map, parent, region and points equal the fixture's.
  - 13,000 there-and-back checks are exact.
  - Gap to the double oracle is under 10⁻⁹ px. Dropping the leftover must cost more than 10×
    that gap: a control showing the leftover matters.
  - 512 pan/zoom cycles (zoom 2, 5, 16, 64): 99,840 positions checked, largest drift
    3.666×10⁻¹² px, under 10⁻⁸. Each cycle returns exactly to the starting view.
- **visual (`draw.rs`):**
  - 0 differing pixels against separately computed placements, at home and zoomed.
  - A deliberate 1-pixel shift is detected (3,694 pixels differ).
  - All 200 cells have ink (853 to 1,020 inked pixels each).
- **reopen (`main.rs`):**
  - Package and companion hashes match.
  - A fresh Typst run gives equal glyphs, leftovers and SVG.
  - Saved parent steps and page pixel hash are equal.
- **`check_qemu.py`:** the exact-fraction oracle. 0 of 13,000 mismatches. The early-rounding
  control must change something; it changed 3,586.
- **`summarize.py`:** a changed leftover fraction on the first glyph in the companion file makes
  reopen refuse (exit code 1, "saved glyphs, residuals or proof outlines differ").
- Creation also requires at least one glyph to have a leftover. All 65 did.

What each caught [test]:
- The **trap shown** was rounding to parent steps too early: it changed 3,586 of 13,000 final
  positions (depth 1). It was caught by the `check_qemu.py` control and the drift
  dropped-leftover control.
- Neither recorded run shows the prototype itself giving a wrong number. All checks passed in
  both runs.

Known faults no test caught: **not found**. No notes found, and no fault is recorded in code or
evidence. Paths no test touched [code]:
- depth above 1;
- parent-to-child on its own;
- "children at a point";
- the region point query;
- splitting a cubic curve;
- every overflow and "too many pages" error;
- opening a package whose pages are out of order or self-parented;
- the largest child size.
