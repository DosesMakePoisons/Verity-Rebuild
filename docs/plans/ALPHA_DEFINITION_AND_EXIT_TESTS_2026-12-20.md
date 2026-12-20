# The alpha: what it is, the session, and the exit tests

**Revision 3, 2026-12-20, written on the lead's order after the owner answered all fourteen
decisions of revision 2 the same day.** Revision 2 stated his rulings on revision 1 and asked
fourteen more questions. This revision states his fourteen answers, quoted, in section 6, and
works them into the session and the tests. Everything he did not say is marked **owed** or
**proposed**. Nothing was built, run or timed to write it. It was written from the documents
alone; no code was read.

**What changed from revision 2.**

- Section 6 now holds his fourteen answers and, for each, what it leaves owed.
- The session (section 2) is staged, with the whole session as the last checkpoint. A cut of
  seven checkpoints is shown, proposed by the lead and not ruled.
- **The count rose from 71 tests to 75.** Four rows were added: R10 (MathML in the reading PDF)
  and O6 to O8 (three more readers of Docket). Thirteen rows were changed to match his answers.
  No state was moved: W stays 9 and NB stays 36; NR rose from 26 to 30, the four new rows.
- Guide open ruling 17 is now ruled in the guide (PDF/X-4 for the alpha); this document no
  longer calls it open.
- A finding, corrected the same day: Record was built twice on 2026-12-12, and only the build
  that was chosen is in the repository. The owner ruled that December's comparison stands as
  the twin check (E10) for the first save (sections 3, 5 and 7).

**The alpha is now much larger than revision 1 proposed.** Revision 1 described one sitting on a
cut-down handout, with importers, PDF, wrapping, outside programs and most later text work left
out. By his rulings the alpha takes in nearly everything the guide names except shared work and
synthetic dockets.

Sources, by short name: "the guide" (`docs/BUILD_GUIDE.md`); "the handoff"
(`docs/handoffs/DOCUMENT_TO_FOUR_PAGE_ALPHA.md`); "rev 5", "rev 4", "rev 3", "rev 2" (the
integration plans of 2026-12-18 that the guide's section 10 keeps); "the consolidated plan"
(`docs/plans/CONSOLIDATED_PLAN_2026-12-19.md`, revision 2); "the Milestone 1 list"
(`docs/plans/BREAKER_MILESTONE_1_TASKS_2026-12-20.md`); "D11" to "D13" (their plans); "the script
brief" (`docs/briefs/SCRIPT_HOST_BRIEF.md`); "the grammar" and "authoring" (the Docket grammar
and authoring plans); "tech debt" (`docs/TECH_DEBT.md`, cited by heading).

## 0. What is ruled

**Ruled 2026-12-20, before revision 1:**

- It is for him alone: "its for me".
- It proves the architecture: "The alpha is the architecture build with the interactive stuff
  and math and functions and all that".
- "Interactive" means both editing in the window with live results and what a reader can do in
  an exported document: "both, write the alpha's definition and exit tests".
- The type track, the new line breaker in the window, is pushed now.

**Ruled 2026-12-20, on revision 1's nine decisions:**

1. **The document is the full acceptance document, X13.** "We need to add the importers in
   then"; "yes, all three importers in, print sheet and outside tool out"; then "yes, print PDF
   and the open-file test in", which brings the print sheet and the outside tool back.
2. **In and out.** "All of it in except shared work and synthetic documents."
3. **Text milestones.** Settled by 2: all three milestones of the consolidated plan are in.
4. **One Undo.** "We need to figure out how to group text undo into the main undo in chunks,
   which is probably just what the other programs do. I just dont want to be saving every letter
   press." Then: "yes, rule the burst rules, but tech debt it". This is now guide rule R5; the
   guide's open ruling 3 is ruled. Tech debt: "One Undo, and bursts of typing, are ruled before
   either is built".
5. **Functions.** "B, but we can start with a for now": both a declared calculation with no side
   effects used by a formula, and scripts with conditions, loops and functions of their own.
   Building starts with the first.
6. **Scripts.** "yes, run it from the window, but tech debt it because part of it may live in the
   docket too": the captions script is proved from the command line, then run from the window
   with a preview he accepts. Where each part lives is not fixed. Tech debt: "Where a script is
   run from is ruled before the Docket's part is known".
7. **The reader.** "B": several kinds of interaction, not one slider.
8. **Speed.** "yes, measure first, but tech debt it": no number now; each speed test measured at
   4, 40, 400 and 4,000 pages and recorded; budgets set afterward. Tech debt: "The alpha has no
   speed number".
9. **Record's twin check.** "In for now". Ruled later on 2026-12-20: "yes, record the December
   comparison, but tech debt it". See E10.

