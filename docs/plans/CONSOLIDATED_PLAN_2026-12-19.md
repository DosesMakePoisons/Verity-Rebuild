# The distributor and the text engine: one plan

**Written 2026-12-19 by the lead's writer, on the owner's word, from two reviews of four
documents. Proposed. Nothing here is ruled, and nothing was built, run or timed.** The owner
asked: "lets do a blind review and a knowing reviewer to both look to consolidate the plan and
then compare and consolidate that".

This plan replaces the paths in `docs/plans/DISTRIBUTOR_PLAN_2026-12-19.md` (the distributor
plan) and `docs/plans/TEXT_ENGINE_PLAN_2026-12-19.md` (the text engine plan) with one path. It
does not replace their reasoning, worked examples or code readings; it cites them. It is for
the owner to rule from and for the lead to build from. It is not yet the roster's plan and task
list (W2); those follow the rulings.

"Distributor 7" is decision 7 of `docs/briefs/DISTRIBUTOR_BRIEF.md` (draft 4). "Text engine 7"
is decision 7 of `docs/briefs/TEXT_ENGINE_BRIEF.md` (draft 6). "Decision 7", alone, is decision
7 of the merged list in section 7 of this plan.

## The two-minute summary

**Three things an author will see, in this order.**

1. **Milestone 1: the host sets text through the new breaker.** Long paragraphs stop falling
   back silently at 300 break points. Breaks are the same on every machine, and a fallback is
   named. No saved file is touched. None of the big distributor decisions is needed. **Six
   steps.** One ruling it does need, which neither plan saw clearly: the host may not use the
   breaker today (section 3, item 3).
2. **Milestone 2: a paragraph that runs into a narrower linked frame is planned across both
   widths.** Today it is planned as if every line had the first width. **Eleven steps,** the six
   above and five more.
3. **Milestone 3: text set round a picture.** This is the owner's first stated priority. No
   frame in the window can hold an obstacle today, so it needs a step that neither plan had.
   It also needs the wrapping rule, lines by the leading alone, and the grade. **Fifteen steps.**

**The first five decisions** (section 7 has all sixty):

1. The full check runs in every build (distributor 10). Recommended: yes.
2. How a line's badness is worked out: the exact cube of the strain, or TeX's whole-number
   steps (text engine 3). Recommended: the exact cube, if the plan shows it stays inside
   Numbers' limits.
3. The name of that one rounding, and whether Numbers gains the operation for it. Recommended:
   `line_cost`, and yes.
4. The breaker counts whole steps and exact ratios (text engine 2). Recommended: yes.
5. A paragraph is four kinds of piece, and the breaker never sees a letter (text engine 1 and
   13). Recommended: yes.

**The biggest risk.** Kept lines handed back stale. Today the code reuses lines by rules that
are safe only because the engine never sees a later width. The day it sees a list (step C3),
those rules can hand back old lines. In a release build the full check does not run on that
path. So step C1 makes it run, and C3 is proved by planting the old reuse and seeing it caught.
Both reviews name this risk. The distributor plan named it first.

**What is owed before anything is built.** Second opinions from the other model family on both
briefs and on this plan (W4). The word keeper on the word clashes. The roster's planner and its
task lists for each part (W2). Rulings on which parts are built twice (W1). None of these is
done. Section 9 lists them.

## 1. How this plan was made

Two reviewers each read the two briefs and the two plans, and checked claims against the code
at commit 08a517c. Each wrote one consolidated plan.

- **The blind review** was given the four documents and nothing else. It did not know why they
  disagree. It found the most contradictions inside the text engine brief.
- **The knowing review** was told the history: each plan was written against draft 1 of its own
  brief, and the briefs then moved on without the plans. It found the gap in the host's allowed
  parts, and the missing step that gives the window obstacles.

The lead compared the two and ruled how each difference is settled (section 3). This writer
then wrote the one plan, and checked against the code the points the rulings lean on.

**This is not the roster's second opinion.** Both reviewers, the lead and the authors of the
four documents are the same model family. Two readers of one family agreeing is weaker than it
looks. The second opinion from the other family (W4) is still owed, on this plan as well as on
both briefs.

Both reviews found that the code under `crates/` and `desktop/` has not changed since the
distributor plan's base, commit 9d20c46. Only the gate (`xtask`) has changed. So the line
numbers both plans cite still hold.

## 2. Where the two reviews agreed

1. **Two tracks, then a join.** The distributor's work (Placement, the seam, shape work) and
   the breaker's work (a new crate) touch no common file until the host is switched over.
2. **The distributor plan's step 7 goes.** It rewrote the host's old planner, in doubles, to
   plan across a list. The new breaker replaces that planner instead. The old one is never
   taught about lists.
3. **The full check comes first.** About five lines, and every later step leans on it.
4. **The move to Placement is three changes,** each a pure move, to stay inside the code
   standard's limit of about 400 changed lines.
5. **The breaker is a crate on Numbers alone.** It sees no letter, and can be proved with no
   font.
6. **One rules number.** The distributor brief's decision 20 (the engine's name in the file)
   is struck in favour of text engine 18 and 32.
7. **Nothing derived is saved.** Distributor 12, text engine 16 and text engine 22 are one
   question, and the answer is no.
8. **An overrun line is set, placed and reported.** Distributor 8 and text engine 30 are one
   question.
9. **Saved-file steps come last and one at a time.**
10. **Defer:** spill, working pieces, odd-shaped frames beyond tests, leaving a place empty,
    filling a column, a line more or fewer, the order of give, best fit, the measurer's move
    into the core, presets shared as files, and presets in layers beyond two.
11. **The text engine brief cannot be read alone.** "The plan" meant two documents, and it
    called the distributor brief draft 2. Both are fixed in draft 6 (section 10 lists the
    edits).
12. **Neither plan placed two of the seam's modules,** `spacing.rs` and `breaks.rs`. Both now
    go in the move step.

