# Lesson card, script 3: what a run left in the record

Date: 2026-12-10

Repository: C:\Users\John\Desktop\Projects\verity-design, main line, commit
a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9.

## What I read

- `pubapp-harness/src/routes/`: `assets.rs` (every import door, derive), `scan.rs`, `merge.rs`
  (whole, less its barrier code), `save.rs` (approvals, deliveries, undo), `portal.rs`,
  `package.rs`, `jobs.rs` (submission, reads, currency check), `job_artifacts.rs`.
- `pubapp-harness/src/`: `job_store.rs`, `snapshot_adapter.rs`, `gesture_routes.rs` (asset edits),
  `derivatives.rs` (recipe and stack), `http/routing.rs` (the merge gate, route classes),
  `coordinator.rs` (wait limit), `core/mod.rs` (open report), `app.rs` (request limits).
- `pubapp-import/src/`: `lib.rs`, `adapter.rs` (head), `idml/apply.rs`, `docx.rs` (apply), `zip.rs`,
  `csv.rs` (bounds), `fountain.rs` (bound), `loss.rs` (complete), `pdf.rs` and `pdf/objects.rs`,
  `pdf/content.rs`, `pdf/images.rs` (bounds, streams, forms), `ocr.rs` (story name, id).
- `pubapp-doc/src/`: `asset.rs`, `asset_edits.rs`, `package.rs` (manifest fields),
  `persistence/asset_doors.rs`, `persistence/source_package.rs`, `persistence/mod.rs` (policy,
  mirror, transactions, withdraw), `persistence/layout.rs` (copy, file lists), `workflow.rs`,
  `workflow/job.rs`, `workflow/approval.rs`, `apparatus/generated_list.rs`, `history.rs` (budget),
  `template/applied.rs`, `placement.rs` (sizing basis), `command/commands/` (eight commands).
- `pubapp-worker/src/adapter.rs`, `manifest.rs`, `runtime.rs` (limits; the adapter run whole).
- `verity-shell/src/pdf_import.rs`, `pdf_import/paint.rs` (grep), `native/new_engine.rs` (save);
  `verity-package/src/source_import.rs`, `lib.rs`; `verity-journal/src/journal.rs` (take).
- Tests named below, each found in the tree. `PUBAPP_OPEN_FINDINGS.md` rows named below.
- `docs/audit/exception_register.csv` (rows EX-04 to EX-156 named below) and
  `docs/audit/evidence_ledger.jsonl` (E-0121, E-0141, E-0150, E-0362, E-0374, E-0384, E-0385).
- Cards G, J, K, L, O, P, Q, door 3, door 5; the saved ledger sweep output.

This card holds no old code.

Sources legend: [code] read from source; [test] read from a test; [note] read from a comment, a
ledger row or the audit register. "Audit run" means the 2026 audit executed the case at the older
commit 0cf7ca6; where this card repeats one, it also says what the code holds at this commit.
Ledger status: "open per the sweep" means the saved sweep lists the row. No test named here is
ignored or archived unless the card says so.

Old words, once each: "package" is the older system's save, a folder; "sidecar" is a folder of
records inside that folder but outside the document; "state hash" is the older document's
fingerprint; "loss" is a named, counted thing an import could not carry; "settle" is the repeated
working of a generated list; "marker" (merge) is a small file saying a merge run is in flight;
"composite" is the picture made from a source picture and its stack of edits.

## L184. What was kept of each maker's inputs, and could a reader tell a run's changes?

**Short answer.** No maker kept all four (source fingerprint, options, row, its own version) in
the document. Two older makers kept a full set outside the journal: the merge run and the jobs, in
sidecars. Two kept source and options as state: the asset derive (in the asset manifest) and the
asset edit stack (in the document). The older importers kept nothing. The newer PDF import kept
the source's fingerprint but not its options or its version. From the saved project alone, a
reader could group a run's changes in some cases, by a shared transaction number or a naming
habit, but never read "this run made these" in so many words, except from a merge record.

### Newer engine

- **PDF import** (cards G and L give the evidence part). Kept, in the sealed import part inside the
  package: a BLAKE3 fingerprint of the whole source file; for each page its number in the source;
  for each text placement the source item, the source font names, a fingerprint of the input and
  the layout fonts used, each with its own BLAKE3; for each graphic its address and the seal of
  the shape or picture it became; each embedded font's fingerprint and program [code:
  `SourceImport`, `SourcePage`, `PlacementAdjustment`, `SourceFont`, `PdfGraphicPlacement`].
- **Not kept**: the source's path or name; the options as given (fallback font, accepted dockets,
  one page only, the wrapper folder, the outside picture program); that outside program's version;
  any version of the importer. The structure has six fields and none is for these [code:
  `SourceImport`, `Options`]. Some can be seen by their effect: the pages present and the fonts in
  the text marks [code]. The run's JSON report, with the count of losses, went to standard output
  only [code: `run`].
