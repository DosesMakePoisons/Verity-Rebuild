# Lesson card, door 5: the tool, importers, scripts and the XHTML writer

Date: 2026-12-05

Repository: C:\Users\John\Desktop\Projects\verity-design, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9.

## What I read

- `Cargo.toml` (workspace members and their comments); every `src/main.rs` and `src/bin/*.rs`
  outside `docs/audit` and `spikes`: `pubapp-harness/src/main.rs`, `pubapp-worker/src/main.rs`,
  `verity-shell/src/main.rs`, `pubapp-doc/src/bin/state_hash.rs`,
  `pubapp-validation/src/bin/measure.rs` (head and exits).
- `verity-shell/src/pdf_import.rs` (run, parse, import, build, save_and_reopen),
  `verity-shell/src/pdf_import/audit.rs` (run, audit head), `verity-shell/src/native/mod.rs`
  (exit numbers, argument reader, Step, export_pdf, check, NativeError words),
  `verity-shell/src/native/new_engine.rs` (module doc, open), `native/worker.rs` (open),
  `native/model.rs` (package panel asks), `verity-shell/src/idml_recovery.rs` (head).
- `verity-corpus/src/runner.rs`, `verity-corpus/src/script.rs` (heads, run),
  `verity-journal/src/journal.rs` (take).
- `pubapp-harness/src/lib.rs` (argument reader, BootError, run_server),
  `pubapp-harness/src/http/routing.rs` (import dispatch, RouteClass, route_class, seam doc),
  `pubapp-harness/src/routes/assets.rs` (Fountain, IDML, docx, PDF and upload doors,
  begin_import_read, import_commit_refusal), `routes/scan.rs` (accept), `routes/merge.rs`
  (dataset load), `routes/export.rs` (EPUB door), `routes/job_artifacts.rs` (job XHTML),
  `pubapp-harness/src/reply.rs`, `pubapp-harness/web/engine.js` (transport, api table; grep).
- `pubapp-worker/src/lib.rs`, `pubapp-worker/src/adapter.rs` (heads).
- `pubapp-import/src/lib.rs`, `adapter.rs`, `inference.rs` (head), `docx.rs` (kind_of),
  `idml/apply.rs` (apply_plan), `pdf.rs` (InferredKind, apply head), `ocr.rs` (head),
  `jats.rs` (sections and figures); grep of `jats` across the other crates.
- `pubapp-doc/src/reflow.rs`, `reflow/model.rs`, `reflow/project.rs`, `reflow/xhtml.rs`
  (role to element), `pubapp-vocabulary/src/semantic.rs` (kind to role),
  `docs/PUBAPP_REFLOW_EPUB_CONTRACT.md` (reading sequence, captions).
- `tools/` file list and the heads of `tools/acceptance/run.py`, `tools/acceptance/workflow.py`,
  `tools/browser_behaviour.mjs`, `tools/stress_harness.py`, `tools/shell_smoke.py`,
  `tools/bench_verity.py`, `tools/two_doors_census.py`; exits of `tools/acceptance/run.py`.
- `PUBAPP_OPEN_FINDINGS.md` rows P8-191, P8-195, P8-243, P8-353, P8-422, P8-438, P8-440,
  P8-462, P8-463, P8-560, P8-565, P8-570, P8-572, P8-573, P8-587, P8-591, P8-595, P8-602,
  P8-650, P8-773 to P8-782; headline greps for import, reflow, XHTML, EPUB, heading, fixture.