## 3. Where the two reviews differed, and how each was settled

**Settled by the lead.**

1. **Structure.** Two tracks side by side, then a join, as both reviews have it. Saved-file
   steps last, one at a time.
2. **Three milestones,** in this order: the blind review's (the host answers through the new
   breaker), then the knowing review's two (the narrower linked frame; text round a picture).
3. **The host may not use the breaker without a ruling.** The knowing review found this; the
   blind review missed it and claimed Milestone 1 needed no ruling of that kind. Checked here:
   the gate holds a closed list of what the Windows host may use, `xtask/src/parts.rs` 196-207:
   Numbers, Document, Record, the door, the window, Studio and the outside package. Its tests
   may add only the stand-in (`parts.rs` 236-239), so even a test in the host may not use the
   breaker. The guide writes the same list down and marks it ruled (`docs/BUILD_GUIDE.md`
   455-461, "ruled 2026-12-19"). So decision 12 must be ruled before step J1, the second-last
   step on Milestone 1's path. The other choice is that the host reaches the breaker through
   the door, as it reaches the seam today (`crates/door/src/story.rs` 200).
4. **The letters' give, hanging, hyphenation and the other draft-5 settings wait until after
   Milestone 2.** The knowing review had the letters' give before the join. None of these is
   needed for the first two milestones, and each can move a line. For Milestone 1 the gaps
   between letters are ordinary glue, shared in proportion with the spaces, as the text engine
   plan section 2.4 has it. The host spends letter give differently today, so that is one of
   the kinds of difference accepted before the comparison (decision 13).
5. **Presets.** A presets page that saves nothing can come once the breaker is switched in
   (knowing review). Saved presets are a later saved-file step. Layered presets need named
   styles, and Document refuses every style but the base one today (blind review; checked here
   at `crates/document/src/validation.rs` 100-101). So layers are a Document decision of their
   own, deferred, and the first presets are per project and per paragraph only. Hold and grow
   stay on the docket as the published words they are. The overflow setting already has a third
   word, `inherit` (checked here at `crates/document/src/pagination.rs` 84-96), so spill would
   be a fourth. Spill and filling a column to its bottom wait, because both pull against lines
   standing by the leading alone.
6. **One rules number.** Distributor 20 is struck. The text engine's one authored rules number
   (text engine 18 and 32) covers the distributor's rules too. The distributor supplies the
   values the proof of a result is made from. A docket whose round ends "not settled" gets no
   proof.
7. **The badness formula is the owner's,** with both choices stated (decision 2).
8. **When the search gives up, one candidate is kept alive,** so there is always an answer and
   an overrun is reported (text engine 30). The text engine plan's "set the lines first fit" is
   replaced.
9. **The move includes `breaks.rs` and `spacing.rs`** in the seam crate.
10. **The nine older rows** are placed where the knowing review places them, and three of them
    are plainly "refusals without fixed names" (section 6).
11. **Process.** What is owed before building is stated as owed (section 9).
12. **Decisions.** One merged list, in the order they are needed (section 7).

**Not covered by the lead's rulings: settled here, with a recommendation.** Each is marked in
section 7 so the owner can overrule it.

| # | The difference | Blind review | Knowing review | Settled here, and why |
|---|---|---|---|---|
| a | Leading alone before or after the grade | Before: the grade depends wholly on distributor 2 (distributor plan 2.6) | After | **Before.** Otherwise the grade is built and proved for a height rule it is about to lose |
| b | An indent that leaves too little (distributor 16) | Refused, as the brief has it | Too narrow: move down a band and report | **The knowing review's,** for the owner to rule. It agrees with "always an answer" |
| c | Overprinting lines (distributor 9) | Refused by name where placed, as the brief has it | Refused when entered, in Document; old files placed and reported | **The knowing review's,** for the owner to rule. Refusing a whole docket over two allowed settings is out of proportion |
| d | Tall things, a lone line, a big mark (distributor 22, 23, 24) | Wait | 23 in the wrapping step; 22 and 24 with the leading alone | **Wait until after Milestone 3,** 23 first. Each moves lines, and Milestone 3 shows whether lone lines appear |
| e | The estimate (distributor 7) | Wait | A step after the join | **A step after Milestone 3.** The owner asked for "the prospective text that may fit" by name |
| f | Where the findings step goes | Any time after the move | Early, so every later name is in the ruled form | **Right after the move,** beside the question. It is on no milestone's path |
| g | Where the host's big comparison runs | The Deep gate | A run by hand with a dated record; a small set pinned in the Deep gate | **The knowing review's,** to keep the Deep gate inside its 180 seconds |
| h | When the host's scale is settled | Only when a clearance is stored | Before the obstacle step | **Before the obstacle step.** A clearance shown on a page is a number in units, stored or not |
| i | Ragged text's own numbers (text engine 43) | Wait, beyond one number | In the whole-paragraph step | **One number in the whole-paragraph step** (text engine plan 2.3), more later |
| j | Draft-5 settings and the first rules number | After it, each raising the number | Mostly deferred | **The letters' pool and hanging before the first rules number,** so rules 1 holds them; hyphenation after it |
| k | The breaker's twin build | Beside the search | Inside the search step | **Beside it.** Its agreement is needed before the first rules number, not before Milestone 1 |
| l | Keep-rule retries | Not raised | Follow the ruled round of five | **The knowing review's.** No second unruled round |
| m | Count of decisions | 40 | 32 | **60,** with 4 for the lead. Pairs the owner could answer differently are kept apart |

## 4. The steps

**How to read the table.** "C" steps are the core track: Placement, the seam and shape work.
"B" steps are the breaker track: Numbers and the new crate. "J" steps join the two in the host
and the stand-in. "H1" gives the window obstacles. "P", "L" and "E" steps come after the
milestones. "S" steps touch a saved file and come last, one at a time. Decision numbers are
section 7's. Sizes are rough guesses by reading. Every step leaves the gate green and the
program working.