- **Could a reader tell?** Yes for which pages, frames, shapes and pictures came of the import,
  because the evidence names them by id, and because the import is always the first run in a new
  project: the undo floor is set to the count of its records, so records up to the floor are the
  import's [code: `save_and_reopen`; card L, L67]. No record itself says so (card L).
- **Other makers.** The corpus runner builds a project from a script and keeps no trace of the
  script beside the actions (door card 5). The window's evidence mode keeps nothing of its
  `--script` steps in the save [code: no such field in the manifest, card P, L83]. The newer engine
  has no merge, generated list, design application, edit stack or job: not found [code: grep of
  the `verity-*` sources; card K, L59 and L60].

### Older system, maker by maker

- **IDML, docx, PDF, scan and Fountain imports.** Kept nowhere: the source file's name or
  fingerprint, the options, the reader's version, the list of losses. The losses cross in the
  reply only: "nothing here is persisted" [note: comment on `losses_json`]. An audit run
  looked in every file of the package after an import with one refusal and found neither the
  refusal's text nor the report (E-0384; register EX-10) [note]; the code at this commit still
  writes no report [code: each `..._plan_reply`].
  - What is left is ordinary records plus naming habits [code]: story ids "idml-", "docx-", "pdf-"
    or "scan-" and a number; story names "Imported frame n", "Imported document", "Imported PDF
    text", "Imported page"; colour names "Imported n"; docx figure ids "docx-figure-r" and a
    revision number; Fountain block ids "ftn-", the position, and 8 characters of the text's
    digest. A person could rename or delete any of these.
  - All but Fountain share one transaction number across their records (card L, L64), so the
    journal shows one group; docx and PDF leave a second group for overflow pages, with nothing
    to tie the two. Fountain leaves one undo item for each command, with no group [code; card door
    5, L101].
  - A stand-in font was written into the story as if chosen; neither the font asked for nor the
    set it was chosen from was kept (EX-30) [note + code: `substitute_face` feeds the reply only].
  - The page count of the overflow came from a measurement by the engine; no record says so
    (EX-04) [note; code: `append_import_flow` sends plain add-page and add-frame commands].
  - A picture brought in by docx was recorded with no origin, like an upload [code].
- **A versioned evidence report for imports was written and not used.** `pubapp-import/src/
  adapter.rs` defines a report with a schema number, a profile name ("docx-flow-v1",
  "jats-article-v1") and a map from source element to block. Only `pubapp-import` itself names it;
  no door calls it [code: grep of `adapter::` in all `pubapp-*` sources; note: P8-603, open per
  the sweep, calls it dormant].
- **CSV dataset load.** The exact text judged is the file kept, at `data/dataset.csv`. The reply
  gives its digest; no name, date or earlier version is kept, and a new load replaces it [code].
- **CSV merge run.** The fullest record. One JSON file for each finished run in `merge/` [code]:
  the run number; the dataset's digest; its column names; the count of bound blocks; start and
  finish times; the whole engine identity; the state hash the run started from; the approval
  named, if any; whether the document was restored; whether the marker was cleared; and for each
  row its number, all its values, the design variant used, the page count, the state hash it
  composed from, the PDF's file name, digest and size, or the refusal. So a reader could tell which
  row made which PDF, from which document state and which dataset bytes.
  - In the journal the same run is only a group of text and picture commands for each row and the
    matching withdrawals, with no mark [code; card L].
  - If the dataset was replaced later, the record still holds the digest and every row's values,
    not the old file [code].
- **Generated lists.** The instruction is kept on the section, in the document: sources,
  destination, selector (card K, L59 item 7). The written rows carry no stamp of the state, the
  page map or the engine they were built from: "nothing persisted marks a block as a generated
  list" and the "built-from stamp" was deferred [note: P8-310, open per the sweep]. A reader can
  find which block is a list's destination through the section, not whether its rows are current
  [code: `MaterialiseGeneratedList` carries text and a column pin only].
- **Design application.** Kept on the story, in the document: the design's id and a copy of the
  measure it was laid out against, which names the engine and the revision, or "none" when the
  design was a draft [code: `AppliedTemplate`, `CapturedMeasure`, `SizingBasis`]. The id may name a
  design since deleted, on purpose [note: its comment]. The records are a group under one
  transaction number when geometry goes with it (door card 3, L95).
- **Asset derive** (crop, quarter turn, flip to a new asset). Kept in the asset manifest, a ninth
  field: the source asset's id and the recipe, in one fixed spelling with four decimals [code:
  `AssetRecord`, `AssetRecipe`, `package.rs`]. No engine version and no journal record: "a MANIFEST
  fact" [note: its comment]. If two recipes give the same bytes, the first one recorded stands
  [code: `mark_derived`].
- **Asset edit stack.** The ordered list of edits is document state, keyed by the source asset,
  journaled and in the state hash. The composite is an ordinary asset: its manifest record does
  not say it is a composite, of what, or by which code version. The link is found by working the
  stack again and matching the digest [code: `p6_asset_edits_reply`, `apply_asset_edits`].
