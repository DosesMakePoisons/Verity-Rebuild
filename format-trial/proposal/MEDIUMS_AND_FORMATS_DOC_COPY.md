<!-- A plain-text copy of the Claude Doc at https://claude.ai/artifact/32ycPdwCTiAxujrSRsfL4U, revision 16, taken 2026-12-26 by script for a reader who cannot open the Doc. Tables are flattened to rows. The Doc is the original. -->

# Mediums and formats: the theory and how it fits the code

2026-12-25 · the owner

## Part 1, written blind: three words and six layers

A kind of publication becomes data the program reads, in three nested things: a medium says what exists, a format says how it looks, and a style is the look of one kind of text.

Part 1 was written before reading any code. It rests on the owner’s stated aim, his rulings, and the clickable mock. The only code knowledge behind it is the list of file names in the working tree.

| Word | What it is | How many | Who makes it | 
| Medium | A way of working: the kinds of part, text and frame, what leads, and the opening view | Few | The program’s makers, and a determined author | 
| Format | One recipe inside a medium: its answers to the medium’s choices, the look of each kind of text, page, grid, output | Many | Anyone; downloadable | 
| Style | The look of one kind of text | Many per format | The format; a project may override | 

The guide already uses “format” for one setting on a run of text. One of the two meanings needs a new word; this document uses “format” for the recipe and “setting” for the small meaning.

The layers, bottom to top. Nothing in layers 1, 2, 5 or 6 may name a medium.
- Content. Stories of paragraphs, each with a kind; objects with the data they were made from; parts. No look and no position.
- Placement. Frames on pages, each marked as made by rule or drawn by hand.
- Medium. Data.
- Format. Data.
- Capabilities. Code behind fixed questions: line breaking, script pages, tidying rough boxes, floats, numbering.
- Views. Home, Write, Arrange and Outline. A view asks what the medium offers and never checks which medium it is.

## What a medium file holds

A medium file declares nine things, and three very different mediums fit the same nine.

| A medium declares | Book | Screenplay | Comic book | 
| Part kinds, in order, and which repeat | Front matter, Chapter (repeats), Back matter | Title page, Scene (repeats) | Cover, Page (repeats) | 
| Kinds of text | Chapter title, Body, Block quote, Note, Running head | Scene heading, Action, Character, Parenthetical, Dialogue, Transition | Caption, Balloon, Sound | 
| What follows what | Chapter title, then Body; Body, then Body | Character, then Dialogue; Dialogue, then Character | Caption, then Balloon; Balloon, then Balloon by the other speaker | 
| Kinds of frame | Text frame, made by rule | None by hand | Panel, Balloon, Caption box | 
| What leads in each part kind | The text | The text | The page | 
| Opening view | Write | Write | Arrange | 
| Tools and capabilities it names | Styles, Chapters, Notes, Contents, Index | Next kind of line, Script pages, Scenes, Cast | Tidy boxes, Gutters, Balloons, Page layouts | 
| Kits it switches on | None | None | None | 
| Choices, each with allowed answers | Trim size, body type, how a chapter opens, running heads, where notes go | Feature or shooting script, scene numbers, revision colours | Page size, gutter, tiers to a page, reading direction | 

Two more entries complete the file: what it asks when a project starts (title, author, issue), and its name, maker and version.

A sketch of the Screenplay medium, to show the scale. The syntax is illustrative.

```
medium   Screenplay   maker Verity   version 1
builds on  general 1

part  Title page
part  Scene        repeats   leads text

text  Scene heading   then Action      or Character
text  Action          then Action      or Character, Scene heading, Transition
text  Character       then Dialogue    or Parenthetical
text  Parenthetical   then Dialogue
text  Dialogue        then Character   or Action, Parenthetical, Scene heading
text  Transition      then Scene heading

opens on  Write
uses      next-kind, script-pages, numbering(Scene heading)

choice  script kind      Feature | Shooting
choice  scene numbers    off | left | both
asks    Title, Written by
```

The general medium is the same file type with the fewest entries: one part kind, one kind of text, the text frame, and no choices. Every other medium builds on it and adds.

## Formats, kits, the tool catalogue and the index

A format is a medium plus a set of answers, so the form for making one is generated from the medium and needs no screen of its own.

A format file holds:
- the medium it belongs to, by name, maker and version;
- its scope: a whole project, or one part kind (a single feature or department in a magazine);
- an answer to each of the medium’s choices;
- a style for each kind of text the medium names;
- page size, margins, columns and grid;
- furniture: folios, running heads, rules;
- the outputs it supports;
- its own name, maker and version.

