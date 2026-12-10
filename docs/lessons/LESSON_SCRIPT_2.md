# Lesson card, script 2: what a run could reach

Date: 2026-12-10

Repository: C:\Users\John\Desktop\Projects\verity-design, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9.

## What I read

- Whole-tree searches at the commit (outside `docs/audit`, `archive` and `spikes`, which were
  searched for process starts only) for: started programs, the clock, environment settings, random
  sources, sockets, approvals, tokens and roles.
- `verity-shell/src/pdf_import.rs`, `pdf_import/paint.rs`, `pdf_import/audit.rs` (the parts on
  outside programs), `src/lib.rs`, `src/seam.rs`, `native/source_import.rs`, `native/pictures.rs`,
  `native/pdf_export.rs` (parts); `verity-fonts/src/installed.rs`, `verity-package/src/lib.rs`,
  `verity-corpus/src/runner.rs` (parts).
- `pubapp-worker`: all of `src` but the tests of `api` (manifest parts, adapter, runtime, source,
  transport, lease errors; https in part).
- `pubapp-harness`: `build.rs`, `src/lib.rs` (boot), `recognize.ps1`, `control_auth.rs`,
  `snapshot_adapter.rs`, `derivative_store.rs` (head), `job_store.rs` (leases, retries, writes),
  `doors.rs` (font permission), `http/mod.rs` and `http/routing.rs` (gates), `print_preflight.rs`
  (limits), and in `routes`: `scan.rs`, `jobs.rs`, `job_artifacts.rs`, `save.rs` (approve, deliver),
  `portal.rs`, `fonts.rs`, `profiles.rs`, `export.rs`, `merge.rs` (parts); `web/engine.js`,
  `web/panels/fonts.js`, `web/workspaces/write.js` (parts).
- `pubapp-doc`: `workflow` (approval, review, checkpoint, actor, error), `capability.rs`,
  `history.rs`, `epub.rs` (parts); `pubapp-validation`: `build.rs`, `tests/determinism.rs`,
  `src/typst_adapter.rs` (the world and the export pin), `src/bin/measure.rs` (part).
- `tools/` (search, and `acceptance/run.py` in part), `VERIFY.bat`, `Cargo.toml` (head).
- Notes: `journal/08-jobs-and-the-worker.md`, `journal/06-import-doors.md` (faults),
  `docs/PUBAPP_WORKER_RUNTIME_CONTRACT.md` and `docs/PUBAPP_WORKFLOW_JOB_CONTRACT.md` (parts),
  decisions DC-43, DC-107 and DC-108 in `archive/PUBAPP_LEDGERS_FULL_2026-08-31.md`.
- Ledger rows named below, and the saved sweep. Cards: door 5, shape 1 (L107), record O (L76, L77),
  record Q, document G.

This card holds no old code.

Sources legend: [code] read from source; [test] read from a test or its name and message; [note]
read from a comment, a document, a commit message or a ledger row. Where nothing is marked inside a
list, the mark on the list's heading or last line holds for all of it. "Open per the sweep" means
the ledger's own sweep lists the row.

Old words used below, each once: "adapter" is the child program that does one step of a job;
"lease" is one worker's hold on one step for a set time; "claim" is the taking of a lease;
"snapshot" is the sealed copy of an approved document that a job works from; "engine identity" is
the wire's description of Typst's version, the fonts, two program versions and the build.

## L180. Every outside program the old system started

How it was searched [code]: every Rust file at the commit outside `docs/audit`, `archive` and
`spikes`, for a process being started, a library being loaded, or the Windows calls that do
either; then every JavaScript and Python tool. Outside tests and build scripts the Rust code
holds eight start sites: four in the newer system (the import's one, the audit's three) and four
in the older (the browser, the scan reader, the job worker, a measuring program). Build scripts
and tests are listed apart.

Short answer. No started program's version was saved with an author's result. The one place that
kept a version is the PDF audit's receipt, which is outside the document. Opening, saving and
exporting a document started no outside program in either system, apart from the child program of
a job. The outside programs that gave a document part of its content were the newer PDF import's
picture maker (P8-775) and the older scan reader, whose words a person accepted first.

### Newer engine

**1. The picture maker of a PDF import** (`pdftocairo`, from Poppler) [code: pdf_import.rs,
pdf_import/paint.rs].
- Found: the path given with `--graphic-renderer`; with none given, the bare name, so whatever
  the machine's search path held.
- Handed: a file in a fresh temporary folder. It is a PDF of one page that Verity wrote, holding
  only the one graphic. The program is asked for a transparent PNG at 144 dots an inch. Where
  the page would pass 16,000,000 pixels, the density is halved until it does not.
- Came back: a PNG file in the same folder. It was cut to its inked part and stored as a picture
  object in the project, with the source graphic kept beside it.
- It is started once for each graphic that is not a plain filled rectangle or a plain image.
  A document with none of those never starts it.
- Limits: none on time, and none on the output beyond the pixel count asked for.
- Missing: "could not start PDF object preview renderer <path>: <reason>". Failed: "preview
  renderer failed: " and its error text. Nothing painted: "the isolated PDF object painted no
  visible pixels". In each case the import goes on. That graphic is left out, the reason is kept
  with the page as a hold, and the report lists it under the saved project. The import still
  ends with exit 0.
- Another version: never asked. The program's version is not read, not checked and not saved.
  The project keeps the picture's fingerprint and size only. So two machines could give two
  different projects from one PDF, and neither says why [code; the last sentence is a plain
  consequence of the code, not an observed fault].
- Started again: no. Reopening uses the stored picture. The export writes the kept source graphic
  or the stored picture [code: the only starts are in the two import files; card G, L47].
