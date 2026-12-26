# Hand-off: combine the format proposals with the Book and Magazine relayering plans

Written 2026-12-26 by the session that made the format proposals. For a new chat.
Nothing in this folder is ruled. Nothing here is product code.

## Your job

Produce ONE consolidated proposal for the owner, John, that joins two bodies of work:

- **A. This session's proposals** on how formats and mediums should be organised
  (sections "What A holds" below).
- **B. The earlier plans** for taking Book and Magazine apart and making them customers
  of the format layer (section "What B holds" below).

The owner's aim, in his words: Book and Magazine "are getting disassembled for their
parts and books and magazines etc are going to become customers of the format layer of
the program". And: "we don't just want to make a bunch of formats. we need to make it
flexible enough to do it any way needed."

You are combining and reconciling on paper. You are not building, not restarting Book
or Magazine work, and not ruling anything.

## Done looks like

One document, for the owner to rule from, that has:

1. One vocabulary. Every word used one way, set against the guide's existing words.
2. One layering: which part may know what, with the Book and Magazine plan's slices and
   decisions placed onto it.
3. A table of every conflict between A and B, each with a recommendation.
4. One build order, with what each step makes possible and its test.
5. One list of decisions for the owner, each with a recommendation, how other programs
   handle the point, and its blast radius. Merge A's lists; do not just append them.
6. What was left out and why.

Put it where the owner says. Until he says, keep it in this folder.

## Read first

1. `CLAUDE.md` in the repository root, then the three files it names:
   `docs/BUILD_GUIDE.md`, `docs/CODE_STANDARD.md`, `docs/AGENT_ROSTER.md`.
2. The memory index for this project. The entries that matter most here:
   `verity-target-architecture`, `verity-rebuild-rulings`, `stop-refining-say-why`,
   `verity-worktree-guards`.
3. This file, then A, then B.

## Standing limits

- **The mapping programme is running.** `maps/programme/PROGRAMME.md` rules 2 and 3
  freeze Book and Magazine, pause that work, and freeze the inventory and audit under
  `docs/plans/book-magazine/`. Read them; change nothing under `maps/` or that folder.
- **The main checkout is full of uncommitted work** that is not yours. Do not commit,
  stash, reset or tidy it. Work in this worktree or on paper.
- **Do not commit or push** unless the owner says so.
- **Write hooks** on this machine refuse the first write or edit of each file and the
  first shell command, and ask for facts. State them and try again.
- **A fresh worktree's gate guard** needs the owner to run `cargo build -p xtask` in it
  before gates work there. This worktree has not had that done.
- **Codex** is expected back on 2026-12-26 at 20:14. An independent review of A by the
  other model family has not been done and would be worth asking the owner about.

## What A holds

**The write-up** (five parts, in a Claude Doc; read it through the Docs connector):
https://claude.ai/artifact/32ycPdwCTiAxujrSRsfL4U

| Part | What it is |
|---|---|
| 1 | The theory, written before reading code: medium, format, style; six layers |
| 2 | The fit against the code and guide, from three agent surveys |
| 3 | What users of other programs like, dislike and wish for, with sources |
| 4 | The proposal: ten kinds of piece, five levels of control, fourteen works written in pieces, a build order |
| 5 | What testing Part 4 found, and a revised order |

**Files in this folder**

| File | What it is |
|---|---|
| `proposal/REVIEW.md` | A hard re-read of Part 4. Recommends an eleventh piece (Ties), editions in the resolver, limits on layers, a boundary on rules, a new build order |
| `proposal/SAVED_FORM_BRIEF.md` | A draft brief for saved kinds, named styles and the page recipe, with nine decisions |
| `proposal/FOUR_BUNDLES.md` | Book, Magazine, Screenplay and Comic book written out in full, a notation, and the catalogue of capabilities, events and actions the exercise implied |
| `script_format.js` | A runnable trial of the screenplay format: format as data, commands, calls, stored writing, uses. Run `node format-trial/script_format.js` from the worktree root |
| `mock/` | Source of the clickable mock (Home with a tab per medium, four walkthroughs, a working screenplay editor and comic page). Published privately at https://claude.ai/artifact/AWp8KMJrdF2e3gJXpJFK9V |