- **Jobs.** Each job's files in `jobs/` keep: the approval's file name; the producer; the job's
  definition with its variables; the approved state hash and engine identity; the source package's
  file name, digest and size; the retry policy; each attempt, worker, lease and receipt with the
  output's digest [code: `JobResource`]. Each export record repeats the approval's digest, the
  state hash, the engine identity and the output's digest and size [code: `store_job_artifact`].
  The worker's own version is not a field [code]. A job changes no document (door card 5).

**Could a reader tell, from the older package alone?** By maker [code]: a merge, yes, from its
record. A design, yes for the result, not for who or when. A derived asset, yes, source and
recipe. A composite, only by working it again. An import, only by the naming habits and the shared
transaction number in the journal and its archive; never from what file. A generated list, the
instruction but not the run.

## L185. The records kept beside the document

**Short answer.** The older system kept eight kinds of sidecar folder inside the package folder.
None was covered by the document's state hash or by any seal of the package; most carried the
state hash inside them instead, to say what they spoke for. The document never needed one to open,
show or export. Two acts needed one: a merge needs the file of rows, and a delivery, an approved
merge or a job needs an approval. The history-free copy took the one approval and nothing else.

### What each held (older system) [code unless marked]

All are written by code in `pubapp-harness`, as folders in the package folder. The document
crate's own sources name none of them except the approval inside the history-free copy (searched
`pubapp-doc/src` for each folder name) [code].

1. **`approvals/`**: a label, the time, the state hash, the revision, the page-order digest, the
   engine, the asset manifest's digest, the page count, a digest for each page and composite, and
   the output posture. Written once, never replaced. No digest of itself.
2. **`reviews/`**: the approval judged, the reviewer, one of three verdicts ("signed-off",
   "changes-requested", "rejected"), notes, the approval's state hash, the time. Written once.
3. **`deliveries/`**: the PDF and one record: approval file, label, times, state hash, revision,
   engine, posture, page count, the PDF's name, digest and size, and what the brand report said.
   A job's release puts its own pair in a `deliveries/` folder too, under the place the job was
   given for its outputs (see 8).
4. **`data/`**: one file, `dataset.csv`. No record beside it. Replaceable on purpose.
5. **`merge/`**: one JSON record for each run (L184), a PDF for each row, and a marker while a run
   is in flight: the run number, the state hash to come back to, the start time, and the state
   hash and transaction number of the row now worn.
6. **`jobs/`**: one JSON file for each change of a job's state, numbered from 1, never replaced or
   deleted. Reading a job checks the numbers have no gap, that nothing fixed has changed, and that
   each state can follow the last.
7. **`source-packages/`**: the history-free copy made for each job (card Q) and its manifest, named
   by the copy's digest.
8. **`production-artifacts/`**: each job export, its record, and an evidence file for an EPUB. It is
   in the package folder only when the older in-server way ran the action. The supplied worker
   makes the same two folders, this one and `deliveries/`, under the operator's own output folder,
   one set for each job, and not in the package (corrected 2026-12-10 by cross-check; script
   card 2, L181) [code: `execute_snapshot_action`, `store_job_artifact`; note: journal/08].

Not in this list, because they are not such records: the asset manifest and `assets/` (the document
needs them, card J), the small pictures in `thumbs/`, and the retention and rescue files (cards L
and P).

### Did a fingerprint or seal cover them?

- The state hash covers document content only, so none is in it [code; card O, L76]. The commit
  marker covers the checkpoint and the journal, not these [code: `encode_commit_marker`].
- Each points the other way: approval, delivery, merge and job records hold the state hash and the
  engine; a review holds the approval's state hash. The record files themselves have no checksum,
  so an edit to one by hand is not noticed unless it breaks a comparison [code].
- Exceptions [code]: a job holds the digest and size of its source package and of each output, and
  checks them; a job's release is refused if the approval's digest is not the one in the export
  record. A merge record holds the dataset's digest, but nothing compares it later.

### Did they go with the document?

- **Save under a new name, older system: no such act was found.** Searched the `pubapp-*` sources
  and the window's JavaScript for save as, save a copy and duplicate package. "Create" makes a new
  seeded package and "open" takes an existing one [code: `package.rs`]. Nearest: a person copying
  the folder by hand, which takes every sidecar.
- **The mirror** (an operator setting, a second folder kept up to date after each checkpoint)
  copies every file it lacks, the sidecars included, and leaves out only the write claim. It looks
  again only at journal segments and the asset manifest; everything else is copied once and never
  compared [code: `mirror_sync`, `copy_absent_tree`]. Two results follow from that rule, by
  reading: a replaced `dataset.csv` stays at its first version in the mirror, and a merge marker
  copied in mid-run is not removed there. No ledger row and no test for either was found (searched
  the ledger for mirror with dataset, merge or sidecar). The mirror's own tests check the
  document's files: `the_mirror_holds_a_second_recoverable_tree` and five more. One of them holds
  the rule itself: `the_mirror_never_overwrites_what_it_already_holds` (corrected 2026-12-10 by
  cross-check) [test].
