# Blind read of the guide: triage of the step 2 and step 3 findings

**Who asked and why.** The owner asked on 2026-12-05 for the 24 findings of
`docs/reviews/GUIDE_BLIND_READ.md` that first hurt step 2 (Document) and step 3 (Record) to
be sorted before those two briefs are written. The blind reader saw only the guide. This
file tries to disprove each finding and says where each one already stands.

**What was read.** `docs/BUILD_GUIDE.md` (draft 5), `docs/AGENT_ROSTER.md`,
`docs/CODE_STANDARD.md`, `docs/briefs/DOCUMENT_GUIDE_GAPS.md`,
`docs/briefs/RECORD_GUIDE_GAPS.md`, `docs/briefs/DOCUMENT_LOOKBACKS.md` and
`docs/briefs/RECORD_LOOKBACKS.md`. `docs/briefs/DOCUMENT_BRIEF.md` did not exist when this
was written, so no decision of that brief is counted. For finding 2.16 only, two lines of
`docs/briefs/NUMBERS_BRIEF.md` and `docs/briefs/NUMBERS_GUIDE_CHANGES.md` were looked up.

**The four verdicts.** *Disproved:* the guide's own words do not say what the finding
claims, or both rules can hold. *Answered elsewhere:* the roster or the standard settles it.
*Already listed:* a gap in one of the two gaps files covers it, in full or in part. *Open
and new:* real and in no list. "Document gap 6" means gap 6 of `DOCUMENT_GUIDE_GAPS.md`;
"Record gap 2" means gap 2 of `RECORD_GUIDE_GAPS.md`. Everything proposed here is a
proposal, not a ruling.

**Counts.**

| Verdict | Count | Findings |
|---|---|---|
| Disproved | 2 | 2.4, 3.4 |
| Answered elsewhere | 0 | none |
| Already listed, in full | 2 | 2.12, 3.8 |
| Already listed, in part | 12 | 2.1, 2.2, 2.5, 2.10, 2.11, 2.15, 3.1, 3.2, 3.3, 3.5, 3.6, 3.7 |
| Open and new | 8 | 2.3, 2.6, 2.7, 2.8, 2.9, 2.13, 2.14, 2.16 |
| Total | 24 | |

The roster and the code standard settle none of the 24. The standard's line "Anything
published is different: a field in the save file" bears on 3.3, and Record gap 5 already
cites it. Two disproofs (2.4 and 3.4) each leave a small real question behind, which is
said under the finding.

## Step 2 findings

### 2.1 Section 6 belongs to no part. Already listed, in part.

- **Checked.** The quotes are right. Section 9 gives Document "Section 7, plus values and
  formulas"; no row names section 6. T1 gives no order and no point to turn about. The
  table's "Set a size" stores "Size in units", which is not among T1's six.
- **Covered.** Document gap 2 asks for the size, the order of the six, the point a turn or
  scale acts about, and the skew's axis. Document gap 6 recommends "Document stores every
  object and its parameters", which names the holder of the six.
- **Left.** Which part does the "fresh" combining of T2 and T3, and in what numbers. The
  table says only "Combined fresh each time". See new Document gap A.

### 2.2 Text that is not linked text has no owner. Already listed, in part.

- **Checked.** Section 2: "Linked text: the text a docket owns. It flows through that
  docket's frames in order." D1: "A docket owns its pages and its linked text." S1 asks
  with "the docket's text". The finding holds for table cells, footnotes and running heads.
  It is weaker for captions: section 2 says a caption "is the text that belongs to" a
  figure, and O6 says Verity owns an object's caption. Where that text is stored is still
  unsaid.
- **Covered.** Document gap 6 lists tables, footnotes and captions as defined things with no
  rule. L45 asks "where did a cell's text live" and L53 how flowing text was held.
- **Left.** Whether a docket has one linked text or several (two stories on one page), and
  where text outside the linked text is stored. See new Document gap B.

### 2.3 Frame, figure, placement. Open and new. Blocks the Document brief.

- **Checked.** Section 2: a frame is "a box on a page that holds text or a picture"; a
  placement is "one appearance of a source on a page". D14 gives each placement "its own
  six parameters and its own crop". T3 names "a group, a placement and a child page" and
  not the frame. D1 makes a frame an object ("frames and other objects"), and N5 applies to
  "every object that can be transformed". No words say whether a frame can be transformed
  or whether a placement sits in a frame.
