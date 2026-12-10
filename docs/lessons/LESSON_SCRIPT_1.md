# NOT FULLY ANSWERED: L178 (memory a trial used; Typst's own limits). Script card 1: outside code

Date: 2026-12-10

Repository: `C:\Users\John\Desktop\Projects\verity-design`, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9. Nothing there was changed.

## What I read

- Newer engine: `verity-layout/src/lib.rs` (the Typst world, the layout call), `recorded.rs`
  (one line), `Cargo.toml`; `verity-corpus/src/script.rs` and `runner.rs` (heads, step list);
  `verity-shell/src/native/mod.rs` (the window's steps).
- Older system: `pubapp-validation` (`src/typst_adapter.rs` in parts, `src/emit.rs` in parts,
  `src/fixture.rs`, `src/revision.rs`, `Cargo.toml`, `README.md`; `tests/boundary.rs`,
  `tests/source_safety.rs`, `tests/determinism.rs` by name); `pubapp-worker/src` (adapter,
  adapter_spec, manifest limits, main, lib) and `tests/builtin_adapter.rs`;
  `pubapp-doc/src/workflow/job.rs` and `checkpoint.rs`; `pubapp-harness/src/routes/scan.rs`,
  `routes/jobs.rs` (the job reader), `recognize.ps1`.
- Trials: all of `spikes/wasm-twin`, `tools/run_wasm_spike.mjs`, `tools/serve_spike.mjs`; commits
  086c13bac, 3132857b7, e082b8c25, ab429f6d4, a0ac0577e, 25a38733a, 52ce1a284.
- `plugins/family-history` (README, `src/publish.js`, history); heads of the `tools/` scripts.
- Every `Cargo.toml` and `Cargo.lock` in the tree, for a WebAssembly runtime or script language.
- Notes: at HEAD, `proposals/README.md`, all of `proposals/plugins/platform/` and the family
  history plan and roadmap; the other plans under `proposals/plugins/` by status, kinds, runtime
  and reach; the plugin sources amendment; the Excel and Publisher import plans; the template
  plan (head); the ownership plan (WebAssembly parts). In `archive/`: the WebAssembly spike note,
  the plugin boundaries note, the release plan, the platform contract, the full decision ledger
  (DC-24, DC-92, DC-135, DC-142), two early specifications, the session transcript (plugin
  parts). `docs/` (architecture, status, worker and job contracts, ADR 0001 to 0003);
  `tools/BENCH.md`; the program inventory.
- `PUBAPP_OPEN_FINDINGS.md`, with status from the saved sweep.
- Outside the repository, in `verity-audit-reports/simplicity-audit`: `VERITY_ENGINE_DESIGN_3.md`
  and `_4.md`, `VERITY_ENGINE_FOLLOW_UPS.md`, `VERITY_ENGINE_BUILD_ORDER.md`,
  `VERITY_ENGINE_SLICE_34_BRIEF.md`,
  `PROTOTYPE_WHOLE_UNIT_COMPOSER_ROUND2_REPORT_2026-11-22.md` (parts).
- Nesting prototype: `src/proof.rs` (its Typst world), `Cargo.toml`, `Cargo.lock`.
- Earlier cards: G (L48), L (L64), K, Shape 1 (L107), Door 5 (L100 to L102), Text 3 (L139),
  Text 4 (L140, L141).

This card holds no old code.

Sources: [code] read from source or build files; [test] read from a test; [note] read from a
comment, document, ledger row or commit message. "Outside" on a note means a file outside the
repository. "Open" or "closed" follows the saved sweep: a row it does not list is closed by its
own text.

## L176. What was run, or carried to be run later, that was not built into the program

**Short answer.** An author could bring nothing that ran: no formula, no macro, no script and no
plugin, in either system. The nearest thing to outside code was in the older system: a job
worker that started whatever program the machine's operator named for a kind of action. The
nearest things to a script were three plain lists of steps.

### Found nowhere

- **Formula, expression, macro, author's script, plugin loader.** None, in either system [code:
  searched all `pubapp-*` and `verity-*` files for plugin, macro, formula, add-on, script and
  scripting; the hits are Rust's own macros, writing systems, arithmetic and comments]. Card K
  (L59, L60) and card L (L64) agree. This finishes L64: no script or plugin made a record in the
  older system either.
- A comment in the older browser window speaks of "the scripting API" as something to come [note:
  `web/pen.js`]. None was built.
- **Script in an export.** No script is written into the older system's PDF, XHTML or EPUB, or the
  newer engine's PDF [code: searched for script elements, JavaScript actions and open actions].
  - A link that would run script is refused. Only named schemes are admitted [test:
    `the_scheme_set_is_an_allowlist_and_the_refusal_names_what_is_admitted`, pubapp-doc
    `tests/links.rs`]. The stated reason is that such a link in an EPUB is a way to attack every
    reading system [note].
  - A source PDF's own script is not looked for by name, so neither importer reads or runs one
    [code: same search].

### Outside code that was run

- **Older system: an adapter of the job worker.** (Old word: an "adapter" is the program that
  carries out one kind of action in a job.)
  - Who wrote it: anyone. The operator's settings file gives, for each kind of action (validate,
    compose, export to a format, deliver a format), a program by full path, its arguments, and in
    the two later forms of the file (3 and 4) a version and a fingerprint. The earliest form still
    read (2) states neither (corrected 2026-12-10 by cross-check) [code: `AdapterSpec`,
    `parse_adapter`; script card 2, L180].
  - What it could do: it was an ordinary program, so it could loop, branch, and read all that the
    user could. No wall held it in: the worker started it with the worker's own environment and no
    limit but time [code: `ProcessActionExecutor`]. "Sandboxing and resource isolation" is listed
    as still open [note: `docs/PUBAPP_WORKER_RUNTIME_CONTRACT.md`].
  - Where it ran: its own process, started by the worker, which is itself apart from the document's
    process [code].
  - What went in: one JSON object on standard input, in form 5: the approved state's fingerprint,
    the engine, the folder of a checked copy of the save, the output folder, the job's progress,
    and the action with its key. Not the job's keys or lease [code; test:
    `adapter_input_exposes_action_identity_but_no_control_credentials`].
  - What came out: one JSON object, in form 1: "completed" with a receipt, or "failed" with a
    message. Output over 1 MiB, or 64 KiB on the error stream, is an error. A wrong, missing or
    extra field is an error [code; test: `adapter_output_is_versioned_strict_and_typed`].
  - It changed no document. It could only write files.
  - Was an outside one ever made? None is in the tree. The only adapter is the worker's own
    program, started again in a second mode [code: `run_builtin_adapter_stdio`]. Two tests use a
    line of PowerShell or shell in its place, which shows that any program would do [test:
    `process_executor_writes_input_and_reads_one_strict_result`,
    `process_executor_kills_an_adapter_at_its_runtime_limit`].
  - Fault: P8-652, open per the sweep. The time limit (100 milliseconds to 24 hours) killed the
    program that was started, but not what that program had started. The worker then waited, with
    no bound, for the child that was left. The time-limit test named above caught it on Linux; on
    Windows the same test passes, as its stand-in starts no child [note].