- Commit message of c8ece28df. The saved ledger sweep output. The project note on "Verity as an
  AI-callable tool" and `proposals/plugins/platform/VERITY_AI_AUTHORING_AND_DEFINED_FORMATS_
  PROPOSAL.md` at HEAD (status lines).
- Earlier cards: DOOR_LOOKBACKS.md; card F (caption link), card H (P8-595), card K (lists in the
  reflow output), card L (L64: importers' transactions; undo floor).
- Door card 2 (L89 to L91: refusal forms). Grep of `pubapp-harness/web` for a reply's `error`
  and for `announce(`; `colour/sentences.js` (refusalLine), `p6.js` (p6ErrorMessage);
  `verity-journal/src/journal.rs` (TakeRefused words).

This card holds no old code.

Sources legend: [code] read from source; [test] read from a test or a test's name and message;
[note] read from a comment, a document, a commit message or a ledger row. Ledger status is given
"as the sweep reports it": a row the sweep lists is open; a row it does not list sits in the
ledger's closed section, and the row's own closing words are quoted.

Old words used below, each once: "door" (older system) is an HTTP route of the harness server;
"plan" is what an importer's reader hands back before anything is applied; "loss" is a named,
counted item an import could not carry; "typing burst" (older system) is a run of typed splices
held open as one group; "docket" (newer engine) is a named group of pages in a project; "journal"
(newer engine) is the sealed list of records that a project is rebuilt from.

## L100. A command-line tool with no window

### Newer engine

One program, `verity-shell`, has three modes that run with no window [code: main.rs]:

1. **PDF import** (`--native --import-pdf <source.pdf>`, optional `--output <new.verity>`,
   `--accept-dockets`, `--font`, `--embedded-font-wrappers`, `--page`, `--graphic-renderer`).
   Any argument equal to `--import-pdf`, anywhere, selects this mode [code: main.rs].
   - Without `--output` it reads the PDF and prints a report only. With `--output` it builds a
     new project and saves it as a new package; the path must end in `.verity`, and the save is
     made in create mode [code: parse, save_and_reopen]. It then reopens the package and
     refuses if the reopened state differs [code].
   - Hands back: a JSON report on standard output (source digest, page counts, held fonts,
     proposed dockets, reader losses, and with `--output` the saved dockets, pages and journal
     seal) [code: import]. Exit 0 on success, 1 when the import fails, 2 on a malformed
     invocation [code: run].
   - Words: a failure is printed as "PDF import failed: " followed by the reason; a malformed
     invocation prints the reason and then the usage line [code]. Examples of reasons:
     "PDF import requires --native", "--output needs a .verity path", "the saved package
     reopened with different authored state", "the source witness did not survive reopen"
     [code].
2. **PDF audit** (`--audit-pdf <original.pdf> --package --resaved --output --renderer`,
   optional `--text-reader`, `--font-dir`, `--page`, `--receipt`). It opens the package, saves
   an unchanged copy to `--resaved`, exports it, and compares with the original using outside
   programs [code: audit]. Hands back a JSON report on standard output and, if asked, a receipt
   file that must not already exist [code]. Exit 0 when the comparison matches, 3 when it does
   not, 1 when the audit is held or the receipt cannot be saved, 2 on a malformed invocation
   [code: audit.rs run]. Words: "Source PDF audit held. " plus the reason; "Could not save
   source audit receipt. " plus the reason [code].
3. **PDF export** (`--native --export-pdf --package <file.verity> --output <file.pdf>`,
   optional `--font-dir`). Exports the whole package; no other mode may be combined with it
   (refused with "--export-pdf exports a whole native package without other modes") [code].
   The file is written beside its target and moved into place only if no file is there
   [code: export_pdf]. Exit 0, or 6 with "PDF export failed: " plus the detail, or 2 on usage
   [code: exit table].

What only the window could do, newer engine: open, save and save-as a package from the panel,
typing and every other edit, undo and redo, and the print check [code: model.rs panel asks,
new_engine.rs module doc]. The window has no PDF import and no PDF export: neither is called
from `native/window.rs`, `native/worker.rs` or `native/model.rs` [code: grep]. So PDF import,
export and audit could be had only from the command line.

The window's evidence mode can be driven by a script of steps from the command line (see L102).

The corpus runner (`verity-corpus`) is a library, not a command-line program: no binary target
names it [code: Cargo.toml bin sections]. An AI-callable tool was not built: the proposal that
describes one is marked "Draft for owner review; advisory and non-governing" and authorises no
implementation [note: proposal status lines; project note]. No MCP or JSON-RPC server was found
in any `.rs`, `.js` or `.mjs` file [code: grep].

### Older system

- **No command-line tool opened, read or changed an older document by itself** [code: bin list].
  The `pubapp-harness` binary is the HTTP server the browser window talks to. Its arguments are
  `--port=`, `--fixture=<story.json>` (a story to seed, not a package), `--job-control-auth=` and
  `--desktop`; anything else is refused with "unknown argument" and the argument [code: lib.rs].
  Exit 2 for a malformed invocation, 1 for every other failed boot [code: BootError].
- **The native program's headless check** (`verity-shell --native --check --package <folder>
  --render <out.png>`, optional `--page`) opens an older package through the older core
  in-process, with no port and no browser, draws one page to a PNG, prints what the page
  discloses and what the close found, and closes the core [code: native/mod.rs check,
  core_config]. It changes nothing by request; its close may settle and checkpoint [code: exit
  doc for close]. Exit numbers of the native program, as written [code]: 2 usage, 3 package did
  not open, 4 asked-for page not in the package, 5 core refused to draw, 6 markup could not be
  drawn (and PDF export failure), 7 PNG not written, 8 no GPU adapter, 9 window not made,
  10 close did not settle or checkpoint, 11 page worker failed, 12 no frame shown in the bound,
  13 close not answered in its bound, 14 close durable but not joined, 15 GPU error, 16 core did
  not boot.
- `pubapp-worker` runs unattended jobs: it polls the harness over HTTP, claims jobs, hands each
  to an adapter that opens a verified snapshot and writes only below an artifact folder
  [note: lib.rs doc]. It never changes the document [note]. It prints a line per cycle;
  `--check` prints a manifest summary. Exit 2 for usage, an unreadable manifest or a failed
  digest; 1 when any slot stopped on an error or panic; otherwise 0 [code: main.rs].
- `state_hash` (pubapp-doc) builds one fixed publication through the command service and
  prints its hash only; it reads no document [code]. `measure` (pubapp-validation) composes
  stories for timing reports; it reads no package; a bad argument ends with the failure exit
  code (1) [code].
- Python and node tools change documents only through a running harness's HTTP doors (L102).
  `tools/acceptance/run.py` exits 0 with no discrepancy, 1 when every discrepancy has a
  register line, 3 when any is unregistered, 2 when the run is refused before it starts
  [code: verdict_exit, main].
- What tools could do that the browser window could not: the EPUB export door, its override of
  a blocking refusal (`allow_blocked`), and the job doors that produce XHTML and other artifacts
  have no call in the browser window's code [code: grep of `pubapp-harness/web` for
  `export/epub`, `allow_blocked`, `/api/p6/jobs`]. The acceptance runner sends the override
  [code: run.py].

Refusal words, same or not (this card does not trace how a window drew them; door card 2,
L90, gives the forms):

- **Older system, HTTP callers.** A document refusal crosses the reply "verbatim" for every
  caller, with the sentence under "error" and a remedy under "remedy" [note: reply.rs comment;
  door card 2, L90]. Tools receive exactly that body. The browser's transport passes the
  `error` words on unchanged [code: engine.js], and the general refusal path shows "Refused: ",
  then the sentence, then " -- " and the remedy [code: p6ErrorMessage; door card 2, L90].
- **Older browser panels.** A grep of `pubapp-harness/web` (panels and engine, tests and the
  built bundle left out) for a reply's `error` field finds 48 sites that put it before a
  person [code: grep]:
  - 17 show the server's words after a head of their own, such as "Publish refused: ",
    "Dataset refused: " or the import reviews' "Refused: " [code: lessons.js, properties.js].
  - 29 show the server's words and fall back to a sentence of their own only when the reply
    carries none, such as "the open failed and said nothing" in the package panel or "The
    scan door did not answer." in the fonts panel [code: package-panel.js, fonts.js].
  - 2 read the reply's code and print the code, then the shell's own sentence for that code,
    then the server's detail: the colour panel's refusal line and the delivery refusal line
    [code: colour/sentences.js refusalLine, colour-panel.js, properties.js]. An unknown code
    is shown as the code [note: refusalLine doc].
  - The PDF export's announcement shows the reply's detail when there is one, else its code,
    else the HTTP status [code: chrome.js]; it is counted among the 17.
  No panel was found that drops or rewrites the server's words when the server sent some. The
  difference from a tool is only the head and, in the colour lines, the added sentence.
- **Older browser, its own checks.** Some refusals never reach the server: the shell checks
  first and speaks its own words, e.g. "A group lives on one page; this selection spans
  several", "A lesson needs a title." and "Refused: colours must be #rrggbb" [code: chrome.js,
  lessons.js, properties.js]. A tool sending the same request meets the server's answer
  instead, not these words. Which checks only a window made is door card 2, L89.
- **Older native window and native check.** The native window over the older core shows a
  refusal as a code and a sentence, with "the document declined the operation" when a reply
  carries none [note: door card 2, L90]. The headless check and the window open a package
  through one function and print the same words for an open refusal, e.g. "<package> was not
  opened: a merge run owns the document" [code: open_core, used by check and worker.rs].
- **Newer engine.** The native window shows the engine's sentence whole and keeps it as its
  last refusal [note: door card 2, L90 and L91; test
  `a_refused_change_says_the_engines_sentence_and_changes_nothing`]. The journal hands the
  engine's sentence on unchanged [code: TakeRefused Display]. The PDF import turns that same
  sentence to text and prints it after "PDF import failed: " [code: build, run]. So for an
  engine refusal the command line and the window show the same sentence, the command line with
  a head. The window has no PDF import, export or audit, so those tools' own sentences (L100)
  have no window counterpart.

## L101. How each importer put what it read into a document

### Older system

Every document importer is an HTTP door in `pubapp-harness`; the reader in `pubapp-import`
returns a plan and changes nothing [note: pubapp-import lib.rs doc]. Card L, L64, already says
the IDML, docx and PDF doors and the scan acceptance each open their own transaction; this card
adds how each behaves.

- **IDML**: `apply_plan` sends ordinary commands one at a time through the durable document's
  apply, inside one transaction it opens itself; a refused command is recorded as a loss and the
  import goes on, so the result is one undo step that may be partial.
- **docx** and **PDF (text layer)**: the same apply, in two transactions: the import with its
  pictures and figures, then the pages the overflow needs; two undo steps. They stop at the
  first refused command and keep what landed before it.
- **Scan (OCR) acceptance**: the caller sends the accepted blocks, each with a kind; one
  transaction; stops at the first refused command, keeping the prefix.
- **Fountain**: each style declaration and each block insert is sent alone, with no
  transaction, so each is its own undo step; stops at the first refusal, keeping the prefix.
- **CSV dataset**: no commands; the text replaces the file data/dataset.csv beside the document.
- **Picture upload**: the asset registry's own door, which writes the package manifest; no
  command.
- **JATS**: a reader exists; no door, route or program calls it.

Sources: [code: assets.rs, idml/apply.rs, scan.rs, merge.rs]; refused-command rows [note: P8-602
row; code: Fountain door]. Fountain's words on a refusal: "block <i> of <n> refused after <k>
landed: " plus the document's reason [code]. A plan that cannot be grouped is refused: "the
import could not be applied as one undoable gesture: " plus the reason [code]. The browser
window's library import sent one template mint per entry, each its own request [note: P8-243].

Checks on the import path [code: begin_import_read, import_commit_refusal, routing.rs]:
- Before reading: the one currency check (the request's `expected` revision, sent as a query
  parameter because the body is a file), the merge-owner refusal, and a capture of package,
  publication, revision and state hash. The file is parsed with no lock held.
- Before committing: the capture must still name the document, else "the document changed while
  the <format> file was read; nothing was imported; retry against the current document".
- Each command then goes through the same durable apply a window request reaches, so the
  command service's checks run on every imported command [code].
- Skipped: the per-door body checks a window request meets (known keys, required fields), since
  an importer builds commands directly [code]. Added by importers alone: the IDML door trims a
  rectangle to its page and refuses what is left under 4 points [code: apply_plan]. L89's own
  list is not written yet (door card 2), so no finer mapping is given.

Faults that followed, older system:
- P8-602: docx, PDF and OCR stop at the first refused command and answered 200 as if whole. The
  reply half is closed ("CLOSED 2026-10-03 by this commit, reply half only"); the residue is
  stated: the prefix stays committed as one undo item. Tests `a_partial_import_says_it_is_partial`,
  `a_refused_block_makes_the_apply_partial_and_says_where`,
  `an_ocr_partial_acceptance_says_it_is_partial`, `a_partial_idml_import_says_it_is_partial`
  [note].
- P8-422: parsing held the shared lock and committed against whatever was current. "CLOSED
  2026-09-11"; test `an_import_read_holds_no_app_lock_and_refuses_a_changed_target` [note].
- P8-587 residue: an import door that opens its own transaction closes an open typing burst
  when it opens it ("Closed 2026-10-03 at c8ece28") [note: row, commit c8ece28df].
- P8-353: the docx and PDF doors met an open typing burst and were refused as a malformed
  request; open per the sweep, not reproduced at the row's own reading and no test drives it.
- P8-195: a second IDML import refused every frame ("frame 0: story idml-0 already exists").
  "Closed 2026-08-16 (0762770)"; the row gives no test name. The test is
  `a_second_import_mints_story_ids_the_document_does_not_already_hold` (`pubapp-import`,
  `src/idml/tests.rs`; corrected 2026-12-10 by cross-check) [test].
- P8-438: importers mint the same block ids in each story, and the PDF export merged two stories
  into one element. "CLOSED 2026-09-18"; tests
  `two_stories_sharing_a_block_id_keep_their_own_text_role_and_element`,
  `two_stories_figures_sharing_a_block_id_keep_their_own_alt_and_box` [note].
- P8-565: no door sets a title or dates, so an imported book's EPUB is refused; open per the
  sweep. P8-570, P8-572, P8-573 (IDML swatch names, placed pictures, tables) and P8-191 (wrap
  not read): open per the sweep; each is a loss of what the file held, none caught by a test.
- P8-243: the window's library import was refused after its first entry. "Closed 2026-08-15
  (0f0afcf)"; the row names no test. The scan test
  `every_durable_write_through_records_its_undo_growth` holds the fix by reading the source; no
  test runs the import itself (package card 3, L195; added 2026-12-10 by cross-check) [test].

### Newer engine

- **PDF import** builds a new journal and takes ordinary actions through the journal's `take`
  (add docket, rename docket, add page, add text frame, insert marked text, add swatch, add
  picture), each checked by the engine's apply [code: build, paint.rs; card L, L64]. One
  record per action. The project is fresh, so nothing else is in it [code]. The package is
  saved with an undo floor equal to the record count, so the import's records stay outside the
  window's Undo [code: save_and_reopen; card L, L67]. A failure before the save leaves no
  package [code].
- What it writes directly, not as actions: the import evidence (source fonts, page paint, held
  text, placements) beside the journal, checked only by its seal and its own validity check on
  opening [code; card L, L64].
- **IDML recovery** (`verity-shell/src/idml_recovery.rs`) is "Read-only IDML geometry
  diagnostics" and changes no document [code: module doc].
- Faults, all open per the sweep: P8-776 (one page box too large ends the whole import with
  "its page box is a number too large for Verity to hold"; an error, not a wrap); P8-773 and
  P8-774 (the audit releases a page missing a paragraph); P8-775 (an outside program makes
  pictures during import); P8-782 (a font written in place is not read; the text is named as
  left out); P8-780 (repairs no test reaches); P8-778, P8-779, P8-781 (audit reading). None
  caught by a test [note: rows].

## L102. Other programs that drove the old system

### Older system

- **The browser window** (`pubapp-harness/web`) drives the harness through its HTTP doors
  [code: engine.js].
- **Tools over HTTP** (the same doors): the senders listed when P8-650 closed are
  `tools/acceptance/run.py`, `tools/bench_verity.py`, `tools/browser_behaviour.mjs`,
  `tools/idml_colour_census.mjs`, `tools/idml_substitution_census.mjs`,
  `tools/idml_transparency_census.mjs`, `tools/present_report.mjs` and
  `spikes/memory-probe-2026-09-19/memprobe.py` [note: P8-650, closed 2026-10-05]. Also
  `tools/stress_harness.py` (typing through the text lane and concurrent clients) and
  `tools/acceptance/workflow.py` (a written list of steps, each naming the door that performs
  it, or "no-door" with the ledger row of the missing capability) [note: file heads].
- **Through the window itself**: `tools/browser_behaviour.mjs` drives a real Chrome over the
  DevTools protocol with trusted input events [note]; `tools/shell_smoke.py` attaches to the
  packaged window and checks one `fetch` [note].
- **Tests**: harness tests drive `handle_dynamic` over a loopback socket, the same route code
  [note: commit c8ece28df]; document tests call the command service directly [code: state_hash
  binary shows the pattern].
- **A second program**: `pubapp-worker` (jobs, read only, see L100). The native window runs
  the older core in-process with no port, through `Core::open` rather than HTTP [code:
  core_config, open_core].
- **An AI**: none built (L100).
- **What they could do that the window could not**: the EPUB export and its `allow_blocked`
  override, and the job doors (L100); the operator's refusal seam, which arms exactly one
  refusal for the next mutation and can refuse only what a stale revision could [note:
  routing.rs doc]; `SetPublicationMetadata`, which "the harness builds ... only in tests"
  [note: P8-565].
- **Tests that passed on prepared data the real way in never gave**:
  - P8-595: the node case `gestures: a multi-step gesture stops at its first refusal` passed
    because "its container fixture carries an invented page_index"; open per the sweep
    (card H, L52).
  - P8-591: the frames rail read margins in the composed page's shape; "Its node tests built
    the page in the composed shape and so passed over it". "CLOSED 2026-10-03 at 3071cb2";
    now held by `the_bind_thread_rect_reads_only_keys_the_state_wire_publishes_on_a_page` and
    the node case `frames: binding a thread to the text area reads the real margins, not a
    default` [note].
  - Near kin, a check too loose rather than data too rich: P8-463's tests asserted only that the
    output contained `href="#`, which a dangling link satisfies. "CLOSED 2026-09-16" (L103).

### Newer engine

- **The corpus runner** builds a project from a script of steps by calling the project's public
  functions directly, not through the journal; it calls the project's own check after each
  step and collects the matching actions so a journal can take them later [code: runner.rs].
  Its comment says no test can show that per-step check is made [note]. The native new-engine
  window opens on the corpus magazine built this way [code: NewEngineSession::open].
- **The window's evidence mode** takes `--script` steps from the command line (page and line
  moves, zooms, and on the new engine a left press, typed letters and undo), at most 16; more is
  an error, exit 2, with "a script holds at most 16 steps and this one holds <n>" [code]. The
  steps become the same model events keys make [code: Step::event].
