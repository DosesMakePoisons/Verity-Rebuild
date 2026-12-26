# Formats, and taking Book and Magazine apart: one proposal

Written 2026-12-26 for John, to rule from. **Nothing here is ruled. Nothing here is
built. No file in the repository was changed to write it.**

It joins two bodies of work:

- **A.** The format and medium proposals of 25 and 26 December (the Claude Doc "Mediums
  and formats", the review, the saved-form brief, the four bundles, the trial script).
- **B.** The earlier plans: the Book and Magazine programme and its inventory, the
  cleanup, "Starting a project", the first-publication plans, the text plan, the
  breaker's layering, the alpha, the guide, the debt list and the word list.

Citations are `file:line`. Short names are in section 9.

## The short version

1. **A and B want the same thing.** B already says it in its own words: Book, Magazine
   and the publisher's own designs "supply data to one format resolver", and no rule
   "branches on a design name" (PRG:50, 57). A's resolver, its layers and its "say
   which layer set this" are that resolver, described more fully.
2. **A's words collide with ruled words.** "Piece" is ruled for the breaker. "Placement"
   is a guide word twice over. "Kind" is the guide's "role". "Ties" are the guide's
   relations and anchors. This paper proposes one list (section 2).
3. **A is richer than B on what a format holds, and weaker on order.** A starts by
   changing the saved form. B proves the resolver on plain data first, and you ruled
   "all of type first, then the saving design" (AD:485). This paper follows B's order
   and your ruling, and puts A's saved-form brief inside the save design (section 5).
4. **Most of A's first step is already in the alpha's plan.** Its proposed session
   uses "body, caption and heading styles and one shared page format" (AD:137), and
   it lists a page format past its border width as owed (AD:395). The alpha's scope
   is ruled; that session and its tests are still proposed. So named styles
   and a real page description are not new scope. Kinds are.
5. **B has no word for what A calls a medium, and that is fine.** One file type, the
   format. "Medium" becomes a shelf word. No code may ask which one it is.
6. **House rules, scripts and formats shared as packages wait.** The debt list defers
   extension design until after the alpha (TD:84-86). Importing a format file on
   this machine does not wait: "Starting a project" asks for it (step 7).
7. **Thirteen decisions** are in section 6, each with a recommendation, how other
   programs do it, and what it touches.

---

## 1. Where things stand today

### 1.1 The code

Checked by me in `crates/document/src/model.rs` and `publication.rs`; the rest is from
the inventory and audit, read by an agent.

- There is no kind of publication in the code. `Book` is the open project's state in
  the window program. "Magazine" is three things: Record's name for the journal file
  (`verity_record::magazine`), a flag on the editor, and the conventions of one
  bundled file.
- "The bundled Capture is still the root of Magazine behaviour" (audit/assembly.md:7).
  A fresh project still passes through it, so new work inherits its dockets and its
  numbering (assembly.md:18).
- A saved paragraph holds nine numbers and spans of direct formatting. It has no kind
  and names no style (`publication.rs:81-93`). A role exists only in the editing draft
  (`story.rs:115-117`).
- A document has one style, the base style (`model.rs:128`).
- A page keeps its own size as two exact lengths and may link to a working format
  (`model.rs:204-214`). A page format is one field, a border width (`model.rs:219`).
- The window's 640 by 840 is a count with no stated size. You ruled one count is one
  point now, with real paper sizes as the destination (TD:634-638).
- Fixed in general code today: eight pages or the file is refused (PUB-11); a blank
  page is a body frame plus a folio (PUB-25); page size 640 by 840 (PUB-26); indent
  steps of 48 when the magazine flag is set and 18 when not (PUB-27); numbering chosen
  by comparing the dockets with the bundled file (PUB-40); only stored version 1 opens
  (PUB-54).

### 1.2 What is ruled, and what is only planned

| Thing | Status | Where |
|---|---|---|
| The project owns reusable working formats; an imported original stays read-only | Ruled 2026-12-11 | guide D5 |
| Text has a role; text points to a style; relations and anchors | Proposed | guide D9, D10, D11, D13 |
| Book and Magazine are publication formats on the same engine as a custom format | Adopted provisionally | REPAIR_ARCHITECTURE.md:3, 23 |
| "Formats supply conventions and defaults. Publishers can override individual properties and reset them to inherited values." | Provisional contract C5 | TD:78 |
| New project: start from a format or from dimensions; no Book or Magazine choice required | Your direction, 23 Dec, deferred | PROJECT_CREATION.md:3-10 |
| The Book and Magazine slices BM01 to BM26 | BM01-03 done; BM04-26 queued; programme paused | TRK:5-40 |
| The cleanup CL01 to CL23 | Done; paused | CLEANUP_TRACKER.md:3 |
| Preset, scheme, search for line breaking | Ruled 2026-12-19 and 20 | guide section 2; BL:33 |
| All of type first, then the saving design | Ruled 2026-12-20 | AD:485 |
| A later version always opens an alpha file, by converting it | Ruled 2026-12-20 | AD:469 |
| Extension design | Deferred until after the alpha | TD:84-86 |
| The whole of A | Unruled | this folder |

### 1.3 The pauses

- The Book and Magazine tracker says "Paused" and "Reconcile overlap before resuming
  this programme" with the cleanup (TRK:5, 7).
- The mapping programme's rule 2 says Book and Magazine "stay frozen while the
  programme runs" (MAP:12). I found no line that lifts it.
- Your memory file records that on 2026-12-26, about 11:50, you said to stop mapping
  and "get back to building and relayering and structuring the program". That is not
  yet written into `maps/programme/`, and I did not write it.
- The mapping programme's baseline check fails on any new or changed file in the main
  tree outside `maps/programme/` (MAP:25). This paper is kept outside the main tree.

So relayering has your word in conversation, and not yet a written order or a
reconciled tracker. Decision 12 asks for that.

---

## 2. One vocabulary

The guide's rule: a new word goes into section 2 first (H10). A word may have several
meanings, and no two may conflict (WORDS.md:8).

"Guide" is section 2 of the build guide. "A" and "B" are the two bodies of work.

### 2.1 Words that need a ruling

| Word proposed | Meaning | Today | Why this word |
|---|---|---|---|
| **Format** | What a publication is made to: its kinds, order, styles, page setups, layout settings, collectors, workspace, values and editions, as data. Book is a format. | Guide: one setting on text ("Style: a named set of formats"), the page's "working format" (D5), and outside file kinds (G5). B: "a publication format supplies editable defaults" (RSP:49). Your own use: "Start from a format", "import a format file" (PROJECT_CREATION.md:7). | A, B and you already use it this way. The guide's small meaning is the odd one out. |
| **Setting** | One value a style, page setup or paragraph states: a size, an indent, a margin. | Guide: "format". B: "property" (PRG:57). | Frees "format". Plain. |
| **Override** | A setting stated on one paragraph, run, page or docket, over what it would inherit. | Guide: "format mark" for a run. C5: "override ... and reset". Code: `Overrides` in the draft. | One word for every level. "Format mark" becomes "an override on a run". |
| **Kind** | The format's own name for what a thing is: Dialogue, Chapter, Panel. Data, not a fixed list. | A's word. Guide has no entry. | See "role" below. |
| **Role** | The standard meaning a kind maps to: heading of level 2, body, caption, list item, figure. A fixed list the program knows. | Guide section 2: "what a piece of text is, such as heading or body"; D9: every piece of text has a role. Code: `Role` is Body or Heading. | Keeps the guide's word and gives it the job accessible output needs (REVIEW.md:26). A kind says what the author calls it; a role says what a screen reader is told. |
| **Page setup** | A named description of a page: size, margins, columns, bleed, what frames a new page gets, and its furniture. A format has several (cover, body page, foldout). | Guide: "working format". Code: `PageFormat`. B: "page recipe" (TRK:26). A: "Page piece", "page recipe", `parent "body page"`. You: "page setups" (PROJECT_CREATION.md:7-9). Tasks: "named master" (FT:108). | Six names for one thing. This is yours, and it is plain. |
| **Section** (of a format) | One block of a format: its kinds, or its styles, or its page setups. | A: "piece". Guide: "piece" is ruled 2026-12-20 as one item in the breaker's list. | "Piece" is taken, in the same field of work. See decision 2 for the other choice. |
| **Collector** | A stated way of working something out by gathering: a number, a list, a running head. Its result is a value. | A's word. Code: "fields" (folio, running label). The briefs' ruling sheet has Document answer a footnote's number (`docs/briefs/BRIEFS_RULING_SHEET.md:29`). | New word. It names the rule; "value" names the result. That settles A's "Collectors against Values" (REVIEW.md:37). |
| **Edition** | One output of a project: print, reading, e-book, with what it shows and hides. | B: "verified edition and revision" (PRG:62), "two editions" (TST:128). A: the same, and more. One debt entry uses it for a saved copy (TD:1583). | A and B agree. The debt entry's use should be reworded to "copy". |
| **Medium** | A shelf word only: a format that mainly says what things are and how the work goes, which other formats build on. | A's word. Your memory file records you floating mediums as a possible subsection of format on 25 December (its wording, not a quotation). B: no word. | See decision 3. |
| **Capability** | Something the program can do that a format may set and may not add: break lines, flow text, make frames, collect. | A's word. B: "the engine", "shared services". | Enters the guide with the list itself, not before. |
| **House rule** | "When this, then that", over fixed lists. Always said in full. | A: "rule". Guide: a rule is N3, T5; "rules number" is always said in full. | "Rule" alone is taken. Deferred with the thing itself. |
| **Span** | A named stretch of one story, smaller than a docket: a scene, an act. | A's word (FOUR_BUNDLES.md:946). Code: `FormatSpan` is a run of formatting. | Needed later, not at the first steps. Rule it when the first collector needs it. |

### 2.2 Words to keep as they are

| Word | Meaning stays | What changes in A |
|---|---|---|
| Docket | A run of pages with the stories that flow through them (ruled 2026-12-19; the guide's own sentence still owes the amendment) | A's "part" is dropped. A chapter is a docket of kind Chapter. |
| Story | One text with its own chain of frames, ruled 2026-12-19 (in the word list; not yet in guide section 2) | Nothing. A format may name kinds of story. |
| Style | A named set of settings that text points to (D13) | A's "Looks" becomes the Styles section. "Look" is dropped. |
| Relation, anchor | Guide D10, D11 | A's "Ties" is dropped. It is D10 and D11 built. |
| Value, formula | Guide C1, C4 | A's "Values" is the guide's. |
| Placement | One appearance of a source on a page (D14) | A's "Placement" section becomes **Layout settings**. |
| Placement work | The part that holds the distributor | Unchanged. |
| Parent page | A page whose contents repeat on pages that point to it (D5) | A page setup may name one. "Master" (FT:108) is not used. |
| Original | The read-only imported thing (D5; `Own::Original`) | A's "the project's copy" is an original plus working things made from it. |
| Preset | A line breaking preset; "preset" alone only where that is plain. Studio also has a paper-size preset (WORDS.md:988). | B's "preset" for a built-in format (PROJECT_CREATION.md:7) becomes "supplied format", so the word gains no third meaning. |
| Piece | One item in the breaker's list | A stops using it. |
| Part | One part of the program | A stops using it. |
| Package | A file a community shares (guide section 2) | A format file is a package of the data kind. No new idea. |

### 2.3 Words to drop

"Bundle" (it is a format), "design" as a term (it is a format; keep it as an ordinary
word), "recipe", "look", "lead" (say "placed by rule" or "placed by hand", which is
what the code's Authored and Continuation pages already record), "kit" (a format that
other formats include; see decision 11), "customer" stays as ordinary English.

### 2.4 The sections of a format, renamed

| A said | Proposed name | Holds |
|---|---|---|
| Kinds | Kinds | Kinds of docket, story, span, text, run, frame and object, each with its role and the facts it carries |
| Order | Order | What follows what, what may hold what, and which relations a kind may have |
| Lead | Placing | For each kind of docket: frames placed by rule, by hand, or both |
| Looks | Styles | The style each kind uses |
| Page | Page setups | The named page setups |
| Collectors | Collectors | What is worked out, and the generated words |
| Placement | Layout settings | The settings each capability reads |
| Workspace | Workspace | The opening view and what is put in front of the author |
| Values | Values | The facts asked at New and held by the project |
| Editions | Editions | The outputs, and what each shows and hides |
| Ties (Part 5) | folded into Order | Uses guide D10 and D11 |

---

## 3. One layering

### 3.1 The rule in one line

Formats are data. The program names no format. Anything that needs a setting asks one
resolver, which says the value and where it came from.

Three tests, all B's, say whether this holds:

- A custom design given the name Book "gains no chapter behaviour or editing
  privilege" (TST:172).
- "Verify no magazine flag selects editing or storage behaviour" (TST:184).
- The shared engine passes with both supplied formats removed (TST:170, PRG:113).

### 3.2 Which part holds what

No new row in the guide's parts table is needed for the first steps. PRG:23 asks for
the same: these are "responsibilities within the existing dependency rules. They do
not prescribe five new folders".

| Layer | Holds | Lives in | May know | Must not know |
|---|---|---|---|---|
| 1. Content | Stories, paragraphs with a kind and overrides, frames, pages, dockets, values, relations | Document; saved by Record | Stable identities | How anything looks; any format's name |
| 2. A project's format things | Its kinds, styles, page setups, the read-only original, its own overrides | Document; saved by Record | Layer 1 | Format files; what is installed on this machine |
| 3. The resolver | Fixed questions, each answered with a value and its source | Document, as functions over layers 1 and 2 | Layers 1 and 2 | Windows, files, which format it is |
| 4. Capabilities | Line breaking, flow, making frames, paging, collecting, tidying | The breaker, placement work, Studio's pagination | Plain resolved facts handed to them | The layers behind a fact; a format's name |
| 5. The door | Put a format into a project; change, lift and reset a setting; the change-of-format report as a trial run | The door | Layers 1 to 3 | Format files as bytes |
| 6. Format files | Read, check, grade, install, list what is installed | Outside items (a format reader beside the package installer) | The door | Nothing in the core depends on it |
| 7. Session and commands | The accepted revision, editing, history, saving | Today `desktop/src/book/`; after BM04 to BM08, format-neutral homes | Resolved facts | Format names; the magazine flag |
| 8. The window | New and Open, the views, the workspace | Drawing and window; the Windows host | The door; the resolver's answers | It may arrange and offer. It may not permit or forbid by format. |

Notes on the table.

- **Why the resolver is in Document.** It reads only stored things, Document already
  resolves a docket's pagination in layers the same way, and every part may use
  Document's plain types (guide section 9). Studio may not use the door, and does not
  need to: it is handed resolved facts. A separate part is worth making only when a
  second kind of caller forces it: a separate library is for "when complexity, reuse
  or risk justifies the cost" (REPAIR_ARCHITECTURE.md:9).
- **G5 says formats "live outside" the core.** Read with D5, that fits: a format's
  content is never compiled into the core, and a project's working copy is stored
  content like any other. The G5 sentence is ambiguous between this meaning and file
  kinds for import; it should be reworded when "format" is ruled.
- **The breaker's pattern is the house pattern, one level down.** There, the search
  is fixed, a scheme answers eight questions, and a preset is numbers (BL:33). Here,
  a capability is fixed, a format's layout settings are numbers and names, and the
  resolver hands them over. The breaker's plan proposes that Document store the line
  breaking settings "in a form of its own, and never a breaker type" (BL:71-72,
  proposed). The same should hold here: Document stores settings, never a capability's
  own types.
- **Today the window resolves a paragraph's line breaking settings from the project
  and the paragraph** (BL:68-69). That is a second resolver. It should become a caller
  of the one resolver when named styles exist, and not before (CP:482 defers "presets
  in layers beyond two" for exactly that reason).

### 3.3 The Book and Magazine slices on the layers

| Slices | What they are | Layer | A's matching section or idea |
|---|---|---|---|
| BM01-03 (done) | Inventory, old files readable, Tideline separate from opening | Ground | None |
| BM04-08 | Accepted work, views, typing, Undo, saving, each given one home | 7 | None. This is relayering, not format work. A needs it done under it. |
| BM09 | One resolver: properties, sources, inheritance, reset, on a custom design first | 3 | The resolver, "which layer set this", reset |
| BM10 | Carry design choices with the work, with no installed catalogue | 2 | "A project carries its own copy"; the saved-form brief |
| BM11 | Open artwork with no story; legacy checks kept apart | 5, 7 | Lifting the eight-page rule out of general code |
| BM12 | The page recipe from resolved settings | 2, 4 | Page setups |
| BM13 | Page commands use recipes | 7 | None new |
| BM14 | Writing rules out of Magazine mode | 3, 4 | Styles, Order (the Tab step), Workspace |
| BM15 | Linked text and growth; continuation designs | 4 | Placing, Layout settings |
| BM16 | Folios, links, contents, once per edition and revision | 4 | Collectors, relations, Editions |
| BM17-19 | Objects, assets and reuse, technical inserts | 7 | Kinds of frame and object (PUB-55's "design role") |
| BM20 | The desktop sends checked requests; no mode-based permission | 8 | Workspace |
| BM21 | Proof and export one settled edition | 4, 8 | Editions |
| BM22 | A custom format first, with neither supplied format loaded | All | A's proof, turned round (conflict 12) |
| BM23, BM24 | Book, then Magazine, as formats | 6 | The Book and Magazine files of FOUR_BUNDLES.md |
| BM25, BM26 | Retire the Book container; prove independence | All | None |

Where the fixed numbers of section 1.1 go. The inventory files these rows under
several slices (BM09 to BM18); it has no group called format rows.

| Row | Today | Becomes |
|---|---|---|
| PUB-11 | Fewer than eight pages is refused | A check of the old reader only (BM11). A new project may be one page. |
| PUB-25, 96 | A blank page is a body frame and a folio; two paper colours | A page setup in each format. "Geometry and folio role cross as data." |
| PUB-26, 62 | 640 by 840; a frame at least 48 by 28 and inside the page, checked on every edit | The old reader keeps the counts. New pages take size from their setup, and the frame check reads that size. |
| PUB-27 | Indent step 48 or 18 by the magazine flag | One setting, the indent step, in the format |
| PUB-40 | Numbering inferred by comparing with the bundled file | Docket pagination defaults first (assembly.md:25), then a collector in the Magazine format |
| PUB-54 | Only stored version 1 | The save design's question (designed at step 4, built at step 6) |
| PUB-55 | Library kinds by asset key | A kind of frame or object, "independent of an asset key" |

---

## 4. Every conflict between A and B

"Rec." is my recommendation. Each row that needs your word points to a decision in
section 6.

| # | The point | A says | B says | Rec. |
|---|---|---|---|---|
| 1 | The word "format" | The whole recipe; "setting" for the small meaning | Guide: a setting, a page's working format, an outside file kind. Plans and you: a publication format. | "Format" is the publication format. "Setting" for the small meaning. Decision 1. |
| 2 | "Piece" | Ten kinds of piece; the unit shared and layered | Ruled 2026-12-20: one item in the breaker's list | A gives it up. "Section". Decision 2. |
| 3 | "Part" | A chapter or a scene is a part | "Part" is a part of the program. The unit above the page is the docket. | A chapter is a docket of a kind. A scene is a span. Decision 2. |
| 4 | Kind against role | A paragraph has a kind | Guide D9: text has a role. The draft has `Role`. | Both: a kind maps to a role. Decision 2. |
| 5 | "Placement", "Ties", "Looks", "rule" | Section names | Guide words already: placement (D14), placement work, relation, anchor, style, rule | Rename A's: Layout settings, relations, Styles, house rule. Decision 2. |
| 6 | The page | "Page piece", "page recipe", `PageRecipe` | "Working format" (D5, ruled), `PageFormat`, "page recipe" (BM12), "page setups" (yours), "master" (tasks) | "Page setup". Decision 2. |
| 7 | Medium and format | Two levels. A medium says what exists and "opens on" a view with tools. | One level, the design. "The name of a design ... confer[s] no editing powers" (PRG:50). | One file type. "Medium" is a shelf word. A format may arrange and offer, never permit. Decision 3. |
| 8 | What is shared | The piece: "a page recipe ... can be saved, sent and installed by itself" | The format: "import a format file"; choices "saved separately as a reusable format" (PROJECT_CREATION.md:7). Guide O9: a package is one file. | The format is what is shared and installed. Sections are what is layered inside. A format may hold one section. Decision 3. |
| 9 | How many layers | General, medium, format, kind of docket, docket, project, spot; "any piece at any layer"; Part 5 pulls back | "A custom default, a publication choice and a single page override" (TST:79). The breaker: two layers now, more deferred (CP:482). | Four the author can see: format, project, docket, spot. "Builds on" goes two deep. Each section has stated layers. Decision 4. |
| 10 | Who resolves, and where | One resolver, no home named | "One format resolver", no crate named (PRG:50). The window resolves line breaking (BL:68). No row in the parts table. | In Document. No new row. The window's own resolving is debt to fold in. Decision 5. |
| 11 | What comes first | Kinds, styles and the page in the saved form, form number 2 | Resolver on plain data (BM09), then on disk (BM10): "Hold if durability would require an unapproved representation change" (TST:88). "No general file migration ... is authorised" (PRG:84). Ruled: type first, then the saving design; every saved-file step waits on S0 (CP:58-59). | B's order. The saved-form brief becomes an input to S0. Decision 6. |
| 12 | The proof | "The bundled sample ... reproduce[s] what the program does today" from data | "Publish a custom design first", with neither supplied format loaded (TRK:36). Eight blank pages "do not define a new project" (PROJECT_CREATION.md:3). | Both tests. Custom first proves the engine is free. "Today reproduces" proves nothing was lost. Decision 9. |
| 13 | Converting an old file | Form 1 is read by a conversion; a note once | The first-publication plans set a rule for the conversions they had in view (old object groups, the old calculator): "Opening an old file must cause no conversion, journal write or page movement. Preview each conversion and make acceptance reversible" (F18:42; SL:49). A legacy file "can only be saved forward as a journal copy" (PUB-73). Ruled later: an alpha file always opens, by converting. | Read the old form into memory and write nothing. The file changes only when the author saves, to a free name, having been told. Decision 7. |
| 14 | When named styles come | First | "Reusable styles, slots, edition choices and repeatable groups" are Phase 7 (NF:185). But the first document needs "paragraph styles" (F17:11), and the alpha needs three styles and a shared page format (AD:137). | B disagrees with itself. Plain named styles and page setups come early, with the save design. Slots, repeatable groups and house rules stay late. Decision 6. |
| 15 | Line breaking settings in a format | `[break lines] preset "Body" scheme "Exact"`, per kind | Settings resolved from the project and the paragraph. A preset belongs to one scheme (ruled, guide section 2). "Presets shared as files" is deferred (CP:483). A document naming its scheme is unruled (CP:440). | A line breaking preset becomes a setting a style may name, once styles exist. The rules number guards changes. No new ruling now. |
| 16 | Editions | Part of the resolver from the start; hand placement is kept per edition | "Edition and revision" in output only (BM16, BM21). Editions are Phase 7 (NF:185). | Reserve room in the save design. Build after one format per project works. Decision 8. |
| 17 | The notation | A notation of its own for bundles | The Docket language is Verity's authoring language (ruled, ruling 15). Its grammar already has `style`, page fields and a reference to a working format, and cannot declare one (DOCKET_GRAMMAR:35-53). New spellings need author trials (PD:251). | No second notation. A format file is written in the Docket language, grown by trial. FOUR_BUNDLES.md is a paper exercise only. Decision 10. |
| 18 | House rules and scripts | Levels 4 and 5 | "Contract 10 remains deferred until after Alpha ... No extension design is approved here" (TD:84-86). Open rulings 8 and 16. Yet the alpha has a script and one package (AD:316; TD:949). | After the alpha. Draw A's hard boundary on paper then. Decision 10. |
| 19 | The list of capabilities | 19 capabilities, 19 events, 13 actions, counted by eye | No list. BM15 to BM21 are the capabilities, as moves of existing code. | No list is fixed until six formats are written out, and each capability is built by its own brief. Section 7. |
| 20 | New project | Home, a tab for each medium | New or Open; start from a format or from dimensions; "No Book or Magazine selection is required" (PROJECT_CREATION.md:8) | Yours governs. A tab is a search of installed formats. "From dimensions" is always there. |
| 21 | Mixed projects | Open: may one project hold parts in different mediums? | Yes for pages: a cover, nine inside pages and a foldout in one project (PROJECT_CREATION.md:12) | Several page setups in one project from the start. A docket may take another format's styles and setups (the "Long read"). Different kinds and order inside one project waits. |
| 22 | Views | Write, Arrange, Outline | Modes today are Type, Select, Preview. Views own focus, zoom and scroll, never content (BM05). | Views are their own step, after BM05 and BM20. |
| 23 | The page's size | "The window takes page size from the core" as step 1 | Ruled: one count is one point now; real sizes are the destination (TD:634). But "no new physical interpretation of old counts is authorised" by the BM programme (PRG:84). The alpha wants A4 at true size (AD L4). | The old reader keeps counts. New pages get real sizes from a page setup. The move is done once, in the save design. Decision 6. |
| 24 | The start | "Steps 2 and 3 do not touch Book or Magazine" | BM04 to BM26 are strictly serial and paused. Mapping rule 2. Your word of 26 December. | Paper steps and the no-save steps may start. Code in `desktop/src/book/` waits for your written order. Decision 12. |

Where A and B agree, and nothing needs ruling: content is stored by what it is; the
project carries what it uses and opens with no catalogue (BM10; O4); an override can be
reset one at a time (C5; task 006); "explain why this looks different" (task 010,
FT:50); hand-made pages are the author's and are protected (BM15); nothing runs when a
file is opened (TST:144; guide C8).

---

## 5. One build order

Two tracks run beside the text engine's three milestones, which you ruled come first.

- **R, relayering.** B's shared moves. No new behaviour.
- **F, formats.** What makes a format data.

A step's test is something that could not be done before it.

| Step | Track | What is done | Changes the saved form | Touches `desktop/src/book/` | Makes possible | Test | Ties |
|---|---|---|---|---|---|---|---|
| 0 | paper | The words of section 2 go into guide section 2 and the word list | No | No | Every later brief uses one vocabulary | The word keeper's read finds no two conflicting meanings; the record keeper finds the rulings written down | H10 |
| 1 | paper | The two paused trackers are reconciled: which BM rows the cleanup already met; BM04 to BM26 restated against this order | No | No | A tracker that is true | Each of the 185 decisions has one owner and one step; the inventory's own check passes | TRK:7 |
| 2 | F | Six formats written out as files: a plain one, a poster, the gallery programme, Book, Magazine, Screenplay. A trial reader grades each line. | No | No | The list of settings and capabilities is found before anything is fixed | The reader refuses a name declared nowhere, and keeps and marks idle a thing it does not know. Every fixed number of section 1.1 appears in a file, and nowhere is one left to "the program". | A's four bundles; PROJECT_CREATION.md:12 |
| 3 | F | The resolver, on plain data, saving nothing | No | No | "Which value won, and why" | B's own: a format default, a project choice and a page override each report value and source; one is reset alone; two formats with different names and equal settings agree; a loop is refused (TST:77-81) | BM09; task 010 |
| 4 | paper | The save design takes in formats: kinds, named styles, overrides, page setups with real sizes, the original, room for editions | Designs it | No | One conversion, not four | The save safety watch signs it; the conversion of the bundled file is worked by hand; every test of step 6 and 7 has a case | S0; saved-form brief |
| 5 | R | Accepted work, views, typing, Undo and saving each get one home | No | Yes | Anything in the window program can change safely | B's tests for each (TST:42-75) | BM04-08 |
| 6 | F | Kinds, named styles and overrides are saved. Built twice, as Record's rule asks. | Yes | A little | The alpha's "change the body style once" | The saved-form brief's tests 1 to 8, 11 and 12. Inherited, equal-but-stated and locally different values each survive save and reopen with no catalogue (TST:84-86). | BM10; alpha F1 |
| 7 | F | Page setups; a project may be one page; New from a supplied format, an imported format file, or dimensions | Yes | Yes | A poster; a programme with a foldout; A4 at true size | A one-page poster with no story and no folio. The twelve-page programme keeps count, order and each page's size through save and reopen. An old 640 by 840 file is unchanged. The saved-form brief's tests 9 and 10. | BM11-13; alpha F2, L4; TD20 |
| 8 | F | The bundled file's fixed numbers and the magazine flag's choices move into the Magazine format | No | Yes | The program names no format | Today's tests pass unchanged. Equal settings under different format names give equal limits (TST:114). No flag selects editing or saving (TST:184). | BM14, and PUB-40 from BM16; PUB-27 |
| 9 | F, R | Collectors and relations: folio, running head, contents and numbering stop being written by hand | Yes | Yes | A book's contents and notes | Folios and labels for two editions; old issues keep their numbering (TST:128). A relation survives a move (D11). | BM15-16 |
| 10 | F, R | Workspace and views; the desktop sends checked requests | No | Yes | The screenplay's Enter and Tab | The trial script's session gives the same stored lines in the window. What is allowed does not change with panel, mode or wording (TST:156). | BM05, BM20 |
| 11 | F | Editions | Yes | Yes | One content, several outputs | Preview, proof and export agree and a stale proof is refused (TST:164-165). A's case: an exam with and without its answers. | BM21 |
| 12 | F | The publisher's own format first, then Book, then Magazine | No | Yes | Book and Magazine are data | B's: with both removed the engine passes; a format named Book gains nothing; editing a book never changes its source format (TST:168-184) | BM22-24 |
| 13 | R | The Book container is retired; independence is proved on one build | No | Yes | The aim is met | TST:189-201 | BM25-26 |
| 14 | later | Formats as packages (versions, upgrade, an installer that lists them); house rules; scripts | Yes | No | Downloadable formats | The package return trip with a format in it (X14). Opening and installing run nothing. | After the alpha; open rulings 8, 16 |

Reading the table.

- **Steps 0 to 4 change no saved file and touch no Book or Magazine code.** They can
  run beside the text engine. Step 3 is the cheapest real test of the whole idea.
- **Steps 6 and 7 are where your ruling bites.** "Type first, then the saving design"
  puts them after the third text milestone unless you move them. They are also what
  the alpha's two format tests wait for.
- **Step 5 is not format work** and nothing in A covers it. It is B's, and everything
  from step 7 on in the window program stands on it.
- **Objects, assets and inserts (BM17 to BM19)** run on track R wherever they fit.
  They are not shown as steps because no format idea depends on them.
- **New formats after step 12** each need what they need: a screenplay needs steps 9
  and 10; a comic needs frames placed by hand, tidying and reading order, which are
  capabilities with briefs of their own.
- **A's revised order (Doc, Part 5) against this one.** A put the saved kind first and
  the resolver third. Here the resolver is third of the paper-and-trial steps but
  first to be built, because it costs no saved-form change and tests the list of
  questions before they are frozen into a file. The breaker did the same: TeX was
  worked on paper before the search was fixed.

---

## 6. Decisions for John

Thirteen. Each can be ruled alone. Where A had several lists, they are merged here:
A's six from the Doc, the nine of the saved-form brief, and the hand-off's eight.

"Others" is from general knowledge of those programs, not checked in this session.

### 1. Which meaning keeps the word "format"?

- **Recommend:** the publication format. The guide's small meaning becomes "setting".
- **Others:** InDesign and Word say "formatting" for the small thing and "template"
  or "document preset" for the large. LaTeX says "class". Typst says "template".
  Scrivener says "compile format".
- **Touches:** guide section 2 (Style, Format mark), D5, D13, G5; the word list; type
  names `Formats`, `FormatSpan`, `PageFormat`, `Own::Format`, which can be renamed in
  a later step of their own. No saved byte changes.

### 2. The other words of section 2.1, as one sheet

- **Recommend:** as the table gives them: setting, override, kind and role, page
  setup, section, collector, edition; "piece", "part" and "placement" keep their
  ruled meanings.
- **The one real choice:** "section" for a block of a format, or keep "piece" and
  always say "format piece" in full, as "line breaking preset" is said in full.
  I recommend "section": fewer chances to misread a brief about text.
- **Others:** InDesign has paragraph styles and no kinds. Word has styles with an
  outline level. HTML and tagged PDF split the two as this does: a class is the
  author's name, a tag is the standard meaning.
- **Touches:** the guide and word list now; every later brief; A's papers if they are
  kept. A debt entry for each word ruled on paper.

### 3. Is there one file type, and is "medium" only a shelf word?

- **Recommend:** yes to both. A format is what is shared, installed and carried by a
  project. Its sections are what the resolver layers. A format may arrange the
  workspace and offer tools. It may never permit or forbid.
- **Why:** B's test is that a name confers nothing. Two file types invite code that
  asks which medium this is.
- **Others:** Final Draft and Scrivener ship fixed kinds of project. InDesign has one
  document type and templates. Typst has one, the template. Figma has one, the
  library.
- **Touches:** Home and New in the window; the format reader; nothing saved.
  This merges A's "is the piece the unit" and "one file type or two".

### 4. How many layers, and how deep?

- **Recommend:** four the author can see: the format, the project, a docket, a spot
  (a page, a frame, a paragraph, a run). A format may build on one other, which may
  build on the plain one, and no deeper. Each section says which layers it may sit
  at. A change with no visible effect says so at once and names what overrides it.
- **Others:** Word has template, style, direct. InDesign has a based-on chain plus
  local overrides, with a plus sign and "clear overrides". CSS has a long cascade and
  needs an inspector to explain it. Scrivener's compile has three hidden layers and
  is the complaint A's research found most often.
- **Touches:** the resolver's questions; the save design (an override records its
  layer); every panel that shows a setting.

### 5. Does the resolver live in Document, with no new part?

- **Recommend:** yes, for now. The format reader is an outside item. Revisit when a
  second kind of caller appears, or when collectors need pages.
- **Others:** not comparable; this is Verity's own structure. The nearest house
  example is the breaker, which got its own part because it had a fixed join and two
  users from the first build.
- **Touches:** Document's size; the parts table stays as it is; `xtask/src/parts.rs`
  unchanged.

### 6. Does the saved form wait for the save design, and take everything at once?

- **Recommend:** yes. The resolver is proved on plain data first. Kinds, named styles,
  overrides, page setups with real sizes and the format's identity then enter the
  saved form in one design and one rise of its number. Your "type first" ruling
  stays; if you want the alpha's two format tests sooner, steps 6 and 7 are the ones
  to move up.
- **Within it, the saved-form brief's choices, which I recommend as written:** a kind
  is stored data and not a fixed list; a kind and its style are two things; a style
  has a basis and states only what differs; a paragraph's nine numbers become
  overrides that can say "as the style says"; a page keeps its own size; furniture is
  part of the page setup; the imported format's name, maker and version are recorded
  (the brief adds one new stored thing for this, beside the original).
- **Others:** InDesign and Word change their file form with each major version and
  convert on open. LaTeX and Typst have no saved form beyond the source.
- **Touches:** Document and Record together, arm by arm; a twin build (roster W1);
  every reader of a paragraph's style in the window; the old reader. The largest
  blast radius in this paper.

### 7. What happens to an old file?

- **Recommend:** it always opens. It is read into memory and nothing is written. It is
  drawn the same, because every value that drew it is still stated in the same place.
  Nothing is guessed: a paragraph that looked like a heading stays body text with
  overrides. The file on disk changes only when the author saves, to a free name,
  having been told once.
- **Why:** it meets your ruling that an alpha file always opens by converting, and it
  keeps the earlier plans' rule that opening causes "no conversion, journal write or
  page movement" on disk. That rule was written for narrower conversions; this
  extends it to the saved form.
- **Others:** InDesign opens an older file as an untitled converted copy. Word opens
  in "compatibility mode" and converts on request. Pandoc guesses headings, and is
  wrong often enough to matter.
- **Touches:** the old reader; Save and Save As; one conversion with a proof.

### 8. Are editions in the save design from the start?

- **Recommend:** room for them, yes. Building them, no, until one format per project
  works (step 11). State now that a change made at a spot applies to every edition
  unless it is made "in this edition", and that hand placement can be kept per
  edition.
- **Others:** InDesign has alternate layouts, little used. Vellum and Atticus make
  print and e-book from one text. Scrivener compiles to several targets. Final Draft
  has revision sets, which are closer to history than to editions.
- **Touches:** the save design only, now. Later: the resolver, placing, output.

### 9. Which proofs, and which works first?

- **Recommend:** two proofs, both B's and A's: the publisher's own format works with
  neither supplied format loaded, and today's behaviour reproduces from the Magazine
  format with the old tests unchanged. First works, in order: the one-page poster,
  the twelve-page gallery programme, the alpha's lab handout, a trade book, a
  Tideline issue. The screenplay is the first new one.
- **Others:** not comparable.
- **Touches:** the test corpus (TST:11 already lists most of these); the order of
  steps 7 to 12.

### 10. Do house rules, scripts and formats as packages wait until after the alpha?

- **Recommend:** yes. Importing one format file into a project, and saving a
  project's choices as a format file, come at step 7, as "Starting a project" asks
  (PROJECT_CREATION.md:7, 23). What waits is the package side: versions, upgrade,
  the installer. Formats are written in the Docket language, grown by author
  trials, with no second notation. Before the first house rule exists, the guide
  states A's boundary: one event, one comparison with a fixed value, one action, no
  chaining, no effect on layout that changes whether the rule fires.
- **Others:** InDesign has GREP styles and scripts. Word has macros, which run on
  open and are the cautionary case. Typst has show rules, which are code. Final
  Draft has none.
- **Touches:** nothing now. Later: open rulings 8 and 16, the script host, the
  package brief.

### 11. Are Math and Dynamic kits?

- **Recommend:** not yet a thing. Values, formulas, equations and plots are in the
  alpha already as core and imports. A "kit" is a format that other formats include;
  decide when a second format wants the same kinds. On Home, a tab is a search, so a
  project can show under two.
- **Others:** LaTeX packages; Typst packages; Word add-ins.
- **Touches:** nothing now.

### 12. May the work start, and under what order?

- **Recommend:** steps 0 to 4 may start now. They change no saved file and no Book or
  Magazine code. Step 5 onward needs your written word that relayering has resumed,
  and step 1 done first. That word should also go into `maps/programme/`, which still
  says frozen.
- **Touches:** the two trackers; the mapping programme's notes.

### 13. Should the other model family read this before you rule?

- **Recommend:** yes. Every test of A was done by copies of its author, and this
  paper is by the same family. The roster asks for a second opinion on a brief before
  you rule (W4). Codex is expected back today.
- **Touches:** a day, and one hand-off.

Each ruling made on paper should get a debt entry with a named moment to revisit. The
natural moment for 1 to 5 is the end of step 3, when the resolver has run. For 6 to
8, the day the save design is signed.

---

## 7. What was left out, and why

- **The clickable mock's screens.** They are inventions to push against. Look and
  feel is better settled by trying it on editable pages, as you have said.
- **A's catalogue of 19 capabilities, 19 events and 13 actions.** Counted by eye, from
  four formats, by the proposal's own author. Step 2 writes six formats first.
- **The fourteen works table and the thirteen further works of the review.** They
  argue for the idea. They are not a plan. The ones that matter are in decision 9.
- **The user research (Doc, Part 3).** It could not read Reddit and leaned on search
  summaries. Its strongest finding, that one work is needed in several formats, is
  carried by editions. No figure from it is relied on here.
- **Sheet music, maps, slides, forms.** Each needs a capability of its own.
- **Reading typed text into facts, exchange files, revision history, nested index
  entries, a panel across the spine.** A found these need code whatever a format
  says. Each is a brief of its own, after step 12.
- **Linked shared matter across projects, and locked numbering.** Real needs from the
  research. Both lean on things not yet designed (links between files; history).
- **Renaming Record's `magazine` module.** The audit calls it product work
  (assembly.md:27). It names a file, not a format. Leave it.
- **BM04 to BM08, BM13, BM17 to BM19 in detail.** They are B's and unchanged.
- **The 164 formatting tasks one by one.** Only those that bear on formats are cited.
- **Sizes, costs and dates.** Nothing in A or B sizes this work, and I did not.

---

## 8. What I could not read or check

- **The plans were read by five agents, not by me line by line.** I read their notes
  in full, and read `PROJECT_CREATION.md`, `REPAIR_ARCHITECTURE.md`, the guide, the
  code standard and the roster myself. Their notes are in the shared notes folder
  (B1 to B5).
- **Not read by anyone:** `docs/plans/book-magazine/index.html`; most rows of
  `paths.tsv`, `reviewed.tsv` and `writers.tsv`; `BOOK_AND_MAGAZINE_FILES.md` beyond
  its 87 rows in outline; `CLEANUP_CONTRACTS.md`; the reviews under `docs/reviews/`;
  the Studio and D11 to D14 plans; the mapping programme's data tables.
- **The Docket grammar** was reached by an agent's search, not read in full.
- **The citations were checked once** by a separate agent against the sources: about
  105 line citations, of which about 20 were wrong, off by a line, or overstated. All
  were corrected. Quotations from the Claude Doc were not part of that check.
- **No gate, test or script was run.** Whether any test named here passes today is
  not known. The inventory's hashes were compared with the tree by an agent and
  matched.
- **The code was spot-checked in two files only.** The rest of section 1.1 rests on
  the inventory and audit.
- **Record was not re-read**, as the saved-form brief also says. Decision 6's blast
  radius in Record is therefore a floor.
- **"How other programs do it"** is from general knowledge.
- **Inconsistencies found in B and not resolved here:** the debt list defers the
  script host to after the alpha (TD:220) and also records your ruling that the
  captions script runs in the alpha (TD:949); the first publication is an eight-page
  magazine in one plan and a four-page alpha in the next, never reconciled; path
  counts are given as 250, 374, 395, 466 and 468; the text plan says the save design
  "may run at any time" (CP:246) while the alpha plan records "type first, then the
  saving design".

---

## 9. Sources

| Short | File |
|---|---|
| Doc | https://claude.ai/artifact/32ycPdwCTiAxujrSRsfL4U (five parts) |
| REVIEW.md, saved-form brief, FOUR_BUNDLES.md | `proposal/` in this folder |
| PRG | `docs/plans/BOOK_AND_MAGAZINE_PROGRAMME.md` |
| RSP | `docs/plans/BOOK_AND_MAGAZINE_RESPONSIBILITIES.md` |
| TRK | `docs/plans/BOOK_AND_MAGAZINE_TRACKER.md` |
| TST | `docs/plans/BOOK_AND_MAGAZINE_TESTS.md` |
| PUB-n | `docs/plans/book-magazine/decisions.tsv` |
| audit | `docs/plans/book-magazine/audit/` |
| MAP | `maps/programme/PROGRAMME.md` |
| CP | `docs/plans/CONSOLIDATED_PLAN_2026-12-19.md` |
| BL | `docs/plans/BREAKER_LAYERING_2026-12-20.md` |
| AD | `docs/plans/ALPHA_DEFINITION_AND_EXIT_TESTS_2026-12-20.md` |
| F17, F18, SL, NF, FT, PD | The first-publication plans of 17 and 18 December, in `docs/plans/` |
| TD | `docs/TECH_DEBT.md` |
| guide | `docs/BUILD_GUIDE.md` |