- The macro-made tests such as `a_sheared_image_is_not_kept_as_its_own_bytes` show the hold: they
  require that a graphic with no usable renderer is not imported and that its place says why
  [test].
- **P8-775** (SHOULD FIX, open per the sweep): the owner's direction was that an outside program
  may check an import in the audit and may not make any part of one. The row's words for the
  effect: "what an import holds depends on a program Verity neither ships nor seals". No test
  catches it.

**2. The PDF audit's two readers** (`pdftoppm` and `pdftotext`, from Poppler) [code:
pdf_import/audit.rs]. They check; they make nothing that is kept in a project.
- Found: `pdftoppm` by the required `--renderer` path, `pdftotext` by the optional
  `--text-reader` path. Nothing is searched for.
- Checked before use: each is asked for its version and the first line of its answer must be
  exactly "pdftoppm version 26.07.0" or "pdftotext version 25.07.0". Otherwise the words are
  "<path> must identify itself as <line>."
- Handed: the original PDF, the fresh export, or one-page reference PDFs in a temporary folder;
  a page number; 72 and then 300 dots an inch; fixed settings. Came back: raw pixels, or the
  page's text as UTF-8, on the output stream.
- Any word on the error stream, or a failed exit, refuses that page's answer. No limit on time
  or on output.
- `pdftoppm` missing, failed or of another version: no panic and no stop. The reason goes into each
  page's entry, every page is held, and the audit ends with exit 3 (door card 5, L100).
- `pdftotext` not given, missing or of another version: no page is marked "released". The exit does
  not show it: the exit follows the comparison of drawn pages alone, so it can still be 0. With
  none given: "No text reader was given, so no page's letters were compared. Give one with
  --text-reader."
- The report gives two answers for each page. "Source preserved" says the export draws as the source
  does. "Released" says the page rebuilt from Verity's own objects matches it, letters included.
- Version saved with the result: yes. The report, and the receipt file if one is asked for, hold the
  version line required, the settings, and the fingerprint of each program's file (or the reason
  there is none). A comment says the fingerprint is recorded and not compared
  with a kept one, so the program is taken at its word [code + note].
- **P8-781** (SCOPING, open per the sweep): one warning from either program holds a page, and
  the two are pinned at different versions "because the newer build ships no text reader". No
  test catches it.

### Older system, the server

**3. The browser** [code: pubapp-harness/src/lib.rs]. Only with `--desktop`, the server asks the
Windows command shell to open its own local address in the default browser. Handed: the address.
Nothing comes back and it is not waited for. If it cannot be started: "could not open the browser
(<reason>); use the address above", and the server goes on.

**4. The scan reader** [code: pubapp-harness/src/routes/scan.rs, recognize.ps1].
- What: Windows PowerShell, running a script built into the program, which calls the text
  recogniser that ships with Windows. No OCR program of its own.
- Found: by the bare name `powershell.exe` on the search path. The languages are those of the
  Windows user's profile, so a machine setting chose the reader.
- Handed: the picture's bytes on the input stream, never a file. Came back: one JSON object with
  the picture's size and each line's text, top and height. It gives no confidence, and the reply
  says so with a flag set to false.
- Limits: none on time. The picture is bounded by the server's request limit of 8 MiB
  (8,388,608 bytes); over it is an error. The answer has no limit.
- Missing: "the recognizer could not start: <reason>". No language: "this machine has no
  recognizer for its profile languages". Failed: "the recognizer failed: <reason>". Silent: "the
  recognizer answered nothing (<up to 200 characters of its error text>)". All are refusals and
  nothing is written. The exit number is not looked at.
- Another version: not asked. A comment says an update of Windows can change the answer, and that
  this is why a person accepts the words before they enter the document [note]. The version is not
  saved, and the document does not say its words came from a scan [code].
- The trap: the request holds the document's lock while it waits, with no deadline, so a reader
  that hangs would hold up every other request. The journal chapter on import says this is
  inferred and not run, and that no row holds it [note: journal/06-import-doors.md; lock and
  wait checked in code]. None caught it.
- `proposing_from_a_scan_leaves_nothing_on_disk` holds the no-file rule, on bytes the reader
  refuses [test]. **P8-604** (SHOULD FIX, open per the sweep): the route with a real answer has
  no lasting test. A reviewer drove it once with a stand-in named `powershell.exe` placed on the
  search path, which also shows that the name alone chose the program [note].

### Older system, the job worker

**5. The adapter** [code: pubapp-worker/src/adapter.rs, manifest]. One child process for each job
action. It may be any program the operator names; the one supplied is the worker's own program
started in a second mode.
- Found: by an absolute path in the operator's settings file; a relative path is refused. No
  shell reads the arguments.
- Version: settings of schema 3 and 4 must state a version and the BLAKE3 fingerprint of the
  program. The fingerprint is checked when the settings are read and again before each start;
  a mismatch is "adapter program <path> has digest <a>, not pinned <b>". The stated version is
  only text: nothing asks the program. Schema 2 states neither and nothing is checked.
- Neither the version nor the fingerprint is sent back with the result or kept in the job or its
  files. What is kept is the document engine's identity from the approval [code: the receipt, the
  artifact record and the completion request].
- Handed, limits and failures: L181.

### Older system, two more

**6. Microsoft's WebView2** [code: verity-shell/src/seam.rs, lib.rs]. The older window needs it on
the machine. It is reached through a library and runs as Microsoft's own processes. The version
is read before any window opens and printed; no version is required. Missing: "the WebView2
runtime is not available (<detail>); install the Evergreen runtime from <address> and start
again", exit 1. The message names the download; the program fetches nothing.
It is not one of the eight sites, since Verity's own code starts no process for it.

**7. Windows PowerShell for a memory figure** [code: pubapp-validation/src/bin/measure.rs]. A
measuring program, not the product, asks for its own process's memory. Missing or failed: "not
measurable on this platform".

