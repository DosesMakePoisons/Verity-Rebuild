# Lesson card B2: the nesting prototype's notes

Date: 2026-12-04. Seer card for the Verity rebuild, Numbers part, follow-up L33-L35.
Facts only; no design advice. This card holds no old code.
Rewritten the same day after the owner approved reading outside the repository.

## What I read

### First pass: this repository's main line (both notes absent)

- Repository: `C:\Users\John\Desktop\Projects\verity-design`, branch `main`, commit
  `a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9` (2026-11-27). Nothing was changed there.
- `git ls-tree -r HEAD`, every tracked path, for names containing NESTED, CHILD_PAGE or R10:
  no match.
- `proposals/graphics/` on main holds only `VERITY_EFFECTS_AND_RASTER_FALLBACK_PROPOSAL.md`
  and `VERITY_PRINT_COLOUR_PROGRAM_PROPOSAL.md`. There is no `simplicity-audit/` folder.
- `git log --all` for paths matching NESTED, CHILD_PAGE or R10: no commit ever added one.
- `git log --all -i --grep=nest`: no commit names the nesting prototype.
- `git grep` on main for NESTED_CAD, CHILD_PAGE_R10, "child page", "child grid",
  "nested cad" and "nested detail": no hit naming the prototype.

### Second pass: `C:\Users\John\Desktop\Projects\verity-audit-reports` (owner approved)