- **The command-line modes** of L100, which alone could import, export and audit PDF.
- **An AI**: none built.
- **Prepared data**: P8-780 (b): counting spaces wrongly passes every test "because the fixtures
  hold no space" (data poorer than the real way in, not richer); open per the sweep. No other
  case found (looked: ledger rows P8-740 to P8-782, verity-corpus and verity-shell heads).

## L103. What the XHTML writer read as stored and what it worked out

### Newer engine

**Not found**: no XHTML or EPUB writer. Looked: grep of `xhtml` and `epub` in every `verity-*`
crate's `src`; the only hit is a doc comment in `verity-witness/src/lib.rs`.

### Older system

The writer is `pubapp-doc`'s reflow projection (`project_reflow`) and its XHTML renderers; the
EPUB door and the XHTML job use it [code: reflow.rs, export.rs, job_artifacts.rs].

Read as stored [code: project.rs, xhtml.rs, semantic.rs]:
- **Heading level**: from the block's kind only. Title gives h1, Section h2, Subsection h3;
  there is no deeper level. Navigation lists each story at level 1 and each Title, Section and
  Subsection block with non-blank text at 1, 2 and 3.
- **Caption**: from the figure record's stored caption link, used only when the linked block is
  the very next block; otherwise an error finding and no caption. A caption already used is an
  error finding. Alt text from the same record; none is an error finding.