### Build scripts

- `pubapp-harness/build.rs` asks `git` for the commit and whether the tree is clean. It stamps
  the answer into the program: "<commit>", "<commit>-dirty" or "<commit>-unverified"; with no
  `git`, "unknown". A missing `git` does not stop the build. This stamp then entered every
  approval (L182, L183).
- `pubapp-validation/build.rs` starts nothing. It reads the lock file for Typst's version and
  stops the build if it cannot.
- `verity-*` crates have no build script [code: list of files named build.rs].

### Tests and tools, not product

- Tests start: the test program itself again (crash and process cases), the project's own built
  programs, `cargo`, `git`, the Windows command shell (to make folder links), `/bin/sh` off Windows
  (added 2026-12-10 by cross-check), `taskkill`, and Poppler's `pdftotext` and
  `pdftoppm`. A missing Poppler makes the test panic unless a named environment setting
  acknowledges it [code: `the_exported_pdf_reads_back_as_the_authors_words` and the `poppler`
  helper in acceptance_stage6iib.rs].
- Python and node tools start the server, Chrome (a fixed path, or the one in `PUBAPP_CHROME`),
  `git`, `cargo`, PowerShell, `ffmpeg`, and Poppler's `pdfinfo`, `pdffonts`, `pdfimages`,
  `pdftoppm` and `pdftotext` [code: grep of tools/].
- The acceptance tool takes `pdftotext` only from the folder that holds `pdfinfo`, because two
  Popplers were on one machine's path. Its reference pictures are filed by the version of
  `pdftoppm`, and another version reports that no reference is recorded [code: run.py].

### Looked for and not started

- Ghostscript, ImageMagick, Tesseract and LibreOffice: **not found** in any Rust, Python, node or
  batch file outside the audit and archive folders [code: grep].
- EPUBCheck: the older core builds a request that names the program, its argument and the file's
  fingerprint, for a caller to run. No product code calls it and nothing starts it. The EPUB
  delivery reports the check as unavailable [code: epub.rs, export.rs].
- veraPDF: named by the acceptance tool only to say it is not on the machine [code: run.py].
- Python and node are started by no product program [code: grep].

## L181. What held a job to its folder, its limits, and what a fault left

### Newer engine

**Not found**: the newer engine had no jobs and no worker. Looked: grep of the `verity-*` crates
for job, lease and adapter; the workspace list. The nearest thing is the command-line import and
audit of door card 5, L100.

### Older system

Short answer. Only the worker's own code held a job to its folder. No operating-system limit was
set, and the contract names "sandboxing and resource isolation" as still open [code; note:
docs/PUBAPP_WORKER_RUNTIME_CONTRACT.md, last section].

How the parts fit [code]: the worker runs outside the document's server. It claims one action of a
job, fetches a sealed ZIP of the approved package, checks and unpacks it, and starts one child
process for the action (the "adapter", L180). The supplied adapter builds the output and writes it
below the folder the operator's settings name. That folder is the operator's, and is not in the
live document's package.

**What held the writes** [code: worker source.rs, snapshot_adapter.rs, job_artifacts.rs]
- The output folder and the snapshot folder must be absolute paths.
- The job's identity becomes a folder name. It must be one plain name: no slash, no backslash,
  not "." or "..". The worker also requires its exact form, a fixed start and 32 lowercase
  hexadecimal digits. The approval's name gets the same one-name check.
- Every file name below that is worked out from a fingerprint, never taken from the job: the
  export from its action key, the delivery from its release name.
- Each member of the snapshot ZIP has its path checked before unpacking: no leading slash, no
  backslash, no "..", no characters or device names Windows forbids, no name that repeats another
  in a different case, and no name absent from the sealed list. Every member's size, CRC and
  fingerprint is checked before the first one is written.
- Not checked: whether a folder on the way is a link to somewhere else. No finished path is
  resolved and compared with the output folder.
- These checks are in the supplied adapter. Any other program the operator names is told the
  output folder and is held by nothing. The worker does not look at what it wrote.

**Other places a job's own code wrote** [code]
- A fresh folder in the system's temporary folder, for the ZIP and the snapshot. Off Windows it
  is closed to other users; on Windows no such step is taken.
- If the environment names a picture cache folder, the adapter opens it and clears out files of
  an older kind.
- The older in-server way to run an action (`POST /api/p6/jobs/<id>/run`) writes into the live
  package itself. The supplied worker no longer calls it [code + note].

**What a job could read**
- Handed on the input stream: the approval's name, the state's fingerprint, the engine's
  identity, the job's name and its steps and their states, the worker's name, the try number, the
  action with its key, the name and fingerprint of the source ZIP, and the two folders (completed;
  corrected 2026-12-10 by cross-check). Not handed: the submission key and the lease token (test
  `adapter_input_exposes_action_identity_but_no_control_credentials`).
- The snapshot: one fresh checkpoint, the assets and the approval.
- From the machine: the fonts folder named by the environment, and for a press file the colour
  profiles in Windows' own folders or the one the environment names. A changed font set is
  refused: "this worker's font and engine set differs from the approved engine identity".
- In fact everything else the worker's user can read, since the child keeps the worker's account,
  environment and network. That includes the secret files the settings name. This follows from the
  code; no note says it was tried.

**Limits on a job**

