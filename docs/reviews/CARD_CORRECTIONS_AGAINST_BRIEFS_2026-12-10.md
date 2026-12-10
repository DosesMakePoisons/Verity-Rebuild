# The card corrections of 2026-12-10, checked against three briefs

**Who asked and why.** The owner asked the lead on 2026-12-10 to start the briefs ahead. Three
briefs were written from lesson cards that the seer corrected the same day (commit `dccab17`).
The lead asked for every statement in those briefs that rests on a corrected fact, so each
brief's writer can mend it before the owner rules. Nothing here is a ruling, and no brief was
edited.

**What was read.** The diff of `dccab17` for the eighteen corrected cards (Numbers A, B, C;
Document E to K; Record L, O, P, Q; door 3, 4, 5; shape 1, 6), with spelling and line endings
left out. The three briefs whole: `DOCUMENT_BRIEF.md` (draft 2), `DOOR_BRIEF.md` (draft 1) and
`SHAPE_WORK_BRIEF.md` (draft 1). The cards round each correction, where a verdict needed them.
The old repositories were not read. No gate and no map tool was run, so `maps/FILES.md` does
not list this file yet.

**How each brief was searched.** For every corrected fact: by its L number, by its card's name,
by the ledger rows it names, and by the fact's own words.

**The three verdicts.**
- **(a)** The brief states the old fact, which is now wrong.
- **(b)** The brief draws a conclusion, a reason, a trap or a test from it that no longer
  follows as written.
- **(c)** The brief is unaffected, and why.

Line numbers are those of the brief as it stands in the working tree on 2026-12-10.

**Counts.** Document: 2 (a), 0 (b), 10 (c). Door: 1 (a), 1 (b), 10 (c). Shape work: 0 (a),
0 (b), 7 (c). No decision in section 1 of any of the three rests on a corrected fact for its
recommended answer. The four findings are in look-back lines, in one reason's count, and in one
answer to the four questions.

## 1. The Document brief (draft 2)

### 1.1 (a) A merge placeholder with no column: the run was refused, not printed

- **The brief, lines 1536 to 1537** (section 6, K: L59, L60): "Old values to merge in were plain
  characters in the text, a name between braces, and one with no match went to print unflagged."
- **Card K, L60, as corrected:** "the first version said the run never refuses. Before it starts
  any row, the run collects every placeholder, in text and in figure alt, that has no column of
  that name. If there is one, it refuses the whole run with a 409". And: "A document with no
  placeholder is refused as binding nothing".
- **What it should say.** The older merge refused the whole run, before any row, when a
  placeholder had no column, and named the placeholders. Nothing went to print unflagged. What
  stays true: a value was plain characters in the text, found by its name.
- **What follows.** The test on that line, "a shown value follows its value's rename", still
  follows, from decision 1 (a pointer holds an identity) and not from the old fault. The trap
  needs new words: the old link was a name in the text, so a rename broke it, and the old
  system's answer was to refuse the run. No decision in section 1 cites the old sentence.
  Decision 12(e) and Rel 5 (a reference that cites nothing is flagged, not refused) do not rest
  on it, but the writer may want to say that the one old case of this kind refused.

### 1.2 (a) The old engine's PDF import did not turn every drawing into a picture

- **The brief, lines 1513 to 1514** (section 6, G: L47): "The old engine's importer turned
  drawings into pictures."
- **Card G, L47, as corrected:** "a form (which may hold circles or curves) is kept as a
  **picture made by rendering it**". And: "A path painted directly in page content that is not
  exactly one rectangle operator (any move, line or curve) is marked "other" by the reader and
  becomes no graphic at all, neither shape nor picture".
- **What it should say.** The importer kept a form as a picture, and dropped any other painted
  path that was not one plain rectangle, with a report ("Source decoding omits vector paint").
- **What follows.** The test on that line (kind and points unchanged for every kind of piece)
  still follows. Decision 32's reason, "an importer that must not approximate on the way in",
  is made stronger, not weaker: the old loss was larger than the brief says. The importer brief
  (step 12) is where the dropped paths matter most.

### 1.3 (c) The list that "stopped after 5 without settling"

- **The brief, lines 1537 to 1538:** "A list worked out in passes stopped after 5 without
  settling." Decision 21 (lines 357 to 362) hands that round to placement work.
- **Card K, L60, as corrected:** "That one step was expected and never shown: no test or program
  ran a settle on placed pages, and every caller in the tree hands back made-up page numbers".
- **Why unaffected.** The limit of 5 passes and its test stand. Decision 21 rests on the stale
  contents list (P8-561, P8-310), which was not corrected. A wording the writer may take: the
  old loop had a limit of 5 passes, and it was never run on placed pages, so nothing is known
  of how many rounds a real page needs.