**Ruled 2026-12-20, on revision 2's fourteen decisions:** see section 6, which quotes each
answer and lists what it leaves owed.

**A consequence that no longer holds.** He was told that, the alpha being for him alone, the
review of public file compatibility, the saved form of decimals and real paper sizes were not
alpha blockers. He has since put all three in (ruling 2).

Earlier rulings kept: the four-page alpha is "a hands-on session" (the handoff); native alpha
saves need the twin check (Record ruling sheet, 2026-12-12); Verity's own authoring language
(ruling 15, 2026-12-18); project-wide identities through the alpha (the handoff).

## 1. The definition (proposed wording of ruled scope)

> The alpha is the Verity John uses, on his own machine, to judge whether the architecture holds
> together: one document, one way to change it, one history, and exact numbers all the way
> through. On the guide's lab handout he types with Verity's own breaker, wraps text round
> pictures, imports an equation, a notebook plot and a CAD drawing that measures true, links one
> value to a sentence, an equation, a table and a graph, writes functions and scripts in Verity's
> language, undoes everything in one order, saves, quits and reopens, revises the handout, prints
> it, exports a reading copy a reader can play with, and lets outside programs change it safely.
> It is not shared work, not synthetic dockets, and not for anyone else.

It must show six things:

1. **Verity's own type,** across linked frames of different widths and round pictures, with
   hyphens, hanging, letter give, a TeX profile and an "as set" profile.
2. **One edit path and one history,** with typing in bursts, nothing lost across save, crash and
   reopen.
3. **Live exact math** from one value to every place it shows, with no stale answer.
4. **Verity's own language,** in functions and in scripts, undone like any other change.
5. **Faithful outputs:** a PDF/X-4 print sheet that measures true, a PDF/UA-2 reading PDF, and
   reading copies that work with scripts off and let a reader change values.
6. **Outside programs welcome:** a command-line tool, an independent tool on the open file, a
   package on a second installation, and five readers of Docket that agree on every value.

## 2. The session (proposed)

**The document: the guide's acceptance document (X13), a lab handout, "Dynamic pressure".**
Proposed: four A4 pages. One story runs through linked frames on all four. Page 1: title,
opening text, a photograph of the apparatus with text wrapped round it. Page 2: method, the
imported equation (1) and the displayed result. Page 3: the notebook plot, Table 1 and Verity's
own graph. Page 4: the DXF drawing of the test section at 1:50, and discussion. Values: density
1,000 kg/m³, speed 3 then 4 m/s, pressure 4,500 then 8,000 Pa (rev 3, D11, D12).

The session is in three parts: build, revise, hand outward. **It is staged** (ruled, section 6,
decision 1): "yes, staged, with the whole session as the last checkpoint".

**Checkpoints: proposed by the lead, not ruled.** His ruling fixes only the last one. The lead
proposes this cut, in the build order he ruled (decision 12):

1. **Lines.** Milestone 1.
2. **Stories.** Text across linked frames, around pictures, hyphens; the TeX profile proved.
3. **Saving.** Save, crash, reopen, convert; the kept alpha file; the command-line tool and the
   reader written from the rules alone agree with the window; the rules number frozen on his
   word.
4. **Values.** Values, formulas, functions, scripts; one Undo.
5. **Things brought in.** The DXF drawing, the notebook plot, the equation; the package trip.
6. **What the reader gets.** Print PDF, reading PDF, EPUB, the browser page.
7. **The whole session.** The second window program, the speed measurements, and all tests in one
   sitting.

**Build.**

1. Start a project of four A4 pages with body, caption and heading styles and one shared page
   format. Link a frame on each page into one story; make page 2's frame narrower.
2. Type about 800 words, justified, under the TeX profile on one paragraph and Exact elsewhere.
   One paragraph runs past 300 break points. Each paragraph names how its breaks were chosen.
3. Edit the opening: insert, delete, split and join. Lines move across frames and into page 2's
   narrower frame, planned across both widths. Undo takes back one burst of typing at a time.
4. Place the photograph on page 1, inside the frame. Text wraps round it. Move it; the text
   follows. A lone line beside it is flagged.
5. Turn on hyphenation, hanging punctuation and letter give in the body style. Lines change and
   each change is shown.
6. Change the body size once and the shared page format once. Every page follows.
7. Import the equation q = ρv²/2 from its LaTeX source; it stays an equation, numbered (1).
8. Open Docket. Type density and speed, declare `@dynamic_pressure(rho, v)`, and the formula
   `@pressure` that uses it. 4,500 Pa.
9. Bind "At 3 m/s the pressure is 4,500 Pa." to the speed and pressure. Show the result beside
   equation (1). Add Table 1 and a graph from it on page 3.
10. Import the notebook's plot onto page 3, keeping its source. Import the DXF drawing onto page 4
    at 1:50, as editable flat geometry.