A format file is data. Nothing in it runs when it is installed, opened or applied.

A kit file adds kinds of content that any medium may switch on. Math adds Definition, Theorem, Proof and Equation with numbering. Dynamic adds values, calculations, tables, charts and reader controls. A maths textbook is the Book medium with the Math kit; the lab handout is a plain medium with the Dynamic kit. Home may still show Math and Dynamic documents as tabs, since a tab is a search and a project may appear under more than one.

The tool catalogue is the one list, owned by the program, of every tool and capability a medium is allowed to name, each with the view it lives in and the questions it answers. A medium that names something outside the list is kept and that entry is marked idle.

The index records what is installed: built in, downloaded, or the author’s own, each with maker and version. A Home tab is a search of the index for one medium’s formats, joined to the open projects that record that medium.

The open projects list is this machine’s memory of recent work. It belongs to none of the files above.

## What a project carries, and how the layers resolve

A project file carries its own copy of the medium and format it was made with, so it opens the same on any machine and never changes when an installed format is updated.

Inside a project file:
- a copy of the medium and of each format it uses, with their versions;
- the project’s own rules, kept apart from the format so they can be listed and removed;
- content stored by kind: a paragraph is Dialogue and a part is Chapter;
- each frame marked as placed by rule or by hand;
- each built object (table, chart, equation, panel) with the data it was made from.

Who owns placement depends on what leads. Where the text leads, placement belongs to the format and the program can lay the project out again in another format with no hand work. Where the page leads, placement is the project’s own content and no format can redo it.

One question, one answer. Every other piece of the program asks a single resolver questions such as “what does Dialogue look like in this part” or “which tools does this part offer”. The resolver reads four layers in order and the later one wins:
- the general medium;
- the medium;
- the format, first the project’s and then the part’s;
- the project’s own rules.

Nothing is dropped. Content of a kind the medium does not name, a tool the program does not have, or a capability that is not installed is kept and marked idle.

A change of format is a comparison. The report sets the kinds, parts and frames the project uses against what the target offers, and grades each line: carries over, adapted, or needs a decision. A newer version of the same format is offered through the same report and never applied silently.

## The code the theory asks for, its proof, and what it leaves open

The theory asks for five generic pieces of code and one test; everything else is data.

The first findings from the code arrived while this section was being written. Its content is the list given in conversation before any code was read, unchanged.

| Piece | What it does | 
| Reader | Checks a medium, format or kit file and grades what it finds: carries over, adapted, needs a decision, idle | 
| Resolver | Layers general, medium, format and the project’s own rules into one answer | 
| Home and three views | Write, Arrange and Outline, which ask only the resolver | 
| Capabilities | Code behind fixed questions: next kind of line, script pages, tidying boxes, floats, numbering | 
| Change-of-format report | Compares what a project uses with what a target offers | 

The proof. Book and Magazine are written as two medium files, and the program reading those files does what it does today. Whatever cannot be written into the two files is either a capability that belongs in the catalogue or behaviour to drop.

What the theory does not settle:
- which meaning keeps the word “format”;
- whether Math and Dynamic are kits, mediums, or both;
- how much a medium may say about what follows what before it becomes a small language;
- whether a project may hold parts in different mediums, or only different formats of one medium;
- how a project made with an old version of a medium is brought forward;
- who may publish a medium, and whether a downloaded one is trusted the same as a built-in one.

## Part 2, after reading the code: what is really there

The code has no kind of publication at all, so there are no two wired-in kinds to take apart; there is one unnamed kind, the bundled sample magazine, whose constants are spread through general code.

Three Sonnet agents surveyed crates/, desktop/ and the guide with the Book and Magazine plans. They were told to report what is there and not to argue for the design. Their findings were not re-checked line by line.

What “Book” and “Magazine” are today
- Book is the open project’s state in the window program: document, editors, undo, file, docks (desktop/src/book.rs). The book/ folder is 85% of the window program and an estimated 90% of its non-test code is general machinery.
- “Magazine” is the name of the journal file format (verity_record::magazine) and a flag on the editor that is true for every real document. The flag is false only for a five-frame built-in sample.
- The Book and Magazine plans say of the custom design, Book and Magazine: “Those three customers have no independent implementation to trace yet.” They are planned customers, not existing code.

The one kind that is wired in
- A new project is eight pages, 640 by 840 with no physical unit, white paper, one body frame at fixed coordinates and a folio at fixed coordinates.
- Opening refuses any document with fewer than eight pages.
- The sample issue “Tideline” drives general behaviour: its articles are treated as level 1 headings, its story ids drive navigation, and “Restore template defaults” is a general menu entry.
- Generated continuation pages hard-code their rectangles, paper colour and English names.
- The frozen audit calls the bundled capture “the root of Magazine behaviour”.

