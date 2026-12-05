# Blind read of the build guide, draft 5

**Who asked and why.** The owner asked on 2026-12-05 for one fresh reader to read the whole
of `docs/BUILD_GUIDE.md` for contradictions, loose terms, orphans, label faults and rules no
test can prove. Three brief writers had met about 25 such places by accident.

**What was read.** Only `docs/BUILD_GUIDE.md`, draft 5, all 797 lines. Nothing else: not the
roster, the code standard, the briefs or the code. Where the guide points at another file
(the roster governs section 18), a finding may already be answered there.

**Not repeated.** The nine known items in the order (decimals, seals, the flip in "Angle",
the Numbers row, "unit" in C2, "snapshot", D1/D2/D4, lasting identity, rounding from a
double).

**How to read a finding.** Kind is one of C (contradiction), T (term), O (orphan), L (label),
K (checkability). "Fix" is the smallest wording change, not a design. Findings are ordered
by the first build step hurt, then by harm.

## Step 0

- **0.1 (C) X6, B2 against B7.** B2 puts X6 in the Deep gate, and X6 breaks the code on
  purpose. B7 says no file changes while a gate runs. Both cannot hold in one worktree.
  Fix: B7 says where planted faults are made (a copy), or excepts the gate's own planting.
- **0.2 (C) Section 9 notes against the section 9 table and H8.** "Any part may also use
  the plain types of Numbers and Document" contradicts the rows: Numbers may use
  "Nothing", script host and window only "The door". Read literally, Numbers may use
  Document. "Plain types" is not defined, so the H8 test cannot be written. "A part's own
  tests may use the stand-in engine" is a second exception H8 does not mention.
  Fix: define "plain types" in section 2 and say H8 allows exactly these two exceptions.
- **0.3 (C) B6 against B3.** The watchdog reports after three minutes of silence. The
  budgets are 30, 60 and 180 seconds, so a gate is over budget before the watchdog can
  speak. Fix: tie the silence limit to the budget, or say the watchdog is for hangs only.
- **0.4 (C, L) X6 against B3.** X6 (proposed) wants a planted fault for every rule a
  part's tests cite, with a list per part. B3 (ruled 2026-12-04) plants only in code a
  change touches. The per-part list of X6 then has no gate that completes it.
  Fix: X6 says when the full list is made and which gate, if any, keeps it.
- **0.5 (C) B7 against itself.** "A running gate is never killed" and "a gate that hangs
  is ended only on the owner's or the supervisor's word". Fix: "never by an agent".
- **0.6 (C) M2, M3 against M1.** The project map is of a project, not of the code, so it
  cannot be "a saved map out of date" in the gate, nor have a per-change difference.
  Fix: M2 to M5 say "the three code maps".
- **0.7 (L) B3 rests on B2.** B3 is ruled and names Quick, Full and Deep, which only B2
  (proposed) establishes. Fix: mark B2's three gates ruled in outline, or ask.
- **0.8 (L) Header against B3 and B7.** The header lists rulings of 2026-12-03 only. B3
  holds a ruling of 2026-12-04 and B7 a second one of 12-03 that the header omits.
  Fix: date the header to the last ruling, or drop its list.
- **0.9 (T) A1.** "The old repository is kept for look-backs. Its name is
  `verity-rebuild`." "Its" reads as the old repository. Fix: "The new one is named".
- **0.10 (K) H7, H9, H10.** Section 19 opens "a rule a tool can check is checked by a
  tool". No lint can show "no panics in the core" (indexing, arithmetic, outside code in
  the text engine), "one subject" per file, or "plain words". Fix: say which H rules are
  tool-checked and which a reader checks.
- **0.11 (O) X6 has no role.** The table in section 18 gives nobody the planting of
  faults; the builder "writes the part and its tests". The roster may answer this.
  Fix: one row, or a pointer.

## Step 1

- **1.1 (C) N1 against N7; "unit" against "grid step".** Section 2 says the unit is the
  grid step, and N1 says a length is a whole number of units. On N7's finer grid a length
  is a whole number of 1/1,024 units. T1 ("offsets in units"), S2, S6, I5 and the section
  6 table all say "units", yet I12 brings a drawing in on the finer grid. This is not the
  C2 sense. Fix: name the fine step in section 2 and say which rules mean "the level's
  own grid".