11. Add a contents line and "see page 4" and "see equation (1)". The layout settles in the
    observation laps it needs, and says so.
12. Run "Caption figures" from the command line on the saved file, check it, then from the window
    on four figures: preview, accept. "Figure 1." to "Figure 4.".
13. Run a script with a condition, a loop and its own function: add pressure rows for speeds 1
    to 4 to a second table. Preview, accept, one Undo, Redo.
14. Try wrong entries: speed `4 [Pa]`, a formula that feeds itself, a script whose loop passes
    its limit. Each is refused by name; nothing changes.
15. Change speed from 3 to 4. Sentence, equation result, Table 1 row and graph point show
    8,000 Pa together.
16. Add text until a fifth page grows, then cut it until the fifth page is empty; delete it.
17. Move page 4 before page 3. References, contents and figure numbers follow.
18. Undo every step back to the empty start, in one order, then Redo to the end.
19. Save. Kill the program while typing a sentence; reopen; the sentence is offered back. Quit,
    reopen, and everything is there; Undo still works; no script ran.

**Revise (X13).**

20. Change the measured speed to 5 m/s. Every linked place shows 12,500 Pa.
21. Replace the notebook plot from a new run. Its placement, crop, caption and references stay.
22. Update the DXF source. The drawing still measures 1,000 mm as 20 mm; its caption stays. What
    happens to edits made in Verity is owed (section 6, decision 2).

**Hand outward.**

23. Print a PDF/X-4. The sheet passes the print check; the drawing measures 20 mm on paper.
24. Export a PDF/UA-2 reading PDF, the reading XHTML and the EPUB. Read the XHTML and EPUB with
    scripts off: complete and in order.
25. In the browser, move the speed slider, type a density, and switch between "water" and "air".
    Each changes that copy only. Every control works by keyboard and is announced.
26. With the command-line tool, an outside program changes the named speed in the native save.
    Reopen: the change is shown everywhere (X13).
27. An independent tool, using only the published save description and the reader's view, changes
    one writable field. Verity applies it once, after he accepts it (X15).
28. Open the handout on a second installation without the plot's display options package; edit,
    save; return; the package keeps his placement and caption (X14). Four more readers of Docket
    read its source and agree with the window on every value (O5 to O8).

The safety tests E6 to E12 are run by a tester, not in his sitting.

## 3. The exit tests (proposed)

"W": the documents record it as working. "NB": they record it as not built. "NR": they record
neither. A test is W only if all of it is recorded working; NB if any part is recorded not built.
No state was inferred from a file existing.

### Type (13)

| # | Do this; must be seen; must not happen | Rule from | Today |
|---|---|---|---|
| T1 | Type a paragraph past 300 break points: set whole-paragraph, method named. No silent fallback. | Consolidated plan J2 (Milestone 1) | NB: B1a built and in review, "not on `main`" (Milestone 1 list); the rest not built |
| T2 | Same text, same breaks after reopen and in debug and release builds. | Milestone 1; B1b | NB |
| T3 | A forced fallback is named; a word too wide is placed and reported, not refused. | C4a; ruling 74 | NB: "Today Placement refuses an overrun" (tech debt) |
| T4 | Edit across frames on four pages: equal to a fresh layout; no word lost or doubled; caret holds. | The handoff | NB with the new breaker; W with the old (D12) |
| T5 | A paragraph into page 2's narrower frame is planned across both widths; equal to a layout with nothing kept. | J4, K1 (Milestone 2) | NB |
| T6 | Text round a picture at one side, middle and full width; reach by the font's rise and fall; a lone line flagged; moving the picture refreshes. | C5 to C7, H0 to H2 (Milestone 3) | NB: "every frame is built with an empty list of obstacles" (consolidated plan) |
| T7 | Hyphenation by patterns: a drawn hyphen matches the break; reopened under the same rules number. | S4 | NB; blocked on S0 |
| T8 | Hanging: a comma lets one more word onto a line, in the third setting only. | L2 | NB |
| T9 | Letter give: example E worked again; a case where no space remains. | L1; tech debt "Letters give nothing..." | NB |
| T10 | The TeX scheme: fontless paragraphs match real TeX break by break, against saved answers that name the TeX version, font and settings; the gate reads only the saved files. | BT; ruling 62; section 6, decision 7 | NB; TeX is not installed yet |
| T11 | The "as set" profile: a brought-in text keeps the line ends it already has, held until released. InDesign later. | Section 6, decision 6; tech debt "Profiles for other programs..." | NB: "an aim, not yet a design" |
| T12 | Settling: a "neither" document laid out once; contents settles; five laps stop flagged. | ST; rulings 64, 65 | NB: eight laps today (tech debt "Observation laps...") |
| T13 | Rules number 1 and the proof: save and open give the same proof. | S1 | NB; blocked on S0 |