| Step | Name | What is built or changed, and where | Decisions first | Depends on | What proves it | Saved file | Size | Runs beside |
|---|---|---|---|---|---|---|---|---|
| P0 | What the process owes | Second opinions, the word keeper, the planner and task lists, twin-build rulings (section 9) | None | Nothing | Written opinions; a word list with no clashes; ruled task lists | No | Documents only | Nothing is built before it |
| C1 | The full check in every build | The seam's reused path runs the full check always (`crates/text-seam/src/cache.rs` 96-99) | 1 | P0 | The 7 reuse and 4 continuation cases in a release build. A planted stale kept answer is caught in release and missed by the narrow check. Typing in the window timed before and after | No | About 5 lines | B1a, B1b |
| B1a | One rounding and its operation | `crates/numbers`: the cause `line_cost`, and the operation "a whole number times the cube of a ratio, to so many places" | 2, 3 | P0 | Numbers' own cases. A planted fault in the rounding's direction. A case at the 128-bit edge | No | Small | C1 |
| B1b | The breaker, first fit | A new crate in `crates/`, on Numbers alone. The four kinds of piece, the strain, the badness, the cost, first fit, `set_line`, refusals in the ruled form. The gate row `verity-text-engine` becomes the breaker's row; the guide's parts table changes with it | 4, 5, 6, 7, 8 | B1a | The text engine plan's examples A to E (section 2.6), each checked by a person first (X7). A planted fault for each rule: the cube made a square, the rounding sent down, a class edge moved, the shrink limit ignored. A case at the overflow limit. The Deep gate timed | No | About 450 lines and 200 of cases | C track |
| B2 | The breaker, whole paragraph | Same crate. A candidate kept for each line number, the tie rule, the work limit, one candidate always kept alive, the named fallbacks, one ragged number, `measure()`. No empty places | 9, 10, 11 | B1b | Examples C and D by hand. Narrowing and widening widths, where the two searches differ and each answer names its method. The work limit passed and reported. A paragraph with no good set of breaks still answered, its overrun reported. The same question a thousand times (X10). A shaped-frame paragraph of 300 break points timed (P5) | No | About 550 lines and 250 of cases | C track |
| B2w | The breaker built twice | The same interface, built again by the other model family (W1) | 11 | B2's interface ruled | The two builds agree on every case | No | As B1b and B2 again | J1 onward. Its agreement is needed before S1 |
| J1 | The host runs the breaker in shadow | `desktop/src/font/`: the host's units become pieces; the breaker runs beside the old engine; the author sees no change. The gate's host list and the guide gain the breaker | 12, 13 | B2, C1 | The written list of differences. Each falls in a kind accepted before the run (the text engine plan's five, step T4). Any other kind fails. A small set pinned in the Deep gate; the large run by hand, dated | No | About 250 lines | C track |
| J2 | The host answers `line` through the breaker | The host's one-line question is answered by the new breaker at the asked width, in whole numbers, with no limit of 300 and with the fallback named. The old `choose`, `paragraph_breaks`, `best_line`, `extend_paths` and `planned_break` are deleted | 13, 14, 15 | J1 | The list of J1, accepted on pages. A paragraph of 400 words set whole paragraph where today it falls back silently. The host's tests | No, but lines move in saved documents | About 200 lines removed and 100 changed | C track. **Milestone 1** |
| C2a | Move the cache | `cache.rs` moves to Placement. Placement's re-export of `Cache` goes; the door's path changes | 16, 57 | C1 | Git reports a pure rename. All 61 tests pass unchanged | No | About 180 lines | B track |
| C2b | Move the cursor and its rules | `cursor.rs`, `cursor/composition.rs`, `cursor/rules.rs`, the frame-side types of `flow.rs`, and `spacing.rs` (paragraph spacing at a frame boundary, a frame-side rule) move to Placement. `breaks.rs` (comparing soft breaks) is read first and goes where its users are; the planner says which before this step | 16, 57, 59 | C2a | Pure renames; all 61 tests pass; the used-by lines and maps updated | No | About 1,075 lines, or 1,185 with `breaks.rs` | B track |
| C2c | Move the tests | The 36 tests under the seam's `tests/flow/` move to Placement | 57 | C2b | The same 61 tests pass, now from Placement | No | 36 tests | B track |
| C3 | The paragraph question beside the old one | Seam: the question and answer, a list of widths, then "the last repeats" or "no more room". The answer's fields fixed now, with the method and the fallback name. Placement asks once per paragraph; reuse only from a paragraph's start; keep-rule retries follow the ruled five. Answered at first by a ready-made answer built from `line`. A paragraph with a per-line gap is still asked a line at a time | 17, 18, 19, 20 | C2c | **A planted fault:** the old mid-paragraph reuse put back, and the case of a later frame resized while a paragraph crosses into it fails in a release build. All 61 tests pass. Each changed call count read by a person (X7) | No | About 60 lines in the seam and 250 in Placement | C4, C5, B track |
| J3 | The stand-in over the breaker | `crates/stand-in` makes pieces and calls the breaker, and answers the paragraph question truly. Its gate row gains the breaker | 30 | B2, C3 | Every seam case against the stand-in. Pinned answers with no hyphen do not move; those with one are looked at and pinned again | No | About 150 lines | J4 |
| J4 | The host answers the paragraph question | The measurer hands the whole list to the breaker. A kept answer is found by what made it | 21 | J2, C3 | A paragraph that crosses into a narrower frame gets different, cheaper breaks, and the method is named. A case that forces the fallback and sees it reported | No, but lines move | About 150 lines | J3. **Milestone 2** |
| J5 | The old question retired | `line` leaves the engine trait. The seven test engines follow | None new | J3, J4 | Every test, each changed count looked at (X7) | No | About 60 lines | C track |
| C4 | Findings in place of refusals | Seam, Placement, shape work: refusals carry the part, the fixed name, what is in the way and a sentence. Shape refusals no longer flattened. An overrun is placed and reported (`crates/placement/src/placed.rs` 40-42, 285-287) | 8, 29 | C2c | Seam row S, Placement row K and shape row 14d closed. A single letter wider than its line is placed and reported. Planted faults | No, but refusal names are published | About 200 lines | C3, C5 |
| C5 | The wrapping rule in one place | Placement: one function from a band to a chosen opening; the least width; indents inside the opening; the inside of a shaped frame, in tests only; every rounding named. Shape rows B and 14b fixed in `crates/shapes`; new causes in Numbers | 24 | C2c | Distributor plan section 1.4, examples A to G, checked by a person first. Shape work's 13 wrap cases. Placement's obstacle cases | No, but row B moves an outline by one unit | About 190 lines | C3, C6 |
| C6 | Lines by the leading alone | Placement: the floor of one unit goes. The height in percent scales the letters and no longer moves the line. A set gap starts the question again from its line. Overprinting as decision 23 rules | 22, 23 | C2c | `tests/flow/mixed.rs`; the host's `dual_line_height_and_gap`. A report of every stored gap or height that no longer falls on a line start, run on the owner's own files. Every sample page that uses the height shown to him before and after | No, but lines move | About 80 lines, plus Document if decision 23 is taken | C5 |
| C7 | The grade | Placement: the survey, the places and the stretches, kept by value. The callback from the seam's old code goes | 25, 26 | C5, C6 | A grade for each worked example. Two leadings in one frame. A moved obstacle spoils only the frames it touches. The same answer with nothing kept | No | About 300 lines added and 100 removed | J track |
| H1 | Obstacles in the window | The host: a picture on a page reaches the text frames as an obstacle, with a clearance that is not stored (`desktop/src/paper.rs` 49 and the two other frame builders) | 27, 28 | C7, J4 | A page with a picture at one side, in the middle, and across the full width, matching the worked examples, shown to the owner | No | About 150 lines | P1. **Milestone 3** |
| P1 | Presets, on a page that saves nothing | The breaking style as a table of fields; the shipped presets as data; a page that shows the paragraph under the cursor set with a preset, with lines over or short and strained lines coloured | 31, 32 | J2 | Three presets give three sets of breaks from one text. The owner sets the starting values by eye, on his own pages | No | About 300 lines | C track, H1 |
| L1 | The letters' own give | The letters as a pool of their own, with their own limit, shared in proportion with the spaces; drawn by widening or by spacing, which moves no break | 33 | J4 | Example E of the text engine plan. A case where the pool's limit binds | No, but lines move | About 150 lines | L2, E1 |
| L2 | Hanging | Characters that hang past the edge, in the three settings of text engine 26 | 34 | J4 | A comma that lets one more word onto a line, in the third setting only | No, but lines move | Not estimated | L1, E1 |
| E1 | The estimate | `measure()` and the grade give "about N lines over" when text is held. Studio adds pages by the estimate when text grows | 35 | C7, B2 | The distributor plan's worked walk (section 3.2). Ten pages grown in one or two turns, not ten | No | About 250 lines | L1, L2 |
| S1 | The rules number and the proof | Document (one project value), Record (one value; a new kind of part; both builds), the door (makes and compares the note), the host (a journal attachment; messages) | 36 to 41 | J5, C7, H1, L1, L2, B2w | Save and open gives the same fingerprints across the suite. A planted fault for each of the seven numbers in the proof. A stale seal ignored. A crash between records and note opens clean. A file from before opens and says so once. An older build refuses by name. The comparison writes to a log only, for a time | **Yes**, the first | About 400 lines over four crates | Nothing saved |
| S2 | Presets saved | A breaking style row in Document; a link from the base style and an optional one from a paragraph; the document holds the numbers and the preset's name | 42 | S1, P1 | A document with no style of its own writes the same bytes as before. A style past a limit is refused by name | **Yes** | About 500 lines | Nothing saved |
| S3 | A clearance stored on the object | Document and Record: a new field on an object | 43 | S2, decision 28 | A clearance saved, opened and undone; an older build refuses by name | **Yes** | Small | Nothing saved |
| S4 | Hyphenation, and the second rules number | Patterns as data under the rules number; hyphens on a second try; the answer carries the glyphs; the first sealed copy of the old rules | 44, 45, 46 | S3 | Pattern cases. Drawing after a hyphen matches breaking. A document saved under rules 1 opens with rules 1 and gives its saved fingerprint | The rules number rises | Medium, not estimated | Nothing saved |

**What runs side by side.**

- B1a beside C1 on day one. B1b and B2 need nothing from the core track.
- B1b, B2 and J1 beside C2a to C2c. Separate worktrees: the breaker track touches no file of
  the core track.
- C3, C4 and C5 side by side once the move is in. C6 beside C5.
- J3 beside J4. B2w beside everything from J1 on.
- P1 beside the core track once J2 is in. L1, L2 and E1 together after Milestone 2 or 3.
- Never two saved-file steps at once: S1, S2, S3 and S4 in turn.

**Lines that move before the first rules number exists.** J2 and J4 (the new breaker), C5 (row
B moves an outline one unit), C6 (the height in percent stops moving lines), L1 and L2. The
owner's saved files will reflow more than once before S1. That is acceptable only because no
user release exists. C6 and J2 must each run the report of stored gaps that no longer fall on a
line start, so none goes dead unseen.

## 5. The three milestones

### Milestone 1: the host sets text through the new breaker

- **What the author sees.** A paragraph of more than about 300 spaces, set whole paragraph, is
  planned in full where today it falls back to first fit without a word. Breaks are the same on
  every machine. When the search does fall back, it says so by name.
- **Shortest path: six steps.** C1 and B1a side by side, then B1b, then B2, then J1, then J2.
- **Decisions needed first:** 1 to 15. None of the big distributor decisions (2, 3, 6, 14) is
  needed. But decision 12, the host's use of the breaker, is a ruling on the parts table, and
  it must come before J1.
- **No saved file is touched,** though lines move in saved documents.
- **Why it is safe.** J2 still answers the old one-line question at one width. That is exactly
  the case in which today's reuse rules are safe.
- **What it does not give.** The planner still sees one width. The gain across widths comes at
  Milestone 2.

### Milestone 2: a paragraph into a narrower linked frame

- **What the author sees.** A paragraph that runs from one linked frame into a narrower one is
  planned across both widths. Fewer very loose lines at the change of width (text engine plan,
  example D). Each answer says how its breaks were chosen.
- **Shortest path: eleven steps.** Milestone 1's six, and on the core track C2a, C2b, C2c and
  C3, then J4.
- **Decisions needed first:** 16 to 21, as well as 1 to 15.
- **Not on its path:** C4, C5, C6, C7, J3 and J5. A paragraph with a per-line gap keeps the
  one-line question from C3 until C6.
- **Not checked.** Whether an author can make linked frames of different widths in the window
  today. New frames copy the last frame's box, so the author must resize one (distributor plan
  4.3). Nobody traced that this works.

