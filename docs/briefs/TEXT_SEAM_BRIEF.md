# The text seam, the stand-in engine and the trial: the brief for step 8

**Draft 2, 2026-12-10. Proposed; not ruled, except the cross-brief rulings it cites.** Step 8 is the
text seam, the stand-in engine and the real-engine trial: the one question placement work asks about
text and the one answer it gets back; a simple line breaker that must pass the same cases as the
real engine; and a trial of the seam against real Typst before the seam is fixed. The seam is built
twice by builders working apart (W1), from this text alone. Draft 1 was read beside its seven
neighbours (`docs/reviews/BRIEFS_CROSS_READ.md`: its C, T, N and S numbers), and the owner then
ruled twelve questions between them (`docs/briefs/BRIEFS_RULING_SHEET.md`: "question 4" and the
like). Each ruling is marked **ruled 2026-12-10** where it lands; whatever neither he nor the guide
has ruled is **proposed**. This draft has had no second opinion (W4) and no blind read, and nothing
is built before he rules.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`; W1 to W4 are the
roster's. L126 to L150 are the look-backs of `TEXT_SEAM_LOOKBACKS.md`, answered by text cards 1 to 6
in `docs/lessons/`; "gap 1" to "gap 9" are the gaps that list ends with; L161 to L164 are placement
card 3. "Blind read 8.1" is an item of `docs/reviews/GUIDE_BLIND_READ.md`; "triage 7.1" is in
`GUIDE_BLIND_READ_TRIAGE_STEPS_4_7.md`; "proposal gap 2" is gap 2 of `BLIND_PROPOSAL_GUIDE_GAPS.md`.
The Numbers brief is ruled. Its neighbours' are not, and were revised the same day from the same
rulings; each is cited with its brief's name, and a bare label such as Qst 4 is this brief's own
(C31). "The old engine" is the newer of the two old systems; "the older system" is the other.
Sections 1, 6 and 7 name Typst where a fact needs it; the statements of section 4 do not (S3).

**Words.** These are not in guide section 2 and would go there first (H10). **Glyph:** one drawn
form from a font; it may stand for several letters, and one letter may need several (triage 8.5).
**Face:** one font in a font file. **Room:** an upright rectangle, in one frame's own space, that
lines may be set in. **Kept-clear box:** a rectangle in a room's space that text keeps out of.
**Band:** the stretch of a room's width that one line may use. **Baseline:** the line that a line's
letters stand on. **Caret stop:** where a caret stands for one place in the text, on one line.
**Shown words:** the characters a text pointer shows at one moment. **Pointer's point:** where an
inline object's pointer falls in its line: on the line's baseline, at the caret stop of its place
(Roo 9). An inline object's two stored offsets are measured from it. **Rise:** how far a run is set
above the baseline. **Warning:** what an engine says, by a fixed name, about a line it has still
set. **Engine name:** an engine's fixed name and rules number. **Fixed break:** a place where a line
must end, in a paragraph whose line ends are fixed. **The trial** is always S10's trial of the real
engine, never a trial run.

## 1. Decisions for the owner

Every item is **proposed** unless it says **ruled**. Each gives the recommended answer, the reason,
and the other choice with its cost. Two open rulings hold up step 8 (guide section 24): open 6
(decisions 17 and 18) and open 8 (decision 19). Each gap and blind-read item is named in a heading.

1. **Who puts lines into frames (blind read 8.1; S1, S2).** Recommended: the engine, by one
   whole-number rule that every engine keeps (decision 9). The question holds one text and its rooms
   in order; the engine fills them in order and names each line's room. The distributor decides what
   the rooms are (which frames, their columns, less what a footnote takes), and asks again when an
   answer changes what it must hand in. Reason: Typst could take neither frames of unlike widths in
   one flow nor a width for each line (L134, L135), and the old engine ended by landing Typst's
   lines itself, behind the engine's edge. Other choice: one paragraph at one width, and placement
   work lands the lines. Cost: line heights, and where a paragraph may be taken up again at a new
   width, cross the seam, where the old engine refused (L150).
2. **One question for every text (blind read 2.2; L129).** Recommended: a linked text, a cell's text
   and a footnote's text are asked for alike: whole paragraphs of one text, and rooms. A caption is
   a paragraph like any other; a cell is a text with one tall room. Reason: Document gives all three
   one stored form (Document Txt 1). The old engine set cells by a second way in, and the same words
   could stand at different heights (L129, L142). Other choice: a question of its own for cells.
   Cost: that.
3. **Formats as answered, not styles, marks or roles (S1).** Recommended: the question gives the
   answer for each run format at every item and for each paragraph format, as Document works them
   out (Document Fmt 4). No style, format mark or role crosses the seam, and S1's words change.
   Reason: one cascade, in one part. In the older system 135 of 400 tried settings reached the
   fingerprint or the written source and not the page, and a heading's rank beat the size its author
   gave (L142; P8-449, P8-614). Other choice: S1 as written. Cost: each engine carries the cascade,
   and two engines can differ in it.
4. **What the question holds (S1).** Recommended: exactly 4.2, in five parts he may rule apart. (a)
   *The text:* whole paragraphs of one text, each with its identity, items and answered formats. (b)
   *Rooms,* with their kept-clear boxes (decision 5). (c) *Inline objects,* each with its width
   along the line and nothing more. **Ruled 2026-12-10** (question 8; C5): an object in a line is
   set by the two offsets Document stores, and there is no stored drop. So a question holds no
   height, offset or drop: no inline object moves a baseline, so no engine needs one, and what an
   engine is not handed it cannot apply a second time. Roo 9 fixes the point, the axes and the
   signs. (d) *Shown words:* a text pointer that shows a number or a value carries the characters it
   shows at that moment (proposal gap 2); an engine never works a number out. A footnote's number is
   Document's answer and comes in this way (**ruled 2026-12-10**, question 10). (e) *Faces*
   (decision 6). Nothing else: no page, page number, docket, other text, time or machine. Reason:
   what can change an answer must be in the question, or S4 is false; the old caches failed nine
   times on an input read and not in the key (L147). Other choices. For (c): the engine is handed
   both offsets and gives back the object's own origin; cost: two parts then know the offsets, and
   either may add them. For (d): the engine asks back; cost: it holds document state, against S4.
5. **What text keeps clear of (gap 1; T7, S10).** Recommended: a room carries kept-clear boxes.
   Placement work makes each from an object's outer box (T7), grown by a clearance the object stores
   (decision 23). Text keeps to one side: a line uses the widest free stretch. Reason: T7 already
   gives the seam a box. Neither old system flowed text round anything in a shipped path (L135;
   P8-424). Other choices: the object's outline; cost: curves in the seam. Text on both sides; cost:
   two bands a line and a rule for the reading order.
6. **Fonts (gap 4; S1, F3, G6).** Recommended, in four parts. (a) A face is named by the fingerprint
   of its file's bytes and its number in the file (L41). **Ruled 2026-12-10** (question 3): working
   a fingerprint is Record's operation. The seam and every engine take its 32 bytes as given, and
   work out and check none. The question lists its faces with their bytes, and each run names one of
   them, or none. (b) An engine never reads a font from the machine. (c) A run with no face, and a
   character its face lacks, are set as an empty box of a fixed width, with a warning, and the text
   goes on; no other family, weight or slant is ever put in. (d) Document gains the project's font
   list (decision 23). Reason: the old engine read the machine's fonts, so a saved placing could not
   always be shown elsewhere, and it set nothing after a missing font or letter. The older system
   let Typst search other fonts and its importers swap families: 707 of 707 stories in a census were
   set in a face they had not asked for, and Hindi came out wrong in silence (L140, L150; P8-174,
   P8-313). Other choices for (c): refuse; cost: the story vanishes for one letter. A substitute
   font; cost: lines up to 6 percent wider or narrower (L140).
7. **What the answer holds (S2; gap 3; blind read 8.5).** Recommended: exactly 4.4. (a) Lines, each
   with its room, range of text, baseline, band and how it ended. (b) Glyphs, each with its face,
   its number in that face, its size, its place across and down, and its range; "glyph" takes the
   place of "shape" for a drawn letter. (c) A caret stop for every place on every line. (d) Each
   inline object's pointer's point. (e) Where text was left over. (f) Warnings. (g) The engine name.
   All whole numbers. Reason: the old answers could not be drawn from. The older system's callers
   added advances to find a letter and took two columns for one line (L127; P8-451); the old engine
   set nothing from the line where it could not prove a caret stop between a letter and its accent
   (L143). Other choice for (c): advances, and callers divide. Cost: they disagree (L143).
8. **A glyph's outline is a second question (blind read 7.1).** Recommended: triage 7.1's choice
   (b). A face and a glyph number go in; the outline comes out as straight, quadratic and cubic
   pieces, in whole steps, with the count of steps to the em. No answer of decision 7 carries an
   outline. Reason: the older system drew every letter as an outline, and its PDF export had to put
   letters back (L144). Other choices: outlines in every answer, which grows them all; or the engine
   bakes text, against T5.
9. **Where lines stand, up and down (S7; L130, L131).** Recommended: by whole-number arithmetic that
   is part of the seam and the same in every engine. The first line in a room stands one leading
   below its top; each later line one leading lower, with the paragraphs' spaces between; a line
   fits while its baseline is at or above the room's bottom. No engine's own line height is used,
   and nothing up or down is rounded. Reason: the old engine's main path already stacked lines by
   its own rule; where one rounded step was set against Typst's running sum, the two drifted by up
   to 7 units in 14 lines, and 1 unit cost a line in each of two frames (L131). Cost: descenders
   pass the room's bottom; a tall letter or inline object moves nothing; and Typst's rule for a
   paragraph's lone first or last line is not used (L131), with none of our own at step 8. How it
   looks is his to judge on the trial page. Other choice: each line's rise and fall from its fonts.
   Cost: a rounding in every line's place, and engines that differ.
10. **The placer's one named rounding (S7; blind read 8.6).** Recommended, in six parts. (a) *What:*
    each glyph's place across, each caret stop, and a glyph's own shift up or down. Advances are
    added exactly along a line; each place is rounded once from the running sum, as a distance from
    the line's start, and the start is added after (N3). (b) *Direction:* nearest; only the half of
    a centred line's spare width goes down (Roo 8). (c) *How:* in the real engine, by the one
    rounding from a double that Numbers holds (G1), with the new cause `line_place` (decision 23;
    Cau 1). (d) *The loss* is not in the answer: each is at most half a unit and no rule asks for
    it; leaving it out is this brief's stated choice. (e) *"Placer" names* this last step only. It
    breaks no line, shapes no letter and has no line height of its own. (f) *What it adds,* which S7
    leaves unnamed: lines into rooms (decision 9), lines beside a kept-clear box, caret stops inside
    a joined glyph, inline objects' points, and what was left over. Reason: the old tree used the
    word for two things, and at the last commit neither set the text an author saw; the path that
    did rounded each of Typst's places to nearest and dropped the loss unsaid (L130). Rounding each
    width alone and adding left 5,321 of 6,196 letters a unit or more out (L132). Other choices: (b)
    down; cost: glyphs sit up to a unit early. (d) carry it; cost: nobody reads it.
11. **What "the same question, the same answer" binds (S4; blind read 8.2; gap 5).** Recommended, in
    four parts. (a) For one engine name, equal questions give equal answers, value for value: on any
    machine, in any build, on any count of threads, in any order. (b) An engine name is a fixed name
    and a rules number, such as `stand_in` 1. The real engine's number rises with any change to its
    rules, its pinned outside code or its pinned tables; a test at step 11 ties it to the lock file.
    It holds no name of outside code (S3). (c) An engine may keep a cache: keyed by the values
    asked, never by where a thing lies in memory; bounded; and unseen by any caller. (d) Of outside
    code inside an engine, F3 asks what can be proved from outside: a pinned version with a
    checksum, the strict crate's build settings, and answers that pass X11 and decision 12's table.
    F3 and S4 carry "(open 6)". Reason: a change to the old hyphenation table alone moved 4 line
    ends under an unchanged identity (L141). The old engine keyed kept work by its place in memory
    (L147). Other choice for (c): no cache in an engine. Cost: speed, measured at step 11 (P5).
12. **How that is proved on more than one machine (X8, X11; blind read 8.2).** Recommended: (a) each
    worked answer of the stand-in is saved whole, worked without its code and looked at by a person
    (X7); it holds no double, so the table proves any machine that runs it. (b) The trial saves its
    answers whole; they must be equal in two builds with different compiler settings (X11) and in
    three runs: fresh, repeated, and beside other questions on other threads. (c) They must be equal
    on each machine he names. Neither old system ever ran off Windows (L107). Until a second machine
    runs the table, "every machine" is not proved. Other choice: X11 alone. Cost: two builds on one
    machine prove one machine.
13. **The stand-in (gap 6; S8).** Recommended, in four parts. (a) Whole numbers only: no double, no
    font file read, no outside code. (b) Every letter is half its size wide; it joins "f" and "i"
    and gives an accent a glyph of its own, by fixed rules, so callers meet one glyph for two
    letters and two for one. (c) It is unlike the real engine on purpose. (d) From step 11 the
    shipped program hands the door the real engine only. Reason: the old engine kept a second real
    line breaker. It ended 6 of 369 lines elsewhere, and which of the two set a text depended on its
    marks (L131). Window tests run with Typst off proved a path no author used (L149). Cost: pages
    built at steps 9 and 10 change their lines at step 11. Other choice: widths read from the font.
    Cost: a font reader (H14), and two line breakers that nearly agree.
14. **What a seam case asserts (S8; blind read 8.6).** Recommended: three kinds, all in the seam's
    crate. (i) *Laws:* a checker takes any question and its answer and names every statement of 4.3
    and 4.4 that the answer breaks; each engine's test program runs it over one list of questions.
    (ii) *Worked answers,* whole, for the stand-in alone. (iii) *Named outcomes:* the refusal or
    warning a question must give in any engine. Reason: a simple breaker cannot give Typst's lines,
    as 8.6 says; but decision 9 makes everything up and down a law, and the laws are what placement
    work and the window lean on. Other choice: form only. Cost: no law is proved in either.
15. **When a layout will not settle (L137; L161 to L163).** In three parts: (a) and (b) are
    recommended, and (c) is ruled. (a) An engine answers in one pass. Nothing in a question can
    depend on its answer: an engine is given no page count and no way to ask where a thing landed.
    (b) If outside code in an engine says its own round did not end, or says anything the engine has
    no name for, the whole question is refused (`not_settled`, `engine_fault`); no answer goes back
    with a report dropped or only logged. (c) **Ruled 2026-12-10** (question 4; C33): the round
    across the seam, for a shown number or a footnote that moves its own line, is placement work's,
    and ends in this order. A settled answer wins, on the fifth pass too. If another pass is needed,
    the round stops before it asks a question already asked in it. Otherwise it stops after five
    passes. What counts as already asked when one pass asks several questions, and what a caller is
    handed at each stop, are the placement brief's (its decision on the round, 5). The seam offers
    what that needs and no more: one rule for when two questions are equal (Qst 7), and answers that
    are always finished, so that an answer says nothing of a round (Ans 9). Reason: Typst did report
    "did not converge within five attempts", once; the old code had fed it a count of its own pages,
    kept the fifth layout and said nothing (L137 as corrected; L163). The older round's outcome
    reached nobody (L161, L162; P8-310). Other choice for (b): keep the last layout and warn. Cost:
    that fault.
16. **Footnotes (gap 2; S10).** Recommended: an engine has no footnote. A footnote's text gets its
    own question (decision 2); its mark is a text pointer with shown words: the number Document
    answers, counted through a docket in reading order (**ruled 2026-12-10**, question 10; C18).
    Placement work makes the footnote's room, shortens the room above and asks again; the answer
    tells it which room each pointer landed in. Reason: the older system's note took no room from
    the frame above and stayed when its mark moved (L136; P8-559). Other choice: the engine places
    them. Cost: both engines must.
17. **Open ruling 6, first half: are the engine's lines saved?** Recommended, in three parts. (a)
    No: lines are rebuildable answers, never records, never read to build a document. This agrees
    with the Record brief's decision 16 (a) and (b). (b) A paragraph may state that its line ends
    are fixed: its lines then end only at the fixed breaks stored in it, at a break typed in the
    text and at its end. I13's importers store this, and a placing an author chose to keep is turned
    into it (the Record brief's decision on the engine's lines, 16c). (c) A fixed line too wide in
    the engine's own measure is set past its band's end with a warning that says by how much; one
    too narrow ends short (gap 7). It is never squeezed, stretched, broken again or refused. Reason:
    the old engine carried a source's spacing as marks Typst had no setting for, and any one took
    the whole text away to a second line breaker (L138, L150). Cost: fixed breaks keep where lines
    end, not where each letter stands; that is less than the old "keep recorded placement" (L132),
    and the Record brief's 16(c) promises no more. If he rules the other way on (a), no statement of
    section 4 changes: Record then holds an answer as Ans 1 to Ans 9 give it, and the placement
    brief's decision on what is stored (1) is redrafted. After a change of engine or fonts a fixed
    paragraph may overrun until its author frees it. Other choices: (a) lines as records; cost:
    every change of engine changes the save's form. (c) squeeze; cost: those marks.
18. **Open ruling 6, second half: is Typst used as it is?** Recommended: as released, pinned, never
    changed to work in units, and called only by its public way in if the trial shows that is
    enough. Reason: against exact sums, its places were 1 unit out at 12 of 22,591 glyphs (L131).
    Below the public way in, the old engine met a 16-bit count: a run over 65,535 bytes was refused
    or cut (L141). Cost: fit is judged in doubles, with Typst's own allowance of 1/25 of a unit
    (L131), so the real engine must keep Roo 7 by means of its own, which the trial must show. Other
    choice: a changed copy. Cost: a fork to carry for ever.
19. **Open ruling 8, as it bears on step 8.** Recommended: nothing written in any language crosses
    the seam. Every character is set as itself; no item, field or setting is read as markup or
    source. An equation reaches an engine as an inline object with a width, whatever made its
    rendition. So step 8 does not wait on open 8, and however he rules it the seam stands. Reason:
    the older system wrote the author's words out as source; where its escaping failed, words
    vanished or the document was refused (P8-444). Cost: an engine that sets mathematics well is not
    asked to. Other choice: an item that carries source. Cost: S3 breaks in every saved document
    that holds one.
20. **The trial (S10; gap 9).** Recommended, in four parts. (a) *The page* holds what S10 lists and
    what the gaps add: two rooms of unlike width with a paragraph running from one into the other;
    an inline object whose own origin lies above the baseline; a caption in its own frame; a
    footnote and its mark; a figure turned by 30 degrees whose kept-clear box shortens some lines; a
    pointer that shows a page number; a justified paragraph with an added hyphen; a joined glyph; a
    letter with a separate accent; a character the face lacks; a paragraph with fixed line ends, one
    line too wide; and text left over. (b) *What it must show* is Tri 3. (c) *Who judges:* the
    seam's checker, by rule; a reviewer from the other model family, who reads the report against
    this brief; and the owner, who looks at the drawn page (X7) and alone rules that the seam is
    fixed. (d) *Order:* the plan fixes the interface; both builds of the seam start; the trial runs
    against the builder's seam; he rules. A change after that goes back through this brief and both
    builds, and needs his ruling. The stand-in is built once. Reason: the old engine's text round a
    shape never showed its own target page (L135). Other choice for (d): the trial before either
    build. Cost: a trial written against types nobody has built.
21. **Outside code and the gates at step 8 (gap 8; H14, B3; blind read 8.3, 8.4).** Recommended: (a)
    Typst, and all it pulls in, needs his ruling under H14, pinned by the one lock file, and ruled
    together with the script host's pinned runtime (T24); the trial's report lists it, its licences
    and any crate present in two versions. (b) The measurer times Quick, Full and Deep with the
    engine's crate in the workspace, and new budgets are ruled before step 8 is merged. (c) B2 gains
    "except as S9 says". Reason: the older system read Typst's version from a lock file that need
    not have been the one used (L141; P8-138). Other choice for (a): a workspace apart for the
    trial. Cost: the gate never sees what step 11 brings in.
22. **Small defaults he can let stand.** Each can be widened later without stranding a document;
    each is one named number in one place.

    | Thing | Default | Where it comes from |
    |---|---|---|
    | Faces in one question | 0 to 4,096 | A choice |
    | Rooms in one question | 0 to 65,536 | A choice |
    | Kept-clear boxes in one room | 0 to 256 | A choice |
    | The shown words of one pointer | 0 to 4,000 characters | A text value (Document Obj 12) |
    | A tab's step | 1,828,800 units, which is 36 points | The old engine (L133) |
    | The narrowest band a line may use | One leading of its paragraph | A choice |
    | A glyph's number | 0 to 65,535 | Font files (L127) |

    The placement brief hands in a room's first 256 boxes and says which frame lost the rest. A text
    listed in more than 65,536 frames is refused whole by the maker, and the author is told.
23. **What step 8 adds to parts already briefed.** Section 10 allows it ("extended by any later step
    that names something it holds"). *Numbers.* **Ruled 2026-12-10** (questions 11 and 12): the
    cause `line_place` and the equal sharing of a length are ruled with this brief and built with
    step 8, and nothing is added to Numbers before. Proposed: what the cause means and which cause
    wins where it meets each of the other ten (Cau 1, Cau 2); the sharing keeps the contract of the
    Numbers brief's section 7. *Document* (not ruled; each needs his word, as it changes what is
    saved): (a) on an object, whether text keeps clear of it, and a clearance, a length not below
    zero; (b) the project's font list: a family name, a weight and a slant give an asset and a
    number, matched exactly; (c) a paragraph format "line ends, free or fixed", and a text pointer
    that is a fixed break; (d) a run format "rise". None strands a document: one saved before step 8
    then states a rise of 0, line ends free, nothing kept clear and an empty font list. Other
    choice: a brief of their own. Cost: the trial page waits for it.
24. **Guide wording that would follow.** The brief writer may not edit the guide. Section 2: the
    words above; "placer" as decision 10 (e) has it; "distributor" as decision 1 has it. Section 5:
    F2 and F3 (decisions 11d, 18). Section 9: the seam's row gains "the outline question and the
    checker". Section 11: S1 (decisions 3 to 6; "each with its size" becomes "each with its width
    along the line"), S2 (7; "and any warning"), S4 (11), S7 (9, 10), S8 (14), S10 (20), and a rule
    for decision 15. Section 21: B2 (21c). Section 24: open 6 and open 8.

### The ruling table

| # | Question | Recommended | The other choice |
|---|---|---|---|
| 1 | Who puts lines into frames | The engine, by one rule | Placement work lands them |
| 2 | One question for every text | Yes: linked, cell and footnote | A second one for cells |
| 3 | Styles in the question | No: answered formats only | Styles, marks and roles |
| 4 | What the question holds | The list of 4.2, in five parts | The engine asks back |
| 5 | What text keeps clear of | Outer boxes, one side | Outlines; both sides |
| 6 | Fonts | Bytes in the save; a box, never a swap | Refuse; or a substitute font |
| 7 | What the answer holds | The list of 4.4, with caret stops | Advances; callers divide |
| 8 | A glyph's outline | A second question | In every answer; or baked |
| 9 | Lines up and down | Whole numbers, from the leading | Rise and fall from fonts |
| 10 | The placer's rounding | Each place once, nearest, loss left out | Down; carry the loss |
| 11 | What S4 binds | One engine name, everywhere | No cache in an engine |
| 12 | Proof across machines | A saved table, on machines he names | X11 alone |
| 13 | The stand-in | Whole numbers, unlike, tests only | Widths from the font |
| 14 | What a seam case asserts | Laws, worked answers, named outcomes | Form only |
| 15 | A layout that will not settle | A refusal; the round is ruled | Keep the last and warn |
| 16 | Footnotes | Placement work's; none in the engine | The engine places them |
| 17 | Open 6: lines saved? | No; fixed line ends; an overrun warns | Lines as records; squeeze |
| 18 | Open 6: Typst as it is? | Yes, released and pinned | A changed copy |
| 19 | Open 8 at step 8 | No source of any kind crosses the seam | An item that carries source |
| 20 | The trial | The page of 20a; he judges it | The trial before the builds |
| 21 | Outside code and budgets | Ruled under H14; budgets timed again | A workspace apart |
| 22 | Small defaults | The table | Other numbers |
| 23 | Additions to Numbers, Document | Two, as ruled; four, as listed | A brief of their own |
| 24 | Guide wording | A pointer | None |

**Only he can answer:** 9 (how a page should look), 12 (which machines), 13d (what ships), 17 and 18
(open 6), 19 (open 8), 20c (he is the judge), 21 (H14 and the budgets), 22 and 23 (what is published
and saved). Ruled already are 4(c), 15(c), the two additions to Numbers in 23, the fingerprint in
6(a) and the footnote's number in 16. The rest are recommendations a second opinion can test before
he rules; 1, 3, 7 and 10 change words of the guide that are his.

## 2. What step 8 holds, and what it does not

**The text seam** (its own crate; uses Numbers and Document; whole numbers; built twice, W1): the
question and the answer of 4.2 to 4.4, with their checked makers; the outline question; the
refusals, with their sentences, and the warnings; the checker; and the seam's test cases (section
9's row; S1, S2, S8). **The stand-in engine** (its own crate; uses Numbers, Document and the seam;
built once): the line breaker of 4.7 (S8). **The trial** (the text engine's crate, begun here and
holding only the trial, as step 8 says): the page of decision 20 and its report (S10).

**Not in this step, and why:**

- The real text engine: Typst, line breaking and the placer (step 11; S7). Step 8 fixes what it must
  answer.
- Placement work: which frames a text runs through, the rooms and kept-clear boxes it makes from
  them, footnotes' rooms, table rows, the round over shown numbers, child pages and frames on the
  child grid (step 9). Section 9 says placement work "never names an engine".
- Drawing, the caret, the selection and the quick answer (step 10; F4, P3). The door hands an engine
  in (door Beg 3, the engine as a starting part) and never learns which.
- Exporters and importers (steps 12 and 13). Baking text into outlines is shape work's (T5).
- No record, no save and nothing the journal reads (S4; decision 17).

## 3. Where this brief meets its neighbours, none of them ruled but Numbers

- *Document.* Places, items, text pointers and identities are Document Txt 1 to Txt 10; formats and
  their answers Document Fmt 1 to Fmt 4; a frame's own space its decision 3 (first axis to the
  right, second axis down); an inline object's two offsets its decision 36(c) and Document Six 7.
  If its ruled brief changes these, 4.2 changes. Its decision 45 lists the four fields of decision
  23 here as step 8's to add. Document supplies the shown text under its ruled decision 47.
- *Record.* Its decision on the engine's lines (16) and decision 17 here are one ruling (open 6;
  T11). Its 16(c) keeps where lines end and not where each letter stands, as decision 17 does. It
  works every fingerprint, and reads an asset's bytes by fingerprint (Record Ast 2).
- *The door* (draft 3; its decisions 32 and 33 and Table 4.14; C15, C35, C39). This brief states
  what the door gains at step 8. (1) The engine it is handed (door Beg 3). (2) The outline question
  of 4.5, which the door asks of that engine for shape work when text is baked (door Ltr 4, shape
  work Bak 7). A caller's read of it comes with its first caller, whoever draws, at step 10. (3)
  Three values of the published line `part`: `text-seam`, `stand-in-engine` and `text-engine` (Ref
  3). (4) No new word for what is in the way: `field` is there from step 6 (package Dor 4), and a
  face is named by its `fingerprint`. (5) The XHTML writer's row (the door's Table 4.14): for a
  fixed break nothing is written, and it is reported as `fixed_break_not_written`, since where a
  line ends is how a page looks (door Xht 7). Placings and kept answers are the placement brief's
  to state, and outer boxes the shape work brief's. *Needed of the door:* from step 9 it reads each
  face's bytes from Record and hands them to placement work. At step 8 the trial holds its faces
  and their fingerprints in its test data.
- *Placement work* makes every question but the trial's, adds an inline object's offsets (Roo 9),
  runs the round (15c) and reads the kept answers. *Shape work* (draft 3) gives it each outer box.

## 4. The behaviour

Statements are numbered so a case can cite them. Type and operation names are the planner's; the
fixed names of refusals, warnings and line ends are published and are given here.

### 4.1 Every engine

- **Gen 1.** A question is answered whole or refused whole (R10). An engine never hands back part of
  an answer, and never stops a text because of one item: such trouble is a warning on a line that is
  still set (Ans 9).
- **Gen 2.** An engine holds no document and writes no record. It reads no clock, no file, no font
  of the machine and no setting of the machine or its user (S4, S5).
- **Gen 3.** For one engine name, equal questions give equal answers, value for value, in any order
  of asking, on any count of threads, warm or cold (S4; decision 11).
- **Gen 4.** Every number in a question or an answer is a whole number of one of Numbers' types. No
  double crosses the seam, and the seam and the stand-in hold none (G1, F1, H3).
- **Gen 5.** Nothing panics, wraps round or stops at a limit unsaid (H7). A value at its limit is
  taken; one past it is refused (`limit_passed`), naming the limit.
- **Gen 6.** No name of outside code appears in the seam's crate, in the stand-in's, or in anything
  an engine hands back, the detail of Ref 2 aside (S3).
- **Gen 7.** A question and an answer are plain values. They compare for being equal, and a question
  is made only by a checked maker (standard section 4).
- **Gen 8.** Every distance is a length in units, in one frame's own space: across along the first
  axis and down along the second. A frame's six, its page and its child page are not in a question;
  placement work applies them afterwards (S6).

### 4.2 The question (decisions 2 to 6)

| Part | Holds |
|---|---|
| Faces | A list, none twice: fingerprint (32 bytes), number in the file from 0, the bytes |
| Paragraphs | One or more, in the text's order: identity, items, and both sorts of format |
| Rooms | In order: the frame's identity, a rectangle, and its kept-clear boxes |

- **Qst 1.** An item is one of five: a character, which is any Unicode scalar value Document allows
  in a paragraph; an inline object, with its identity and its width along the line, a length not
  below zero; shown words, with the pointer's identity and 0 to 4,000 characters, each one that
  Document allows in a paragraph and neither a tab nor U+2028; a fixed break, with the pointer's
  identity; or a bare place, which draws nothing. Items are numbered as Document numbers them, so a
  place in a question is a place in the document.
- **Qst 2.** Run formats cover every item exactly once, as runs in order. A run gives: one face of
  the list, or none; a size, a length above zero; a rise, a length, where above zero is upward; and
  a language tag. Weight and slant are not in a question: they chose the face.
- **Qst 3.** Paragraph formats: alignment (start, end, centre or justified); leading, above zero;
  start and end indent, not below zero; first-line indent, any length; space before and after, not
  below zero; hyphenation, on or off; line ends, free or fixed.
- **Qst 4.** A room names its frame and gives a rectangle in that frame's own space: left, top, and
  a width and a height above zero. A kept-clear box is a rectangle in the same space, with a width
  and a height not below zero, and may reach past the room. Every far edge is a length too. Two
  rooms may name one frame, as columns do. A question with no room is allowed, and all its text is
  then left over.
- **Qst 5.** A question that breaks Qst 1 to Qst 4 or a limit of decision 22 is not made: its maker
  refuses by one of the five names of 4.6, and no engine ever sees it.
- **Qst 6.** A question has no field for a style, a format mark, a role, a page, a page number, a
  docket, another text, a time or a machine (decisions 3 and 4).
- **Qst 7.** Two questions are equal when every part of 4.2 is equal, value for value and in the
  same order, with one exception: the bytes of a face are carried and not compared, and its
  fingerprint and number stand for them. Nothing else counts: not the engine, the time or what was
  asked before. No maker or engine checks bytes against a fingerprint; whoever hands them in does.

### 4.3 Where lines stand (decisions 1, 5 and 9)

Write L for the leading of a line's paragraph, T for a room's top and H for its height.

- **Roo 1.** Lines are set in the order of the text, and rooms are used in the question's order. No
  line is in an earlier room than the line before it.
- **Roo 2.** The first line in a room has its baseline at T + L. A later line in the same room has
  its baseline one L, its own paragraph's, below the line before, lower by the space after of a
  paragraph that the line before ended, and lower by the space before of a paragraph that this line
  begins. Space before is left out for the first line in a room.
- **Roo 3.** A line fits its room when its baseline is not below T + H. A baseline exactly on T + H
  fits; one unit lower does not, and neither does one that would be past a length's range.
- **Roo 4.** A line that does not fit is tried as the first line of the next room, and so on. A room
  it cannot fit gets no line from it. When no room is left, the text is left over from that line's
  first place (Ans 8), and nothing after it is set.
- **Roo 5.** A line's strip runs from its baseline less L down to its baseline. A kept-clear box is
  in the way when its top is above the baseline and its bottom is below the strip's top; one that
  only touches is not. The line's free stretches are the room's width less the boxes in the way. Its
  band is the widest stretch, and of two equally wide the one further toward the start. A stretch
  narrower than L is not used. If none is left, the baseline moves down by L, and Roo 3 to Roo 5 are
  tried again.
- **Roo 6.** The band is then narrowed by the start indent, by the first-line indent on a
  paragraph's first line, and by the end indent. If that would leave less than L, or would begin
  before the stretch does, the indents are left out for that line, and the line carries
  `indents_dropped`.
- **Roo 7.** Every caret stop and every glyph's place across lies from the band's start to the
  band's end, unless the line carries `overrun`, which gives in units how far its last stop lies
  past the end. `overrun` arises only where one item alone is wider than the band, or where the
  paragraph's line ends are fixed.
- **Roo 8.** A line set to the start begins at its band's start. Set to the end, its last caret stop
  is exactly the band's end. Centred, it begins at the band's start plus half of what is spare,
  rounded down, with the cause `line_place`. What is spare is the band's width less the whole units
  from the line's start to its last caret stop. In a justified paragraph, a line that ends
  `paragraph_end` or `text_break`, or holds no space before its last word, is set to the start; any
  other ends exactly on the band's end. A line with `overrun` is set to the start.
- **Roo 9.** An inline object takes its width along the line as a glyph takes its advance, and it
  never moves a baseline. Its pointer's point is on the line's baseline, at the caret stop of the
  place just before it; its run's rise does not move that point. The answer gives the point as it
  is. The object's two stored offsets (Document Six 7) run from that point to the origin of the
  object's own space: the first along the first axis, above zero toward the line's end; the second
  along the second axis, above zero **down**, so a second offset below zero sets the origin above
  the baseline. No engine is handed an offset or adds one. Placement work adds each once, after the
  answer (placement Nst 2, an object in a line). Worked in Sta 9. **Ruled 2026-12-10** (question 8):
  set by those offsets, with no stored drop. Proposed: the rest.
- **Roo 10.** A tab moves the pen to the next multiple of 1,828,800 units, counted from the room's
  left edge, that lies past the pen. If that is past the band's end, the line ends at the tab, as at
  a space.
- **Roo 11.** A paragraph with no item has one line, from place 0 to place 0, with one caret stop,
  where its first glyph would stand.
- **Roo 12.** In a paragraph whose line ends are fixed, a line ends only at a fixed break, at U+2028
  or at the paragraph's end. In a free paragraph a fixed break draws nothing and ends nothing.

### 4.4 The answer (decision 7)

- **Ans 1.** An answer holds the engine name; the lines, in the order of the text; and where the
  text was left over, or nothing.
- **Ans 2.** A line holds: the number of its room in the question; its paragraph's identity and two
  places, its start and its end; its baseline; its band's start and end; how it ended; its drawn
  things, in the order drawn; its caret stops; and its warnings.
- **Ans 3.** The lines of a paragraph follow on. The first starts at place 0, each next one starts
  where the one before ended, and, unless text is left over, the last ends at the paragraph's last
  place. So every item that is set belongs to exactly one line (X8).
- **Ans 4.** A line ended in one of six ways: `paragraph_end`; `text_break`, at U+2028;
  `fixed_break`; `at_space`, where its last items are the spaces or the tab it was broken at;
  `hyphen_added`; or `cut`, inside a word with nothing added. An engine ends a line inside a word
  only with hyphenation on, or at a soft hyphen U+00AD, or, as a `cut`, where the word alone is
  wider than the band.
- **Ans 5.** A drawn thing is a glyph or an inline object. A glyph holds: its face, as a number in
  the question's list, or none for an empty box; its number in that face; its size; its place across
  and down, which is where the pen stood, moved by the glyph's own shift and by the run's rise; and
  the range of places it stands for, inside its line's range. An inline object holds its identity
  and its pointer's point (Roo 9).
- **Ans 6.** One glyph may stand for several items (a joined glyph). Several glyphs may stand for
  one same range (a letter and its accent; the words a pointer shows). A hyphen an engine added has
  an empty range, at the line's end. Two ranges on one line are equal or apart, never partly over
  each other. Selecting, copying and reading aloud go by ranges and stops, and take their characters
  from the document, never from glyphs (S2).
- **Ans 7.** A line from place p to place q has q - p + 1 caret stops, one for each place in order.
  A stop is a distance across, and a yes or no: may a caret stand here. It is no only inside a group
  of items the engine will not divide, such as a letter and its accent; such a stop lies at the
  group's start. Inside a joined glyph that stands for n characters, the stops cut the whole units
  between the stops at its two ends into n equal whole shares, the units left over going one each to
  the earliest: 5 units over 2 letters are 3 and 2. The first stop is the line's start and the last
  is where its pen ended. A space or a tab that a line was broken at has no width.
- **Ans 8.** Left over is a paragraph's identity and a place: the start of the first line that found
  no room. Every line before it is in the answer, and nothing from it on. It is not a refusal and
  not a warning (L146).
- **Ans 9.** A warning is a fixed name on a line, with what it names (4.6). The line is set. An
  answer holds nothing else: no double, no advance, no outline, no font's name, no word of outside
  code, no time, and no mark that says it is settled or not: an answer handed back is finished, for
  its own question (decision 15c).

### 4.5 The outline question (decision 8)

- **Out 1.** A face with its bytes and a glyph number go in. What comes out is a count of steps to
  the em, at least 1, and the glyph's closed contours. A contour is a start point and its pieces:
  straight, quadratic or cubic. A point is two whole numbers of steps, across and down from the
  glyph's place. A glyph that draws nothing has no contour.
- **Out 2.** The caller scales: one step is the glyph's size divided by the steps to the em. A
  rounding there is the caller's own (T5 for baking; free doubles for drawing, F4).
- **Out 3.** Refused: bytes that are no font the engine can read (`face_unreadable`); a number the
  face does not hold (`glyph_not_in_face`). An empty box has no outline question.

### 4.6 Refusals and warnings

| Name | Refused by | Cause | In the way |
|---|---|---|---|
| `face_not_listed` | The maker | A run names a face not in the question's list | The paragraph |
| `runs_do_not_cover` | The maker | The runs leave an item out, or cover one twice | The paragraph |
| `value_not_allowed` | The maker | A value outside Qst 1 to Qst 4 | The field |
| `given_twice` | The maker | An identity or a face appears twice | The thing; the fingerprint |
| `limit_passed` | The maker | A count past decision 22 | The limit |
| `face_unreadable` | An engine | A face's bytes are no font it can read | Its fingerprint |
| `glyph_not_in_face` | An engine | The outline of a glyph number the face lacks | Its fingerprint |
| `not_settled` | An engine | Outside code said that its own round did not end | Nothing |
| `engine_fault` | An engine | Outside code failed, panicked, or said something new | Nothing |
| `working_fault` | Any of them | A branch no input can reach was reached | Nothing |

| Warning | On a line that | Carries |
|---|---|---|
| `overrun` | Passes its band's end (Roo 7) | The distance, in units |
| `no_glyph` | Holds a character its face lacks, set as an empty box | The place |
| `no_face` | Holds a run with no face, set as empty boxes | The first such place |
| `indents_dropped` | Had no room for its indents (Roo 6) | Nothing |

- **Ref 1.** No two causes share a name. The names are published (standard sections 6, 9). Where two
  causes hold, the one higher in the table is named, and of two things in the way the one that comes
  first in the question.
- **Ref 2.** `engine_fault` covers a failure, a panic caught at the engine's edge, and any report
  from outside code that the engine has no name for. No such report is dropped. Beside it, and
  beside `not_settled`, go the outside code's own words, as a detail for a log: no part of the
  refusal, never shown, and not compared.
- **Ref 3.** **Ruled 2026-12-10** (questions 5 and 6; C3, C8): a refusal carries four things, which
  are the part, the fixed name, what is in the way, and one sentence made by the owning part; the
  first three are fields a script can act on. Proposed: for every name in the table but the last the
  part is the text seam, whichever engine refuses, because the seam's crate owns those names and
  makes their sentences. So engines that refuse a question alike hand back equal refusals (S8).
- **Ref 4.** `working_fault` is the one name in every part for a branch no input can reach (**ruled
  2026-12-10**, question 5). Its part is the crate that reached it: the text seam, the stand-in
  engine or the text engine. No made-up value is handed back in its place.
- **Ref 5.** An empty box is as wide as half its run's size, in every engine.
- **Ref 6.** The sentences, in the table's order, proposed until he writes them: "This paragraph
  names a font that was not handed in." "The formats of this paragraph do not cover its characters
  once each." "This value is outside what a question about text may hold." "The same thing was
  handed in twice." "This is more than one question about text may hold." "This font file cannot be
  read." "The font does not hold this glyph." "The text engine's own working did not come to rest."
  "The text engine failed on this text." "Verity reached a point it should never reach." A warning
  has no sentence: how it is worded is the window's (step 10).

### 4.7 The stand-in (decision 13)

- **Sta 1.** Its engine name is `stand_in`, rules number 1. It never looks at a face's bytes and
  never gives `face_unreadable`, `not_settled` or `engine_fault`.
- **Sta 2.** Advances, where s is the run's size. A character: s / 2. "f" then "i" in one run: one
  glyph for both, s. A combining mark, U+0300 to U+036F, after a character of its run: a glyph of
  its own with the same range as that character's, 0; the two items are one group that is not
  divided. Each character of shown words: s / 2, all with the pointer's one-item range. An inline
  object: its width. U+2028, an unused U+00AD, a fixed break, a bare place: no glyph, 0. U+FFFD is
  the one character its faces lack: `no_glyph` (Ref 5).
- **Sta 3.** Advances are added exactly along the line, in halves of a unit. A place is that sum
  rounded to nearest, with the cause `line_place`, and then added to the line's start (N3). At a
  size of 11 the first three places are 0, 6 and 11.
- **Sta 4.** A glyph's number is its character's scalar value where that is below 65,536, and 0
  otherwise; the joined glyph is 64,257; an added hyphen is 45. A glyph's place down is the baseline
  less the rise. An accent has its letter's place.
- **Sta 5.** It fills each line as far as it can. A line may end after a run of spaces, after a tab
  (Roo 10), at U+2028 or at a fixed break, and the last such end whose pen fits the band is taken.
  If none fits and hyphenation is on, the line ends inside the word at the last place that leaves 2
  characters before it and 2 after and fits with a hyphen of s / 2 added; a soft hyphen is such a
  place with hyphenation on or off. If that fails too, the word is cut after the last item that
  fits, and at least one item is taken; one item alone that does not fit gives `overrun`.
- **Sta 6.** Justifying shares what is spare equally among the line's spaces that are not at its
  end, in whole units, the earliest taking the units left over (Numbers' equal shares).
- **Sta 7.** Its outline for any glyph is 1,000 steps to the em and one rectangle, from 50 to 450
  steps across and from 0 to 700 steps above the glyph's place.
- **Sta 8.** Worked (X7). One paragraph P, the eight items "ab cd ef", size 11, leading 20, set to
  the start, no indents or spaces, one room at 0, 0, 30 wide and 45 high, no boxes. Line 1: room 0,
  places 0 to 6, baseline 20, band 0 to 30, ended `at_space`; glyphs 97 at 0, 98 at 6, 32 at 11, 99
  at 17, 100 at 22 and 32 at 28, each 20 down; stops 0, 6, 11, 17, 22, 28 and 28. Line 2: places 6
  to 8, baseline 40, ended `paragraph_end`; glyphs 101 at 0 and 102 at 6; stops 0, 6 and 11. Nothing
  is left over. With the room 40 high the answer is the same. With the room 39 high, line 2 is not
  set and text is left over at P, place 6.
- **Sta 9.** Worked: an inline object. The numbers are those of Document Six 7, and the placement
  brief runs the same case (its Nst 2, an object in a line). Fourteen paragraphs with no item, then
  one of 22 items: twenty letters "a", an inline object of width 2,032,000, and "b". Size 508,000,
  leading 1,016,000, set to the start, no indents or spaces; one room at 0, 0, 10,160,000 wide and
  16,256,000 high. The last line has its baseline at 15,240,000. Its letters "a" are 254,000 apart
  from 0; the object's pointer's point is at 5,080,000 and 15,240,000; "b" is at 7,112,000, and the
  last stop at 7,366,000. The object is a rectangle of 2,032,000 by 1,016,000, not turned, with
  stored offsets 50,800 and -711,200. Placement work adds each once: its origin, the top left
  corner, is at 5,130,800 and 14,528,800, above the baseline, and its bottom edge at 15,544,800,
  below it. A sign turned round gives a top of 15,951,200; offsets added twice give 5,181,600 and
  13,817,600. The first offset moved the object and no letter.

### 4.8 The seam's test cases (decision 14; S8)

- **Cas 1.** The seam's crate holds the checker, the named list of case questions, the named outcome
  each must give, and the stand-in's worked answers, marked as the stand-in's alone.
- **Cas 2.** The checker takes a question and an answer and names every one of Roo 1 to Roo 12 and
  Ans 1 to Ans 9 that the answer breaks. It uses no engine. It cannot judge Gen 2 and Gen 3, which
  take two askings (Cas 3), nor that a `cut` or an `overrun` was needed, which takes an engine's own
  widths.
- **Cas 3.** Each engine's own test program asks every case twice, and all cases again in another
  order and on several threads, compares the answers for being equal, runs the checker on each, and
  compares the named outcome (S8, S9).
- **Cas 4.** The checker is itself proved: for each statement it judges there is a made answer that
  breaks that statement alone, and the checker must name it and no other (X6).
- **Cas 5.** The cases, by group. Each case cites its statements (X4).

| Group | Cases |
|---|---|
| Lines and rooms | No item; Sta 8, its variants; a short room; unlike widths; no room; a cell |
| Spaces | Space before at a room's top; space after one paragraph and before the next |
| Kept-clear boxes | Each side; across; equal stretches; a stretch under L; one that touches |
| Indents | Start; end; a first line hung outward; `indents_dropped` |
| Alignment | End; centre, rounded down; justified; its last line; a line of one word |
| Wide things | A word wider than the band (`cut`); one item wider (`overrun`, its distance) |
| Hyphens | A hyphen added, with its empty range; a soft hyphen used and unused |
| Glyphs and stops | A joined glyph; an accent; shown words; two sizes; a rise; 240 letters |
| Inline objects | Sta 9; in a run with a rise; of no width; wider than the band; two on a line |
| Fixed line ends | Ends only at fixed breaks; one line too wide; a free paragraph with breaks |
| Other items | A tab before and past the band's end; U+2028; a bare place |
| Boxes | A run with no face; U+FFFD |
| Pure function | The same question twice; in another order; between others; other bytes of a face |
| Makers | Each refusal of Qst 5; each limit at its edge and one past it; two causes at once |
| Outline | The stand-in's rectangle; a glyph number the face lacks (real engine only) |

### 4.9 The trial (decision 20; S10)

- **Tri 1.** The trial is the text engine's crate's test program; the crate promises nothing beyond
  the trial's page until step 11.
- **Tri 2.** The page is built by hand as seam questions, with sizes fixed in the plan. The trial
  plays placement work's part itself: it asks, makes the footnote's room, sets the footnote's number
  and the shown page number, adds an inline object's offsets to its point once (Roo 9), and asks
  again, ending as decision 15(c) orders. It uses no code of step 9.
- **Tri 3.** Its report, `docs/proofs/TEXT_SEAM_TRIAL.md`, holds:
  1. the checker's result on every answer: no law broken, or each one named;
  2. everything the page needed that the seam could not say, or "nothing";
  3. every use of the outside code beyond its public way in, and every limit met there;
  4. counts, not timings: questions put to the outside code for each seam question;
  5. for every line the outside code called fitting, how far it stood past its band before the
     engine's own means, in units, and after them (Roo 7; decision 18);
  6. whether an end-set and a justified line end exactly on the band's end (Roo 8);
  7. the answers equal in two builds and in three runs (decision 12b);
  8. the outside code brought in, its licences, and what it adds to each gate (decision 21).
- **Tri 4.** The trial writes one picture of the page from its answers and the outline question
  alone, and the owner looks at it (X7). Nothing of Verity's draws before step 10 (C36), so the
  trial's test program writes the picture as a text file in the SVG form, beside the report: each
  glyph's outline as a path at its place and size, and each room, kept-clear box and inline object
  as a rectangle. He opens it in a browser. If item 1 names a law or item 2 names anything, this
  brief changes before the seam is fixed (S10).

### 4.10 The cause `line_place` (decisions 10 and 23; question 11; C37)

- **Cau 1.** `line_place` is the cause of every rounding a text engine asks Numbers for: a glyph's
  place, a caret stop, and the half of Roo 8. Only an engine uses it, and an engine uses no other. A
  cause names the question that asked for one rounding. Two compete only where both could describe
  that one rounding; where two parts round one after the other there are two roundings, and neither
  wins (shape work Cau 1).
- **Cau 2.** Against each of the other ten:

| The other cause | Rule |
|---|---|
| `scale` | `line_place` wins: an advance is a size times a ratio, not rounded by itself |
| `typed`, `formula`, `shown` | Never meet: those round a length or a value, before the question |
| `working_limit`, `grid_move` | Never meet: no engine walks levels, and no line is stored |
| `outer_box` | Never meet: a box is worked before the engine is asked (shape work Cau 5) |
| `room_size` | Two roundings, neither wins: placement work's comes before the question |
| `parent_grid` | Two roundings, neither wins: a line is carried to its page after the answer |
| `bake` | Two roundings, neither wins: a point of a baked outline is `bake` (shape work Cau 6) |

## 5. The four questions (A6), and one editing session (A7)

1. **What goes in the journal?** Nothing. No engine writes a record (S4), and lines are rebuildable
   answers (decision 17). What step 8 adds to Document (decision 23) is stored by ordinary changes,
   each a record like any other.
2. **Where does it round?** The seam: nowhere; it holds types and a checker. The stand-in: a glyph's
   place across and a caret stop, to nearest (Sta 3), and the half of a centred line's spare width,
   down (Roo 8), both with the cause `line_place`; equal shares are exact. The real engine: in the
   placer alone (decision 10). Nothing up or down is rounded by any engine (decision 9).
3. **What shows before it settles?** Nothing from an engine: it answers whole or refuses whole. A
   quick answer is the window's own and never passes the seam (P3). An answer made for an earlier
   state is placement work's and the door's to turn away (L98).
4. **What does its cache depend on?** The seam and the stand-in keep none. An engine's own cache may
   depend only on values in the question (decision 11c). A kept answer in placement work (step 9)
   depends on the engine name and the question, and on nothing else: Qst 1 to Qst 7 are the full
   list of what can change an answer.

**A7.** The author never touches this part, but every line he sees comes from an answer, so one
session is walked as steps 9 and 10 will run it against the stand-in.

1. **Ada opens a project with one text in two frames, the second narrower.** Placement work makes
   one question: her paragraphs, two rooms, her faces. She sees lines in both frames.
2. **She clicks inside a word.** The window takes the line by its baseline and the nearest caret
   stop that allows a caret. No engine is asked.
3. **She types "x".** The change goes through the door, and the engine receives no key (S5).
   Placement work asks a new question. Meanwhile she sees what the window shows (P3). The answer
   comes whole: two lines have moved into the narrower frame, and are shorter.
4. **She types until the second frame is full.** The answer names where text is left over. She sees
   every line that fits, and a mark on the last frame.
5. **She pastes a web address wider than the narrow frame, then a picture wider still.** She sees
   the address cut over two lines (`cut`), and the picture pass the frame's edge (`overrun`, with
   the distance). The text goes on. She lifts the picture a little: its second offset changes, the
   picture moves, and no engine is asked (Roo 9).
6. **She sets one word in a font the project does not hold.** She sees empty boxes for that word
   (`no_face`) and every other line as before.
7. **She drags a figure over the first frame.** Placement work hands in its outer box, grown by its
   clearance. She sees shorter lines beside it and none under it.
8. **She selects across both frames and copies, then presses Undo.** The window makes one box a line
   from the caret stops; the characters come from the document, by the range. After the undo,
   placement work asks the question of step 6 again and gets an equal answer (Gen 3).

## 6. The look-backs, written in (A5)

Each line gives the old facts used, the trap, and the test that should catch it here.

- **Text 1, L126.** The older system wrote typed values out as Typst source; the old engine asked
  for one paragraph at one width and landed the lines itself. Trap: three ways to set one text.
  Here: decisions 1, 2. Test: one question type serves a linked text, a cell and a footnote.
- **L127.** Callers worked out lines and each letter's place (P8-451). Here: decision 7. Test: the
  checker needs nothing but the question and the answer.
- **L128.** Typst's own words reached the author (P8-138, P8-460). Here: Gen 6, Ref 2, Ref 3,
  decision 11b. Test: S3's gate test, over all three crates and every published name.
- **L129.** Cells took a second way in, and table faults came from cells set in one run with the
  page (P8-445, P8-447). Here: decisions 2, 16. Test: the cell case.
- **Text 2, L130.** Each edge was rounded once from a running pen, and the loss dropped. Here:
  decision 10. Test at step 11: places against exact sums.
- **L131.** With hanging punctuation on, 92 of 587 lines passed the frame, and a too-wide line
  passed it unreported. Here: Roo 7; decisions 9, 18. Tests: `overrun`; Tri 3, items 5 and 6.
- **L132.** Eight rules numbers in five days, and no test tied one to a behaviour. Here: decisions
  11b, 17. Test at step 11: pinned code changed under an unchanged rules number fails.
- **L133.** By Typst's own rule 146 of 415 justified lines ended inside the frame. Here: Roo 8 is a
  law; how an engine shares is its own. Tests: the justified cases; Tri 3, item 6.
- **Text 3, L134.** Unlike widths were refused, or asked again from a safe place. The older system
  set a story once a frame, past its end, and cut it: nine ledger rows sit there. Here: decision 1;
  Roo 1 to Roo 4. Tests: unlike widths; a short room; left over.
- **L135.** Text round a shape lived in tests only; the older wish was stored and ignored (P8-424).
  Here: decision 5; Roo 5. Tests: the kept-clear cases; the trial's figure.
- **L136, L137, L139.** See decisions 16, 15 and 19. Traps: a rule written down and checked nowhere
  (P8-329); a report kept only in a log. Tests: the trial's footnote, by two askings (Tri 2); a
  planted fault that hands back an answer with a report dropped; characters that are markup
  elsewhere are set as themselves.
- **L138.** No importer forced line ends; U+2028 was the one forced break, and the older system
  handed it on as a space. Here: decision 17; Roo 12. Tests: the fixed cases; U+2028.
- **Text 4, L140.** See decision 6. Traps: a face chosen by a wider family name; one name, other
  bytes; a missing letter that stopped the text. Tests: `no_face`, `no_glyph`; Qst 7.
- **L141.** Typst's version never moved, so nobody saw what a move does. Test: as L132.
- **L142.** Most faults came from a default nobody had looked at (ST-31, P8-449). Here: decision 3.
  Test: each format of Qst 2 and Qst 3, changed alone, changes an answer (X8).
- **Text 5, L143.** A click became a place from kept boxes, with no second asking. Traps: a refusal
  where a stop could not be proved; no caret in an empty frame. Here and tested: Ans 7, Roo 11.
- **L144.** Copied text came from the stored text by its range, and an added hyphen copied as
  nothing. Here: Ans 6; decision 8. Test: an added hyphen's empty range.
- **L145.** The older window drew a guess up to 6.2 percent out. Here: the seam gives no early
  answer. Test: step 10's brief owes it.
- **Text 6, L146.** Text left over was an answer; a too-wide word went unreported; a partial refusal
  left the rest undrawn; a panic ended the program. Here: Gen 1, Ans 8, Ref 2. Tests: left over; a
  planted fault that hands back lines with a refusal.
- **L147.** See decisions 4, 11c. Trap: each review found one more input outside the key. Test: each
  part of Qst 1 to Qst 4, changed alone, makes an unequal question.
- **L148.** One typed letter set every page again in the older system. Here: steps 9 and 16 do less.
- **L149.** 62 pinned answers were renewed by hand, and nobody is recorded as looking at a page.
  Here: decisions 12, 14. Tests: Cas 4; answers worked without the stand-in's code.
- **L150.** The faults sit where two parts set one line and where a paragraph was cut at a change of
  width. Here: decisions 1, 9, 13, 17. Test: 240 letters, each place the exact sum rounded once.
- **Placement 3, L161 to L163.** See decision 15. L164 is step 9's.

**Not found, or left open on the cards,** under L131, L133, L135, L137, L138, L141, L142 and L145.
None holds up this brief. L141 and L142 need Typst's own source, which a seer does not read; the
trial finds what step 8 needs of them (Tri 3).

## 7. Proofs this step owes

**Rules that apply:** X1 to X8, X10 and X12; each case cites its rule and its statement. X11 does
not apply to the seam or the stand-in, which hold no double; it applies to the trial (decision 12b).
The cases must fit the budgets of B3 as decision 21 has them ruled.

**X7.** Sta 8 and Sta 9 are expected results. The brief writer worked each by hand and checked it
once with a script of exact fractions kept outside the repository; no code exists to run. The case
writer works it again, and every other worked answer, by a method that does not use the stand-in's
code. The trial's picture is looked at by the owner.

**The twin check (W1).** Both builds of the seam are given every case question and every made answer
of Cas 4. Each maker must accept or refuse alike, with equal refusals (Ref 1, Ref 3), and each
checker must name the same statements. The one stand-in must give equal answers through either
build.

**X8.** Every item set is in exactly one line (Ans 3), tested on every answer. Every field of Qst 1
to Qst 4, changed alone, makes an unequal question, and one case shows it bears on an answer (L142,
L147).

**X6: faults to plant.** A minimum; the case writer adds one for any other rule cited.

- S1, Qst 6: let a role or a style's name into a question. Qst 7: compare faces by bytes; leave the
  order of rooms out of the comparison.
- S2, Ans 3: drop a line's last item from its range; let two lines share an item. Ans 7: one stop
  too few; give the spare unit of a joined glyph to its last letter; allow a caret between a letter
  and its accent. Ans 8: report left over one line late.
- S3, Gen 6: put a name of outside code in a refusal's name.
- S4, Gen 3: carry the pen over from the question before; let the order of faces in memory change a
  glyph's face.
- S7, N3: round each advance alone and add them; add the line's start before rounding; round a half
  toward zero; give a centred line's half another cause (Cau 1).
- S8: a checker that passes a made answer of Cas 4.
- Roo 2: add space before at a room's top; use the earlier paragraph's leading. Roo 3: turn away a
  baseline exactly on the bottom; take one a unit below. Roo 5: count a box that only touches; take
  the first stretch, not the widest. Roo 7: pass the band with no warning; warn with the wrong
  distance. Roo 8: round a centred line up; justify a last line; give the spare unit to the last
  space. Roo 9: give an inline object's point at the place after it; move it by its run's rise. Roo
  12: break a fixed paragraph at a space. Ref 1: name the lower of two causes.
- Gen 1: hand back lines together with a refusal. Gen 5: wrap a room count.

**Worst-case inputs:** each limit of decision 22 at its edge and one past it; a paragraph of
1,000,000 items with no space; 65,536 rooms each too short for a line; a room of the largest length
each way; a size of 1 unit; a leading of the largest length.

**X10, by repetition.** One question asked 1,000 times, between 1,000 other questions, gives 1,000
equal answers. One room made a unit taller 1,000 times and then a unit shorter 1,000 times ends at
the first answer, and each single step is checked beside it.

**Not provable until step 11:** that the real engine keeps every law on every case, and Roo 7 and
Roo 8 exactly; that its rules number is tied to its lock file; that its cache cannot be seen; X11
and F3 for outside code beyond the one trial page; a hyphen added only where the pinned table
allows. **Until step 9:** that placement work builds the right rooms, adds an inline object's
offsets once, that its round ends as ruled, and a frame on the child grid. **Until step 10:** that
the window stops a caret only where a stop allows one. **Until he names a second machine:** "every
machine" (decision 12c).

## 8. Left out on purpose

- **Text that runs right to left, and scripts whose letters join or change order.** Caret stops need
  not rise along a line, so the form allows them; step 8's laws, cases and stand-in are left to
  right. Step 11's brief says by name what the real engine sets and what it answers for the rest. It
  must never set such text wrongly in silence (P8-313).
- **A rule for a paragraph's lone first or last line; keeping a heading with what follows; leading
  worked out from the fonts; a line that grows for a tall inline object (an object's height would
  then join the question); text on both sides of a box; flow round an outline; hanging punctuation;
  upright text.**
- **Tab stops, letter spacing and word spacing as formats.** The old adjustment, widening and
  line-start marks are not brought back (decision 17).
- **Asking from the middle of a paragraph, or for part of a line.** Synthetic dockets (step 16) may
  need the first; the old refusal at a change of width shows its cost (L134, L150).
- **Losses of the placer's rounding, advances, and font names in the answer** (Ans 9).
- **A kept placing saved to compare after reopening** (Record's decision 16b): none is written at
  step 8. **Table rows, footnote rooms and the round over shown numbers:** step 9. **A text's
  colour:** it waits for paint (the Document brief's section 8).
- **Timings.** No timing from the old machine is trusted (B3, P5). The trial gives counts.

## 9. Changes from draft 1

Labels are kept where the meaning is. New: Sta 9, Cau 1, Cau 2, Ref 6.

- *Question 3 (T9, C10).* A fingerprint is Record's operation: 6(a), Qst 7.
- *Question 4 (T13, C33).* 15(c): the round ends as ruled. The seam offers Qst 7's one rule for
  equal questions, and an answer that is always finished (Ans 9).
- *Questions 5 and 6 (T16, T17, C3, C8, C12b).* Ref 1 to Ref 4, Ref 6; the column "in the way".
- *Question 8 (T23, C5, N30).* The drop is struck, and an inline object's height with it: 4(c), 23,
  Qst 1, Roo 9, Ans 5, Sta 9. Four fields are still asked of Document.
- *Question 9 (T21, C30).* Nothing changes here. *Question 10 (T25, C18).* 4(d), 16.
- *Questions 11, 12 (T15, C37, N31).* 23; Cau 1 and Cau 2 match shape work Cau 1, Cau 5 and Cau 6,
  and Document's decision 41.
- *By item.* T11, N33: open 6 is one ruling with Record; 17 says what changes if it goes the other
  way. T12, T20: agreed already. T24: one H14 ruling with the host's runtime, 21(a). C15, C35, C39,
  N27, N32: section 3. C31, S16: neighbours are cited by name, as they now stand. C34: shown words
  reach 4,000 characters. C36: the picture, Tri 4. C40: "stand-in font" is now "substitute font",
  and "the trial" is S10's alone.
- *Found while revising, and closed because the seam is built twice.* An inline object of no width
  is taken, and a tab or U+2028 in shown words is not (Qst 1). Far edges are lengths (Qst 4); a
  baseline past the range does not fit (Roo 3). What is spare (Roo 8), what a joined glyph's stops
  divide (Ans 7), and which of two causes is named (Ref 1) are fixed.
- *Shortened,* to keep under 900 lines: old facts that the lesson cards hold in full, in sections 1
  and 6. No rule or fault went with them.
- *Not acted on.* What is asked of Document and the door is theirs to take up, and the one list of
  causes goes into the Numbers brief by the lead.

**After the second cross-read** (`docs/reviews/BRIEFS_SECOND_CROSS_READ.md`; F numbers are its
failures).

- F6 and F11: section 3, what the door gains. F2: section 3 points to Document's decision 47.
- Causes: Cau 2 already says "never meet"; nothing changes.