All in `verity-audit-reports\simplicity-audit\`. Read only; nothing changed.
- `PROTOTYPE_TYPST_CHILD_PAGE_R10_REPORT_2026-11-22.md`, whole (59 lines). Written by
  ChatGPT (Codex); it marks each statement (run), (read) or (supposed).
- `CHATGPT_COMPOSER_BRIEF_REWRITE_2026-11-22.md`, the R10 assignment the report cites:
  the section "Added 2026-11-22, late night: the three layers", read whole.
- `VERITY_ENGINE_TEXT_COMPOSER_BRIEF_2026-11-23.md`, the owner's decisions the report
  cites: the lines matching child, nest, grid, fraction, R10 and 1,024.
- `VERITY_ENGINE_TECH_DEBT.md`: the one line naming nested CAD.
- `VERITY_REBUILD_BUILD_GUIDE_2026-12-03.md`: rules N7 and D3 and the step-1 lines only.
  This is a rebuild document, not a note of the prototype; it is cited only where it says
  what it took from the prototype.
- A grep of every `.md` in `simplicity-audit` for 1,024 / 1024: the other hits are a
  different 1/1024 (the shell's view scale step), picture sizes and inventory line numbers.

Not read, and why:
- The nested CAD detail pages proposal itself. The R10 assignment records it **(run, by
  listing)** as staged and uncommitted in the worktree
  `H:\verity-ahead\codex-cad-detail-prototype`, at
  `proposals/graphics/VERITY_NESTED_CAD_DETAIL_PAGES_PROPOSAL.md`, with evidence in
  `H:\verity-ahead\cad-detail-evidence` and `H:\verity-ahead\cad-detail-native-evidence`.
  Drive H: is not present on this machine. A file-name search of
  `C:\Users\John\Desktop\Projects` to six levels found no copy.
- The R10 evidence and spike source the report links to (`qemu-check.json`,
  `check_qemu.py`, `create.json`, `reopen.json`, `summary.json`, the `typst-child-r10`
  spike): they lie in `verity-builds`, outside the approved folder.

Sources are marked: [note] for a statement in a note, [note, measured] where the note
reports a run it made. No number on this card was read from code or from a test file
directly; none of the prototype's code or tests were read.

## L33. Why 1,024 child steps to one parent step; fixed or one choice; others considered

- The figure: "The grid had 1,024 ticks per qEMU, with 50,800 qEMU per point"
  [note, measured: R10 report, check table]. So one child tick is 1/(1,024 x 50,800) of a
  point, that is 1/52,019,200 point (arithmetic).
- Reason for 1,024: **not found.** The R10 report states the figure and gives no reason.
  The assignment and the owner's decisions describe the child page only as having "a grid
  finer than its parent's" [note] and name no number. The proposal that may give the reason
  is on drive H: and was not read.
- Fixed or one choice; other values considered: **not found** in any note read. No note
  names another value.
- What the notes say the finer grid was for: the owner's words, quoted in the assignment,
  call the feature "the work we did on getting pictures and cad imports at higher than qemu
  by matching the first asset pixel perfect with a more precise one at a different scale"
  [note]. The assignment put to the owner as an open question "whether the child page's
  finer grid is used to hold the placer's exact places with no rounding" [note].
- What the run found about it: all 65 glyph origins of the test paragraph fell between
  child-grid ticks on at least one axis [note, measured]. The owner's rule therefore
  carried each position's exact fraction of a tick rather than the tick itself [note].
- Later use of the figure: the rebuild build guide's rule N7 (2026-12-03) reads that a child
  page "may use a finer grid of 1,024 steps to the unit", marked proposed, "from the
  nesting prototype" [note]. It gives no reason for 1,024 either. The R10 report counts
  the 1,024 per qEMU; N7 says "to the unit".

## L34. Nesting deeper than one level; finer at each level; limits on depth or numbers

- What was tested: "The spike exercised one paragraph, one face and one level of nesting"
  [note, measured: R10 report, Not done]. Deeper nesting was not run.
- A child of a child intended: **not found** in the R10 report, the assignment or the
  owner's decisions.
- Each level finer again: **not found** in those notes. They describe one child grid finer
  than its parent's, nothing about a grandchild's grid.
- A stated or measured limit on depth: **not found.**
- A stated or measured limit on the size of numbers (overflow of tick counts, fraction
  sizes): **not found.**
- The technical-debt note asks to "preserve checked rational geometry for exact cases,
  including nested CAD with sub-qEMU local coordinates" [note: `VERITY_ENGINE_TECH_DEBT.md`
  line 27]. It states no depth or size.
- Later rebuild documents, not prototype notes: rule D3 reads "A child page nests to any
  depth", marked proposed; rule N7 reads that each level keeps its numbers on its own grid
  "so depth never makes a number larger", and that a number that will not fit "is a
  refusal, never a wrap-around" [note: build guide]. No measurement is cited for either.

## L35. Faults, risks or open questions about the prototype's numbers, with tests

The test set-up [note, measured]: Typst 0.15.1 set one sentence in New Computer Modern
Regular at 9.37 pt on a 112 by 52 pt child page: three lines, 65 glyphs, including the
ligature ffi. It was placed 200 times on one parent page, cycling through natural size, a
widening to 125 percent, and a rotation of 53.13 degrees by an exact three-four-five
rotation matrix. 65 x 200 = 13,000 parent glyph origins.

1. **Rounding in the child first moves final positions.** Rounding each origin to whole
   qEMU inside the child before placing it "changed 3,586 final origins" of 13,000
   [note, measured]. The rule used instead: keep each origin's fraction of a tick, apply
   the CAD transform, then round each parent coordinate once to the nearest qEMU, ties away
   from zero [note]. Check: a separate Python calculation from the original Typst point
   values, not using the CAD transform code or the saved fractions, agreed on 13,000 of
   13,000 origins [note, measured: `check_qemu.py`, result `qemu-check.json`].
2. **What "exact" means.** Exact means "preserving the binary floating-point coordinate
   obtained from Typst's frame"; the check decoded those same bits into fractions [note].
   So the starting values are Typst's doubles, not decimal point values.
3. **Drift under pan and zoom.** Every glyph of the first natural, widened and rotated copy
   was followed through 512 pan, zoom and return cycles at 2, 5, 16 and 64 times. All
   99,840 intermediate positions agreed with a separately calculated projection to within
   0.000000000004 pixel; every return recovered the starting rational position exactly
   [note, measured: `create.json`]. All 200 placements passed forward and inverse checks
   at the starting view [note, measured].
4. **Drawn ink.** A reference draw with independently calculated transforms differed by
   zero pixels on the full page and the zoomed view. Shifting the rotated copy by one
   pixel changed 3,694 pixels, showing the check can fail [note, measured]. Both draws used
   the same outlines and rasterizer [note].
5. **The fractions are not in the native package.** The CAD package held integer grid
   anchors; a JSON companion supplied the glyph identities and fractional offsets [note].
   Setting the first glyph's fractional vertical offset to zero in a copy made reopening
   refuse it [note, measured: `summary.json`]. Open: "Native-package-only recovery of an
   exact text proof" is untested [note: Not done].
6. **Overflow:** **not found.** No note read records an overflow risk, a size bound or a
   test for the tick counts or fractions.
7. **Mixing a child's numbers with its parent's:** the only finding is item 1, the 3,586
   origins moved by rounding in the child before the parent. No other mixing fault is
   recorded.
8. **Drawing time**, a cost and not a number fault: 200 boxes on the CPU took 56.75 ms
   median and 82.10 ms at the 95th percentile over 155 draws, slowest 846.36 ms with
   unmeasured cause; both medians exceed the 16.7 ms of a 60 Hz frame [note, measured].
9. **Open, unreviewed.** Independent review of R10 and of the CAD prototype is open [note].
   The owner's decisions call the nested work "an unreviewed CAD prototype" and rule that
   slices 1 to 3 "must work independently of nesting" [note]. Also untested: a second
   machine, GPU drawing, production export, key-to-screen latency [note].