- **Older system: the reader of scanned pages.** A PowerShell script of 93 lines, written by the
  project and built into the program as text. The server starts PowerShell and hands it the script
  and the picture; the script asks the Windows text reader and answers in JSON. It can branch and
  loop. It sees the picture, not the document [code: `recognize.ps1`, `recognize`]. It is kept
  apart because a Windows update could change its answer [note]. P8-604 (open per the sweep): the
  route that starts it has no lasting test on Linux [note].
- Other outside programs (PDF drawing and text tools) are L180's question.

### Plain lists of steps

- **Older system: a job.** Whoever sent the job in wrote it: a list of actions of 4 kinds
  (validate, compose, export, deliver), each with the actions it waits for [code: `JobActionKind`,
  `JobDefinition`].
  - **The condition on a job** was one test: a named value of the job equals a given text. No
    "not", no "or", no number, and no look at the document [code: `JobCondition`]. The values were
    fixed when the job was sent in. An action whose test failed was skipped, and so was all that
    waited for it. The stored reason reads: variable "X" did not equal "Y", or dependency "Z" was
    skipped, with the names in quotes [code: `skip_reasons`].
  - No loop: a ring of waiting actions is refused when the job is made [code: `CyclicJob`]. A
    condition on a value the job does not give is refused [code: `MissingVariable`].
  - Run by the worker, outside the document's process. Tests:
    `named_actions_conditions_and_skip_propagation_are_deterministic`,
    `roles_and_graph_errors_refuse_before_state_moves` [test].