### Milestone 3: text set round a picture

- **What the author sees.** Text runs round a picture at one side, in the middle, or across the
  full width, planned across the true widths beside it.
- **Shortest path: fifteen steps.** Milestone 2's eleven, and C5, C6, C7 and H1.
- **Decisions needed first:** 22 to 28, as well as 1 to 21.
- **The missing step.** Every frame the host builds has an empty list of obstacles
  (`desktop/src/paper.rs` 49, `editor/sample.rs` 19, `book/native/linked.rs` 58). Neither plan
  had a step that changes that. H1 is it.
- **Not checked.** Whether a picture placed on a page exists in the window's document in a form
  that H1 can read. Nobody looked.
- **Not in it:** a stored clearance (S3), no line left alone (distributor 23), and a place left
  empty (text engine 8). Each waits until text round a picture has been seen on a page.

## 6. The nine older rows against rules already ruled

| Row | What | Where it is fixed |
|---|---|---|
| Seam C | The cause `line_place` is in use and not ruled | Decision 19, before C3; no code |
| Seam S | Refusals without a part, a name and a sentence | C4 |
| Placement K | The same, in Placement | C4 |
| Shape 14d | The same, in shape work; flattened to `Clearance` | C4 |
| Shape B | A half sent toward minus infinity, on turned obstacles | C5 |
| Shape 14b | Causes not built; `parent_grid` stands in | C5 |
| Seam B | The per-line height rounded with no name | C6. It goes if the height stops moving the line, or it gets a cause |
| Shape D | Child steps made into a length | After this plan: wrapping never calls it |
| Placement 5d | The round of shown words runs to eight passes, not five | After this plan; it is Studio's round. The keep-rule retries of C3 follow the ruled five from the start |

