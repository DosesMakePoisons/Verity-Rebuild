# Hand-off: second opinion on the distributor and the text engine

**For a ChatGPT model, the strongest available, at high effort. Written 2026-12-19 by the lead,
on the owner's word ("write the Codex hand-off for the second opinion").**

## Who is asking, and why

The owner is rebuilding Verity, his desktop publishing program, part by part in a repository
called `verity-rebuild`. On 2026-12-19 he and the lead worked out how text is put into frames
and how a paragraph is broken into lines. Three documents came out of that day:

- a brief for **the distributor**, the part that sends a docket's text into frames;
- a brief for **the text engine**, Verity's own line breaker, now that the outside typesetter
  is retired;
- **one plan** for building both.

Claude models wrote all three, and Claude models reviewed them. The roster's rule W4 says a
model from the other family gives a second opinion on every brief before the owner rules. You
are that second opinion, and the first reader from outside the family that wrote them. Nothing
is built from these documents yet. A fault found now costs a sentence.

Do not use a conversation that is building any part of Verity.

## What you may read, and what you may change

Read these, in the repository at commit `d646124` or later:

- `docs/BUILD_GUIDE.md`: the rules. Labels say what is ruled and what is only proposed.
  Section 2 defines the words. Section 9 says which part may use which.
- `docs/CODE_STANDARD.md` and `docs/AGENT_ROSTER.md`.
- `docs/briefs/DISTRIBUTOR_BRIEF.md` (draft 4, 24 decisions, one struck).
- `docs/briefs/TEXT_ENGINE_BRIEF.md` (draft 6, about 49 decisions; they are numbered out of
  order, and there is no decision 38).
- `docs/plans/CONSOLIDATED_PLAN_2026-12-19.md`: the one plan, with sixty merged decisions.
- `docs/plans/DISTRIBUTOR_PLAN_2026-12-19.md` and `docs/plans/TEXT_ENGINE_PLAN_2026-12-19.md`:
  the two earlier plans. Their step lists are superseded. Their worked examples and their
  readings of the code are what the briefs cite.
- `docs/briefs/TEXT_SEAM_RULING_SHEET.md`, `PLACEMENT_WORK_RULING_SHEET.md` and
  `SHAPE_WORK_RULING_SHEET.md`: what the code does today, with file and line.
- The code, to check a claim: `crates/text-seam`, `crates/placement`, `crates/shapes`,
  `crates/stand-in`, `crates/studio/src/pagination`, `crates/door/src/story.rs`,
  `crates/document`, `crates/record`, `crates/numbers`, `xtask/src/parts.rs`, and the Windows
  host's `desktop/src/font`.

Change nothing. Do not read `docs/reviews/`, so that your opinion is your own. Do not read the
old Verity repositories or look for them: the owner has said the earlier builds are not a good
record. Build and run nothing unless the owner asks; if you cannot check something without
running it, say so and stop there.

## What the owner has already ruled

These are fixed ground. Do not argue them; do say if a document breaks one.

- **Typst is retired.** Verity's own code replaces it.
- **The distributor lands the lines.** The engine is asked for one paragraph against a list of
  line widths.
- **Halves round away from zero** (guide N3), and every rounding is named.
- **A round of layout passes** ends when settled, else before a repeated question, else after
  five passes, and hands back the last pass marked not settled.
- **Exact values at 30 and 45 degrees** (guide N6, 2026-12-19).
- **A Record test is ended after six seconds**, and the cost of a save is recorded as debt.

Everything else in the three documents is proposed.

## What to look for

Say what the documents leave out or get wrong. In order of how much it would cost if built as
written:

1. **The search with lines of different widths.** The text engine brief says a candidate break
   must be kept for each line number it could fall on, and that all line numbers count as one
   once the list of widths repeats. Is that stated tightly enough for two builders to write the
   same search? What bounds the work in a frame where every line has its own width? The plans
   give no sum for it.
2. **Two things that are not in the paper the method came from.** Setting part of a paragraph
   and stopping when the room ends, and leaving a place empty at a cost. The briefs say plainly
   that neither has a precedent. Does either break the search's guarantee of finding the best
   set of breaks? Give a small case if so.
