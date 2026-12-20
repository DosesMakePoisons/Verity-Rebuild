# The distributor and the text engine: one plan

**Revision 2, written 2026-12-19 on the lead's order, from the owner's word of that day ("yes,
commit and push, and start all three"). Revision 1 was written the same day from two reviews of
four documents.** Proposed, except where a ruling is quoted with the owner's words and the place
in a brief that records it. Nothing here was built, run or timed.

This plan replaces the paths in `docs/plans/DISTRIBUTOR_PLAN_2026-12-19.md` (the distributor
plan) and `docs/plans/TEXT_ENGINE_PLAN_2026-12-19.md` (the text engine plan) with one path. It
cites their reasoning and worked examples; it does not repeat them. It is not the roster's plan
and task list (W2); those are owed (section 9).

"Distributor 7" is decision 7 of `docs/briefs/DISTRIBUTOR_BRIEF.md` (draft 5). "Text engine 7" is
decision 7 of `docs/briefs/TEXT_ENGINE_BRIEF.md` (draft 7). "Decision 7", alone, is decision 7 of
the merged list in section 7 of this plan. "The review" is
`docs/reviews/DISTRIBUTOR_TEXT_ENGINE_SECOND_OPINION_2026-12-19.md`. "The scoring paper" is
`docs/plans/SCORING_SCHEMES_ON_PAPER_2026-12-19.md`.

## Revision 2: what changed and why

Revision 1 was written before three things: a second opinion from the other model family (the
review), three checkers who tried to disprove it, and about twenty-five rulings by the owner. All
three are now in the two briefs. This revision brings the plan into line with them.

In plain words:

- **The breaker is three layers, as ruled.** A fixed search; a swappable scheme that answers
  eight questions for it; and presets, which are numbers. Milestone 1 builds the search and one
  scheme, Exact. The search must not assume that a scheme counts in guide units, or that a
  running total never falls.
- **Numbers gains two operations, not one:** `line_badness` (the ruled exact form) and "share a
  length by weights" (ruled sharing in proportion). Numbers is built twice under roster rule W1.
- **The search and the Exact scheme are built twice,** once by each model family, as ruled, and
  a checker that tries every set of breaks on small paragraphs is built beside them (new step
  BK). The two builds must agree before rules number 1 is frozen.
- **Reporting comes first.** The answer must carry the method used and any fallback, with fixed
  names, and an overrun must be placed instead of refused, before the step that promises the
  author is told (the review, finding 19). That small part of the old findings step is now step
  C4a, on Milestone 1's path.
- **The window's scale is ruled.** One window count is one point, 50,800 guide units. The breaker
  works in guide units. Step J1 multiplies the window's counts going in.
- **The estimate's `measure()` leaves Milestone 1.** It is built in E1, with its whole question.
- **The move into Placement is by working interfaces,** in five steps (C2-1 to C2-5), not three
  renames (the review, finding 18). The old steps C2a, C2b and C2c are retired.
- **Kept answers are ruled:** three kinds, the truth for what is saved and printed, proved
  against a layout with nothing kept. New steps K1 (kept answers by their full inputs), K2 (the
  search resumes from the first change) and K3 (a provisional layout while typing).
- **The full check proves less than revision 1 said.** It proves a landing is sound in
  structure. It does not catch a legal line that is no longer the best. K1's comparison does.
- **Settling.** A document's settling need is page numbers, footnotes or neither, as ruled.
  Milestones 1 to 3 rely on no settled answer. Bringing the window's loop to up to five laps is
  tech debt, step ST, before any saved proof, not a prerequisite of the milestones. (The ruling of
  2026-12-10 said "a round of five passes"; by his ruling of 2026-12-20 a round's pass is now a
  lap.)
- **Pictures in Milestone 3.** The window must read each font's rise and fall (new step H0). The
  door must describe a picture to Placement. Step H1 now names the live frame builders. A picture
  needs a saved wrap setting (new step H2), so Milestone 3 waits on the save design.
- **Save and reopen.** The earlier design does not stand. It is requirements only. Every saved-file
  step is now blocked on a fresh design with the save safety watch (new step S0).
- **The TeX scheme** is built once, after Milestone 1 and before rules number 1 is frozen, proved
  against real TeX (new step BT). Whether TeX may be installed is not ruled.
- **Proofs.** Each proof a wrong build would pass is replaced by one that would catch it (the
  review, finding 20).
- **Decisions** are now three lists: ruled, still needed before Milestone 1, and later. Revision
  1's numbers are kept; new decisions are numbered from 61.
- **Corrected after revision 2 was first written** (on the lead's order, from the other family's
  reviewer). First fit's proof no longer compares it with the cheapest answer, which it is not
  meant to find: it is checked against a first-fit reckoning written apart, and its cost against
  the checker's cost of given breaks. The checker now offers both a cost for given breaks and the
  cheapest set; only the whole-paragraph search is held to the cheapest. And the sixteen rulings
  once listed as still needed are recorded as ruled, with the rulings of 2026-12-20: the words,
  three guide amendments, and the eight points of the first build step, among them that badness
  is taken of the strain's size and that the running total governs sharing (ten among three is
  3, 4, 3). The breaker's layering is `docs/plans/BREAKER_LAYERING_2026-12-20.md`; the first
  step's task list is `docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`.
- **Sizes are gone from the step table.** The review found the line counts could not be assumed,
  and this revision invents none.
- **Words.** "Story" is ruled: one chain of frames in a docket. A docket can hold several.

## The two-minute summary

**Three things an author will see, in this order.**

1. **Milestone 1: the window sets text through the new breaker.** Long paragraphs stop falling
   back silently at 300 break points. Breaks are the same on every machine. A fallback is named
   to the author, and a line too wide for one letter is placed and reported. No saved file is
   touched, though lines move. **Eight steps.**
2. **Milestone 2: a paragraph that runs into a narrower linked frame is planned across both
   widths.** Kept answers are proved against a fresh layout. **Sixteen steps,** the eight above
   and eight more.
3. **Milestone 3: text set round a picture.** The owner's first stated priority. Lines keep their
   letters, by the font's stated rise and fall, clear of the picture. **Twenty-three steps,**
   one of them a design on paper. It cannot finish before the save design (S0), because a
   picture needs a saved wrap setting.

**Rulings.** The sixteen once listed as still needed before Milestone 1 were ruled on
2026-12-19, and the words, three guide amendments and the eight points of the first build step
on 2026-12-20 (section 7.1). Two unruled points are owed before B1b and B2 (section 9).

**The first build step** is B1a, by its task list
`docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`. Where it sits among the breaker's
layers is `docs/plans/BREAKER_LAYERING_2026-12-20.md`.

**The biggest risk.** A kept answer handed back stale. Today the code reuses lines by rules that
are safe only because the engine never sees a later width. From step C3 it does. The full check
cannot catch a legal line that is no longer the best. So K1 proves every kind of reuse by
comparing it with a layout made with nothing kept, and it is on Milestone 2's path.

## 1. How this plan was made

**Revision 1.** Two reviewers each read the two briefs and the two plans and checked claims
against the code at commit 08a517c. One was blind to the history; one knew it. The lead compared
them and ruled how each difference was settled (section 3). All were of one model family.

**Revision 2.** The other family's second opinion read the briefs, the plans and the code at
commit d646124. Three finding checkers then tried to disprove it; where they differed from it,
the briefs follow the checkers. The owner ruled about twenty-five points. Both briefs were
redrafted: the distributor brief to draft 5, the text engine brief to draft 7. This revision was
written from those two drafts, the review's findings 17 to 21, `docs/TECH_DEBT.md`, the scoring
paper, the roster and the guide's sections 9 and 10. This writer read no code.

## 2. Where the two reviews agreed (revision 1, kept as the record)

Each line says whether revision 2 keeps it.

1. **Two tracks, then a join.** Kept.
2. **The distributor plan's step 7 goes;** the new breaker replaces the window's old planner.
   Kept.
3. **The full check comes first.** Kept as C1, but what it proves is narrowed (C1 in section 4).
4. **The move to Placement is three changes.** Overtaken: the review found it cannot be three
   renames. It is five steps by working interfaces (distributor 33).