| Limit | Value in code | At the limit |
| --- | --- | --- |
| Running time of one action | 100 ms to 86,400,000 ms (24 h), set per adapter | error |
| The same, older settings | 900,000 ms (15 min), fixed | error |
| Lease | 1,000 to 300,000 ms, asked by the worker | outside the range: refused |
| Renewal | every third of the lease, at least 250 ms apart | a failed one ends the child |
| Tries of one action | 3 unless the job says otherwise; no highest value | the job is exhausted |
| Wait between tries | 1,000 ms, doubling, at most 60,000 ms by default | stops at the limit |
| Child's output stream | 1,048,576 bytes | error |
| Child's error stream | 65,536 bytes | error |
| Reply from the server | 8,388,608 bytes; its head 65,536 | error, and it stops the worker |
| Each network read or write | 15,000 ms | error |
| Catching up with a moved job | 8 in a row | error |
| Wait for a composition | 60 s | error |
| Actions at once | 1 to 64 per worker; 1 in older settings | outside the range: refused |
| Wait between scans | 10 to 60,000 ms | outside the range: refused |
| Priority | 0 to 9 | refused |
| List inside the snapshot ZIP | 8,388,608 bytes | error |
| Size of the output file, of memory, of disk | none | - |

Sources: [code: worker manifest.rs, adapter.rs, transport.rs, runtime.rs, source.rs; server
job_store.rs, jobs.rs, coordinator.rs]. Test of the lease ends:
`manifest_uses_the_shared_job_lease_bounds`; of the rest of the settings:
`schema_three_security_migrates_and_schema_four_adds_runtime_budgets`.

What happened at the main ones [code]:
- **Time.** The child is ended and the action fails with "adapter exceeded its configured <n>
  millisecond runtime limit". Test: `process_executor_kills_an_adapter_at_its_runtime_limit`.
- **Output.** "adapter output exceeds the <n>-byte limit"; the action fails.
- **A lease that ran out.** Nothing happens by itself. The next claim of that action takes it over
  as a new try. If the last allowed try had been used, that claim records instead "lease expired
  after the final allowed attempt" and the job is exhausted. Tests:
  `an_expired_lease_is_reclaimed_and_old_credentials_are_refused`,
  `an_expired_final_lease_records_timeout_and_exhausts_atomically`.
- **Renewal adds up.** A renewal sets the end to the later of the present end and now, plus one
  whole lease. A lease that has run out cannot be renewed, so in practice it is always the present
  end plus one lease, and nothing caps the total (confirmed and completed; corrected 2026-12-10 by
  cross-check) [code: `heartbeat`, `active_lease`]. The worker renews once before it starts the
  child and then every third of a lease, so each time the end moves ahead by two thirds of a lease
  [arithmetic]. So after a long action whose worker dies, the action stays held for much
  longer than one lease. The adding is held by a test,
  `heartbeat_failure_backoff_reclaim_and_exhaustion_are_durable`: a lease of 100 ms taken at 100
  and renewed at 150 ends at 300. No row and no note was found on the growth.
- **The count of tries.** A number too large to add to is an error. The doubling wait stops at its
  highest value; it does not wrap.

**After a fault: what was left on disk**
- An action that failed, or a panic in the worker that unwound: the temporary folder is removed
  (test `verified_package_extracts_every_member_and_workspace_is_removed`). A worker that was
  ended from outside: the folder stays. No code looks for old ones [code: grep for the folder's
  name start].
- An output file is written whole under another name and then given its own, so a cut leaves no
  half file under the real name. An output finished before its report was lost stays, and the next
  try accepts it if every byte is the same; else "<path> already exists with different bytes".
- **P8-611** (SHOULD FIX; the sweep does not list it): the file was once made under its final name
  first, so a write cut short blocked every later try until someone deleted it by hand. Test:
  `a_job_artifact_cut_off_mid_write_does_not_block_its_retry` (it runs only off Windows).
- The job's history stays whole: one new file for each change, and nothing deletes one (test
  `stale_temps_are_ignored_but_gaps_and_corrupt_history_are_refused`).

**What was reported, and where**
- A failure: the adapter's message, or its exit and its error text, is sent to the server and
  kept in the job's history and state. A panic in the child reaches the worker as a failed exit
  with that text. The worker also prints one line.
- A lost lease: the child is ended and no result is sent. The worker prints it; the job shows
  only the lease.
- A panic in the worker itself: "worker stopped: an execution slot panicked" and exit 1. Nothing is
  sent, so the job learns of it only when the lease runs out.
- A download that fails: the worker returns an error and sends no failure, so the lease stays held
  until it ends and the next claim counts as a new try. No row [code; note: journal/08].
- No browser panel showed jobs (door card 5). A person met a failure only by asking the job's own
  address, its event list or its audit file.

**Faults**
- **P8-652** (SHOULD FIX, open per the sweep): the time limit ends the child but not what the child
  started. The worker then waits with no limit on whatever still holds the child's output. The
  row's own run: a limit of 100 ms, and about two seconds held by a program the child had started.
  The test above caught it on Linux; its Windows form cannot.
- **P8-657** (SHOULD FIX, open per the sweep): when a composition hangs, closing the composer waits
  for its thread with no limit, so a refusal that timed out became a hang. Seen once in fourteen
  runs of the full gate. It showed in `a_composition_refusal_is_a_published_failure_not_a_hang`
  (pubapp-harness `src/coordinator.rs`), which hung instead of failing.
- **P8-551** (the sweep does not list it; "Closed 2026-09-23"): a job could make no press file at
  all. Tests, with two more named in the row:
  `a_press_job_hands_on_the_interactive_press_file_and_its_body_is_refused_as_that_door_refuses`.
- The worker tells a moved job from a real conflict by the wording of the server's sentence. The
  test for it types the sentence by hand, so a change of the server's words would not fail it. No
  row [code; note: journal/08].
- Every change to a job, a renewal included, requires that the open document still equals the
  approval. So one edit by the author stops the job, and a running child is ended at its next
  renewal, though the job works from its own sealed copy [code; note: the contract].

## L182. The clock, the machine, the environment, random sources and the network