3. **The formula for judging a line.** The plan asks the owner to choose between the exact cube
   of the strain and TeX's whole-number steps with their constants. Work both through by hand
   on the plan's own examples. Does the exact form stay inside the limits of Numbers
   (`crates/numbers`) for the largest values the briefs allow? Is the running total guarded?
   Which would you choose, and what does each cost?
4. **Lines stand by the leading alone** (distributor decision 2) and the grade built on it.
   Every later step leans on this. Find the case where it gives an author a page he would
   call wrong, and say whether decisions 22 to 24 (tall things take whole lines; no line left
   alone; a mark too big for the gap) cover it.
5. **The wrapping rule** (distributor brief, section 5). Take each of the eight steps and each
   worked example in the distributor plan's section 1.4, and work it again. Is "free at every
   height of the band" right for a line whose letters hang below the baseline? Is "the widest
   opening" stated so that a tie can only go one way?
6. **Kept lines.** The plan's own biggest risk: once the engine sees a list of widths, today's
   rules for reusing old lines can hand back stale ones. Read `crates/text-seam/src/cursor/` and
   say whether the proposed rule, a kept answer found by its pieces, widths, breaking style and
   rules number, is enough. Name anything else that can change an answer.
7. **Saving and opening** (text engine brief, section 8; text engine plan, section 6). There
   are three saved forms. Check the account of what an older build does on meeting each new
   saved thing against `crates/record` and `crates/door/src/extensions.rs`. Is the proof of a
   result, a fingerprint for each page made from where each line stands and how its spaces
   gave, enough to show nothing moved? What could move that it would miss? Is keeping every
   released set of Verity's own rules, with a lesser promise for outside shaping code,
   workable over twenty rules numbers?
8. **The parts table.** The plan says the Windows host may not use the new breaker today,
   because the gate holds a closed list (`xtask/src/parts.rs`). Check it. Check too that every
   use between parts in the plan's steps is allowed by guide section 9, or is named as a
   decision.
9. **The order of the steps and the three milestones.** Can each step be one safe change that
   leaves the gate passing? Is anything in the shortest path to Milestone 1 not really needed
   for it? Is any proof one that would pass while the step was wrong?
10. **The sixty merged decisions.** For each of the fifteen needed before Milestone 1: is the
    recommended answer sound, what does it cost later, and is a better choice missing? Then
    name any two decisions that cannot be answered apart, and any that is asked twice.
11. **Presets** (text engine brief, section 5a). Is "every rule is a field, and the document
    holds a copy of the numbers" enough for a house style to be added without a programmer?
    Name a rule a newspaper or a magazine would want that no field in the table can express.
12. **Against the guide.** Any statement that contradicts a ruled rule. Any word the documents
    use that section 2 does not define, or use in a second sense. The lead knows of three
    clashes: "box", "measure" and "run".
13. **What they got wrong about the sources.** The text engine brief's section 16 lists eleven
    sources and says each was read in the original. If you know any of them, say where the
    brief misstates it.

## What the lead already knows is weak

So that you need not spend time finding these, and can say whether they matter more or less
than the lead thinks:

- The Windows host hands sizes in as small raw numbers, not the guide's units. The breaker
  avoids the question by counting steps; the distributor cannot rule a least width or a
  clearance as a number until it is settled.
- No frame in the window can hold an obstacle today, so text round a picture is proved only in
  tests until Milestone 3.
- Nothing was built, run or timed for any of the three documents. Every cost is reasoning.
- Layered presets need named styles, which Document refuses today.
- The starting numbers of the six presets have not been seen on a page.
- Two rows of the text engine brief's decision table are out of line.

## What to give back

A written reply the owner will paste to the lead. For each point:

- the document and the section or decision it concerns (such as "distributor 14" or "plan,
  step C3");
- what is wrong or missing, in one or two sentences;
- the numbers, the code (file and line) or the guide rule that show it;
- what you would write instead, marked as your recommendation.

Order the points by how much harm each would do if built as written. Then list, in one line
each, the decisions you agree with as they stand. If you worked the arithmetic and found
nothing, say which cases you worked. If you could not check something, say what stopped you.

Write in plain words. The owner is not a programmer by trade and reads every reply himself.

Your reply is advice. The owner rules; nothing you recommend is ruled until he says so.