- **The history-free copy** (card Q): the one approval file it was asked for. Not reviews, other
  approvals, deliveries, data, merge records or jobs [code: `portable_source_package`]. It can be
  made only with an approval, and only a job submission makes one [code].
- **A fresh session's package** is thrown away at the end, with whatever sidecars it held [code:
  `core/mod.rs`, the scratch folder is removed after another package is opened].

### When one was lost

- Open, show, edit, ordinary export: no effect [code: none of those paths reads a sidecar].
- A lost approval: a delivery, an approved merge or a review is refused with "no approval named"
  and the name. A folder listing simply lacks it. The review portal then reports breaks in words:
  "the delivery ... fulfils approval ..., which this package no longer holds", and the like for a
  merge and a review [code: `portal.rs`]. A job's reads and changes of state still work, since they
  compare the job's own copy of the subject, and the outside worker uses the approval inside the
  snapshot; an action run by the server itself reads the live approval and is refused [code:
  `require_current_subject`, `execute_snapshot_action`, `p6_job_run`].
- A lost dataset: a merge is refused with "no dataset loaded; post CSV to /api/p6/dataset first".
  One edited by hand is judged again at each use; if it no longer reads, that error is given, "not
  repaired" [code + note: `stored_dataset`].
- A lost source package: that job cannot be read for events, changed or run: "job ... source
  package could not be read" and the reason [code: `verify_source_package`].
- A missing job file in the middle: "job sidecar is corrupt" with "is generation N, expected M"
  [code; test `stale_temps_are_ignored_but_gaps_and_corrupt_history_are_refused`].
- A stray file in `jobs/`: every list, read and new submission fails with "the jobs sidecar
  contains unexpected entry" and the path. Audit run: 500 until the file was removed (EX-34,
  E-0374) [note]; the same refusal is in the code at this commit [code: `generation_paths`].