### 1.4 (c) Decisions 10 and 21: the one saved worked-out answer was stale (L52, L60)

- **The brief, lines 197 to 198 and 360 to 362.** Unaffected: the corrections to L60 are the
  merge refusal and the settle; the stale contents list is as it was.

### 1.5 (c) Counters that wrap (E, L36; F, L41)

- **The brief, lines 704, 757 to 758 and 1476 to 1478:** "Older identities were 32-bit counts
  added with no check: a wrap in one build, a panic in the other."
- **Cards E and F, as corrected:** the transaction counter is checked only where undo or redo
  mints a reversal, a prepared asset edit opens its group, or "a rescue restore mints a group".
- **Why unaffected.** The brief speaks of identities, which stay unchecked. It never names the
  transaction counter or the "one replay path" that the correction replaces.

### 1.6 (c) The move from 0 to minus zero (H, P8-199), and the stored matrix (H, L52)

- **The brief, lines 708 and 1519** (Gen 2), **and 1523.**
- **Card H, as corrected:** P8-199 was "Raised by the full-code audit of 2026-08-13 ... no test
  caught it before"; the newer evaluator "carries a version number, 1, never raised".
- **Why unaffected.** The brief says what the fault cost, not who caught it, and does not
  mention the evaluator's number.

### 1.7 (c) Extra data on objects (G, L48)

- **The brief, lines 774 and 1516 to 1517:** "No old object carried extra data."
- **Card G, L48, as corrected:** files kept apart from the document do not refuse unknown fields,
  and the inner levels of the retained import evidence drop one "without a word".
- **Why unaffected.** The brief's sentence is about objects, and stands. It nowhere says that
  the old save refused every unknown field. The corrected fact is Record's and the package's.

### 1.8 (c) Assets and pictures (J, L56 to L58)

- **The brief, lines 381 to 385, 1150 and 1533 to 1535.**
- **Card J, L56, as corrected:** "If any listed picture's file is gone from the save's folder at
  opening, the whole save is refused, whether a page uses the picture or not".
- **Why unaffected.** Decision 22 and Fig 1 to Fig 7 use the crop, the replacement and the
  fingerprint. A missing file is the save's matter (section 3, line 681: Record).

### 1.9 (c) Values (K, L59)

- **The brief, lines 334 to 336 and the table at 390 to 409.** The correction to L59 is the
  input bound, "2 MiB (2,097,152 bytes)". The brief does not use that number.

### 1.10 (c) The Numbers cards

- **Card B** (brief line 610, decision 36). Corrected: the lack of tests on `cad.rs` "holds for
  the C: copy only". The brief cites the grid trap, not the tests. Unaffected.
- **Card C** (brief lines 145 and 1518, "as corrected"). The new correction is in L28, how an
  angle folds to the nearest quarter turn. The brief uses the two mirror marks only.