### Layout and pages (4)

| # | Do this; must be seen; must not happen | Rule from | Today |
|---|---|---|---|
| L1 | Move a page: numbers, running heads and references follow through Undo, Redo, reopen. | The handoff; C9b | W: D13, C9b |
| L2 | Grow the story to a fifth page, shorten it; nothing authored lost. | C8 | W: D13, C8b |
| L3 | In the live file, after C8c's checks have run against the live file: delete the empty fifth page; Undo restores it with its identity; a page with authored work is kept. | C8c; guide D1; section 6, decision 13; tech debt "Page deletion is ruled on before its checks have run on the real file" | NB: "Page deletion stays disabled" (D13) |
| L4 | A4 page: 210 by 297 mm; one inch is 3,657,600 units through edit, reopen and print. | Rev 2 stage 0; D13 physical lengths | NB in the window: raw 640 by 840 counts (tech debt "The window has no stated scale") |

### Pictures (4)

| # | Do this; must be seen; must not happen | Rule from | Today |
|---|---|---|---|
| P1 | Place a photograph; reopen gives the same bytes. | Guide D14 | W: D13, C8b |
| P2 | Move and resize it; Undo, Redo, reopen return it exactly. | The handoff | W: D13, C8e |
| P3 | Duotone on a scale-sensitive detail is refused or previewed apart; length, scale, source unchanged through export. | Rev 4, pre-alpha item 2 | NB: open work |
| P4 | Replace a figure's source: every placement, caption, relation and note kept; changes shown. | Guide D15 | NR |

### Importers (4)

| # | Do this; must be seen; must not happen | Rule from | Today |
|---|---|---|---|
| I1 | Import the equation from LaTeX math, within the stated list of commands: source kept, laid out by Verity, anchor, number, referable; says how it shows what it cannot edit. | Guide I3; section 6, decision 4; tech debt "An equation's source is LaTeX math before any equation has been laid out" | NR: rev 5 names "existing ... acceptance cases"; no result recorded; the list does not exist yet |
| I2 | Import the Jupyter notebook's plot: the plot cell's saved SVG result and its source kept, with the revision; a refresh replaces it; a failed refresh leaves the old. | Guide I1, I2; rev 5 required imports; section 6, decision 3 | NR |
| I3 | Import the DXF drawing at 1:50 as editable flat geometry: a 1,000 mm feature measures 20 mm on the print sheet; a line edited in Verity still measures true. | Guide I4 to I9; section 6, decisions 2 and 3 | NR |
| I4 | Each import reports its losses in the author's words, then sizes of rounding. | Guide I2 | NR |

### Formats (2)

| # | Do this; must be seen; must not happen | Rule from | Today |
|---|---|---|---|
| F1 | Change the body style once: every paragraph follows; overrides kept; one Undo. | Guide D13 | NR in the window |
| F2 | Change the shared page format once: every page using it follows. | Guide D5; Document ruling 4 | NB: PageFormat holds a border width only (Studio plan, sections 13, 15) |

### Values, math and linked results (7)

| # | Do this; must be seen; must not happen | Rule from | Today |
|---|---|---|---|
| V1 | Type density, speed and the formula in Docket: 4,500 Pa exactly; places kept. | Guide C1 to C3; D11 | W within one object's Docket (D11) |
| V2 | Speed 3 to 4: table, graph and reading output show 8,000 Pa; Undo restores. | Rev 2 stage 2; D12 | W: D12 |
| V3 | The bound sentence shows 4 m/s and 8,000 Pa; an identical 3 elsewhere is untouched. | Rev 2 stage 2 | NB: "prose and displayed equations belong to stage 2" (D12) |
| V4 | Equation (1) keeps its symbols; its shown result follows. | Rev 2 stage 2; rev 5 math | NB |
| V5 | V2 to V4 in one edit, thumbnails and exports included; one Undo returns all. No stale answer. | Rev 4 steps 9 to 14 | NB |
| V6 | `4 [Pa]` for speed, then a cycle: each refused, naming value or chain; nothing changes. | Grammar; guide R10 | NR: D12 records an out-of-range amount only |
| V7 | Reopen: 1.20 is 1.20 and 1/3 × 3 is exactly 1; the saved form of decimals is described. | Rev 3 first comparisons; guide E1 | NR |

### Functions and scripts (7)