**A in ten lines**

- A medium is a way of working; a format is one recipe inside it; a style is the look
  of one kind of text.
- Content is stored by kind, never by look. Placement is by rule or by hand, and where
  it is by hand it is the project's own content.
- A project carries its own copy of what it uses. Its own changes are kept apart,
  listed, reset one at a time, and never overwritten by an update.
- One resolver answers a fixed list of questions and says which layer each answer came
  from.
- Part 4 replaces "a list of formats" with pieces: Kinds, Order, Lead, Looks, Page,
  Collectors, Placement, Workspace, Values, Editions.
- Part 5 adds Ties (relations between pieces of content), spans (smaller than a
  docket), kits (Math, Dynamic), and says editions own hand placement.
- Five levels of control: pick, adjust and lift, compose, rules, script. Rules are data
  over fixed lists of events and actions.
- Every medium has one main move, and all share three views: Write, Arrange, Outline.
- The research's strongest finding: one work is needed in several formats, and every
  hand-off between programs loses meaning.
- The honest limit: pieces and rules reach only what the program's layout capabilities
  can do.

## What B holds

The session that wrote this hand-off did NOT read these plans itself. An agent surveyed
some of them. Read them properly; do not rely on the summary below.

| Where | What it is said to hold |
|---|---|
| `docs/plans/book-magazine/README.md`, `decisions.tsv`, `paths.tsv`, `reviewed.tsv` | The inventory: 185 decisions with PUB ids over slices BM02 to BM21, 466 paths |
| `docs/plans/book-magazine/audit/` (`assembly.md`, `routes.md`, `state.tsv`, `writers.tsv`, `groups.tsv`) | The frozen audit, including "Residual Magazine authority" |
| `docs/plans/FOUNDATION_AND_FIRST_PUBLICATION_2026-12-17.md` and `_2026-12-18.md` | Earlier plans toward a first publication |
| `docs/plans/PUBLICATION_REVIEW_2026-12-17.md` | A review of the publication work |
| `docs/plans/SHARED_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md`, `DOCKET_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md`, `NATIVE_FORMATTING_AND_FIRST_PUBLICATION_2026-12-18.md`, `FORMATTING_TASKS_2026-12-18.md` | Plans on a shared language, the Docket language and native formatting |
| `docs/plans/CONSOLIDATED_PLAN_2026-12-19.md`, `BREAKER_LAYERING_2026-12-20.md` | The text engine's consolidated plan and the breaker's layering, the house pattern for preset, scheme and search |
| `docs/plans/ALPHA_DEFINITION_AND_EXIT_TESTS_2026-12-20.md` | The alpha: its handout, importers, "change the shared page format once", and the promise that later versions open alpha files by converting them |
| `docs/BUILD_GUIDE.md` | D1, D2, D5, D9, D12, D13 (structure, working formats, roles, marks); section 9 (which part may use which); section 16 and O1 to O11 (packages); C7 to C9 (code); open rulings 8 and 16; H10 (new words) |
| `docs/TECH_DEBT.md` | The contract that "formats supply conventions and defaults"; the entry deferring extension design until after the alpha; the window's scale |
| `docs/WORDS.md` | The word list |
| `maps/programme/` | The map of the code. Its tracker's findings and discovery ledger were empty when surveyed |

Points from B that A must be squared with (as reported by the survey; verify each):

- PUB-25: a page recipe is "chosen by the resolved format", supplied as Book and
  Magazine defaults at later slices, and "geometry and folio role cross as data".
- PUB-55 mentions a future "design role". PUB-40 infers Magazine numbering by comparing
  with the bundled capture. PUB-27 has Magazine indent steps of 48 against 18. PUB-11
  is an eight-page minimum.
- The inventory's README says the custom design, Book and Magazine "have no
  independent implementation to trace yet".