5. **The breaker is a crate on Numbers alone.** Kept, and ruled (decision 6).
6. **One rules number.** Kept, still proposed (decision 37).
7. **Nothing derived is saved.** Kept, still proposed (decision 26).
8. **An overrun line is set, placed and reported.** Kept, and brought forward to C4a.
9. **Saved-file steps come last and one at a time.** Kept, and now blocked on S0.
10. **Defer** the list of revision 1. Kept, except that a line more or fewer is now ruled in its
    two strengths (text engine 44) and still built later.
11. **The text engine brief cannot be read alone.** Fixed in its drafts 6 and 7.
12. **`spacing.rs` and `breaks.rs`.** Overtaken: each is placed by the working-interface move.

## 3. Where the two reviews differed, and how each was settled (revision 1, kept as the record)

The lead's settlements of revision 1, with what has become of each:

1. **Structure:** two tracks, then a join. Kept.
2. **Three milestones,** in the same order. Kept.
3. **The window may not use the breaker without a ruling** (`xtask/src/parts.rs` 196-207; its
   tests may add only the stand-in, 236-250). Kept. Decision 12 is now ruled. The
   review adds that the door may not use the breaker either (`parts.rs` 103-106).
4. **The letters' give waits until after Milestone 2,** with letters as ordinary glue meanwhile.
   Overtaken: the letters' give may never be glue (text engine 55). Ruled now: nothing gives
   between letters in the first build (text engine 60; decision 73).
5. **Presets.** Kept: a page that saves nothing first, layers for named styles deferred.
6. **One rules number.** Kept, proposed.
7. **The badness formula is the owner's.** Now ruled: the exact form (decision 2).
8. **When the search gives up, one candidate is kept alive.** Overtaken. Ruled instead: the
   paragraph is set afresh by first fit, with six states (decision 8, its fallback part).
9. **The move includes `breaks.rs` and `spacing.rs`.** Overtaken by the working-interface move.
10. **The nine older rows.** Kept (section 6), with row 5d's home changed.
11. **Process.** Kept (section 9).
12. **Decisions** in one merged list. Kept, now in three lists (section 7).

The differences revision 1 settled itself:

| # | The difference | Revision 1 | Revision 2 |
|---|---|---|---|
| a | Leading alone before or after the grade | Before | Kept: C6 before C7 |
| b | An indent that leaves too little | Move down a strip and report | Overtaken. Ruled otherwise: the strip is passed over, the text goes on, and a line that can never fit is drawn with its indent cut down, and flagged (distributor 16) |
| c | Overprinting lines | Refused when entered; old files placed and reported | Ruled, close to this, and no effect such as a stacked headline may be lost (distributor 9) |
| d | Tall things, a lone line, a big mark | Wait until after Milestone 3 | A lone line by a picture is ruled: allowed and flagged (distributor 23); it is in C7. The other two still wait |
| e | The estimate | A step after Milestone 3 | Kept: E1 |
| f | Where the findings step goes | Right after the move, on no path | Overtaken. Its reporting part is C4a, on Milestone 1's path (the review, finding 19). The rest is C4b |
| g | Where the window's big comparison runs | By hand with a dated record; a small set pinned in the Deep gate | Kept |
| h | When the window's scale is settled | Before the obstacle step | Ruled (decision 28) |
| i | Ragged text's own numbers | One number in the whole-paragraph step | Kept, proposed |
| j | Letters' pool and hanging before the first rules number | Yes | Kept: L1 and L2 before S1 |
| k | The breaker's twin build | Beside the search | Ruled (decision 11). Its interface is fixed before B1b is built, so the first build does not settle the answer by accident |
| l | Keep-rule retries | Follow the ruled five laps | Overtaken. Set aside by the lead until page references or footnotes are built; proposed, inside one lap and capped (distributor 15) |
| m | Count of decisions | 60 | 60 kept, and 61 to 85 added |

## 4. The steps

**How to read the table.** "B" steps are the breaker track: Numbers and the new crate. "C" steps
are the core track: Placement, the seam and shape work. "K" steps are kept answers. "J" steps
join the tracks in the window and the stand-in. "H" steps bring pictures into the window. "P",
"L", "E" and "G" steps come after the milestones. "ST" is the observation laps. "S" steps touch a
saved file. Decision numbers are section 7's. A step whose job is unchanged keeps its name; a step
whose job is new has a new name. "Changed" means the same job with a changed content or proof.
Every step leaves the gate green and the program working.

No step has a size. The review found that revision 1's estimates could not be assumed to stay
inside the code standard's limit of about 400 changed lines; the planner sizes the tasks (W2).