The document model underneath
- A saved paragraph has no kind, role or style name. It holds nine numbers (alignment, size, leading, indents, spaces) and spans of direct formatting.
- A role exists only in the in-memory editing draft, as Body or Heading, and the code says no saved form is defined for it.
- A document has exactly one style, the base style. There is no set of named styles.
- The structure is project, then flat peer dockets, then pages, then frames. Nothing above the docket describes chapters, issues or parts.
- A page format is one field, a border width. Margins, columns, grids and parent pages are not stored.
- Tables, charts and equations are not types in the core. Calculations exist as private trials that are never saved.

What already points the same way
- Guide D5 (ruled): the project owns reusable working formats, and an imported original stays untouched as a read-only reference. The code has this import-then-vary pattern.
- Pages already record who made them: Authored, Continuation or Reserved, and a direct edit promotes a continuation page to authored.
- Docket pagination is already resolved in layers: the docket, then defaults, then legacy.
- The guide defines a package as “a file a community shares that adds formats, templates, styles, scripts, importers and exporters”, and a document made with one “stays whole without it”.
- The Book and Magazine plan’s PUB-25 says a page recipe is “chosen by the resolved format” and that “geometry and folio role cross as data”.
- A debt contract says: “Formats supply conventions and defaults. Publishers can override individual properties and reset them to inherited values.”
- A new project is already built as data handed to the file loader.

## The fit, claim by claim

The theory’s upper layers fit the rulings well, and its two bottom layers assume a document model the code does not yet have.

| What the theory needs | What the code and guide have | Fit | 
| Content stored by kind | The saved paragraph has no kind or style name. A role (Body, Heading) lives only in the editing draft. Guide D9 proposes that every piece of text has a role. | Far. This is the largest gap. | 
| Named styles, one per kind | One base style per document. No named set. | Far | 
| Parts above the page | Flat peer dockets, each with its own pagination settings and opening and continuation formats. | Close, if a part kind is a kind of docket | 
| Frames marked by rule or by hand | Not on frames. Pages carry it: Authored, Continuation, Reserved. | Half. The idea exists one level up. | 
| Page, margins, columns, furniture in a format | A page format is a border width. Size is 640 by 840 with no unit. Parent pages are proposed. | Far in substance, right in direction (PUB-25) | 
| A project carries its own copy of a format | Guide D5 requires it. The import-then-vary code does it. The journal accepts named optional parts. | Fits. The rulings already demand it. | 
| The project’s own rules over the format | The debt contract on formats says exactly this. Not built. | Fits on paper | 
| One resolver | None. Two partial ones: the draft’s style and the docket’s pagination. | Half. The pattern is in use twice. | 
| Medium as a data file | Nothing. Product choices are Rust enums. | Absent | 
| Format and medium files installed and indexed | One package exists, a picture filter, with inspect, hash and atomic install. The package file’s form is an open ruling. | Pattern exists; the general thing does not | 
| A tool catalogue | Panels, ribbon and insert tools are compiled in. A compiled search catalogue lists commands. | Absent, with a seed | 
| Views that ask the medium | Modes are Type, Select and Preview. No Write, Arrange or Outline. | Absent | 
| Capabilities behind fixed questions | Line breaking is ruled this way (preset, scheme, search). Nothing else yet. | One precedent | 
| Kits for math and data | Calculations are unsaved trials. The alpha rules in equations, plots and drawings by import. | Far, and already on the alpha’s list | 
| Change-of-format report | None. “Change the shared page format once” is an alpha test that is not built. | Absent | 

Where the theory was wrong
- The proof test. “Book and Magazine as two medium files reproduce today” cannot be run, because neither exists. The runnable test is: the bundled sample and a new project, written as one medium and one format, reproduce what the program does today.
- A new file type. A medium or format file is a package of the data kind under the guide’s own definition. It needs no separate concept, and it inherits the package rules: the document works without it, and it cannot change the core.
- “Part”. The guide’s word is docket. A chapter or a feature is a docket of a given kind.
- The word “format”. It already has three uses in the guide: a setting inside a style, the page’s working format, and outside formats. A fourth would need a ruling under H10 before anything else.

