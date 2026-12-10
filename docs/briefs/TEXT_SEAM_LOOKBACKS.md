# The text seam and the text engine: look-backs for the seers

**Proposed 2026-12-10 by the brief writer. Approved by the owner on 2026-12-10 ("Yes, approve
the three look-back lists").**

The owner asked on 2026-12-10 for later steps to be prepared ahead ("Yes, commit and start
tracks B, C and D"). Step 8 is the text seam, the stand-in engine and the real-engine trial.
Step 11 is the text engine: Typst, line breaking and the placer. The guide says the old system
"fought Typst" (section 11). The brief writer asks these questions because the two briefs must
say exactly where, and the brief writer may not read old code to find out (A2). No seer starts
until the owner approves this list (A3; guide section 25, item 3). Each answer is then written
into the brief, so it is never asked twice (A5). This is a list of questions, not a brief.

Below, "proposal gap 2" means gap 2 of `BLIND_PROPOSAL_GUIDE_GAPS.md`, and "blind read 8.1"
means finding 8.1 of `docs/reviews/GUIDE_BLIND_READ.md`.

## How every card answers

- It says what the old system did, the numbers, the trap it fell into and the test that caught
  it, in words and with no old code (A4). It gives no advice on the new design and no view on an
  open ruling. Where the old tree holds no answer, it says "not found" and where the seer
  looked. It never guesses. Each fact is marked as read from code, a test or a note.
- The old tree holds three things that set text: an older system, a newer engine and the
  nesting prototype. Each answer says which it is about, and answers for each that has the
  thing. A fault is given with its ledger row, if any.
- The seer finds each old thing by what it does. Here "the engine" means whatever code turned
  text and frames into lines, Typst included, and "the placer" means the code that set drawn
  shapes in whole numbers. A "drawn shape" is one letter-shape as drawn (the old notes say
  glyph). A "frame shape" is a frame's outline. An "advance" is how far a drawn shape moves the
  line on. Where the old code used another word, the card gives it once and says what it meant.
- A number is given with its type and its measure: a double is named as a double, in points or
  in the font's own measure; a whole number is given with its grid. A distance is given in
  units. A refusal's words are given exactly as the author or the caller met them.
- No timings (B3, P5). Where a question asks how much was done again, the card gives counts.
- The seer reads the old code, tests and notes, not Typst's own source. Where an answer would
  need Typst's source, the card says so and stops.

## Earlier answers this list relies on (A5)

The Numbers, Document, Record, door and shape cards answer these, and they are not asked again.

- **L9 (card A):** the newer engine fixed four rounding directions for text: an advance to the
  nearest unit, a tab stop down, a line's height up, and a font's width to the nearest, the last
  by its own copy of the division.
- **L18, L26, L35 (cards B, B2):** the nesting prototype took each drawn shape's place from
  Typst 0.15.1 as a double and split it exactly into a whole step, rounded down, and a leftover
  part of a step. All 65 places in its one test paragraph had a leftover, even on the finer
  grid. Rounding inside the child first moved 3,586 of 13,000 final places.
- **L41 (card F):** a font face was known by a fingerprint of its file's bytes and its place in
  the file, not by its family name (P8-280).
- **L46 (card G):** neither old system set an object in a line of text. In the older system a
  figure was a whole block between paragraphs, and a footnote's place was a mark at one byte.
- **L53 (card I), L99 (door card 4):** a place in text was counted in UTF-8 bytes by the older
  system, in UTF-16 units by its browser window and in Unicode scalar values by the newer
  engine. A caret inside an emoji gave a byte inside a character (F-04). The newer caret could
  stop inside what a person sees as one letter.
- **L59, L60 (card K):** the newer engine showed no worked-out number. In the older system the
  page number was never drawn (P8-562); footnote numbers were worked out for each composition
  and were part of its key; a contents list was written into the text and settled in at most 5
  passes, a count the code says it took from Typst. At the limit the last pass was kept and the
  first block still moving was named. No way in ran the settle (P8-561).
- **L83 (card P):** neither system loaded settled lines as the truth. The older system set the
  text again on opening. The newer engine saved its placed pages beside the save, compared them
  on opening, and offered the author the choice to keep the saved placing. A template kept a
  measured line height that named the engine which measured it.
- **L97, L98 (door card 4):** the older system answered each page with its placed runs of text,
  its lines, its letter clusters by block, and whether a frame overflowed and why. The newer
  engine held each frame's lines and letters and where the text stopped fitting, and kept them
  out of its plain copy of the project "because it depends on the fonts on the computer". An
  answer worked out for an earlier state was refused, not shown.
- **L106 to L108 (shape card 1):** both old systems set text with Typst 0.15.1. Typst lays out
  runs of pages on several threads and collects them in order; tests held warm, cold and
  concurrent runs to one fingerprint. Neither system was ever run off Windows, and a note says
  Typst's claim to give one answer on every machine was not tested. A debug build panicked
  inside Typst's own debug-only check on one German table (P8-618). The newer placer's rules
  number rose from 1 to 8 between 2026-11-17 and 2026-11-21; since number 5 it adds advances
  exactly along a line and rounds each left edge once, so letters 400 and a third wide land at
  0, 400 and 801. The older system's version of its written-out Typst source, now 15, sat inside
  a fingerprint.
- **L54 (card I), L78 (card O):** a format once reached the page but not the key the page was
  kept under, so an old page was shown (P8-228, P8-233). Justifying and hyphenation were in the
  composition's key and not in the document's fingerprint (ST-32).
- **L115 (shape card 3):** the older system judged "a line fits its frame" within half a point,
  the cause of text left over within 0.0001 pt, and keyed lines "to one height" to a millionth
  of a point.
- **L119 (shape card 5):** for text round a shape, the newer engine worked out for each line the
  left and right reach of a straight-edged outline or a rectangle, in 128-bit whole numbers,
  rounded outward, with a square clearance and no turn; only tests built one. The older system
  stored the wish and refused every composition while any shape held one.
- **L122 (shape card 6):** the older composer drew every letter as an outline. Its PDF export
  put real letters back only on pages of one colour where every letter sat on the pen (P8-309).
  No test compared an outline with Typst.

## Text card 1: what was asked of the engine, and what came back

- **L126.** For each old system: what was handed over to have one text set in lines? List each
  thing (the words, the formats, the frames, the fonts, the settings) and its form: typed
  values, or Typst source written out as text. Was one question a frame, a chain of frames, a
  docket or the whole document? Count the steps between the stored text and Typst's lines.
  *Feeds S1, S4, S6.*
- **L127.** Door card 4 says the answer held lines and letter clusters by block. For a line and
  for a drawn shape, list every fact that came back: its frame, its place (in which type and
  measure), the range of text it stood for, its font and its number in that font, its advance,
  the line its letters stand on. Which facts did a caller then have to work out for itself, or
  ask for again? *Feeds S2, S6, V2.*
- **L128.** Outside the code that called Typst, where did a Typst thing appear: a Typst type in
  another part's interface; Typst source in a stored document, a style, a template, an importer
  or a test; Typst's own words in a message the author saw; its version in a save or a
  fingerprint? Count the parts that named Typst. Which faults or blocked changes came of each?
  *Feeds S3, H14, open 8.*
- **L129.** Text that was not the flowing text of a chain: a caption, a table cell, a footnote's
  own text, a running head. Did each reach the engine by the same question as the flowing text,
  by one of its own, or not at all? Which were set in one run with the page's flowing text, and
  which faults came of that? *Feeds S1, S6, S10, D1, blind read 2.2.*

**Must not hold:** Typst source, even as an example. **Numbers as:** whole counts; each number's
type named.

## Text card 2: Typst's doubles and the placer

- **L130.** For each old system: which numbers did Typst hand back (where a line breaks, a
  shape's place, an advance, a line's height), each in which type and measure? Where did each
  become a whole number, by which rounding and on which grid, and was the loss handed back or
  dropped? Which numbers did the newer engine not take from Typst but work afresh from its own
  table of font widths? *Feeds S7, F2, N3, G1.*
- **L131.** In the newer engine, did Typst's doubles and the placer's units ever disagree: a line
  Typst said fits that was too wide in units, or a frame that held one line more or fewer once
  each line's height was rounded up (card A)? By how many units, on which text? What was done:
  the line squeezed, broken again, or let past the frame's edge? *Feeds S7, S2, N3, open 6.*
- **L132.** Shape card 1 says what the placer's rules numbers 3, 5 and 6 were for. For each of
  the eight: what changed, the fault it mended with its numbers, and the test that holds it.
  What became of a page placed under an earlier number: what was compared on opening, and what
  was the author shown and asked? *Feeds S7, X7, R8, open 6.*
- **L133.** Where extra space was shared out along a line (justifying, letter spacing, word
  spacing, a tab, a hanging mark, letters joined into one shape): which code did the sharing,
  Typst or the placer, and in which type? Did the shares add up to the whole exactly, and which
  shapes took the units left over? Did the last shape of a justified line end exactly on the
  frame's edge? Give the tests. *Feeds S7, N3, proposal gap 1.*

**Must not hold:** a view on whether Typst should work in units (open 6). **Numbers as:**
distances in units; a double written in full; the text and font of each measured case.

## Text card 3: what Typst could not express

- **L134.** Linked frames: how was a chain of frames of different widths and heights, on
  different pages, put to Typst: as pages, as columns, as boxes, or one frame at a time? How was
  the text left over from one frame carried into the next, and by which code? What could not be
  put at all (frames of unlike widths in one chain, a frame that is not a rectangle, a turned
  frame), and what was done: a second run, the old system's own code, or a refusal (give its
  words)? *Feeds S1, S2, S7, S10, blind read 8.1.*
- **L135.** Text round a shape: shape card 5 gives the newer engine's reach for each line and
  says only tests built one. How did those reaches get to the line breaker: could Typst be given
  a different width for each line, or did other code break such lines? What did the tests prove,
  and what cause do the notes give that no program code used it? In the older system, what do
  the notes say stopped the composer from flowing text round a shape? *Feeds S7, S10, T7.*
- **L136.** Footnotes in the older system: which code set a footnote's text at the foot of the
  page, Typst's own footnotes or the old system's? How was room for it taken from the frame
  above? What happened when a footnote did not fit on the page of its mark, or when its mark
  moved to another page (P8-329, P8-559)? Give the numbers and the tests.
  *Feeds S1, S2, S10, D11.*
- **L137.** Card K says a contents list settled in at most 5 passes, a count taken from Typst.
  Did the old system use Typst's own counting, references or contents list, or hand Typst only
  finished words? Where did the page for each entry come from, and could it be one composition
  behind? Did Typst itself ever report a layout that would not settle: in what words, and what
  did the author see? Did a shown number that grew wider ever move the thing it cited?
  *Feeds S1, S4, D11, proposal gap 2.*
- **L138.** Line breaks fixed in advance: when an importer brought in text already broken into
  lines, was each line's end, start or width carried and forced on the engine, and in what form?
  Card I lists format marks named widening, adjustment and line start: what did each do? What
  happened to a forced line that was too wide or too narrow in the engine's own measure? Shape
  card 1 gives 9 of 98 lines matching their source to the unit on one page: what held the other
  89 apart? *Feeds I13, S1, S7, open 6.*
- **L139.** Equations, and Typst source written by the author: did either old system set an
  equation, in a line or on its own? In what form was it stored, and which code set it? Could an
  author type Typst source into a document? If so, what happened to a mistake in it, and to the
  document when Typst's version changed? If none of this existed, say so and where the seer
  looked. *Feeds open 8, I3, D6, S3, S10.*

**Must not hold:** advice on a way round. **Numbers as:** whole counts; widths in units; a
refusal's words in full.

## Text card 4: fonts, settings and the pinned version

- **L140.** Where did the engine get its fonts: the machine, a folder, the save? How did a
  question name a font: by family name, or by the fingerprint card F gives? What happened when a
  font was missing, or another file of the same name was found: a stand-in font (which), a
  refusal (give its words), lines that moved? What happened to a letter the font did not hold?
  The newer engine kept a placing out of its plain copy "because it depends on the fonts on the
  computer": which faults followed from that? *Feeds S1, S4, F3, R10.*
- **L141.** How was Typst's version pinned? Was Typst used as released, or changed, or called
  through inner interfaces not meant for outside use? List each change of version that was
  made: how many lines or pages moved and by how much, what in the old code had to change, and
  which saved things were refused after it. Card P says a template's measured line height named
  the engine that measured it: what was that, and why were two versions of it refused?
  *Feeds F3, S3, H14, R8, open 6.*
- **L142.** Which settings were stated to Typst for every text (language, hyphenation,
  justifying, leading, a paragraph's lone first or last line), and which were left to Typst's
  own defaults or to rules the old system wrote in Typst source? Which faults came of a default
  or such a rule beating what the author set (P8-449, P8-614), or of a setting that moved lines
  but was in no fingerprint (ST-32)? Where did the hyphenation and line-breaking tables come
  from, and were they pinned? *Feeds S1, S4, F3, D13.*

**Must not hold:** the list of outside code copied out whole. **Numbers as:** versions as
written; counts of lines and pages moved; distances in units.

## Text card 5: the caret, the selection and typing

- **L143.** How was a click turned into a place in the text, and a place into a caret on the
  screen: from the answer's shapes and ranges, from advances, or by asking the engine again? In
  which number type? What was done where one shape stood for several letters, where one letter
  took several shapes, at the end of one line and the start of the next, in an empty line or
  frame, and in text that runs right to left? Give the tests, and the faults beyond F-04.
  *Feeds S2, S5, A7.*
- **L144.** How were the boxes of a selection worked out from the lines? Was copied text taken
  from the stored text by its range, or built from the drawn shapes, and then with what for a
  joined letter or a hyphen the line breaker added? Shape card 6 says the PDF export put real
  letters back in place of outlines: how was a letter matched to its outline, and which pages
  failed the match? *Feeds S2, T5, E4, blind read 7.1.*
- **L145.** After one typed letter, what did the author see before the engine's answer came:
  nothing new, the old lines, or a guess? Door card 3 names a provisional layout of one region
  in the newer engine. From what was it worked out, and with which measure of a letter's width?
  How far, in units or in lines, could it stand from the settled answer, and what did the author
  see when the two differed? *Feeds S5, P3, A7.*

**Must not hold:** how a window drew a caret or a selection. **Numbers as:** places in text in
the old system's own count, named; distances in units.

## Text card 6: refusals, caches, tests and faults

- **L146.** List everything the engine could answer besides lines: text left over past the last
  frame, a word wider than its frame, a frame too short for one line, a fault inside Typst, a
  panic (P8-618). For each: the words the author met, whether the rest of the page was still
  shown, and whether the cause was named. Card E (L40) says text left over was reported and not
  refused: how, and to whom? *Feeds S2, S4, R10, H7.*
- **L147.** What was kept between two questions: whole pages, paragraphs, shaped runs, Typst's
  own memory of earlier work? Under which key? List every ingredient of each key. Which faults
  came of an ingredient missing from a key, beyond P8-228 and P8-233, and which of a key so wide
  that everything was set again? How was what was kept bounded and emptied?
  *Feeds A6, S4, P2.*
- **L148.** After one typed letter in a long text, how much was put to Typst again: the
  paragraph, the frame, the chain, every page? Give counts of paragraphs and pages, not times.
  What do the notes name as the cause where much was set again (P8-316 is known)? Did any code
  inside the engine stop early when a page ended as it had before? *Feeds P2, P4, S9, A6.*
- **L149.** Shape card 1 names the tests that ran one question twice. Beyond them: which tests
  held the engine's answer bit for bit, by a pinned fingerprint or a saved page, and which only
  nearly, with which tolerance? How many saved expected results were there, how were they
  renewed when Typst or the rules number changed, and did a person look at each? Did any test
  use a simpler line breaker or a fake in place of Typst, and what did such tests miss?
  *Feeds S8, S9, X7, X11, blind read 8.6.*
- **L150.** Which faults do the old tests, notes and ledger trace to setting text, to Typst or
  to the placer, beyond those named above? For each: the numbers, the trap, and the test that
  caught it or that none did. Where the notes themselves say the old system worked against
  Typst, give their words and what they blame. *Feeds section 11, S7, X6.*

**Must not hold:** more of a real document's text than a fault needs. **Numbers as:** whole
counts; tolerances in full; ledger rows by name.

## Considered and left out

- **How text, format marks, styles and places in text were stored.** Card I (L53 to L55) and the
  Document brief. L143 asks only how a place was found from the drawn shapes.
- **Whether settled lines were saved.** Card P (L83). Open ruling 6 is the owner's.
- **Two machines, two builds, threads, and the order of sums.** Shape card 1 (L106, L107). L141
  asks only what a change of Typst's version did.
- **The geometry of text round a shape.** Shape card 5 (L119). L135 asks only how the reaches got
  to the line breaker.
- **The round of a generated list, and its limit of 5.** Card K (L60). L137 asks only what Typst
  itself counted and reported.
- **An answer that came back for an earlier state.** Door card 4 (L98, L99).
- **Which frame, page or child page a text goes to once the engine has answered; table rows and
  their heights; synthetic dockets; when placing again may stop (proposal gap 3).** Step 9. The
  placement work list is not yet written. L134 and L148 ask only what was put to the engine.
- **How a window drew letters, a caret or a selection; the graphics card.** Step 10 (F4, P3).
- **What each importer read of another program's text, and the full PDF, EPUB and XHTML
  exports.** Steps 12 and 13. L138 and L144 ask only what crossed the engine's edge.
- **What Typst does inside.** A seer reads the old tree, not Typst's source. The trial of S10
  finds that out, not a look-back.
- **Timings of setting text.** B3 and P5 trust no figure from the old machine. L148 asks counts.
- **What the seam's question, answer, names or test cases should be, and any view on open
  rulings 6 or 8.** A seer reports what was, not what should be.

## Open rulings that hold up these steps

The guide's table (section 24) sets two open rulings against steps 8 and 11.

- **6.** Whether the engine's lines are saved as records or only kept as rebuildable answers, and
  whether Typst is used as it is or changed to work in units. Card P (L83) brings the old facts
  for the first half; L130 to L133, L138 and L141 bring them for the second.
- **8.** Whether anything besides WebAssembly runs in the app; Typst source written by the
  author would tie documents to Typst and cut across S3. L128 and L139 bring the old facts.
- Only the opening lines of section 11 are ruled, and S7 in outline. S1 to S6, S8 to S10, F2 and
  F3, which these two parts are built to keep, are labelled proposed.

## Gaps noticed in the guide

Each is for the owner or the lead to weigh. None is asked of a seer. The first bullet names
findings already written down elsewhere; the nine after it are new.

- **Already raised.** Blind read 8.1 (the distributor against S2), 8.2 (F3 against unchanged
  Typst), 8.5 (three senses of "shape") and 8.6 (what a seam case asserts, and what the placer
  "adds"); blind read 2.2 and 2.7 (text outside the linked text; who sets an equation); blind
  read 7.1 (letter outlines); proposal gap 2 (the words a shown number shows must be in S1).
- **1. S1 names nothing that text must flow round.** S10's trial flows text round a turned
  figure, and T7 gives the seam that figure's outer box. No rule says whether text flows round
  the box or the figure's own outline, with what clearance, or where that wish is stored.
- **2. S1 and S2 have no footnote.** S10's trial has one. No rule says whether the engine sets
  a footnote at the foot of the page or placement work does, or how the answer names its lines.
- **3. S2's answer cannot be drawn from.** It has no line height and no line for the letters to
  stand on, nothing for text left over (which is not a refusal), and it does not say which font
  and which shape in it a drawn shape is. It gives no place for a caret inside one shape that
  stands for several letters. This adds to blind read 7.1.
- **4. "The pinned fonts" of S1.** Section 9 lets the seam use only Numbers and Document. No rule
  says whether the question carries a font's bytes, its fingerprint or its name, which part
  fetches the asset, or what the engine answers when a font is missing. The Document brief
  stores a font family as a name (Fmt 1).
- **5. S4 against A6.** The engine "holds no document state", and A6 asks what its cache depends
  on. No rule says whether the engine may keep a cache, or whether that is placement work's.
- **6. The stand-in's letter widths.** It works in whole numbers and may use only Numbers,
  Document and the seam. No rule says where it gets the width of a letter. This adds to 8.6.
- **7. I13's fixed breaks.** No rule says what the engine does with a fixed line that is too wide
  in its own measure: squeeze it, let it pass the edge, or refuse.
- **8. Step 8 brings Typst into the build.** The Quick and Full budgets (B3) were set on an empty
  workspace, H14 asks a ruling for each piece of outside code, and the code standard's check
  fails on two versions of one crate. Blind read 8.4 names only the Deep budget.
- **9. The twin build of the seam against S10.** The roster builds the seam twice (W1); S10's
  trial is for the real engine and the seam "is fixed only after it". No rule says whether the
  trial runs before the twins start, or against each twin's seam.