| Step | Name | What is built or changed, and where | Rulings first | Depends on | What proves it | Saved file | Runs beside |
|---|---|---|---|---|---|---|---|
| P0 | What the process owes | The remaining rulings, the word keeper, the guide and roster amendments, the planner's task lists (section 9) | Section 9 | Nothing | Ruled decisions; a word list with no clashes; ruled task lists with the agreement check passed | No | Nothing is built before it |
| B1a | Numbers' two operations. *Changed* | `crates/numbers`, as `docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md` sets out: `line::badness`, one hundred times the cube of the strain's size, rounded once to hundredths by `line_badness`, never above 10,000, handing back the value and its true loss; and `line::share_by_weights`, each place taken once from the running total by `line_place`, so ten among three equal weights is 3, 4, 3. Built twice, once by each family (W1) | Ruled 2, 3, 14, 19, 86, 87, 88 | P0 | Cases written by a case writer apart from both builders, and both builds agree on every one. A shortfall and a give at 2 to the power 37. The ceiling test as the cube of the shortfall against 100 times the cube of the give, never the form that can pass 128 bits. A number past its range refused by name (`strain_range`, `no_weight`, `weight_range`). A strain below nought scored by its size. Exact halves of both signs in sharing; badness can meet none. Ten among three equal weights giving 3, 4, 3, never 4, 3, 3. Shares that sum exactly to the length; equal weights equal to equal sharing; a weight of nought. Planted faults: the cube made a square, the rounding sent down, the ceiling test written the overflowing way | No | C1 |
| BK | The try-everything checker. *New* | In the breaker's tests: a small, plain program, written by a case writer and not by either builder, that offers two things. First, the cost of a given set of breaks, line by line and in total, by the Exact scheme. Second, the cheapest set, found by listing every allowed set of breaks for a small paragraph and costing each, with the tie order. The first serves first fit and the fallback; only the second serves the whole-paragraph search | Ruled 5, 7, 8 | B1a | Its own cases worked by hand and checked by a person (X7): the text engine plan's examples A to E, both the cost of each set of breaks shown there and the cheapest; and the text engine brief's compulsory cases | No | B1b |
| B1b | The search's frame, the Exact scheme, and first fit. *Changed* | A new crate on Numbers alone. The four kinds of piece; a line ends only at a break point the measurer supplied. The scheme's interface with all eight questions, and the Exact scheme's answers. The search assumes neither a step's size nor a running total that never falls. First fit; `set_line` by `line_place`; refusals with fixed names; the method in the answer. The gate's `verity-text-engine` row and the guide's parts table change together Ruled 1, 4, 5, 6, 7, 8, 19, 61, 71, 72, 73, 74; owed 75 | B1a, BK | **First fit is not checked against the cheapest answer.** Its breaks equal a first-fit reckoning written apart by the case writer from the brief alone: on each line, the last supplied break point at which the line fits with nothing shrunk, as the brief and the text engine plan define first fit; a line always takes at least one piece. The cost of those breaks, line by line, equals BK's cost for the same given breaks. One case must show the two searches differ: the text engine plan's example C, where first fit sets a b c / d e f / g h i at 2,697,443.3738 and the cheapest set is a b c d / e f g h / i at 11,812.6738; first fit's cost is the higher. The case of the box 9, the hyphen of 2 and the box 1. A very loose first line charged nothing for a line before it. A line with no give that fits exactly. Each step of the tie order. Every class edge, on the strain. The same answers in a debug and a release build. A test scheme with signed charges and its own step size run through the same search. Planted faults: the cube made a square, a class edge moved, the shrink limit ignored, the first line seeded "normal" | No | C track, B2w |
| B2 | The whole-paragraph search. *Changed* | Same crate. Candidates kept apart by every difference that can change what follows (text engine 53); line numbers counted as one only as text engine 54 says; no early stop without a proof (56); the three limits, with work for the fallback set aside before the search starts; the fallback finished as ruled; when the room ends, as ruled; ties by the scheme's order; one ragged number; the method and the fallback named. No `measure()`. No empty slots Ruled 8 (fallback), 9, 10, 17 (room ends), 71; owed 75 and 43 (section 9) | B1b | On small paragraphs, the winning cost and breaks equal BK's cheapest set, case by case; this is the one step whose answer is checked against the cheapest. A paragraph that falls back is not: the fallback's breaks equal the case writer's first-fit reckoning, and their cost BK's cost for those breaks. The hyphens-in-a-row case, with typed hyphens. Widths 100, 100, 40, 100, where line three is told apart. The room of one line with words 6, 3 and 3, under the headline and the body numbers. The work limit passed and reported. The fallback always finishing. Another copy of the repeating width never causing a fallback. Planted faults: the hyphen count left out of a candidate; the early stop put back. A 300-break-point shaped case timed (P5) | No | C track, B2w |
| B2w | The second build of the search and Exact. *Changed: ruled* | The same interface, built again from the brief by the other model family, without seeing B1b or B2 | Ruled 11 | The interface agreed before B1b is built | The two builds agree with each other on every case, breaks, costs and states. Each search is also checked as B1b and B2 are: first fit and the fallback against the first-fit reckoning and BK's cost of given breaks; the whole-paragraph search against BK's cheapest set. Each difference sorted as W1 says: a fault in one build, a faulty case, or a question for the owner | No | Everything from B1b on. Agreement is needed before S1 |
| C1 | The full check in every build. *Changed proof* | The seam's reused path runs the full check always (`crates/text-seam/src/cache.rs` 96-99) | 1 | P0 | The 7 reuse and 4 continuation cases in a release build. A planted kept answer that is unsound in structure is caught in release and missed by the narrow check. Typing timed before and after. Not claimed: it cannot catch a legal line that is no longer the best; K1 proves that | No | B track |
| C4a | Reporting first. *New: the part of C4 that Milestone 1 needs* | The seam's one-line answer gains the method and the fallback, with fixed names (`crates/text-seam/src/flow.rs` 83-90 and 126-141). Placement places an overrun and reports it, on the fresh and the kept path (`crates/placement/src/placed.rs` 40-42 and 285-287). The seam's refusal of an overrun of more than one joined group (`cursor.rs` 179-188) is made to agree with the last-resort rule, or changed on purpose. The seven test engines follow | 74, 8 (overrun) | P0 | One letter wider than its line, placed and reported, fresh and kept. A test engine's forced fallback named in the answer. Planted faults: the name dropped; the refusal put back | No, but the names are published | B track |
| J1 | The window runs the breaker in shadow. *Changed* | `desktop/src/font/`: the window's counts become pieces in guide units, each count multiplied by 50,800, which is exact; the 1/10,240 sub-step goes; the advance, the tab stops and a title's width get named roundings. The breaker runs beside the old engine; the author sees no change. The gate's host list and the guide gain the breaker | 12, 13, 73; ruled 28 | B2, C4a | A written list of differences, each in a kind accepted before the run (decision 13 lists them). Any other kind fails, and no kind such as "nearly tied" is allowed. A small set pinned in the Deep gate; the large run by hand, dated | No | C track |
| J2 | The window answers `line` through the breaker | The one-line question is answered by the new breaker at the asked width, with no limit of 300, and the method and any fallback reach the author through C4a's fields. The old `choose`, `paragraph_breaks`, `best_line`, `extend_paths` and `planned_break` are deleted | 13 again, 9; ruled 14, 15 | J1, C1, C4a | J1's list accepted on pages. A paragraph of about 400 words, inside today's limit of 4,096 bytes, whose answer names the whole-paragraph search as the method that finished, where today it falls back without a word. A forced fallback shown to the author by name. The window's own tests | No, but lines move in saved documents | C track. **Milestone 1** |
| C2-1 | The move, part 1. *New* | Separate the check of one engine answer from the rest of the seam's code, and test it on its own | 16, 77 | C1 | All seam and Placement tests pass; the new check's own cases | No | B track |
| C2-2 | The move, part 2. *New* | Set up the landing types and operations that Placement will own. The engine's own failure type is split, so the seam names no frame | 16, 77 | C2-1 | All tests pass. The gate shows the seam using no Placement type | No | B track |
| C2-3 | The move, part 3. *New* | Move one working landing path into Placement with what uses it, including the door's use of the seam's flow and spacing types (`crates/door/src/story.rs` 200-239) | 16, 77 | C2-2 | All tests pass. Every changed public name of the door listed and read by a person | No | B track |
| C2-4 | The move, part 4. *New* | Move the kept-answer code once the operations it needs (`cursor/composition.rs` 18, 39, 118, 168, 261) can be reached in Placement. The lock (`cache.rs` 33) goes, and the kept value is handed in and back, unless a ruling keeps it | 16, 77 | C2-3 | All tests pass. No lock in the core without a ruling (code standard, section 4) | No | B track |
| C2-5 | The move, part 5. *New* | Move the remaining tests with their code, place `breaks.rs` (its method on `Question`, 53-64) and `spacing.rs` (the boundary sums and the `Ink` type apart), and remove the old paths | 16, 59, 77 | C2-4 | The same cases pass from their new homes. Used-by lines and maps updated | No | B track |
| C3 | The paragraph question beside the old one. *Changed* | Seam: a list of widths, then "the last repeats" or "no more room". The answer's fields fixed now: each line's ink (empty until H0), the method, the fallback and where to resume. Placement works one story at a time and asks once per paragraph. Keep-rule retries happen inside one lap, capped. Everything is laid out once. Answered at first by a ready-made answer built from `line`. A paragraph with a set gap is still asked a line at a time | 17, 18, 20 (as proposed); ruled 17 (room ends), 63 | C2-5 | **A test engine whose answer depends on a later width,** so that resizing a later frame while a paragraph crosses into it changes an earlier line; an engine that answers a line at a time cannot show this. An empty list with "no more room" sets no line; with "the last repeats" it is refused. The first-line indent never on the repeating width. All tests pass. Each changed call count read by a person (X7) | No | B track |
| K1 | Kept answers by their full inputs. *New* | Placement and the seam: the three kinds of kept answer, each reused only when every one of its inputs is compared equal, item by item (text engine brief section 6; distributor brief section 6a). Never one fingerprint of a whole question, never sameness of objects in memory | Ruled 21 | C3 | After an edit, two separate frame resizes, adding a frame, removing a frame, changing tabs and changing a keep rule, the answer with kept work equals one made with nothing kept, in breaks, methods, findings and positions, in a release build too. A planted stale line that is legal (words 6, 3 and 3; widths 10 then 7, changed to 10 then 3) is caught by the comparison | No | J3 |
| J4 | The window answers the paragraph question. *Changed proof* | The measurer hands the whole list of widths to the breaker. A kept answer is found by all of its inputs (K1) | Ruled 21 | J2, C3, K1 | The same paragraph set under constant widths and under changed later widths: the expected earlier break must change, and each answer names its method. A case that forces the fallback and sees it reported | No, but lines move | J3. **Milestone 2** |
| J3 | The stand-in over the breaker | `crates/stand-in` makes pieces and calls the breaker. Its row in the guide's parts table and its entry in the gate change together | 30 | B2, C3 | Every seam case against the stand-in. Answers without a hyphen do not move; those with one are looked at and pinned again. The odd size: at size 11, two halves rounded apart give 6 and 6, while a running total gives 11; the expected answer is written before the run | No | J4 |
| J5 | The old question retired. *Changed dependency* | `line` leaves the engine's trait. The seven test engines follow | None new | J3, J4, C6 | Every test, each changed count looked at (X7) | No | C track |
| C4b | The rest of the findings. *Changed: was C4* | Seam, Placement, shape work: every refusal carries the part, the fixed name, what is in the way and a sentence. Shape refusals no longer flattened to `Clearance` | 29 | C4a, C2-5 | Seam row S, Placement row K and shape row 14d closed. Planted faults | No, but names are published | C5 |
| C5 | The wrapping rule in one place. *Changed* | Placement: one function from a line's slot and reach to the chosen band. The reach is tested, not the strip. Indents as ruled; the four states beside a picture as ruled; the least width one leading; the search down a frame bounded; paragraph spacing added once. Every rounding named, with a new one for the rise and fall. The inside of a shaped frame in tests only. Shape rows B and 14b fixed | 24; ruled 24 (indents), 68, 69 | C2-5 | The distributor plan's examples A to G worked again by hand with a stated rise and fall, checked by a person (X7), and used as independent coordinates. The review's hanging letter beside a picture, with a clearance of 2 and with none. An odd stroke. A fractional crossing. An indent too wide for one strip, and for every strip. A line that can never fit, drawn with its indent cut down and flagged. A frame with its switch on; a frame with a border that ink crosses. Exact halves of both signs with a nonzero origin; 30 and 45 degrees tested apart (N6) | No, but row B moves an outline by one unit | C6, H0 |
| C6 | Lines by the leading alone. *Changed* | Placement: the floor of one unit goes; the height in percent scales the letters and no longer moves the line. A set gap as ruled: it fixes the lines above it and the rest is broken afresh; a gap whose point no longer starts a line is kept, flagged idle and never snapped. Line spacing as ruled: a pitch on or above the line before is refused in Document when entered; an old file holding one is placed and reported; a stacked headline still works | 22; ruled 22 (set gap), 23 | C2-5 | `tests/flow/mixed.rs`; the window's `dual_line_height_and_gap`. An idle gap kept and flagged. A stacked headline set as today. A report of every stored gap or height that no longer falls on a line start, run on the owner's own files. Every sample page that uses the height shown to the owner before and after | No, but lines move | C5 |
| C7 | The grade. *Changed* | Placement: the survey keeps the plain geometry and the edges of every blocked region, and the author's rules are applied after it. A kept stretch is known by all of its inputs, a frame's title among them. A lone line above or below a full-width picture is flagged on the landed text, never moved. The callback from the seam's old code goes | 25, 26; ruled 51 (lone line), 70 | C5, C6 | A grade compared with coordinates and bands worked by hand apart from the code, not only with a grade made with nothing kept. Two leadings in one frame. A moved obstacle spoils only the frames it touches. A lone line flagged, then confirmed by the author; a one-line paragraph never flagged | No | H0 |
| H0 | The rise, the fall and the ink. *New* | The window's measurer reads each font's stated rise and fall at the paragraph's size and hands them over before a paragraph is broken, each by a named rounding. The answer carries each line's actual ink above and below its baseline. Today no font's rise or fall is read anywhere; the window reads only a font's whole height | 82, 44 (the ink only); ruled 68 | J4 | Each figure checked by a person against the font file's own tables. A deep letter reported as ink beyond the reach. Planted faults in each rounding | No | C5, C7 |
| S0 | Save and reopen, designed again. *New: documents only* | A fresh design for every saved form, from the requirements of the text engine brief, section 8.3, with the save safety watch, and the end-to-end watch on the reopening proofs | 81 | P0 | A ruled design. The save safety watch's sequences written as cases: save, open, edit, save, open; a crash between the records and the proof; the real recovery path; older readers tried, not assumed | No: a design | May start at once |
| H2 | A saved "text avoids this" setting on a picture. *New; blocked on S0* | The window's artwork data gains the setting. Whether the clearance is saved with it (S3) is for the design | 78, 81 | S0 | The save safety watch's sequences for the new field. An older build's behaviour tried, not assumed | **Yes** | Nothing saved |
| H1 | Pictures reach the frames. *Changed* | The door describes a picture to Placement as a rectangle, an angle and a clearance, and builds the obstacle. The live builders pass the pictures that overlap each frame: `paper::text_frame` (`desktop/src/paper.rs` 49), `native/gestures.rs::frame_plan`, `editor/publication.rs::restore_plan` and `editor/resize.rs::make`. The door owns the list for as long as the plan lives. Moving, rotating, deleting and undoing a picture refresh the text. Not `desktop/src/book/native/linked.rs`, which is test-only (`book/native.rs` 66-67) | 27, 78 | C7, H0, H2, K1 | The production paths traced. A picture at one side, in the middle and across the full width, matching the reworked examples by coordinates worked by hand. Moving, rotating, deleting and undoing a picture with text present. Neighbouring pages, unrelated frames and other stories unchanged. Shown to the owner | No, beyond H2 | **Milestone 3** |
| K2 | The search resumes from the first change. *New* | The breaker keeps its candidates so a search can resume; the distributor hands over the line number from which the widths differ | Ruled 21; 83 | B2, K1 | A resumed answer equals a fresh one, earlier breaks included. Each unsafe case (a line more or fewer asked for, a forcing try, anything that looks ahead) searched from the start | No | K3 |
| K3 | A provisional layout while typing. *New* | The window shows a provisional layout, flagged so, that settles at a pause or on leaving the paragraph | Ruled 21; 83; guide P3 amended | K1, J4 | A change inside a line's range, W − N − T×Y ≤ d ≤ W − N + Z, moves no break. One outside it reflows by first fit from that line down, across frames. Lines above the caret never move. After the settle, the layout equals one made with nothing kept. A save or a print made while typing waits for, and holds, the true answer | No | K2 |
| P1 | Presets, on a page that saves nothing. *Changed proof* | The line breaking settings as a table of fields; the shipped presets as data; a page showing the paragraph under the cursor set with a preset, with lines over or short and strained lines coloured | 31, 32, 76 (presets belong to one scheme) | J2 | For each preset, which field caused each difference from another, with breaks and costs worked out first. The owner sets the starting values by eye, on pages the owner chooses | No | C track |
| L1 | The letters' own give | The letters' give carried on the boxes, never as glue, with its own hard limit. How the letters join the sharing is ruled first | 33 | J4 | Example E worked again where two in a hundred binds. A case where no space remains to take the rest | No, but lines move | L2 |
| L2 | Hanging | Characters that hang past the edge, in the three settings | 34 | J4 | A comma that lets one more word onto a line, in the third setting only | No, but lines move | L1 |
| E1 | The estimate. *Changed* | `measure()` is first built here, with its whole question, tabs included; with the grade it gives "about N lines over" on hold. Studio adds pages by the estimate | 35 | C7, B2 | Three words of 10 with spaces of 1: the estimate may say four lines, and the landing sets three. No text left out and no page removed on an estimate. A narrow band, a forced break and a word wider than its line each get the stated answer. Ten pages grown in fewer turns, with today's progress check kept | No | L1, L2 |
| G1 | Glyphs and drawn positions in the answer. *New* | Each line's glyphs and where they stand, shaped once, handed on for drawing and for a proof | 44 | H0 | Drawing after a break matches breaking. The positions the distributor hands over (distributor brief section 7a) are complete | No | L1, L2 |
| BT | The TeX scheme. *New: ruled* | Built once, after Milestone 1 and before rules number 1 is frozen | Ruled 62; 80 | J2, B2 | Fontless paragraphs fed to real TeX and to the scheme; their traces compared break by break: badness, class, demerits and totals. Examples C and D first, then seeded paragraphs (the scoring paper, section F). Needs a TeX installation, which is not ruled | No | Anything after Milestone 1 |
| ST | The settling need and up to five laps. *New: tech debt* | The settling need as ruled; the window's loop skipped for a document whose need is "neither"; the loop brought to up to five laps and the ruled order of stops, testing for a repeat before it measures; unsettled laps hand back the last layout, flagged | 79, 84; ruled 64, 65 | None of the milestones | A "neither" document laid out once, with no second lap. A contents list settling on the third lap. Laps that settle on lap five flagged settled. A repeated question found before it is asked. Laps stopped after five handing back the last layout, naming what keeps moving and the pages it moves between | Perhaps: whether the settling need is stored is open | Before S1, and before any page reference or footnote work |
| S1 | The rules number and the proof. *Blocked on S0* | As the design of S0 says. The earlier layout (a project value, a journal attachment, a native part) is withdrawn | 36 to 41, 76 | S0, ST, G1, B2w agreed, BT, L1, L2, P1's starting values, J5, C7, H1 | Save and open give the same proof across the suite. The proof catches a changed glyph offset, a moved frame origin and a different sharing of space, each changed on its own. Older readers tried, not assumed. The save inside Record's six-second limit, its added cost reported apart | **Yes**, the first | Nothing saved |
| S2 | Presets saved. *Blocked on S0* | The line breaking settings in Document, saved field by field with which fields are set where | 42 | S1, P1 | A document with no style of its own writes the same bytes as an S1-format document without the optional style fields. A style past a limit refused by name | **Yes** | Nothing saved |
| S3 | A clearance stored on the object. *Blocked on S0* | As the design says; it may join H2 | 43 | S2, or H2 | The artwork storage decision made first. A clearance saved, opened and undone; an older build tried | **Yes** | Nothing saved |
| S4 | Hyphenation, and the second rules number. *Blocked on S0* | Patterns as data under the rules number; hyphens on a second try; the first frozen copy of the old rules | 45, 46 | S3, G1 | Pattern cases. Drawing after a hyphen matches breaking. A document saved under rules 1 opens with rules 1 and gives its saved proof | The rules number rises | Nothing saved |