How it was searched [code]: every Rust file outside tests, `docs/audit`, `archive` and `spikes`,
for the system clock, environment settings, random sources, process numbers, temporary folders,
the machine's or user's name and sockets; the browser window's JavaScript for the same.

Short answer. In the older system the rule was that no clock reached the document, its saved
history, its fingerprint or an exported book; clock times went into records kept beside it. In the
newer engine the one clock or random source that entered a save is the project identity given to an
imported PDF. The server
never called out to the network. Neither system read the machine's name or the user's name.

### Newer engine

- **Clock.** None of the `verity-*` crates reads a date for a saved or exported thing. The save's
  manifest and the PDF export hold no time [code: search; no date, producer or file identifier is
  written in native/pdf_export.rs].
- **Random source.** A PDF import gives the new project a random identity of 128 bits. It comes
  from Rust's per-process random hash state, mixed with the clock and the process number, by the
  function that also makes the older window's session token [code: pdf_import.rs; mint_token in
  verity-shell/src/lib.rs] (place of the function corrected 2026-12-10 by cross-check). The
  identity is inside every record's seal (card O, L76). So two imports of one PDF on one machine
  never have equal seals. No test was found that compares two imports.
- **A project begun in the window** uses the corpus builder's fixed identity, so there every
  project starts with the same one [code: runner.rs; door card 5, L102].
- **The machine's fonts.** The window, the export and the import use the fonts installed on the
  machine, found through two environment settings (the Windows folder and the user's folder) [code:
  verity-fonts installed.rs]. L140 of the text seam list answers for fonts. Any layout kept with an
  import is sealed with the program's version, Typst's version and each font's fingerprint, so a
  change is noticed [code: native/source_import.rs].
- **An outside program** made pictures in an import, with no version kept (L180, P8-775).
- **A path.** A save with pictures may keep the folder that linked pictures are counted from
  [code: verity-package; card J has linked pictures].
- **The machine's own cache.** The window keeps small pictures in a folder of the user's local
  data, named by picture fingerprint. It is not in a save [code: native/pictures.rs].
- **The network.** None: no `verity-*` crate opens a socket, apart from the older window in
  `verity-shell`, whose server is below [code].

### Older system: what took in the clock

In UTC seconds, unless said [code]:
- an approval ("approved_at"), a delivery's record ("delivered_at"), a review ("reviewed_at"), a
  merge run's start and end, a library file ("saved_at"): all beside the document or outside it;
- a job's history: milliseconds for each submission, claim, renewal, retry and end;
- the list of recent files, in the user's settings;
- the name of the session's working package: process number, clock and a counter;
- the name of the browser's own session report.

Not in: the document, its journal, its checkpoint, its fingerprint. The document crate reads no
date at all [code: search]. A calendar in a document is dates the author typed [note: DC-83].

**DC-43** (owner, 2026-08-07) is the rule: "Drop the wall clock from anything that reaches the
journal". Its reason: the same input must give the same journal, and a timed flush would make the
journal depend on how fast a person moved [note]. A run of steps is cut at 500 records, not at a
time [code].

One timer did reach what an author sees. Two changes of one kind to one thing (a block's whole text,
a frame's bounds or a shape's) became one undo step if under 700 ms apart, by a clock that only runs
forward. Replay of the journal never joined them, so
the number of undo steps could differ after reopening [code: history.rs, service.rs]. Test of the
edge: `the_coalescing_window_is_exclusive_at_its_edge`.

### Older system: dates in exports

- **PDF, for screen and for press alike:** the press standard (PDF/X) asks for dates, so one fixed
  date, 2026-01-01 at midnight UTC, is written in all three places. A comment gives the reason: a
  real clock would make two exports of one document differ [code + note]. Every exported PDF
  therefore states a date that is not its own, and a fixed title, "Verity publication".
- **The PDF's file identifier** is made from a fingerprint of the pages and the colour settings, so
  equal files have equal ones [code].
- **EPUB:** the modified date is the one stored in the publication, never the clock; with none the
  EPUB is refused (P8-565; door card 5). Dates on the files inside the ZIP are fixed. Tests:
  `epub_is_byte_deterministic_and_mimetype_is_first_and_stored`,
  `modified_date_is_a_deterministic_epub_timestamp`.
- **The sealed source ZIP of a job** has fixed dates inside, but it holds the approval file, which
  holds a clock time. So its fingerprint and file name differ for two approvals of one document
  [code; note: tests/reply_transcript_sidecar.rs].

### Older system: random sources, names and the environment

- **Identities.** The browser gives a new block a random identity when the author adds one in the
  writing view. Block identities are in the document, so two authors doing the same steps get
  different fingerprints [code: web/workspaces/write.js; the last step is a consequence]. No other
  random identity was found. Other identities are counted up by the document.
- **The window's session token** is random and kept in memory only (L183).
- **The process number** is in temporary file names and the working package's name only.
- **The build.** The program's source commit, with "-dirty" when the tree was changed, is part of
  the engine identity sent on the wire. It went into every approval, every delivery and every job,
  and from the job into the action key that names its output files [code; note: the transcript test
  names it]. So the same job on the next build had other file names and an approval that no longer
  held (L183).
- **Environment settings that could change a result:** the fonts folder (a font set that fails its
  check stops the start); the colour profile folder, else Windows' own two folders. A press export
  looks for the profile by the fingerprint the document keeps, so a machine without it refuses and
  does not swap another in [code].
- **Settings that only moved files or switched a tool on:** session, settings, library, mirror and
  picture cache folders; the caret editor; the planned refusal of L183; a dump of text for
  fault-finding.
- **Language and time zone:** no product code reads them, apart from the scan reader, which uses
  the Windows user's languages (L180).
- **Order of files in a folder** was a machine fact too: P8-95 below.

