# Formats, and taking Book and Magazine apart: one proposal

**Revision 2, 2026-12-26, for John to rule from.** It replaces revision 1 (commit
`63620a4`). Nothing here is ruled. Nothing here is built. No file in the main checkout
was changed to write it.

Revision 1 was reviewed by the other model family (`CODEX_REVIEW_FINDINGS.md`, 16
findings). Six independent checkers then tested every finding against the sources and
the code. Nine findings were confirmed and seven partly confirmed. The record is in
`CODEX_FINDINGS_VERIFICATION.md` beside this file. This revision takes in what
survived, and what the checkers found that both the first paper and the review missed.

## How to read it

- It joins two bodies of work. **A** is the format proposals of 25 and 26 December.
  **B** is the earlier plans: the Book and Magazine programme and inventory, the
  cleanup, "Starting a project", the text plan, the alpha, the guide, the briefs.
- Citations are `file:line`. Short names are in section 10.
- **Gray.** Where a passage begins "*Gray:*", it sketches how something might work
  under a choice you have not made. It is there to show a consequence. It is not a
  design, and nothing should be built from it.
- "Other programs" facts are marked **(read)** where a vendor page or specification
  was opened, and **(summary)** where only a search result of a vendor page was seen.
  Nothing rests on a forum, a ranking or a complaint count.

## Rulings of 26 December, made after this revision was written

John answered all seventeen decisions in conversation on 26 December. He ruled 1 to 15,
some provisionally, and set 16 and 17 aside. Rows 10 to 17 were written here on 1 January
2027 from the lead's record of that evening; until then they were in no file. **Where this
section and the body
disagree, this section governs.** The body below has not yet been rewritten to match;
its section 6 (the order of work) and its names in section 2 are the parts most
affected.

| Decision | Ruled | Status |
|---|---|---|
| 1. The pause | Lifted. The Book and Magazine tracker is **on hold as a process**: "it was a hot mess". Relayering goes ahead by moving code. The tracker, its tests and the inventory are reference only. | Ruled |
| 2. Type and saving | The third text milestone counts as done with picture wrap proved unsaved, "for now". | Ruled, for now |
| 3. Trials | May start. Two have run: `resolver_trial.js` and `resolver_trial_editions.js`. | Ruled |
| 4. Names | **Medium** (a way of working), **template** (a starting point), **format** (the living rules), **page blueprint** (the reusable page definition, "for now"). | Ruled; blueprint provisional |
| 5. Other names | Override; format section, said in full; collector, whose result is an answer; edition; story span, held until needed. | Ruled |
| 6. What text stores | Its kind, the facts given by hand, its links, and its own style only where it departs. The medium supplies the role, which facts are worked out, the usual style, and what Enter and Tab offer. The three supplied mediums are built from the declared layer and presets only. Other people's scripts attach at named points afterwards. | Taken as settled; not objected to |
| 7. Pages | Size is linked to the blueprint, and a page may hold an exception. A blueprint also carries where frames go, with authority set by who places in that medium. Parent pages stay a separate job. Changing a blueprint does not protect a page from removal. | Provisional; tech debt |
| 8. Which place wins | **Order A:** medium, format, project, docket, spot; the narrower place wins; a notice when a change has no visible effect. Also: merge by setting; a duplicate name refused unless merged on purpose; no "kind of docket" place for now; removal shown first, falling to the next place, one Undo; a docket may take styles and blueprints from another format; reset removes the statement. | Ruled |
| 9. Editions | **Order 1:** shared styles, then the edition's styles, then hand changes shared by all editions, then hand changes made in one edition; a notice listing hand changes that beat an edition. | Provisional; tech debt |
| 10. What a link may end on | "Yes to the set." A link ends on a thing or on a place in the text, a marker that moves with the words. A stretch of text comes later as two markers with a link between them, so nothing is converted. A link that says **where** ends on a place and survives any edit. A link that says **what a paragraph is** to something else, such as "caption of", ends on the paragraph and ends when that paragraph stops existing, including when it is joined onto another. When a target is deleted the link is kept, marked broken, with its last label, pointing at nothing; Reattach, Remove or Undo are offered, never a guessed replacement. The window's "see page N" links convert when the save design lands. | Ruled |
| 11. Missing or removed things | "Yes to the set, but mark as tech debt to revisit." Five cases. Bad new input is refused, saying where, and the draft is kept. Unknown data marked optional is kept untouched. A missing requirement opens in a read-only view that refuses harmful changes. A style or kind in use may be deleted after a preview of its users and a chosen replacement, as one Undo; never refused outright, never a silent fallback. Something known but no longer offered, as after switching medium, is kept and marked idle. A missing package is not a missing requirement. | Provisional; tech debt (TD78) |
| 12. The resolver | "Yes to the set." It lives in Document, reads only what the project owns, names no format or medium, and never reads a file or a list of what is installed. It is split out later only if it gains a second kind of user. It answers inherited settings only: measured answers such as page numbers stay with layout, worked-out answers come from collectors, and neither is stored. The medium suggests the workspace and the window keeps the author's arrangement. Reading a format file stays outside the core. The save design makes a saved home for the project's own choices, and the meaning of a paragraph's nine numbers moves from the window into Document first. Collectors that make content are left out of the first design. | Ruled |
| 13. Extend the rows or convert | "Yes to the set." Decided row by row in the save design, leaning to extending rows with optional parts as the code already does, and converting only where a row truly must change. One design for all the rows, with a new check only on a storage surface that changes. The changes to saved data ship together as one release of the saved form, unless kinds and styles are wanted earlier for the alpha's style test. Two repairs are needed either way: a usable base style in one unit, and one answer for heading levels. | Ruled |
| 14. What is promised to an old file | "Yes to the set." An old file is laid out again with a notice, until the "as set" profile exists to keep old line ends. A converted file is written as a fresh file at a free name with Undo and Redo carried across, and this holds after the alpha too. A newer program never writes into an older file, so the command-line tool's caption and length commands must refuse an older journal. Native Record files and the desktop's journals both count as alpha files. An old file's base style is worked out from the commonest values in its own paragraphs, with a supplied plain one as the fallback. | Ruled |
| 15. The alpha's scripts and package trip | "Yes." The rulings of 20 December stand: scripts, and the package return trip with the plot's display options, are in the alpha. The alpha keeps run-once scripts: run when asked, results recorded, never run on reopening. Scripts at named points come later, after the three supplied mediums are built from the declared layer. The guide's open rulings 8 and 16 still hold both up. | Ruled |
| 16. What a format file must carry | "idk, can we leave this on debt and move on to 17?" The lead's starting point stands only as that. Bring it back before pages and the New screen are designed. | Not ruled (TD79) |
| 17. Which proofs and trial works | "lets also leave this to the side for now, it needs actual testing and use before being validated." | Not ruled, set aside (TD80) |

John, on 17: "I have a feeling this is going to be true for the other decisions you are
waiting on too." The provisional rulings (7, 9, 11) and the unruled ones (16, 17) are to be
settled by building and trying things, not by more paper.

Readings of mine that ride on decision 4 and were put to John but not confirmed in his
words: a template is copied once at New; a medium is data of the same kind as a format
and no code asks which medium a project is; the guide's small meaning of "format"
becomes "setting".

### What the save design must hold so that 7, 8 and 9 can be revisited

John asked that everything needed to revisit these go into the design. The orders
themselves are code and cost nothing to change. These five things are what make a
later change cheap. Each is a requirement on the save design.

1. **Every stored setting records the place it sits at:** medium, format, project,
   docket or spot.
2. **A stored setting may name the edition it belongs to.** Without this, editions
   cannot be added later without converting files.
3. **The project records which resolving order it was made under,** as the line
   breaker's rules number does for line breaking. Then an old file keeps its look
   when the order changes, and the author chooses when to move it to the new one.
4. **Each style, kind and page blueprint records its own source,** not one source
   for the whole project. A copy never follows its source by itself.
5. **"Not stated" is kept apart from "stated and equal",** so reset has something to
   remove and an inherited value follows a later change.

For decision 7, two more:

6. **A page's size may be absent,** meaning "as its blueprint says".
7. **A frame records who placed it,** the program or the author.

### Debt entries owed in `docs/TECH_DEBT.md`

All are written. The four below went in as TD74 to TD77 on 26 December (commit
`61a3e95`). Decision 11 is TD78, decision 16 is TD79 and decision 17 is TD80.

- **How a page follows its blueprint is ruled before a page has been tried.** Ruled
  provisionally on 2026-12-26. Unsettled: what makes a page the author's, where a
  change lands by default, what happens to exceptions on a switch. Revisit during the
  trials, before the save design is signed, and when pages are editable.
- **The order in which places win is ruled on a trial of seven cases.** Order A,
  ruled 2026-12-26. Revisit when the resolver has a real caller, and before the
  resolving order is first recorded in a saved project.
- **The edition order is provisional.** Order 1, 2026-12-26: "make it tech debt so we
  can revisit it". Revisit once editions can be tried on real pages. The save design
  must carry requirements 1 to 5 above.
- **"Page blueprint" is a name taken for now.** Ruled 2026-12-26. The risk noted at
  the time: confusion with imported CAD drawings. Revisit when the names go into the
  guide.

## The short version

1. **The aim stands.** Book and Magazine become customers of shared publishing
   capabilities, beside formats you or another publisher make. B says the same:
   designs "supply data to one format resolver", and no rule "branches on a design
   name" (PRG:50, 57). No checker found a contradiction in that aim.
2. **Revision 1 said work could start that cannot.** Its save-design step broke your
   ruling that the saving design comes after type. Its paper steps edited files the
   mapping programme's baseline freezes. Its resolver step was the tracker's BM09,
   which sits after BM08. This revision separates disposable trials, which can
   start, from production work, which waits for named rulings (section 6).
3. **Much of the "saved form" design already exists as a candidate.** The Document
   brief, draft 5, proposes roles, styles, places in text, anchors and relations
   (DB decisions 14, 16, 17; Fmt 1 to 8; Rel 1 to 5). Neither A, nor revision 1, nor
   the review read it. The save design must reconcile with it, not start again.