**What runs side by side.**

- B1a and C1 on day one. B1a is built twice, so two builders start.
- BK beside B1b; B1b and B2 need nothing from the core track. B2w from B1b on.
- C4a beside the breaker track. J1 waits for B2 and C4a.
- C2-1 to C2-5 in turn, beside the breaker track, in separate worktrees.
- After C3: K1, then J4 and J3 together. C4b, C5 and C6 side by side once the move is in.
- H0 beside C5 and C7. S0 may run at any time, since it is a design.
- After Milestone 1: BT, P1. After Milestone 2: K2, K3, L1, L2, E1, G1.
- Never two saved-file steps at once: H2, S1, S2, S3 and S4 in turn.

**Lines that move before the first rules number exists.** J2 and J4 (the new breaker), C5 (row
B moves an outline one unit), C6 (the height in percent stops moving lines), L1 and L2. The
owner's saved files will reflow more than once before S1. That is acceptable only because no user
release exists. J2 and C6 each run the report of stored gaps that no longer fall on a line start.

## 5. The three milestones

### Milestone 1: the window sets text through the new breaker

- **What the author sees.** A paragraph of more than about 300 spaces, set whole paragraph, is
  planned in full where today it falls back to first fit without a word. Breaks are the same on
  every machine. A fallback is named on the paragraph. A line that one letter is too wide for is
  placed and reported, not refused. Lines move in saved documents.