- **Newer engine: the window's steps.** Given on the command line by whoever runs a check: words
  with commas between, at most 16; a 17th is an error (card door 5, L102, gives the words). There
  are 15 kinds: ten moves and zooms, a press, three ways to type one letter, and undo [code:
  `Step` in `verity-shell/src/native/mod.rs`]. The last five are taken only with the newer engine.
  No loop, no branch, no reading. Run inside the window's own process, as the same events that
  keys make [code].
- **Newer engine: the example projects.** (Old word: "corpus", a set of example projects.) Each is
  a list of steps of 11 kinds, each a thing a person could do, such as add a page or put words in.
  It is written in Rust by the project and built in. "A script is only data" [note:
  `verity-corpus/src/script.rs`]. No loop, branch or reading. A refused step stops the run there
  [code: `runner.rs`]. The native window builds one of them to show [code]. Tests: four that run one
  project twice, `the_spread_runs_the_same_twice` and three more whose names end the same way
  (`verity-corpus/tests/corpus.rs`; the name given before was their shared body, not a test;
  corrected 2026-12-10 by cross-check) [test].
- **Older system: the acceptance tool.** Three workflow files in JSON list steps and what each must
  show. A Python tool sends them to the running program from outside [code:
  `tools/acceptance/workflow.py`]. A step with no expected outcome refuses the whole run [note].

### Rules kept as data in the older document (the nearest thing to a formula)

- A generated list's rule says what to gather, how to group and order it, and what goes between
  page numbers; it names kinds and marks, and has no expression in it [note: decision DC-169].
  Cards K and J answer for lists, merges and the stack of edits on a picture.

### The project's own scripts, outside the product

- **InDesign scripts:** 7 files in `tools/`, in InDesign's own JavaScript. Six measure or probe
  InDesign or set up a measurement; one makes test files for the importer. They ran inside
  InDesign, by hand from its Scripts panel or sent in by another program [note: file heads].
  Scribus ran 3 Python files in the same way [note]. They loop, branch and read that program's
  document. None touches a Verity document.
- **Node and Python tools** drive the older system from outside (card door 5, L102).

### The one plugin folder

- `plugins/family-history` is a page of JavaScript for a browser, with node commands beside it.
  Neither system loads it or names it [code: search of `pubapp-*` and `verity-*`]. It calls itself
  "Disposable prototype; advisory and non-governing" [note: its README].
- It is the only thing in the tree whose output holds script: its endless page and its printed
  pages each carry one short script of the prototype's own, inside the HTML [code: `publish.js`].
  Names from the data are escaped, so script typed as a title stays text [test: the hostile-title
  case in `test/publish.test.mjs`]. L190 asks more.

## L177. What Typst source could reach when it ran

**Short answer.** Nothing but itself and the fonts it was handed. Each system gave Typst one small
object that answers its requests (old word: the "world"). It refused every other file, every
package, and the date. No code to fetch a package was built in. But no test asked that object for
a file, a package, a plugin or the date; one test reads its source text to see that the date is
refused (below). What the tests held was the layer above: an author's text never became Typst
source.

### What each system answered

| Asked for | Newer engine | Older system | Nesting prototype |
| --- | --- | --- | --- |
| The main source | refused; there is none | the one source it wrote | its own |
| Any other file | "access denied" | "not found" | "access denied" |
| A Typst package | the same refusal | the same refusal | the same refusal |
| Today's date | none | none | none |
| A font | only those handed in | only those handed in | its one font |