4. **The saved files are not what revision 1 assumed.** There is no single form
   number. Eight of a paragraph's nine numbers can already say "inherit". Heading
   levels are saved in four places outside the paragraph. The base style in every
   saved issue found is test data in a different unit. "Draws the same after
   conversion" is not guaranteed by anything stated in the file (section 4).
5. **Four things were merged that are different:** what a new page gets, a page
   definition that pages share, a parent page, and one page's own choice. And three
   more: what the author calls a thing, what it means to a reader, and how it looks.
   Each is now its own decision.
6. **The alpha's scripts and its package trip are ruled in.** Revision 1 put them
   "after the alpha" on the strength of a debt-list sentence that quotes no ruling.
   That is corrected. The two rulings stand until you change them.
7. **Seventeen decisions** replace the thirteen. Three unblock work, two are names,
   seven are choices the save design cannot be made without, two are about old
   files, and three are scope. Section 7 gives them in the order I would rule them.
   The first to consider is decision 1: whether the Book and Magazine pause is
   lifted, and on what order of work.

---

## 1. Where things stand

### 1.1 The code

From the inventory and audit, and from six checkers' reading of the code on
2026-12-26. No test was run.

**What Book and Magazine are today**

- There is no kind of publication in the code. `Book` is the open project's state in
  the window program. "Magazine" is Record's name for the journal file, a flag on the
  editor, and the conventions of one bundled file.
- "The bundled Capture is still the root of Magazine behaviour" (audit/assembly.md:7).
  A fresh project still starts from it.
- Fixed in general code: fewer than eight pages **or no story** is refused (PUB-11);
  a blank page is a body frame plus a folio (PUB-25); the page is 640 by 840 counts
  (PUB-26); a **text** frame is at least 48 by 28 and inside the page, checked on
  every edit, and other frames at least 1 by 1 (PUB-62); indent steps are 48, 96,
  120 and back to 96 when the magazine flag is set, and 18 up to 120 and back to 102
  when not (PUB-27); numbering is inferred by comparing the dockets with the bundled
  file (PUB-40).
- Also fixed, and missing from revision 1: the size and names of contents
  continuation pages (`desktop/src/book/overflow/continuation.rs:15-17, 85, 110`),
  the rectangle an imported picture lands in (`assets/import.rs:39`), and the size of
  a CAD detail (`detail.rs:7`). Step F4 must take these from a setup or state them
  as limits.

**Paragraphs, styles and meaning**

- A saved paragraph holds nine numbers and spans of direct formatting, and names no
  kind and no style (`crates/document/src/publication.rs:81-93`).
- Eight of the nine numbers can already say "inherit": the window writes -1 for an
  absent alignment and the lowest whole number for an absent length
  (`desktop/src/editor/publication.rs:77-94, 172-194`). Only the composer cannot.
  Document checks only the composer and the alignment; the meaning of the rest is
  known to the window alone.
- No shipped route was found that writes an inherited value. In 495 saved test
  journals, none of about 42,000 paragraphs inherits anything.
- Every span states its font family, its flags and its colour. Only size can
  inherit. So today a style could not change the font, weight, slant or colour of
  existing text.
- Heading levels are saved, but not on the paragraph: in each page's `levels`, in
  page `fields`, in the page Undo steps, and, for the bundled sample's four
  articles, only in a table compiled into the program
  (`desktop/src/book/reading.rs:217-229`, `fields.rs:79-88`).
- A document has one style, the base style (`model.rs:128`). Document refuses a
  second (`validation.rs:100-102`). Record writes an empty basis slot for it and
  refuses a filled one; the slot is not support. No command changes the base style.
- The base style in every readable saved journal found is test data: a slanted,
  centred French Garamond named "Légende", sized in guide units, while paragraph
  sizes beside it are raw window counts.
- Document already resolves in layers twice: a paragraph's look
  (`story/actions.rs:62-72`) and a docket's pagination (`pagination.rs:191-216`).
  Studio calls the second directly. The first has a layer nobody lists: a default
  size for each heading level, between the paragraph and the base style.

**Pages**

- A page keeps its own size and may link to a shared working format
  (`model.rs:204-214`). A working format is one field, a border width.
- A docket already stores which format a new opening page and a new continuation
  page take (`pagination.rs:167-230`).
- No parent page is saved.
- A page's role (Authored, Continuation, Reserved) says whether the program may
  remove it. It does not record how its frames were placed. Linking or varying a
  page's format promotes a generated page to Authored (`formats.rs:216-231`), so
  switching setups across a docket would stop automatic page removal there.
- Project-wide settings have no saved home. Fixed legacy defaults are passed in.

**Links**

- No anchor or relation is saved in Document. The window saves inline "see page N"
  links, found again by where the text came from and an offset
  (`desktop/src/book/threads.rs:7-15`).

### 1.2 What is ruled, and what is only planned

| Thing | Status | Where |
|---|---|---|
| The project owns reusable working formats; pages may share one, be excluded from an edit, or join a variation; an imported original stays read-only | Ruled 2026-12-11 | guide D5 |
| Parent pages: one parent, any finite chain | Provisional | guide D5 (9b) |
| Only a stored state that passes the complete check becomes an editable document | Ruled 2026-12-11 | DB decision 39 |
| A footnote's number is counted in reading order and never stored | Ruled 2026-12-10 | BRIEFS_RULING_SHEET.md:29 |
| Text has a role; text points to a style; anchors; relations | Proposed | guide D9, D10, D11, D13 |
| Roles from a closed list; styles with one basis; places in text; three kinds of relation | Proposed, draft 5 | DB decisions 14, 16, 17; Fmt 1-8; Rel 1-5 |
| Book and Magazine are publication formats on the same engine as a custom format | Adopted provisionally | REPAIR_ARCHITECTURE.md:3, 23 |
| "Formats supply conventions and defaults. Publishers can override individual properties and reset them" | Provisional contract C5 | TD:78 |
| New project from a format or from dimensions | Your direction, 23 Dec; deferred; needs "a separately authorised product programme" | PROJECT_CREATION.md:3, 16 |
| BM01 to BM26 | BM01-03 done; BM04-26 queued, strictly serial; paused | TRK:5-40 |
| Preset, scheme, search for line breaking | Ruled 2026-12-19, 20 | guide section 2 |
| Type before the saving design | Ruled 2026-12-20. Your word was "B"; the sentence is the lead's statement of option B | AD:485 |
| A later version always opens an alpha file, by converting it | Ruled 2026-12-20, "B" | AD:469 |
| In the alpha, first save, Save As, recovery and conversion of older publications use a free name | Your requirement; "revisit after Alpha" | TD:1585-1590 |
| Native Record layout 1 and form 1 for the four-page alpha | Ruled 2026-12-12 | RECORD_RULING_SHEET.md:19 |
| Scripts, and the package trip with the plot's display options, are in the alpha | Scope ruled 2026-12-20. The list S1 to S7, "two installations" and the upgrade leg are the plan's proposed test wording (AD:195, 316). | AD:60-66, 473 |
| "Contract 10 remains deferred until after Alpha" | A sentence in the debt list. It quotes no ruling and no date, and is uncommitted. | TD:84-86 |
| The whole of A, and this paper | Unruled | this folder |

### 1.3 The pauses

- **Mapping.** You stopped it on 26 December: "Lets just stop for now and actually
  get back to building and relayering and structuring the program and we will do a
  big mapping once we like where the program is." The exact words are in the
  rulings memory; `verity-rebuild-worktrees/map-07/post-next.md` records the stop. It is
  not yet in `maps/programme/`, whose rules still say Book and Magazine "stay frozen
  while the programme runs" (MAP:12) and whose baseline fails on any changed or new
  file in the main tree outside `maps/programme/` (MAP:25). The baseline lists the
  guide, the debt list, the word list and the Book and Magazine tracker by name.
- **Book and Magazine.** The tracker says "Paused" and "Reconcile overlap before
  resuming this programme" (TRK:5, 7). Each row "waits for the previous row to be
  Done" and work continues "only within the run John authorises" (TRK:11). Your word
  on 26 December says "relayering" and names no row. Whether it lifts this pause is
  not settled. Decision 1.
- **So today:** anything in the main tree, including editing the guide or the
  trackers, waits for the mapping stop to be recorded there. Disposable trials
  outside the main tree touch none of this.

---

## 2. Names

The guide's rule: a new word goes into section 2 first (H10). A word may have several
meanings, and no two may conflict (WORDS.md:8). This section proposes names only. The
models behind them are decisions 6 to 12.

### 2.1 Names that need a ruling

| Name | Meaning | Today | Note |
|---|---|---|---|
| **Format** | What a publication is made to, as data: Book is a format. | Guide: one setting on text ("a named set of formats"); the page's "working format" (D5, ruled); outside file kinds (G5, ruled). B and you: a publication format (RSP:49; PROJECT_CREATION.md:7). | No ruled guide sentence needs the small meaning. D5 and G5 need explicit rewording. Decision 4. |
| **Setting** | One value a style, page setup or paragraph states. | Guide: "format". The guide already says "line breaking settings". | Decision 4. |
| **Override** | A setting stated on one paragraph, run, page or docket, over what it would inherit. Includes one that states the same value it would inherit. | Guide: "format mark" for a run. Contract C5: "override ... and reset". | Decision 5. |
| **Kind** | The author's or the format's own name for what a thing is: Dialogue, Chapter, Panel. | A's word. No guide entry. | Whether kinds exist at all is decision 6. |
| **Role** | The standard meaning told to a reader or an export: heading of level 2, body, caption. | Guide section 2 and D9. DB decision 16 proposes a closed list. The code also has a page role, a field role and a draft role. | Decision 6. |
| **Page setup** | A named page definition that pages share: size, margins, columns, bleed. | Guide: "working format". Code: `PageFormat`. B: "page recipe". You: "page setups". The Docket language already writes `format`, `opening_format`, `continuation_format` for this link. | One name for the shared definition only. Section 3.3 keeps three other page things apart. Decision 5. |
| **Format section** | One block of a format: its kinds, or its styles. Always said in full. | A: "piece", which is ruled for the breaker. "Section" alone is used for publication content in the formatting tasks (FT:41, 46, 139, 145). | Often no noun is needed: "the styles in this format". Decision 5. |
| **Collector** | A stated way of working something out by gathering: a number, a list, a running head. Its result is an **answer**, worked out and never stored. | A's word. Code: "fields". | Not "a value": a value changes only through records (C1), and formulas may not read page numbers (DOCKET_GRAMMAR:103). Decision 5. |
| **Edition** | One output of a project: print, reading, e-book. | B: "edition and revision". One debt entry uses it for a saved copy (TD:1583). | Decision 5; the model is decision 9. |
| **Medium** | A shelf word only. | A's word. | Decision 5. |
| **Story span** | A named stretch of one story, smaller than a docket: a scene. Said in full, apart from a formatting run. | A's "span". Code: `FormatSpan`. | Rule it when a collector first needs it. |