### Which code asked the network, and when (older system)

- The **server** listens on the machine's own address, 127.0.0.1, only. It makes one connection, to
  itself, to wake up when closing. A comment says it "never speaks outward" [code + note].
- The **browser window** calls two outside places, and only when the author presses "Fetch, gate,
  admit" for a font family: GitHub's public listing of the Google Fonts folder, then each font and
  licence file it lists. The files go to the server, which checks them before letting them in
  [code: engine.js, panels/fonts.js]. A plain link to the Google Fonts site opens on a click.
- The **worker** talks to the server its settings name, at each scan, claim, renewal and report. An
  address that is not the machine's own must use HTTPS; redirects are refused so that the token
  cannot be sent elsewhere [code: endpoint.rs, https.rs]. HTTPS exists on Windows only.
- Building needs no network: the build settings are offline [note: Cargo.toml].
- WebView2's own traffic: **not found** in the code or notes; it is Microsoft's program.
- The family history prototype reads one local file of its own [code].

### The test of six changed environments

`the_digest_is_the_same_under_a_perturbed_environment` (pubapp-validation `tests/determinism.rs`)
[test]. It starts a fresh process for each, with one change, and asks for the same layout
fingerprint:
1. time zone UTC;
2. time zone Pacific/Kiritimati;
3. German language settings, whose decimal mark is a comma;
4. the plain "C" language settings;
5. one thread, by two settings that nothing read when it was written;
6. another working folder.
Each is run on both ways the program wrote Typst source, so twelve changed runs and two plain ones
[arithmetic]. It does not change the clock's value, the fonts, the machine or the user. It checks
the layout fingerprint of one prepared story, not an exported file. The gate runs it in the debug
and the release build.

What else held this in the older system [test]:
- `layout_cannot_read_the_clock`: reads the source to see that Typst, when it asks for today's
  date, is told there is none.
- `three_separate_processes_agree` and `three_separate_processes_agree_on_the_two_pass_chain`;
  `fresh_processes_report_the_same_canonical_state_hash`.
- `no_hash_ordered_collection_is_walked_in_composition` (shape card 1).
- `the_export_is_byte_reproducible_across_processes_not_only_within_one`: compares an exported page
  with a fingerprint written down earlier. Its comment gives the trap: a date read once at start is
  the same twice in one process, so a test that exports twice in one run cannot see it.
- `the_union_pdf_is_deterministic_and_carries_every_page`,
  `a_complete_publication_exports_one_deterministic_epub_and_bound_manifest` and
  `a_portable_source_package_is_deterministic_and_reopens_without_history`.
- A job on three hosted machines (Windows x64, Linux x64, Linux ARM64) exists and is started by
  hand only; no verdict is in the tree (P8-292, open per the sweep; shape card 1, L107).

In the newer engine no test with a changed environment or a changed clock was found (searched test
names and sources of `verity-*`). Two tests do compare two processes (corrected 2026-12-10 by
cross-check; the first version said none did): each saves in one and opens in a fresh one.
`publication_preserves_magazine_and_long_paragraph_positions` compares the place of every letter in
the window and in the PDF; `publication_round_trip_keeps_three_sources_and_the_selected_unit`
compares one chosen letter. Neither compares a file's bytes [test; package card 3, L199]. The PDF
audit exports twice, before and after a save, and reports whether the two files are the same [code:
audit.rs].

### Faults: a result that differed between runs or machines

Rows the sweep does not list are given with their closing words.
- **P8-95** (SHOULD FIX, "Closed 2026-08-06"): the check of a saved history read its files in the
  order the disk listed them. Windows lists by name and hid it; other disks would have called a
  sound document damaged. Found by review. The row says
  that a test fails by name when the sort is taken out, and does not give the name.
- **P8-138** and **P8-150** (both SHOULD FIX, closed 2026-08-08 and 2026-08-09): the Typst version
  stamped into fingerprints was read from one lock file of four, so two engines could have given
  equal fingerprints. Never happened. Held by there now being one lock file, and by the build
  stopping when it cannot read the version.
- **P8-59** (SHOULD FIX, "Closed 2026-08-04"): the browser read the engine's identity under a name
  the server never sent, so each saved page design held none, and a change of engine was reported
  as a change made by the author. Test:
  `the_identity_key_the_browser_reads_is_published_by_the_wire`.
- **P8-419** (MUST FIX, "CLOSED 2026-09-11"): a delivery's two files were named by the clock, so a
  retry after a failure made a second delivery. Names now come from the approval. Test:
  `delivery_pair_rolls_back_and_retries_as_one_operation`.
- **P8-135** (SHOULD FIX, "CLOSED 2026-08-07"): the working package was named by the process number
  alone. A reused number met an old package and the program would not start. A clock and then a
  counter were added. Test: `two_sessions_on_the_same_clock_tick_get_distinct_packages`.
- **P8-653** (SHOULD FIX, open per the sweep): a package closed on Windows keeps an empty marker
  file that other systems read as a live writer, so they refuse it. Caught by sixteen tests failing
  on Linux; `no_committed_fixture_holds_a_writer_claim` guards the prepared files only.
- **P8-320** (its row says CLOSED 2026-09-09; the sweep still lists it): the note that pinned the
  expected fingerprint was two versions behind, so a healthy program looked wrong.
- The build stamp in approvals (DC-107) is in L183. A test that records replies first kept the
  action key as it was, and so could pass only at the commit it was taken at [note:
  tests/reply_transcript_sidecar.rs].
- For unequal sums, builds and compilers, see shape card 1, L107.

## L183. Grants, keys, tokens and approvals

### Newer engine