- **Its steps, in order: eight.** B1a (built twice); BK; B1b; B2; C1 beside them; C4a beside
  them; then J1; then J2. B2w starts with B1b but is not on the path.
- **C1 is on the path by choice.** The review found it is not a technical need of the breaker or
  of the shadow run. It is small and every later reuse leans on it, so it is done before J2.
- **Rulings first:** all ruled (section 7.1), except the two points owed in section 9.
- **Why it is safe.** J2 still answers the old one-line question at one width. That is the case
  in which today's reuse rules are safe.
- **What it does not give.** The planner still sees one width.

### Milestone 2: a paragraph into a narrower linked frame

- **What the author sees.** A paragraph that runs from one linked frame into a narrower one is
  planned across both widths. Fewer very loose lines at the change of width (the text engine
  plan, example D). Each answer says how its breaks were chosen. Resizing the later frame can
  change a break in the frame before it, which is the stated cost of distributor 14.
- **Its steps, in order: sixteen.** Milestone 1's eight; then C2-1, C2-2, C2-3, C2-4 and C2-5; then
  C3; then K1; then J4.
- **Rulings first:** 16, 17, 18, 20 and 77, beside those of Milestone 1. Kept answers (21) are
  ruled.
- **Not on its path:** C4b, C5, C6, C7, J3, J5, K2 and K3. A paragraph with a set gap keeps the
  one-line question until C6.
- **Checked by the review, not run.** An author can make linked frames of different widths:
  `desktop/src/editor/resize.rs` 169-194 resizes a selected frame and previews the linked flow,
  and `editor/publication.rs` 204-213 rebuilds frames from their own rectangles. Nobody operated
  the window.

### Milestone 3: text set round a picture

- **What the author sees.** Text runs round a picture at one side, in the middle, or across the
  full width, planned across the true widths beside it. A line's reach, by the font's stated
  rise and fall, stays clear of the picture and its clearance. Unusual ink that still touches is
  warned of. A lone line above or below a full-width picture is flagged for the author to confirm.
- **Its steps, in order: twenty-three.** Milestone 2's sixteen; then C5 and C6 side by side; then
  C7; H0 beside them; S0, the save design, at any time before H2; then H2; then H1.
- **Rulings first:** 22, 24, 25, 26, 27, 78, 81 and 82, beside the earlier ones.
- **It waits on the save design.** A picture needs a saved "text avoids this" setting
  (distributor 32), and every saved-file step is blocked on S0. Until S0 is ruled, Milestone 3
  cannot be finished.
- **What the window lacks today.** No live code hands a picture to a frame; every frame is built
  with an empty list of obstacles (`desktop/src/paper.rs` 49). The window may not use shape work,
  and the door offers no way to describe a picture. A picture (`Object`, `desktop/src/book.rs`
  70-85) has a rectangle in page counts, no wrap setting and no clip; its angle is kept apart and
  its unit is not established. No font's rise or fall is read.
- **Not checked.** Whether moving or rotating a picture refreshes the text today. Deleting one
  does.
- **Not in it:** a stored clearance (S3) unless the design joins it to H2; tall things in whole
  lines; a mark too big for its gap; a slot left empty.

## 6. The nine older rows against rules already ruled

| Row | What | Where it is fixed |
|---|---|---|
| Seam C | The cause `line_place` is in use and not ruled | Decision 19, now before B1a, since "share a length by weights" uses it; no code |
| Seam S | Refusals without a part, a name and a sentence | C4b |
| Placement K | The same, in Placement | C4b |
| Shape 14d | The same, in shape work; flattened to `Clearance` | C4b |
| Shape B | A half sent toward minus infinity, on turned obstacles | C5 |
| Shape 14b | Causes not built; `parent_grid` stands in | C5 |
| Seam B | The per-line height rounded with no name | C6. It goes if the height stops moving the line, or it gets a cause |
| Shape D | Child steps made into a length | After this plan: wrapping never calls it |
| Placement 5d | The laps of shown words run to eight, not five | ST, as tech debt. Milestones 1 to 3 rely on no settled answer |

Three of the nine are plainly "refusals without fixed names": seam S, Placement K and shape 14d.
The lead's earlier count of four is still unexplained.

## 7. The decisions

"Lead" marks what the lead may settle without the owner: wording, internal names, how commits are
split, and the design of cases. Everything saved, published, visible on a page, or in the parts
table is the owner's. Every merged number of revision 1 is kept. Where a ruling covers only part
of a merged decision, the part is named, and the rest is listed where it still stands.

### 7.1 Ruled

Each with the owner's words and where it is recorded. The first table holds the rulings of
2026-12-19 that revision 2 first listed; the second, the sixteen that revision 2 listed as still
needed, which the owner ruled the same day; the third, the rulings of 2026-12-20.