Three of the nine are plainly "refusals without fixed names": seam S, Placement K and shape 14d.
The lead's earlier count of four may include how 14b drops its cause. The lead should name the
fourth or correct the count.

## 7. The decisions, merged, in the order the owner must make them

Each line gives the recommended answer and a one-line reason. "Lead" marks what the lead may
settle without the owner: wording, internal names, and how commits are split. Everything saved,
published, visible on a page, or in the parts table is the owner's. "Settled here" marks a
difference of section 3 that the lead did not rule.

### Needed before Milestone 1 (fifteen)

1. **The full check in every build** (distributor 10). **Yes.** Five lines, and every later
   step leans on it. Before C1.
2. **The badness formula** (text engine 3; text engine brief section 4). Two choices:
   - the exact cube: one hundred times the cube of the strain, as an exact ratio, rounded once
     to hundredths. It is the paper's definition, and the text engine plan section 2.2 gives it
     in full;
   - TeX's whole-number steps: the ratio scaled by 297, a ceiling at 1,290, divided by 262,144
     and rounded, with its tightness edges at 12 and 99.

   **The exact cube, if the plan shows it stays inside Numbers' limits.** It is one named
   rounding, can be worked by hand, and agrees with decision 7's exact test. TeX's steps exist
   for a 32-bit machine. What must be shown: that every product fits Numbers' 128-bit working
   for widths up to the stated ceiling (the plan argues 2 to the power 37 steps, a line about
   950 metres wide); that a width beyond it is refused by name before any multiplying; and that
   the running total for a paragraph is guarded too. Before B1a.
3. **The rounding's cause and its operation** (text engine plan, question 6). **Name it
   `line_cost`, and add the operation to Numbers.** Every other named rounding lives there, and
   Numbers' public face is ruled. Before B1a.
4. **Whole steps and exact ratios** (text engine 2). **Yes.** It frees the breaker from the
   host's unsettled scale and makes breaks the same on every machine. It reverses the guide's
   "strict doubles" for the text engine row. Before B1b.
5. **Four kinds of piece; the breaker sees no letter** (text engine 1 and 13). **Yes.** It can
   be proved without fonts. Before B1b.
6. **Two crates, the breaker on Numbers alone, the measurer in the host for now** (text engine
   12 and 40). **Yes, and rename the gate's `verity-text-engine` row to the breaker** rather
   than add a second row. The measurer's core row waits for its move. Before B1b.
7. **Is a line possible, and where does a break's charge go** (text engine 41 and 42). **On the
   exact strain, from minus one up to the tolerance; the charge outside the square and not
   squared,** as the text engine plan 2.3 has it. Both reviews merged these. Before B1b.
8. **The last line, ties, and always an answer** (text engine 28, 29 and 30, with distributor
   8). **The last line free by default. One written tie rule: fewer lines, then the longer first
   differing line. One candidate always kept alive; an overrun is set, placed and reported.**
   The lead words the tie rule. Before B1b.
9. **The searches** (text engine 5, 6 and 43). **First fit and whole paragraph only, apart from
   the judging. The author picks per paragraph. Ragged text gets one number of its own to
   start.** Settled here (section 3, item i). Before B2.