- **Near it.** Document gap 2 speaks of "an object" and would give a frame six if ruled so.
  L51 asks about "a picture in its frame". Neither asks the question itself.
- **Choices.** See new Document gap C.

### 2.4 C1 against C4. Disproved.

- **Words.** C1: a value "changes only through records". C4: a formula is "worked again
  whenever its inputs change. Its answer can be thrown away and is not a record." Section
  2: "A formula works one value out from others." The others are values, which by C1
  change only through records. So a worked-out value changes only when a record has
  changed an input. C1 does not say "by a record of its own", and C4 does not say the
  answer changes with no record behind it. Both hold.
- **Weakness of this disproof.** It reads "through records" as "because of a record". It
  also fails for one case: a formula fed by a live value, which is open ruling 11 (see
  2.6). The finding's fix, "a stored value", costs nothing and would end the doubt.

### 2.5 F1 against open 7. Already listed, in part.

- **Checked.** F1 (ruled): the core "computes only in whole numbers", and "That covers the
  document, the records, placement work and values." F2: strict doubles are for "exactly
  four jobs", none of them formulas, and its label is "open 6 for line breaking" only.
  Open 7 asks "Whether formulas may also use doubles through a named rounding." C3 carries
  "open 7"; F1 and F2 do not. The finding holds.
- **Covered.** Document gap 7 says open ruling 7 "must be answered before the Document
  brief".
- **Left.** Gap 7 does not say that a yes to open 7 changes a ruled rule (F1), F2's count
  of four and lint H3. See new Document gap D.

### 2.6 C1 against open 11. Open and new. Blocks the Record brief.

- **Checked.** Section 2: "A live value is one fed from outside the document by a plugin",
  so it is a value. C1 (ruled): a value "changes only through records". O2 (ruled): "A
  plugin's inputs and results are recorded in the project journal". Open 11 asks "Whether
  a live value changing counts as an edit, and so makes a record." C1 has no "open 11"
  label; only O10 has. Two ruled rules already answer the open question, or the open
  question unsettles them. Not disproved.
- **Near it.** `RECORD_LOOKBACKS.md` lists ruling 11 among those holding step 3 (L64). No
  gap puts the clash to the owner.
- **Choices.** See new Record gap A. It also touches the Document brief: whether a live
  value has a stored present value.

### 2.7 The equation. Open and new. Blocks the Document brief.