**Not found**: no act in the newer engine needed a key, a token, a role or an approval. Looked:
grep of the `verity-*` sources for approval, grant, permission, credential and token; what came up
is about names, parsing and wording, or the older window's token in `verity-shell`. The nearest
things are two choices on the command line [code]: an import keeps the page groups it found only
with `--accept-dockets`, and an import, an export or an audit never replaces a file that is there.
Both are given by whoever types the command, and neither is recorded as a grant.

### Older system, in short

| What | Who gave it | What it covered | When it ended |
| --- | --- | --- | --- |
| Service credential | the operator, in a file | every job address | at a restart with a new file |
| Submission key | the sender of the job | changes to one job | never |
| Lease token | the server, at a claim | one action of one job | at the lease's end |
| Producer role | the server's own code | starting a job | at once |
| Approval | anyone who could ask | delivery, jobs, approved merge | when its basis moved |
| Review | anyone who could ask | nothing | when the document moved |
| Override | the request itself | one export | with that request |
| Font permission | anyone who could ask | sending or exporting a font | when redeclared |
| Window's session token | the window, at start | every request | when the window closed |
| Planned refusal | the operator, at start | one test refusal | once used |

There were no accounts and no users. Every command in the document, whoever sent it, was taken
alike. A list of seven kinds of authority exists and each command is sorted into one, but a comment
says "Nothing here authorizes anything" [code + note: capability.rs; DC-92]. DC-108 says this is "a
single-operator product until it is not, and it will say so" [note].

So, could a tool give itself one? Every one in the table except the service credential, the planned
refusal and the window's token. The server cannot tell a tool from the window.

### Each one (older system)

**Service credential for jobs** [code: control_auth.rs, routing.rs, worker credential.rs]
- Form: a token of 32 to 512 visible ASCII characters, with an organisation, an environment and a
  service name. All four must agree. The server's file holds only the token's full BLAKE3
  fingerprint.
- It covers every address under the job family, and is checked before anything else. Missing or
  wrong: 401, "job control requires a valid service credential". Right token, wrong place: 403,
  "the valid service credential is outside this organization or environment scope".
- No end date. The worker reads its token file again for each request, so a new one needs no
  restart; the server reads its file once, at start.
- Not recorded: a job does not say which service acted. It keeps the worker's name, which the
  worker chose.
- **Off unless asked for.** Started without its option, the server lets every job request through.
  **P8-664** (SCOPING, open per the sweep): the contract describes the token as required. The test
  `configured_job_control_auth_gates_the_whole_route_family_and_nothing_else` holds the open
  default in place as well as the closed case.

**Submission key** [code: jobs.rs, job_store.rs]
- Any nonblank text the sender picks; no least length. The job's public name is a short fingerprint
  of it, and the key itself is not stored.
- Needed to claim, renew, fetch the source, report, cancel, read events and take the audit file.
  Wrong: 403, "the submission key does not control this job resource". Not needed to list jobs,
  read one, or run an action the older way (below).

**Lease token** [code: job_store.rs]
- Made by the server at a claim; needed to renew, fetch the source, complete or fail that action.
  It ends with the lease (L181). It is written in the job's history file inside the package.
- It is not random. It is a fingerprint of the job's name, the worker, the action, the try, the
  claim's time and the change number. Most of these are in the public reply about the job.

**Roles** [code: workflow.rs and its parts, jobs.rs]
- Three exist: editor, reviewer, producer. Starting a job needs the producer role. The server takes
  the producer's name from the request and gives that name the role itself, so the check cannot
  fail.
- The editor and reviewer roles guard a review task that only tests use. The server makes an
  approval without it [code: grep].

**Approval of a state and an engine** [code: save.rs, workflow/approval.rs]
- Given by any caller that sends a label: "an approval takes a label: who or what is saying yes".
  The label is free text and nobody is checked.
- Making one composes the whole export first, with blocking checks on and no override, so a
  document that could not be exported cannot be approved.
- It records the label, the time, the document's fingerprint and revision, the whole engine
  identity, each page's fingerprint, the picture list's fingerprint, and the output kind (screen,
  or press with its colour condition). It is one file in the package, written once and never
  changed. No way to withdraw one was found.
- Needed by: a delivery, a job, and a merge that names one. Plain exports need none.
- It ends when its basis moves, never by time. Undoing back to the approved state makes it good
  again. Each door that composes checks twice: before, and against what was really composed. Words,
  each with its code:
  - `approval-document-moved`: "the document moved since <label> was approved: it approved state
    <a> and the document is <b> at r<n>, so nothing was made from it; re-approve the document as it
    is now, revert to the approved state, or retry once an edit in progress has settled" (each
    fingerprint is cut to eight characters and followed by an ellipsis).
  - `approval-engine-moved`: "the approval <label> speaks for the engine that composed it, and the
    engine composing now is another, so nothing was made from it; approve this engine's
    composition".
  - `approval-posture-differs`: "the approval was minted for <a> and this asks for <b>; approve <b>
    and name that approval".
  - Same basis, other pages: a failure of the program's own promise, answered 500.
- A delivery keeps the approval's file name, label and time with its own.

**Review ("sign-off")** [code: portal.rs]. A name, a verdict of three and a note, kept in a file
beside the approval. No act asks for it: a delivery goes out after a "rejected" as well as after a
"signed-off". The reviewer's name is not checked. DC-108: "A record that names a person but
authenticates nobody must not be called a sign-off." The code still uses that word [note + code].

**Overrides** [code: export.rs, job_artifacts.rs]
- `allow_blocked`, in the request to the PDF, SVG or EPUB export. It passes over blocking checks of
  layout, of notes, of lost text (PDF, SVG) and of meaning (EPUB). `allow_overprint_white` passes
  over one press rule. A press request may also state its own ink limit, up to 400 percent.