- **Inline elements**: from the inline kind declared on the run's style; a run whose style
  declares none becomes a generic span with a warning.
- **Lists and tables**: from each block's stored list place (ordered or not) and cell place.
- **Links**: from link marks; an internal one names a story and a block. Notes: numbered by
  their order in reading order; the 32-bit count stops at its largest value (saturating).
- **Language and direction**: from the resolver over the block's or run's style chain.

Worked out [code: story_order, project_landmarks]:
- **Reading order of stories**: stories of editorial sections first, sections sorted by their
  earliest allocated page then section id; then stories placed in frames, in page order; then
  any other story in id order, with a warning. A story met twice keeps its first place, with a
  warning when two sections name it. Inside a story, stored block order.
- **Landmarks**: body matter is the first story that is not a note body; a generated list that
  gathers marks is called the index, one that gathers blocks each time in document order with
  no hop is called the table of contents; other lists get no landmark.

Where the stored kind itself came from appearance or a naming habit (importers, L101):
- PDF text layer: Section at 1.45 times the body size or more, Subsection at 1.15 or more,
  applied straight in and reported as a "kind inferred" loss [code: inference.rs, pdf.rs].
- Scan: the same ratios on ink height, proposed; the caller sends the kind it accepts [code].
- docx: a style named "title" or "heading N" (the name first, then the style id); levels 3 to 9
  become Subsection with a "heading level reduced" loss; any other named style becomes a
  paragraph with a "style unmapped" loss [code: kind_of].