| # | Do this; must be seen; must not happen | Rule from | Today |
|---|---|---|---|
| S1 | Declare `@dynamic_pressure` and use it: recalculates; unknown name refused with a suggestion; recursion refused. | Grammar; ruling 5 | NB: D11's reader has no functions |
| S2 | Prove the captions script from the command line: Cap 1 to 7, a failed run, limits, Undo, reopen. | Guide step 5; script brief | NB: no runtime chosen (rev 4) |
| S3 | Run it from the window: preview, accept; one Undo removes it all and nothing else. | Ruling 6; Cap 6 | NB |
| S4 | Run again: "nothing to do"; a captioned figure is skipped and said so. | Cap 3, Cap 7 | NB |
| S5 | A bad style name: nothing changes; every failed input named. | Cap 2; guide C9 | NB |
| S6 | Reopen: captions are records; no script runs. | Guide C8 | NB |
| S7 | A script with a condition, a loop and its own function adds rows once; preview first; one Undo; a loop past its limit changes nothing. | Ruling 5; authoring "Add readings" | NB: rev 4 puts these after C5 |

### Editing safety (12)

| # | Do this; must be seen; must not happen | Rule from | Today |
|---|---|---|---|
| E1 | Undo every step in one order to the start, Redo to the end. | Guide R1, R3, R5, R7 | NB: two histories today (tech debt "One Undo...") |
| E2 | Type a word: the journal holds no record for a single key press. | Guide R5 | NB |
| E3 | Each closing cause (pause, caret move, kind of edit, new paragraph, non-text change, save, size) closes one burst; one Undo takes back one. | Guide R5 | NB |
| E4 | Kill the program mid-burst: reopen offers the typed text back from the recovery note; journal untouched until accepted. | Guide R5, R9 | NB |
| E5 | Save, quit, reopen: everything in the session returns; Undo works. | The handoff; R9 | NB as a whole; W for text, pages, pictures (D13) |
| E6 | Save twice unchanged: no bytes added. | C8d | W: D13 |
| E7 | Save while another program holds the file: edit and history kept; retry succeeds. | C8e | W: D13 |
| E8 | Cut a save partway: reopen at the last verified state, saying what was recovered. | R9 | W: D13, C8e; "do not simulate a power cut" |
| E9 | Save As against a competing writer: both kept, or refused overwriting nothing. | Rev 4, pre-alpha item 1 | NB |
| E10 | Twin check: two Record builds write identical bytes and open each other's files. | Guide step 3; ruling 9 | NB: "has no case" (`docs/reviews/RECORD_REVIEW_4776dfe.md`, G5). The comparison of 2026-12-12 stands as the twin check for the first save (ruled 2026-12-20); its reports are outside the repository, and no case the gate can run exists. A fresh twin is decided with the saving design (tech debt "Record's twin check rests on a comparison made on December 12") |
| E11 | Compatibility: a later version always opens the kept alpha file, by converting it. | Record ruling sheet "Native alpha saves"; section 6, decision 9 | NR |
| E12 | Privacy inventory: every Windows copy of this one handout (save, backup, temporary, thumbnails, clipboard, crash) listed and checked; nothing about encryption. | Private documents plan; section 6, decision 14 | NR: D13 lists copies for one example |

### What the reader gets (10)

| # | Do this; must be seen; must not happen | Rule from | Today |
|---|---|---|---|
| R1 | Export XHTML and EPUB: headings, figures with descriptions, table headers, equation source, links, reading order, offline. | Guide E2, E3, D9, D10 | NR as a whole; reading XHTML and EPUB exist (D14) |
| R2 | The export matches the screen: same words, order, numbers and labels. | The handoff | NR |
| R3 | A slider for speed changes every linked place in that copy; Reset; project untouched. | Guide C6; ruling 7 | NR: "on their own tracks" (rev 4) |
| R4 | A typed number for density: a bad entry refused in place; the copy otherwise unchanged. | Ruling 7 | NR |
| R5 | A switch between cases (water, air) changes every linked place in that copy. | Ruling 7 | NR |
| R6 | Scripts off: XHTML and EPUB read completely, in order, with published values. | Guide E3 | NR; W for `values.xhtml` only (D12) |
| R7 | Each of R3 to R5 works by keyboard alone and is announced by a screen reader. | Guide E2; authoring | NR |
| R8 | Print PDF passes the handoff check against PDF/X-4; the DXF drawing measures 20 mm; traced to its revision. | Guide E4, E5, X13; guide ruling 17; section 6, decision 5 | NR |
| R9 | Reading PDF checked apart from print against PDF/UA-2: tags, reading order, text alternatives. Owed: that it is a PDF 2.0 file. | Guide E4; section 6, decision 8 | NR |
| R10 | In the reading PDF, equation (1) carries MathML made from its LaTeX source. | Follows from section 6, decision 8; owed, not ruled | NR |

### Outside programs (8)

