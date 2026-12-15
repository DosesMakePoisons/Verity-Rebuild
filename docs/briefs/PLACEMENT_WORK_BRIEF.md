# Placement work: the brief for step 9

**Draft 2, 2026-12-10. Proposed; not ruled, except the cross-brief rulings it cites.** Step 9 is
placement work and nesting, built against the stand-in engine: the distributor, frames, child pages,
and the places of things through nested levels. Its row in section 9 also names synthetic dockets
and the scheduling of background work, built at step 16. Draft 1 was read beside its seven
neighbours (`docs/reviews/BRIEFS_CROSS_READ.md`: its C, T, N and S numbers), and the owner then
ruled twelve questions between them (`docs/briefs/BRIEFS_RULING_SHEET.md`: "question 4" and the
like). Each is marked **ruled 2026-12-10** where it lands; whatever neither he nor the guide has
ruled is **proposed**. It has had no second opinion (W4) and no blind read, and nothing is built
before he rules.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`. L151 to L175 are the
look-backs in `PLACEMENT_WORK_LOOKBACKS.md`, answered by placement cards 1 to 7 in `docs/lessons/`;
cards B and B2 are the nesting prototype's. "Gap 1" to "gap 3" are items of
`BLIND_PROPOSAL_GUIDE_GAPS.md`; "blind read 8.1" is a finding of `docs/reviews/GUIDE_BLIND_READ.md`.
The Numbers brief is **ruled**. The briefs of Document (draft 4), Record, the door and shape work
(draft 3) and the seam (draft 2) are not. A statement of another brief always carries its brief's
name, as Numbers Chi 12 or seam Qst 4; a bare label is this brief's own (C31). "The old engine" is
the newer of the two old systems, "the older system" the other, and "the prototype" the nesting
prototype.

**Words.** These are not in guide section 2 and would go there first (H10; decision 18).

- **Placing:** placement work's answer for one text or one table: its lines or rows, each with its
  frame and its place in that frame's own space, the place where the landed text ends, and its
  findings. A line or a row **lands** in a frame when a placing puts it there. **Overflow** is the
  text or the rows that land in no frame.
- **Finding:** a fact about a placing that the author should be told and that is not a refusal, with
  a short fixed name. Record and Document have their own, so outside this brief it is a "placement
  finding" (C40).
- **Shown words:** the characters a text pointer shows at one moment. **Round:** the repeated
  placing that brings shown words to rest. **Pass:** one turn of the round. **Asking:** all the
  questions of one pass, one for each text.
- **Repeated frame:** a frame held, at any depth, by a parent page. A page **shows** it when the
  page reaches that parent page and does not hide the frame.
- **Chain:** the list of levels a point crosses, deepest first: the shape work brief's word, not yet
  ruled, as is its wider sense of "level", any object set in its holder.
- **Kept placing:** a placing held, beside the question it answered, to save asking again.
  **Scripted engine:** an answerer of the seam's question made inside a test, which answers from a
  table the case fixes. **Room, kept-clear box, glyph, left over** and **warning** are the seam
  brief's words, and **pointer's point** is Document's and the seam's: where an inline object's
  pointer falls, on its line's baseline.

## 1. Decisions for the owner

Every item is **proposed** unless it says **ruled**, with the recommended answer, the reason, the
cost and the other choice. Lettered parts may be ruled apart. Two touch something he has ruled, and
say so: 9c and 17b. Open 6 and open 12 bear on step 9 (decisions 1 and 14).

1. **What placement work stores, and what a kept answer depends on (A6).** Four parts.
   - (a) It stores nothing and writes no record. Document stores every object and its parameters;
     placement work works out where things go (the Document brief's decision 10).
   - (b) It holds no state of its own between calls. What it keeps to save work is one value that
     its caller, the door, holds for a session, hands in and gets back (Dor 3). With none it gives
     the same answer.
   - (c) The one thing kept at step 9 is a placing, beside the question it answered. It is used
     again only when the question built afresh equals that question, item for item. No fingerprint
     stands in for the comparison, and no change states what it made out of date.
   - (d) Nothing else is kept. A chain, a place on a page, an outer box, a page's number and the
     list of what a page shows are worked afresh when asked (T2).

   Reason: the engine is a pure function of the question (S4), so an answer filed under it cannot
   lack an input. The older system's hand-built keys lacked one four times over in one function
   (L158; P8-343). Cost: every question is built again after every change (P5). Other choice: keys
   written by hand, or a statement from each change. Cost: those faults. This leans on open 6 being
   ruled as the Record brief (16) and the seam brief (17) recommend: lines are never saved. If he
   rules otherwise, (a) and (c) are redrafted, and nothing of the seam changes.
2. **What the distributor decides, against what the seam's answer already says (blind read 8.1; S1,
   S2).** Recommended: S2 stands as written: the seam's answer says which frame each line is in. The
   engine chooses it by one rule for "fits", and nothing judges a line a second time. The
   distributor is the piece of placement work that builds each question from the document (which
   texts, the rooms their frames give in stored order, each room's kept-clear boxes, each inline
   object's width, the shown words, the faces); sets the answer on the pages; places what no engine
   places (a table's rows, footnotes' rooms, repeated frames, facing pages); runs the round; and
   reports what did not land. Section 2 would read: "Distributor: the piece of placement work that
   puts each text to the seam and sets the answer on the pages." Reason: the old systems chose the
   frame in their own code only because Typst could not (L151; text card 3, L134), and where two
   pieces judged "fits" there were two rules (EX-26). Cost: the stand-in must land lines in frames
   of unlike widths, and so must the real engine's placer (step 11). Other choice: the engine breaks
   one paragraph at one width and the distributor lands the lines. Cost: S1 and S2 are reworded,
   line height and the rule for fits move into placement work, and one text is asked for many times.
3. **Text that does not fit (D1, D2, R2; L153).** Recommended: it is held. The overflow stays in the
   document and is not shown. Placement work never makes a page or a frame, never takes one away,
   and sets no line past a frame's foot; it reports the overflow (decision 4). Reason: a page made
   by placing would need a record, and placement work writes none. Cost: text typed past a frame's
   foot is not seen until the author links another frame. Other choices, which only he can weigh (an
   old note of 2026-11-12 records his own answer, three outcomes with the third a setting): *Grow:*
   pages are added for the rest, and removed when no longer needed. Cost: records made by Verity
   itself, and a rule for when a made page may go. *Spill:* the lines run on below the last frame.
   Cost: a setting stored on the frame, and lines outside every box.
4. **What the author is told (R10; L153, L154).** Recommended: (a) by findings, never by refusals;
   each has a fixed name (3.4). (b) A finding and every number in it come from one placing, and none
   is an estimate. (c) The states that get one are those of 3.4; a frame that shows nothing gets
   none. (d) No finding stops a change. How each is shown and worded is the window's (step 10);
   whether an export goes on past one is the exporters' (step 13). Reason: in the old systems the
   fact and its count came from two answers, so a line read "0 pages past the chain" in red (P8-90),
   and one frame's overflow was exported with no word (P8-575). Cost: 14 published names. Other
   choice: refuse the change that makes text overflow. Cost: typing refused at a frame's foot (S5).
5. **The round of shown words, and its bound (gap 2; S1, S4, D11).** Recommended, in six parts.
   - (a) *Which words.* The words each pointer shows go into the question (S1). At step 9 two kinds
     depend on a placing: "this page's number", and a reference that shows the page of what it cites
     (part f). A footnote's number and a value's answer are Document's (the first **ruled
     2026-12-10**, question 10) and start no round.
   - (b) *One answer for one document.* Every round starts from the same words: in pass 1 each such
     pointer shows nothing. A number that fits at the foot of page 9 as "9", and is pushed to page
     10 as "10", is at rest both ways, so the last answer must not be the start.
   - (c) *A pass.* Every text whose question changed is asked; then the words are worked out again
     from all the placings. One round covers the project, since a reference may cite another docket.
     A pass's questions, one for each text and whether asked again or kept, are its asking.
   - (d) *How a round ends.* **Ruled 2026-12-10** (question 4; C33), in this order: a settled answer
     wins, on the fifth pass too; if another pass is needed, the round stops before it asks a
     question already asked in it; otherwise it stops after five passes. **For his eye:** a pass may
     ask several texts, and this brief takes "a question already asked" to mean a whole asking. One
     text's question can come back while another's is new, and such a round can still settle (Shn 7,
     the last case). Other choice: any one text's question. Cost: that round is stopped.
   - (e) *What the caller is handed at each stop.* Settled: that pass's placings, marked settled,
     and no finding. Stopped at a repeat or after the fifth pass: the placings of the last pass
     worked, all of that one pass, marked not settled, with one finding that says which stop it was
     and names every pointer and footnote that still differed.
   - (f) *A reference's page.* Step 9 gives a reference one way to show: the number of the page
     where what it cites lands. Document adds the field that says so at this step (its decision 45).

   Reason: Typst's own round failed once in an audit, and the old code told nobody (L163; P8-310).
   The older system's count was five too, and its fifth pass was never checked (L161). Cost: a
   document with such pointers is asked at least twice. Other choices: gap 2's (b), a fixed width
   for every shown number, with no round and badly spaced text; for (f), wait.
6. **Repeated frames, and what a page shows of its parent pages (D5; gap 3; L160).** Recommended:
   (a) Placement work works out, when asked, the objects a page shows: those of every parent page it
   reaches, the farthest first, less the hidden ones, then its own. None of this is kept. (b) A text
   all of whose frames are repeated is placed once. If it holds a "this page's number" pointer, it
   is placed once for each page that shows it; so a change of numbering asks the running heads again
   and no body text. (c) A text with repeated frames and other frames is placed once; such a pointer
   landing in a repeated frame shows nothing, and the text gets a finding. Cost of (b): a changed
   running head asks one short question for each page that shows it. Other choice: text on a parent
   page does not repeat. Cost: no running head.
7. **The walk through nested levels (N7; Numbers decisions 9, 11, 18, 19).** In three parts.
   - (a) **Who builds it. Ruled 2026-12-10** (question 1; C1, T14; N7 and Numbers decision 11 are
     reworded). Shape work builds the exact walk and first proves it at step 7; placement work calls
     that same walk and builds none of its own. What is left for step 9 to prove is placement work's
     own: the right chain from a real document, at depth, with every loss handed on. One case
     follows one point through both callers and gets the same place and the same losses (Nst 9).
   - (b) *Directions.* A place is asked for nearest. A box is asked for outward, down on low edges
     and up on high ones; after a fallback it is a bound on the asked side (N7).
   - (c) *A fallback.* Every loss of a walk is handed on, in order, each with its level and its
     grid (Numbers Chi 12), and an object with a point that took a `working_limit` rounding gets a
     finding naming the level where it fell back. It is rare: with every level at 1:50 on one grid,
     no point in range falls back through 14 levels; at 1:100, through 12; at 1:2, through 74.
     Other choice: the losses alone.
8. **How deep step 9 proves nesting, and what refuses a child page that holds itself (D3).**
   - (a) *The depths the tests reach,* since "any depth" names none (blind read 2.16): one level;
     the fixed cases of Numbers Chi 13 at two, three and four levels, each built as a real document;
     the Numbers brief's chain of 300 levels; and 100,000 levels of whole moves, the depth the
     Document brief tests, which catches a walk on the machine's own stack (H7). Beyond these, "any
     depth" rests on argument: the walk is a loop with bounded work at each level. Cost: the 100,000
     case has no timing yet; it may have to move to Deep.
   - (b) *What refuses a loop.* Document does, twice: the change is refused (Document Grp 5, Obj 4,
     Txt 9 and Str 4), and its check of a stored state names the loop. Placement work is handed only
     a checked document, so its walks end because holders end at a page. Other choice: a second
     guard. Cost: a check for what the type already rules out.
   - (c) A branch that no checked document can reach, such as a holder that is missing, returns one
     refusal of this part's own, `working_fault`, and never a made-up value. **Ruled 2026-12-10**
     (question 5): the name is the same in every part, told apart by the part the refusal names.
9. **The two grids (N7).** In four parts.
   - (a) *A frame on the child grid.* The seam is asked in units (S1; seam Gen 8). A frame's room is
     its stored size; on the child grid it is brought to units by one named rounding, inward, with
     the new cause `room_size` (17b): 14,400,000,500 child steps is 14,400,000 units, lost -1/2.
     Lines come back in units, and times 1,000 is exact (Numbers Chi 3). Other choice: the seam
     takes either grid. Cost: two types for every length in the question and the answer.
   - (b) *Moving an object between the grids.* The Document brief's decision 36(b) refuses it at
     step 2 and leaves it to this step. Recommended: placement work works out the object's numbers
     on the other grid, and those of all it holds down to the next child page: down, times 1,000,
     exact or refused; up, each rounded once to nearest, with the new cause `grid_move` (17b), each
     loss handed back. The door puts them into the one change Document adds for this at step 9 (its
     decision 45), and the record keeps the earlier values (T6). No level is worked into them, so
     the cause is never `bake`. The door's answer lists the losses, and no record keeps them (the
     Record brief's decision 14c; C19). Other choice: not at step 9. Cost: nothing can be dragged
     into a drawing.
   - (c) **The flagged debt: a unit halves three times. N7, ruled, asks that this be looked at again
     here.** Recommended: nothing changes at step 9, since no placing stores a number. The debt
     bites where a stored number must sit on a half, such as a crop's edge on a pixel of a picture
     halved four times; that is step 12's.
   - (d) *The absent drive.* Card 6 has four gaps that only the full prototype on drive H: could
     fill: its tests of a loop and of depth above one; a picture on a child page; pixels and the
     finer grid; and the zoom its window reached. Only he can attach it. Recommended: one look-back
     before step 12.
10. **A table's rows (the Document brief's decisions 10 and 11).** Recommended: step 9 places a
    table by whole rows, in whole numbers (3.8). Each cell's text is put to the seam at its cell's
    width. A row is as tall as its tallest cell, is never cut, and goes to the first frame, from the
    present one on, where it fits whole; a row that fits none is overflow, with every row after it.
    Column widths are stored, so nothing is measured. Reason: the old faults were of measuring and
    cutting (P8-445, P8-486; L155). Other choice: tables wait for a step of their own. Cost: a table
    cannot be shown at step 10.
11. **Inline objects, text inside a line, and footnotes (D6; S1; blind read 2.2).** (a) An inline
    object is set by the two offsets Document stores; **ruled 2026-12-10** (question 8; C5). The
    seam is told its width alone, which is the width of its outer box, from shape work (T7; Qst 5);
    it gives back the pointer's point; and the walk adds each offset once (Nst 2). The width comes
    from stored numbers alone, so no placing waits on another for a size. (b) A frame in a line may
    show a text (the Document brief's decision 33); it is placed like any other. (c) *Footnotes.* An
    engine has none (seam decision 16): a footnote's text is a question of its own, and its number
    is Document's answer, handed in as shown words (**ruled 2026-12-10**, question 10; Document Val
    15). Placement work makes its room, at the foot of the room where its mark landed and as tall as
    its lines; the room above is shortened by that much and asked again (Fnt 1 to Fnt 3). So it runs
    in the round of decision 5. Reason: in the older system, when the mark moved page the note's
    body stayed (P8-559). Cost: a mark pushed out of its room by its own footnote can swing, and the
    round not settle. Other choice: the engine places them. Cost: both engines must.
12. **What shows before a placing settles (P3; A6).** Recommended: (a) Placement work works no quick
    answer; that is the window's alone, and nothing of one is ever handed in. (b) Every answer names
    the state of the document it was worked from, by a name handed in and handed back unread (Gen
    3), and none mixes two states. (c) At step 9 an answer is worked whole before it is handed back.
    The door hands out no older one in its place until step 16 (door Ltr 5). (d) The one answer
    handed out that is not settled is a round that did not settle, and it says so. Reason: the old
    faults were answers of one state met by another (F-05, P8-434). Other choice: hand out part
    answers as they come. Cost: a caller can hold lines of two states.
13. **How much is placed again after an edit (gap 3; P2, P4).** Recommended: at step 9 placement
    work decides only which questions to ask again. After one typed letter the whole text is asked
    again; the engine may keep what it likes inside, being a pure function (S4). Gap 3's early stop,
    "stop where a page ends as it did before", is not built at step 9. Each call counts its work, so
    that open ruling 12 can be weighed on numbers (P5). Reason: where a text may stop being worked
    is the engine's to know, and the old early stops are the richest source of faults in the cards
    (L156, L166). Cost: with the stand-in every letter costs the whole text. Other choice: build the
    early stop now. Cost: the seam must take a place to start from, and a proof that pieces equal
    the whole.
14. **Synthetic dockets and background work: what step 9 leaves room for (P1, P2, P4; open 12).**
    Recommended: step 9 builds no code for step 16 (standard section 9), and keeps four properties
    that step 16 needs: (a) no state of its own, so the same work can run on any core; (b) every
    answer names its state, so one for an older state can be thrown away; (c) a text's placing
    depends on its question alone, so texts can be placed apart and gathered in order of identity;
    (d) answers are handed out by text and by frame, so a finer split changes no caller. One rule is
    proposed now for section 17, which no P rule says and no X rule tests: "P6. An answer never
    depends on the count of cores or on the order of work. Background work reads one named state of
    the document, and an answer for an older state is never shown as current." Other choice: build
    the scheduling now. Cost: code with no caller until the window exists.
    **Step 16 hardware pass, noted by the owner on 2026-12-11.** Include background figure
    witness capture. A job takes the exact revision and rendering inputs requested by editing,
    Save, or a successful print or export. Keep the last complete witness available while it
    runs. A late result belongs to its original revision. Measure typing latency and time
    for Save to return during capture, alongside time until the complete witness is verified.
    Use the section reflow and whole-document font change to compare against the trial.
15. **Things that lie outside, and frames that are turned (D4; L154, L172).** (a) *What passes a
    child page's edge.* **Ruled 2026-12-10** (question 9; C30): everything a child page holds is
    kept and placed, whatever its size; what lies past the edge is drawn by default; and cutting
    off is a setting the author chooses. That Document stores it follows from the ruling and is not
    itself ruled (its decision 43; Document Grp 6). Placing never reads it. Proposed: it bears on
    one thing here, since text need not keep clear of what is not drawn (Clr 1). (b) *A turned,
    slanted, scaled or mirrored frame* gives an upright room of its own size, and its lines turn
    with it; a room is always an upright rectangle (seam Qst 4). (c) *A frame wholly off its page*
    takes its share of the text like any other (D4), and one finding says so.
16. **Text round an object, columns, and a length shared out (gap 1).** (a) *Text round an object.*
    The seam brief's decisions 5 and 23 give a room kept-clear boxes, each made by placement work
    from an object's outer box (T7), grown by a clearance the object stores. Recommended: if he
    rules them, step 9 makes the boxes (Clr 1 to Clr 3), only for a frame that is itself plainly
    set: not scaled, turned or slanted. A question then depends on those objects too. Other choice:
    wait for a later step. Cost: no text round a figure at step 10. (b) *Columns:* none at step 9.
    No frame stores columns in the Document brief's draft 4; when one does, it gives a room for each
    (seam Qst 4), their widths shared by the operation Numbers gains at step 8 (**ruled**, question
    12).
17. **Limits, causes and names.** (a) The limits that are choices are in the table below; each can
    be widened later. (b) **Two causes join N3's list. Ruled 2026-12-10** (questions 11 and 12):
    `room_size` and `grid_move` are ruled with this brief and built with step 9, and no cause goes
    into Numbers before the part that first uses it. Proposed: what each means, and which wins where
    it meets each of the other ten (Cau 1 to Cau 3). (c) The 14 findings of 3.4, the two names for
    how a round stopped (Shn 6) and the one refusal are published names. (d) A test may hand
    placement work a scripted engine: it lives in the test program and is no part.

    | Thing | Limit | Where the number comes from |
    |---|---|---|
    | The passes of one round | 5 | **Ruled**, question 4 |
    | Depth of nesting; frames in a list; texts in a project | None of its own | D3; Document |
    | Rooms in one question | 65,536 | The seam brief's decision 22; past it, Ans 5 |
    | Kept-clear boxes in one room | 256 | The same; past it, Clr 3 |
    | Kept placings | One for each question the present state builds | Decision 1c |
18. **Words.** Those under "Words" above; "placement" keeps D14's sense, and "distributor" is
    reworded by decision 2. No other choice is offered.

### The ruling table

| # | The ruling | Recommended |
|---|---|---|
| 1a, b | What does it store; where do kept answers live? | Nothing; one value the door holds |
| 1c, d | What is kept, and under what? | A placing, under its whole question; nothing else |
| 2 | Who chooses the frame a line lands in? | The engine; S2 stands |
| 3 | Text that does not fit | Held and reported; no page or frame is made |
| 4 | How is the author told? | By findings with fixed names, never refusals |
| 5a | Which shown words depend on a placing? | This page's number; a reference's page |
| 5b, c | Where a round starts; what a pass is | No words, every time; every changed question |
| 5d | When does a round end? | **Ruled.** For his eye: a repeat is of a whole asking |
| 5e | What is handed out at each stop | The last pass, marked; a finding if it did not settle |
| 5f | Does a reference show a page at step 9? | Yes |
| 6a | What a page shows of its parent pages | Worked out when asked; never kept |
| 6b | A running head with a page number | Placed once for each page that shows it |
| 6c | A text in repeated and other frames | Placed once; the pointer shows nothing there |
| 7a | Who builds the walk? | **Ruled:** shape work; placement work calls it |
| 7b, c | Directions; a fallback on the way up | Nearest, boxes outward; losses and a finding |
| 8a | The depths the tests reach | 1 to 4, 300 and 100,000 |
| 8b | What refuses a loop? | Document alone; no second guard |
| 8c | A branch no document can reach | **Ruled:** `working_fault` |
| 9a | A frame on the child grid | Asked in units, rounded inward |
| 9b | Moving an object between the grids | Worked out here; stored by one change |
| 9c, d | The halving debt; the absent drive | No change at step 9; one look-back before step 12 |
| 10 | A table's rows | Built at step 9; a row is never cut |
| 11a | How an object in a line is set | **Ruled:** by its stored offsets; its width to the seam |
| 11b, c | Text in a frame in a line; footnotes | Like any other; rooms made here, in the round |
| 12 | Before a placing settles | Nothing of its own; every answer names its state |
| 13 | How much is placed again? | The whole text; no early stop at step 9 |
| 14 | Room for step 16 | Four properties, no code, and a new P6 |
| 15a | What passes a child page's edge | **Ruled:** placed; drawn unless set to cut off |
| 15b, c | A turned frame; one wholly off its page | Asked upright; takes its text, one finding |
| 16a, b | Text round an object; columns | Kept-clear boxes, if seam 5 is ruled; none |
| 17a, c | Limits; published names | Decision 17's table; 14 findings, two stops, one refusal |
| 17b | Two causes for N3's list | **Ruled** when; what wins is Cau 3 |
| 17d, 18 | A test's own engine; words | Allowed; as under "Words" |

**Which rulings only he can answer.** Six turn on what he wants Verity to do, or on something he
alone holds: 3 (hold, grow or spill); 5d (what counts as a question already asked); 6b and 6c
(whether text on a parent page repeats); and 9c and 9d (his flagged debt, and his drive). The rest
are ruled, or defaults.

## 2. What the part holds, and what it does not

**Holds** (section 9; S6, T3, T7, D3, D5): the distributor; the placing of texts and of a table's
rows in frames; repeated frames and facing pages; the round of shown words and of footnotes' rooms;
kept-clear boxes; chains, and what comes back for each from shape work's walk; the numbers of an
object moved between the grids; findings; kept placings; one refusal. Named in its row and built at
step 16: synthetic dockets, and the scheduling of background work. **Uses** Numbers, Document, shape
work and the text seam, and no outside code (H8, H14). It never names an engine: one is handed in,
as an answerer of the seam's question. It computes in whole numbers only (F1, H3).

**Not in this part, and why:**

- What is stored, every change, and the refusal of a loop: Document. Records and undo: Record.
- Breaking lines, choosing the room a line lands in, the rule for fits, where lines stand, fonts:
  the engine, behind the seam. Sine, cosine, matrices, outer boxes and the walk through nested
  levels, exact or in doubles: shape work.
- The name of a state, lending the document, reading a font's bytes, and holding the kept placings:
  the door. Exports and findings: the exporters (step 13).
- Drawing, quick answers, the caret, which thing lies at a point, how a finding is worded, and
  carrying a page point down into a child page on release (free doubles, then one named rounding,
  T4): the window (step 10).

**Where this brief meets the seam brief** (draft 2, not ruled). They agree on every point where they
meet, and draft 1's three open ones are settled: the end of a round (Shn 6), the faces' bytes (Dor
2) and the seam's limits (Clr 3, Ans 5). Most of what this brief takes from it is not ruled, above
all: no footnote in an engine (16), and kept-clear boxes (5 and 23).

**What Document must store or answer,** as its decision 45 lists it. At step 2: a footnote's number
(Document Val 15), a child page's edge setting (its decision 43), and a list of every kind of
change (Document Gen 15). At step 8: the four fields of seam decision 23. At step 9, ruled with
this brief: a field on a reference, that it shows the page of what it cites (5f); and a change that
gives an object to a holder on the other grid with every number Grd 1 hands back. At step 9 the
question takes its shown value's characters from Document (decision 47, ruled 2026-12-11).

**What else rests on briefs that are not ruled:** the Document brief's decisions 7, 9 to 11, 13, 21,
33, 36, 43 and 44; shape work Wlk 1 to Wlk 4, Box 1, Box 2 and Box 8; and the door's decisions 32
and 33 and its Ltr 5.

## 3. The behaviour

Statements are numbered so a case can cite them. Names of types and operations are the planner's;
the names of findings and of the refusal are published. A scripted engine fixes lines or words.

### 3.1 Every operation

- **Gen 1.** An answer is worked from four things only: one document, the bytes of its faces, the
  engine, and any kept placings, all handed in. The same document, bytes and engine give the same
  answer, value for value, whatever kept placings are handed in, and with none (decision 1).
- **Gen 2.** Placement work writes no record, changes no document and stores nothing. At step 9 it
  reads no clock, starts no thread and learns nothing of the machine (X5).
- **Gen 3.** Every answer names the state of the document it was worked from. The name is handed in
  with the document and handed back unchanged: placement work may not use the door or Record, and
  never reads, makes or compares one (C38; door Ltr 5). No answer holds a part worked from another
  state (decision 12). Every thing in an answer is named by its identity, not a place in a list.
- **Gen 4.** It holds no double (F1, H3). Every rounding is Numbers' or shape work's, by name, and
  every loss met is handed on with its cause (N3). No tolerance decides that two are equal.
- **Gen 5.** A finding is not a refusal. The part's one refusal of its own is `working_fault`
  (decision 8c), which no case can cause. It carries the four things of every refusal (**ruled
  2026-12-10**, questions 5 and 6): the part, the name, what is in the way (nothing), and one
  sentence made here, proposed until he writes it: "Verity reached a point it should never reach." A
  refusal of the seam is a finding (Ans 5). A refusal of Numbers (`length_range`,
  `child_step_range`) or of shape work (`walk_range`) met while one object is placed is handed on
  whole, under its own part and name, beside that object's identity, and every other is still
  placed.
- **Gen 6.** Nothing wraps round, stops at a limit unsaid or panics. No walk through nesting, parent
  pages or what a thing contains uses the machine's own stack (H7).
- **Gen 7.** *An object with no box* (C32). Shape work has no outer box before step 12 for a curve
  that has an arc or a spline, nor for what holds one, unless that is a child page that cuts off
  (`kind_not_built`; shape work Crv 7, Box 8); and a box may be out of range. Such an object is
  still placed. In a line it goes into the question with a width of 0, so its text is still set, and
  what follows it may lie over it. It keeps no text clear. The refusal is handed on as Gen 5 says.

### 3.2 The question (decision 2)

- **Qst 1.** A linked text with one frame or more is asked. A text with no frame is not asked and
  gets `text_without_frame`. It can still be changed (the Document brief's decision 13).
- **Qst 2.** Each frame of the text's stored list gives one room, in that order, whatever pages the
  frames lie on (Document Txt 7).
- **Qst 3.** A frame's room is left 0, top 0, and the frame's stored size. The frame's six, its
  holder and its place there are not in the question (seam Gen 8). So, with no kept-clear box,
  moving, turning, scaling or mirroring a frame, or giving it to another page, changes no question.
- **Qst 4.** A size on the child grid is brought to units by Numbers, down, cause `room_size`, the
  loss handed on: 14,400,000,500 child steps is 14,400,000 units, lost -1/2. A frame with a side
  that comes to less than one unit gives no room and gets `frame_took_nothing`.
- **Qst 5.** An inline object goes into the question with its width along the line and nothing more
  (seam Qst 1): the high first edge of its outer box less the low one, the box being asked of shape
  work with the object's own level as the whole chain. Its offsets move both edges alike, so the
  width does not depend on them, and changing either offset changes no question.
- **Qst 6.** Each pointer's shown words are in the question, at most 4,000 characters (seam decision
  22). Use Document's visible text for a value (Document 47 and Val 13). A
  footnote's mark shows the number Document answers (Document Val 15), and a page's number is
  Document's too (3.5); each is written in decimal digits with no leading zero. Where Document
  refuses the answer, as for a footnote in no reading order (`no_footnote_number`) or a formula that
  divides by zero, the pointer shows nothing and the refused answer's name is handed on beside the
  pointer; such a footnote is still placed. A tab, a line feed, U+2028 or U+2029 in a shown text
  goes in as one space, since a pointer is one item on one line; the stored value keeps it.
- **Qst 7.** Nothing else is read to build a question: not the camera, the selection, another text's
  lines, a page's size, or the order of work. Every format Document stores for a text reaches the
  question: a case changes each alone and the question differs (X8).
- **Qst 8.** A kept placing is used only when the question built now equals its question, item for
  item. Otherwise the engine is asked (decision 1c).
- **Qst 9.** Each run names the face that Document's font list gives its family, weight and slant,
  or none (seam decision 6). A question lists only the faces its runs name, in order of fingerprint
  and then of number. Their bytes are handed in by the door (Dor 2); the part reads no file. A face
  whose bytes are handed in as missing is named by no run (`no_face`).
- **Clr 1.** A room's kept-clear boxes come from every object that keeps text clear and is held, at
  any depth, by the frame's own holder, the frame and what it holds apart: the object's outer box in
  that holder, from shape work, grown each way by the object's clearance, and moved into the frame's
  own space (decision 16a). An object inside a child page that cuts off counts only as far as it can
  be drawn: before it is grown, its box is cut to that child page's own outer box in the same
  holder, for each such child page above it, and where the two share no point it gives no box
  (question 9).
- **Clr 2.** At step 9 that move is made only for a frame with ratios 1/1 and no turn or skew: its
  offsets are subtracted, exactly. On the child grid each edge is then brought to units outward,
  with the cause `room_size` (Cau 3). Any other frame gets no box and `clear_boxes_left_out`.
- **Clr 3.** Only a box that has a point in common with the room goes in, in order of identity. A
  room takes at most 256 (seam decision 22): where there are more, the first 256 go in and the frame
  gets `clear_boxes_left_out`. So a count of boxes never costs a text its lines.

### 3.3 The answer, set on the pages

- **Ans 1.** A placing holds the answer's lines untouched: each line's room, range, baseline, band
  and how it ended, its glyphs and caret stops, each inline object's pointer's point, and its
  warnings (seam Ans 2). Placement work moves, cuts, joins and drops none.
- **Ans 2.** A warning of the seam (`overrun`, `no_glyph`, `no_face`, `indents_dropped`) stays on
  its line and is handed on with it. That every set item is in exactly one line is the seam's law
  (seam Ans 3), not checked again here.
- **Ans 3.** A line's place on a page is its place in its frame's own space carried through the
  frame's chain (3.7). On the child grid the line's units are first made child steps, exactly. For a
  cell's or a footnote's text, the corner of its room in the frame (Tab 4, Fnt 2) is added first.
- **Ans 4.** Where the answer says text is left over (seam Ans 8), that text is overflow.
  `text_overflows` names the text, the last frame of its list and the place the answer gives, and
  gives two counts: the items from that place to the end of the text, and the paragraphs that start
  at or after it. An empty last paragraph that did not land gives 0 items and 1 paragraph. No line
  of the overflow is in the placing.
- **Ans 5.** When the seam's maker refuses a question, or the engine refuses to answer, the text
  gets `seam_refused` with the seam's own name for the cause, and its placing holds no line: none
  from this asking, and none from any earlier placing. It stops no other text. A text listed in more
  than 65,536 frames is refused so (`limit_passed`).

### 3.4 Findings (decision 4)

Each is said by exactly one placing or one answer, and goes when that answer no longer says it.

| Name | Said when | Names |
|---|---|---|
| `text_overflows` | Landed text ends before the text does (Ans 4) | Text, frame, place, counts |
| `rows_overflow` | A row fits no frame of the list (Tab 6) | Table, first such row, count |
| `text_without_frame` | A text or a table has no frame (Qst 1, Tab 1) | The text or table |
| `frame_took_nothing` | A frame took nothing, and text was still to come | Frame, text |
| `frames_after_end` | Frames of a list lie after the one where the text ended | Text, count |
| `frame_off_page` | A frame that took a line has no point on its page (Fac 2) | Frame, page |
| `seam_refused` | The seam's maker or the engine refuses (Ans 5) | Text, the seam's name for it |
| `clear_boxes_left_out` | Boxes to keep clear of were left out (Clr 2, Clr 3) | Frame |
| `round_not_settled` | The round stopped unsettled (Shn 6) | Which stop; pointers, footnotes |
| `pointer_without_page` | A pointer's page cannot be told (Shn 3) | Pointer |
| `mixed_frame_list` | A list holds repeated frames and others (Rep 4) | Text |
| `rounded_below_top` | A point took a `working_limit` rounding (Nst 4) | Object; the thing the level is |
| `table_wider_than_frame` | A table's columns pass its frame's width (Tab 8) | Table, frame |
| `footnote_apart_from_mark` | A footnote finds no room under its mark's room (Fnt 3) | Footnote |

### 3.5 Shown words, footnotes and the round (decisions 5 and 11c)

- **Shn 1.** A "this page's number" pointer shows the number Document gives (Document Val 9) to the
  page where its line lands: the page that holds, at any depth, the frame the line is in. In a
  placing for one page (Rep 3), it is that page.
- **Shn 2.** A reference set to show a page shows the number of the page where what it cites lands:
  for a paragraph, a place or a text pointer, the page of the line that holds its start; for an
  object on a page of a run, that page.
- **Shn 3.** A pointer whose page cannot be told shows nothing and gets `pointer_without_page`: its
  line, or what it cites, landed in no frame, lies on a parent page, or lands in a repeated frame
  that more than one page shows.
- **Shn 4.** Pass 1 asks every text with every such pointer showing nothing and no room shortened
  for a footnote. After each pass placement work works out what the next asking would hold: the
  shown words, and the footnotes' rooms. The round has settled when every question of it equals, by
  seam Qst 7, that text's question in the pass just worked. If not, and neither stop of Shn 6 holds,
  the next pass asks exactly the questions that changed; one that an earlier pass of this round
  asked takes the answer it had.
- **Shn 5.** No such pointer: settled in pass 1. Words that move no line: settled in pass 2.
- **Shn 6.** *How a round ends* (5d, **ruled 2026-12-10**; 5e). After each pass the first of these
  to hold is taken.
  1. *Settled* (Shn 4), on the fifth pass as on any other. Its placings go out marked settled.
  2. *`asked_before`.* The next asking equals, text for text, that of an earlier pass of this round.
     It is not asked.
  3. *`pass_limit`.* Five passes have been worked.

  At 2 and 3 the placings of the last pass worked are handed out, marked not settled, and
  `round_not_settled` gives the stop's name and every pointer and footnote whose words or room
  differ between that pass and the next asking, in order of identity. Where both hold, it is 2.
- **Shn 7.** Worked, with a scripted engine: the page a pointer lands on when it shows nothing, or a
  number. All but the last case have one pointer, and each starts from nothing.

| Case | Lands on | The passes are asked with | What happens |
|---|---|---|---|
| Two ways to rest | Nothing 9; "9" 9; "10" 10 | nothing, "9" | Settled at pass 2, showing "9" |
| A repeat | Nothing 10; "9" 10; "10" 9 | nothing, "10", "9" | `asked_before`: "10" is pass 2's |
| No repeat | Nothing 10; then each one page on | nothing, "10", "11", "12", "13" | `pass_limit` |
| Success on the fifth | The same, but "13" 13 | The same five | Settled at pass 5, showing "13" |
| A repeat on the fifth | The same, but "13" 10 | The same five | `asked_before`: "10" is pass 2's |

  The second case stops after three passes and hands out "9" shown on page 10; the third hands out
  "13" shown on page 14. *One text's question comes back:* A cites a heading of B, and B one of A.
  A's heading is on page 2 when A shows nothing and on 3 when A shows "4" or "5"; B's is on 4 when B
  shows nothing or "3", and on 5 when B shows "2". A and B are asked with nothing and nothing, "4"
  and "2", "5" and "3", "4" and "3". A's question at pass 4 is pass 2's, but the asking is new:
  settled at 4.
- **Fnt 1.** A footnote whose mark landed in a room is asked as a text of its own, with one room as
  wide as that room and as tall as the largest length. Its height is its last line's baseline, from
  its room's top.
- **Fnt 2.** In the next pass the room where marks landed is shorter by the heights of their
  footnotes, and each footnote's room lies below it in turn, in the order of the marks.
- **Fnt 3.** A footnote whose mark landed in no room is part of the overflow. Where the footnotes of
  one room would leave it less than one unit high, the last of them are left out until one unit is
  left, and each one left out gets `footnote_apart_from_mark`.

### 3.6 Repeated frames and facing pages (decision 6)

- **Rep 1.** What a page shows, back to front: the objects of the farthest parent page it reaches,
  in that page's order; then each nearer parent page's; then its own. An object is left out when the
  hidden list of the page, or of a parent page between, names it or its holder at any depth
  (Document Str 5).
- **Rep 2.** A repeated object's place on a page that shows it is its place on its own parent page:
  the same numbers, measured from the top-left corner of the page that shows it.
- **Rep 3.** A text all of whose frames are repeated has one placing if it holds no "this page's
  number" pointer, and every page that shows its frames shows those lines. If it holds one, it has
  one placing for each page that shows any of its frames, asked with that page's number.
- **Rep 4.** A text with repeated frames and other frames has one placing and gets
  `mixed_frame_list`; such a pointer landing in one of its repeated frames follows Shn 3.
- **Fac 1.** Places in a run are counted from 0. With the first page on the right, each odd place is
  a left-hand page and pairs with the place after it, and place 0 stands alone. With the first page
  on the left, each even place is a left-hand page and pairs with the place after it. A page with no
  partner stands alone. None of this is stored.
- **Fac 2.** The two pages of a pair sit with their tops level and the left page's right edge on the
  right page's left edge. A frame is off its page when its outer box, from shape work, has no point
  in common with the page, nor with the page's partner so set. Edges count as part of both.

### 3.7 Nesting: chains, places and boxes (decisions 7 and 8)

- **Nst 1.** An object's chain is its own level and then the level of each holder above it, deepest
  first, ending with the level that is set on a page. A level has its ratios, turn and skew, its
  origin, which is its two offsets, and the grids inside and outside it (Document Six 5, Six 6).
- **Nst 2.** *An object in a line.* **Ruled 2026-12-10** (question 8; C5): it is set by its two
  stored offsets. They run from its pointer's point, on the baseline, which the answer gives with
  no offset in it (seam Roo 9), to the origin of the object's own space: the first along the line,
  above zero to the right; the second above zero **down**, so one below zero puts that origin above
  the baseline (Document Six 7). Proposed, how they combine: the object's own level has its offsets
  for its origin, as anywhere; above it stands one level more, the line, with ratios 1/1, no turn
  or skew, units inside, the frame's own grid outside, and the pointer's point for its origin; this
  level goes under the identity of the object's text pointer. The frame's chain follows. So the
  walk adds the point once and each offset once, nothing else adds either, and no corner of a box
  is used. Worked, with the numbers of Document Six 7 and seam Sta 9: the point at 5,080,000 and
  15,240,000 and offsets 50,800 and -711,200 put the origin at 5,130,800 and 14,528,800 in the
  frame's own space (times 1,000 on the child grid), and at 8,010,800 and 17,408,800 on a page
  where the frame is at 2,880,000 and 2,880,000. A sign turned round gives 15,951,200; offsets
  added twice, 5,181,600 and 13,817,600.
- **Nst 3.** A point of an object's own space is placed on the page, or in any holder above it that
  the caller names, by shape work's walk, for every chain (shape work Wlk 1 to Wlk 4; **ruled
  2026-12-10**, question 1). Placement work hands over the chain, asks for nearest with the cause
  `parent_grid`, and hands on what comes back. It has no walk of its own and never asks whether a
  chain is upright: shape work does, and walks an upright chain exactly, by the rule of Numbers Chi
  12, and any other in strict doubles. A box is asked of shape work outward (shape work Box 2), and
  through a fallback each edge stays on its asked side (N7).
- **Nst 4.** Every loss of a walk comes back with the place, in order, each with its level and its
  grid. A `working_limit` loss among them gives the object `rounded_below_top`, naming the thing
  that level is: a child page, a group, or for a line the text pointer.
- **Nst 5.** Worked, one level. A child page on the child grid, with ratios 1/50 and 1/50 and
  offsets 2,880,000 and 14,400,000 units, holds a rectangle whose offsets are 144,000,000,000 and
  72,000,000,000 child steps (1,000 mm and 500 mm). Its corner lands at 5,760,000 and 15,840,000
  units (40 mm and 110 mm), nothing lost. With a first offset of 180,000,000,000 it lands at
  6,480,000 (45 mm); with 180,000,000,001, at 6,480,000 again, lost -1/50,000.
- **Nst 6.** Worked, more levels. Each case of Numbers Chi 13 is built as a document and gives that
  case's results, losses and causes, in order. Its "origins" case: a rectangle with first offset 7
  child steps, in a child page with first ratio 1/3 and first offset 5 child steps, in one with 5/4
  and -12 units, both on the child grid, on a page. The corner's first coordinate lands at -12, lost
  -11/1,200, with one rounding.
- **Nst 7.** Where a fallback begins. With every level at ratios 1/50 on one grid, no point with its
  count and origins in a length's range falls back through 14 levels. With 15 one can: the point
  9,007,199,254,740,991, under thirteen origins of that size, a fourteenth of minus that size and a
  fifteenth of 0, takes a `working_limit` rounding at the add of the fourteenth origin and lands at
  -176,467,577,235,742. With the fourteenth above zero as well, the rounded place and that origin
  together are no count, and the walk is refused as `length_range` (Numbers Chi 12, step 3).
- **Nst 8.** Depth. A rectangle at offsets 0 and 0 under 100,000 child pages, each with ratios 1/1
  and first offset 1 on one grid, lands at first coordinate 100,000, nothing lost, with no refusal.
  The Numbers brief's chain of 300 levels (its section 6), built as child pages, gives 7 child steps
  in its outermost holder with one rounding and nothing lost.
- **Nst 9.** One point through both callers (question 1). The two levels and the point (1,997, 7) of
  shape work Wlk 10 are built as a document: an object in a child page, both on the child grid, on a
  page. Asked for here, the place is -12, 42, with three losses in this order: the first coordinate
  at the second level, +3,994/9,223,372,036,854,775,783, `working_limit`; at the top, the first,
  +11/1,200, and the second, +30,000,000,000,003,991/9,999,999,999,999,999,000, both `parent_grid`.
  The test also calls shape work's walk with the levels written out: the place, and every loss with
  its level, grid and cause, must be the same. So must those of shape work Wlk 9's first point
  (1,168, 1,186).
- **Nst 10.** What passes a child page's edge (question 9). The child page of shape work Box 8,
  whose right edge is at 8,640,000 on the page, holds a rectangle whose corners are placed at
  7,200,000 and 15,840,000 and at 10,080,000 and 16,560,000, under either setting. If text keeps
  clear of the rectangle, its kept-clear box on that page, before a clearance, ends at 10,080,000
  when the child page shows past its edge and at 8,640,000 when it cuts off (Clr 1).

### 3.8 Rows, grids and kept placings (decisions 1, 9b, 10 and 13)

- **Tab 1.** A table with one frame or more is placed. With none it gets `text_without_frame`.
- **Tab 2.** Each cell that is not covered has its text asked with one room: as wide as its column,
  or as the columns of its block together, and as tall as the largest length. The cell's height is
  its last line's baseline, measured from the room's top.
- **Tab 3.** A row is as tall as its tallest cell that covers that row alone; the last row of a
  block is made taller, if need be, so that the block's rows together are as tall as its cell.
- **Tab 4.** Columns are set from the frame's left edge at their stored widths, and rows from its
  top down.
- **Tab 5.** A row fits when its top plus its height is not more than the frame's height; equal
  fits. A row is never cut. Rows that a block joins fit, or move on, together.
- **Tab 6.** A row that does not fit in the room left goes to the top of the first later frame that
  can hold it whole; each frame passed over that holds no row gets `frame_took_nothing`. If none
  can, that row and all after it are overflow (`rows_overflow`).
- **Tab 7.** Worked. Rows of 600,000, 900,000 and 500,000 units in frames 1,400,000 and 1,000,000
  high: row 1 is at 0 in the first frame; row 2 does not fit under it and is at 0 in the second; row
  3 does not fit under row 2, and no frame is left, so it overflows.
- **Tab 8.** A table whose columns together are wider than its frame is set all the same and gets
  `table_wider_than_frame`. Nothing is shrunk or dropped (D4).

- **Grd 1.** Asked for an object and the other grid, placement work hands back every number of the
  object on that grid, and of all it holds down to the next child page: offsets, sizes, points and
  radii (Document Six 6). A line counts as the unit grid. It changes nothing.
- **Grd 2.** Down, from units to child steps, each number is times 1,000, exactly. A result out of
  range is Numbers' `child_step_range`, and nothing is handed back.
- **Grd 3.** Up, each number is rounded once to nearest, with the cause `grid_move`, and every loss
  is handed back beside its number: 1,500 child steps is 2 units, lost +1/2; 2,499 is 2, lost
  -499/1,000; -500 is -1, lost -1/2. A size that comes to nothing is Document's to refuse.
- **Grd 4.** Down and then up gives back the first numbers, nothing lost. Up and then down need not:
  1,500 comes back as 2,000 (X9).

- **Kep 1.** The kept placings are one value: for each question the present document builds, and for
  no other, that question and its placing. The door hands it in and gets it back (Dor 3).
- **Kep 2.** Each call hands back three counts: questions built, questions asked of the engine, and
  passes. With two texts, no shown page number and no kept-clear box: a letter typed in one asks 1;
  a frame moved, turned or given to another page asks 0; a frame's size changed asks 1; an inline
  object's offset changed asks 0; a style changed that no item of either text answers to asks 0; a
  page added before both asks 0.
- **Kep 3.** After every kind of change Document has, the answer worked with the kept placings
  equals the answer worked with none (Gen 1; X8).

### 3.9 The two causes (decision 17b; question 11; C37)

- **Cau 1.** `room_size` is the rounding to units, inward for a size and outward for a kept-clear
  box's edge, of a count of child steps that goes into a question (Qst 4, Clr 2); its result is
  never stored. `grid_move` is the rounding to units, to nearest, of a stored number restated on the
  other grid with no level worked into it (Grd 3); its result is stored. Only placement work uses
  them.
- **Cau 2.** Two causes compete only where both could describe one rounding; two parts that round in
  turn make two, and neither wins (shape work Cau 1; the Document brief's decision 41).
- **Cau 3.** Each against the others of the eleven. "Never" means that the two never meet.

| The other cause | `room_size` | `grid_move` |
|---|---|---|
| `typed`, `formula`, `shown` | Never: rounded before, for another asker | Never: the same |
| `scale` | `room_size`: no ratio is in a question | `grid_move`: 1/1,000 is the grid's, no scale |
| `parent_grid` | `room_size`: a size or an edge, not a place | `grid_move`: the result is stored |
| `working_limit` | Never: no walk is in it | Never: no walk is in it |
| `outer_box`, `line_place` | Two roundings; neither wins | Never: no box and no line is stored |
| `bake` | Never: no room is stored | `bake` if any level is worked in; else `grid_move` |
| `room_size`, `grid_move` | Never: only one of them is stored | The same |

  The worked pairs of shape work Cau 5 and Cau 6 are cases here too: an edge at 1,499 child steps,
  rounded as `outer_box`, is taken down to 1 unit, lost -499/1,000, `room_size`; a stored 1,500
  restated is 2, lost +1/2, `grid_move`.

### 3.10 What the door gains at step 9 (C35, C38, C39)

The door's decision 33 and table 4.14 ask this brief to state these, in the door's terms; they are
ruled with it. One kind of request is new: **read a placing,** of a text, a table or a page, with a
written read that spells it (door Req 2). It names no state, and its outcomes are done and refusal.

- **Dor 1.** *The read.* The answer names the state it was worked on. A page's placing is every
  line, row and inline object that lands on it, with what it shows of its parent pages (Rep 1). A
  round that did not settle is done, and says so. The door adds no cause. Written, it is
  `read-placing` with one field, `of`, an identity. It counts every thing read to work the placing
  (door Wfm 4), and whether a script may ask it is the host brief's decision 17, his to answer. Its
  lines: `settled`, `yes` or `no`; `placed`, for each line or row, its frame, its paragraph and two
  places or its row, and its place down the frame; `placement-finding`, the fixed name and what it
  names; and the door's `lost` (its Cli 23). Glyphs and stops are in the typed answer alone.
- **Dor 2.** *A font's bytes* (the door's decision 32). The door asks placement work which faces a
  document's runs name, worked from the document alone, reads their bytes from Record by
  fingerprint, and hands them in with the document, or says which are missing (Qst 9).
- **Dor 3.** *The kept placings.* The door holds them, one value for a session or a working state,
  hands them in at each asking, takes back the new one, and never saves them (door Ltr 5). It also
  offers the list of what was written since; placement work takes none (1c).
- **Dor 4.** *A move between the grids* is the change Document adds at step 9. The door asks
  placement work for the numbers (Grd 1), puts them into it and works it as any change, as for a
  dissolving (door Ltr 4); the answer lists each loss, in lines `lost` (door Cli 23). A refusal
  comes back first.
- **Dor 5.** *An outer box* is shape work's read of step 7 (shape work Dor 1). For an object in a
  line the door takes the chain from placement work (Nst 2). The published line `part` gains the
  value `placement-work`.
- **Dor 6.** *The XHTML writer's row* (door Table 4.14). A reference that shows a page is written
  as any reference is, with its `href` and the cited thing's anchor for its words, and is reported
  as `page_number_not_written` (door Xht 16), since XHTML has no pages.

## 4. The four questions (A6), and one editing session (A7)

1. **What goes in the journal?** Nothing: placement work writes no record. A placing, a finding, a
   page's list and a walked place are rebuildable answers. The numbers of Grd 1 reach a record only
   inside the change the door carries, with the earlier values beside them (T6).
2. **Where does it round?** Nowhere itself. It asks Numbers in two places: a room's size or a
   kept-clear box's edge on the child grid, cause `room_size` (Qst 4, Clr 2); and a number moved up
   between grids, nearest, cause `grid_move` (Grd 3). From shape work come the walk's roundings
   (`parent_grid`, `working_limit`) and box edges (`outer_box`). Every loss is handed on.
3. **What shows before it settles?** Nothing of its own. An answer is worked whole and names its
   state; a round that did not end is handed out marked not settled.
4. **What does its cache depend on?** A kept placing depends on exactly its question: the text's
   paragraphs with every format's answer; each pointer's shown words; each inline object's width;
   its rooms, in order, with their kept-clear boxes; and the faces, by fingerprint. It does not
   depend on where a frame sits when no box is in play, on an inline object's offsets, on another
   text's lines, on the camera or on what was placed before. Nothing else is kept.

**A7.** The window is step 10, so "sees" is what it will show; the words of a finding and the counts
are examples. The document: an A4 page [3] of 30,240,000 by 42,768,000 units, and a frame [4] of 100
by 50 mm (14,400,000 by 7,200,000 units) at 20 mm and 20 mm, showing a linked text [5].

1. **Types into the frame.** Sees the lines fill it. For each placing the window reads, the door
   asks placement work, which builds one question with one room and gets back lines, all in that
   room. Held: the text, in Document; one kept placing, in the door's hands.
2. **Types on until the text overflows.** Sees the frame full, a mark on it, and a line in the list
   of findings: "Text 5 does not fit its frames: 38 characters are not shown." (`text_overflows`.)
   Held: every character, in Document. No page or frame is made.
3. **Draws a second frame [7], 60 by 50 mm, and links it after the first.** Sees the rest of the
   text in it, broken for its width, and the mark gone: one question, two rooms.
4. **Makes the first frame shorter, 100 by 30 mm.** Sees fewer lines in it and more in the second;
   if they no longer fit, the mark again, with new counts. One question is asked. Then drags the
   second frame across the page: sees it move with its lines, and nothing is asked (Qst 3).
5. **Puts a picture of 20 by 6 mm in a line, 5 mm of it above the baseline.** Sees the words part
   for it, 2,880,000 units, and the line stay where it was. Held: offsets 0 and -720,000. One
   question is asked. Then lifts it by 1 mm, to -864,000: sees it rise; nothing is asked.
6. **Places a child page [8] for a drawing: on the child grid, 5,000 by 2,500 mm of its own, at
   1:50, at 20 mm and 100 mm.** Sees a box of 100 by 50 mm on the sheet. Held: a size of
   720,000,000,000 by 360,000,000,000 child steps, ratios 1/50 and 1/50, and offsets 2,880,000 and
   14,400,000 units. Nothing is asked.
7. **Draws a rectangle [9] in the drawing at 1,000 mm and 500 mm.** Sees it at 40 mm and 110 mm on
   the sheet. Held: offsets 144,000,000,000 and 72,000,000,000 child steps (Nst 5).
8. **Drags it 250 mm to the right in the drawing.** Sees it follow the pointer, in the window's own
   free doubles. On release the window rounds once (T4), and one change sets the first offset to
   180,000,000,000. Sees it at 45 mm. Then nudges it by one child step: the corner still lands at
   6,480,000 units, lost -1/50,000. Sees nothing move.
9. **Presses Undo twice.** Sees the rectangle back at 40 mm. Every question equals the one before,
   so the engine is not asked.

## 5. The look-backs, written in (A5)

Each line gives the old facts used, the trap and the test that should catch it here; facts given in
a decision's reason are not repeated.

- **Card 1, L151.** Trap: a rule against lone lines was saved and moved no line at any of 18 places
  tried (P8-617). Here: decision 2. Tests: Ans 1; Qst 7, which finds a format no question reads.
- **L152.** The older system judged a frame's foot by its size before rounding. Here: decision 2;
  Qst 4, whose room is the one size used throughout.
- **L153.** Lines over stayed in the drawing (P8-454). Here: decisions 3 and 4. Tests: Ans 4 with an
  empty last paragraph; no line past the place is in a placing.
- **L154.** One frame too short cost the older system the whole text. Here: 3.4. Tests: every
  finding is caused by a case that checks its name (X8); a frame too short between two that take
  text.
- **L155.** Here: decisions 10, 11 and 16. Tests: Tab 5 to Tab 7; a tall row that only a later frame
  holds; `footnote_apart_from_mark`.
- **Card 2, L156 and L157.** Letter outlines were filed under a font's name, not its file. Here:
  decisions 1 and 13; Qst 9. Test: each part of the question, changed alone, asks again (X8).
- **L158 and L159.** The strongest old test drew 11 of 27 kinds of action. Here: Gen 1, decision 1c.
  Tests: section 6's kept against fresh; a change and its undo give the first answer (X10).
- **L160.** Here: decision 6; Rep 1. Test: an object moved on a parent page changes every list that
  shows it.
- **Card 3, L161 and L162.** The round ran only on numbers a test made up. Two faults were lists
  that read their own rows (P8-456, P8-471). Here: decision 5; Document Txt 9 refuses what contains
  itself. Tests: Shn 7; agreement first at pass 5; two texts that cite each other.
- **L163 and L164.** Notes ran on from text to text on the page and began at 1 in the e-book. Here:
  decisions 5a and 5c; Qst 6, so every output takes a number from one answer of Document's. Test: a
  cited heading moves page, and the text that holds the reference is asked again and no other.
- **Card 4, L165 to L167.** One count with no limit asked for 378 GB and ended the program (P8-579).
  Here: decisions 13 and 14; Gen 6; no count is taken from a caller. Test: the worst-case inputs.
- **Card 5, L168 to L170.** Faults: a counter that began again at 0 matched an old check to a new
  edit; a count shared by a whole process turned a test red under 16 threads. Here: decisions 12 and
  14; Gen 2, Gen 3 and Gen 4.
- **Card 6 and cards B and B2, L171 to L173.** Traps: the prototype's walk never checked that a
  point belonged to the page it started from (card B); rounding in the child first moved 3,586 of
  13,000 places (card B2). Here: decisions 7 to 9; a walk takes an object by identity, and types
  keep grids apart. Tests: Nst 6, with a level-by-level control; Nst 9.
- **Card 7, L174.** No test followed every kind of edit with a fresh placing, and four could not
  fail. Here: section 6.
- **L175.** Rows used: P8-740, so an engine's refusal is kept under its question like any answer;
  P8-178 and P8-241, two sorts of page called by a number (Gen 3); P8-643, "older" taken for
  "wrong", where here only an unequal question asks again.

**Answered "not found", so not asked again.** Cards 1, 3, 4, 5 and 7 list theirs. Card 6: the four
gaps of decision 9d, the only ones worth asking again.

## 6. Proofs this part owes

**Rules that apply at step 9:** X1 to X10 and X12; each case cites its rule and its statement. X11
does not apply: the part holds no double. The cases must fit the budgets of B3. Two engines serve
the tests: the stand-in, and a scripted one where a case must fix lines or words.

**X7.** The worked numbers of Qst 4, Shn 7, Nst 2, Nst 5 to Nst 10, Tab 7, Grd 3 and Cau 3 are
expected results. The brief writer worked each with a script of exact fractions kept outside the
repository. The case writer works them again.

**Kept against fresh (X8; Gen 1, Kep 3).** For every kind of change Document has, the list read from
Document's own (Document Gen 15) and not written by hand: make the change, then work the answer with
the kept placings and with none. The two must be equal, value for value, findings and counts of
passes included. A case fails if its change moves nothing in the fresh answer when it should. It is
run again with the real engine at step 11.

**The nesting check at more than one level (decision 8a).** One level: Nst 5. Two, three and four
levels: every case of Numbers Chi 13, built as a document, with each refusal, direction, result,
loss and cause in order. A control worked level by level must differ somewhere. 300 levels and
100,000 levels: Nst 8. On a chain that is not upright, at two and at three levels: a child page
turned 30 degrees inside one at 1:50, its corner against shape work's own answer for the same chain.
One point through both callers: Nst 9. No case can hand over a child page that holds itself (8b).

**The rulings' own cases.** *A round:* Shn 7. *An object in a line:* Nst 2, on both grids; one
taller than its leading, which moves no line; one with no box (Gen 7). *A child page's edge:* Nst
10, and a rectangle wholly past the edge of one that cuts off, which gives no kept-clear box. *A
footnote's number:* the case of Document Val 15, one mark's paragraph moved past another's. The
marks change from 1 and 2 to 2 and 1, each footnote keeps its identity and its lines, their rooms
change order (Fnt 2), and the XHTML writer, asked beside it, gives the same numbers.

**X10, by repetition.** A frame moved 400 times and back: its lines' places on the page return, and
nothing is asked. 500 changes, each undone: the answer equals the first. A rectangle nested 300
levels deep in whole moves whose offsets cancel lands where it began. 1,000 numbers down a grid and
up again come back, nothing lost (Grd 4). Each single step is checked too.

**X6: what a fault planter would plant,** at the least. Leave one part of the question out of the
comparison (decision 1). Move a line to the next room; drop a warning (Ans 1, Ans 2). Report
overflow with a count from another placing (3.4). Begin a round from the last answer; call a round
unsettled that settles on pass 5; go on past a repeat; stop because one text's question came back;
hand out two passes mixed; leave a footnote's room out of the next pass (decision 5, Shn 6, Fnt 2).
Add an inline object's offset twice, or with its sign turned (Nst 2). Number footnotes here and not
by Document (Qst 6). Drop what lies past a child page's edge; keep clear of what is cut off (Nst
10). Give a moved number the cause `bake` (Cau 3). Show a hidden object (Rep 1). Round at every
level; keep only the last loss; fall back in the asked direction when a scale still to come is below
zero (Nst 3, Nst 4). Round a room's size outward (Qst 4). Cut a row (Tab 5). Name the state a call
ended in, not the one it read (Gen 3).

**Worst-case inputs:** a text of one empty paragraph; a list of 65,536 frames each too small for a
line, and of 65,537, which is refused (Ans 5); 256 and 257 boxes to one room; a shown text of 4,000
characters; a text of 1,000,000 items in one frame; a table of 65,536 cells; a frame of the largest
length each way; ratios at the ends of N4's range; an empty document.

**Not provable until a later part exists:** what the author sees, that a child page cuts off when
set to, that no quick answer is handed in, and the window's rounding on release (step 10); kept
against fresh with Typst on, and a second machine (step 11); whether an export goes on past a
finding (step 13); P6, and that pieces equal the whole (step 16). One check can be made now for step
16: the same call at once on two threads gives equal answers.

## 7. Left out on purpose

- **Making or removing a page or a frame for overflow** (decision 3), and a count of the frames the
  rest would fill.
- **The early stop and all of step 16** (decisions 13 and 14). **Columns, and a length shared out**
  (decision 16b). **Kept-clear boxes for a frame that is scaled, turned or slanted** (Clr 2).
  **Keeping lines together at a frame's end.**
- **Going down:** which child page or object lies at a point, and a page point carried into one: the
  window's (T4).
- **A generated list,** such as a contents list or an index, and **the numbering of footnotes,
  figures and tables.** Document stores no such list, and the numbering is Document's. **A
  footnote's number before its own text:** no pointer of Document's shows it there, so a footnote at
  a page's foot carries no number until a brief adds one.
- **Drawing what passes a child page's edge, or cutting it off** (decision 15a), paint, and
  **pictures on the finer grid, pixels, halving and deep zooms** (decisions 9c and 9d; step 12).
- **Saving a placing, or comparing one on opening** (the Record brief's decision 16). **Timings**
  (B3, P5); counts of work are handed back instead (Kep 2).

## 8. Changes from draft 1

Labels are kept where the meaning is. New: Gen 7, Nst 9, Nst 10, Cau 1 to Cau 3, Dor 1 to Dor 5.

- *Question 1 (T14, C1, N38).* Shape work's walk alone: 7(a), Nst 3, Nst 9. 3.7 reads one way.
- *Question 4 (T13, C33).* 5(c) to 5(e), Shn 4, Shn 6, Shn 7. The case that swings stops after three
  passes, not five. *Questions 5, 6 (T16, T17, C3, C8).* Gen 5, 8(c).
- *Question 8 (T23, C5).* 11(a), Qst 5, Ans 1, Nst 2: no height, drop or corner.
- *Question 9 (T21, C30, N25).* 15(a), Clr 1, Nst 10. *Question 10 (T25, C18, N36).* 11(c), Qst 6; a
  mark whose footnote has no number shows nothing.
- *Questions 11, 12 (T15, C37).* 17(b), 16(b), Cau 1 to Cau 3, as in shape work, the seam and
  Document.
- *By item.* T11: 1. T12, T26: agreed already. C19: 9(b). C31, S19: neighbours are cited by name, as
  they now stand. C32: Gen 7. C34: Qst 6. C35, N32: Qst 9, Dor 2. C38, N37: Gen 3. C39, C16: 3.10.
  C40: "placement finding". N2, N34, N35: section 2. The seam's limits: Ans 5, Clr 3.
- *Corrected while checking.* Numbers Chi 12 refuses the walk Nst 7 gave; one that lands replaces
  it.
- *Found in the review.* A footnote's number before its own text (section 7). Document decision 47
  settled who spells a shown value on 2026-12-11.
- *Shortened,* to keep under 900 lines: old facts the lesson cards hold in full. No rule, case or
  fault went with them. *Not acted on:* the one list of causes in Numbers is the lead's.

**After the second cross-read** (`docs/reviews/BRIEFS_SECOND_CROSS_READ.md`; F numbers are its
failures).

- F2: section 2. F3: 3.10 and Dor 1. F6: Dor 6. F10: Dor 1, Dor 4. F17: 7(c), Nst 2, Nst 4, 3.4.
- F8, found beside it: `read-placing` counts all that was read, as the door's other reads do.
- Question 9: 15(a). Causes: Cau 3 says "never meet" as the other briefs do.