- An approval's number is the count of files in the folder, so a deleted one can make the next
  collide, when the state is the same; it is then refused ("the approval could not be written
  once"), not replaced [code]. The merge numbers by the highest in use instead, after that same
  trap was seen there [code; test `a_run_takes_the_next_ordinal_and_not_the_next_count`].
- An unreadable record is listed as "unreadable", not skipped: approvals, deliveries, merges [code].

### When one was older than the document

- **Approval**: listed with a flag that it no longer matches; a delivery, job or approved merge is
  refused 409 "approval-document-moved" or "approval-engine-moved", and "approval-posture-differs"
  for another output posture [code: `moved_refusal`]. Undoing back to the approved state makes it
  current again, since only the state is compared [code].
- **Review**: shown as stale, never carried forward [code: `portal.rs`].
- **Job**: its export works from a fixed copy, yet every change of its state, cancelling included,
  and its event and audit reads are refused once the open document moves: "job ... cannot change
  lifecycle because its approval is not current" [code: `p6_job_lifecycle_value`]. Audit run:
  after one edit events and cancel gave 409; after undo both gave 200 (EX-33, E-0385) [note]. No
  ledger row was found for it (searched the ledger for EX-33 and for cancel with job).
- **Dataset**: read at the moment of the run, so never out of date as such. If the text names a
  placeholder the file has no column for, the whole run is refused before any row: "the document
  binds ... and the dataset has no such column" [code: `p6_merge`].
- **Merge marker**: at open, if the document is at the marker's base the marker is removed and
  nothing said; otherwise the open reply carries "a merge run did not finish: this package wears a
  dataset row it was composing, and the run was stopped before it could take it back", with a
  one-undo remedy only when the top of the history is that run's own item, else "requires
  inspection". A standing marker also refuses a new merge: "a merge run that did not finish is
  recorded in this package; resolve it before starting another" [code: `interrupted_run`].
  Tests: `a_finished_run_clears_its_marker_and_a_standing_one_is_reported`,
  `a_second_run_is_refused_while_a_marker_still_stands`,
  `the_undo_is_promised_only_for_the_run_s_own_item`,
  `unreadable_marker_evidence_is_reported_rather_than_read_as_absence` [test].
  The old browser window shows this report nowhere: a search of its own JavaScript for the field
  finds nothing [code]; the native open report prints it [code: `core/mod.rs`].

Faults [note unless marked]:
- An edit landing in the middle of a delivery was blamed on the engine: P8-642, not in the sweep,
  "Closed 2026-10-04". Test
  `an_edit_landing_mid_delivery_is_refused_as_the_document_moving_and_not_as_determinism`.
- An approval or delivery record could mix facts from before and after a merge row: P8-351's third
  round. Test
  `a_run_beginning_after_the_snapshot_reaches_neither_the_reply_nor_the_record`.
- A delivery made two files named by the clock, so a failure stranded one and a retry made another:
  P8-419, not in the sweep, "CLOSED 2026-09-11". Test
  `delivery_pair_rolls_back_and_retries_as_one_operation`.
- A delivery still stamps the approval's revision beside the state hash: P8-647, open per the sweep
  [note + code].

### Newer engine

- No approvals, deliveries, jobs, data file or merge folder: not found (grep of `verity-*/src`).
- **Import evidence** is inside the one package file, under its own seal, and the manifest holds
  that seal [code; cards G, L, P]. It goes with every save, Save As included: the save hands it on
  unchanged [code: `new_engine.rs` save, `save_with_import`]. If it is missing or altered the whole
  package is refused at open, "The retained import evidence is invalid or damaged." (card L). When
  the document is newer, each edited shape or picture simply stops being drawn from it (card G).
- **Two files beside the package**: the journal copy and the page diary. They are written anew on
  every save beside the new name; a lost or old one is reported and never stops the open (cards L,
  L66, and P, L83) [code]. No save without history exists (card Q).

## L186. Runs with no limit, faults that followed, and where the author met a fault

**Short answer.** Limits sat mostly on the input of a run (bytes, rows, entries), hardly ever on
the steps it took, the records it made or the memory it used. Only the settle, a job's tries, the
window's script and the template library file had a count of steps. The faults recorded were a lost
Undo after a large import, an import half written by a crash, a checkpoint that grew slower with
the journal, and outside programs with no bound. A failed run was met in the reply, except
for jobs and merges, which also kept a record. No part result was marked in the document.

### Limits that existed, and what happened at each (older system unless said)

| Run | Limit | At the limit |
|---|---|---|
| Any request to the server | body of 8 MiB | error |
| IDML and docx file, expanded | 4,096 entries; 32 MiB each, 128 MiB in all; 1,000:1 | error |
| Fountain file | 2 MiB | error |
| CSV dataset | 2 MiB and 500 rows | error, nothing cut |
| PDF page tree | 32 levels | stopped at the limit, as a loss |
| PDF image and profile | 16,384 pixels a side; 128 MiB; profile 8 MiB | see below |
| Generated list settle | 5 passes | stopped at the limit, last pass kept (card K) |
| Asset edit stack | 32 edits | error |
| Job | tries as the job states, 3 by default; a lease of 1,000 to 300,000 ms | see below |
| Worker's outside adapter | 100 ms to 24 hours, always stated (note); output 1 MiB | see below |
| Template library file (window) | 100 templates | error |
| One composition wait | 60 seconds | error |
| Records held in memory by one group | 500 | written early, group stays open |
| One journal record; one checkpoint | 8 MiB; 64 MiB | error, save Failed (card L) |
| Newer window script | 16 steps | error (door card 5) |
| Newer evidence, record, image | 64 MiB each; all pictures 512 MiB | error |

Notes on the table [code unless marked]:
- An image packed past its bound is an error for that image only: "the image is larger than what
  is handed over". The newer import then has the outside program picture it, or holds it with the
  reason, and goes on. A profile past its bound is read as no profile.
- A job action that fails on its last try makes the whole job "exhausted". An expired lease on
  the last try is recorded as a timeout and exhausts the job at once [test
  `an_expired_final_lease_records_timeout_and_exhausts_atomically`]. The count of tries is any
  32-bit number from 1.
- The time limit must be stated in the present form of the worker's settings. The 15 minutes are a
  fixed value for the two older forms, not a default (corrected 2026-12-10 by cross-check) [code:
  `parse_adapter`; script card 2, L181].
- The adapter is killed at its limit, "adapter exceeded its configured ... millisecond runtime
  limit", and that counts as a failed try. Output past 1 MiB, or error text past 64 KiB, is also a
  failed try: "adapter output exceeds the ...-byte limit".
- The newer engine's words: "The package ... exceeds the supported size."
- The 100-template limit came of a fault: the loop had no end set and a large file pushed out the
  person's whole undo history (P8-81, "Closed 2026-08-05") [note].

### Runs with no limit

- **Every importer, older system**: no limit on the pages, frames, blocks or records one import
  makes. The number follows from the file. The overflow step adds one page and one frame for each
  page the engine counted, with no ceiling [code: `append_import_flow`; a grep of every limit
  constant in the `pubapp-*` sources].
- **PDF text and object streams, older and newer** (one reader serves both): an ordinary compressed
  stream is expanded with no limit on its size; images and profiles alone are bounded [code:
  `decode_stream`]. The audit filed it too (E-0141) [note]. No fault from a real file was found,
  and no test reaches a size limit (searched the import tests for inflate, bomb and expanded: the
  one hit, `a_flate_stream_inflates`, is a plain success).
- **The newer PDF import**: no limit on the file's size, pages, actions or time. It stops at the
  save if one part is over its size [code: `import`]. It starts an outside picture program once
  for each graphic that needs it and waits with no time limit [code: `paint.rs`].
- **The merge run**: 500 rows, but no limit on the total size of the PDFs, its time or the records.
  Each row writes one group and its withdrawal. No way to stop a run part way was found (searched
  `merge.rs` and the route table for cancel and stop) [code].
- **Jobs**: no limit on the actions in one definition, past the 8 MiB body [code]. Dependencies may
  not form a loop: refused. Nothing ever deletes a job's state files, source packages or outputs,
  and each lease renewal adds one more file, all read again at each load [code: `job_store.rs`,
  no delete outside its tests].
- **The scan recogniser**: an outside program, waited for with no time limit [code: `recognize`].
- **The newer journal**: no limit on records short of the 64-bit counter (card L, L65).

### Faults that followed

- **A large import took away its own Undo.** Audit run: after a 700-paragraph docx import, undo was
  refused with "nothing to undo"; 300 paragraphs undid well (EX-156). The trap: the undo store's
  byte budget dropped the oldest items, the session's 208 starting items among them, while the
  floor below which undo is refused stayed fixed at 208 [note]. The code at this commit still
  holds that fixed floor and that budget (500 items, 768 KiB) [code: `p6_undo_reply`,
  `truncate`]. No ledger row (searched for EX-156 and the words); none caught it.
- **A crash part way through a large import leaves part of it saved.** Past 500 records the group
  is written early while still open, so a crash after that keeps a durable part import (EX-69,
  E-0141) [note + code: `max_gesture_records`]. On reopening, those records form one undo item
  under one transaction number [test
  `explicit_prefix_and_size_spill_reopen_as_the_same_logical_group`]. Under 500 records, a crash
  loses the import whole [note: the policy's comment].
- **A crash in the middle of a merge** leaves a row in the saved document. "Nothing can close that
  window"; the marker was added so that it is said (L185) [note; test
  `a_row_is_durable_from_the_moment_its_item_closes`].
- **The journal grew and slowed the checkpoint** (P8-173, not in the sweep, "Closed 2026-08-10"):
  old journal segments are kept for ever by decision, and each checkpoint read all of them again.
  The repair reads each once. The archive itself still grows with no limit [note]. Test
  `a_long_lived_document_keeps_the_payloads_of_segments_archived_after_the_first_checkpoint`.
- **A run with no end**: a program started by an adapter outlives the kill and holds the worker's
  slot as long as it runs (P8-652, open per the sweep). Found when the test
  `process_executor_kills_an_adapter_at_its_runtime_limit` failed on Linux; its Windows arm does
  not reach the fault [note]. No endless settle: a list that fed on its own rows stopped at 5
  (P8-456, not in the sweep, "CLOSED 2026-09-17"; test
  `linking_a_generated_list_as_the_caption_of_a_figure_it_gathers_is_refused`) [note].
- **Memory**: an export held every page three times over, 1.3 to 1.7 GB above the floor for 500
  pages (P8-492, not in the sweep) [note]. No fault for an import's memory was found (searched the
  ledger for import with memory, size and limit).