| # | What is ruled | The owner's words | Recorded in |
|---|---|---|---|
| 2 | The badness: one hundred times the cube of the strain, to the nearest hundredth, never above 10,000 | "yes, the exact form with line_badness in Numbers" | Text engine 51, section 4 |
| 3 | The cause is `line_badness`, in Numbers, not revision 1's `line_cost` | The same words | Text engine 52 |
| 7, part | The Exact class edges, drawn on the strain with no rounding | "A" | Text engine 51, section 4a |
| 8, part | The tie order for the Exact scheme: lower total; fewer lines; at the first differing break, the later one; the earlier slot where a slot may be empty; then space, typed hyphen, added hyphen, last resort. Not revision 1's wording | "yes, rule the tie order" | Text engine 29 |
| 11 | The search and the Exact scheme built twice, once by each family, agreeing before rules number 1 is frozen, with a checker that tries every set of breaks on small paragraphs. Tech debt "Two builds of the breaker" | "yes, build it twice with the checker, but mark them as tech debt to revisit and possible consolidate" | Text engine 15 |
| 14, part | Spare room shared among the spaces in proportion to each one's give, replacing the equal shares of 2026-12-10. Numbers gains "share a length by weights" | "A" | Text engine 35 |
| 15 | "Balanced" from rules number 1: a whole-paragraph break with the paragraph's own numbers for unjustified text; headings evened by the Headline preset's charges. Tech debt | "A, but mark as tech debt to try balancing on headlines" | Text engine 31 |
| 17, part | When the room ends: the paragraph is broken as a whole and the lines that fit are placed, so adding a frame never moves lines already there. Tech debt | "A, but mark as tech debt to revisit on headlines" | Text engine 61; distributor 13 |
| 21 | Three kept answers (the measured pieces, a paragraph's breaks, where its lines landed), each reused only when all its inputs are unchanged, the truth for what is saved, printed and proved, equal to a layout with nothing kept; the search resumes from the first break a change can affect; a provisional layout while typing | "yes, rule it with both softenings" | Text engine 27 and 71; distributor 26 |
| 22, part | A set gap that takes effect fixes the lines above it; the rest is broken afresh; an idle gap is kept and flagged, never snapped | "A" | Distributor 30 |
| 23 | Line spacing: a pitch on or above the line before is refused when entered; close lines drawn as set with a quiet mark; an old file's refused value placed and reported; no effect such as a stacked headline lost. Tech debt | "A, but don't allow us to lose any functionality like the stacked headline, write states and keep it as tech debt to revisit later" | Distributor 9 |
| 24, part | Indents taken off inside the chosen band; only the widest band; a strip too narrow passed over; the text goes to the next linked frame; a line that can never fit drawn with its indent cut down, and flagged. Tech debt | "B, but revisit once we get the rest of the program going to test use cases" | Distributor 16 |
| 28 | The window's scale: one window count is one point, 50,800 guide units; everything new works in guide units; counts multiplied going in; answers kept fine and made pixels only when drawn. The window's full move is tech debt | "B now, A as the stated destination." | Text engine section 3; distributor section 2 |
| 49, part | A line more or fewer, in two strengths, "if possible" and "must", saved with the paragraph | "yes, rule both strengths" | Text engine 44 |
| 51, part | A lone line above or below a full-width picture is allowed, never moved, and flagged for the author (distributor 23) | "A but flagged for user confirmation" | Distributor 23 |
| 61 | Three layers: line breaking preset, scheme and search; the search built with all eight scheme questions; Exact is the first scheme and the only one for Milestone 1 | "yes, rule the three layers and work TeX on paper now"; "yes, all eight questions with an exact TeX match" | Text engine 63, section 4a |
| 62 | The TeX scheme built once, after Milestone 1 and before rules number 1 is frozen, proved against real TeX | "yes, build TeX once before sealing, proved against real TeX" | Text engine 69 |
| 63 | One docket can hold several stories, each with its own chain of frames; the word is "story" | "story, keep it as the code has it" | Text engine section 1; distributor 34 |
| 64 | The settling need: a document needs page numbers, footnotes or neither; one whose need is "neither" is laid out once, with no settling check, and is settled by definition. Tech debt | "Fine, but mark as tech debt because we should just be running extra passes for these use cases, I don't want to be doing it every time." | Text engine section 1; distributor 36 |
| 65 | Laps that do not settle hand back the last complete layout, flagged not settled, naming what keeps moving and the pages it moves between | "yes, the last layout marked with what keeps moving" | Text engine 70; distributor 25 |
| 66 | In the Exact scheme, line one follows no line and gets no neighbour charge | "a" | Text engine 57 |
| 67 | A single word alone on a justified line is allowed and is not a fault | "A" | Text engine 58 |
| 68 | A line's reach against a picture is the font's stated rise and fall, never the actual letters; four states beside a picture | "C" | Distributor 27 and 29 |
| 69 | Ink may pass a frame's edge by default; a switch keeps it inside at top and bottom; the author is told when ink crosses a frame with a border or background. Tech debt | "C, but we can also just make rules and error/warning states for this too. ..." | Distributor 28 |
| 70 | A title tied to a frame is its own box, tied to its frame; whether text wraps round it waits. A title tied to a story is part of its text | "B/C, I think this will be easier to play with when the pages are more editable"; "yes, that's right, add it to the briefs" | Distributor 35; text engine section 3 |

**The sixteen once listed as still needed before Milestone 1,** ruled 2026-12-19. The text engine
brief lists them in its section 1; the tech debt headings are those of `docs/TECH_DEBT.md`.

| # | What is ruled | The owner's words | Recorded in | Tech debt |
|---|---|---|---|---|
| 1 | The full check of a landed result in every build and on every path, the path handing back a whole kept answer included. It proves soundness of structure only | "A for now, possible run at snapshots and saves later." | Distributor 10 | "The full check runs on every layout" |
| 5 | Four kinds of piece (box, glue, break point, tab); the breaker sees no letter; a line ends only at a break point the measurer supplied; letter give is carried on the boxes | "A, but we will revisit later, tech debt it" | Text engine 1, 13, 55 | "The pieces of a paragraph are ruled on paper" |
| 6 | The breaker a new part on Numbers alone; the measurer stays in the window for now. Decision 4 (whole steps, exact ratios) goes with it, with the scale ruling | "A, but revisit later, tech debt it" | Text engine 12, 40 | "The measurer is still in the window" |
| 12 | The window may use the breaker directly; the guide's rule and the gate's list change together in one commit, and the answer still goes through the seam's check before anything is landed | "A" | Text engine section 1, item 4; distributor section 1 | None |
| 7, charge | In the Exact scheme a line's cost is the square of the score plus the per-line charge, with the break's charge added once outside the square | "A" | Text engine 42 | None |
| 8, last line | The last line free to be short at no cost; scored as usual if squeezed; scored like any line only where the alignment justifies the last line too; the last line that fits of a partly placed paragraph gets no free treatment | "A" | Text engine 28 | None |
| 9 | First fit and whole paragraph for Milestone 1, chosen by the author; best fit waits; true balancing waits for the headline trial. Ragged text's own numbers (text engine 43) are not in this ruling | "first fit and whole paragraph first, User choice." | Text engine 5, 6 | None |
| 13 | The comparison of the old breaker with the new: every difference assigned to one of fourteen causes fixed beforehand (text engine section 10); one that fits none is a fault; dated results kept | "yes, the list fixed beforehand, but tech debt it" | Text engine section 1, item 8 | "The comparison of the old breaker with the new rests on a list made on paper" |
| 8, fallback | When the search runs out of budget or finds no legal answer, the paragraph is set afresh by first fit, with six states: found; found on the second try; out of budget; no legal answer; a word broken by last resort; a single letter past the edge | "yes, first fit with the six states, but tech debt it" | Text engine 9, 30, 58 | "A failed search starts again where it might have kept its work" |
| 7, test | A line is possible on the exact strain, from minus one up to the try's tolerance; one squeezed past its full allowance cannot be set | "yes, rule the search contract, but tech debt it" | Text engine 41 | "The search contract is ruled before the search has run" |
| 71 | Ways of reaching a break kept apart by every difference that can change what follows; line numbers counted as one only when all remaining widths are equal; no early stop in Exact without a proof | "yes, rule the search contract, but tech debt it" | Text engine 53, 54, 56 | "The search contract is ruled before the search has run" |
| 10 | Three limits (pieces in a paragraph, ways kept at once, work done), never time, stopping at a fixed point in a fixed order. Provisional starting numbers: work 2,000,000; pieces 100,000; ways kept 50,000; enough held back for one first-fit pass | "yes, rule the three limits, but tech debt it" | Text engine 36 | "The search's limits are guesses" |
| 72 | Firm limits never crossed (how far spaces and letters may shrink, how far letters stretch, the line's edge); soft limits crossed only in the ruled states (a space's stretch, the loosest line allowed) | "yes, rule both, but tech debt it" | Text engine 59 | "Letters give nothing, and the firm limits are untried" |
| 73 | In the first build letters give nothing; only spaces stretch and shrink | "yes, rule both, but tech debt it" | Text engine 60 | "Letters give nothing, and the firm limits are untried" |
| 74 | The answer carries the method and any fallback reason under names fixed before any code uses them; an overrun is placed and reported, not refused. With it, decision 29 for those names | "yes, rule both, but tech debt it" | Distributor 31; text engine section 6 | "The names an author is told are fixed before any state has been seen" |
| 19 | `line_place` is the ruled name for rounding a position along a line, to the nearest, taken once from the running total, with sharing by weights rounding under it | "yes, rule both, but tech debt it" | Text engine section 6 | "The names an author is told are fixed before any state has been seen" |

**Ruled 2026-12-20.**

| # | What is ruled | The owner's words | Recorded in | Tech debt |
|---|---|---|---|---|
| 86 | The words. "Strip" for the old "band" and "band" for the old "opening"; **line breaking settings** (in code `LineBreaking`) for "breaking style"; a document's **settling need** (page numbers, footnotes or neither) for "the mark", and a **flag** for what is shown to the author; a rules number is **frozen**, not sealed; a **lap** is one whole layout of the project and **observation laps** the extra ones run to see whether anything moved, "up to five laps"; "rules number" always in full | "LineBreaking, round or rounding may want to be Lap or ObservationLap or something. The rest look good."; "yes, rule lap and observation lap" | `docs/briefs/WORDS_FOR_THE_TEXT_ENGINE_AND_DISTRIBUTOR_2026-12-19.md`, section 4; `docs/WORDS.md`; `docs/briefs/GUIDE_AND_ROSTER_AMENDMENTS_DRAFT_2026-12-19.md` | None |
| 87 | Three guide amendments for the first build step: five words in section 2 (shortfall, give, strain, badness, weight); two additions to N3 (`line_badness`, and sharing a length by weights under `line_place`); and, in the build order, Numbers is extended before the breaker is begun | "yes, rule the three, but tech debt it" | `docs/BUILD_GUIDE.md` | "The guide carries three of twenty-five owed amendments" |
| 88 | The eight points of the first build step, as recommended: the names `line::badness` and `line::share_by_weights`, with `strain_range`, `no_weight` and `weight_range`; badness takes the strain as an exact ratio; a strain below nought is scored by its **size**; the true loss handed back at the ceiling; the strain's top and bottom up to 2^37; places handed back, each with its loss; weights that cannot share refused; the running total governs sharing, so ten among three is 3, 4, 3, and the Numbers brief's 4, 3, 3 is withdrawn | "yes, rule the eight, commit and push, but tech debt it" | `docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`, section 4 | "The two line operations in Numbers are ruled before either is built" |
| 89 | A place where a line may stand is a **slot** in the briefs and plans, as the code's `Slot` has it. "Place" keeps two meanings: a decimal's places, and a place along a line. "Size" is a number without its sign, and stays in the meaning of badness. The guide's word list gains share, place along a line, ceiling and size. "Line" and "range" stay ordinary words | "yes, rule slot, size and the four words, but tech debt it" | `docs/BUILD_GUIDE.md` section 2; `docs/WORDS.md` | "Three meanings of "place", and words ruled into the guide in passing" |

The earlier rulings the briefs keep stand as before: the distributor lands the lines; halves round
away from zero (N3); exact values at 30 and 45 degrees (N6); up to five laps and its
order of stops (2026-12-10, ruled as "a round of five passes"; a lap since 2026-12-20);
Record's six-second limit; Typst retired.

**Corrected from revision 1.** Decision 16 was marked "already his word". The distributor brief
records only "the distributor lands the lines" as ruled; Placement as its home is proposed
(distributor 1). Decision 16 is now in 7.3.

### 7.2 Still needed before Milestone 1

**Nothing is still needed before Milestone 1, except what section 9 lists as owed.** The sixteen
rulings revision 2 listed here were all given on 2026-12-19 and are now in 7.1. Two points of the
briefs that Milestone 1 leans on are not ruled, and section 9 lists them as owed: the caps on
charges (decision 75; text engine 62), and ragged text's own numbers (text engine 43, which the
ruling on decision 9 does not cover). The three limits' starting numbers are ruled as
provisional (decision 10).