10. **The limit on searching** (text engine 36 and 9). **It counts work done, by a published
    number, never break points and never time; the fallback is named.** A count of work is the
    only limit that is bounded and the same on every machine. Before B2.
11. **Build the breaker twice** (text engine 15; W1 widened beyond the roster's three parts).
    **Yes.** It decides every line, and once the stand-in shares it, the stand-in is no longer
    an independent check. Before B2, so the interface is fixed for the twin.
12. **The host may use the breaker** (guide section 9; `xtask/src/parts.rs` 196-207). **Yes,
    directly,** with the guide and the gate changed together. The other choice is through the
    door. Without one or the other, J1 cannot be built. Before J1.
13. **The differences the host may show** (text engine plan, step T4). **Accept its five kinds
    before the shadow run, and fail on any other. Then see the list on pages before the
    switch.** Otherwise the list proves nothing. Before J1, and again before J2.
14. **How spare room is shared, for the first build** (text engine 35, with 25 as amended in
    draft 6). **In proportion, with the gaps between letters as ordinary glue.** The letters'
    own pool comes at L1. Before J2.
15. **What the stored value 1, "balanced", means** (text engine 31). **Whole paragraph with the
    paragraph's ragged number.** Today's meaning is a quirk of the trial engine. His saved
    paragraphs with value 1 will change. Before J2.

### Needed before Milestone 2 (six)

16. **The distributor lives in Placement** (distributor 1). **Already his word. Lead records
    it** in the guide. Before C2a.
17. **The paragraph question** (distributor 3 and 13). **A list of widths, then "the last
    repeats" or "no more room"; with no more room the plan runs as if the last width repeated.
    The answer's fields fixed now, with room for the method and the fallback name, and without
    places left empty.** Fixing the fields once avoids changing the seam twice. Before C3.
18. **A paragraph may be planned across a frame break** (distributor 14). **Yes.** It is the
    point of Milestone 2. The cost: resizing a later frame can change breaks in the one before.
    Before C3.
19. **Rule the cause `line_place`** (seam row C). **Yes, as used.** It clears a ruled row with
    no code. Before C3.
20. **The keep rules** (distributor 15). **The distributor owns them, and its retries follow the
    ruled round: stop when settled, or before a repeated question, or after five, marked not
    settled.** Settled here (section 3, item l). Before C3.
21. **What is broken again after an edit** (text engine 27). **Only the changed paragraph, and
    any whose widths changed; a kept answer is found by what made it.** Speed while typing,
    with no stale answer. Before J4.

### Needed before Milestone 3 (seven)

22. **Lines stand by the leading alone** (distributor 2). **Yes. A set gap is kept and the
    question starts again from its line; the height in percent scales the letters.** Without it
    neither the grade nor planning ahead is cheap. Pages that use the height move, and he sees
    them first. Before C6.
23. **Overprinting** (distributor 9). **Refuse the pair when it is entered, in Document; where
    an old file holds one, place the lines and report it.** This changes the brief. Settled here
    (section 3, item c). Before C6.
24. **The wrapping rule** (distributor 4, 5, 16, 17, 18, and 19 as to growth only). Both reviews
    merged these. **One rule. The widest opening, a tie going to the start of the line.
    Indents from inside the opening; an indent that leaves too little makes the opening too
    narrow, and the line moves down and is reported (this changes the brief; settled here,
    section 3, item b). The least width is one leading. A blocked line moves one leading. An
    obstacle grows by a square of its clearance with half its stroke.** Each is what the code
    does today or is stated in leadings. Before C5.
25. **Grade frames ahead** (distributor 6). **Yes.** One edit to one frame stops spoiling the
    rest. Before C7.
26. **Nothing derived is saved** (distributor 12, text engine 16 and 22). **Yes.** Saved lines
    would be a second authority on where text breaks. Before C7.
27. **Obstacles in the window** (new; neither brief asks it). **Yes: a picture on a page
    becomes an obstacle to the frames it overlaps, with a clearance that is not yet stored.**
    It is what Milestone 3 is. Before H1.
28. **The host's scale: what its raw numbers mean in units** (distributor brief, under its
    table). **The lead investigates and proposes; the owner rules.** A clearance shown on a
    page is a number. Settled here (section 3, item h). Before H1.

### Needed later, in order (eighteen)

29. **Fixed refusal names** (C4). **The lead proposes; the owner rules,** since they are
    published. Before C4, which is on no milestone's path.
30. **Keep the stand-in, on the breaker; its hyphen rule may change** (text engine 14). **Yes.**
    One set of cases then serves both engines (S8). Before J3.
31. **A presets page that saves nothing** (text engine 46; 47 without sharing as files).
    **Yes, once the breaker is switched in.** The author sees the effect of a number at once.
    Before P1.
32. **The distributor's choices as preset fields** (text engine 50, narrowed). **Which opening,
    the least width and the blocked step become fields, with the brief's answers as defaults.
    Hold and grow stay on the docket as the published words they are. Spill and column fill
    wait.** Moving hold and grow would change a published thing for no gain asked for. Before
    P1.
33. **The letters' own pool, and how it is drawn** (text engine 7). **Yes: a pool with its own
    limit, two parts in a hundred, shared in proportion; drawn by widening or by spacing, which
    moves no break.** Before L1.
34. **Hanging** (text engine 26). **Three settings; to start, while the breaks are chosen.**
    Before L2.
35. **The estimate** (distributor 7). **Yes, shown "about" on hold only.** Settled here (section
    3, item e). Before E1.
36. **The starting tables, and who sets them by eye** (text engine plan, question 13). **The
    owner, on pages he chooses, before S1 writes rules 1.** Rules 1 is kept as long as Verity
    keeps its promise. Before S1.