- **1.2 (C) N7 against section 1.** Section 1 says a child page "may use a finer grid of
  its own". N7 fixes one grid of 1,024 steps. Neither says whether a child of a child is
  finer again. Fix: one sentence in N7.
- **1.3 (L) N7.** Section 1 is ruled and already promises the finer grid; N7 is proposed
  "from the nesting prototype". Section 25 says N7 is built at step 1, yet no open ruling
  holds step 1. Fix: an open ruling for N7 holding step 1, or a ruled-in-outline label.
- **1.4 (C) N6 and the section 6 table against T7.** N6 and the table say right angles
  and half turns are worked in whole numbers, exactly. T7 says the outer box of a turned
  object is worked by shape work in strict doubles and rounded outward. A box turned 90
  degrees falls under both. No part is named for the whole-number turn (Numbers has no
  points; shape work is strict doubles). Fix: T7 excepts N6's cases and names their part.
- **1.5 (O) N5 gives no form for an angle.** N4 gives a ratio its width, sign and lowest
  terms. N5 gives an angle no width, range or single form (is 360 degrees equal to 0?),
  though G1 says whole numbers are compared. N1 likewise does not say a length is signed.
  Fix: one sentence each.
- **1.6 (C) N2 against N4 and N7.** N2 says 128-bit working means "nothing overflows".
  N4 and N7 say a result that will not fit is a refusal, and T2 and T3 combine several
  levels fresh, where three 64-bit factors pass 128 bits. Fix: N2 says "one product of
  two 64-bit numbers cannot overflow; anything that will not fit is a refusal".
- **1.7 (O) The "Scale" row of the section 6 table.** A length times a ratio is rarely
  whole. The row says "128-bit whole numbers" and names no rounding, though N3 says every
  rounding is named. Fix: the row says where the named rounding falls.
- **1.8 (K) N3.** "Every rounding is a named rounding." Whole-number division rounds
  silently, and H5 covers only conversions between types. No hygiene rule or test can
  show N3. Fix: a lint line in section 19 against bare division on lengths.
- **1.9 (L) Ruled rules resting on proposed ones.** G1 (ruled) cites F6 (proposed). F1
  (ruled) cites F2 (proposed; open 6) and "the core", which only the proposed table of
  section 9 defines; G5 (ruled) rests on the same table. X10 (ruled) tests "nestings",
  which rest on D3 and N7 (proposed). O4 (ruled in outline) needs O5's rendition
  (proposed). Fix: mark each as "ruled; rests on ..." or rule the rule beneath.
- **1.10 (L) Section 24 is uneven.** R8 and R11 have open rulings (5, 14) that ask only
  whether a proposed rule is accepted. N6, N7, T1 to T7 and every other proposed rule
  have none, though section 25 wants the whole guide ruled before step 1. Fix: say what
  earns a row in section 24.

## Step 2

- **2.1 (O) Section 6 belongs to no part.** The table of section 9 gives Numbers
  "lengths, ratios, decimals, angles" and Document "section 7". Nobody holds the six
  parameters or the fresh combining of T2 and T3. T1 also fixes no order for applying
  the six and no point to turn about; only I7 mentions "the same fixed order". The
  table's "Set a size" stores a size that is not among the six and that no D rule gives
  an object. Fix: name the holder in section 9; add order, centre and size to T1.