- Record's `magazine` API names a storage format, and renaming it is called product
  work.

## What the code is, as found

From three agent surveys on 2026-12-25, not re-checked line by line:

- There is no kind of publication in the code. `Book` is the open project's state in
  the window program. "Magazine" is the journal file format and an editor flag that is
  true for every real document.
- One unnamed kind is wired in: the bundled sample. Eight pages, 640 by 840 in the
  window, fixed frames, a refusal to open fewer than eight pages, and Tideline look-ups
  in general code.
- A saved paragraph has no kind or style name. A role exists only in the editing draft.
  A document has one style. A page format is a border width.
- The core already stores each page's size as two exact lengths and already links a
  page to its format (found by the saved-form brief's own read of two files).
- Structure is project, flat peer dockets, pages, frames. Nothing is above the docket.
- Guide D5 already has the project own its working formats with a read-only imported
  original, and the code has that import-then-vary pattern.
- The guide's definition of a package already covers a format file.

## Conflicts you will have to settle or put to the owner

1. **The word "format".** The guide uses it for a setting inside a style, for the
   page's working format, and for outside formats. A uses it for the whole recipe. H10
   says a new word goes into the guide first.
2. **"Part" against "docket".** A's parts are kinds of docket; A's Part 5 also needs
   spans smaller than a docket.
3. **Pieces against B's slices.** Does each BM slice map to a piece, a capability or a
   layer? Where does PUB-25's page recipe sit among A's Page, Looks and Collectors?
4. **Build orders.** A's revised order (Part 5) against the BM slice order and the
   consolidated plan's milestones. The owner ruled all of type first, then saving.
5. **The pause.** A's first steps do not touch Book or Magazine code, but the owner has
   not said whether they may start while the mapping programme runs.
6. **The parts table.** No part has a row for this layer, and Studio may not use the
   Door.
7. **The alpha's promise.** Every change to the saved form after the alpha starts costs
   a conversion step. A's first step raises the saved form's number.
8. **Extensions deferred.** A debt entry defers extension design until after the alpha;
   A's packages, rules and scripts lean on it.

## Decisions the owner has not made

He said: "idk. i will make decions later." Do not press him. Bring a merged, shorter
list when the consolidated proposal is ready. The open ones from A:

- Is the piece, and not the format, the unit that is saved, shared and layered?
- Are medium and format one file type or two?
- Do rules exist as a level, with fixed lists of events and actions?
- Are editions part of a project from the start?
- Are Math and Dynamic kits, mediums or both? (Home shows them as tabs.)
- Which works must be makeable first?
- The nine decisions in `proposal/SAVED_FORM_BRIEF.md`.
- Where these files should be kept. They are uncommitted in this worktree.

## How the owner likes to work

- Plain words. Short sentences. No invented labels.
- One ruling at a time, each shown beside how other programs do it and its blast radius.
- Graded states over a single allow or refuse.
- Each ruling made on paper gets a debt entry with a named moment to revisit.
- He prefers to settle look-and-feel by trying it on something he can click.
- Say plainly when returns are falling and recommend stopping.
- "Use fable to consider and smaller agents to run": the lead model thinks and writes
  the contract; cheaper agents build, search and test.

## What to distrust in A

- Parts 4 and 5 were tested only by copies of their author. No independent review.
- The research could not read Reddit in any field, and much of it was read as search
  summaries. Check a figure before leaning on it.
- Counts in `FOUR_BUNDLES.md` were tallied by eye.
- The mock's screens are inventions to push against, not designs anyone approved.
- The Record crate was not re-read for the saved-form brief.

## A first message you can use

> Read `format-trial/HANDOFF.md` in the worktree
> `C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\format-script`, then do what
> it says: read A and B in full, and write one consolidated proposal that reconciles
> the format and medium proposals with the Book and Magazine relayering plans. Use
> Fable to consider and smaller agents to read and check. Change nothing in the
> repository's main checkout, and do not commit.