- **Card A, L9** (a line's height). Not cited, and Fmt 1's leading rounds nothing.

### 1.11 (c) Ledger rows whose status or test name was corrected

- **The brief, lines 69, 518, 752 and 1496:** P8-195 and P8-596. Door card 5 now names the test
  for P8-195; card Q now says P8-596 is open per the sweep. The brief gives neither a status
  nor a test name for them.

### 1.12 (c) Shapes as stored (G, L47), other than 1.2

- **The brief, lines 569 to 570 and 902 to 903.** "neither old system stored one" (an arc or a
  spline) and the corner radius "stored as asked" are untouched. The correction to how PDF
  export draws round corners (svg2pdf for plain shapes) is not used here.

## 2. The door brief (draft 1)

### 2.1 (b) What a later cache depends on (section 5, question 4), with Rea 3

- **The brief, lines 660 to 664:** "A cache in a later part depends on the things it read, by
  identity, at one named state; each done answer lists what was written (Req 5), so its holder
  drops exactly those. The older window kept its own copy and its own count of states, and both
  fell behind (L99)." **And lines 349 to 350** (Rea 3): the working state's read "says that it
  is one. Its name is the state the grouped edit was opened at."
- **Door card 4, L98, as corrected.** Of the older reply's list of what a change invalidated:
  "That statement steers one part only of the held page's key, the layout revision. The key at
  this commit has two more: the server's fingerprint of the document, and which what-if layout
  is active". Of the newer engine's check on a kept placing: "That is not the whole of what a
  placing depends on: the fonts, the default look, the language and settings, and which placer
  set it are not compared. They were held to be fixed for a session".
- **Why it needs weighing again.** The brief does not quote the old sentence, so this is not
  (a). But its answer has the shape the first version of the card described: a list of what was
  written, beside one state's name. The corrected card says the old key needed more than that.
  Two parts bear on the door:
  - *The what-if part.* Under Rea 3 a read of a working state carries the same state name as a
    read of the real document. A holder that keys on "one named state" could keep an answer made
    from a trial and show it for the real state. The old key had a part for exactly this.
  - *What is fixed for a session.* An engine handed in at the start (Beg 3, Beg 5) is not in
    any state's name. The answer to question 4 should say whether a later cache may lean on
    "fixed for the door's whole life", as the newer engine did, or must name it.
- **What it should now say.** Either the answer to question 4 adds "and whether it was read
  from a working state", or Rea 3 gives a working state a name that no real state has. Which,
  is the writer's and then the owner's.

### 2.2 (a) "Seventeen rows" from a copy falling behind

- **The brief, lines 120 to 121** (decision 11): "the older window kept a copy of its own, and
  seventeen rows came from that copy falling behind (L97 to L99)". **Line 768:** "Seventeen rows
  from a window's copy falling behind".
- **Door card 4, L99, as corrected,** of P8-747: "The row was written before this window could
  edit. At this commit the key is the same, but an accepted edit drops every held picture, so
  an empty page is shown and not the old one ... The row was not closed."
- **Why (a).** By this reader's count of the card's list, the seventeen are sixteen rows of the
  browser window and P8-747. That last row foretold a stale picture in the native window; the
  code does not show one. So sixteen rows came from a copy falling behind, and one row warned
  of it and is still open.
- **What it should say.** "Sixteen rows, and a seventeenth that foretold the same in the native
  window and did not happen (P8-747)". Decision 11's reason stands on sixteen as well as on
  seventeen. The writer should check the count against the card before changing the number.

### 2.3 (c) L97, L98: "every answer came from one value bound to one state"

- **The brief, lines 119 to 120 and 766 to 767.** The card still says a showing "is bound to one
  state" and "every answer is read from it". The correction narrows what a placing inside it
  was checked against (2.1). No stale-copy fault was added to the newer engine.

### 2.4 (c) L93, L94: the previews

- **The brief, lines 748 to 750.** Door card 3 now says no route reaches the provisional layout
  in `preview.rs`. The brief never counted it: the card had it "outside this card" already.

### 2.5 (c) L101, and Record card L, L64: how an importer put changes in

- **The brief, lines 83 to 85, 754 and 775 to 778:** "Each request did meet every check."
- **Card L, L64, as corrected:** each command is applied "one at a time through
  DurableDocument::apply, which judges it as it is applied"; the phrase "commands it has already
  judged" "is not borne out by that code".
- **Why unaffected.** The brief took this from door card 5, which already said so. Card L now
  agrees with it.

### 2.6 (c) No maker in any record (L62, L64)

- **The brief, lines 103 to 104 and 313 to 315.** Card L still says "no maker field names the
  importer". Unaffected.

### 2.7 (c) The 32-bit count of groups (Ged 10; P8-767)

- **The brief, lines 427 to 429:** "the older count of groups was 32 bits, added with no check".
- **Why unaffected.** Door card 3, not corrected here, already lists where the count is checked
  (undo and redo, the rescue's new groups, the prepared asset edit). Cards E, F and L were
  brought into line with it. Opening an ordinary transaction is still unchecked.

### 2.8 (c) Ledger rows whose status or test name was corrected

- **The brief, lines 55 and 331** (P8-586), **376 and 724** (P8-594), **762** (P8-596), **289**
  (P8-195), **310** (Ses 2, L85).
- **Card Q, as corrected:** P8-586 is in the closed section; P8-594 and P8-596 are "open per the
  sweep". **Door card 5:** the test for P8-195 is now named.
- **Why unaffected.** The brief gives no status and no test name for any of them. One word to
  watch: line 376 says the older system "once moved" its count while refusing. P8-594 is open,
  so the older system still does.

### 2.9 (c) A question on opening when there is no window (decision 16, Cli 15, L100)

- **The brief, lines 159 to 163, 540 to 541 and 772 to 774.**
- **Cards L (L66) and P (L83), as corrected:** "The PDF export command, which opens a save with
  no window, uses a differing saved placing at once and asks nothing."
- **Why unaffected.** The brief states no old fact here. But the corrected fact is the one old
  case of decision 16's other choice, a tool that answers an opening question by itself, unseen.
  The writer may want it in the L100 line as the trap.

### 2.10 (c) The remaining citations

- **Ses 6, line 319** (card E, L40): the correction to card E is in L36.
- **Cli 6, lines 512 to 515** (unknown parts of a request): from door cards, not from card G's
  or card P's sentence on unknown fields in a save.
- **Decision 13, lines 140 to 142** ("adding sealed records to the save directly"): does not
  rest on what a seal proves. Cards G and P now say the old seals were not keyed.
- **L103, lines 783 to 786:** the XHTML writer's look-back; nothing in it was corrected.

## 3. The shape work brief (draft 1)

No statement here rests on a corrected fact. Each place a corrected card is cited:

### 3.1 (c) L125: "no second tool for shapes"

- **The brief, lines 670 to 671.**
- **Shape card 6, L125, as corrected:** "One test compares letters with Typst's own outlines
  (corrected 2026-12-10 by cross-check; the first version said none did)". And: "For a drawn
  shape's outline (pen, combining, inset) no such test was found".
- **Why unaffected.** The brief says shapes, and for shapes it is still so. The writer may add
  "one for letters" to the line, and Bak 7 (text into outlines) may cite that test's bound: at
  most 8 pixels in 1,000 after a slight blur.

### 3.2 (c) L108: the outer-box method's number

- **The brief, lines 67 to 68 and 620 to 622:** "numbered its outer-box method, at 1; the number
  never moved".
- **Shape card 1, L108, as corrected:** the placer's rules are the distributor's, and text set
  through Typst "carries another rules name". **Card H:** the evaluator's number was "never
  raised". Both agree with the brief or speak of text placement, which it does not use.

### 3.3 (c) L106: the order of sums

- **The brief, lines 611 to 614.** The corrections say which crate "the placer" is, and that "9
  of 98" lines matched "at that commit only". The brief uses neither.

### 3.4 (c) L107: two machines, two targets

- **The brief, lines 615 to 619:** "one hand-run trial compared two targets". The card corrects
  only its dates (first run 2026-08-24). The brief gives none. Its P8-199 is cited for minus
  zero, not for who caught it.

### 3.5 (c) L118 and card G, L47: the quarter circle

- **The brief, lines 441 to 442, 652 to 656 and 673.** Card G now says a plain shape goes to PDF
  "as SVG with rx and ry" and only gradient washes and clipped pictures use the constant. The
  brief took L118 from shape card 4, which already said so, and its own worked gap is
  arithmetic.

### 3.6 (c) Card C, L29 and L30

- **The brief, line 672.** The correction to card C is in L28 (an angle folds to the nearest
  quarter turn, ties up). The brief's turning into the first eighth of a turn (Trg 2) is its
  own rule.

### 3.7 (c) Card H, L49 to L52

- **The brief, lines 673 to 674:** "importers refused or dropped a turned matrix". Not in the
  corrected part of card H.

## 4. Corrected facts that touch none of the three briefs

No statement in any of the three cites or uses these.

- **Numbers A, L9.** A line's height is rounded up only in the distributor; the main path
  rounds to the nearest unit.
- **Numbers B, L26.** A note names a test file and a window file on H: that the patch lacks.
- **Document G, L48.** Side files (the library, the fonts list, window arrangements, approval,
  review, delivery and merge records) do not refuse unknown fields. The retained import
  evidence's seals are not keyed, and its inner levels drop an unknown field silently.
- **Document J, L56.** With no preview either, a picture's frame is filled with a pattern that
  means missing.
- **Record L, L66, and P, L83.** A saved placing of text set through Typst that differs is
  shown first on opening; kept, it enters the journal and is used to rebuild; other text is
  only reported. (Its windowless case is noted at 2.9.)
- **Record O, L78.** Every build from a new commit made all approvals stale; two uncommitted
  trees on one commit compared equal. No test caught P8-36, and its test covers 31 rows, not
  every field.
- **Record P, L82, item 12.** "The saved image data ... is unavailable" is raised only while
  saving; on opening, a picture whose seal does not match is left out, not refused.
- **Record P, L83.** An unknown journal record is refused; the retained evidence's inner
  levels are the exception.
- **Record Q.** The statuses of P8-653, P8-436, P8-180 and P8-477.
- **Door 5, L101.** The test that holds P8-243 reads the source; none runs the import.
- **Shape 1, L106 and L107.** The later counts of matching lines (98 of 98, 111 of 111, 113 of
  113), and the first date of the two-target run.

The Record and Numbers briefs were not checked; their writers are doing that. Several of the
facts above are theirs: L9 for Numbers; L66, L78, L82 and L83 for Record.

## 5. What this check did not do

- It did not compare the briefs with cards that `dccab17` left alone, so a brief that misread
  an uncorrected card is not found here.
- The count in 2.2 is this reader's count of the card's list, not the brief writer's own.
- Corrections dated 2026-12-05 in the diff were treated like those dated 2026-12-10: both
  arrived in the same commit, after the briefs' cards.