- **2.2 (O) Text that is not linked text has no owner.** Linked text is "the text a
  docket owns", one per docket. Captions, table cells, footnotes and running heads are
  text too; no rule says who owns them or whether they go through the seam (S1 says "the
  docket's text"). Two stories on one page also seem to need two dockets, but D1 gives a
  page to one docket. Fix: one D rule on text outside the linked text.
- **2.3 (T) Frame, figure, placement.** A frame is "a box on a page that holds text or a
  picture". A placement is "one appearance of a source on a page" with its own six (D14).
  A picture is thus held two ways. T3 lists group, placement and child page as holders
  of six and leaves the frame out, yet N5 covers "every object that can be transformed".
  Fix: say whether a placement sits in a frame, and whether a frame has six.
- **2.4 (C) C1 against C4.** C1 (ruled): a value "changes only through records". C4: a
  formula's answer "is not a record", and section 2 says a formula works a value out.
  A worked-out value therefore changes with no record. Fix: C1 says "a stored value".
- **2.5 (L, C) F1 against open 7.** F1 (ruled) says the core computes only in whole
  numbers and "that covers ... values". Open 7 asks whether formulas may use doubles.
  F2 says doubles have "exactly four jobs" and carries no "open 7". Fix: label F1 and F2
  "open 7", or close 7 as answered by F1.
- **2.6 (L, C) C1 against open 11.** A live value is a value (section 2), so C1 (ruled)
  already says its change makes a record. Open 11 asks that very question. C1 carries no
  "open 11". Fix: label C1, or close 11.
- **2.7 (O) The equation.** D6, D11, I3, S10, E2 and X13 rely on an equation object. No
  D rule establishes it, section 2 does not define it, and no rule says who typesets it:
  S1 hands the engine inline objects "each with its size". Its stored form waits on open
  8, which is marked for steps 5, 8 and 12 but first hurts steps 2 and 3. Fix: a D rule,
  and add steps 2 and 3 to open 8.
- **2.8 (O) The formula's form.** C4 stores a formula "as an instruction"; E6 sends it
  out "as script". No rule and no open ruling says what a formula is written in. Open 15
  covers only authoring scripts. Fix: an open ruling holding step 2.
- **2.9 (C) D8 against F6.** D8 and section 2 call extension data "typed". F6 says it is
  "bytes the core never reads, so it may hold anything". Typed by whom, checked by whom?
  Fix: drop "typed", or say the type is a label the core stores and does not check.
- **2.10 (O) Things the document must hold that no D rule gives.** Tables (defined;
  used in D11, O5, E2), footnotes (defined; needed by S10 at step 8), assets (defined;
  where their bytes live is unsaid, though G6 and O4 need them offline), numbering
  ("a number if asked" in I3, "numbered caption" in C5), the page number a parent page
  repeats (section 2), and the rendition's stored form (O5). Section 7 ends by saying
  such things are settled early because adding them later changes what is saved.
  Fix: one D rule each, or a line saying which step adds each.
- **2.11 (L) Open 12 holds the wrong step.** If a synthetic docket's split is saved or
  seen by the user (open 12 asks both), Document and Record change at step 16, after the
  save is published (E1). Fix: P2 says the split is never saved, or 12 holds step 2.
- **2.12 (C) Document against placement work in section 9.** Document holds section 7,
  which includes frames and child pages. Placement work's "Holds" column lists "frames,
  child pages" again. Fix: placement work holds "the placing of" them.
- **2.13 (T) "Object" is never defined.** It is the commonest noun in sections 4 to 8
  and in the definition of outer box. "Child" (I10, V7) is used apart from "child page".
  "Description" (D10, O5, E1) has three uses. Fix: three lines in section 2.
- **2.14 (T) Words in two or more senses.** "Format": a text format (style, format
  mark) and a file format (G5, package). "Placement": an appearance of a source (D14),
  an object's position (V2, O6, X14) and the part "placement work". "View": the chosen
  view of a source, the reader's view, a view of a solid model (I4). "Sealed": a seal's
  fingerprint and "sealed off" (text engine, WebAssembly). "Reader": a person reading an
  export (C6) and a program (reader's view, reading aloud). "Value": the defined sense
  and any stored number (T6, I11, R12; E4 is unclear). "Role": D9 and section 18.
  "Author", "editor" and "user" all name the person at the window; none is defined.
  Fix: pick one word per sense; H10 depends on it.
- **2.15 (T) Defined but used by no rule.** "Master docket" (what makes it the master?),
  "diary", "page journal" and "asset journal" (named only in G4), "cache" (only in A6),
  "distributor" (only in section 9). Fix: a rule for each, or remove.
- **2.16 (K) D3.** "Nests to any depth" cannot be shown by a test; X10 repeats nestings
  but names no depth. Fix: name the depth the test must reach.

## Step 3

- **3.1 (C) R8 against G4, R3 and T6.** R8: "new code never has to replay old records".
  G4: everything can be rebuilt from the journal. R3 and T6: undo adds a record that
  puts back values stored in the earlier record, which means reading old records. Also,
  a project saved by the earlier version has records after its last snapshot unless a
  snapshot is taken at every save, and the old program cannot know an upgrade is coming.
  Fix: R8 says who takes the snapshot and when, and what "replay" leaves out.
- **3.2 (C) R12 against G4, O2 and E4.** A clean copy holds "none of the history". G4
  says the journal is the truth; O2 keeps a plugin's inputs in the journal; O8 says a
  save never drops a source; E4 traces a PDF to "the revision". Fix: R12 says what
  journal a clean copy starts with and what of O2 it keeps.
- **3.3 (O) The save file has no rule.** It is in the Record row and in step 3, and E1
  describes it for outsiders, but no R rule says what it holds, when a record reaches
  the disk, or that it must leave room for the reader's view (V1, step 15) and a
  signature (V8, step 18). E1 belongs to step 3 and is named by no step. "Save" is both
  the act and the file. Fix: one R rule; name E1 in step 3.
- **3.4 (C) E1 against the seal and V4, V5.** E1 promises an example "another program
  can read, change and write". A seal makes "any later alteration show", and V5 treats
  an altered file as an outside edit to be offered through the view only. Fix: E1 says
  the only writable way in is the view (as its last sentence half says) or the tool.
- **3.5 (L) Rules that wait on open 6 without saying so.** S2, S4 ("writes no records"),
  S6, T7 and the "Text" row of the section 6 table all assume the lines are not saved.
  F3 pins a Typst that open 6 may change. Only S1, S7, F2 and I13 carry the label.
  Fix: add "open 6" to these; open 6 also touches step 9.
- **3.6 (O) The lists worked out from the journal.** Page journal, asset journal, diary
  and the plugin's journal (O3) have no rule, no part in section 9 and no step. Whether
  a plugin's journal travels in the save is unsaid. Fix: a line in section 8 and a row.
- **3.7 (C) G1 against V3.** G1: what is sealed is whole numbers, extension data being
  "the one thing" excepted. V3 seals the reader's view, which is written in doubles.
  Fix: G1 names the view as a second exception, or says "sealed in records".
- **3.8 (K) R9.** "A document is never stranded" and "at most one question" cannot be
  proved against every kind of damage (X8 wants every item). V6 asks the user to accept
  outside changes at opening, a second question. Fix: list the damage cases tested.

## Step 4

- **4.1 (C) F4 against T4.** F4: free doubles are for drawing and live interaction, and
  "nothing drawn is ever read back into the document". T4 commits a drag's result on
  release. Fix: F4 says "except the one release of T4".
- **4.2 (O) An outside program's way to the door.** O11 and section 9 say a separate
  program "talks to the door from outside". The door is a crate; no part gives the
  channel, and G6 rules out a server. Fix: say it is the command-line tool, or name it.

## Step 5

- **5.1 (O) The door calls the script host with no seam.** Section 9: the door passes a
  request to the script host, which may use the door; the door may not use the script
  host. The text engine has the text seam for this; the script host has nothing. Fix: a
  row or a line saying where the script host's question and answer live.
- **5.2 (C) C9 against C5 and C8.** C5's script runs once as a grouped edit; C8 says it
  is never run again on reopening. C9 speaks of a "missing script" whose "last recorded
  results stand", which fits a script that is run again and again. Fix: say which kind
  C9 means.
- **5.3 (O) C7's grant.** "No files, network or clock unless granted": nobody is named
  as granting, and no record of the grant is required. Fix: one clause.
- **5.4 (T) "Script".** Section 2 says the script host runs scripts. C7 says a reader
  interaction, also script (E6), does not run there. Fix: "authoring scripts".

## Step 6

- **6.1 (O) The package installer has no step.** It is an outside item in section 2 and
  section 9. Step 6 needs "one small package" installed on one of two installations.
  Fix: name it in step 6.
- **6.2 (K) O5, O7, O8.** "Every result is saved in a form ordinary Verity understands"
  and "never silently" regenerates: X14 tries one package twice. Nothing checks every
  result. Fix: say the door refuses a specialised object that has no rendition.

## Step 7

- **7.1 (O) T5's "turning text into outlines".** Shape work bakes, but may not use the
  text engine, and S2's answer gives positions and text ranges, not letter outlines. S3
  keeps font handling inside the engine. Fix: say whether the seam's answer carries
  outlines; the window and the PDF exporter need the same.

## Step 8

- **8.1 (C) Distributor against S2.** Section 2: the distributor "sends linked text into
  frames" and lives in placement work (step 9). S1 and S2: the engine takes all the
  frame shapes and answers "which frame" each line is in. Both do the same job, and the
  step 8 trial page needs it before step 9. Fix: say what is left for the distributor.
- **8.2 (C, K) F3 and S4 against unchanged Typst.** F3 asks for Verity's own sine and
  cosine, no fused multiply-add and fixed order in all strict code. Typst is outside
  code, exempt from H3 to H7 but not from F3. X11 builds twice on one machine and so
  cannot show "every machine gets the same answer". Fix: F3 says what is asked of Typst,
  and carries "open 6".
- **8.3 (C) S9 against B2.** B2: Quick checks the changed crate "and what uses it". S9:
  Quick for an engine change runs "only" the engine's tests and the seam cases, though
  the program uses the engine. Fix: B2 says "except S9".
- **8.4 (K) B3's Deep budget.** From this step Deep must hold X11 (a second build of
  the strict crates, Typst among them), later X13, X14 on two installations and X15, in
  180 seconds raised only by ruling. Fix: say X11 to X15 are timed apart, or expect the
  ruling.
- **8.5 (T) "Shape".** "Frame shapes" (S1), "the shapes drawn" for letters (S2, placer),
  "combining shapes" (T5) and "shape work". Fix: a word for the drawn letter-shape.
- **8.6 (K) S8, S7.** S8 does not say what a seam case asserts; a simple whole-number
  breaker cannot give Typst's lines, so the cases can only check form. S7's placer "adds
  what Typst cannot express" names nothing. Fix: one line each.

## Step 10

- **10.1 (O) The selection and scripts.** C5: in the app the script's list "is the
  selection". The selection "is not part of the document" and lives in the window; a
  script reaches only the door (G2). Fix: say the window passes the list as an input.

## Step 13

- **13.1 (C) E6 against C3.** C3 works values in whole numbers, ratios and decimals. E6
  sends formulas out "as script" to browsers and e-book readers, which reckon in
  doubles. The reader's answer can then differ from Verity's. Fix: E6 says how the
  exported script keeps C3's arithmetic, or that it may differ.
- **13.2 (O) ODF.** E6 is labelled "open 9 for ODF" but never mentions ODF, and no rule
  does. Fix: a sentence in E6 or drop the label.
- **13.3 (T) "Revision".** E4 traces a PDF to "the revision"; section 1 and X13 use the
  word too. It is not defined and no rule says how one is named. Fix: define it.

## Step 15

- **15.1 (C) V6 against X15.** V6: the user previews and accepts each outside change.
  X15: Verity opens the file "and the change must have been applied exactly once", in a
  gate with no user. Fix: X15 says the test accepts through the command-line tool.
- **15.2 (K) V3.** An outside tool that follows the published description can rewrite
  the view's own seal, so "Verity can tell whether it was altered" holds only by V5's
  comparison. X15 does not say whether the tool updates the seal. Fix: say so in X15.

## Count by step

| Step | Findings |
|---|---|
| 0 | 11 |
| 1 | 10 |
| 2 | 16 |
| 3 | 8 |
| 4 | 2 |
| 5 | 4 |
| 6 | 2 |
| 7 | 1 |
| 8 | 6 |
| 10 | 1 |
| 13 | 3 |
| 15 | 2 |
| Total | 66 |

By kind, counting a finding once under its first letter: contradictions 24, terms 8,
orphans 17, labels 9, checkability 8.
