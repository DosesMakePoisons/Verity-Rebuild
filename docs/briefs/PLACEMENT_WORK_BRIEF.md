# Placement work: the brief for step 9

**Draft 1, 2026-12-10. Proposed; not ruled.** The owner asked on 2026-12-10 whether everything that
can run in parallel is running while step 1, Numbers, waits for its review. Step 9 is placement work
and nesting, built against the stand-in engine: the distributor, frames, child pages and the walk
through nested levels. Its row in section 9 also names synthetic dockets and the scheduling of
background work, which are built at step 16. The seers have answered its look-backs, and nothing is
built before he rules. This draft has had no second opinion (W4) and no blind read. Whatever the
guide has not ruled is **proposed** here.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`. L151 to L175 are the
look-backs in `PLACEMENT_WORK_LOOKBACKS.md`, answered by placement cards 1 to 7 in `docs/lessons/`;
cards B and B2 are the nesting prototype's. "Gap 1" to "gap 3" are items of
`BLIND_PROPOSAL_GUIDE_GAPS.md`; "blind read 8.1" is a finding of `docs/reviews/GUIDE_BLIND_READ.md`.
The Numbers brief is **ruled**; its statements are cited by name, as Chi 12. The Document brief
(draft 3), the shape work brief (draft 2), the Record brief and the door brief are not ruled; theirs
are cited by name too, as Txt 7 and Box 1. **The text seam's brief (draft 1, not ruled) appeared as
this draft was being finished.** Its statements are cited as "seam Qst 4", and section 2 says where
the two briefs meet. "The old engine" is the newer of the two old systems, "the older system" the
other, and "the prototype" the nesting prototype.

**Words.** These are not in guide section 2 and would go there first (H10; decision 18).

- **Placing:** placement work's answer for one text or one table: its lines or rows, each with its
  frame and its place in that frame's own space, the place where the landed text ends, and its
  findings. A line or a row **lands** in a frame when a placing puts it there. **Overflow** is the
  text or the rows that land in no frame.
- **Finding:** a fact about a placing that the author should be told and that is not a refusal, with
  a short fixed name.
- **Shown words:** the characters a text pointer shows at one moment. **Round:** the repeated
  placing that brings shown words to rest. **Pass:** one turn of the round.
- **Repeated frame:** a frame held, at any depth, by a parent page. A page **shows** it when the
  page reaches that parent page and does not hide the frame.
- **Chain:** the list of levels a point crosses, deepest first: the shape work brief's word, not yet
  ruled, as is its wider sense of "level", any object set in its holder.
- **Kept placing:** a placing held, beside the question it answered, to save asking again.
  **Scripted engine:** an answerer of the seam's question made inside a test, which answers from a
  table the case fixes. **Room, kept-clear box, glyph, left over** and **warning** are the seam
  brief's words.

## 1. Decisions for the owner

Every item is **proposed**, with the recommended answer, the reason, the cost and the other choice.
Lettered parts may be ruled apart. Three touch something he has ruled, and say so: 7a, 9c and 17b.
No open ruling of section 24 is set against step 9; open 6 and open 12 bear on it (decisions 1 and
14). The ruling table follows the list.

1. **What placement work stores, and what a kept answer depends on (A6).** Four parts.
   - (a) It stores nothing and writes no record. Document stores every object and its parameters;
     placement work works out where things go (the Document brief's decision 10).
   - (b) It holds no state of its own between calls. What it keeps to save work is one value that
     its caller holds, hands in and gets back. With nothing handed in it gives the same answer.
   - (c) The one thing kept at step 9 is a placing, beside the question it answered. It is used
     again only when the question built afresh equals that question, item for item. No fingerprint
     stands in for the comparison, and no change states what it made out of date.
   - (d) Nothing else is kept. A chain, a place on a page, an outer box, a page's number and the
     list of what a page shows are worked afresh when asked (T2).

   Reason: the engine sees only the question and is a pure function (S4), so an answer filed under
   the whole question cannot lack an input. The older system's hand-built keys lacked one four times
   over in one function; a frame's place in its list alone was wrong in 86 of 126 cases (L158). Of
   its 127 kinds of command, each stating what it made out of date, 58 fell to a catch-all nobody
   had decided (P8-343). Cost: every question is built again after every change, measured at the
   build (P5). Other choice: keys written by hand, or a statement from each change. Cost: those
   faults. This leans on open 6 being ruled as the Record brief recommends: lines are never saved.
2. **What the distributor decides, against what the seam's answer already says (blind read 8.1; S1,
   S2).** Recommended: S2 stands as written: the seam's answer says which frame each line is in. The
   engine chooses it by one rule for "fits", and nothing judges a line a second time. The seam
   brief's decision 1 recommends the same. The distributor is the piece of placement work that
   builds each question from the document (which texts, the rooms their frames give in stored order,
   each room's kept-clear boxes, each inline object's size, the shown words, the faces); sets the
   answer on the pages; places what no engine places (a table's rows, footnotes' rooms, repeated
   frames, facing pages); runs the round; and reports what did not land. Section 2 would read:
   "Distributor: the piece of placement work that puts each text to the seam and sets the answer on
   the pages." Reason: both old systems chose the frame in their own code only because Typst could
   not: it takes one width for a whole flow and hands back no remainder (L151; text card 3, L134).
   That is "what Typst cannot express", which S7 gives to the placer inside the engine. Where two
   pieces judged "fits", the old code had two rules, one by the baseline and one by the line's foot
   (EX-26). And step 8's trial page needs lines in frames before step 9 exists. Cost: the stand-in
   must land lines in frames of unlike widths, and so must the real engine's placer (step 11). Other
   choice: the engine breaks one paragraph at one width and the distributor lands the lines. Cost:
   S1 and S2 are reworded; line height, the rule for fits and breaking again at a new width move
   into placement work; and the seam is asked many times for one text.
3. **Text that does not fit (D1, D2, R2; L153).** Recommended: it is held. The overflow stays in the
   document and is not shown. Placement work never makes a page or a frame, never takes one away,
   and sets no line past a frame's foot; it reports the overflow (decision 4). Reason: a page made
   by placing would need an identity, an actor and a record, and placement work writes none. Neither
   old system made a page while the author edited. Cost: text typed past a frame's foot is not seen
   until the author links another frame. Other choices, which only he can weigh: an old note of
   2026-11-12 records his own answer that there are three outcomes, and that the third is a setting.
   *Grow:* pages are added for the rest, and removed when no longer needed. Cost: records made by
   Verity itself, and a rule for when a made page may go. *Spill:* the lines run on below the last
   frame. Cost: a setting stored on the frame, and lines outside every box.
4. **What the author is told (R10; L153, L154).** Recommended: (a) by findings, never by refusals;
   each has a fixed name (3.4). (b) A finding and every number in it come from one placing, and none
   is an estimate. (c) Among the states that get one: text or rows that overflow; a text with no
   frame; a frame that took nothing while text was still to come; frames left empty after the text
   ended; a frame wholly off its page; a text the seam refused. A frame that shows nothing gets
   none. (d) No finding stops a change. How each is shown and worded is the window's (step 10);
   whether an export goes on past one is the exporters' (step 13). Reason: the old systems did tell
   the author of overflow, in three ways: a mark on the last frame, a sentence in a list, and a stop
   at export. The traps lay beside that: the fact and its count came from two answers, so a line
   read "0 pages past the chain" in red (P8-90); one frame's overflow was exported with no word
   (P8-575); frames left empty were told to nobody (P8-185). Cost: 14 published names. Other choice:
   refuse the change that makes text overflow. Cost: typing refused at a frame's foot (S5).
5. **The round of shown words, and its bound (gap 2; S1, S4, D11).** Recommended, in six parts.
   - (a) *Which words.* The words each pointer shows go into the question (S1). At step 9 two kinds
     depend on a placing: "this page's number", and a reference that shows the page of what it cites
     (part f). A footnote's number and a value's answer start no round.
   - (b) *One answer for one document.* Every round starts from the same words: in pass 1 each such
     pointer shows nothing. A number that fits at the foot of page 9 as "9", and is pushed to page
     10 as "10", is at rest both ways, so the last answer must not be the start.
   - (c) *A pass.* Every text whose question changed is asked; then the words are worked out again
     from all the placings. One round covers the project, since a reference may cite another docket.
     It has settled when no word differs from the words the pass was asked with.
   - (d) *The bound.* At most 5 passes, the older system's count, taken from Typst's own. The fifth
     is checked like the rest, which the old round never did (L161).
   - (e) *A round that does not end.* The fifth pass's placings are handed out, marked not settled,
     with a finding that names every pointer whose words still differed.
   - (f) *A reference's page.* Step 9 gives a reference one way to show: the number of the page
     where what it cites lands. The Document brief leaves what a reference shows to this round.

   Reason: Typst's own round failed once in an audit, and the old code kept the fifth layout and
   told nobody (L163); a list still moving "exports without complaint" (P8-310). Cost: a document
   with such pointers is asked at least twice. Other choices: gap 2's (b), a fixed width for every
   shown number, with no round and badly spaced text; for (d), another count, or ending when an
   earlier question is asked again (the seam brief's 15c); for (f), wait.
6. **Repeated frames, and what a page shows of its parent pages (D5; gap 3; L160).** Recommended:
   (a) Placement work works out, when asked, the objects a page shows: those of every parent page it
   reaches, the farthest first, less the hidden ones, then its own. None of this is kept. (b) A text
   all of whose frames are repeated is placed once. If it holds a "this page's number" pointer, it
   is placed once for each page that shows it; so a change of numbering asks the running heads again
   and no body text. (c) A text with repeated frames and other frames is placed once; such a pointer
   landing in a repeated frame shows nothing, and the text gets a finding. Reason: the older system
   lent shapes only, and its browser could still show old shapes, since a page's kept picture was
   filed under the page's own shapes alone (read in the code; never seen). Cost of (b): after a
   change to a running head, a docket of 400 pages asks 400 questions of one line. Other choice:
   text on a parent page does not repeat. Cost: no running head.
7. **The walk through nested levels (N7; Numbers decisions 9, 11, 18 and 19).** In three parts.
   - (a) **Who builds it. This touches a ruled sentence.** N7 says "placement work's own walk
     through nested levels is first proved at step 9", and Numbers decision 11 has placement work
     build the walk of Chi 12. The shape work brief's decision 1(a), not ruled, asks that shape work
     build it at step 7 and answer for every chain. Recommended: agree with it. T7 gives outer boxes
     to shape work, the exact box of an unturned object needs the exact walk, and shape work may not
     use placement work. Step 9 then proves what is placement work's own: the right chain from a
     real document, at depth, with every loss handed on. N7 would read "shape work's walk is first
     proved at step 7; placement work's chains through a document's nesting at step 9". Other
     choice: as ruled; placement work then builds Nst 3 and Nst 4 as well, and asks shape work only
     for a chain that is not upright. Cost: two parts each test whether a chain is upright. The two
     briefs must be ruled alike.
   - (b) *Directions.* A place is asked for nearest. A box is asked for outward, down on low edges
     and up on high ones; after a fallback it is a bound on the asked side (N7).
   - (c) *A fallback.* Every loss of a walk is handed on, in order, each with its level and its grid
     (Chi 12), and an object with a point that took a `working_limit` rounding gets a finding naming
     the child page where it fell back. It is rare: with every level at 1:50 on one grid, no point
     in range falls back through 14 levels; at 1:100, through 12; at 1:2, through 74. Other choice:
     the losses alone. Cost: only a caller that reads losses learns of it.
8. **How deep step 9 proves nesting, and what refuses a child page that holds itself (D3).**
   - (a) *The depths the tests reach,* since "any depth" names none (blind read 2.16): one level;
     the fixed cases of Chi 13 at two, three and four levels, each built as a real document; the
     Numbers brief's chain of 300 levels; and 100,000 levels of whole moves, the depth the Document
     brief tests, which catches a walk on the machine's own stack (H7). Beyond these, "any depth"
     rests on argument: the walk is a loop with bounded work at each level. Reason: the prototype
     ran one level only. Cost: the 100,000 case has no timing yet; it may have to move to Deep.
   - (b) *What refuses a loop.* Document does, twice: the change is refused (its Grp 5, Obj 4, Txt
     9, Str 4), and its check of a stored state names the loop. Placement work is handed only a
     checked document, so its walks end because holders end at a page; it has no guard that counts.
     The prototype's one guard also stood where pages were added. Other choice: a second guard.
     Cost: a check for what the type already rules out.
   - (c) A branch that no checked document can reach, such as a holder that is missing, returns one
     refusal of this part's own, `working_fault`, and never a made-up value. That is his ruling of
     2026-12-10 for Numbers, taken here.
9. **The two grids (N7).** In four parts.
   - (a) *A frame on the child grid.* The seam is asked in units (S1; seam Gen 8). A frame's room is
     its stored size; on the child grid it is brought to units by one named rounding, inward, with a
     new cause `room_size`: 14,400,000,500 child steps is 14,400,000 units, lost -1/2. Lines come
     back in units, and times 1,000 is exact (Chi 3). Other choice: the seam takes either grid.
     Cost: two types for every length in the question and the answer.
   - (b) *Moving an object between the grids.* The Document brief's decision 36 refuses it at step 2
     and leaves it to this step. Recommended: placement work works out the object's numbers on the
     other grid, and those of all it holds down to the next child page: down, times 1,000, exact or
     refused; up, each rounded once to nearest, with a new cause `grid_move`, each loss reported.
     The door carries the result as one change and the record keeps the earlier values: it is a
     baking (T5, T6). Document needs one change to take it, which its brief lacks. Other choice: not
     at step 9. Cost: nothing can be dragged into or out of a drawing.
   - (c) **The flagged debt: a unit halves three times. N7, ruled, asks that this be looked at again
     here.** Recommended: nothing changes at step 9. No placing stores a number: a point between
     child steps is carried as an unrounded count and rounded once at the top. The debt bites where
     a stored number must sit on a half, such as a crop's edge on a pixel of a picture halved four
     times; that is step 12's.
   - (d) *The absent drive.* Card 6 has four gaps that only the full prototype on drive H: could
     fill: its tests of a loop, of a later parent and of depth above one; whether a picture was ever
     set on a child page; anything on pixels and the finer grid; and the zoom its window reached.
     Only he can attach it. Recommended: one follow-up look-back before step 12.
10. **A table's rows (the Document brief's decisions 10 and 11).** Recommended: step 9 places a
    table by whole rows, in whole numbers (3.8). Each cell's text is put to the seam at its cell's
    width. A row is as tall as its tallest cell, is never cut, and goes to the first frame, from the
    present one on, where it fits whole; a row that fits none is overflow, with every row after it.
    Column widths are stored, so nothing is measured. Reason: the old faults were of measuring and
    cutting: one column at 95.9685 points in one frame and 52.3825 in the next (P8-486); a cell
    drawn on two pages (P8-445); a whole text refused for a row too tall for the frame it began at,
    though a later frame was taller (L155). Other choice: tables wait for a step of their own. Cost:
    a table cannot be shown at step 10.
11. **Inline objects, text inside a line, and footnotes (D6; S1; blind read 2.2).** (a) An inline
    object goes into the question with a width, a height and a drop (seam Qst 1): the width and
    height of its outer box, from shape work (T7), and the drop Document stores, 0 until it stores
    one. They come from stored numbers alone, so no placing waits on another for a size. (b) A frame
    in a line may show a text (the Document brief's decision 33); it is placed like any other. (c)
    *Footnotes.* The seam brief's decision 16 gives an engine no footnote: a footnote's text is a
    question of its own, and placement work makes its room. Taken here: the room lies at the foot of
    the room where the footnote's mark landed, as tall as the footnote's lines; the room above is
    shortened by that much and asked again (Fnt 1 to Fnt 3). That is one more thing a pass works
    out, so it runs in the round of decision 5, from the same start and under the same bound.
    Reason: the older system gave a note's body a frame of its own; when the mark moved page the
    body stayed (P8-559). Cost: a mark pushed out of its room by its own footnote can swing, and
    then the round does not settle. Other choice: the engine places footnotes. Cost: both engines
    must, and the seam grows.
12. **What shows before a placing settles (P3; A6).** Recommended: (a) Placement work shows nothing
    and works no quick answer; a quick answer is the window's alone, and nothing of one is ever
    handed in. (b) Every answer names the state of the document it was worked from, and none mixes
    two states. (c) At step 9 an answer is worked whole before it is handed back; there is no "not
    yet". What the window shows meanwhile is step 10's; what the door hands a caller meanwhile is
    the door's: an older answer under its own state's name, or a wait. (d) The one answer handed out
    that is not settled is a round that did not end, and it says so. Reason: the old faults were
    answers of one state met by another: a page drawn with the words of a later state (F-05); an old
    answer under a new name (P8-434); a one-page answer that replaced a whole book. Other choice:
    hand out part answers as they come. Cost: a caller can hold lines of two states.
13. **How much is placed again after an edit (gap 3; P2, P4).** Recommended: at step 9 placement
    work decides only which questions to ask again. After one typed letter the whole text is asked
    again; the engine may keep what it likes inside, being a pure function (S4). Gap 3's early stop,
    "stop where a page ends as it did before", is not built at step 9. Each call counts its work, so
    that open ruling 12 can be weighed on numbers (P5). Reason: with the frame chosen inside the
    engine, where a text may stop being worked is the engine's to know; and the old early stops are
    the richest source of faults in the cards: work begun at the edited frame left a stale line in
    the frame before it, in 8 of 8 tries at a frame's first word (L156, L166). Cost: with the
    stand-in every letter costs the whole text; a long docket waits for the real engine's own
    keeping (step 11) or for step 16. Other choice: build the early stop now. Cost: the seam must
    take a place to start from, and a proof that pieces equal the whole after every kind of edit.
14. **Synthetic dockets and background work: what step 9 leaves room for (P1, P2, P4; open 12).**
    Recommended: step 9 builds no code for step 16 (standard section 9), and keeps four properties
    that step 16 needs: (a) no state of its own, so the same work can run on any core; (b) every
    answer names its state, so one for an older state can be thrown away; (c) a text's placing
    depends on its question alone, so texts can be placed apart and gathered in order of identity;
    (d) answers are handed out by text and by frame, so a finer split changes no caller. Waiting for
    step 16: where a long text is split and whether the author sees it (open 12); the order of work
    (P4); the count of cores (P1). One rule is proposed now for section 17, which no P rule says and
    no X rule tests: "P6. An answer never depends on the count of cores or on the order of work.
    Background work reads one named state of the document, and an answer for an older state is never
    shown as current." Neither old system ever built a split by chapter or page (L165). Other
    choice: build the scheduling now. Cost: code with no caller until the window exists.
15. **Things that lie outside, and frames that are turned (D4; L154, L172).** (a) *A child page does
    not cut off what it holds, as far as placing goes:* an object outside its child page's size is
    placed like any other. Whether it is drawn there is the drawing brief's (step 10), and only he
    can say which he wants; the shape work brief leaves the same point open (its Box 8). (b) *A
    turned, slanted, scaled or mirrored frame* gives an upright room of its own size, and its lines
    turn with it; a room is always an upright rectangle (seam Qst 4). (c) *A frame wholly off its
    page* takes its share of the text like any other (D4). That text is not overflow, and one
    finding says it cannot be seen.
16. **Text round an object, columns, and a length shared out (gap 1).** (a) *Text round an object.*
    The seam brief's decisions 5 and 23 give a room kept-clear boxes, each made by placement work
    from an object's outer box (T7), grown by a clearance the object stores. Recommended: if he
    rules them, step 9 makes the boxes (Clr 1 to Clr 3), since S10's trial page has text flowing
    round a turned figure. At step 9 they are made only for a frame that is itself plainly set: not
    scaled, turned or slanted. A question then depends on those objects too. Reason: in neither old
    system's product code did a line breaker flow text round a thing (L155). Other choice: wait for
    a later step. Cost: no text round a figure at step 10. (b) *Columns:* none at step 9. No frame
    stores columns in the Document brief's draft 3; when one does, a frame gives one room for each
    column (seam Qst 4), and their widths are a length shared out, by the operation whose contract
    the Numbers brief has fixed (its section 7).
17. **Limits, causes and names.** (a) The limits that are choices are in the table below; each can
    be widened later. (b) **Two causes join N3's ruled list,** as Numbers decision 5 provides.
    `room_size` names a size or a box put into a question, and `grid_move` a stored number restated
    on the other grid; `parent_grid` stays a worked-out place that is never stored. (c) The 14
    findings of 3.4 and the one refusal are published names. (d) A test may hand placement work a
    scripted engine: section 9 lets a part's tests use the stand-in, and a scripted engine lives in
    the test program and is no part.

    | Thing | Limit | Where the number comes from |
    |---|---|---|
    | The passes of one round | 5 | The older system; Typst's own count |
    | Depth of nesting; frames in a list; texts in a project | None of its own | D3; Document |
    | Rooms in one question | 65,536 | The seam brief's decision 22 |
    | Kept placings | One for each question the present state builds | Decision 1c |
18. **Words.** Those under "Words" above; "placement" keeps D14's sense, and "distributor" is
    reworded by decision 2. No other choice is offered.

### The ruling table

| # | The ruling | Recommended |
|---|---|---|
| 1a | Does placement work store anything? | Nothing, and no record |
| 1b | Where do kept answers live? | In one value the caller holds |
| 1c | What is a kept placing filed under? | The whole question, compared item for item |
| 1d | What else is kept? | Nothing at step 9 |
| 2 | Who chooses the frame a line lands in? | The engine; S2 stands |
| 3 | Text that does not fit | Held and reported; no page or frame is made |
| 4 | How is the author told? | By findings with fixed names, never refusals |
| 5a | Which shown words depend on a placing? | This page's number; a reference's page |
| 5b | Where does a round start? | From no words, every time |
| 5c | What is a pass? | Every changed question, across the project |
| 5d | The bound | 5 passes, the fifth checked |
| 5e | A round that does not end | The last pass, marked not settled, with a finding |
| 5f | Does a reference show a page at step 9? | Yes |
| 6a | What a page shows of its parent pages | Worked out when asked; never kept |
| 6b | A running head with a page number | Placed once for each page that shows it |
| 6c | A text in repeated and other frames | Placed once; the pointer shows nothing there |
| 7a | Who builds the walk? | Shape work, as its brief asks; chains here |
| 7b, c | Directions; a fallback on the way up | Nearest, boxes outward; losses and a finding |
| 8a | The depths the tests reach | 1 to 4, 300 and 100,000 |
| 8b | What refuses a loop? | Document alone; no second guard |
| 8c | A branch no document can reach | `working_fault` |
| 9a | A frame on the child grid | Asked in units, rounded inward |
| 9b | Moving an object between the grids | Worked out here, as a baking |
| 9c | The halving debt | Nothing changes at step 9; look again at step 12 |
| 9d | The absent drive | One follow-up look-back, before step 12 |
| 10 | A table's rows | Built at step 9; a row is never cut |
| 11a, b | An inline object's size; text in a frame in a line | Its outer box; like any other |
| 11c | Footnotes | Placement work makes their rooms, in the round |
| 12 | Before a placing settles | Nothing of its own; every answer names its state |
| 13 | How much is placed again? | The whole text; no early stop at step 9 |
| 14 | Room for step 16 | Four properties, no code, and a new P6 |
| 15a | Does a child page cut off what it holds? | Not in placing; drawing is step 10's |
| 15b | A turned frame | Asked upright, as its own size |
| 15c | A frame wholly off its page | Takes its text; one finding |
| 16a | Text round an object | Kept-clear boxes at step 9, if the seam brief's 5 is ruled |
| 16b | Columns; a length shared out | None at step 9 |
| 17a, c | Limits; published names | The table of decision 17; 14 findings, one refusal |
| 17b | Two causes for N3's list | `room_size` and `grid_move` |
| 17d | A test's own engine | Allowed |
| 18 | Words | As under "Words" |

**Which rulings only he can answer.** Eight turn on what he wants Verity to do, or on something he
alone holds: 3 (hold, grow or spill); 5d (the count of passes); 6b and 6c (whether text on a parent
page repeats); 7a (it changes a ruled sentence, and is ruled with the shape work brief); 9c and 9d
(his flagged debt, and his drive); and 15a (whether a child page cuts off what it holds). The rest
are defaults he can let stand: placement work stores nothing, so each can be changed later.

## 2. What the part holds, and what it does not

**Holds** (section 9; S6, T3, T7, D3, D5): the distributor; the placing of texts and of a table's
rows in frames; repeated frames and facing pages; the round of shown words and of footnotes' rooms;
kept-clear boxes; chains, and the placing of points and boxes through nested levels; the numbers of
an object moved between the grids; findings; kept placings; one refusal. Named in its row and built
at step 16: synthetic dockets, and the scheduling of background work. **Uses** Numbers, Document,
shape work and the text seam, and no outside code (H8, H14). It never names an engine: one is handed
in, as an answerer of the seam's question. It computes in whole numbers only (F1, H3).

**Not in this part, and why:**

- What is stored, every change, and the refusal of a loop: Document. Records and undo: Record. Lines
  in a save: never (the Record brief's decision 16; open 6).
- Breaking lines, choosing the room a line lands in, the rule for fits, where lines stand, fonts:
  the engine, behind the seam. Sine, cosine, matrices, outer boxes and, under decision 7a, the
  walk's arithmetic: shape work.
- The name of a state, lending the document, and what a caller is handed while work is under way:
  the door. Whether an export goes on past a finding: the exporters (step 13).
- Drawing, quick answers, the caret, which thing lies at a point, how a finding is worded, and
  carrying a page point down into a child page on release (free doubles, then one named rounding,
  T4): the window (step 10).

**Where this brief meets the seam brief** (draft 1, not ruled). They agree on who lands lines (its
decision 1), on one question for a linked text, a cell's and a footnote's (2), on formats as
Document answers them (3), on shown words in the question (4d), on text left over as no refusal
(seam Ans 8), on a room that takes no line being passed over (seam Roo 4), on a question answered
whole or refused whole (seam Gen 1), and on questions that compare for being equal (seam Gen 7).
This brief takes three things from it, each unruled: footnotes are placement work's (its 16;
decision 11c here); a room carries kept-clear boxes (its 5 and 23; decision 16a); and an inline
object goes in as a width, a height and a drop (its 4c). Three points remain between the two:

- **The end of a round.** The seam brief (its 15c) ends a round when it asks an earlier question
  again; this brief counts passes (decision 5d). Either serves; one must be ruled.
- **Faces.** The seam's question carries each face's bytes (seam Qst 7). Placement work may not use
  Record, so the bytes are handed in with the document (Qst 9).
- **Limits.** The seam takes at most 65,536 rooms and 256 kept-clear boxes to a room (its decision
  22). A text past either is not asked, and says so (Ans 5).

**What else rests on briefs that are not ruled:** the Document brief's decisions 7, 9 to 11, 13, 21,
33 and 36, and its Txt 7, Str 4, Str 5, Val 9 and Six 6; the shape work brief's decision 1(a), its
walk and its boxes; the door brief's name for a state, and the engine it hands in. If one is ruled
otherwise, the statements built on it are redrafted.

## 3. The behaviour

Statements are numbered so a case can cite them. Names of types and operations are the planner's;
the names of findings and of the refusal are published. Where a statement gives lines or words, a
case fixes them with a scripted engine, since the stand-in's own rule is the seam brief's.

### 3.1 Every operation

- **Gen 1.** An answer is worked from three things only: one document, the engine handed in, and any
  kept placings handed in. The same document and engine give the same answer, value for value,
  whatever kept placings are handed in, and with none (decision 1).
- **Gen 2.** Placement work writes no record, changes no document and stores nothing. At step 9 it
  reads no clock, starts no thread and learns nothing of the machine (X5).
- **Gen 3.** Every answer names the state of the document it was worked from, as the door names
  states, and holds no part worked from another state (decision 12). Every thing in an answer is
  named by its identity, never by its place in a list.
- **Gen 4.** It holds no double (F1, H3). Every rounding is Numbers' or shape work's, by name, and
  every loss met is handed on with its cause (N3). Two values are equal when their whole numbers
  are: no tolerance decides it.
- **Gen 5.** A finding is not a refusal. The part's one refusal of its own is `working_fault`
  (decision 8c), which no case can cause. A refusal of the seam is a finding (Ans 5). A refusal of
  Numbers (`length_range`, `child_step_range`) or of shape work (`walk_range`) met while one object
  is placed is handed on under its own name, and every other object is still placed.
- **Gen 6.** Nothing wraps round, stops at a limit unsaid or panics. No walk through nesting, parent
  pages or what a thing contains uses the machine's own stack (H7).

### 3.2 The question (decision 2)

- **Qst 1.** A linked text with one frame or more is asked. A text with no frame is not asked and
  gets `text_without_frame`. It can still be changed (the Document brief's decision 13).
- **Qst 2.** Each frame of the text's stored list gives one room, in that order, whatever pages the
  frames lie on (Txt 7).
- **Qst 3.** A frame's room is left 0, top 0, and the frame's stored size. The frame's six, its
  holder and its place there are not in the question (seam Gen 8). So, with no kept-clear box,
  moving, turning, scaling or mirroring a frame, or giving it to another page, changes no question.
- **Qst 4.** A size on the child grid is brought to units by Numbers, down, cause `room_size`, the
  loss handed on: 14,400,000,500 child steps is 14,400,000 units, lost -1/2. A frame with a side
  that comes to less than one unit gives no room and gets `frame_took_nothing`.
- **Qst 5.** An inline object's width and height are those of its outer box, asked of shape work
  with the object's own level as the whole chain; its drop is the one Document stores, 0 until it
  stores one. No placing is read to work them out.
- **Qst 6.** Each pointer's shown words are in the question. A value's words and a footnote's number
  are Document's answers. The words that depend on a placing follow 3.5.
- **Qst 7.** Nothing else is read to build a question: not the camera, the selection, another text's
  lines, a page's size, or the order of work. Every format Document stores for a text reaches the
  question: a case changes each alone and the question differs (X8).
- **Qst 8.** A kept placing is used only when the question built now equals its question, item for
  item. Otherwise the engine is asked (decision 1c).
- **Qst 9.** Each run names the face that Document's font list gives its family, weight and slant,
  or none (seam decision 6). The faces' bytes are handed in by the caller; the part reads no file.
- **Clr 1.** A room's kept-clear boxes come from every object that keeps text clear and is held, at
  any depth, by the frame's own holder, the frame and what it holds apart: the object's outer box in
  that holder, from shape work, grown each way by the object's clearance, and moved into the frame's
  own space (decision 16a).
- **Clr 2.** At step 9 that move is made only for a frame with ratios 1/1 and no turn or skew: its
  offsets are subtracted, exactly. On the child grid each edge is then brought to units outward,
  with the cause `room_size`. Any other frame gets no box and `clear_boxes_left_out`.
- **Clr 3.** Only a box that has a point in common with the room goes in, in order of identity.

### 3.3 The answer, set on the pages

- **Ans 1.** A placing holds the answer's lines untouched: each line's room, range, baseline, band
  and how it ended, its glyphs and caret stops, each inline object's corner, and its warnings (seam
  Ans 2). Placement work moves, cuts, joins and drops none.
- **Ans 2.** A warning of the seam (`overrun`, `no_glyph`, `no_face`, `indents_dropped`) stays on
  its line and is handed on with it. That every set item is in exactly one line is the seam's law
  (seam Ans 3), proved in each engine's tests, and is not checked again here.
- **Ans 3.** A line's place on a page is its place in its frame's own space carried through the
  frame's chain (3.7). On the child grid the line's units are first made child steps, exactly.
- **Ans 4.** Where the answer says text is left over (seam Ans 8), that text is overflow.
  `text_overflows` names the text, the last frame of its list and the place the answer gives, and
  gives two counts: the items from that place to the end of the text, and the paragraphs that start
  at or after it. An empty last paragraph that did not land gives 0 items and 1 paragraph. No line
  of the overflow is in the placing.
- **Ans 5.** When the seam's maker refuses a question, or the engine refuses to answer, the text
  gets `seam_refused` with the seam's own name for the cause, and its placing holds no line: none
  from this asking, and none from any earlier placing. It stops no other text.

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
| `clear_boxes_left_out` | A frame not plainly set has boxes to keep clear of (Clr 2) | Frame |
| `round_not_settled` | Pass 5 still differs from what it was asked (Shn 6) | Pointers, footnotes |
| `pointer_without_page` | A pointer's page cannot be told (Shn 3) | Pointer |
| `mixed_frame_list` | A list holds repeated frames and others (Rep 4) | Text |
| `rounded_below_top` | A point took a `working_limit` rounding (Nst 4) | Object, child page |
| `table_wider_than_frame` | A table's columns pass its frame's width (Tab 8) | Table, frame |
| `footnote_apart_from_mark` | A footnote finds no room under its mark's room (Fnt 3) | Footnote |

### 3.5 Shown words, footnotes and the round (decisions 5 and 11c)

- **Shn 1.** A "this page's number" pointer shows the number Document gives (Val 9) to the page
  where its line lands: the page that holds, at any depth, the frame the line is in. In a placing
  asked for one page (Rep 3), it is that page.
- **Shn 2.** A reference set to show a page shows the number of the page where what it cites lands:
  for a paragraph, a place or a text pointer, the page of the line that holds its start; for an
  object on a page of a run, that page.
- **Shn 3.** A pointer whose page cannot be told shows nothing and gets `pointer_without_page`: its
  line, or what it cites, landed in no frame, lies on a parent page, or lands in a repeated frame
  that more than one page shows.
- **Shn 4.** Pass 1 asks every text with every such pointer showing nothing and no room shortened
  for a footnote. After each pass placement work works out what the next questions would hold: the
  shown words, and the footnotes' rooms. The round has settled when every one equals the question
  just asked. If not, the next pass asks exactly the questions that changed.
- **Shn 5.** No such pointer: settled in pass 1. Words that move no line: settled in pass 2.
- **Shn 6.** There are at most 5 passes. If what pass 5 works out differs from what it was asked
  with, its placings are handed out marked not settled, and `round_not_settled` names every pointer
  and footnote that differed, in order of identity.
- **Shn 7.** Worked, with a scripted engine. A pointer that lands on page 9 when it shows nothing or
  "9", and on page 10 when it shows "10", settles at pass 2 showing "9", though "10" on page 10
  would also be at rest. A pointer that lands on page 10 when it shows nothing or "9", and on page 9
  when it shows "10": the passes are asked with nothing, "10", "9", "10" and "9", and give "10",
  "9", "10", "9" and "10"; not settled, and what is handed out shows "9" on page 10. A round that
  first agrees at pass 5 has settled.
- **Fnt 1.** A footnote whose mark landed in a room is asked as a text of its own, with one room as
  wide as that room and as tall as the largest length. Its height is its last line's baseline,
  measured from its room's top.
- **Fnt 2.** In the next pass the room where marks landed is shorter by the heights of their
  footnotes, and each footnote's room lies below it in turn, in the order of the marks.
- **Fnt 3.** A footnote whose mark landed in no room is part of the overflow. Where the footnotes of
  one room would leave it less than one unit high, the last of them are left out until one unit is
  left, and each one left out gets `footnote_apart_from_mark`.

### 3.6 Repeated frames and facing pages (decision 6)

- **Rep 1.** What a page shows, back to front: the objects of the farthest parent page it reaches,
  in that page's order; then each nearer parent page's; then its own. An object is left out when the
  hidden list of the page, or of a parent page between, names it or a thing that holds it (Str 5).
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
  origin, which is its two offsets, and the grids inside and outside it (Six 5, Six 6).
- **Nst 2.** For an object held by a text pointer, the level above the object's own is the line: the
  object is set so that the top-left corner of its outer box lies on the corner the answer gives
  (seam Ans 5), in the frame's own space, and the chain goes on with the frame's chain.
- **Nst 3.** A point of an object's own space is placed on the page, or in any holder above it that
  the caller names, by the rule of Chi 12 where the chain is upright: exact through every level,
  rounded once at the top, nearest, with the cause `parent_grid`, and with Chi 12's fallback where
  the working does not fit. On any other chain it is placed by shape work's walk in strict doubles.
  A box is asked outward, and through a fallback each edge stays on its asked side (N7).
- **Nst 4.** Every loss of a walk comes back with the place, in order, each with its level and its
  grid. A `working_limit` loss among them gives the object `rounded_below_top`, which names the
  child page of that level.
- **Nst 5.** Worked, one level. A child page on the child grid, with ratios 1/50 and 1/50 and
  offsets 2,880,000 and 14,400,000 units, holds a rectangle whose offsets are 144,000,000,000 and
  72,000,000,000 child steps (1,000 mm and 500 mm). Its corner lands at 5,760,000 and 15,840,000
  units (40 mm and 110 mm), nothing lost. With a first offset of 180,000,000,000 it lands at
  6,480,000 (45 mm); with 180,000,000,001, at 6,480,000 again, lost -1/50,000.
- **Nst 6.** Worked, more levels. Each case of Chi 13 is built as a document and gives Chi 13's
  results, losses and causes, in order. For its "origins" case: a rectangle whose first offset is 7
  child steps, in a child page on the child grid with first ratio 1/3 and first offset 5 child
  steps, in a child page on the child grid with first ratio 5/4 and first offset -12 units, on a
  page. The corner's first coordinate lands at -12, lost -11/1,200, with one rounding.
- **Nst 7.** Where a fallback begins. With every level at ratios 1/50 on one grid, no point with its
  count and origins in a length's range falls back through 14 levels. With 15, the point
  9,007,199,254,740,991 under origins of the same size takes one at the add of the fourteenth
  origin.
- **Nst 8.** Depth. A rectangle at offsets 0 and 0 under 100,000 child pages, each with ratios 1/1
  and first offset 1 on one grid, lands at first coordinate 100,000, nothing lost, with no refusal.
  The chain of 300 levels of the Numbers brief's section 6, built as child pages and asked for in
  its outermost holder, gives 7 child steps with one rounding and nothing lost.

### 3.8 Rows, grids and kept placings (decisions 1, 9b, 10 and 13)

- **Tab 1.** A table with one frame or more is placed. With none it gets `text_without_frame`.
- **Tab 2.** Each cell that is not covered has its text asked with one room: as wide as its column,
  or as the columns of its block together, and as tall as the largest length. The cell's height is
  its last line's baseline, measured from the room's top.
- **Tab 3.** A row is as tall as its tallest cell that covers that row alone; the last row of a
  block is made taller, if need be, so that the block's rows together are as tall as its cell.
- **Tab 4.** Columns are set from the frame's left edge at their stored widths, and rows from its
  top, each below the last.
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
  radii (Six 6). It changes nothing.
- **Grd 2.** Down, from units to child steps, each number is times 1,000, exactly. A result out of
  range is Numbers' `child_step_range`, and nothing is handed back.
- **Grd 3.** Up, each number is rounded once to nearest, with the cause `grid_move`, and every loss
  is handed back beside its number: 1,500 child steps is 2 units, lost +1/2; 2,499 is 2, lost
  -499/1,000; -500 is -1, lost -1/2. A size that comes to nothing is Document's to refuse.
- **Grd 4.** Down and then up gives back the first numbers, nothing lost. Up and then down need not:
  1,500 comes back as 2,000 (X9).

- **Kep 1.** The kept placings are one value: for each question the present document builds, and for
  no other, that question and its placing. The caller hands it in and gets it back.
- **Kep 2.** Each call hands back three counts: questions built, questions asked of the engine, and
  passes. With two texts, no shown page number and no kept-clear box: a letter typed in one asks 1;
  a frame moved, turned or given to another page asks 0; a frame's size changed asks 1; a style
  changed that no item of either text answers to asks 0; a page added before both asks 0.
- **Kep 3.** After every kind of change Document has, the answer worked with the kept placings
  equals the answer worked with none (Gen 1; X8).

## 4. The four questions (A6), and one editing session (A7)

1. **What goes in the journal?** Nothing: placement work writes no record. A placing, a finding, a
   page's list and a walked place are rebuildable answers. The numbers of Grd 1 reach a record only
   inside the change the door carries, with the earlier values beside them (T6).
2. **Where does it round?** Nowhere itself. It asks Numbers in two places: a room's size or a
   kept-clear box's edge on the child grid, cause `room_size` (Qst 4, Clr 2); and a number moved up
   between grids, nearest, cause `grid_move` (Grd 3). Through the walk it meets the top rounding
   (`parent_grid`), a fallback's (`working_limit`) and shape work's box edges. Every loss is handed
   on. The engine rounds inside itself (S7).
3. **What shows before it settles?** Nothing of its own. An answer is worked whole and names its
   state; a round that did not end is handed out marked not settled. What the author sees meanwhile
   is the window's: the last answer, a mark, or its own quick answer (P3), never handed in.
4. **What does its cache depend on?** A kept placing depends on exactly its question: the text's
   paragraphs with every format's answer; each pointer's shown words; each inline object's width,
   height and drop; its rooms, in order, with their kept-clear boxes; and the faces, by fingerprint.
   It does not depend on where a frame sits when no box is in play, on another text's lines, on the
   camera, on the count of cores or on what was placed before. Nothing else is kept.

**A7.** The window is step 10, so "sees" is what it will show, and the words of a finding and the
counts are examples: the stand-in's own rule is the seam brief's. The document: an A4 page [3] of
30,240,000 by 42,768,000 units, and a frame [4] of 100 by 50 mm (14,400,000 by 7,200,000 units) at
20 mm and 20 mm, showing a linked text [5].

1. **Types into the frame.** Sees the lines fill it. After each change the door asks placement work,
   which builds one question with one room and gets back lines, all in that room. Held: the text, in
   Document; one kept placing, in the caller's hands.
2. **Types on until the text overflows.** Sees the frame full, a mark on it, and a line in the list
   of findings: "Text 5 does not fit its frames: 38 characters are not shown." (`text_overflows`.)
   Held: every character, in Document. No page or frame is made, and nothing is set below the frame.
3. **Draws a second frame [7], 60 by 50 mm, and links it after the first.** Sees the rest of the
   text in it, broken for its width, and the mark gone: one question, two rooms.
4. **Makes the first frame shorter, 100 by 30 mm.** Sees fewer lines in it and more in the second;
   if they no longer fit, the mark again, with new counts. One question is asked. Then drags the
   second frame across the page: sees it move with its lines, and nothing is asked (Qst 3).
5. **Places a child page [8] for a drawing: on the child grid, 5,000 by 2,500 mm of its own, at
   1:50, at 20 mm and 100 mm.** Sees a box of 100 by 50 mm on the sheet. Held: a size of
   720,000,000,000 by 360,000,000,000 child steps, ratios 1/50 and 1/50, and offsets 2,880,000 and
   14,400,000 units. Nothing is asked.
6. **Draws a rectangle [9] in the drawing at 1,000 mm and 500 mm.** Sees it at 40 mm and 110 mm on
   the sheet. Held: offsets 144,000,000,000 and 72,000,000,000 child steps (Nst 5).
7. **Drags it 250 mm to the right in the drawing.** While dragging, sees it follow the pointer: the
   window's own free doubles. On release the window rounds once to child steps (T4), and one change
   sets the first offset to 180,000,000,000. Sees it at 45 mm. Then nudges it by one child step: the
   corner still lands at 6,480,000 units, and the loss, -1/50,000 of a unit, is handed on. Sees
   nothing move at this zoom.
8. **Presses Undo twice.** Sees the rectangle back at 40 mm. Record puts the earlier values back,
   and every question equals the one before, so the engine is not asked.

## 5. The look-backs, written in (A5)

Each line gives the old facts used, the trap and the test that should catch it here; facts given in
a decision's reason are not repeated. Cards 1, 4, 5 and 6 say on their first line that a question is
not fully answered; each gap is carried below as "not found".

- **Card 1, L151.** In the old engine its own code chose the frame, the line heights and the stop at
  the foot; in the older system Typst did, on whole pages. Traps: lines kept together did not hold
  at a frame's end; a rule against lone lines was saved and fingerprinted and moved no line at any
  of 18 places tried (P8-617). Here: decision 2. Tests: Ans 1; Qst 7, which finds a format that is
  stored and read by no question.
- **L152.** A paragraph that crossed to a frame of another width was broken again only at a safe
  place; elsewhere the text stopped. The older system rounded a frame inward for Typst and judged
  the foot against the rectangle before that rounding. Here: decision 2; Qst 4, whose room is the
  one size used for the question and for every finding.
- **L153.** The old engine kept one number, the place of the first letter not landed; an empty last
  paragraph that did not fit had no letter of its own. Trap: lines over that stayed in the drawing
  (P8-454). Here: decisions 3 and 4; Ans 4. Tests: Ans 4 with an empty last paragraph; no line past
  the place is in a placing.
- **L154.** The older system refused a whole text for one frame too short; the old engine passed
  over such a frame and said nothing. Trap: a test that passed whether the text was refused or set.
  Here: Qst 1; 3.4; decision 15c. Tests: every finding is caused by a case that checks its name
  (X8); a frame too short between two that take text.
- **L155.** An older figure moved whole or refused its text; rows moved whole; a note's body took no
  room from its mark's frame. Here: decisions 10, 11 and 16. Tests: Tab 5 to Tab 7; a tall row that
  only a later frame holds; `footnote_apart_from_mark`.
- **Card 2, L156 and L157.** After one letter the old engine copied later frames only where the very
  same line began a frame; equal places alone were not proof. Letter outlines were filed under a
  font's name, not its file, and the fonts on the machine were listed once. Here: decisions 1 and
  13; Qst 9. Test: for each part of the question in turn, changing it alone changes the question and
  asks again, the list walked and not written by hand (X8).
- **L158 and L159.** A change count went back down on undo. The strongest old test drew 11 of 27
  kinds of action, on the old engine's simple placer only. Here: Gen 1 and decision 1c. Tests:
  section 6's check with kept placings and without; a change and its undo give the first questions
  and the first answer (X10).
- **L160.** A parent's shapes were lent at each read. A page added before a plain text composed it
  all again though no letter moved. Here: decision 6; Rep 1. Test: moving an object on a parent page
  changes the list of every page that shows it.
- **Card 3, L161 and L162.** Nobody made the map from headings to pages in any program: the round
  ran only on numbers a test made up. Nothing settled two lists together. Two faults were lists that
  read their own rows (P8-456, P8-471). Here: decision 5; the Document brief's Txt 9 refuses what
  contains itself. Tests: Shn 7; agreement first at pass 5; two texts that cite each other.
- **L163 and L164.** One count differed between two outputs: notes ran on from text to text on the
  page and began at 1 in the e-book. A contents list stayed old after any edit (P8-561). Here:
  decisions 5a and 5c; Qst 6, so every output takes a number from one answer of Document's. Test: a
  cited heading moves page, and the text that holds the reference is asked again and no other.
- **Card 4, L165 to L167.** One text was placed in pieces in many ways, none stored but the author's
  own page break. Set against Typst's own setting of a whole list, 4 of 8 frames held other lines.
  Two counts had no limit, and one asked for 378 GB and ended the program (P8-579). Here: decisions
  13 and 14; Gen 6; no count is taken from a caller. Test: section 6's worst-case inputs.
- **Card 5, L168 to L170.** Faults: a counter that began again at 0 matched an old check to a new
  edit; a count shared by a whole process turned a test red under 16 threads. The older server
  compared a quick answer with the full one to a hundredth of a point, and 97.802 against 97.803
  once counted as a difference. Here: decisions 12 and 14; Gen 2 keeps no shared state (X5); Gen 3
  names the state and keeps no counter; Gen 4 has no tolerance.
- **Card 6 and cards B and B2, L171 to L173.** The prototype's walk was a loop up each page's stored
  parent, with no guard in it and no depth refused. No combined map was kept: 39,609 walks for 200
  children. Going down, every child that held a point was given, all four edges counting as inside.
  Traps: the walk never checked that a point belonged to the page it started from (card B); rounding
  in the child first moved 3,586 of 13,000 places (card B2). Here: decisions 7 to 9; a walk takes an
  object by identity, and types keep grids apart. Tests: Nst 6, with a level-by-level control.
- **Card 7, L174.** One document was placed twice in both systems, never on a second machine. No
  test followed every kind of edit with a fresh placing, or took many edits back to the first
  placing. Trap: four cases that could not fail, found only when a review asked that a fresh placing
  really move. Here: section 6.
- **L175.** Rows used: P8-740, a refusal that passes answered like one that does not, so here an
  engine's refusal is kept under its question like any answer; P8-178 and P8-241, a placed page and
  a document's page both called by a number (Gen 3); P8-643, "older" taken for "wrong", where here
  only an unequal question asks again.

**Answered "not found", so not asked again.** Card 1: where an older too-wide word ends; a test
through Typst of a frame wholly off its page; an older table row taller than a page. Card 3: a real
document that failed to settle. Card 4: why one request stopped at 200 pages; why 4,096 letters.
Card 5: which shared state turned a second test red. Card 7: a second machine; any difference found
on opening in real use. Card 6: the four gaps of decision 9d, the only ones worth asking again.

## 6. Proofs this part owes

**Rules that apply at step 9:** X1 to X10 and X12; each case cites its rule and its statement. X11
does not apply: the part holds no double. The cases must fit the budgets of B3. Two engines serve
the tests: the stand-in, and a scripted engine where a case must fix the lines or the words.

**X7.** The worked numbers of Qst 4, Shn 7, Nst 5 to Nst 8, Tab 7 and Grd 3 are expected results.
The brief writer worked each with a script of exact fractions kept outside the repository. They have
had that one check; the case writer works them again.

**Kept against fresh (X8; Gen 1, Kep 3).** For every kind of change Document has, the list read from
Document's own and not written by hand: make the change, then work the answer with the kept placings
and with none. The two must be equal, value for value, findings and counts of passes included. A
case fails if its change moves nothing in the fresh answer when it should, so that no case passes by
doing nothing. The same is run again with the real engine at step 11.

**The nesting check at more than one level (decision 8a).** One level: Nst 5. Two, three and four
levels: every case of Chi 13, built as a document, with each refusal, direction, result, loss and
cause in order; the cases that step 1 followed by hand are here run through the walk itself. A
control worked level by level must differ somewhere. 300 levels and 100,000 levels: Nst 8. On a
chain that is not upright, at two and at three levels: a child page turned 30 degrees inside one at
1:50, its corner against shape work's own answer for the same chain. A stored state with a child
page that holds itself never becomes a document, so no case can hand one to placement work.

**X10, by repetition.** A frame moved 400 times and back: its lines' places on the page return, and
nothing is asked. 500 changes, each undone: the answer equals the first. A rectangle nested 300
levels deep in whole moves whose offsets cancel lands where it began. 1,000 numbers down a grid and
up again come back, nothing lost (Grd 4). Each has a single step checked beside it.

**X6: what a fault planter would plant,** at the least. Leave one part of the question out of the
comparison (decision 1). Move a line to the next room; drop a warning (Ans 1, Ans 2). Report
overflow with a count from another placing (3.4). Begin a round from the last answer; skip the check
of pass 5; leave a footnote's room out of the next pass (decision 5, Fnt 2). Show a hidden object
(Rep 1). Round at every level; keep only the last loss; fall back in the asked direction when a
scale still to come is below zero (Nst 3, Nst 4). Round a room's size outward (Qst 4). Cut a row
(Tab 5). Name the state a call ended in, not the one it read (Gen 3).

**Worst-case inputs:** a text of one empty paragraph; a list of 100,000 frames each too small for a
line; a text of 1,000,000 items in one frame; a table of 65,536 cells; a frame of the largest length
each way; ratios at the ends of N4's range; an empty document.

**Not provable until a later part exists:** that the seam's question and answer are as its draft has
them (step 8); under decision 7a, the walk's arithmetic and the allowance of a turned chain (step
7); what the author sees, that no quick answer is handed in, and the window's rounding on release
(step 10); kept against fresh with Typst on, and a second machine (step 11); that a save holds
nothing of a placing (step 3); whether an export goes on past a finding (step 13); P6, and that
pieces equal the whole (step 16). One check can be made now for step 16: the same call made twice at
once on two threads gives equal answers.

## 7. Left out on purpose

- **Making or removing a page or a frame for overflow** (decision 3), and a question that counts the
  frames the rest would fill. They come with the step that first offers "grow".
- **The early stop, synthetic dockets, the order of work and the count of cores** (decisions 13 and
  14). **Columns, and a length shared out** (decision 16b). **Kept-clear boxes for a frame that is
  scaled, turned or slanted** (Clr 2). **Keeping lines together at a frame's end:** no format
  exists.
- **Going down:** which child page or object lies at a point, and a page point carried into a child
  page. The window's (T4); the prototype built both queries and no run called them.
- **A generated list,** such as a contents list or an index, and **the numbering of footnotes,
  figures and tables.** Document stores no such list, and the numbering is Document's.
- **Drawing a child page's contents cut off or not** (decision 15a), paint, and **pictures on the
  finer grid, pixels, halving and deep zooms** (decisions 9c and 9d; step 12).
- **Saving a placing, or comparing one on opening** (the Record brief's decision 16). **Timings:**
  none from the old machine is trusted (B3, P5); counts of work are handed back instead (Kep 2).