### 7.3 Later, in the order of the steps that need them

| # | What must be ruled | Before | Where |
|---|---|---|---|
| 16 | The distributor lives in Placement (proposed, not ruled) | C2-1 | Distributor 1 |
| 77 | The move by working interfaces; the lock in the kept-answer code goes. Replaces revision 1's 57, which touches the door's public names and so is not the lead's alone | C2-1 | Distributor 33 |
| 17, rest | The paragraph question and what its answer carries | C3 | Distributor 3 |
| 18 | A paragraph may be planned across a frame break | C3 | Distributor 14 |
| 20 | The keep rules are the distributor's; retries inside one lap, capped. Their count toward five is set aside until page references or footnotes are built | C3 (as proposed); ST | Distributor 15 |
| 30 | Keep the stand-in, on the breaker; its parts change with the guide and gate | J3 | Text engine 14 |
| 29, rest | Fixed refusal names beyond those of 74 | C4b | Seam sheet decision 6 |
| 24, rest | The wrapping rule: the widest band, a tie to the line's start; the least width one leading; a blocked line moves one leading, the search bounded; how an obstacle is grown | C5 | Distributor 4, 5, 17, 18, 19 |
| 82 | The rise and fall: whose count on a line with more than one size; whether an author may set them; whether the fall covers an underline; the reach starting no lower than the strip's top; the reading of "the next band" | C5, H0 | Distributor section 15, points 2, 3, 7; text engine section 17, point 21 |
| 22, rest | Lines stand by the leading alone; the height in percent scales the letters | C6 | Distributor 2 |
| 25 | Grade frames ahead | C7 | Distributor 6 |
| 26 | Nothing derived is saved | C7, S0 | Distributor 12; text engine 16, 22 |
| 27 | A picture becomes an obstacle to the frames it overlaps | H1 | Merged 27 |
| 78 | How the window hands a picture over: through the door as a rectangle, an angle and a clearance, or shape work added to the window's list; the saved wrap setting; the unit of the angle; who owns the list | H1, H2 | Distributor 32 |
| 81 | Save and reopen designed afresh: whether a proof is saved, what it promises, where each form keeps it, how an old proof is removed, how older builds refuse cleanly, what the fingerprint of the authored state covers, which part builds it, whether settled is judged per story, docket or project. Replaces revision 1's answers to 38 and 39, which are withdrawn | S0 | Text engine 19, 33, 34, 37, section 8.4 |
| 83 | The resume detail; the pause before a provisional layout settles; keep rules and a frame's title in the provisional layout | K2, K3 | Text engine section 17, points 19, 20; distributor section 15, point 4 |
| 31 | A presets page that saves nothing | P1 | Text engine 46, 47 |
| 32 | The distributor's choices as preset fields | P1 | Text engine 50 |
| 76 | A scheme's consequences: a field naming it; presets tied to one scheme; a document naming its scheme; a new rules number for each scheme; one set of cases every scheme passes. Those cases are used from B1b on, as the lead's design of cases (60) | P1 (65), S0 (64, 66, 67) | Text engine 64 to 68 |
| 80 | Which TeX is the target; whether TeX may be installed, which is a download and is not ruled; how the exact TeX match holds when a step is a guide unit, not a scaled point | BT | Text engine section 17, points 17, 18, 22 |
| 33 | The letters' own give, and how letters join the sharing | L1 | Text engine 7, 35 |
| 34 | Hanging, in three settings | L2 | Text engine 26 |
| 35 | The estimate, shown "about" on hold only | E1 | Distributor 7 |
| 44 | The answer carries the glyphs, and each line's ink (the ink is needed at H0) | H0, G1 | Text engine 11 |
| 79 | One run of laps for the project, in Studio; the window's loop brought to five laps | ST | Distributor 25 |
| 84 | The settling need: set by the author or worked out; whether it is stored; what happens when a document whose need is "neither" gains a page number or a footnote | ST | Distributor 36 |
| 36 | The starting tables, set by the owner by eye, before rules 1 is written | S1 | Text engine plan, question 13 |
| 37 | One rules number, the author's, covering the distributor's rules | S0, S1 | Text engine 18, 32 |
| 38 | Compatibility, now with explicit version handling, since Record can open an earlier state | S0 | Text engine 37, 39 |
| 39 | The proof: its earlier answer is withdrawn; it is part of 81 | S0 | Text engine 19, 33, 34 |
| 40 | Old rules kept as a versioned description; missing fonts told page by page | S1 | Text engine 20, 21 |
| 41 | Record's change for S1 built twice under W1 | S1 | Merged 41 |
| 42 | Presets saved | S2 | Text engine 48, 49 |
| 43 | A clearance stored on the object | S3 or H2 | Distributor 19 |
| 45 | Hyphenation by patterns, on a second try | S4 | Text engine 45 |
| 46 | Sealed copies of old rules, when the second rules number is proposed | S4 | Text engine plan 6.6 |
| 85 | The forcing limit's fields for a "must" request; a preset field for how a lone word is set | When a line more or fewer is built | Text engine section 17, points 3, 4 |