37. **One rules number** (text engine 18 and 32; distributor 20 struck). **One authored value
    on the project, changed by a record and undone like any change, covering the distributor's
    rules as well, plus a fingerprint for each font file used.** An engine's name is not a fact
    about the document. Before S1.
38. **Compatibility** (text engine 37 and 39). **From S1 on, older builds refuse newer files;
    a newer rules number opens for reading.** No release exists. Show him the full list of new
    saved fields first: the rules number, the proof, the style row and two links, the clearance.
    Reading-only applies only when no unknown field is present. Before S1.
39. **The proof** (text engine 19, 33 and 34; text engine plan question 8). **One fingerprint
    per page, from the seven numbers, most of them handed back by the distributor. Kept beside
    the records: a part of its own in the native save, an optional attachment in the host's
    journal. A docket whose round ends "not settled" gets none.** The reason it sits beside the
    records is that Undo and the seals never touch it. Before S1.
40. **Old rules and missing fonts** (text engine 20 and 21). **Keep every released set of
    Verity's own rules; hold outside shaping code to "never moved unsaid"; a missing font gets a
    stated substitute, told page by page.** It keeps the promise where it is cheap. Before S1.
41. **Record's second build for S1** (W1; the text engine plan 6.1 says no second Record build
    exists). **Build S1's Record change twice, as W1 requires, even though no full second Record
    build exists.** It is the smaller ask. Before S1.
42. **Presets saved** (text engine 4, 17 and 48). **A breaking style row; the base style points
    to one; a paragraph may point to another; the document holds the numbers and the preset's
    name. The way of searching stays a paragraph value; a preset gives its starting value.**
    A document then opens the same anywhere. Before S2.
43. **A clearance stored on the object** (distributor 19, its saved half). **Yes, after decision
    28.** Before S3.
44. **The answer carries the glyphs** (text engine 11). **Yes.** A hyphen breaks the host's
    pairing of breaking and drawing. Before S4.
45. **Hyphenation by patterns, on a second try** (text engine 45). **Yes, with the patterns and
    their licence ruled.** Before S4.
46. **Sealed copies of old rules** (text engine plan 6.6). **When the second rules number is
    proposed, and not before.** One number needs no copies. Before S4.

### Can wait (ten)

47. **Presets in layers beyond the project and the paragraph** (text engine 49). A Document
    decision of its own: named styles, which Document refuses today.
48. **Spill** (distributor 11). A fourth word beside `inherit`, `manual` and `automatic`. It
    pulls against the leading alone.
49. **The other draft-5 settings** (text engine 23, 24, 25 and 44): a size that fits, a column
    filled to its bottom, an order of give beyond the named kinds, a line more or fewer. Column
    fill must then be squared with distributor 2 and 22.
50. **A place left empty** (text engine 8). It has no precedent, and its soundness is
    unchecked. Build it only if slivers still show after Milestone 3.
51. **Distributor 21 to 24:** odd-shaped frames beyond tests, tall things in whole lines, no line
    left alone, a mark too big for its gap. 23 first.
52. **Latin only** (text engine 10). Yes, as today; no other choice is real yet.
53. **The seam built twice** (distributor plan, question 12). After C3, when it is small.
54. **The measurer in the core, and its outside code** (text engine plan step T8; H14).
    Nothing earlier needs it.
55. **Presets shared as files** (text engine 47, second half). A file that leaves the program
    is a published format.
56. **Working pieces** (distributor plan step 10). Nothing needs them yet.

### The lead may settle (four)

57. **The move as three changes** (distributor plan, question 11): the cache, the cursor, the
    tests. It is how commits are split within the code standard.
58. **The wording of the tie rule** in decision 8.
59. **Internal names, and which crate a module goes to** when nothing published moves: where
    `spacing.rs` and `breaks.rs` go.
60. **The design of cases,** and which cases are pinned in the Deep gate.

**The count.** Sixty merged decisions. Fifty-six are the owner's; one of those (16) he has
already given and the lead only records it; four are the lead's alone. They replace 73
decisions in the two briefs and the 25 questions of the two plans. Fifteen are needed before
Milestone 1, twenty-one before Milestone 2, and twenty-eight before Milestone 3.

## 8. What is deferred, and why

| Deferred | Why |
|---|---|
| The distributor plan's step 7 | Replaced by J1 and J2. The old planner is deleted, never taught lists |
| Spill | A fourth stored word; pulls against the leading alone; nobody has asked for it |
| Filling a column to its bottom | Takes the text off its steps; pulls against the leading alone |
| Presets in layers beyond two | Needs named styles, which Document refuses today |
| Presets shared as files | A published format |
| Hold and grow in the preset | They are published Docket Code words on the docket today |
| A place left empty | No precedent; soundness unchecked; the least width already drops slivers |
| No line left alone, tall things, big marks | Each moves lines; wait to see text round a picture first |
| Odd-shaped frames beyond tests | Nothing in Document can store one |
| The order of give beyond named kinds | From the Japanese rules; the first build is Latin only |
| A line more or fewer; a size that fits | Not needed by any milestone |
| Best fit | The brief defers it |
| The measurer's move into the core | Needs a ruling on outside code; nothing earlier needs it |
| Working pieces | Nothing needs them yet |
| Sealed copies of old rules | Needed only when a second rules number exists |
| Ties between objects | Studio's, not the distributor's |

## 9. What the process owes before anything is built

None of these is done.

1. **Second opinions (W4)** from the other model family, on both briefs together, since they
   overlap, and on this plan. Ask it to attack the places where this plan changes a brief:
   decisions 2, 23 and 24 (the indent), and the narrowed presets of 32 and 42.
2. **A blind read of each brief.** Both say they have had none. The blind review of this round
   read the briefs, but as part of a consolidation, not as the roster's blind read.