- It lasts for one request. No person is named and nothing is stored in the package. The losses are
  stated with the file: in the SVG's reply, and for a PDF in a header, "export incomplete under
  allow_blocked, <n> disclosure(s): ". The EPUB's reply says nothing; its separate evidence file
  lists the findings.
- It does not pass: a font without permission, a press file that fails its own validity check, or a
  blocking press check. An approval, a delivery, a merge and a job cannot use `allow_blocked`; a
  job that states it is refused when it is sent. A job may state `allow_overprint_white` and the
  ink limit.
- The browser window has no call that sends it for an EPUB (door card 5).

**Font permission** [code: doors.rs, routes/fonts.rs]
- A font from outside the program carries a declaration: what the operator says they hold, and five
  yes-or-no permissions, each "no" unless stated. Sending the font to the browser, and exporting
  its shapes, each ask one of them. Refused: 403, with "permission to export outlines of <family>
  has not been established ...".
- The declaration is a file beside the fonts. A request can write or replace it, for any folder it
  names, so the caller who wants the permission can state it. A changed declaration takes effect
  when the program next loads its fonts.

**The window's session token** [code: verity-shell lib.rs, http/mod.rs]
- Made at random at each start, handed once to the window in the first address, then held as a
  cookie that scripts cannot read. Without it: 403, "this server answers only a session that holds
  its cookie". The server started on its own has none, and then answers any program on the machine.
- A comment names its known gap: a cookie ignores the port, so another page on the same machine
  address could receive it if the window were led there; the window does not leave its own address.
- Apart from tokens, every request must name this server as its host (else 421), and a change sent
  by a page of another site is refused.

**The planned refusal** [code: routing.rs]. A setting at start lets a test ask that the next change
be refused, once. Without it: "the refusal seam is not enabled; set PUBAPP_REFUSAL_SEAM to enable
it (`DC-69`)". It grants nothing; it can only refuse.

### Faults: an act that ran without a grant, or on a stale one

- **Every build ended every approval, against a ruling.** The engine identity in an approval holds
  the program's source commit (L180, L182), and the check compares the whole. So any new build made
  all approvals stale with the engine unchanged, while two different changed trees, both stamped
  "-dirty" on one commit, compared equal. DC-107, decided 2026-08-19, said an approval "speaks for
  an engine, not for a commit" and that the stamp should be kept but not checked. At this commit
  the stamp is still checked [code: verified_approval, identity_json; note: DC-107]. No ledger row
  was found (searched for the stamp's name and for approvals gone stale), and no test fails on it.
  This adds to card O, which at first gave DC-107's words and the check, but not the stamp.
  The same comparison also takes in, for each font, what its licence is and the five permissions
  declared for it, so a changed font declaration ends approvals too, once the program has loaded
  its fonts again (added, corrected 2026-12-10 by cross-check) [code: `identity_json`].
- **An older way to run a job's action needs no key and no token.** `POST /api/p6/jobs/<id>/run`
  asks only for the action's key, the worker's name and the try number, all shown in the public
  reply about the job. While a lease is live, anyone who can reach the server can make the action
  write its output or its delivery into the live package. The service credential, if set, still
  stands in front. A note beside it calls it a route kept for older clients. No row; none caught it
  [code; note: journal/08].
  - Confirmed by reading the whole of it (corrected 2026-12-10 by cross-check) [code:
    `p6_job_run`, `execution_lease`]. What it does check: that the named lease is the live one,
    before the work and again before a write; that the approval still fits the open document, before
    and after. It does not change the job's state: only a report with the key and the token does.
    Validate and compose write nothing. Tests use the route without either secret and take that as
    right, for example `complete_lifecycle_acceptance_fixture_reopens_and_delivers_one_snapshot`.
- **A lease token can be worked out** by a holder of the submission key from what the server shows.
  The journal chapter marks this as inferred and not run. No row; none caught it [code + note].
- **P8-351** (SHOULD FIX; its text tells of the repair, the sweep still lists it): an approval took
  its page fingerprints before a merge put a row of data in the document, and its document
  fingerprint after. The record was true of no document. All facts now come from one reading.
- **P8-642** (SHOULD FIX, "Closed 2026-10-04"): an edit that landed during a delivery was reported
  as a failure of the program's promise, not as the document having moved. Test:
  `an_edit_landing_mid_delivery_is_refused_as_the_document_moving_and_not_as_determinism`.
- **P8-550** (SHOULD FIX, "Closed 2026-09-23"): an approval did not say whether it was for screen
  or press, so a press delivery was refused as a failed promise. Test:
  `a_delivery_of_another_posture_than_approved_refuses_by_name_and_not_as_determinism`.
- **P8-208** (SHOULD FIX; the sweep does not list it): a check called "blocking" blocked nothing.
  The window showed it in red and the export never asked.
- **P8-490** (MUST FIX, "CLOSED 2026-09-19"): a story longer than its frames was exported with the
  last pages missing and a plain success; the approval and delivery used the same build. Its case:
  500 pages out of 503. Test:
  `an_export_that_cannot_place_the_whole_story_is_refused_and_names_the_loss`.
- **P8-575** (MUST FIX, "CLOSED 2026-11-12"): the same for a story in one frame.
- **P8-258** (SHOULD FIX, "Closed 2026-08-15"): four font permissions were published and nothing
  asked them; fonts were sent whatever they said. Test:
  `a_face_admitted_without_may_serve_bytes_is_refused_by_the_font_door`.
- **P8-280** (SHOULD FIX, "Closed 2026-08-16"): one font admitted twice with different permissions
  got whichever was read first. Now refused.
- **P8-700** (SHOULD FIX, open per the sweep): the font ways in write and remove under any folder
  the request names.
- The approvals page compares only the document's state, so it can say "approved" where the
  delivery would refuse for the engine [code: portal.rs; note: DC-107]. No row found.