- **One bad page ended a whole run, newer engine**: P8-776, open per the sweep (door card 5).

### Where the author met a fault

| Run | Reply only | A stored record | In the document |
|---|---|---|---|
| Older imports | yes: losses, and a flag "complete" | no | no |
| Merge | yes | yes, if the run finished; else the marker | no |
| Job | yes | yes: failed, retried, exhausted, with words | no |
| Generated list settle | returned to its caller | no | no |
| Asset derive, edit stack | yes | no | no |
| Newer PDF import | printed report or error | text left out, by page, in the evidence | no |

- Older save failures are separate: they set the save state, which the window shows until cleared
  (card P) [code: `save_json`].
- A merge that ends early because a row could not be taken back writes no record: the early
  return comes before the record is written. The reply names the row, the marker stays, and the PDFs
  already made stay unlisted [code: `p6_merge`; test for the marker:
  `a_run_that_could_not_restore_keeps_its_marker`].
- A merge whose base is not restored does write its record, with "restored" false, and answers 500
  "the run did not restore the document; the record and the journal hold the evidence" [code].
- The newer import fails before its save, so a failed run leaves no package; the one exception by
  its order of steps is a failure in the check after the save, which leaves the new file in place
  [code: `save_and_reopen`].

**Was a part result marked anywhere but the reply?** For the older imports, no. P8-602 (not in the
sweep, "CLOSED 2026-10-03 by this commit, reply half only") gave the reply a flag and the refusal's
words; the part that landed stays, as one undo item, and nothing in the package says it is a part
[note + code]. Audit run: nothing in any file, before or after a reopen, and the reopened document
held an empty story (E-0384) [note]. A docx import goes on to bring in pictures after its text
was refused [note: P8-602; code]. The IDML import alone removes what a refused frame had made
before going on [code: `abandon_frame`]. A refused merge row is marked in the merge record; a job's
part result, in its state files. Tests: `a_partial_import_says_it_is_partial`,
`a_refused_block_makes_the_apply_partial_and_says_where`,
`an_ocr_partial_acceptance_says_it_is_partial`, `a_partial_idml_import_says_it_is_partial`,
`a_flow_a_merge_run_stopped_is_a_loss_and_the_import_is_not_complete` [test].

## L187. Running a maker again over its own earlier result

**Short answer.** Four of the older makers treated a second run on the same inputs as no change: a
settle, a design, a stack of edits, and (in the manifest) a derive. Jobs and deliveries found
their first result again by a key. Imports and merges never did: an import always added a second
copy, and a merge always made a new run. In the newer engine only a new file could be made.