Rulings the design must meet or amend
- Programme rule 2: Book and Magazine work stays paused while the mapping programme runs.
- Guide section 9: no part has a row for kinds of publication, and Studio may not use the Door.
- Open ruling 16: the package file’s form is undecided.
- Alpha decision 9: a later version always opens an alpha file by converting it, so every change to the saved form costs a conversion step.
- A debt entry defers extension design until after the alpha.

## How plausible, what it costs, what comes first

The design is plausible and agrees with the rulings, but most of the work it implies is finishing the general document model, and the medium layer on top of that is thin.

Why it is plausible
- Nothing ruled forbids it, and four existing rulings or plans already ask for its upper half: D5, the package rules, PUB-25 and the debt contract on formats.
- There is little to tear out. The window program is about 90% general already. What must go is one sample’s constants.
- The program already creates a project from data and already resolves pagination in layers.

Why it costs more than the mock suggests
- The theory’s first two layers are not there to build on. Kinds of text, named styles, a real page format and a physical page size are all missing from the saved form.
- Each of those is a change to the saved form in two places, since the record mirrors the document’s closed list of stored things arm by arm.
- The screenplay and comic workflows in the mock need Write and Arrange views, a panel frame kind and a next-kind rule. None exists.

An order that pays at every step
- Rule the words. Decide what “format” means, and whether “medium” enters the guide.
- Give saved text a kind and the document named styles. This is guide D9 and D13 built. It is needed by any publishing program, and the alpha’s handout already asks for body, caption and heading styles.
- Grow the page format into a page recipe. Size with a unit, margins, columns, parent page and folio, as PUB-25 describes. The alpha test for one shared page format falls out of it.
- Lift the sample’s constants into one data file. Eight pages, 640 by 840, the fixed frames, the continuation page’s look and the Tideline look-ups become the first format, read at New. The test is that the program behaves as it does today.
- Add the medium file. Kinds of docket, kinds of text and what follows what, the opening view, and the tools named from a catalogue seeded by the existing search catalogue.
- Build Home and the views.

Steps 2 and 3 do not touch Book or Magazine and may not fall under the programme’s pause; that is a reading for the owner to confirm. Steps 4 onward do.

Open questions for the owner
- Which meaning keeps the word “format”?
- Is a part a docket of a given kind?
- Are mediums and formats packages of the data kind, under the package rules?
- May steps 2 and 3 start while the mapping programme runs?
- Does the saved form gain kinds and named styles before or after the first alpha file is promised?

## Part 3: what users of other programs like, dislike and wish for

Across books, magazines, scripts, comics and papers the same eight complaints recur, and the strongest is that one piece of work cannot move between formats or programs without losing meaning.

Six Sonnet agents searched forums, feature boards, plugin pages and comment threads on 26 December 2026. Reddit refused the search tool in every field, and much of the evidence was read as search summaries, so treat figures as leads to check.