- **Checked.** Section 2 names an equation only as an example ("Inline object: ... such as
  an equation"). D11 and X13 refer to one; I3 says "An equation remains an equation. Its
  source is kept" and is labelled open 8. No D rule says what the document stores for an
  equation. S1 gives the engine inline objects "each with its size", and no rule says who
  works that size out. Open 8 is set against "Steps 5, 8 and 12". Not disproved.
- **Near it.** Document gap 6 lists groups, tables, footnotes, captions, notes, assets and
  renditions. The equation is not among them. L46 asks about inline objects in general.
- **Choices.** See new Document gap E.

### 2.8 The formula's form. Open and new. Blocks the Document brief.

- **Checked.** C4: a formula "is stored as an instruction". E6: formulas "go out as
  script". Open 15 asks only "What language an author writes a script in". Section 12
  says the three kinds of code "are kept apart". No rule or open ruling names what a
  formula is written in. Not disproved.
- **Near it.** Document gap 7 covers the types of a value and open 7, not the formula's
  form. L60 asks how the old code stored such an instruction.
- **Choices.** See new Document gap F.

### 2.9 D8 against F6. Open and new, as a loose term. Blocks the Document brief a little.

- **Checked.** As a contradiction the finding is weak: D8 itself says the core "keeps safe
  and does not read" the data, which agrees with F6's "bytes the core never reads". Data
  can be typed by its package and unread by the core. But the word "typed" (D8, and
  "Extension data" in section 2) has no meaning on the page: no rule says what the type
  is, who sets it, or whether the core stores it. Document must store it or not.
- **Near it.** L48 asks "How was it typed and stored". No gap asks the owner.
- **Proposal.** See new Document gap G.

### 2.10 Things the document must hold that no D rule gives. Already listed, in part.

- **Checked.** Tables, footnotes and assets are defined in section 2 and have no D rule.
  I3 has "a number if asked" and C5 "a numbered caption"; section 2 has parent pages
  repeating "page numbers"; O5 saves "a rendition, with its description". None has a rule
  for its stored form.
- **Covered.** Document gap 6: "section 7 needs one short rule each for a group, a table, a
  footnote, a note and an asset". L56 asks where an asset's bytes lived.
- **Left.** Numbering, the page number, and the stored form of a rendition. Gap 6 names
  renditions under "Missing" but its recommendation gives them no rule. See new Document
  gap H.

### 2.11 Open 12 holds the wrong step. Already listed, in part.

- **Checked.** The finding overstates one thing: open 12 asks "how large is too large,
  whether the user sees them, and where the split falls". It does not ask whether the
  split is saved. But no words say it is never saved. Section 2 calls a synthetic docket
  "a smaller working piece", and section 9 has placement work hold "synthetic dockets".
- **Covered.** Document gap 6 recommends "Placement work stores nothing; it works out where
  things go." If ruled, a synthetic docket is never stored.
- **Left.** That line does not name synthetic dockets, and "whether the user sees them"
  could still lead to a split the author sets, which would be saved. See new Document
  gap I.

### 2.12 Document against placement work in section 9. Already listed, in full.

- **Covered.** Document gap 6: "Frames and child pages appear both there (D1, D3) and under
  'Holds' for placement work", with the recommended line for section 9. Nothing is left.

### 2.13 "Object" is never defined. Open and new. Blocks the Document brief.

- **Checked.** Section 2 has no entry for "object". It is used in D1, D4, D6, D8, T7, R2
  and the definitions of group, table, inline object and outer box. "Child" stands alone
  in I10 ("each become a child with its own six") and V7 ("moving its children twice").
  "Description" is what D10 gives a thing, what O5 saves with a rendition, and what E1
  publishes for the save. Not disproved.
- **Near it.** Document gap 1 asks what "every object" carries without saying what counts
  as one. L44 asks the seers for "every kind of object a page could hold". The standard
  asks for "Whole words from the guide's word list" and so depends on the answer.
- **Proposal.** See new Document gap J.

### 2.14 Words in two or more senses. Open and new. Blocks the Document brief in part.

- **Checked.** Each pair is on the page. "Placement": D14 "any number of placements", and
  V2 "an object's own placement", O6 "an object's placement", X14 "the editor's
  placement". "Format": section 2 "a named set of formats", and G5 "Formats ... live
  outside it". "View": "the chosen view" of a source, "Reader's view", I4 "a view of a
  solid model". "Role": D9 and the table of section 18. "Author", "editor" and "user" all
  act at the window (C5, O7, V6). Not disproved.
- **Near it.** Document gap 7 settles only "unit". Record gap 3 settles only "snapshot".
  The roster uses "Role" in its own sense and does not settle the clash.
- **What blocks.** Only the words Document stores under: placement, format, view, role,
  value. The rest is wording for the guide. See new Document gap K.

### 2.15 Defined but used by no rule. Already listed, in part.

- **Master docket.** Covered by Document gap 5 ("What the master docket is for").
- **Diary, page journal, asset journal.** Covered by Record gap 8.
- **Cache.** Disproved by the finding's own words: A6 is a rule, and it says a brief states
  "what its cache depends on".
- **Distributor.** Left, but it hurts step 8 or 9, not steps 2 or 3. Finding 8.1 carries
  it. No new gap here.

### 2.16 D3, "nests to any depth". Open and new. Blocks the Document brief a little.

- **Checked.** D3: "A child page nests to any depth." X10 repeats "hundreds of moves,
  zooms, nestings, undos and redos", which counts repeats and names no depth. X8 wants a
  "never" checked "against every item". No depth is named. No rule refuses a child page
  that holds itself.
- **Near it.** The Numbers brief (decision 11) and `NUMBERS_GUIDE_CHANGES.md` propose that
  nesting deeper than two levels "is first proved at step 9". That says when, not how
  deep, and Document's own tests still need a depth and a rule for a loop.
- **Choices.** See new Document gap L.

## Step 3 findings

### 3.1 R8 against G4, R3 and T6. Already listed, in part.

- **Checked.** R8: "new code never has to replay old records". G4: everything "can be
  rebuilt from" the journal. T6: a lossy change "stores the earlier values in its own
  record. Undo puts them back." The clash is on the page.
- **Covered.** Record gap 2 puts R8 against R3, R4 and G4 and gives three choices; its
  choice (a) answers the undo part ("undo stops at the snapshot, and says so").
- **Left.** R8 says "A snapshot is taken at each upgrade of the program" and that an older
  project "opens from its latest snapshot". Records made after that snapshot, by the old
  version, are not spoken for, and the old version cannot know an upgrade is coming. Gap
  2 does not ask who takes the snapshot or when. See new Record gap B.

### 3.2 R12 against G4, O2 and E4. Already listed, in part.

- **Checked.** Section 2: a clean copy holds "the present state and none of the history".
  The O8 part of the finding is disproved: O8 forbids dropping "its source when saving",
  and a source is present state, not history. The G4, O2 and E4 parts hold.
- **Covered.** Record gap 6 puts R12 against G4 and recommends "a new project whose journal
  starts with one snapshot and a fresh chain".
- **Left.** Whether the inputs a plugin recorded under O2 go into the copy (results are
  present state; inputs may be history), and whether a PDF made before the copy can still
  be "traced to the revision" (E4) from the copy. See new Record gap C.

### 3.3 The save file has no rule. Already listed, in part.

- **Checked.** "The save file" is in Record's row and in step 3. Section 8 has no rule for
  it. E1 is named by no step of section 10. "Save" is an act in O8 ("when saving") and a
  file in V1 ("A save may carry").
- **Covered.** Record gap 5 asks when the save's form becomes published and what a record
  must carry for shared work and signing. Record gap 11 and open 3 ask how much a crash
  may lose. L73, L79 and L83 ask the seers when records reached the disk and what else
  the save carried.
- **Left.** No gap asks for the rule itself: what the save file holds, when a record
  reaches the disk, that it leaves room for the reader's view (V1), and which step owns
  E1. See new Record gap D.

### 3.4 E1 against the seal and V4, V5. Disproved.

- **Words.** E1 calls the view's writable fields "a second way in", so the save's own
  facts are the first, and E1 means both. Section 2: an actor may be "another program",
  so a record made by one is foreseen. A seal makes "any later alteration" show; a new
  record added with its own seal alters no earlier record. V5 says "If the view was
  altered, another program edited the file"; it does not say the view is the only way in.
  All four can hold.
- **What the disproof leaves.** No rule says whether an outside program may add records to
  the save itself, how it seals them, or whether the user previews them as V6 requires
  for the view. See new Record gap E, an addition to Record gap 1.

### 3.5 Rules that wait on open 6 without saying so. Already listed, in part.

- **Covered.** Record gap 10 asks for S4 to be marked "(open 6)".
- **Disproved in part.** S2 lists what the answer holds and S6 says what a text frame is
  to other parts; neither says whether lines are saved. T7 says the outer box "is a
  rebuildable answer, not a record"; it speaks of boxes, not lines. F3 pins the "Typst
  version"; a changed Typst can be pinned as well as an unchanged one.
- **Left.** The "Text" row of the section 6 table. Its column "Stored in the record" lists
  "The text, its styles and format marks, and the frame shapes" and no lines, so it
  answers open 6 without the label. See new Record gap F.

### 3.6 The lists worked out from the journal. Already listed, in part.

- **Covered.** Record gap 8 adds the page journal, the asset journal and the diary to
  Record's row as rebuildable answers. L66 and L83 ask the seers.
- **Left.** The plugin's journal (O3). G4 says the document "never depends on" it. Whether
  it travels in the save, and whether a clean copy carries it, is unsaid.
  `RECORD_LOOKBACKS.md` leaves O3 to step 5, but the save's contents are fixed at step 3.
  Carried in new Record gap D.

### 3.7 G1 against V3. Already listed, in part.

- **Checked.** G1: what is "sealed" is whole numbers, and extension data is "the one
  thing" carried unread. V1: the view is "written in strict doubles". V3: it carries "a
  seal of itself". Section 2: a seal is "a fingerprint of a record", and F5 says the view
  is not a record. So V3's second seal is over doubles and is not a seal as defined. G1
  lists "saved in records" and "sealed" as two things, so "sealed" cannot be read as
  "sealed in records" from the words. Not disproved.
- **Covered.** Record gap 1 ("Seals have no rule") names V3 and asks what a seal covers.
- **Left.** Gap 1's recommendation speaks only of records. See new Record gap G.

### 3.8 R9 cannot be proved. Already listed, in full.

- **Covered.** Record gap 9 proposes the proof: "a file damaged at each of a fixed set of
  places opens as far as it can, with a report", in the Deep gate. That is the finding's
  fix. L82 asks the seers how many questions the old program asked.
- **Disproved in part.** The V6 point: R9's limit reads "A damaged one is opened ... and
  the user is asked at most one question". It limits questions about damage. V6's preview
  is about an outside change, not damage. Both hold. Gap 9's proof could also count the
  questions, which it does not yet say.

## New gaps for the Document brief

Each item is written to be added to `DOCUMENT_GUIDE_GAPS.md` as it stands. All wording is
proposed, not ruled.

### A. Which part combines the levels (from 2.1)

- **Now.** T2: results are "worked out fresh each time". T3: each level stores "only their
  own six". The table says "Combined fresh each time" and names no part and no numbers.
- **Missing.** Whether Document ever combines levels, or only stores them.
- **Proposed wording, for section 9:** "Document stores each level's six and never
  combines them. Shape work combines levels (step 7); placement work asks it to (step
  9)." The Document brief then needs no matrix and no walk through levels.

### B. Text outside the linked text (from 2.2)

- **Now.** D1: a docket owns "its linked text". S1 asks with "the docket's text". Section 2
  gives a caption to its figure. Table cells, footnotes and the text on a parent page
  have no owner.
- **Missing.** Whether a docket has one linked text or several. Where other text is stored.
- **Choices.** (a) A docket owns one or more linked texts, each flowing through its own
  chain of frames; a caption, a cell and a footnote each own their own text, stored with
  that object; every text is stored in one form, with styles, format marks and roles.
  (b) A docket owns exactly one linked text; a second story needs a second docket; other
  text as in (a). (c) All text is the docket's, and a caption or cell is a marked run in
  it.
- **Lead's note.** The choice decides what R2's "run of text" names. Waits on L37, L45 and
  L53.

### C. Does a placement sit in a frame, and does a frame have six? (from 2.3)

- **Now.** Section 2: a frame "holds text or a picture". D14: a placement has "its own six
  parameters and its own crop". T3 leaves the frame out.
- **Missing.** A picture is held two ways, and the frame's transform is unsaid.
- **Choices.** (a) A frame holds text only. A placement is an object on the page in its
  own right, with its six and its crop. Section 2's "or a picture" is struck. (b) A
  picture frame holds one placement; the frame has six, and the placement has its own six
  and crop measured inside the frame. (c) Frame and placement are one object for a
  picture: the frame is the crop.
- **Either way:** T3 lists every object that has six, the frame among them if it has.
  Waits on L44 and L51.

### D. Open 7 against the ruled F1 (from 2.5; an addition to gap 7)

- **Now.** F1 (ruled) says whole numbers cover "values". F2 allows doubles "exactly four
  jobs". Open 7 asks whether formulas may use doubles. Only C3 carries "open 7".
- **Missing.** That the question is already answered by a ruled rule, or reopens it.
- **Choices.** (a) Close open 7 as answered by F1: formulas use whole numbers, ratios and
  decimals only. (b) Keep it open, and label F1 and F2 "open 7" until ruled; a yes then
  also adds a fifth job to F2 and an exception to lint H3.

### E. The equation (from 2.7)

- **Now.** I3 keeps an equation's "source", gives it an anchor and a number, and waits on
  open 8. D6, D11, S10, E2 and X13 rely on it. No D rule gives it.
- **Missing.** What Document stores for an equation, and who works out its size for S1.
- **Choices.** (a) An equation is an object, inline or on the page. Document stores its
  source as text the core does not read, the name of its notation, and a rendition with
  its size (as O5). An outside item makes the rendition. (b) Document stores an equation
  as a structure of its own that the core understands. (c) Step 2 stores no equation; it
  is added at step 12, accepting that the saved form changes then.
- **Also proposed:** add step 2 to the "Holds up" column of open 8, since (a) and (b)
  differ in what is saved.

### F. What a formula is written in (from 2.8)

- **Now.** C4: "stored as an instruction". E6: sent out "as script". Open 15 covers only
  authoring scripts.
- **Missing.** The stored form of a formula, and which part works it out.
- **Choices.** (a) A small fixed form of Verity's own: named operations over named values,
  stored as a structure, worked out by Document in C3's arithmetic. (b) Text in a small
  written grammar that Document reads; the text is what is stored. (c) The language of
  open 15, which would put working a formula in the script host, outside Document and
  against "kept apart" in section 12.
- **Proposed:** a new open ruling, holding step 2. Waits on L60.

### G. "Typed" extension data (from 2.9)

- **Now.** D8: "typed extra data that the core keeps safe and does not read". F6: "bytes
  the core never reads, so it may hold anything".
- **Missing.** What the type is and whether the core stores it.
- **Proposed wording for D8:** "An object may carry extra data from a package. Each piece
  has a label the core stores and compares but never checks against the bytes: the
  package's name and the name the package gives that kind of data. The bytes themselves
  the core keeps safe and does not read (F6)." Section 2 follows. Waits on L48.

### H. Numbering, page numbers and the rendition's stored form (from 2.10; adds to gap 6)

- **Now.** I3: "a number if asked". C5: "a numbered caption". Section 2: a parent page
  repeats "page numbers". O5: a specialised object is saved "as a rendition, with its
  description".
- **Missing.** Whether a number shown in text is stored, or worked out. What a rendition
  is stored as.
- **Choices for numbers.** (a) A number in text is a worked-out answer, never stored: a
  mark in the text names what it counts, and the answer follows C4. (b) Numbers are
  stored text, renumbered by a record when things move.
- **Proposed for renditions:** one more short rule beside those of gap 6: "A rendition is
  stored as paths, text and pictures that ordinary Verity draws, with its size in units."

### I. A synthetic docket's split is never saved (from 2.11)

- **Now.** P2 and open 12 (step 16). Section 9 has placement work hold synthetic dockets.
- **Missing.** Whether the split is saved. If it is, Document and Record change at step 16.
- **Proposed wording for P2:** "A synthetic docket is a rebuildable answer. Its split is
  never saved and never changes a record." If the owner wants the author to set a split,
  open 12 must instead hold step 2.

### J. "Object", "child" and "description" (from 2.13)

- **Now.** None is defined in section 2. Gap 1 asks what "every object" carries.
- **Proposed lines for section 2.** "Object: a thing with a place of its own on a page, in
  a group, in a child page or in a line of text: a frame, a group, a placement, a child
  page, a shape, a table, an inline object." "Child: an object held by a group or a child
  page." "Description: words that stand for a thing for a reader who cannot see it." E1's
  "description" of the save then needs another word, such as "the save's specification".
- **Missing still.** Whether gap 1's lasting identity also goes to things that are not
  objects: a docket, a page, a style, a value, an asset, a relation.

### K. One word for one sense, where Document stores under the word (from 2.14)

- **Now.** "Placement" is an appearance of a source (D14) and where an object sits (V2,
  O6, X14). "Format", "view", "role" and "value" each have two senses. "Author", "editor"
  and "user" all name the person at the window.
- **Proposed.** "Placement" keeps D14's sense; V2, O6 and X14 say "place". "Format" is for
  text; G5 and "package" say "file format". "View" alone is the chosen view of a source.
  "Role" is D9's; section 18 keeps its heading with a note like the one for "master".
  "Author" is the one word for the person at the window, and is added to section 2.

### L. The depth of nesting, and a page inside itself (from 2.16)

- **Now.** D3: "A child page nests to any depth." No test names a depth; no rule refuses a
  loop.
- **Choices.** (a) No limit: "A child page nests to any depth. A child page that would
  hold itself, directly or through others, is refused. Tests nest to 64 levels." (b) A
  fixed limit, refused beyond it, which X8 can then check in full.
- **Note.** The figure 64 is a placeholder for the owner. `NUMBERS_GUIDE_CHANGES.md`
  proposes that more than two levels is first proved at step 9; the loop rule is still
  Document's at step 2.

## New gaps for the Record brief

Each item is written to be added to `RECORD_GUIDE_GAPS.md` as it stands. All wording is
proposed, not ruled.

### A. A live value against the ruled C1 (from 2.6)

- **Now.** C1 (ruled): a value "changes only through records". O2 (ruled): a plugin's
  "inputs and results are recorded". Open 11 asks whether a live value changing "counts
  as an edit, and so makes a record". C1 carries no "open 11".
- **Missing.** Whether open 11 is already answered, or C1 has an exception.
- **Choices.** (a) Close open 11 as answered: each change of a live value is a record with
  the plugin as actor. What stays open is only how often, and whether it is an undo step.
  (b) The document stores only the last reading the author accepted; a fresh reading is
  shown but is not a value until accepted. C1 stands. (c) A live value changes with no
  record; C1 is reworded "a stored value" and labelled "open 11".
- **Bears on:** the size of the journal (L67), R4, and what a clean copy holds.

### B. Records after the latest snapshot at an upgrade (from 3.1; adds to gap 2)

- **Now.** R8: a snapshot "at each upgrade of the program"; an older project "opens from
  its latest snapshot, so new code never has to replay old records".
- **Missing.** Who takes that snapshot. The old version cannot know an upgrade is coming,
  so its save may hold records after its last snapshot, more so after a crash.
- **Choices.** (a) Every save that closes a project ends with a snapshot, so nothing
  trails it; after a crash the trailing records are read by the rule in (b). (b) New code
  keeps the reading of the one version before it, for trailing records only. (c) The new
  version carries the old version's reader for ever, and R8 is given up.
- **Bears on:** open ruling 5, and the size of a save (L67, L74).

### C. What of a plugin's record a clean copy keeps (from 3.2; adds to gap 6)

- **Now.** O2 records a plugin's "inputs and results" in the journal. E4: a PDF "can be
  traced to the revision and values that made it". Gap 6 starts the copy with one
  snapshot.
- **Missing.** Whether the snapshot holds a plugin's last inputs as well as its results,
  and whether a revision named in an earlier PDF means anything in the copy.
- **Proposed.** "A clean copy keeps, for each result, the inputs that made it, since O4
  and O8 need them; it keeps no earlier inputs. A clean copy is a new project: a trace
  from an earlier PDF leads to the project it was copied from, not to the copy."

### D. The save file has no rule (from 3.3 and 3.6)

- **Now.** Record's row holds "the save file". Section 8 has no rule for it. E1 describes
  it for outsiders and is named by no step. "Save" is both the act and the file.
- **Missing.** What the file holds; when a record reaches the disk; what else may travel
  in it; which step owns E1.
- **Proposed, as a new rule in section 8:** "The save file holds the project journal and
  the assets the project uses. It may also carry labelled parts that opening never
  depends on: the reader's view (V1), the lists of gap 8, and a plugin's journal (O3). A
  part Verity does not understand is kept. A record is on the disk before the next one is
  accepted [or: at the end of each burst; open 3]." And in section 10: "Step 3: Record,
  with the save file, its published description (E1) and the clean copy."
- **Product choice inside it.** Whether a plugin's journal travels in the save (a document
  then carries a package's working history to whoever receives it) or stays on the
  machine. A clean copy would not carry it either way.
- **Word.** "Save" for the act; "save file" for the file. Waits on L73, L79, L83.

### E. May an outside program add records to the save? (from 3.4; adds to gap 1)

- **Now.** E1: an example "another program can read, change and write", with the view as
  "a second way in". Section 2 lets an actor be "another program". V6 has the user
  preview changes that come through the view.
- **Missing.** Whether the first way in is adding sealed records, and whether such records
  are previewed.
- **Choices.** (a) An outside program may add records, sealed by the published rule, with
  itself as actor; Verity checks the chain and applies them with no preview. (b) The same,
  but Verity holds them for the user's preview, as V6. (c) Outside programs write only
  through the view or the command-line tool; E1's example changes a view field.
- **Bears on:** what a seal is (gap 1). Under (a) or (b) the seal's working is published.

### F. The "Text" row answers open 6 (from 3.5; adds to gap 10)

- **Now.** The section 6 table stores for text "The text, its styles and format marks, and
  the frame shapes", with no lines and no label.
- **Proposed.** Mark that row "(open 6)" with S4, until he rules.

### G. The view's "seal of itself" (from 3.7; adds to gap 1)

- **Now.** Section 2: a seal is "a fingerprint of a record". G1: what is sealed is whole
  numbers. V3: the view, written in doubles, carries "a seal of itself".
- **Proposed.** Keep "seal" for records. V3 says "a fingerprint of its own bytes". G1 says
  "sealed in records". The Record brief then defines one seal only.