### How "no change" was judged, older system

Each command had its own question, "would this leave the document as it is?", asked before the
change. A yes was accepted and answered "no-op": no revision, no journal record, no undo item
[code: `record_outcome`, `Rules`; tests `an_accepted_no_op_does_not_advance_the_revision`,
`an_accepted_no_op_writes_no_journal_record`, `an_accepted_no_op_records_no_history`].
`every_declared_no_op_leaves_the_state_hash_unchanged` runs 20 of them, among them applying a
design, replacing a picture and setting a block's text [test]. Before P8-48 it ran 7 of 20 while
claiming all [note]. Commands that add a thing (page, frame, story, block, colour) have no such
question, so an importer's second run could not meet one [code].

### Maker by maker, older system

1. **Settle of a generated list: no change.** The rows are worked again and written; the write that
   changes nothing is itself the stop. Result "settled" with 0 attempts, same state hash [test
   `settling_a_current_list_is_free`, in `pubapp-doc/tests/apparatus.rs`]. The empty group makes no
   undo item, but a transaction number is used up [code: `settle_list`; arithmetic is the counter's
   plain add, door card 3]. What breaks a second run: P8-712 (a mark placed in the list makes it
   refuse) and P8-713 (a figure placed in it leaves a stray block of old rows), both open per the
   sweep (card K).
2. **A design applied twice: no change.** Judged on six things: the type settings, the design's
   id, the measure it names, the theme if it has one, and every figure's size and basis [code:
   `apply_template.rs`]. Test `the_apply_preview_answers_what_the_apply_does_and_writes_nothing`:
   the second apply is accepted as a no-op. `a_refused_resize_after_a_no_op_apply_undoes_nothing`
   covers a first half that changes nothing [test]. If the design had changed under the same id,
   the second run is a real change [code].
3. **A stack of edits worked again: no change to the document.** Same bytes, so the same asset, and
   the same stack; no record, no undo item [code: `apply_asset_edits`; tests
   `an_identical_asset_edit_failure_never_undoes_an_unrelated_action`,
   `an_unused_asset_composite_only_counts_its_resource_manifest_boundary`]. The picture work is
   done again in full each time [code]. Faults and traps:
   - A failed second run once undid some other action of the person's, because the old door made
     up for a failure with an ordinary undo (EX-23) [note]. The first test above holds the repair.
   - The worn composite is found by working the old stack again and matching bytes. A change in
     the arithmetic would find nothing, and the figures would stay on the old picture while the
     reply said 0 rebound. So the old rounding was kept on purpose. Tests
     `the_crop_window_is_the_one_that_cut_the_composites_already_on_disk`,
     `a_composite_cut_before_the_arithmetic_moved_is_still_rebound`,
     `a_composite_cut_before_the_arithmetic_moved_survives_a_save_and_reopen` [test + note].
4. **Derive again: the same asset id.** Same recipe and source give the same bytes, "so
   re-deriving is a lookup" [note]. No document record or undo step, but a derive never had one.
   The manifest file is written again, unchanged [code: `import_derived_bytes`]. The lookup itself
   is held by `importing_the_same_bytes_twice_returns_one_id` [test]; no test runs the derive door
   twice (searched the tests for derive). A fault in the recipe: a crop just above the smallest
   width was written as one just below it, and the document no longer opened; now it is rounded
   before it is judged [note: comment on `AssetRecipe`; no ledger row named there].
5. **Importing one file twice: always a second copy.** Nothing compares the file with an earlier
   import, and none of the five doors warns [code].
   - IDML: pages at the end, new story ids. P8-195: the second run once refused every text frame
     ("frame 0: story idml-0 already exists"; 7 replicated, 6 refused), because ids were numbered
     from the file's own order. "Closed 2026-08-16"; test
     `a_second_import_mints_story_ids_the_document_does_not_already_hold`, which asserts two
     stories and not only that none was refused [note + test]. Door card 5 had no test name.
   - IDML, still in the code by reading: a spot colour of a name the document holds is refused, so
     on a second run of a file with a spot, that colour, its tints and every panel painted with
     them are refused ("its named swatch was not minted") and "complete" is false [code:
     `apply_plan`, `declared_colour_is_legal`]. Other colours are made twice. No ledger row was
     found, and no test imports a spot twice (searched both for spot). Nearest tests:
     `a_second_spot_claiming_one_name_is_refused_rather_than_renamed` (the rule) and
     `two_spots_spelling_one_plate_refuse_the_later_one_rather_than_renaming_it` (one file).
   - docx, PDF, scan: the new page goes in at the very front, so each run pushes all earlier pages
     back [code: the place given is 0]. Ids are taken from what the document holds, P8-195's lesson.
     No test of a second run for these was found (searched for second, twice, again).
   - Audit run: the same docx into a fresh document twice gave the same state hash and the same 500
     records. After undoing it twice and importing again the hash differed, since page, frame and
     figure numbers never go back (pages 25 to 57; figure names hold the revision) (E-0362) [note].
   - Fountain: styles already held are left alone; every block is added again at the end, each its
     own undo step [code]. A list whose missing destination had the same id once stopped a second
     run half way; now the id steps past it [note: comment; test
     `a_fountain_import_lands_whole_past_a_dormant_lists_missing_destination`].