| # | Do this; must be seen; must not happen | Rule from | Today |
|---|---|---|---|
| O1 | An outside program, through the command-line tool, changes the named speed; reopen shows it. | Guide X13 | NR |
| O2 | Open-file test: an independent tool changes one writable field; applied exactly once. | Guide X15, E1, V2 | NR; "covers one profile" (rev 4) |
| O3 | A changed computed field is never applied; Verity names the controlling field. | Guide V7 | NR |
| O4 | Package return trip on two installations with the plot's display options package, repeated after an upgrade. | Guide X14; section 6, decision 10; tech debt "The first package is chosen before the rules for packages are ruled" | NB: package brief draft 2, "nothing is built before he rules" |
| O5 | The command-line tool reads the Docket source and gets the same value as the window for every value; its boundary reviewed. | Rev 3; rev 4; section 6, decision 11 | NR |
| O6 | The browser page, checked as a reader inside the alpha, gets the same value as the window for every value. | Section 6, decision 11 | NR |
| O7 | A reader written from the written rules alone, by a fresh chat of the other model family that never sees the core, gets the same value as the window for every value. | Section 6, decision 11 | NR |
| O8 | A second window program, on a different toolkit, gets the same value as the window for every value. | Section 6, decision 11 | NR |

### Speed (4), each measured at 4, 40, 400 and 4,000 pages and recorded

| # | Do this; must be seen; must not happen | Rule from | Today |
|---|---|---|---|
| SP1 | Every session operation against November: line ends, first paint, reflow settled, cold pages. | The handoff; ruling 8 | NR: the scorecard is outside the repository |
| SP2 | Typing with the full check on every layout. | Tech debt "The full check..." | NR |
| SP3 | A 300-break-point paragraph through the search. | B2; guide P5 | NB |
| SP4 | Saving the handout. | Guide P5 | NR: about 95 ms read from code (tech debt "Record save cost") |

**Count: 75 tests.** W 9, NB 36, NR 30. Revision 2 had 71: W 9, NB 36, NR 26. The four added
rows (R10, O6, O7, O8) are all NR; no row changed state.

| Group | Tests | W | NB | NR |
|---|---|---|---|---|
| Type | 13 | 0 | 13 | 0 |
| Layout and pages | 4 | 2 | 2 | 0 |
| Pictures | 4 | 2 | 1 | 1 |
| Importers | 4 | 0 | 0 | 4 |
| Formats | 2 | 0 | 1 | 1 |
| Values, math and linked results | 7 | 2 | 3 | 2 |
| Functions and scripts | 7 | 0 | 7 | 0 |
| Editing safety | 12 | 3 | 7 | 2 |
| What the reader gets | 10 | 0 | 0 | 10 |
| Outside programs | 8 | 0 | 1 | 7 |
| Speed | 4 | 0 | 1 | 3 |
| **All** | **75** | **9** | **36** | **30** |

## 4. In the alpha, and not

**In the alpha (ruled, ruling 2 and section 6), with its tests:** text across linked frames of
different widths (T4, T5); text wrapping round pictures (T6); hyphenation (T7); hanging
punctuation (T8); letter give (T9); the TeX scheme and the "as set" profile (T10, T11);
observation laps and the settling need (T12); deleting a page in the live file (L3); real paper
sizes (L4); the three importers, from LaTeX math, a Jupyter notebook and a DXF drawing (I1 to I4);
the saved form of decimals (V7); functions and scripts of both kinds (S1 to S7); one Undo with
bursts (E1 to E4); the Save As race, the Duotone guard and the twin check (E9, P3, E10); file
compatibility by conversion (E11); a privacy inventory of this one handout (E12); a PDF/X-4 print
sheet and a PDF/UA-2 reading PDF (R8 to R10); several reader interactions (R3 to R5); the outside
tool, the open-file test, the package return trip and four more readers of Docket (O1 to O8).

**Not in the alpha (ruled):**

- **Shared work.** His words: "except shared work".
- **Synthetic dockets.** His words were "synthetic documents"; this draft reads them as the
  guide's synthetic dockets (section 7).
- **Later, by his answers in section 6:** a view of a solid model from CAD ("open to c later");
  print standards other than PDF/X-4; an InDesign profile.

## 5. What stands between today and each group

**Briefs that do not exist.** No brief was found for the importers, the exporters (XHTML with
reader interactions, EPUB, print and reading PDF), Studio, the window, or the reader's view
(V1 to V8). Briefs that exist are not ruled: the script host (draft 2) and the package (draft 2);
the text engine (draft 7) and the distributor (draft 5) are ruled only in part.