- IDML: every block is a Paragraph in style "body"; no headings, no lists [code: apply_plan].
- Fountain: a scene heading becomes a Section [code]. JATS (no door): section nesting [code].
- No importer sets a caption link (card F agrees) [code: grep of `LinkFigureCaption`].

Refusal at output: the EPUB door refuses on any error finding with "epub-export-blocked" unless
the caller sets `allow_blocked`; the XHTML job refuses with "<format>-export-blocked" and has no
override [code]. Findings: 12 kinds, 7 errors and 5 warnings [code: model.rs].

Faults with a wrong heading, order or link in the output:
- P8-463: an internal link pointed at a fragment no element carried. "CLOSED 2026-09-16"; test
  `an_internal_link_resolves_to_the_anchor_the_projection_already_writes` [note].
- P8-440: XHTML closed a list on an ordered flip and the PDF did not, so they disagreed on where
  a list opens; the XHTML side was right. "CLOSED 2026-11-12"; tests
  `a_counted_list_and_an_uncounted_one_are_told_apart_and_split_where_they_flip`,
  `the_pdf_and_the_xhtml_open_the_same_lists` [note].
- P8-462: every block with formatted runs got the "no inline semantics" warning. "CLOSED
  2026-09-16"; the test name is not given in the row text read.
- EX-18 (with P8-614): a run's language was read from its own override only, so a run styled
  German was delivered in the publication's language [note: project.rs comment]. P8-614
  "CLOSED 2026-10-03"; its test name is not given in the text read.
- P8-420 and P8-421: id encoding could collide and forbidden XML characters passed through.
  Both "CLOSED 2026-09-11"; tests `xml_components_and_escaping_are_deterministic`,
  `forbidden_xml_scalars_are_replaced_across_every_epub_surface` [note].
- P8-565: an imported book has no title or modified date, so its EPUB is refused; open per the
  sweep; none caught it.
- A wrong heading level in XHTML: no ledger row found (looked: headline grep of the ledger for
  heading, reflow, XHTML and EPUB). P8-438 and P8-560 are PDF-only; P8-438's row says "The
  XHTML is right".