The words in the table are the kinds of refusal handed to Typst, not a sentence shown to anyone.
[code: `FontWorld` in `verity-layout/src/lib.rs`; `StoryWorld` in
`pubapp-validation/src/typst_adapter.rs`; `ProofWorld` in the prototype's `proof.rs`]

### The newer engine

- No Typst source is run at all. The text is handed over as typed values and laid out by one call
  [code: `layout_regions`]. The one source it makes is blank marks used to trace places, in memory
  [code: `recorded.rs`].
- Faults inside Typst come back as an error that carries Typst's own messages. Warnings come back
  beside the result [code: `LayoutError`, `SettledChain`].
- **Test for the refusals: not found** (searched `verity-layout` sources and tests for the refusal
  and for world, package, file and date). One comes near: an answer that holds anything but text
  is refused (card Text 3, L139).

### The older system

It named four layers, in order of weight [note: head of `emit.rs`; the crate's README]:

1. One private module writes all the source. An author's text is escaped, so it cannot open a
   call. Tests: `an_import_becomes_type`, `a_file_read_becomes_type`, `a_set_rule_becomes_type`,
   `a_let_binding_becomes_type`, `a_code_span_carries_its_payload_without_executing_it` (all in
   `tests/source_safety.rs`) [test]. That no way in exists for source is held by
   `no_public_request_type_carries_source` and `the_emitter_is_a_private_module`
   (`tests/boundary.rs`) [test].
2. The settings are written from checked values. The only text in them that a caller supplied, a
   font's name, must name a loaded font [note].
3. A check reads the finished source and stops it at a call off a fixed list. Test:
   `audit_rejects_a_body_call_off_the_allowlist`, which adds a package import to the source and
   expects the refusal [test].
4. The world, as in the table. The comment calls it "a complete filesystem and package sandbox"
   and warns that anyone who adds a folder for pictures must replace it, not delete it [note].

- **Network.** Typst's helper library was taken with one feature only, its built-in fonts, so the
  part that fetches packages is not there [code: `Cargo.toml`].
- **Date.** "A document whose layout depends on the wall clock cannot be deterministic" [note].
  `layout_cannot_read_the_clock` (`tests/determinism.rs`) reads the object's source and fails if
  its answer for today is not "none"; it does not run Typst (added, corrected 2026-12-10 by
  cross-check) [test]. Near tests:
  `the_export_is_byte_reproducible_across_processes_not_only_within_one` compares an export with a
  fingerprint written down by an earlier run, and its comment names a creation date as a thing it
  would catch; `the_digest_is_the_same_under_a_perturbed_environment` [test].
- **Who may see the world.** It sits on a private type, so no caller can ask Typst for a file
  through it. Test: `the_engine_world_is_implemented_on_a_private_type` [test].
- **A refusal the caller met:** "composition engine failed with N diagnostic(s)", with the count
  and no detail [code; test: `public_engine_errors_expose_no_engine_owned_message`].

### What was not closed off at the world

- **Typst's own functions were all left in.** Both systems gave it the full standard library
  [code]. Nothing was taken out of it.
- **Things given as bytes inside the source.** The world is asked only for files. A picture
  written into the source as bytes asks for no file, "so the one-file sandbox does not block it".
  The project found this on 2026-08-03 and corrected its own comment, which had said no test could
  reach that case [note: `tests/boundary.rs`]. It is stopped later, by a check that refuses any
  picture in the finished page. Test: `the_walk_refuses_paint_at_every_site_it_guards` [test].
- **A WebAssembly plugin.** As a file or from a package it is refused like any file [code]. Given
  as bytes: **not found** (searched all Rust files, docs, ledger and archive for a plugin call, a
  test or a remark). Only layers 1 and 3 stood there.
- **Time and memory.** The comment says source that ran could "recurse and hang the process"
  [note]. No limit on a Typst run's time, steps or memory, and no way to stop one, is in either
  system [code: searched both crates for timeout, deadline and cancel; note: `revision.rs`,
  "Nothing here interrupts a composition in flight"]. The older server stops waiting for an answer
  after 60 seconds and refuses the request, but the run goes on (script cards 2 and 3; corrected
  2026-12-10 by cross-check) [code: the wait limit in `coordinator.rs`].

### Faults that followed

- No fault was found in which source reached a file, a package, a plugin, the network or the date
  (searched the ledger for package, sandbox, world, clock and today).
- P8-444 (closed 2026-09-16): layer 1 failed in one place, so typed text became structure. No code
  ran. Card Text 3, L139, has the numbers and the tests.
- P8-264 (closed 2026-08-15): when layer 3 or Typst refused, the detail was thrown away and only a
  count was left. Two comments said it was logged; neither was true. Now held by
  `the_compose_path_narrows_a_fault_only_after_recording_it` [note, test].
- P8-450 (closed 2026-09-16): Typst's warnings were thrown away, so a document that had lost words
  reported success. Now held by `a_warning_the_engine_raises_reaches_the_log` [note, test].

### What was planned for an author's own Typst

- The newer engine's notes keep "an exposed Typst input", inside a frame and held to its size, for
  tables, charts and formulas. It is marked deferred at the owner's direction and is not built
  [note, outside: `VERITY_ENGINE_BUILD_ORDER.md` slice 34; code: none found].
- Its brief would hand such source only the source, the frame's size, admitted fonts and named
  inputs held in memory. It asks for "bounded work and cancellation in a separate worker process"
  first, and leaves running it on opening, packages and live data for later [note, outside:
  `VERITY_ENGINE_SLICE_34_BRIEF.md`].
- What such source may reach (files, fonts, packages, the network) was left open as a safety
  question [note, outside: `VERITY_ENGINE_FOLLOW_UPS.md`, TD-37].

## L178. The WebAssembly trials, and whether a runtime was held

**Short answer.** The trial asked one thing: could the older layout engine run inside the browser
and give the same answer as the server? It could. Nothing failed to build for the target that was
chosen. The old program never ran other code as WebAssembly. A runtime, wasmi 1.1.0, was in the
build because Typst brings it, and no old code used it.

### The trial of 2026-08-24 and 25 (older system)

- **What for.** To let the browser lay out a typed letter itself, and not wait for the server. It
  had to give the same fingerprint as the server, "a twin rather than a second opinion". It was
  also the first run of the fingerprint anywhere but Windows (P8-292) [note: `spikes/wasm-twin`;
  `archive/PUBAPP_WASM_TWIN_SPIKE.md`].
- **How.** The engine was built for wasm32-wasip1, a WebAssembly target with a set of system calls
  (WASI). It ran first under Node 24, then in a browser page [note, code]. The trial had its own
  lock file, so that it could not move the program's [note].
- **First run 2026-08-24** (commit 086c13bac), from a scratch folder; rebuilt in the tree the next
  day (3132857b7, the one card Shape 1 names) [note].
- **Result.** The same fingerprint and the same engine identity, on the first compose and on later
  ones [note].

| Asked | Found |
| --- | --- |
| Building | All of it compiled with no edit to the engine. |
| Files | Under Node, one folder was opened to it. In the browser, every file call is refused. |
| Clock | Nine time readings worked. They were feared: on another target they would stop it. |
| Threads | None. Typst's page work, parallel on Windows, ran in order; the answer was equal. |
| Random numbers | Taken from the host through a WASI call. No fault recorded. |
| Memory | No limit set. **Not found**: how much it used (trial, notes and commits read). |
| Size | About 45 MB with 17 fonts inside. Trimming the fonts was not tried. |

  [note: spike note, `tools/BENCH.md`, commits; code: `web/wasi-shim.js`, `run_wasm_spike.mjs`]

- **In the browser** the page supplied the system calls itself, in a small file. It answers 19
  calls; the notes say 15 [code; note]. A call it does not do returns an error number, not
  success: "a silent zero from an unimplemented syscall is a module that behaves almost correctly"
  [note].
- **What passed in:** the story as JSON text, written into the module's memory, then a block, a
  place and a letter for each key. **What came out:** a packed list of text runs, 32 bytes each,
  read straight from memory; its measures were cut to 32-bit floats. Also counts and a number
  code for each refusal [code: `lib.rs`, `boundary.rs`].
- **One change to the program:** reading a story was split from opening its file, so that a caller
  with no files could hand over the text [code: `fixture.rs`, `parse`].
- **A trap.** The first browser demo had the fast path for a typed letter but not the full one
  behind it. Once a paragraph took a new line, every later key was refused: 21 of 200 were served.
  With the full path added it was 198 of 200 [note].
- **Not tried:** the target without system calls (wasm32-unknown-unknown), which the notes expect
  to need a replacement clock; fonts beyond the 17, which raised a licence question; joining it to
  the product [note].
- **What became of it.** Never joined. The desktop plan lists it as out of scope [note:
  `proposals/hardware/DESKTOP_SHELL_PLAN.md`]. No check in the gate builds it [code:
  `VERIFY.bat`].

### Two later trials

- **The older system's safe file writing, 2026-10-07.** Run under Node's WASI because that machine
  could not build for Windows. Adding to a file, cutting a file and moving without replacing all
  passed, and each was broken on purpose to see the check fail. Three things could not be checked:
  making a new file in stages, replacing a file, and making a folder's change last. The reasons
  given: WASI has no process number, which the stage's name uses, and does not count as Unix
  [note: `tools/program_inventory_annotations.json`]. A later commit says this evidence is stale
  against changed code [note: 52ce1a284].
  - On that machine a build for WebAssembly also failed for any part whose build script had to run
    on the machine itself, such as the fingerprint library. `pubapp-wrap` needed none, and its 22
    tests passed [note: `proposals/reviews/program-ownership-consolidation-plan.md`].
- **A prototype of a whole-unit text placer, 2026-11-22.** Not on main. Windows and wasm32-wasip1
  gave one fingerprint over 18,957 numbers [note, outside:
  `PROTOTYPE_WHOLE_UNIT_COMPOSER_ROUND2_REPORT_2026-11-22.md`].
- **The newer engine itself:** no WebAssembly build found (searched `verity-*`, docs, ledger).

### Was a WebAssembly runtime ever held to run other code

- **No.** No `Cargo.toml` names one, in either system [code: all of them searched]. No other
  runtime or embedded script language is in any lock file (searched for wasmtime's compiler, V8,
  Deno, Boa, QuickJS, Lua, Rhai, Rune, Starlark and Python) [code].
- **wasmi 1.1.0 is in the lock file** because Typst's library 0.15.1 asks for it, for Typst's own
  plugins [code: `Cargo.lock`]. So both systems and the nesting prototype carried it. No old code
  names it [code: searched].
- So the old program set no limit on memory or steps, and passed nothing in or out. The limits
  Typst itself sets on a plugin: **not found** in the repository. Typst's source is not kept there.
- The trials ran the project's own engine, in Node or a browser. They did not host outside code.

## L179. The notes on plugins, scripts and shared packages

**Short answer.** No note was ever accepted as a whole. The main set is three drafts on one
platform and drafts for 21 subjects. All say "Draft for owner review". None was rejected. A few
single rules were decided. Two things were tried: a first "plugin" that became a built-in
importer, and a separate browser prototype for family history.

### Decided rules

- **Early limits (2026-07-30):** two first specifications put plugins and scripting out of scope
  [note: `archive/COMBINED_GUI_PROPOSAL.md`, `archive/STAGE3_PUBAPP_DOC_SPEC.md`].
- **DC-24 (owner, 2026-08-05):** an AI may only make the bytes of an asset, or propose changes a
  person accepts. "Model access lives in the plugin tier, never in core" [note].
- **DC-92 (2026-08-19):** every kind of change belongs to one of seven classes. It is a class only:
  "no command carries an actor, no door asks for one" [note].
- **DC-135 (2026-08-21):** a `.bib` file of references comes in "through a plugin" that proposes
  changes, and the references are kept in the document. Reason: a document must not lean on a file
  a reader may lack [note]. No such reader is in the code [code: searched for bib, BibLaTeX and
  Hayagriva in `pubapp-*` and `verity-*`].
- **DC-142 (2026-08-30):** the rules for importers, taken from the note below [note].
- **ADR 0001 (2026-08-28, superseded in part):** an extension surface "may expose intent, never
  solved values". Reason: a place or page number once shown to outsiders could never change again.
  Marked still open and still holding; nothing exposes one [note].
- **Status today:** the live notes claim no plugin API. A later one must name its own stable routes
  [note: `docs/IMPLEMENTATION_STATUS.md`, `docs/SYSTEM_ARCHITECTURE.md`].

### Plugin boundaries (2026-08-19, archived, "retired and non-authoritative")

- **Kind:** a reader of outside material, the first for scanned pages. **Language:** Rust, as a
  crate of the program. **Reach:** it proposes changes and holds no document. No clock, no
  randomness, no network, no new kinds [note: `archive/PUBAPP_PLUGIN_BOUNDARIES.md`].
- **Reason:** one document must compose to the same bytes on any machine, and a text reader does
  not answer the same each time.
- **Tried.** It was built inside `pubapp-import`, not as a crate of its own. The wall "never holds
  a document" was never true of the code: every importer takes one and sends it ordinary changes
  [note: DC-142]. Tests: `the_importer_names_the_core_and_the_core_never_names_it`,
  `the_scan_door_refuses_a_figure_and_an_empty_acceptance`,
  `proposing_from_a_scan_leaves_nothing_on_disk` [test].

### The platform plan (2026-09-03, draft; does not authorise any work)

`VERITY_PLUGIN_AND_TEMPLATE_PLATFORM_PLAN.md` [note]

- **Kinds:** template packs (data only); action recipes (a fixed list of operations, no code);
  personal scripts; import and export adapters; analysis and AI helpers; panels in the window; and
  native extensions, for the project itself only.
- **Runtime:** messages, not a binary interface. A sandboxed frame or a worker in the browser,
  optionally WebAssembly on the desktop, or a hosted service. "WASM/WASI is a useful portable
  execution option, not the security model by itself."
- **Reach:** denied unless granted. 18 candidate permissions, among them reading a snapshot or the
  selection, proposing changes, chosen files, named web addresses, the clipboard and secrets. The
  host is the only writer of the document. No clock is listed.
- **For:** adding a need without opening the engine; a document that still opens and exports when
  the plugin is gone. **Against:** the current routes as a public interface (a promise made at
  once); plugins that add kinds or fields; signing taken for safety; scripts hidden in templates.
- **Shared package:** a template pack is an archive with a manifest, the template, pictures,
  previews and a licence. The container's form is left open. Versions are separate for the
  schema, the manifest and the protocol.
- **Order proposed:** packs, then recipes, then plugins. 12 questions are left for the owner.

### Personal actions and macros (2026-09-03, draft amendment)

`VERITY_PERSONAL_ACTIONS_AND_MACROS_AMENDMENT.md` [note]

- **Kinds:** recorded recipes first; short scripts later.
- **Language:** open: "a restricted JavaScript/TypeScript subset, a purpose-built language, or
  another isolated runtime? Do not answer until the sandbox spike". No such spike is in the tree
  [code: `spikes/`].
- **Reach of a script:** the selection, and a proposal out. No files, network, clipboard, storage
  or secrets. Time and randomness absent, or supplied and recorded. Hard limits on memory, time,
  depth and output are asked for; no numbers are given.
- **Against:** "A Web Worker is not the sandbox". Replaying the journal is no macro, since its
  records hold one document's identities. A pasted script is "executable supply chain".

### AI authoring and defined formats (2026-11-12, draft)

`VERITY_AI_AUTHORING_AND_DEFINED_FORMATS_PROPOSAL.md` [note; card Door 5 gives its status]

- **Kinds, cheapest first:** data in JSON; one hosted script language; a program on the person's
  own machine, for their own tools only; a WebAssembly module for other people's code.
- **Language:** "the engine interprets no source language", approved by the owner. The one hosted
  script language is undecided; the author had Starlark in mind and had not checked it. CUE and
  Pandoc only as outside tools, Pandoc with a licence question. No runtime was chosen.
- **Reach:** a bounded snapshot in, a proposal out, no files or network of its own.
- **Reasons:** no kit to keep for each language; one checker for packs, plugins and AI. It also
  warns that a value a plugin made can go wrong silently after the plugin is removed.
- **Owner's answers are recorded inside the draft**, with the rule he called lasting: the engine is
  not changed by plugins; what a plugin handed over is recorded and stays after it is removed; its
  own steps go in its own log, not in the undo journal. WebAssembly as the form for other people's
  modules is listed as still to be decided.

### Drafts for 21 subjects

All are drafts for owner review; none authorises work. All are dated 2026-09-03 but linked
publishing (2026-09-19) and family history (2026-11-10) [note: `proposals/plugins/`]. Each builds
on the platform plan and lets a plugin only propose changes.

- **Runtimes named:**
  - WebAssembly: the citation engine in references and indexing.
  - A browser worker: data binding, music, maker prep (with a 5-second limit), poster formulas,
    whiteboard, and the mail merge and import of the Publisher replacement.
  - A sandboxed panel: music, slides, data binding, wireframes, family history.
  - The others name a kind of plugin and no runtime; student journalism says only "sandboxed".
- **Kinds they ask for:** template packs in nearly all. Importers for comic scripts, notebooks,
  Jamboard, PowerPoint, Adobe XD, music, medication lists, references and family archives. Actions
  for mail merge, card decks, timelines, seam and cutting offsets. Exporters for tiled patterns and
  interactive decks. Checkers for style, staffing ratios and cited cases. Code evidence adds
  readers of source code.
- **Reach:** chosen files only. Several forbid the network or say the work stays on the machine
  (clinical, notebook, maker prep, family history). References allow a web lookup only by consent.
- **Against, in their own words or close to them:** sound made in the program was rejected, as it
  would break weak school machines (music); scripts in data tokens are ruled out (data binding),
  though its tokens hold small expressions that nothing evaluates.
- A later count found that several of them lean on a small expression language nobody had named
  [note: the AI proposal].

### Other notes

- **Plugin sources (2026-09-20, proposed amendment, owner-submitted, "not implemented or accepted
  architecture"):** keep a plugin's source material and its result after the plugin goes. It says
  WebAssembly itself allows answers that differ, and asks for a written contract before a recipe
  may replace a stored result [note: `proposals/platform/`].
- **Excel and Publisher import (2026-09-03, drafts):** a WebAssembly reader in a worker. Publisher:
  a C++ library, at most 256 MB. Excel: macros thrown away, never run. Reason: old C++ readers are
  open to attack [note]. Neither was built; no WebAssembly importer is in the code [code].
- **Release plan (2026-08-23, archived):** a public kit of schemas, examples and "a small plugin
  against the wire", under the most restrictive licence (ruled). Warning: "The wire is a public API
  the moment a plugin uses it" [note]. No `sdk` folder is in the tree [code].
- **A session transcript (archived, not authority):** "hold the rule, build nothing", and Typst
  inside a document would do much of what plugins do elsewhere [note].
- **The newer engine's notes [note, outside]:** plugins never change the engine and only their
  inputs are recorded; the platform "needs his rulings first" (`VERITY_ENGINE_BUILD_ORDER.md`,
  slice 43). Shared formats for a project, a group of pages or a page: ruled wanted, and at first
  trusted without a check; that a format is "data and never code" is proposed, not ruled
  (`VERITY_ENGINE_DESIGN_4.md`). None is built [code: no plugin or format reader in `verity-*`].

### Was any of it tried

- The scanned-page reader, above: built in.
- **The family history prototype** (2026-11-10 to 18, on main): built apart, run by hand. It places
  nothing in a document, uses no plugin gateway and no network [note: its README]. What it found:
  the source kept dates as written words, so every view that needs a date had nothing to draw, and
  the rule for living people hid everyone. Dates had to be drawn out first, each accepted by a
  person [note: family history plan]. L190 asks more.
- The job worker's adapters (L176) are the only built way to run another's program. No plugin note
  above started them.
- Nothing else was found (searched `spikes/`, `plugins/`, all crates and the ledger).