### 2.2 Names to keep as they are

Docket, story, style, relation, anchor, value, formula, placement (one appearance of
a source on a page), placement work, parent page, original, piece (the breaker's),
part (of the program), package, and "preset" in "line breaking preset". A's "part",
"Looks", "Ties", "Placement", "Lead", "bundle" and "look" are not used. "Master" is
not used; the guide says "parent page".

The ruled meanings of docket and story are in the word list; the guide's own
sentences still owe the amendment.

### 2.3 If "format" is renamed, these lines change

Guide 184 (Style), 185 (Format mark), 250 (Package "adds formats"), 292 (G5), 443 (the
transforms table), 458-461 (D5), 482-483 (D13), 647 (S1). Also the Document brief's
Fmt 1 to 9, WORDS.md:996, and in time the code names `Formats`, `FormatSpan`,
`PageFormat`, `Own::Format`, `SetFormat`, `LinkFormat`, `VaryFormat`. The Docket
language's `format` keywords are built and would need a decision of their own.

---

## 3. What a format is, and who holds what

### 3.1 The rule in one line

Formats are data. The program names no format. A setting that is inherited is
answered by one resolver, which says the value and where it came from.

B's tests say whether this holds:

- A custom design given the name Book "gains no chapter behaviour or editing
  privilege" (TST:172).
- "Verify no magazine flag selects editing or storage behaviour" (TST:184).
- The shared engine passes with both supplied formats removed (TST:170, PRG:113).

### 3.2 Six kinds of thing, kept apart

Revision 1 said "anything that needs a setting asks one resolver". That was too
wide. Six different things were being called settings.

| Thing | Example | Home under the rules as written | Stored? |
|---|---|---|---|
| The author's stored choice | This paragraph is 9 point | Document; saved by Record | Yes. "Not stated" is kept apart from "stated and equal". |
| An inherited setting | Body is 11 point because its style says so | Document's resolver answers | Only the statements. Never the answer. |
| A measured answer | The chapter starts on page 41 | Studio's pagination and placement work, for one revision | No |
| A generated answer | Footnote 3; a running head | Counts that need only reading order: Document (ruled for footnotes). Anything that needs pages: worked out with layout. | No |
| A workspace suggestion | Opens on the writing view | The format's suggestion is data in the project's copy. The author's own arrangement belongs to the window. | The suggestion, yes |
| Package behaviour | Read, check and install a format file | An outside item, through the door | The original bytes, read-only |

- **The resolver belongs in Document, for inherited stored facts only.** It reads
  only what the project owns. It names no format and no capability's types. It
  reads no file and no catalogue. This satisfies G5 as long as that holds: no
  format's content is compiled into the core. G5's sentence is ambiguous and should
  be reworded with decision 4.
- **Who may call it.** Studio, placement work and the text seam may, because
  Document is in their rows of the parts table. The window part asks the door.
  Today's Windows host may use Document directly (guide section 9). "Plain types"
  in that section does not license calling functions, and the parts check cannot
  tell the two apart.
- **Before it can sit there,** the meaning of a paragraph's nine numbers must move
  from the window into Document.
- **What is not there today.** No part resolves line breaking settings from a
  project: the choice is read straight off the paragraph. The breaker's layering is
  a plan (BL:5-6). Revision 1 called this "a second resolver" and "debt". It is
  neither. It is a plan that should be written to call the one resolver.
- **The comparison with the breaker.** There, the search is fixed, a preset is
  numbers, and a scheme is swappable behaviour. A format's layout settings are like
  a preset. A format may *name* a scheme. It never supplies one.
- **Some collectors make content, not answers.** A contents list makes entries; a
  "chapters to start with" value makes dockets (FOUR_BUNDLES.md:203-204, 227). Who
  owns those, and what an author's edit to them does, is undecided. It is noted in
  decision 12.

### 3.3 Four page things, kept apart

Revision 1 called these "six names for one thing". They are four things.

| Thing | What it does | Saved today? |
|---|---|---|
| What a new page gets | The docket's choice of setup for an opening page and a continuation page. Growth takes the last occupied page's size. | Yes, on the docket |
| A shared page setup | Pages share it. A page can be excluded from an edit, or join a variation. The imported original stays read-only. Ruled (D5). | Yes: the link, and one field |
| A parent page | Its contents repeat on pages that point to it: running heads, page numbers. Provisional (D5 9b). | No |
| One page's own choice | Its own size; what it hides; its role. | Size and role, yes |

A's saved-form brief makes a page's own size always win. Then a page linked to a
setup could never follow a later change of size, which D5 ("the working format
determines the page's appearance") and the alpha's proposed test ("every page using
it follows") both expect. The brief also gives a setup its own furniture, which is
the parent page's job, and uses "parent" to mean "the setup this one starts from".
Decision 7.

### 3.4 What a thing is called, what it means, how it looks

Three questions about one paragraph:

1. What does the author call it? *Dialogue.* (kind)
2. What is a reader or an export told? *Body text.* (role)
3. How does it look? *12 point, indented.* (style)

- The guide proposes a role and a style on every paragraph (D9, D13). The Document
  brief proposes the same, with roles from a closed list. The Docket language
  already writes a role word and a separate style.
- A proposes a kind, with the style reached only through the kind. Then two
  Dialogue paragraphs cannot have different named styles.
- Revision 1 said "a kind maps to a role", and recommended a saved-form brief whose
  kind has no place to keep that role. That was inconsistent.

Decision 6 sets out the three workable arrangements.

### 3.5 Links between pieces of content

A's review found that six of thirteen further works failed for want of links
between stretches of content. Revision 1 said this was "D10 and D11 built". That was
wrong: D10 and D11 link *things*, not stretches.

| Case | Guide as written | Document brief (proposed) | Code today |
|---|---|---|---|
| A note on the second "echo" of "alpha echo echo" | A place or a thing | Yes: a marker in the text that moves with it | A window-only inline link |
| Two overlapping stretches | No | No | No |
| A passage paired with a passage in another story | Paragraph to paragraph at most | No such kind of relation | No |
| Two stretches side by side in one story | No | No | No |
| A placement that differs by edition | No | No | No |

The brief also has a consequence to rule on: joining two paragraphs removes the
second one's anchor and relations (DB Txt 6). Decision 10.

### 3.6 When something is missing or removed

Revision 1 said "kept and marked idle". That is right for one case of five.

| Case | Example | What should happen |
|---|---|---|
| Invalid new input | A format file names a style declared nowhere | Refused, with the place; the draft is kept |
| Unknown optional data | A file carries a block this build does not know, marked optional | Kept untouched |
| A missing requirement | The project's own copy lacks a kind its text names | Opens to read; unsafe writes refused |
| Deliberate deletion | The author deletes "Caption", used 14 times | Previewed with its users; a replacement chosen; one Undo |
| Known, but no longer offered | Text of kind "Action" after switching to a stage play | Kept, marked idle |

- A missing *package* is not a missing requirement: without the package the document
  still opens and edits (O4).
- A file with a missing requirement cannot become an editable document under a
  ruled decision (DB 39). A read-only view is needed. That is new work.
- A's brief contradicts itself on a removed style: one line draws from the base
  style, another from the style's basis. The Document brief refuses the deletion
  while the style is in use (Fmt 6). Decision 11.

### 3.7 The Book and Magazine slices, placed

| Slices | What they are | Format idea they carry |
|---|---|---|
| BM01-03 (done) | Inventory; old files readable; Tideline separate from opening | None |
| BM04-08 | Accepted work, views, typing, Undo, saving, each given one home | None. Relayering. |
| BM09 | One resolver, on a custom design first | The resolver |
| BM10 | Carry design choices with the work | The project's own copy; the saved form |
| BM11 | Open artwork with no story | A project of one page |
| BM12, BM13 | The page recipe; page commands use it | Page setups; what a new page gets |
| BM14 | Writing rules out of Magazine mode | The Tab step and frame limits as settings |
| BM15 | Linked text and growth; continuation designs | Continuation pages from a setup, not fixed counts |
| BM16 | Folios, links, contents, once per edition and revision | Collectors; relations |
| BM17 | Object changes out of Book | None new. Moving artwork works today. |
| BM18 | Originals and reuse | Kinds of frame and object (PUB-55); the linking rules a custom format must reuse (PUB-56) |
| BM19 | Technical inserts | The blank page an insert adds comes from the page setup (PUB-47) |
| BM20 | The desktop sends checked requests | Workspace; views |
| BM21 | Proof and export one settled edition | Editions |
| BM22 | A custom format first | The proof |
| BM23, BM24 | Book, then Magazine, as formats | The supplied files |
| BM25, BM26 | Retire the Book container; prove independence | None |

The tracker runs these strictly in order. BM17 to BM19 come before BM20.

---

## 4. The saved form: what is really there

Revision 1 spoke of "the saved form" and "one rise of its number". There is no such
number.

### 4.1 The storage surfaces

| Surface | Its own check today | What an old reader says to something newer |
|---|---|---|
| Sealed JSON file (oldest) | Wrapper, seal, Issue version | "Invalid magazine" |
| Sealed VPUB file | A major byte | "Invalid publication records" |
| The journal the desktop saves today | A magic text only. It stores no Issue version. | "Invalid publication journal. Try the backup." |
| A VPUB file inside each text Undo step | The same major byte | The same, or a history error |
| Named parts (`page/`, `art/`) | None | "Unknown publication records" |
| Detached rows (undone pages) | None; same row grammar | "Invalid detached rows" |
| Native Record (ruled for the alpha) | Layout 1 and form 1 | "This project was saved by a newer Verity." |

- The journal, the VPUB files, the detached rows and native Record share one row
  encoder. So **one coordinated design** still makes sense. One number does not.
- A shipped reader cannot be taught a new sentence. It can only be made to refuse
  and write nothing. A named "newer form" message can be tested only in the release
  that ships it, and exists today only in native Record.
- Row fingerprints exist only in memory outside tests. They need no version, only
  the same encoder on both sides.
- "An alpha file" is not defined. Native Record is ruled for the alpha. The desktop
  saves journals.

### 4.2 What a conversion must carry, field by field

- **Absence.** A number that says "inherit" stays that way. An inherited 11 point
  and a stated 11 point look alike until the base style becomes 12; only the first
  should follow.
- **The composer.** It is always stated, so no style can supply one to old text.
- **Alignment.** Paragraph rows count start, centre, end, justified from nought.
  Style rows count start, end, centre, justified from one. A value copied across
  unchanged changes its meaning: centre becomes start.
- **Runs.** Each states family, flags and colour. They stay stated.
- **Heading levels.** They are in page parts, page Undo steps and one compiled
  table. If a kind or a role moves onto the paragraph, something must say which
  answer wins, and the old page Undo steps must still read.
- **The base style.** The one saved today is test data in another unit. A conversion
  must first choose a base style and one unit. Otherwise "reset" would apply a
  slanted French Garamond thousands of times too large.
- **Page formats.** A's conversion gives an old page format only its border. The
  margins and columns it adds must then be optional, or be given stated defaults.
- **A setting added later.** An older base style will be silent on it. The design
  says what it then states (DB:1104-1106).
- **Inline links.** The window's saved links, found by origin and offset, must
  convert or be read as they are.
- **Text Undo steps.** Each is a whole VPUB file. They change with the rows, or need
  a reader of their own.
- **Identities.** New kinds and styles must be numbered clear of the last story's
  next frame, as page growth already does.

### 4.3 Three facts that bear on the route

1. **Saving a converted file in place can leave it half converted.** The journal
   re-encodes the old document with the new encoder before comparing
   (`delta.rs:25-32`). Rows that were converted but not edited look equal and are
   not written. This is the strongest reason for a fresh file at a free name.
2. **The house already extends rows without converting.** Paragraph rules and
   heights are an optional tail, left out when at their defaults. Pagination uses a
   tagged group that earlier readers refuse safely. The text plan's own saved-style
   step uses the same method: a document with no style of its own writes the same
   bytes as one "without the optional style fields" (CP:235). That step still
   changes the saved file; the point is that optional fields are the house method.
   This is a real alternative to conversion. Decision 13.
3. **A second conversion policy is on paper and unruled.** Record's brief has a newer
   program add an upgrade snapshot to the **same** file, after which "Undo and redo
   do not reach a record of an earlier form" (RB Upg 3, 4). That conflicts with a
   free name and with keeping Undo. Decision 14.

### 4.4 What "the same" can mean

"The old file draws the same because every value is still stated" was wrong as a
guarantee. Line ends are not saved; the text is laid out again on opening. Fonts
come from the machine. Whether a converted file keeps its old line ends or is laid
out again with a notice is owed (AD:471). Decision 14.

For the files found, a converted file would state the same values and so *behave*
the same later, because every paragraph states all nine numbers. Whether it looks
the same depends on line ends and fonts, as above. It follows that
"change the body style once" would move nothing in them. That is correct, and worth
knowing before the alpha's style test is written.

---

## 5. Conflicts between A and B

"Dec. n" points to a decision in section 7.

| # | The point | A says | B says | Now |
|---|---|---|---|---|
| 1 | The word "format" | The whole recipe | Three small or page meanings in the guide; the publication format in the plans and in your own words | Dec. 4 |
| 2 | "Piece", "part", "placement", "Ties", "Looks", "rule" | Section names | Ruled or guide words already | A gives them up. Dec. 5 |
| 3 | Kind against role | A kind on every paragraph; the style through the kind | A role and a style on every paragraph (guide rules on roles and styles; DB 16, 17) | Dec. 6 |
| 4 | The page | One "Page piece"; the page's own size always wins | Shared working formats with exclusion and variation (ruled); parent pages (provisional); what a new page gets (built) | Four things. Dec. 7 |
| 5 | Medium and format | Two levels; a medium "opens on" a view with tools | One level; a design's name gives no powers (PRG:50) | One file type; a shelf word. A format may suggest, never permit. Dec. 5 |
| 6 | What is shared | The piece | The format: "import a format file"; choices "saved separately as a reusable format" (PROJECT_CREATION.md:7) | The format. Whether one page setup may travel alone stays open under Dec. 16. |
| 7 | Order of levels | Format, docket, project, spot | Docket over publication defaults in today's code; "a custom default, a publication choice and a single page override" (TST:79) | Revision 1 reversed A's order without saying so. Dec. 8 |
| 8 | Two sources at one level; taking parts from a second format; removal | Needed (FOUR_BUNDLES.md:1046-1052) | Not addressed | Dec. 8 |
| 9 | Editions | In the resolver from the start; hand placement kept per edition | "Edition and revision" in output only | Dec. 9 |
| 10 | Where the resolver lives | No home named | "One format resolver", no crate named; "the engine resolves inheritance" (RSP:43) | Document, for inherited stored facts. Dec. 12 |
| 11 | What comes first | Kinds, styles and page in the saved form | Resolver on plain data (BM09), then on disk (BM10), after BM08. Type before the saving design. | B's order. Section 6. Dec. 1, Dec. 2 |
| 12 | The proof | The bundled sample reproduces from data | A custom design first, both supplied ones removed (TRK:36) | Both. Custom first; the old issue as a separate compatibility fixture. Dec. 17 |
| 13 | Old files | Read by a conversion; a note once | A free name for conversion in the alpha (TD:1585); an alpha file always opens by converting (AD:469); upgrade in the same file (RB, unruled) | Dec. 13, Dec. 14 |
| 14 | When named styles come | First | Late in the formatting tasks (NF:185); yet the first document and the alpha's proposed session both use them | With the save design, after type. Dec. 2 |
| 15 | Line breaking in a format | A preset and scheme per kind | A preset belongs to one scheme (ruled). A document naming its scheme is unruled (CP:440). | A style may name a preset once styles exist. No ruling needed now. |
| 16 | The notation | Its own | The Docket language is Verity's authoring language (ruled). It declares styles and refers to a page setup; it cannot declare one. | No second notation. Spellings by author trial. Dec. 16 |
| 17 | House rules and scripts | Levels 4 and 5 | Scripts are ruled into the alpha. Whether house rules exist is A's own open question. | Dec. 15; house rules wait (section 7.6) |
| 18 | The package | A format file is a package | A package may add formats (guide 250). O9 is proposed; open ruling 16. The alpha's package is the plot's display options. | A saved format file is not yet a package. Dec. 16 |
| 19 | New project | Home with a tab per medium | New or Open; from a format or from dimensions; "No Book or Magazine selection is required" | Yours governs. It needs its own authorisation. |
| 20 | Mixed projects | Open | Several page setups in one project (PROJECT_CREATION.md:12) | Yes for page setups. A docket taking another format's styles is Dec. 8. |
| 21 | Views | Write, Arrange, Outline | Views own focus and zoom, never content (BM05) | After BM05 and BM20 |
| 22 | The page's size | The window takes it from the core | One count is one point now; real sizes are the destination (TD:634). No new reading of old counts in the BM programme (PRG:84). | Old files keep counts. New pages take real sizes from a setup. Dec. 7, Dec. 13 |
| 23 | Placed by rule or by hand | A mark on each frame | Pages have a role, which is release authority only | Revision 1 was wrong that the code records this. A new mark would be needed. Dec. 7 |

Where A and B agree: content is stored by what it is; a project carries what it uses
and opens with no catalogue; an override can be reset alone; the author can ask why
something looks as it does (FT:50); hand-made pages are protected; nothing runs when
a file is opened.

---

## 6. The order of work

Three kinds of work are kept apart.

- **Trials.** Disposable, outside the main tree. They prove an idea. They prove
  nothing about the product.
- **Design.** On paper. A design step produces a reviewed design, not a build.
- **Production.** In the repository, in the tracker's order, each slice with its own
  authorisation, tests first, and two reviews: the other family (roster A3) and a
  fresh Claude review (PRG:93; TRK:11).

Two kinds of evidence are kept apart.

- **Acceptance test:** something that could not pass before the step.
- **Regression evidence:** existing behaviour unchanged. For a pure move this is the
  only honest evidence: "Never manufacture a failure for a pure move" (PRG:91).

### Stage A. Trials. Outside the main tree.

**A1. Formats written out by hand**

- Prerequisites: decision 3.
- Makes possible: a real list of settings and capabilities before any is fixed, and
  which facts of a page setup may differ by docket.
- Saved data: none. Programme touched: none.
- What is written: a plain format, a one-page poster, the twelve-page gallery
  programme, a trade book, a feature magazine with one hand-made feature, a
  screenplay, and one comic page. The last two are there so that the Enter and Tab
  table, frames placed by hand, things attached to a frame, and reading order on a
  hand-made page are all met. Add one case each for writing direction and binding
  side, and for verse whose line ends are the author's.
- Acceptance test: the trial reader refuses a name declared nowhere and says where;
  it keeps a known-but-unoffered thing and marks it idle; it rejects a missing
  requirement. No format line can state a fixed fact of the old reader: a valid
  nine-page old issue and an invalid seven-page one give the same answers whatever
  any format says.
- Blocked by: nothing but decision 3.

**A2. The resolver, as a trial on plain data**

- Prerequisites: decision 3. It informs decisions 8 and 9; it does not need them.
- Makes possible: a worked precedence table you can read before ruling.
- Saved data: none. Programme touched: none. This is **not** BM09.
- Acceptance test: change the inherited value behind an equal override and see only
  the inherited one move; reset just that setting; list every candidate in order;
  the large-print case (16 against a project's 11) and the Long read case under each
  order offered in decisions 8 and 9; two sources using one name; a loop refused; an
  unchanged request does nothing.
- It cannot prove: a panel, permissions, history, or a real caller.
- Blocked by: nothing but decision 3.

**A3. Cases for the save design**

- Prerequisites: decision 3.
- Makes possible: the save design starts from facts.
- Saved data: none. Programme touched: none.
- What is gathered: the surfaces of section 4.1; the field list of section 4.2; a
  hand conversion of one journal that has Undo history; the Document brief's and the
  Record brief's open decisions that overlap this paper.
- Evidence: a reviewed list. This is not the design.
- Blocked by: decision 3 only. Gathering is not designing. Decision 2 settles when
  the design itself may start.

### Stage B. Paperwork in the main tree.

**B1. Record the mapping stop; reconcile the trackers**

- Prerequisites: decision 1.
- Makes possible: any change in the main tree.
- Saved data: none. Programme touched: mapping; Book and Magazine; cleanup.
- What is done: the stop of 26 December is copied into `maps/programme/`, with what
  it means for the freeze and the baseline. The Book and Magazine tracker is
  reconciled with the cleanup. Retired ids keep their successors
  (CLEANUP_CONTRACTS.md:40). The order of section 6 is written into the tracker, or
  the tracker's own order stands.
- Evidence: a review of the changed definitions, and one moved and one new decision
  traced end to end. The inventory's own check is documentation consistency only.
- Blocked by: decision 1.

**B2. The names go into the guide and the word list**

- Prerequisites: B1; decisions 4 and 5.
- Makes possible: every later brief uses one vocabulary.
- Saved data: none. Programme touched: the guide's lines of section 2.3.
- Evidence: the word keeper's read of the changed entries.
- Blocked by: decisions 4 and 5.

### Stage C. Type. Already ruled; not this paper's to change.

The three text milestones. One thing must be settled for them to finish: the plan
makes the third milestone wait on a saved wrap setting, which waits on the save
design, which you ruled comes after type (CP:223-224, 299-300). The alpha plan
says what would resolve it: what of type must be saved "gets its saved form after
it is built" (AD:384-385). The same plan still lists "where S0 falls" as owed
(AD:490-491). Decision 2 asks you to confirm the split.

Relayering (Stage E) and the third milestone edit the same window files
(`paper.rs`, `native/gestures.rs`, `editor/publication.rs`, `editor/resize.rs`).
They should not run at once on those files.

- Saved data: none, until after the save design.
- Programme touched: the text plan.
- Test: the text plan's own (its steps J2, J4 and H1).

### Stage D. The save design. After type.

**SD. One coordinated design**

- Prerequisites: Stage C done, or your word to move it; A3; decisions 6 to 14.
- Makes possible: every production step that changes saved data.
- Saved data: designs it; changes none.
- Programme touched: the text plan's S0; Record; Document.
- What it covers: type's saved things and format things together, including what
  Enter and Tab do after each kind (the next-kind table), since a project carries
  what it uses; each surface of
  section 4.1 with its own treatment; reconciled with the Document brief and with
  Record's upgrade rules.
- Evidence: signed by the save safety watch and read by the other family; a hand
  conversion of a journal with history; each caller that gives up a decision named.
- Blocked by: your ruling on type first; decisions 6 to 14.

### Stage E. Relayering. Production.

**E1. BM04 to BM08: accepted work, views, typing, Undo, saving**

- Prerequisites: B1; a named authorised run for each row.
- Makes possible: safe change anywhere in the window program.
- Saved data: none. Programme touched: Book and Magazine.
- Evidence: regression evidence, by B's own rows (TST:42-75). These are moves.
- Blocked by: decision 1.

### Stage F. Formats. Production, in the tracker's order.

Each step needs B1, its own authorised run, and the steps before it. The programme
each touches is the Book and Magazine row named in its heading, unless it says
otherwise.

**F1. The resolver (BM09)**

- Prerequisites: E1, or your word to take BM09 ahead of BM08; decisions 8 and 12.
- It begins with a pure move: the meaning of a paragraph's nine numbers goes from
  the window into Document. Regression evidence for that move: saved bytes and
  reopened pages unchanged.
- Makes possible: one answer, with its source, for every inherited setting.
- Saved data: none.
- Acceptance test: a custom default, a project choice and a single page override
  each report value and source; one is reset and an unrelated override survives; a
  loop or an unresolved required setting is refused precisely; an unchanged request
  adds no history; the first real caller shows the same answer (TST:79-82).
- Blocked by: decisions 1, 8, 12.

**F2. Choices carried with the work (BM10)**

- Prerequisites: SD signed; decisions 6, 11, 13, 14.
- Makes possible: the alpha's "change the body style once".
- Saved data: yes.
- What is saved: kinds or roles, named styles, overrides, the project's own
  choices, and the next-kind table.
- Acceptance test: an inherited value, a stated value equal to it, and a locally
  different value each survive save and reopen with no catalogue (TST:86-87). A
  shared style is edited, every paragraph that follows it moves, and one Undo puts
  it back. A missing requirement opens to read and refuses an unsafe write. A file
  that uses something new is refused by the shipped older reader, which writes
  nothing. If rows are extended (decision 13), a file that uses nothing new still
  opens there. Text Undo and page
  Undo work after reopening.
- Regression evidence: an old file states the same values after it is read; copy
  and reopen. Its pages compare equal only if old line ends are kept (decision 14).
- Blocked by: Stage D.

**F2b. The format file**

- Prerequisites: F2; decision 16; a separately authorised product programme
  (PROJECT_CREATION.md:16).
- Makes possible: a format can be imported into a project, and a project's choices
  saved as a format. It gives F3 a target and F4 its New.
- Saved data: yes. The file form is new; the project holds copies.
- Programme touched: "Starting a project"; the outside items. It is not a row of
  the Book and Magazine tracker.
- Acceptance test: a format is imported and everything is copied in; the project
  reopens with the file absent; an unknown file form is refused by name; an unknown
  required thing refuses and changes nothing, and the other choices are still
  there; a second import overwrites nothing; a project's choices are saved as a
  format and used again.
- Blocked by: decision 16; the product authorisation.

**F3. The change report**

- Prerequisites: F1, F2, F2b.
- Programme touched: none of the tracker's rows. It is new, and needs your order.
- Makes possible: switching or upgrading a format without surprise.
- Saved data: none of its own.
- Acceptance test: the report lists what the project uses against what the target
  offers, line by line; Cancel changes nothing; applying it is one Undo.
- Blocked by: your order, since the tracker has no such row.

**F4. Pages (BM11 to BM13)**

- Prerequisites: F2; F2b; decision 7; a separately authorised product programme for
  new projects (PROJECT_CREATION.md:16).
- Makes possible: a poster; a programme with a foldout; real paper sizes.
- Saved data: yes.
- Acceptance test: a one-page poster with one photograph, no story and no folio,
  whose artwork is moved, saved and reopened. The twelve-page programme keeps count,
  order and each page's size. A shared setup is changed and its pages follow; one
  page excluded from the edit does not. A generated page stays removable after its setup is
  switched. One inch is 3,657,600 units through to print. Cancel, a bad import and a
  retry leave live work untouched. A later Add uses a chosen setup.
- Regression evidence: a nine-page old issue opens and a seven-page one is refused,
  as today; old 640 by 840 counts are unchanged.
- Blocked by: decision 7; the product authorisation.

**F5. Writing rules as settings (BM14)**

- Prerequisites: F1.
- Makes possible: the magazine flag no longer selects editing behaviour.
- Saved data: no.
- Acceptance test, on **custom data**: one setting is varied and the Tab step
  follows, including the reverse from 120; equal settings under different names give
  equal limits (TST:114).
- Regression evidence: the old issue, as a separate compatibility fixture, behaves
  as today.
- Blocked by: nothing further.

**F6. Linked text and growth (BM15)**

- Prerequisites: F4.
- Makes possible: continuation pages that take a setup, not fixed counts.
- Saved data: no.
- Acceptance test: a docket's continuation setup is changed, the text grows, and the
  new page has that setup's geometry and not the fixed rectangle of today.
- Regression evidence: text grows, a photograph is added to a generated page, the
  text shrinks, and the photograph's page stays; abandoned growth leaves no
  duplicate; incremental layout equals a full rebuild (TST:121-124). Cases for
  these exist today.
- Blocked by: nothing further.

**F7. Collectors and links (BM16)**

- Prerequisites: F6; decisions 10 and 12.
- Makes possible: contents, running heads and numbering as data.
- Saved data: yes, if relation ends are stored.
- Acceptance test: folios and labels for **two sets of edition inputs** at one
  revision; a dangling destination and a layout that will not settle are refused
  (TST:128-131). A note on the second "echo" stays on it through an insert, a
  split and a repagination.
- Retirement condition for the inferred numbering (PUB-40): stored docket policy
  gives 41 and 1 in both directions for **every** issue the old start can produce
  (assembly.md:24). Cases exist today for single issues.
- Regression evidence: old issues keep continuous numbering; a reference at a wrap
  boundary reads the displayed folio.
- Blocked by: decisions 10, 12.

**F8. Objects, assets and inserts (BM17 to BM19)**

- Prerequisites: F7.
- Makes possible: BM20, and the linking rules a custom format reuses.
- Saved data: no.
- Evidence: mostly regression (TST:133-152). One acceptance test: an insert's added
  blank page takes its page setup.
- Note: the guard that stops a Duotone effect on a scaled CAD detail, a ruled alpha
  blocker, is still missing by code reading. Moving the code would carry the gap.
- Blocked by: nothing further.

**F9. Workspace and views (BM20)**

- Prerequisites: F8; the next-kind table saved by F2.
- Makes possible: the screenplay's Enter and Tab.
- Saved data: no.
- Acceptance test: the Enter and Tab table is changed and the editor follows; the
  same in two views; the project reopens with the source format absent and behaves
  the same. What is allowed does not change with panel, mode or wording (TST:156).
- Blocked by: nothing further.

**F10. Editions and output (BM21)**

- Prerequisites: F9; decision 9.
- Makes possible: one content, several outputs.
- Saved data: yes.
- Acceptance test: only an edition's placement is changed, at one content revision,
  and only that edition moves. Hidden answers are absent from the exported text and
  links, not only from the preview. F7's numbering test is repeated on real saved
  editions.
- Regression evidence: preview, proof and export agree; a stale proof is refused
  (TST:164-165).
- Blocked by: decision 9.

**F11. The publisher's own format first (BM22)**

- Prerequisites: F10.
- Makes possible: the proof that the engine needs neither supplied format.
- Saved data: no.
- Acceptance test: with both supplied formats **and** the fixture fallback removed,
  a poster and a mixed-size programme are created, reused, customised, reset and
  reopened; a format named Book gains nothing (TST:170-173).
- Note: package discovery checks its example against the embedded Tideline sample
  (`package.rs:77-103`). That tie must be cut first.
- Blocked by: decision 17.

**F12. Book, then Magazine, as supplied formats (BM23, BM24)**

- Prerequisites: F11.
- Makes possible: Book and Magazine are data.
- Saved data: no.
- Acceptance test: each equals an equivalent custom format; editing a book never
  changes its source format; a new issue is made with no Tideline, and an old issue
  keeps its links (TST:177-186).
- Blocked by: nothing further.

**F13. Retire the Book container; prove independence (BM25, BM26)**

- Prerequisites: F12.
- Makes possible: the aim is met, on one build.
- Saved data: no.
- Acceptance test: B's own, including the injected dependency, the command-line
  tool, recovery and the combined build (TST:189-201).
- Blocked by: nothing further.

### Beside these: what the alpha already owes

Not this paper's to move, and not deferred by it:

- Scripts, and the package return trip with the plot's display options. The scope
  is ruled. The tests' wording is still proposed, and as proposed the trip runs on
  two installations and **includes an upgrade leg** (AD:195, 316). Both wait on open
  rulings 8 and 16 and on briefs that are unruled.
- The alpha's two proposed format tests, "change the body style once" and "change
  the shared page format once" (AD:250-251), are met at F2 and F4. Those sit behind
  BM04 to BM08, and F4 also behind a separate product authorisation. If the alpha
  needs them sooner, that is an order of work for you to change.
- The alpha's lab handout also needs importers, exporters, one Undo and text round
  pictures. None of that is format work. It is not a "first work" of this paper.

### Later, and only if ruled

Installing and upgrading formats as packages in general; house rules; kits.

---

## 7. Decisions for John

Seventeen. They are in the order I would rule them. Each can be ruled alone unless
it says otherwise. Where a decision has parts (i), (ii) and so on, each part can be
ruled alone too. Every recommendation is mine and is not a ruling.

### 7.1 To unblock work

#### 1. Is the Book and Magazine pause lifted, and on what order?

- **Already ruled:** mapping is stopped (26 December). The tracker's rows run in
  order, each on an authorised run (TRK:11).
- **Open:** whether "get back to ... relayering" lifts the Book and Magazine pause;
  whether the mapping freeze and baseline end with the stop; whether BM09 may come
  before BM08.
- **Alternatives:** (a) lift the pause and keep the tracker's order, BM04 first;
  (b) lift it and take the resolver (BM09) first; (c) keep the pause until type is
  done.
- **Recommend:** (a). Record the stop in `maps/programme/`, say the baseline is
  history, reconcile the tracker with the cleanup, then BM04. The trials of Stage A
  already give an early look at the resolver without reordering anything.
- **Example:** under (b) the resolver is built in Document while typing, Undo and
  saving still live in the Book container, so its first real caller is code that is
  about to move.
- **Other programs:** not comparable.
- **Touches:** `maps/programme/`, both trackers, the guide (once the baseline is
  released).
- **Hard to change later:** little. It is an order of work.
- **Needed:** now. Everything in the main tree waits on it.

#### 2. Does type finish with picture wrap proved unsaved?

- **Already ruled:** type before the saving design ("B", AD:485).
- **Open:** the text plan makes the third milestone wait on a saved wrap setting,
  which waits on the save design. Read literally that is a circle. The alpha plan
  says type's saved things get their saved form "after it is built" (AD:384-385),
  and the rulings record notes that consequence was put to you. The same plan still
  lists "where S0 falls" as owed (AD:490-491), and the text plan's step table was
  never brought into line.
- **Alternatives:** (a) confirm the split: the third milestone is done when text
  wraps round a picture in memory, and saving the wrap setting follows the save
  design; (b) move the save design ahead of the third milestone; (c) leave it.
- **Recommend:** (a). Gathering cases for the save design (step A3) does not wait on
  this. Designing does.
- **Example:** under (a) you place a photograph, the text runs round it, and on
  closing the file the wrap is lost until saving is built. The trial must say so.
- **Other programs:** not comparable.
- **Touches:** the text plan's steps H1, H2 and its list of rulings owed before the
  third milestone.
- **Hard to change later:** nothing.
- **Needed:** before the third milestone is planned in detail.

#### 3. May disposable trials start now?

- **Already ruled:** nothing forbids work outside the main tree.
- **Open:** only whether you want it.
- **Alternatives:** (a) yes: steps A1 and A2, in a worktree, thrown away after;
  (b) wait for decision 1.
- **Recommend:** (a). They cost little and they are what decisions 8 and 9 most
  need: a table of real cases showing which value wins.
- **Example:** the trial prints, for "Body in The Last Ferry, large-print edition",
  each candidate value and the winner under each order on offer.
- **Other programs:** not comparable.
- **Touches:** nothing in the repository.
- **Hard to change later:** nothing.
- **Needed:** now, if at all.

### 7.2 Names

#### 4. Which meaning keeps the word "format"?

- **Already ruled:** D5 uses "working format" for the page; G5 says "Formats ...
  live outside" the core.
- **Open:** the guide's use of "format" for one text setting, which carries no
  ruling.
- **Alternatives:** (a) format is the publication format, and the small meaning
  becomes "setting"; (b) keep the guide's meaning and find another word for the
  publication format, such as "design", which B's plans also use.
- **Recommend:** (a). It is how you and the plans already speak. D5 and G5 are
  reworded in the same ruling so neither is left ambiguous.
- **Example:** "Trade paperback is a format. Its body style has a size setting."
- **Other programs:** InDesign separates a document preset (page values) from a
  template file, and calls a local change an override (summary). Word has
  templates, styles and direct formatting (read). LaTeX has classes and packages
  (read). Typst has templates, with set rules and show rules for the small things
  (read).
- **Touches:** the guide lines of section 2.3; the Document brief's Fmt rules; code
  names later. No saved byte.
- **Hard to change later:** the word spreads into every brief and into the Docket
  language, where `format` is already a keyword for a page link.
- **Needed:** before any brief on formats is written.

#### 5. The other names

- **Already ruled:** "piece" is the breaker's. A line breaking preset may be called
  "preset" alone "where it is plain" (guide 105-106). Kind and role are named in
  decision 6, not here.
- **Open:** each row of section 2.1 other than format and setting.
- **Alternatives, where there is a real one:** "format section" in full, or "format
  piece" in full; "page setup", or keep "working format"; "collector", or the
  code's "field".
- **Recommend:** the table as given. These are names only. Ruling them commits you
  to none of decisions 6 to 12.
- **Example:** "the styles in this format" needs no new noun at all, and is the
  wording I would use most.
- **Other programs:** Scrivener calls what a piece of a draft is a section type, and
  how it is set a section layout (summary). InDesign says parent page and override
  (summary).
- **Touches:** the guide and the word list.
- **Hard to change later:** names in saved files and in the Docket language. Not in
  prose.
- **Needed:** with decision 4.

### 7.3 Choices the save design cannot be made without

#### 6. What does a paragraph store: a kind, a role, a style?

- **Already ruled:** nothing. D9 and D13 are proposed. So is the Document brief.
- **Open:** all of it.
- **Alternatives:**
  (a) *Role and style only*, as the Document brief proposes. The role comes from a
  closed list. No kinds. "Dialogue" exists only as a style's name.
  (b) *A kind that declares its role.* The paragraph stores a kind and may store its
  own style. The kind names its role and its usual style. The role is worked out
  from the kind, never stored twice.
  (c) *Role and style, plus an optional kind label.* Three things stored; something
  must check they agree.
- **Recommend:** (b). A screenplay or a comic needs names the program has never
  heard of, and a format must be able to swap looks without touching text. One
  authority for meaning avoids two answers. A paragraph may carry its own style so
  that D13 holds and two Dialogue paragraphs can differ.
- **Example:** a screenplay's "Character" line. Under (a) it is body text wearing a
  style called Character, and nothing but that name says the next line should be
  Dialogue. Under (b) it is of kind Character, a reader hears body text, and the
  format can restyle every Character line or offer Dialogue next.
- **Other programs:** InDesign keeps, on each paragraph style, a separate export tag
  for EPUB and HTML and for PDF (summary). In HTML an element carries the meaning
  and a class is the author's own name (read). Tagged PDF allows an author's own
  structure type if it is mapped to a standard one (summary). Scrivener keeps
  section type apart from section layout (summary). Typst's heading is an element
  with a level that drives the outline (read).
- **Touches:** Document, Record, the draft's role, the window's heading look-ups,
  export tags, the Docket language's paragraph words.
- **Hard to change later:** very. It is what every paragraph in every file says of
  itself. Under (a), adding kinds later means a second conversion.
- **Needed:** before the save design.
- *Gray:* under (b) the first design would cover kinds of text only, and say which
  of the rest (docket, story, frame, object, run) it leaves room for. The style
  list would need composer, tracking, colour, underline, strike and highlight added
  or explicitly left to runs. A's brief also gives a style no record of its source,
  and is inconsistent about whether a copied thing points at the original or at a
  new stored thing; the design settles one.
- **Its cost:** under (b) a change of format can change what a reader is told,
  because the role follows the kind. The Document brief stores the role on the
  paragraph precisely so that restyling cannot change what a thing is.

#### 7. How does a page follow its setup?

- **Already ruled:** pages may share a working format, be excluded from an edit, or
  join a variation (guide D5). "A shared edit updates its linked users" (DB 9a,
  ruled). "The working format determines the page's appearance" (guide 461). So for
  what a setup holds, pages already follow it.
- **Open:** whether a page's **size** is something a setup holds, since today the
  page owns it; which other fields a setup holds; what a parent page supplies;
  whether switching a setup stops a generated page being removable.
- **Alternatives, for size:** (a) *linked*: size follows the setup like every other
  field, and a page may hold an exception; (b) *copied*: the setup's size fills a
  page in once, and later changes reach only new pages, as A's brief has;
  (c) linked only for pages the program makes, copied for pages the author makes.
- **Recommend:** (a), with old pages converted as holding an exception for their
  size so that nothing moves. A parent page supplies repeated artwork and running
  text; a setup may name one and does not carry furniture of its own. Whether the
  program may remove a page stays independent of both.
- **Example:** a twelve-page programme. You change the inside-page setup from 148 to
  150 millimetres wide. You have excluded one of the nine inside pages from edits.
  Under (a) eight pages follow and the excluded one does not. Under (b) nothing
  moves and you resize eight pages by hand.
- **Other programs:** in InDesign an overridden parent item stays linked for the
  attributes that were not changed, and can be detached (summary). QuarkXPress asks,
  when a master is applied, whether to keep or delete local changes (read), and
  lets master pages differ in size (summary). Word carries orientation, columns and
  headers per section, with headers linked to the previous section by default
  (read, summary).
- **Touches:** `PageFacts` (size would become optional), the frame-inside-page
  check, page growth, the rule that promotes a page when its format link changes.
- **Hard to change later:** whether size is linked. It decides what a saved page
  holds.
- **Needed:** before the save design.

#### 8. Which value wins among the format, the project, a docket and a spot?

- **Already ruled:** nothing. Today's code lets a docket's pagination beat the
  publication defaults.
- **Open:** four things.
  (i) Project against docket. A put the project's own choice last, so it wins.
  Revision 1 put the docket last without saying it had changed.
  (ii) Whether a second source replaces a whole format section or merges setting by
  setting.
  (iii) Two sources that use one name.
  (iv) Whether "one kind of docket" is a level. A's Long read is written for it.
  (v) Removing a source: what the values it stated fall back to.
  (vi) Taking one format section from a second format: a stage play with a
  screenplay's page setups.
  Each part can be ruled alone.
- **Alternatives for (i):** (a) the narrower place wins: a docket's choice beats the
  project's; (b) the author's own choice wins over anything supplied, however wide.
- **Recommend:** (a) for (i), with an immediate notice when a change has no visible
  effect, naming what overrides it. Merge by setting for (ii). Refuse a duplicate
  name unless the author merges on purpose for (iii). Leave (iv) out for now and
  say so. For (v), removal is previewed, each value falls to the next level, and it
  is one Undo. For (vi), allow it for a docket first. Reset removes the statement at
  its level, so the value falls to the next; it never writes the inherited value in.
  Run trial A2 first; this is the decision it is for.
- *Gray:* each stored style, kind and page setup would record its own source, not
  one source for the project; and a project's copy would never follow an updated
  source by itself.
- **Example:** the issue's Body is 9 point. "The Last Ferry" uses Long read, Body
  10. You set Body to 11 for the whole project. Under (a) the feature stays at 10
  and you are told why. Under (b) it goes to 11 and loses its own look.
- **Other programs:** CSS orders declarations by origin, then specificity, then
  order, and a declaration equal to the inherited value still counts (read; the
  last clause is my inference). InDesign marks overrides with a plus sign and can
  clear them (summary). Word resolves through document defaults, table, numbering,
  paragraph and character styles, then direct formatting (summary). Whether Word or
  InDesign keep an override equal to the style's value was not established.
- **Touches:** the resolver; what an override records about where it sits; every
  panel that shows a setting.
- **Hard to change later:** the order itself costs no byte, but changing it later
  moves pages in saved files.
- **Needed:** before the save design; before F1.

#### 9. Editions: can a choice belong to one edition, and which wins?

- **Already ruled:** nothing.
- **Open:** whether a statement can be made for one edition only; where an edition's
  choices rank against shared ones; what goes when an edition is deleted.
- **Alternatives:**
  (a) Shared styles, then the edition's styles, then shared spot changes, then
  spot changes made in one edition. This is the review's order.
  (b) An edition's choices beat everything except a spot change made in that
  edition.
  (c) At each level the edition's statement beats the shared one, and a narrower
  level still wins.
  (d) Large print as a scale, not as sizes.
- **Recommend:** (a), stated in one sentence: an edition's styles beat the shared
  styles; a hand change to one paragraph beats both, in every edition, unless it
  was made for one edition. Deleting an edition removes what was stated only for
  it, shown first, as one Undo. Reserve nothing unused: the design records a
  decided meaning, not an empty field.
- **Example:** the project's Body is 11. The large-print edition says 16. One
  caption was set to 9 by hand. Under (a) large print reads at 16 and that caption
  stays 9, with a notice; a docket with its own Body, such as the Long read, is 16
  like everything else. Under (b) the caption is 16 too and the hand change is
  lost in that edition. Under (c) a docket with its own Body stays small in large
  print.
- **Other programs:** InDesign has alternate layouts, and conditional text that is
  not printed or exported when hidden (summary). Vellum makes e-book and print from
  one file (read). Atticus lets a page be included in the e-book only or print only
  (read). FrameMaker uses conditional text for several outputs from one source
  (summary).
- **Touches:** what a stored statement is keyed by; hand placement; output.
- **Hard to change later:** whether a statement can carry an edition. Adding it
  later is another conversion.
- **Needed:** before the save design. Building waits for F10.

#### 10. What may a link end on: a thing, a place, or a stretch of text?

- **Already ruled:** nothing. D10 and D11 are proposed.
- **Open:** what an end may be; what split, join, copy, delete and Undo do to it;
  whether the window's saved inline links convert.
- **Alternatives:** (a) a thing or a place only, as the Document brief proposes, a
  place being a marker in the text; (b) also a stretch of text with two ends;
  (c) (a) now, with (b) accepted as a later conversion.
- **Recommend:** (c), and adopt the Document brief's design as the starting point
  rather than a new one. Rule its join behaviour knowingly: joining two paragraphs
  removes the second one's anchor and relations.
- **Example:** a note on the second "echo" in "alpha echo echo" needs only a place,
  and follows that word through an insert and a split. A translation kept in step
  passage by passage needs stretches, and would wait.
- **Other programs:** a Word bookmark brackets a block and stays with what remains
  if part is deleted (read). An InDesign text anchor is a point, not a stretch, and
  removing it leaves the cross-reference unresolved (summary). In Typst a label
  attaches to an element, not an arbitrary stretch (read).
- **Touches:** Document's text model; the window's inline links; collectors.
- **Hard to change later:** adding stretches later is a conversion; removing them is
  worse.
- **Needed:** before the save design.

#### 11. What happens when a style or kind in use is removed, or is missing?

- **Already ruled:** a damaged document "is opened as far as it can be" (guide R9).
  Only a sound state becomes an editable document (DB 39).
  Without a package, a document still opens and edits (O4, in outline).
- **Open:** the five cases of section 3.6; and whether a style in use may be deleted
  at all.
- The five cases can be ruled as a set or one by one.
- **Alternatives for deletion:** (a) refuse while in use, as the Document brief
  proposes; (b) allow, with a preview of its users and a chosen replacement, as one
  Undo; (c) allow, and fall back silently to its basis, as A's brief has in one
  place.
- **Recommend:** the five cases as tabled, and (b). Never (c). A file with a missing
  requirement opens in a read-only view.
- **Example:** you delete "Caption", used fourteen times. Under (a) you must restyle
  fourteen paragraphs first. Under (b) you are shown the fourteen, choose "Body
  small", and one Undo restores them.
- **Other programs:** InDesign asks for a replacement style when one is deleted, or
  keeps the look and unlinks (summary). What Word does was not verified.
- **Touches:** validation; the read-only view; the format file's way of marking
  what is optional.
- **Hard to change later:** whether a dangling link is ever a valid saved state.
- **Needed:** before the save design.

#### 12. Where does the resolver live, and what does it not do?

- **Already ruled:** the parts table is proposed; G5 is ruled.
- **Open:** the home; the boundary; where a project-wide choice is saved.
- **Alternatives:** (a) in Document, for inherited stored facts only; (b) a new part
  of its own; (c) in Studio.
- **Recommend:** (a). Document already resolves in layers twice. Measured answers
  stay with layout. A collector's result is an answer, never stored. The project
  gets a saved home for its own choices. Collectors that make content are named as
  undecided and left out of the first design.
- **Example:** "which page does chapter 3 start on" is never asked of the resolver.
  "What size is Body in this docket" is.
- **Other programs:** not comparable.
- **Touches:** Document; the window's private knowledge of the nine numbers; the
  parts table stays as it is.
- **Hard to change later:** moderate. It is code, not saved data, except for the
  project's saved home.
- **Needed:** before F1; the project's saved home before the save design.

### 7.4 Old files

#### 13. Extend the rows, or convert?

- **Already ruled:** an alpha file always opens later, by converting (AD:469).
- **Open:** how the new things enter the saved rows, and which surfaces get a new
  check.
- **Alternatives:** (a) *extend*: add optional tails and tagged groups, as the code
  already does for paragraph rules and pagination; a file that uses nothing new
  writes the same bytes, and old files need no conversion; (b) *new row forms*, with
  a conversion and a fresh file; (c) (a) where it fits and (b) where it does not.
- **Recommend:** (c), decided per row in the save design, leaning to (a). One
  coordinated design; a check per surface only where that surface changes. Five
  steps change saved data (F2, F2b, F4, F7, F10). Either they ship in one release,
  or each later one brings its own proved conversion (AD:471-472).
- **Example:** a paragraph gains a kind. Under (a) a paragraph of the default kind
  writes exactly today's bytes, so no row of yesterday's file is rewritten. Under
  (b) every file is rewritten once. Neither spares the two repairs of section 4.2:
  a usable base style, and one answer for heading levels.
- **Other programs:** Word opens an older file in a compatibility mode and converts
  only when asked, warning that layout may change (read). InDesign files cannot be
  opened by earlier versions (summary). Scrivener backs up a project before
  upgrading it (summary).
- **Touches:** every surface of section 4.1; identity numbering; text Undo steps.
- **Hard to change later:** very. It fixes what old and new readers do with each
  other's files.
- **Needed:** at the save design.

#### 14. What is promised to an old file?

- **Already ruled:** an alpha file always opens later, by converting (AD:469). In
  the alpha, conversion uses a free name (TD:1585). Older issues are kept readable
  by the Book and Magazine programme's own rows, not by that ruling.
- **Open:** (i) whether it keeps its old line ends or is laid out again with a
  notice; (ii) whether Undo is kept across a conversion; (iii) whether saving a
  converted file is copy-only after the alpha too; (iv) what counts as "an alpha
  file": native Record or the desktop's journal; (v) which base style and unit an
  old file is given.
- Each part can be ruled alone. For (i): keep old line ends, or lay out again with
  a notice. For (iv): native Record, or the desktop's journal, or both. For (v): a
  supplied plain base style, or one worked out from the file's commonest values.
- **Alternatives for (ii) and (iii):** (a) a fresh file at a free name, Undo and
  Redo carried, earlier sealed generations left in the original; (b) upgrade in
  the same file, Undo stopping at the upgrade, as Record's brief proposes.
- **Recommend:** (a), after the alpha as well. Laid out again, with a notice, unless
  type's "as set" profile is built to hold old line ends. The original is never
  claimed for writing by a newer program. A chosen base style in one unit before
  any reset is offered. Name the alpha file's storage in the same ruling.
- **Example:** you open last month's issue. Under (a) it opens, you are told once,
  and the first Save asks for a new name; the old file is untouched and Undo still
  works. Under (b) the old file is changed in place and Undo stops at today.
- **Other programs:** as for decision 13.
- **Touches:** Save and Save As; the command-line tool's caption and length
  commands, which append to a journal by design and would have to refuse an older
  one.
- **Hard to change later:** the promise itself.
- **Needed:** at the save design; (iv) sooner, since it decides which reader the
  alpha's compatibility test is run against.

### 7.5 Scope

#### 15. Do the alpha's scripts and its package trip stand?

- **Already ruled:** both are in the alpha's scope, on 2026-12-20. The wording of
  their tests is proposed.
- **Open:** a later sentence in the debt list defers "Contract 10" until after the
  alpha and says no extension design is approved. It quotes no ruling. Revision 1
  followed the sentence. Open rulings 8 (how code runs) and 16 (the package file)
  hold both up.
- **Alternatives:** (a) the rulings stand, and the debt list is corrected; (b) you
  now defer scripts, or the package trip, or both, to after the alpha.
- **Recommend:** (a), unless you mean to change scope. Either way, say which.
- **Example:** under (b) the alpha's handout has no captions script and no proof
  that a document survives without its package.
- **Other programs:** Word runs a macro on opening only if it carries a special
  name, and blocks macros in files from the internet by default (read). Typst
  packages are code that runs when the document is compiled; its plugins are
  sandboxed (read; that a package's code runs is my inference from those pages).
- **Touches:** the alpha's scope; the debt list; open rulings 8 and 16.
- **Hard to change later:** nothing; but two briefs wait on it.
- **Needed:** before the script host and package briefs are taken up.

#### 16. What must a format file carry to be imported safely?

- **Already ruled:** reopening a project never runs a script again (guide C8).
  Formats live outside the core (G5). That nothing runs on *import* is a
  recommendation here, not a ruling.
- **Open:** "Starting a project" asks for importing a format file and saving one,
  but is deferred and needs its own authorisation. O9, the package rule, is
  proposed. Revision 1 called the file a package and postponed everything a package
  must declare.
- **Alternatives:** (a) a plain format file with a small contract of its own, not
  yet a package; (b) wait for the package rules and make it a package from the
  start.
- **Recommend:** (a). The contract: a file-form version read first and refused by
  name if unknown; an unknown required thing refuses and changes nothing; optional
  data is marked as optional; the file is self-contained or refused; everything is
  copied into the project; identities are remapped and a second import overwrites
  nothing; nothing runs. Installing, listing and upgrading wait. Whether one page
  setup may travel alone is answered by letting a format hold a single format
  section.
- **Example:** you import a colleague's house format that needs a font you lack and
  a kind your build does not know. Under (a) you are told both, nothing changes,
  and your other choices are still there.
- **Other programs:** an InDesign template opens as a new untitled document
  (summary). A Word `.dotx` cannot hold macros and a `.dotm` can (summary).
  Scrivener exports templates and compile formats as files (summary). Typst imports
  name an exact package version (read).
- **Touches:** the format reader; New; the Docket language, in which the file is
  written.
- **Hard to change later:** the file form, once files are passed around.
- **Needed:** before F4.

#### 17. Which proofs, and which trial works?

- **Already ruled:** nothing.
- **Open:** little; the review and the checkers agree with both proofs.
- **Alternatives:** (a) both proofs; (b) the custom-first proof only, treating the
  old issue as covered by the compatibility rows.
- **Recommend:** (a), the two kept apart. The publisher's own format works with both
  supplied formats and the fixture fallback removed. The old issue reproduces, as a
  separate compatibility fixture, and that is told apart from a new, empty
  Magazine. Trial works: the poster, the gallery programme, a trade book, a feature
  magazine with a hand-made feature, a screenplay, a comic page. The four-page
  alpha and then the 25-page publication stay as the plans have them (NF:13-14).
- **Example:** removing the Tideline sample must not stop a package being found.
  Today it would.
- **Other programs:** not comparable.
- **Touches:** the test corpus.
- **Hard to change later:** nothing.
- **Needed:** the trial works before A1; the proofs before F11.

### 7.6 Not decisions now

- **House rules.** Whether they exist at all is A's own open question. If they do,
  A's boundary is right: one event, one comparison with a fixed value, one action,
  no chaining, no effect on layout that changes whether the rule fires. Nothing
  before the alpha needs them.
- **Kits.** A format that other formats include. Decide when a second format wants
  the same kinds.
- **The Docket language's `format` keywords.** If "format" is renamed, they need a
  decision of their own, with author trials.
- **The independent review.** Done. Later briefs still get one (roster W4).

---

## 8. What was left out, and what was recovered

**Recovered from A in this revision**

- Writing direction, binding side and authored line ends, as trial cases (A1).
- Reading order on hand-made pages, as a trial case; the Document brief already
  proposes a stored reading order per docket (DB decision 18).
- The change report for switching or upgrading a format, as its own step (F3).
- Taking parts of a second format, and removal (decision 8).
- "One kind of docket" as a level: named, and left out on purpose (decision 8).
- A value held at docket level, such as one feature's accent colour: it follows
  from decision 8 and needs no separate ruling.
- Which facts of a page setup may differ by docket: a question for trial A1.

**Still left out, and why**

- The clickable mock's screens. Look and feel is better tried on editable pages.
- A's lists of 19 capabilities, 19 events and 13 actions. Counted by eye, from four
  formats. Trial A1 comes first.
- A's user research. No figure from it is relied on.
- Slots that exist before their content, copy fitting, story jumps, several note
  streams, margin notes that avoid each other, structured objects with nested
  fields, values as tables and series, a "free" mode where one-offs are not shown
  as overrides, editions whose content differs, translations kept in step. Each is
  a real need from A's review. Each needs a capability or a model of its own, after
  F12.
- Locked numbering and linked shared matter. They lean on history and on links
  between files.
- Sheet music, maps, slides, forms.
- Renaming Record's `magazine` module. It names a file, not a format.
- Sizes, costs and dates.

---

## 9. What could not be checked

- **No test, gate or build was run by anyone.** No statement here says a test passes
  today.
- **The saved-file facts of section 1.1** come from one checker's read-only decoder
  over 495 journals in build and worktree folders. Those are mostly test output.
  Your own saved issues were not looked at, and one file could not be decoded.
- **The Document brief** was read by two checkers in the parts they cite, and by me
  in decisions 13 to 18, Txt 5 to 11, Fmt 1 to 8 and Rel 1. The rest was not read.
  Which of its text decisions have been ruled elsewhere was not established beyond
  its own ruling sheet.
- **Record's brief** was read only at its upgrade rules.
- **Other programs.** Adobe's and Final Draft's help pages refused the fetch tool,
  so every InDesign fact is a search summary of a vendor page. Not established:
  what Word does to text when its style is deleted; whether InDesign or Word keep
  an override equal to the style's value; anything about Affinity Publisher.
- **The original Claude Doc** was read by me in revision 1. The checkers used the
  plain-text copy.
- **Not read by anyone:** the inventory's `index.html`; most rows of its path and
  writer tables; the Studio plans beyond the lines cited; D11 to D14 beyond the
  lines cited; most of `docs/reviews/`.
- **Inconsistencies in B, noted and not resolved here:** the first publication is an
  eight-page magazine in one plan and a four-page alpha in the next; path counts are
  given as 250, 374, 395, 466 and 468; the alpha plan lists the Save As race as not
  built, while a later repair records it built and tested, without independent
  sign-off.

---

## 10. Sources

| Short | File |
|---|---|
| Doc | `proposal/MEDIUMS_AND_FORMATS_DOC_COPY.md`, a copy of https://claude.ai/artifact/32ycPdwCTiAxujrSRsfL4U |
| REVIEW.md, the brief, FOUR_BUNDLES.md | `proposal/` in this folder |
| PRG, RSP, TRK, TST | `docs/plans/BOOK_AND_MAGAZINE_PROGRAMME.md`, `_RESPONSIBILITIES.md`, `_TRACKER.md`, `_TESTS.md` |
| PUB-n | `docs/plans/book-magazine/decisions.tsv` |
| audit | `docs/plans/book-magazine/audit/` |
| MAP | `maps/programme/PROGRAMME.md` |
| CP | `docs/plans/CONSOLIDATED_PLAN_2026-12-19.md` |
| BL | `docs/plans/BREAKER_LAYERING_2026-12-20.md` |
| AD | `docs/plans/ALPHA_DEFINITION_AND_EXIT_TESTS_2026-12-20.md` |
| NF, FT | `docs/plans/NATIVE_FORMATTING_...` and `FORMATTING_TASKS_2026-12-18.md` |
| DB | `docs/briefs/DOCUMENT_BRIEF.md`, draft 5 |
| RB | `docs/briefs/RECORD_BRIEF.md` |
| TD | `docs/TECH_DEBT.md` |
| Others cited by name | `docs/plans/PROJECT_CREATION.md`, `REPAIR_ARCHITECTURE.md`, `CLEANUP_CONTRACTS.md`, `DOCKET_GRAMMAR_2026-12-18.md`; `docs/WORDS.md`; `docs/AGENT_ROSTER.md`; `docs/briefs/BRIEFS_RULING_SHEET.md`, `RECORD_RULING_SHEET.md` |
| guide | `docs/BUILD_GUIDE.md` |