6. **Loading the dataset again**: the file is replaced, same digest, no record [code].
7. **A merge run again: always a new run.** It takes the next number, makes every PDF again and
   writes a new record; nothing compares the dataset or state with the last run [code]. The
   document's hash comes back the same, but the revision and journal grow: an audit run of two rows
   moved the revision by 4 and wrote 4 records (E-0121) [note]. A row whose values are already worn
   makes no item [test `a_row_that_changed_nothing_walks_nothing_back`]. Faults:
   - P8-352: with typing still open, the walk-back undid nothing, so every later row's PDF held row
     0's values. P8-351: the walk-back could undo someone else's edit. Both rows say CLOSED; the
     sweep still lists both as open, with a closure signal. Tests
     `every_merged_row_composes_its_own_row_and_not_the_row_before_it`,
     `a_merge_settles_the_typing_burst_it_finds_open_and_leaves_the_typing_alone`,
     `the_walk_back_refuses_an_item_that_is_not_the_runs_own` [note + test].
   - After a run, Redo writes the last row into the document and the person's own redo is gone
     (EX-31, audit run) [note]. The walk-back at this commit still leaves its item on the redo
     stack and the merge code does not drop it [code: `withdraw`, `reverse_row_item`]. No ledger
     row; none caught it.
   - P8-768 (open per the sweep): after a checkpoint and reopen, Undo can show a withdrawn step.
     The row is about any withdrawn group; a merge row is one by construction [note + code]. Test
     `p8_768_withdrawal_after_an_automatic_checkpoint_does_not_expose_the_withdrawn_step`: ignored,
     fails by design.
   - A figure the run was not told to change is changed too if it wears the same picture as a bound
     one (EX-118) [note + code: the command acts by asset; the run checks bound figures only].
8. **A job submitted again** with the same key: the first job is found and returned, nothing
   written [code; test `submission_replay_returns_the_current_completed_generation`]. With anything
   different it is refused: "submission identity already names a different job resource". Trap: an
   edit and its undo give the same state but a new revision, the copy for the job is named by
   revision inside, and the same request is then refused (EX-64) [note + code].
   - An action tried again keeps its key, so its output is written once or matched byte for byte;
     other bytes are refused, "already exists with different bytes" [code]. Faults: a worker killed
     while writing left a cut file that refused every retry (EX-32; test
     `a_job_artifact_cut_off_mid_write_does_not_block_its_retry`); two submissions at once each
     said they had made the job (P8-610, not in the sweep, "CLOSED 2026-10-04"; test
     `concurrent_submits_of_one_key_write_one_first_generation`) [note].
   - A release is not made twice: test
     `a_multi_output_job_resumes_after_failure_and_does_not_duplicate_release` [test].
9. **A delivery again** for one approval and posture: the same names, so the same pair is found and
   the answer is success; the new time is left out of the comparison [code; test
   `delivery_pair_rolls_back_and_retries_as_one_operation`]. **An approval again**: always a second
   record [code].

### Newer engine

- **PDF import again**: the output path must not exist. The save is made in create mode and a file
  there is an error, the operating system's own words after "PDF import failed: " [code:
  `save_and_reopen`, `publish`; test `interrupted_write_and_create_collision_leave_the_old_package`
  holds the create mode, not the import]. To another path it makes a second project with a new
  random project id, so every seal differs though the pages are alike [code: `import`]. It never
  adds to an existing project, so nothing can double or shift. No test of a second import was
  found (searched `pdf_import.rs` tests).
- Inside one run, a colour already made is used again [code: `import_swatch`].
- **No "no change" answer exists**: the journal appends a record for every action the engine takes,
  and no comparison with the present value was found in the journal or the action door [code:
  `Journal::take`, `apply`; grep of both crates for the idea]. A page moved to its own place
  "changes nothing" and is still taken [note + code]. That is true (corrected 2026-12-10 by
  cross-check) of the journal and the engine, not of the window in front of them
  [code]. Backspace at the start of a text and Delete at its end make no action, so no record and
  no undo step, and the answer says nothing was applied: test
  `typing_refuses_wrong_bases_and_no_ops_keep_the_same_showing` [test]. A few panels ask for a
  change only when the value differs, such as the print options and the place of a table [code:
  `colour_panel.rs`, `table_panel.rs`].
- Settle, merge, design and edit stack: the newer engine has none.

One more fault that doubled content, inside a single run of the older IDML import: an early reader
read groups two ways, so 30 picture frames came in as 38. It was found by comparing with a separate
tool [note: comment in `idml/spread.rs`]. Test
`a_grouped_item_is_carried_once_and_at_its_own_position` [test].