3. **The word keeper,** before either brief is ruled (roster section 4). New words: band,
   opening, place, survey, stretch, grade, working piece, breaker, measurer, piece, glue, break
   point, shortfall, give, strain, badness, breaking style, rules number, proof of the result,
   preset. Three clash with the guide's section 2: **box** (already "outer box"), **measure**
   (a ratio in the guide; also `measure()` and "the measurer"), and **placer** (the guide's
   last step inside the text engine, `BUILD_GUIDE.md` 154, which is the breaker's `set_line`,
   not the distributor).
4. **The record keeper,** after each ruling: the parts table, S3, S7, S10, F3, section 10, open
   rulings 6 and 8, the host's allowed list, and section 2.
5. **The planner and the task lists (W2),** one per part: Placement (C2 to C7), the seam (C3,
   J5), the breaker (B1 to B2w), the stand-in (J3), the host (J1, J2, J4, H1, P1), Numbers
   (B1a), Document and Record (S1 to S4). Then the agreement check.
6. **Rulings on twin builds (W1):** the breaker (decision 11), the seam (decision 53), and the
   Record change of S1 (decision 41).
7. **Case writers apart from builders** for every step, and every worked example checked by a
   person first (X7).
8. **Timings before trust (P5):** typing with the full check (C1); the Deep gate after B1b and
   after J1, against its 180-second budget; the shaped-frame search (B2); SHA-256 over a book
   and a font, and the comparison on opening a long document (S1).
9. **Shown to the owner on a page first:** the J1 differences, before J2; the pages that use the
   height in percent, before and after C6; text round a picture (H1); every shipped preset's
   starting values, before rules 1 (P1 and decision 36).
10. **The save safety and end-to-end watches** on S1 to S4.
11. **Two table defects in the text engine brief** that draft 6 did not fix: the rows for
    decisions 12 and 40 have their cells out of line, and there is no decision 38.

## 10. The edits made to the two briefs with this plan

**The text engine brief, draft 5 to draft 6.** "The plan" now means the text engine plan, and
the distributor plan is named apart. The distributor brief is draft 4. Decision 25 says the
order names which kinds of give may be used and their limits, and the room is shared in
proportion within them, as decision 35 says. Decision 9 says the limit on searching is named and
published, leaves what it counts to decision 36, and keeps one candidate alive. The language is
on the base style and the project, in sections 8 and 12 as in decision 17. Section 5a says a
preset gives the starting way of searching and a paragraph may override it. Decisions 49 and 50
and section 5a are narrowed as decisions 32, 42 and 47 here. Section 4 says the badness formula
is the owner's choice.

**The distributor brief, draft 3 to draft 4.** Section 9 points to the text engine brief.
Decision 20 is struck in favour of text engine 18 and 32. Decision 11 and section 7 count three
stored words today, so spill would be a fourth.

## 11. Claims about the code that the two reviews checked

**The blind review checked twenty claims.** Seventeen were confirmed as written. Three needed a
qualifier:

- The host plans the rest again at the present width only when the asked start is off the first
  plan's path. Otherwise it reuses a plan made at one width (`breaks.rs` 117-125).
- The gap tool drags between 8 and 96 raw units only without a height scale. With one it clamps
  between 25 and 250 per cent of the size (`gaps.rs` 26-32).
- A native-save reader skips an unknown kind of part: confirmed from the comments and the parse
  function. The skip itself was not traced.

**The knowing review checked twenty-one claims,** and four more facts beside them. Seventeen
were confirmed as written. Four needed a qualifier:

- "The host may use the breaker as it uses Numbers" (text engine plan, step T4): **wrong.** The
  host's list is closed. It needs decision 12.
- The native save skips unknown parts: as above, not traced.
- The move is about 1,270 lines: 1,122 in four files plus types from `flow.rs`, and the plan
  left out `breaks.rs` and `spacing.rs`.
- Studio grows text by a measuring callback: confirmed only to line 150 of `linked.rs`.

**Checked again for this plan.**

- The host's allowed list: `xtask/src/parts.rs` 196-207. Its tests may add the stand-in and
  nothing else: 236-239. The guide's matching list is marked ruled: `BUILD_GUIDE.md` 455-461.
- Only the base style may exist: `crates/document/src/validation.rs` 100-101.
- The overflow setting has three words, `inherit`, `manual` and `automatic`:
  `crates/document/src/pagination.rs` 84-96.
- The seam crate is 1,732 lines in eight files. `breaks.rs` is 110 lines and `spacing.rs` 136.
  So the move is about 1,075 lines of cursor, rules, composition and spacing, 183 of cache, and
  `breaks.rs` if it goes.

Nothing checked changes a resolution of the lead's.

## 12. What nobody has checked or timed

- **The sources.** The Knuth and Plass paper, the thesis on widening letters and `Typesetting
  sources.txt` are on the owner's desktop, not in the repository. Every line number into them is
  taken from the briefs.
- **The three ruling sheets,** row by row. Rows cited as "seam row C" and so on were taken from
  their headings.
- **The host's journal and its recovery** (`publication_session.rs`, `recovery.rs`), which the
  text engine plan took from a worker's reading.
- **Whether the host lands the whole docket before every save.**
- **Whether an author can make linked frames of different widths in the window today.**
  Milestone 2 is seen only if he can.
- **Whether a picture on a page can be read by H1** as an outline. Milestone 3 depends on it.
- **Where a docket or a frame could hold a preset,** for decision 47.
- **Studio's growing loop past line 150, and `gestures.rs`.**
- **The door's use of `measure`** beyond the fact that it holds a `placement::Cache`.
- **Any speed:** the full check while typing, the grade, the shaped-frame search, SHA-256 over a
  book, the Deep gate's present time. The work limit of two million is a guess. The text engine
  plan's count of states in a shaped frame (about 7,000 lines judged for a plain frame, 14,000 to
  90,000 for a shaped one) is reasoning, not measurement.
- **How much better the breaks will look.** Nobody has measured it, and the owner's eye is the
  test.
- **How many ordinary paragraphs reach today's limit of 300.** The count per paragraph is right;
  how many paragraphs meet it was never measured.