**Can wait,** as revision 1 had them: 47 (layers beyond two), 48 (spill), 49's rest (a size that
fits, a column filled, an order of give), 50 (a slot left empty), 51's rest (odd-shaped frames,
tall things, a big mark), 52 (Latin only), 53 (the seam built twice), 54 (the measurer in the
core), 55 (presets as files), 56 (working pieces).

**The lead's:** 59 (internal names, which crate a module goes to), 60 (the design of cases).
**Overtaken:** 57, by 77; 58, since the tie order is ruled. 14's letters part, by 73. 4, by 6.

**The count.** Eighty-nine numbers. Forty-five entries in 7.1 are ruled, some in part: the
twenty-five first listed, the sixteen moved from 7.2, and four of 2026-12-20. None is listed as
needed before Milestone 1; two unruled points are owed (section 9).

## 8. What is deferred, and why

| Deferred | Why |
|---|---|
| The distributor plan's step 7 | Replaced by J1 and J2. The old planner is deleted, never taught lists |
| `measure()` | Not needed for Milestone 1; built in E1 with its whole question |
| The window's loop brought to five laps | Tech debt (ST); the milestones rely on no settled answer |
| The window's full move to guide units | Tech debt, "The window has no stated scale"; before the save is promised outside |
| Spill | A fourth stored word; pulls against the leading alone |
| Filling a column to its bottom | Takes the text off its steps |
| Presets in layers beyond two | Needs named styles, which Document refuses today |
| Presets shared as files | A published format |
| Hold and grow in the preset | They are published words on the docket today |
| A slot left empty | No precedent; soundness unchecked |
| Tall things, big marks | Each moves lines; wait to see text round a picture first |
| Odd-shaped frames beyond tests | Nothing in Document can store one |
| The order of give beyond named kinds; a size that fits | Not needed by any milestone |
| Best fit | The brief defers it |
| The measurer's move into the core | Needs a ruling on outside code (H14) |
| Working pieces | Nothing needs them yet |
| Frozen copies of old rules | Needed only when a second rules number exists |
| Ties between objects | Studio's, not the distributor's |
| Wrapping round a frame's title | Waits for pages that can be edited (decision 70) |
| Profiles for other programs | An aim, not a design (tech debt) |

## 9. What is owed before the first build step

In order. Each says how far it has got.

1. **The remaining rulings.** The sixteen once listed in 7.2 are ruled, and so are the words,
   the three guide amendments and the eight points of the first build step (7.1). Still owed,
   neither needed by B1a: the caps on a break's own charge and on the last-resort charge
   (decision 75; text engine 62), before B1b; and ragged text's own numbers (text engine 43),
   before B2.
2. **The word keeper's list** (roster section 4). The words ruled on 2026-12-20 (decision 86) are
   in `docs/WORDS.md`; the guide's section 2 is still owed them. The list to keep current, words
   new or leaned on: strip, band, slot, position, survey, stretch, grade, reach, rise, fall, ink,
   landing, finding, story, chain, candidate, resolved paragraph question, hard and soft limit,
   unverified, stage, last-resort break, fallback, overrun, scheme, preset, breaker, measurer,
   piece, glue, break point, shortfall, give, strain, badness, line breaking settings, rules number,
   proof of the result, provisional layout, settling need, lap, observation lap, working piece.
   Clashes to settle: **box**,
   **measure** (a ratio in the guide; `measure()`; the measurer), **placer**, **stretch** (glue's
   give and a run of slots), **piece** (one of four kinds, and a working piece), **slot** (once
   "place"; ruled 2026-12-20) and **position**, **run** and **band**, **mark**, **step**,
   **note**, **style**, **settled**, **direction**, **placement**, the seam's `Ink` type, and whether "synthetic docket" still
   names the right thing. **Story** is ruled and goes in the list.
3. **The guide and roster amendments.** Three are ruled and in the guide (decision 87); the rest
   are owed, as `docs/briefs/GUIDE_AND_ROSTER_AMENDMENTS_DRAFT_2026-12-19.md` lists, each before
   the step that first leans on it. Among them: the words "of its size" for badness in section 2
   and N3 (decision 88). The roster's W1 names only Numbers, Record and the seam;
   the ruled two builds of the search and the Exact scheme go beyond it. The guide: the parts
   table (the breaker on Numbers alone, in whole numbers; the measurer; the stand-in's row at
   J3), the window's ruled host list with the breaker (decision 12), the text engine's
   definition, S1 to S3, S7, S10, F3, section 10's step 11, open rulings 6 and 8, and P3 squared
   with the ruled provisional layout. The record keeper checks each against the code.
4. **The planner's task lists (W2),** one for each part, each with the agreement check. The
   layering of the breaker is `docs/plans/BREAKER_LAYERING_2026-12-20.md`. The first, for Numbers
   (B1a), is written: `docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`, twenty-six tasks,
   its eight questions ruled. Still owed: the breaker (BK, B1b, B2, B2w, BT, K2); the seam (C1,
   C3, C4a, J5); Placement (C2-1 to C2-5, C4b, C5, C6, C7, K1); the stand-in (J3); the window
   (J1, J2, J4, H0, H1, K3, P1);
   Studio and the round (ST); Document and Record (H2, S1 to S4) once S0 is ruled. The planner
   sizes each task inside the code standard's limit.
5. **The first build step: B1a,** the two Numbers operations, `line::badness` and
   `line::share_by_weights`, built twice, once by each model family (W1), with a case writer apart
   from both, by that task list: the amendment to the Numbers brief (its T2) comes first. C1 may
   start beside it; decision 1 is ruled.

Also still owed, as the briefs say: a blind read of each brief, which neither has had; case
writers apart from builders for every step, and every worked example checked by a person (X7);
timings before trust (P5); and the save safety and end-to-end watches on every saved-file step.

## 10. The edits made to the two briefs

**Revision 1** edited the text engine brief from draft 5 to draft 6 and the distributor brief
from draft 3 to draft 4; their own change lists say what. **Revision 2 edits no brief.** Both
were redrafted before it, to draft 7 and draft 5.

## 11. Claims about the code

**Revision 1's two reviews** checked forty-one claims against commit 08a517c; their qualifiers
stand as recorded there. **The review** read the code at commit d646124 and corrected these
revision 1 points:

- `desktop/src/book/native/linked.rs` is test-only (`book/native.rs` 66-67). The live frame
  builders are `paper::text_frame`, `native/gestures.rs::frame_plan`,
  `editor/publication.rs::restore_plan` and `editor/resize.rs::make`.
- The window's tests may add the stand-in only (`xtask/src/parts.rs` 236-250); the door may use
  neither engine (103-106).
- The move cannot be three renames (section 4, C2-1 to C2-5).
- The one-line answer has no field for the method or a fallback, and Placement refuses every
  overrun (C4a).
- There is a credible route to linked frames of different widths (Milestone 2).

Nothing here was checked again for revision 2. This writer read no code.

## 12. What this plan does not know

- **Nothing is built, run or timed.** No step has a measured size or speed.
- **Provisional numbers.** The work limit: two million is only a number to try. The caps on a
  break's own charge and on the last-resort charge. The starting values of every preset, to be
  set by eye. The letters' limit of two in a hundred, a starting value only. The pause before a
  provisional layout settles. The cap on keep-rule retries in one pass. The checkers' figure of
  about 357,630 lines judged in a hard shaped case is reasoning, not a timing.
- **The search's real cost.** The ceilings are known (45,150 to 4,500,250 lines judged for 300
  break points); what ordinary text does is not.
- **Speed while typing** with the full check, the kept answers and the provisional layout.
- **Font figures.** No real font's rise and fall have been looked at.
- **Pictures.** Whether moving or rotating one refreshes the text today.
- **Saved counts.** Whether saved documents hold window counts where the guide means guide units.
- **The save design.** It does not exist yet; S0 makes it.
- **Record's second build.** Whether the two Record branches are complete, current builds.
- **TeX.** Whether it may be installed, and so whether BT can be proved as ruled.
- **The sources** are on the owner's desktop, not in the repository.
- **How much better the breaks will look.** Nobody has measured it; the owner's eye is the test.
- **How many ordinary paragraphs reach today's limit of 300.** Never measured.