- **Type.** All of type comes before the saving design (ruled, section 6, decision 12). Owed in
  order: B1a's review by the other family; the Milestone 1 list's 62 tasks with its nine rulings
  owed; then C2-1 to C2-5, C3, K1, J4 (Milestone 2) after rulings 16, 77, 17, 18, 20; then C5 to
  C7, H0, H2, H1 (Milestone 3) after rulings 22, 24 to 27, 78, 81, 82; then BT (real TeX may be
  installed, decision 80, now ruled; it is not installed yet), L1, L2, ST, S1, S4. Guide open
  ruling 6. Revision 2 listed the save design S0 inside Milestone 3; how that fits his ruling is
  not established (section 7). Every saved-file step waits on S0, which does not exist. What of
  type must be saved (wrap settings, hyphen choices, the rules number) gets its saved form after
  it is built, and the rules number cannot be frozen until saving is done.
- **Layout and pages.** L1, L2 done. Owed: live page deletion after C8c's checks run against the
  live file (ruled, decision 13; tech debt "Page deletion is ruled on before its checks have run
  on the real file"; C10); the window's move to guide units with real paper (tech debt "The
  window has no stated scale").
- **Pictures.** Owed: the Duotone guard (rev 4); refreshable figures (step 12).
- **Importers.** Owed: an importer brief (tech debt "The alpha's two import forms are chosen
  before either importer has a brief"); then the three importers of step 12; the stated list of
  LaTeX commands, which does not exist yet; the CAD questions decision 2 leaves owed. Open ruling
  8 (Typst equations) and 6 (imported line breaks, I13).
- **Formats.** Owed: PageFormat past its border width (Studio plan, section 13); a style-change
  check in the window.
- **Values.** Owed: the D12 graph scale "still to build" (rev 5); durable identities before links
  across objects are saved; stage 2 binding of prose and the displayed equation.
- **Functions and scripts.** Owed rulings: open ruling 8; the runtime (H14, script brief
  decision 3); script brief decisions 13b to 13e, 14, 15, 17. Then the reviewed change path
  (rev 4 steps 2 to 4); C5 by the command line; pure functions; conditions and loops; the window's
  preview (step 10, pulled forward by ruling 6).
- **Editing safety.** Owed: merging the two histories into one order with bursts, and the recovery
  note's design read by the save-safety watch (tech debt "One Undo..."); the Save As race; a
  decision on a fresh second build of Record, taken with the saving design; the conversion that
  lets a later version open the kept alpha file, and the questions decision 9 leaves owed; the
  privacy inventory. Open ruling 5 (a snapshot at each upgrade) touches compatibility.
- **What the reader gets.** Owed: an exporter brief; the reader interactions; formulas out as
  script (guide E6); the print PDF and its PDF/X-4 check (guide ruling 17, now ruled); the
  PDF/UA-2 reading PDF, with PDF 2.0 and MathML owed.
- **Outside programs.** Owed: a reader's view brief and a published save description (E1); the
  package brief ruled and open ruling 16 (the package file); X13's outside tool; X15 beyond one
  profile; four more readers of Docket and the command-line tool's boundary review; the second
  window program's toolkit, and whether it only shows a project or also edits one.
- **Speed.** Owed: the November scorecard brought into the repository; then the four measurements
  at four sizes (tech debt "The alpha has no speed number").

**Still in the alpha and blocking:** the Save As race and the Duotone guard (rev 4), and the twin
check (ruling 9), which now also needs a second build of Record that does not exist.

**Furthest from done: What the reader gets.** None of its ten tests is recorded passing, no
exporter brief exists, and how formulas and reader interactions run in a reader's program is
undesigned. Its standards are now chosen (PDF/X-4, PDF/UA-2). Type has the most steps, but each is
planned and most of its rulings are made. Functions and scripts is next furthest: all seven tests
are not built and open ruling 8 stops them from starting.

## 6. The decisions the larger scope raised, answered

All fourteen were answered on 2026-12-20. His words are quoted. "Ruled" below is only what his
words say, or what the option letter he chose meant. Everything else is **owed**.

1. **One sitting, or staged with checkpoints?** "yes, staged, with the whole session as the last
   checkpoint".
   - Owed: the checkpoints before the last. The lead's cut of seven is in section 2, proposed and
     not ruled.
2. **Which of I4's three does the CAD importer do?** "B and open to c later". B: it brings in
   editable flat geometry. C, a view of a solid model, may come later. The lead had recommended
   placing a finished sheet; he chose against it.
   - Owed: what happens to edits made in Verity when the CAD source is updated; whether a
     dimension comes in live or as lines and text; which entities are mapped, with which named
     rounding.
3. **Which CAD file and which notebook form?** "yes, DXF and Jupyter, but tech debt it". A DXF
   drawing; a Jupyter notebook whose plot cell's saved SVG result and source are kept. Tech debt:
   "The alpha's two import forms are chosen before either importer has a brief".
   - Owed: the importer brief.
4. **In what form is the equation's source imported?** "yes, LaTeX math with a stated list, but
   tech debt it". LaTeX math, kept as source and laid out by Verity, limited to a stated list.
   Tech debt: "An equation's source is LaTeX math before any equation has been laid out".
   - Owed: the list of commands, which does not exist yet; what is done with a command outside
     it.
5. **Which print standard does the print check target?** PDF/X-4 for the alpha; PDF/X-1a,
   PDF/X-3 and all else later (his answer, paraphrased). The guide records this as open ruling 17,
   ruled.
   - Owed: nothing further in this document.
6. **What must "other profiles" include beyond TeX?** "yes, TeX and as set, but indesign later".
   TeX exact, and an "as set" profile, which keeps the line ends a brought-in text already has,
   held until released (the lead's description). InDesign later.
   - Owed: Typst, which he did not name either way; the design of the "as set" profile (tech
     debt "Profiles for other programs are an aim, not yet a design").
7. **May real TeX be installed as a developer's tool (decision 80)?** "yes, install TeX with its
   answers saved". The saved answers name the TeX version, font and settings; the gate reads only
   the saved files.
   - Owed: installing it. It is not installed yet.
8. **Which standard does the reading PDF meet?** "Ua-2": PDF/UA-2. The lead had recommended
   PDF/UA-1.
   - Owed, following from it but not ruled: the reading PDF is a PDF 2.0 file; an equation
     carries MathML made from its LaTeX source (R10).
9. **What compatibility is promised for alpha files?** "B": a later version always opens an alpha
   file, by converting it. The lead had recommended that a released reader opens it or refuses it
   by name.
   - Owed: whether a converted file keeps its old line ends, or is laid out again with a notice;
     a proved conversion step for every change to the saved form once the alpha starts.
10. **Which package makes the return trip?** "yes, the plot's display options, but tech debt it".
    Tech debt: "The first package is chosen before the rules for packages are ruled".
    - Owed: the package brief ruled; open ruling 16 (the package file).
11. **Which program is the second reader of Docket?** "A but this is really settling, we should
    do more": A, the command-line tool. Asked then about (1) the browser page checked as a reader
    inside the alpha, (2) a reader written from the written rules alone by a fresh chat of the
    other model family that never sees the core, and (3) a second window program on a different
    toolkit, he answered "1 2 and 3". Five readers must agree on every value: the window, the
    command-line tool, the browser page, the reader written from the rules alone, and a second
    window program (O5 to O8).
    - Owed: the second window program's toolkit; whether it only shows a project or also edits
      one.
12. **In what order is the work built?** "B": all of type first (Milestones 1, 2 and 3), then the
    saving design. The lead had recommended saving straight after Milestone 1. He did not rule on
    checkpoints.
    - Follows: what of type must be saved (wrap settings, hyphen choices, the rules number) gets
      its saved form after it is built; the rules number cannot be frozen until saving is done.
    - Owed: the checkpoints (section 2, proposed); where S0 falls, since revision 2 listed it
      inside Milestone 3 (section 7).
13. **Is page deletion enabled in the live file?** "yes, switch page deletion on after the checks,
    but tech debt it": on in the live file after C8c's checks run against the live file. Tech
    debt: "Page deletion is ruled on before its checks have run on the real file".
    - Owed: running C8c's checks against the live file.
14. **How far does the privacy inventory reach?** "A for now": Windows copies of this one handout,
    and nothing about encryption.
    - Asked and not answered: whether the inventory also states what each export carries beyond
      the visible page.

## 7. What this draft could not establish

- **"Synthetic documents."** Read as the guide's synthetic dockets (step 16); he did not use the
  guide's word.
- **Whether the second Record build's source survives.** Record was built twice on 2026-12-12.
  The build on `main` descends from the one chosen then. The other builder's worktree is
  empty, and its source was not found. The comparison's reports are kept outside the
  repository and their figures were not run again.
- **Which save path the session uses.** The reader found that the window's Save uses the
  publication session and journal. That is probably not the "native alpha save" the twin-check
  ruling covers; whether it is was not established.
- **Whether the window can start a linked four-page project from nothing.**
- **Whether a style change reflows every page in the window today** (F1).
- **Whether the importers' acceptance cases named in rev 5 pass.** Nothing records a result.
- **Whether the November comparison has results.** The scorecard is outside the repository.
- **Where the save design S0 falls under ruling 12.** Revision 2 listed S0 inside Milestone 3;
  ruling 12 puts saving after all three milestones of type.
- **Whether the privacy inventory covers what each export carries beyond the visible page.**
  Asked, not answered.
- **How a displayed equation shows its result,** which units a function's parameters carry, how
  formulas reach an export as script (E6), and what runs a reader interaction (C7).
- **The size of the work.** No plan sizes the whole; the Milestone 1 list alone has 62 tasks.