| What recurs | Where it shows | Evidence | 
| Handoffs between programs lose meaning | Authors draft in one program and format in another through a Word file; designers retype edits from a marked-up PDF; a comic script is pasted page by page; edits made in Word never return to a Quarto source | Scrivener to Vellum thread (https://forum.literatureandlatte.com/t/interoperability-between-scrivener-and-vellum/41324), designer thread (https://community.adobe.com/questions-671/how-do-you-deal-with-copy-edits-no-incopy-833313), Clip Studio question (https://ask.clip-studio.com/en-us/detail?id=109105), Posit forum (https://forum.posit.co/t/does-anyone-using-quarto-or-r-markdown-to-draft-manuscripts-for-peer-reviewed-journals/149289) | 
| One work is needed in several formats | 91% of surveyed authors wanted reformatting between journals streamlined; large print and hardback need their own interiors; print and scroll comics are lettered twice; a late change of trim size can mean re-placing a book | PLOS ONE survey, 2019 (https://pmc.ncbi.nlm.nih.gov/articles/PMC6821399/), large print guide (https://liberscript.com/guides/large-print-book-formatting), Clip Studio tips (https://tips.clip-studio.com/en-us/articles/9420), InDesign thread (https://community.adobe.com/t5/indesign-discussions/indesign-won-t-resize-a-document/td-p/13769228) | 
| Numbers and identities must stay stable | Film production relies on locked page and scene numbers; comic page and panel numbers break in prose tools; cross-references in Word break through hidden bookmarks | Shooting script (https://en.wikipedia.org/wiki/Shooting_script), Scrivener comic thread (https://forum.literatureandlatte.com/t/features-to-improve-comic-book-workflow/17371), Microsoft Q&A (https://learn.microsoft.com/en-us/answers/questions/4810023/a-cross-reference-problem-on-referencing-figures) | 
| An update wipes local changes, or local changes make a switch look broken | Figma users report lost overrides for years; Word’s update-on-open can alter documents from other people; hand formatting survives a PowerPoint theme switch and reads as failure | Figma forum (https://forum.figma.com/t/library-component-overrides-broken-makes-it-useless/24672), Microsoft community (https://techcommunity.microsoft.com/discussions/word/push-template-changes-to-documents/3866676), Microsoft help (https://support.microsoft.com/en-gb/powerpoint/use-multiple-themes-in-one-presentation) | 
| A template is a one-time copy that cannot be updated | Notion, Obsidian and Scrivener users are told to patch by hand or start again and drag content across | Obsidian forum (https://forum.obsidian.md/t/updating-existing-notes-when-changing-new-note-template/53750), Scrivener forum (https://forum.literatureandlatte.com/t/change-project-template-of-existing-document/133637) | 
| Layers the user cannot see | Scrivener users cannot relate section type, section layout and compile format, and ask for plain words and a reason when output is wrong | 2023 thread (https://forum.literatureandlatte.com/t/ongoing-confusion-re-section-layouts/139331), 2024 thread (https://forum.literatureandlatte.com/t/back-to-the-beginning-or-what-is-a-section/135594) | 
| Placement that cannot be predicted | Figures land in the wrong place in LaTeX, Typst and Word; splitting table rows across pages and better footnotes top InDesign’s request board at about 1,000 and 800 votes; comic gutters are hard to change after creation | TeX FAQ (https://texfaq.org/FAQ-floats), InDesign feature board (https://indesign.uservoice.com/forums/601021-adobe-indesign-feature-requests/filters/top), Clip Studio question (https://ask.clip-studio.com/en-us/detail?id=99777) | 
| Reused material goes stale | Every new book dates the also-by list in earlier ones; shared library styles do not reach colleagues | Vellum reuse guide (https://help.vellum.pub/guides/reuse/), Adobe thread (https://community.adobe.com/questions-606/collaborating-with-cc-libraries-paragraph-styles-576753) | 

What people like
- Flow in single-purpose tools: Tab and Enter choosing the next kind of line, and name completion. Fade In lets the writer set what each key does for each kind of line (Fade In help (https://www.fadeinpro.com/kb/content/3/156/en/enter-and-tab-key-behavior.html)).
- Speed from fixed styles: Atticus reviewers report finishing a book in under an hour (Trustpilot (https://www.trustpilot.com/review/atticus.io)).
- Fast builds and readable errors, which is Typst’s draw over LaTeX (Hacker News, 2025 (https://news.ycombinator.com/item?id=44350322)).
- Linked reuse with a deliberate detach, as Vellum now does for front and back matter.

What plugins reveal. A popular add-on marks a gap. InDesign’s are live links to Word and Google Docs text, endnotes and cross-references, chained find-and-replace rules, catalogue building from data, and automatic fitting of overset text (WordsFlow (https://emsoftware.com/products/wordsflow/), plugin list (https://redokun.com/blog/indesign-plugins)). Krita’s are balloon and page managers for comics (InkBalloon (https://krita-artists.org/t/inkballoon-comic-page-manager-comic-workflow-for-krita/184807)). Fountain’s are editors that add the revision colours and locked numbers plain text lacks (Beat (https://github.com/lmparppei/Beat/blob/main/CHANGELOG.md)).

What keeps people where they are. The co-author or the journal chooses the tool. Exchange files decide whether switching is possible: Final Draft’s file for scripts, InDesign’s for layout, LaTeX or Word for journals. Lost work, subscriptions, account requirements and single-platform programs are the sharpest complaints outside features.

## What the research changes in the design

The research supports the core of the theory and adds six things it lacked, the largest being that one project must hold several formats at once.

Supported as written
- Content stored by kind, with the format supplying the look. Every lossy handoff in the table is content that had no named kind to travel under.
- The project’s own changes stored apart from the format, listed, reset one at a time, and never overwritten by an update.
- No separate output step. The author sees the format applied as they work, and can ask why something looks as it does.
- Numbers worked out by the program and never typed.

To add

| Addition | Why | What it means | 
| Editions | Authors need trade, large print and e-book; comic makers need print and scroll; researchers need one paper for several journals | A project holds one content and several formats side by side, each with its own small set of changes. Changing format is the special case of adding one edition and removing another. | 
| A locked state | Film production and anything already cited or printed need page and scene numbers that never move | A format can declare numbering lockable. Once locked, an inserted page or scene is lettered and nothing else renumbers. | 
| Linked shared matter | Also-by lists, series pages and house styles go stale across projects | Content, and not only formats, can be linked from a source, updated on request and detached to edit locally. | 
| An editable next-kind table | Writers differ on what Enter and Tab should do, and one program already lets them set it | What follows what is a medium’s default that the author may change, stored as the project’s own rule. | 
| Suggestions read from the content | Autocomplete lists that learn typos have to be pruned by hand | Names and places on offer are worked out from the text as it stands, so fixing the typo removes the suggestion. | 
| A reason on request | Scrivener users ask why the output is wrong and get no answer | The resolver’s chain is shown to the author: this value, from this layer, overriding that one. | 

Mediums the research adds to the list
- Audio script: printed line numbers, no speech split across a page, a view per actor.
- Two-column script for audio and video, where columns must stay in step.
- Musical libretto, where script and score text must match.
- Scroll comic, with no pages.

What the first formats must include to be credible
- Book: footnotes, endnotes, contents, index, cross-references, running heads, and a table that splits across pages.
- Paper: predictable figure placement with a way to pin a figure, numbered references, and citation styles per journal.
- Script: locked numbering, coloured revisions and continued marks.
- Comic: gutters that change after the fact, numbered balloons, and lettering kept apart from the art.

Reading and writing other programs’ files decides whether anyone can switch. The files named most often are Word, Final Draft’s exchange file, InDesign’s exchange file, LaTeX and EPUB.

What the research could not reach
- Reddit in every field, which is where most first-hand opinion from working screenwriters, comic makers and self-publishers sits.
- How magazine designers keep one identity while varying it page to page; only tutorials were found.
- What comic makers say about page order, spreads, bleed and reading direction.
- How authors feel about being handed a journal template.
- Any usability study of start screens or template pickers.

## Part 4, the proposal: build the pieces formats are made of

Verity should ship ten kinds of piece and the rules for combining them, and treat every medium and format, including Book and Magazine, as a named bundle of pieces.

A list of formats can only ever cover the works someone thought of. Pieces that combine freely cover works nobody listed: a storyboard is a screenplay’s kinds of line on a comic’s page, and nobody has to build “Storyboard”.

The ten pieces

| Piece | What it declares | Example | 
| Kinds | What things are: kinds of text, frame, docket and object, each with the facts it carries | A Balloon carries a speaker. A Scene heading carries a place and a time of day. | 
| Order | What follows what, and what may hold what | After Character comes Dialogue. A Page holds Panels. | 
| Lead | Who places things in each kind of docket: the program by rule, the author by hand, or both | Chapters by rule; a picture section by hand | 
| Looks | A style for each kind of text and frame | Dialogue: 12 point, indented | 
| Page | Size, margins, grid, furniture and parent pages, or no pages at all | 6 by 9 inches; a scroll 800 wide | 
| Collectors | Anything worked out by gathering kinds: numbers, lists and running text | Scene numbers, contents, index, cast list, figure numbers, the first and last entry on a dictionary page | 
| Placement | The settings the layout capabilities read | Figures at the top of a column; a speech never splits; gutter 4 mm | 
| Workspace | The opening view, the tools offered and the main move | Opens on Write; Enter gives the next kind | 
| Values | Named, typed facts about the work that can be used anywhere | Title, issue, author, a measured quantity | 
| Editions | The outputs of one content, and what each shows or hides | Print, large print, e-book; an exam with and without its answers | 

How pieces combine
- A piece is the unit of sharing. A page recipe, a set of looks or a numbering scheme can be saved, sent and installed by itself.
- A medium is a bundle that leans on Kinds, Order, Lead, Collectors and Workspace. A format is a bundle that leans on Looks, Page, Placement and Editions. The split is a convenience for the shelf; underneath they are the same file type.
- Any piece can sit at any layer: the general medium, a medium, a format, one kind of docket, one docket, or the project. This is what a magazine needs, where a single feature carries its own Looks and Page pieces.
- A bundle may build on another and change only what differs. Stage play is Screenplay with a different Kinds piece.
- The resolver from Part 1 is unchanged. It layers pieces where Part 1 layered whole files.

## Five levels of control, each reachable from the one below

Ease of use and flexibility are kept apart by a ladder: most people stay on the first two rungs, and nothing on a higher rung is needed to use what was made there.

| Level | What the author does | What it is underneath | Who it is for | 
| 1. Pick | Chooses a format on Home | An installed bundle | Everyone | 
| 2. Adjust | Changes a value where they are working, then lifts it to the docket, the project or a format of their own | A change to one piece, stored as the project’s own until lifted | Everyone | 
| 3. Compose | Assembles pieces, or declares a new kind, order or collector | New pieces; still data | Designers and house-style keepers | 
| 4. Rules | Writes “when this, then that” over a fixed list of events and actions | Data the program evaluates; no code runs | The same people, for house rules | 
| 5. Script | Writes a function for what rules cannot say | Code with declared inputs and no side effects; it returns values or proposes changes | Makers of formats for others | 

Rules cover most of what looks like behaviour. Examples:
- When a Dialogue crosses a page end, put a continued mark under it and repeat the speaker on the next page.
- A Chapter starts on a right-hand page.
- When a Panel holds more than 35 words, warn.
- In the Answers edition, show kind Solution; in the Questions edition, hide it.
- When a figure cannot fit in its column, try the top of the next column, then the next page, then report it.

Each rule names an event from a fixed list (a kind is placed, a page ends, a docket starts, a value changes, an edition is made) and an action from a fixed list (set a look, add furniture, move to, repeat, show or hide, warn). A rule that names something outside the lists is kept and marked idle.

Scripts are for the remainder: building pages from a table of data, a numbering scheme no collector can express, mapping another program’s file on import. A script follows the guide’s rules for code as they stand: it runs when asked, its inputs and results are recorded, reopening a project never runs it again, and the work it produced stays whole without it.

Moving between levels. Anything made at level 2 can be opened at level 3 as the pieces it changed, and anything at level 3 can be shown as the file it is. Nothing made at a higher level stops working when the person using it stays at level 1.

Four promises that hold at every level
- The same pieces always give the same pages.
- Opening or installing never runs code.
- A project carries a copy of every piece it uses, and its own changes are never overwritten by an update.
- Every value can say which piece set it.

## Fourteen works written in pieces

The ten pieces express all fourteen works below, and the exercise found three things the pieces needed that Part 1 did not have.

| Work | Pieces that carry it | What it stretched | 
| Novel | Kinds, Looks, Page, Collectors (contents, running heads) | Nothing | 
| Magazine | Lead by hand; Looks and Page at the level of one docket | Pieces at any layer | 
| Screenplay | Kinds, Order, Collectors (scene numbers, cast), rules for continued marks | Locked numbering | 
| Stage play | Screenplay with a different Kinds piece | Nothing | 
| Audio script | Kinds; a collector for line numbers; a rule that a speech never splits; an edition per actor | Editions that filter by a fact a kind carries | 
| Comic book | Frame kinds; Lead by hand; Placement (tidy, gutters); a collector for reading order | Nothing | 
| Scroll comic | Page piece with no pages | A Page piece that is not a page | 
| Storyboard | Screenplay’s Kinds on a comic’s Page | Nothing; this is the case for pieces | 
| Journal paper | Collectors (figures, references), Placement for floats, an edition per journal | Editions | 
| Dictionary | A kind Entry; a collector for the first and last entry on each page | Collectors that feed furniture | 
| Catalogue | A docket repeated once for each row of a data table | Repeat from data | 
| Exam with answer key | Two editions, one hiding a kind | Show or hide by edition | 
| Bilingual facing pages | Two stories that must stay level with each other | Paired stories | 
| Cards and labels | A Page piece that repeats a small unit across a sheet | A Page piece that tiles | 

The three in bold are additions to the piece list: repeat from data belongs to Lead, show or hide belongs to Editions, and paired stories is a new entry in Order.

Sheet music, maps and slide shows are outside this proposal. Each needs a layout capability of its own.

## Where the ceiling is, what to build first, and what to decide

“Any way needed” is bounded by the layout capabilities the program has, so the proposal’s honest claim is that pieces and rules reach everything those capabilities can do, and scripts reach a little further.

What stays as code in the program

| Capability | What pieces and rules can ask of it | 
| Line breaking | Preset, scheme and search, as already ruled | 
| Flowing text through frames | Which frames, in what order, and what never splits | 
| Making frames by rule | From a Page piece, per kind of docket | 
| Tidying frames drawn by hand | Grid, gutter, snapping distances | 
| Floats | Where an object may go and what to try next | 
| Collecting | Which kinds, numbered how, shown where | 
| Editions | What each shows, hides, locks and outputs | 
| Suggestions | The next kind; names and places read from the content | 

A work that needs layout none of these can do needs a new capability. That is program work, and a script cannot stand in for it. Scripts produce content and changes; they do not lay out.

What this costs against the code as it stands
- Part 2’s finding holds: saved text has no kind, there is one style, and a page format is a border width. Kinds, Looks and Page have to exist in the saved form before any other piece has something to act on.
- Collectors replace several things written by hand today: the folio, the running header, the contents continuation pages and the sample’s heading look-ups.
- Rules need the fixed lists of events and actions agreed before the first rule is written, in the same way the line breaker’s eight questions were fixed before its first scheme.

An order that shows value at each step
- Kinds, Looks and Page in the saved form. One book format becomes expressible.
- Layers and the resolver, with source and reset. A second book format works with no new code, and adjust-then-lift works.
- Collectors. Contents, running heads, folios and numbering stop being hand-written.
- Order and Workspace. The screenplay works: next kind, the Write view.
- Lead by hand and Placement. The magazine and the comic work.
- Editions. One content in several formats, with locking.
- Rules. House behaviour without code.
- Scripts. Last, after the guide’s open ruling on how code runs.

Book and Magazine are finished as customers at steps 3 and 5. Nothing in steps 1 to 6 is specific to either.

The test for each step is a work from the table of fourteen that could not be made before it and can be made after it, with no code changed.

Decisions for the owner
- Is the piece, and not the format, the unit that is saved, shared and layered?
- Are medium and format one file type with two shelf names, or two types?
- Do rules exist as a level between composing and scripting, with fixed lists of events and actions?
- Are editions part of a project from the start, or added after one format per project works?
- Which of the fourteen works are the first four that must be makeable?
- Does “format” stay the word for the bundle, given the guide’s three existing uses of it?

## Part 5: what testing the proposal found

Three tests of Part 4 found the direction sound and the piece list incomplete: it needs relations between pieces of content, spans that are smaller than a docket, and editions that own placement.

The tests were a hard re-read of the proposal, a full writing-out of four bundles, and a draft brief for the saved form. All three were done by copies of the author, so they are self-critique and not an independent review. Part 4 above is left as first written.

Holes in the piece list

| Hole | How it showed | Proposed fix | 
| No relations between pieces of content | Six of thirteen further works failed on it: references that follow renumbering, notes anchored to a line, an apparatus tied to a passage, translations kept in step | An eleventh piece, Ties: anchors and relations between spans. Paired stories folds into it. | 
| Nothing smaller than a docket | Scenes, acts and comic script pages share pages, so they cannot be dockets | Spans: a named stretch of a story, declared in Kinds | 
| Editions do more than show and hide | A scroll edition of a comic needs its own page, placement and hand placements | Placement by hand is content kept per edition | 
| Hand-led work lives outside the pieces | Which parent a page uses, where frames sit and which feature takes which look are the project’s own | Say so plainly: pieces offer; the project file holds what was placed | 
| Facts with two or three owners | Nine were found. The worst is generated words such as a continued mark or “Chapter”, claimed by looks, collectors and rules | One owner per fact: generated words belong to collectors | 
| Kits vanished | Math and Dynamic were in Part 1 and are absent from Part 4 | A kit is a bundle of Kinds, Collectors and Workspace that any bundle may include | 

Changes to how pieces combine
- Not any piece at any layer. Each kind of piece may sit only at stated layers, one per layer, and a bundle may build on another to a depth of two. Without this the design repeats the confusion users report in Scrivener’s compile.
- Editions in the resolver from the start. The order between a spot change, a project rule and an edition’s format has to be stated, along with what “here” means when several editions exist.
- A hard boundary on rules before any rule exists. One event, one comparison to a fixed value, one action. No chaining and no feedback from layout.

The catalogue is larger than Part 4 said. Writing four bundles in full needed 19 capabilities, 19 events and 13 actions, against the 8, 5 and 7 named in Part 4. The counts were tallied by eye.

Things that need code whatever the pieces say: reading typed text into facts (a scene heading into place and time), exchange files, revision history, nested index entries, and a panel across the spine.

The first step is smaller than Part 2 said. The core already stores each page’s size as two exact lengths in the guide’s unit, and a page already links to its format. The unitless 640 by 840 belongs to the window program. The saved form needs two new kinds of stored thing, for a kind and for an imported piece; style and format change in place. The saved-file crate was not re-read for this.

A revised order
- The window takes page size from the core, and saved text gains a kind.
- Named styles and the page recipe; the bundled sample reproduces from data.
- Layers and the resolver, with editions on its axis from the start.
- Collectors and Ties.
- The views, as a step of their own.
- Order and Workspace; then Lead by hand and Placement.
- Rules, then scripts.

Three working files hold the detail: the review, the saved-form brief with nine decisions, and the four bundles written out with the notation and catalogue. They are in the session’s scratchpad and have not been placed anywhere durable.
