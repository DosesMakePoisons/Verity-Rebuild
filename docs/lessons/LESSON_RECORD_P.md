# Lesson card P: the save file: writing, reopening and refusing

Date: 2026-12-05
Repository: C:\Users\John\Desktop\Projects\verity-design
Commit: a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9 (main line; read through git show HEAD)

What I read:
- seer-cards RECORD_LOOKBACKS.md, section "Card P".
- verity-package/src/lib.rs, witness.rs, diary.rs (head), tests.rs (test names; two tests whole).
- verity-journal/src/lib.rs (head), seal_form/decode.rs (refusal words), replay.rs (stop kinds),
  tests/no_panic.rs (head).
- verity-witness/src/lib.rs (head).
- verity-shell/src/native/new_engine.rs (native save and native open, two passages).
- pubapp-doc/src/durable.rs (module notes, temporary-name recogniser),
  pubapp-doc/src/persistence/mod.rs (version notes, checkpoint, batch write order),
  layout.rs (crash probe), save_state.rs, error.rs, refusal.rs (kinds and some words),
  checkpoint.rs (head).
- pubapp-doc/tests/persistence.rs (crash matrix test, its point list).
- pubapp-harness/src/routes/save.rs (head).
- PUBAPP_OPEN_FINDINGS.md (open rows naming save, crash, reopen, recovery).
- File sizes of committed fixtures, read from git (git ls-tree -l).

This card holds no old code.

Sources legend: [code] read in source; [test] read in a test; [note] read in a comment-free note,
ledger row or project memory note. Every fact names whether it is about the newer engine
(verity-*) or the older system (pubapp-*).

Old crates, one line each:
- verity-journal: the newer engine's project plus a sealed (hash-chained) record of every
  accepted edit and history move; replay rebuilds the project from the records. [code]
- verity-witness: second, non-authoritative copies of the record journal, kept per page and per
  object ("page journals", "object journals") and the "page diary", used to cross-check the
  authoritative journal. [code]
- verity-package: the newer engine's save file: writes the single-file package and reads it back,
  plus the two side files (journal copy and page diary). Not the new guide's "package". [code]

Old words used once here:
- "seal": a hash over a record's bytes that also links to the previous record. [code]
- "undo floor": the record number below which history cannot be undone after reopening. [code]
- "checkpoint" (older system): a whole-document snapshot file. [code]
- "commit marker" (older system): a small file whose existence acknowledges that a revision
  is durable. [code]
- "journal segment" (older system): an append-only file of edit records after a checkpoint.
  [code]
- "temporary sibling" / "litter": a hidden staging file beside the destination. [code]
- "rescue file" (older system): the refused records, in the journal's own byte form, offered
  for download when the disk refused a save. [code]

## L79. The steps of one save

### Newer engine (verity-package, called by verity-shell native save)

Kind: written afresh and swapped in. Three files, published one after another: the package,
then a journal copy beside it (name: package name plus ".journals"), then a page diary beside it.
Only the package is authoritative. [code]

1. Encode the whole package (header, version number, manifest, every record, picture bytes,
   import evidence) into a new temporary file created in the same folder. [code]
   Die here: old package untouched; a temporary file may be left. Reopen: opens the old package.
   [code; the leftover is from reading tempfile use, no test kills the process here]
2. Flush the buffered writer. [code] Same as step 1.
3. Sync the temporary file to disk through its own handle. [code] Same as step 1.
4. Take the name: in Create mode a no-clobber publish that fails if the name exists; in Replace
   mode an atomic rename over the old file. [code] Die before: old package. Die after: new
   package. Never a mixture. [code; test below covers a failed write, not a killed process]
5. On Unix only, sync the folder. On Windows the folder is not synced. [code]
6. Write the journal copy by the same temporary-file-and-rename route, as its own publication.
   Its failure does not fail the save; it is reported as a status. [code]
   Die here: new package, old or missing journal copy. Reopen: package opens; the copy is
   reported "Page and object journal copy differs. Opened from the saved project journal. Save
   to refresh the copy." or "... is missing. Save to create it." [code]
7. The shell then composes and writes the page diary by the same route. Its failure is reported
   as a notice, not a save failure. [code]
   Die here: new package, stale or missing diary. Reopen: diary compared and reported (L83).
   [code]

Nothing is appended to the package between saves; each save rewrites the whole file. [code]
Edits between saves live only in memory in the newer engine. Not found: any autosave or
append-to-disk of newer-engine edits between saves (looked in verity-package, the shell save
passage).

### Older system (pubapp-doc persistence, pubapp-harness save route)

Kind: a folder of several files. Each edit batch is appended to a journal segment (added to at
its end); every other file is written afresh and swapped in; checkpoints are written afresh
periodically. One write discipline for every kept byte lives in pubapp-doc/src/durable.rs.
[code]

The discipline for a file that takes a name: write under a temporary sibling, flush, sync
through the writing handle, then take the name by rename (replace) or by hard link (create,
fails if the name is held), then sync the folder (not on Windows). Its note says a process
that dies leaves "the name absent, holding its previous bytes, or holding the new ones -- never
a part -- and at most a temporary sibling beside it". [code]

One edit batch, in order (DurableDocument persist batch): [code]
1. Write each large text payload as its own file (staged, synced, renamed). Die: unused payload
   file; reopen ignores it. [code]
2. Write the asset manifest ("the resource before the reference"). Die: manifest may name an
   asset no record uses; reopen accepts. [code]
3. Write the retention record if anything is retained. Die: an entry naming a change that never
   landed, dropped at open. [code]
4. Append the batch's frames to the live journal segment and sync before acknowledging.
   Die mid-append: a torn tail. Reopen cuts the torn tail, but only after the open has accepted
   the journal. [code]
5. Write the commit marker (the acknowledgement). Die before it: records on disk past the
   acknowledged revision; reopen enters "recovery available" and a person decides (L82). [code]
6. The save state becomes clean. [code]

One checkpoint, in order: refuse if a batch or gesture is open or a recovery is undecided;
journal any repair the open owes; write retention record; write the snapshot; write a commit
marker; start a new journal segment; archive old generations by rename; then sync the mirror
copy last, whose failure never undoes the checkpoint. [code]

What a crash leaves at each probe point is asserted by the crash matrix test (L80). [test]

## L80. Tests that stopped a save part-way; leftovers; faults that got past

### Newer engine
- verity-package test interrupted_write_and_create_collision_leave_the_old_package: injects an
  error after the header bytes are written and flushed, inside the publish step; asserts the old
  package bytes are unchanged; also that a Create over an existing name fails and leaves it.
  One point only (a sample), by an injected error in the same process, not a killed process.
  [test]
- verity-package test broken_records_and_missing_parts_are_refused: the encoded bytes cut by one
  byte are refused as a damaged part; one flipped bit in the last byte is refused as a seal
  mismatch. Two samples, not every length. [test]
- verity-package test a_separate_journal_copy_can_lag_or_be_lost_without_changing_replay and
  missing_stale_and_damaged_diaries_leave_the_saved_journal_readable: the side files may be
  missing, stale or damaged and the package still opens. [test]
- verity-journal test the_source_holds_no_call_that_panics: reads the crate's sources and fails
  on any call that panics by design; it does not feed damaged files. [test]
- Not found: any test that kills a process during a newer-engine save (looked in
  verity-package/src/tests.rs, verity-journal/tests, grep of verity-* for crash and kill).
- Leftovers: a temporary file in the destination folder if the process dies before the rename.
  The temporary-file library deletes it when dropped in a living process. Not found: anything
  that clears one left by a dead process (looked in verity-package/src). [code]

### Older system
- pubapp-doc test process_crash_matrix_never_recovers_corruption_or_a_false_saved_state: runs a
  child process that aborts at a named probe point (chosen by an environment variable, compiled
  in only with a crash-probe feature), then reopens and checks. Points: temporary opened,
  temporary synced and renamed, for payload, commit marker, checkpoint, manifest, retention and
  journal; journal written; journal synced; commit published: 24 rows. It asserts that every
  probe point that exists is either exercised or listed as uncovered; two are listed uncovered
  (the archive's cross-device copy synced and renamed), with the reason "Owed, not denied".
  So: every point but two, by killing a process. [test]
- Also: a_crash_during_package_creation_never_leaves_an_openable_unusable_package,
  a_crash_after_any_repair_record_leaves_no_block_half_repaired,
  a_reversal_torn_between_its_records_reopens_as_a_step_of_its_own,
  an_open_refused_after_the_acknowledgement_check_leaves_its_torn_tail,
  a_torn_creation_record_refuses_the_open_by_name (pubapp-doc/tests/persistence.rs); three
  "a_crash_at_any_seam_of_..." tests in pubapp-doc/tests/resource_authority.rs. [test]
- The durable module's note: a killed process does not drop the page cache, so whether a synced
  byte reached the platter is not tested; only the order of steps is pinned. [code]
- Leftovers: temporary siblings (hidden name with a process number and a counter); one
  recogniser function names them, and every reader of those folders skips them. Readers in
  pubapp-harness job store, derivative store and save route consult it. A torn journal tail is
  the other leftover; the open cuts it after accepting the journal; an open that refuses leaves
  every byte. [code]
- Who deletes temporary siblings: only the writer that made one, in the same living process,
  when its write fails or a link leaves it (pubapp-doc/src/durable.rs, the end of the staged
  write). A dead process's temporary sibling is deleted by nothing found: the writer steps over
  a taken stage name and "never deletes a file it did not create" (test
  a_stage_name_already_taken_is_stepped_over_and_left_alone in durable.rs); the derivative
  store's sweep skips them as "not this sweep's to remove"; the job store, the approvals list
  and the package route only skip them. Looked: every caller of the recogniser and every
  remove call in durable.rs, pubapp-doc/src/persistence and pubapp-harness/src (git grep for
  the recogniser, the staging-name maker and the temporary-name pattern). [code, test]
- Faults raised by review, not by a failing test (open rows; none caught it):
  - P8-653: a package closed cleanly on Windows keeps its claim file, and an open off Windows
    refuses it as in use. [note]
  - P8-730: a package create refused at the path limit leaves its staging package that the
    standard removal cannot remove. [note]
  - P8-754: a crash inside the journal append of a multi-record restore reopens as the first
    part of the restore; the rescue file is then refused there. [note]
  - P8-751: a rescue segment writes its texts before learning its name is held. [note]
  - P8-702: a core dropped during a panic, or with a poisoned lock, loses acknowledged edits of
    an open typing burst. [note]
  - P8-763, P8-764, P8-766: an open that falls back a generation re-asks about edits already
    acknowledged; a damaged generation refuses every checkpoint; a damaged commit marker at the
    recovered revision leaves the package read-only. [note]
  - P8-765: after a refused batch is kept or discarded, the audit calls an intact package
    self-contradictory. [note]
  - P8-768: withdrawal after a checkpoint can expose the withdrawn state through undo after
    reopen. [note]
  - P8-757: a restore whose commit marker was refused after its journal synced reported no
    journal record or text written, though reopen replayed the typing. Found by an independent
    review, none caught it; repaired, and three tests added after: pubapp-doc tests/rescue_file.rs
    a_restore_with_a_synced_journal_and_refused_marker_retries_without_replaying_twice and
    a_restore_reports_texts_written_before_a_later_payload_refuses_and_can_retry;
    pubapp-harness src/tests/rescue_file.rs
    a_restore_whose_commit_marker_is_refused_reports_its_synced_journal_and_text. Row stays
    open pending mutation evidence. [note]
  - P8-770, P8-771: restore faults, reproduced and repaired, left open pending closure
    evidence. [note]
  - Ledger notes record that fs::rename failure was once treated as a cross-device licence for
    any error, and that a scanner or backup agent holding a file makes rename fail. [note]

## L81. Versions: how a save said who wrote it; older and newer saves

### Newer engine
- The package header carries one version number: 1 (no pictures), 2 (pictures), 3 (retained
  import evidence). The writer picks the lowest that fits. The manifest also states the length
  grid in ticks per inch, which must match. [code]
- Newer code reads an older package by replaying its records: the records are the save. No
  migration step and no snapshot found. [code]
- Older code with a newer package: refused, "Verity package version N is unsupported." [code]
- The manifest refuses unknown fields; a version-1 package that names picture data is refused
  as an invalid manifest. [code]
- The page diary has four header versions (1 to 4); the first is called legacy. [code]
- Fixture: verity-shell/tests/fixtures/diary-v2 (one saved package with its journal copy and a
  version-2 diary). [code]
- Faults from a record whose meaning changed: none found in the newer engine (looked in ledger
  rows naming verity-package, diary, native open). A record replayed now and refused, or making
  other ids, stops the open (replay stop kinds "refused on replay", "different ids"). [code]

### Older system
- Each snapshot states a schema version; current is 77. The build reads a listed set of 75
  versions: 1, 2, 3 and 6 to 77. Versions 4 and 5 are refused for ever: their templates carry a
  bare line height that cannot be promoted without inventing the engine that measured it. [code]
- The journal has its own version, current 4; reads 1 through 4. [code]
- Newer reads older by reading the snapshot with defaults: the rule is that every new field
  defaults to the value documents written before it actually had, "with no migration". Some
  reads change values once at open (for example a cleared locator-column pin; legacy absolute
  figures are refused as their own code). [code]
- Older code with a newer save: refused, "checkpoint schema N; this build reads [...]" and
  "journal version N; this build reads v1 through vN". [code]
- Faults from changed meaning: P8-670 (a reduction made at open, a cleared locator-column pin,
  has no durable record and is reported on one open only); P8-674 (the browser panel never
  names it); P8-755 (the earlier rescue format restores with no check it belongs). [note]
- Older saves kept as fixtures: 78 frozen package folders under pubapp-doc/tests/fixtures,
  one per schema version from 2 to 77 except 4, 5 and 26, plus variants (a version-1 figure
  package, assets, mixed and uniform pages, a version-76 figure basis).
  Example test: a_frozen_v53_package_opens_under_v54_with_every_interruption_unscoped. [test]

## L82. Everything refused on opening

### Newer engine (words as written)
1. Not a package: "This file is not a Verity package." Cause: wrong header. [code]
2. "Verity package version N is unsupported." Cause: unknown version number. [code]
3. "The package's length grid of N ticks per inch is unsupported." [code]
4. "The package manifest is invalid or disagrees with the journal." Cause: bad manifest, unknown
   field, wrong version mix, undo floor past the end, final seal or page order disagreeing. [code]
5. "The package uses an unsupported seal algorithm." [code]
6. "The <scope> part <detail>." Cause: a part cut short or malformed. [code]
7. "The <scope> part has a damaged record." plus one of: "The journal record contains an invalid
   field.", "The journal record belongs to another project.", "The journal record does not
   match its seal." [code]
8. Replay stop: a record failing the chain check, refused on replay, or making other ids. [code]
9. "The saved project could not be reconstructed." [code]
10. "The package has data after its last part." [code]
11. "The package <part> exceeds the supported size." Limits: manifest 16 MiB, record 64 MiB,
    image 64 MiB, all picture data 512 MiB, import evidence 64 MiB (stated in bytes as
    16777216, 67108864, 67108864, 536870912, 67108864). Result: error, not panic. [code]
12. "The saved image data for <seal> is unavailable." is raised only while saving, when a
    picture the journal uses has no bytes to write; on opening, a picture blob whose seal
    does not match is left out of the found pictures, not refused (card O, L77) [code:
    verity-package lib.rs, MissingPictureData and the open's picture loop] (corrected
    2026-12-05 by cross-check)
13. "The retained import evidence is invalid or damaged." [code]
14. Operating-system errors pass through in their own words. [code]
- Damaged package: left unopened; the shell shows the sentence (save shows "Could not save
  <path>. <why>"). No repair. No question asked. [code]
- Damaged side files: the package opens; the journal-copy or diary status is shown as a notice.
  [code]

### Older system
- 351 refusal kinds in one type, worded by one function; 21 stable codes (Io, AlreadyExists,
  MissingCommitMarker, UnknownSchema, UnknownJournalVersion, MalformedCheckpoint,
  MalformedJournal, ChecksumMismatch, PartialRecord, UnknownCommand, UnknownEnum,
  LegacyAbsoluteFigure, InvalidValue, UnresolvedReference, RevisionDiscontinuity,
  MissingPayload, LimitExceeded, ReplayRefused, RecoveryDecisionRequired, DurabilityFailed,
  PackageInUse). [code]
- Words of some: "schema_version is missing or is not an integer"; "checkpoint payload checksum
  does not match"; "journal checksum mismatch at byte N"; "<root> contains no commit marker";
  "<root> is open for writing by another document; close it there first"; "<root> is claimed by
  another document; close it there first, or remove <claim> if no process holds it". [code]
- Most kinds are document-rule refusals (duplicate or zero ids, a frame leaving its page, a
  missing reference, and so on), each naming the thing. [code]
- Damaged package: opened as far as it could be in three ways: a torn journal tail is cut
  (repair) after acceptance; an open may fall back to an older generation when the newest is
  damaged (P8-762, P8-763 describe it); some values are reduced at open and reported once. [code,
  note]
- Records past the acknowledged revision: the state "recovery available"; edits are refused and
  a checkpoint is refused until a person decides: one question, recover or discard. A refused
  save offers keep, retry, discard and a rescue-file download. [code]
- Owner standing default (project memory): "never strand a document; open, repair, report; ask
  once". [note]

## L83. What the save carried besides records

### Newer engine
- Package: a manifest (which project, the length grid, where undo stops, the live order of
  dockets and pages, the last seal, an index of the record parts, which pictures it holds);
  every record; picture bytes for embedded images, masks, stored colour profiles and carried
  thumbnails; swatch colour profiles; retained import evidence. [code]
- On open: records are replayed and the result checked against the manifest (loaded as truth
  only after replay agrees). Pictures are read from the file by offset on demand. [code]
- Journal copy (side file): compared with the replayed journal; never loaded as truth. [code]
- Page diary (side file): the settled pages as composed at save. On open the shell recomposes
  and compares. What follows depends on what set the text (corrected 2026-12-10 by cross-check;
  the first version gave the choice for every difference) [code: `Snapshot::changed`]:
  - Set by the pour (Typst's lines), every drawn shape saved, and a place, font or line differs:
    the saved placing is shown and a choice is offered, to keep it or fit anew. If its font
    cannot be found unchanged, the fresh placing is shown and only fitting anew is open.
  - Set by the simple placer, or a diary with no drawn shapes: the difference is only reported.
  - Only the rules' name or the program differs: only reported.
  - The PDF export command uses a differing saved placing of the first kind without asking.
- A part the opening code does not understand: refused (strict manifest, trailing bytes, an
  unknown journal record). It does not survive. [code] The inner levels of the retained import
  evidence are an exception (corrected 2026-12-10 by cross-check): an unknown field there is read
  past with no word, the package opens, and the next save writes the evidence without it
  [code: verity-package source_import.rs; package card 1, L188].
- Sizes measured on verity-shell/tests/fixtures/diary-v2 "Antonio-tabs": package 1337 bytes;
  journal copy 1092 bytes; page diary 3803 bytes. [code]

### Older system
- Snapshot ("the durable shape of document truth") holds the whole publication; journal records
  are replayed on top; text payloads and assets are separate files named by digest; asset
  manifest; retention record; creation record. The snapshot is re-hashed and checked on read.
  [code]
- Settled lines of text and drawn pages: not in the snapshot. Its whole-payload type holds only
  authored state: identity and revision, id counters, styles, pages, frames, chains, stories,
  figures, marks, templates, swatches, shapes and their order, object styles, gradients,
  containers, variants, sections, layers, lessons, terms, class sections, constraints, theme,
  language, note numbering, metadata, brand, asset edits. No composed line, page drawing or
  thumbnail member. So composition is rebuilt on open. Looked: the full snapshot payload type
  in pubapp-doc/src/persistence/checkpoint.rs, and a search there for composed, lines, glyph,
  render, derived, cache. Templates keep a measured line-height basis that names the engine
  that measured it (the reason versions 4 and 5 are refused). [code]
- Unknown parts: the wire structs refuse unknown fields (strict field checks in the checkpoint,
  journal, command, metadata, retention and rescue modules), so an unknown part is refused, not
  kept. [code]
- Sizes measured on pubapp-doc/tests/fixtures/v77: 10 files, 8452 bytes in all; snapshots 2429
  and 3495 bytes; commit markers 336 to 338 bytes; journal segments 995 and 26 bytes; creation
  record 58 bytes; manifest 102 bytes. On pages-mixed-v54: 16 files, 53294 bytes. On
  assets-v13: 9 files, 13595 bytes. [code]

### The lists of L66 and extra data (L48), as the save carried them
- Newer engine, L66 lists: the per-page and per-object journal copies and the page diary are
  saved as side files, never inside the package. On open the journal copy is compared and the
  package's journal wins ("Opened from the saved project journal."); the diary is compared
  with a fresh composition. A difference becomes a choice offered to the person only for text set
  by the pour; for the simple placer it is only reported (corrected 2026-12-10 by cross-check).
  [code]
- Newer engine, L48: retained import evidence (from the PDF importer) is carried inside the
  package with its own seal; a changed payload is refused at open (test
  retained_source_import_is_self_contained_and_a_changed_payload_is_refused). That holds where
  the seals were not made again: the one beside the payload, its copy in the manifest, and the
  manifest's own; none is keyed (corrected 2026-12-10 by cross-check). Not read by the engine's
  replay; used by the shell's import and export paths. [code, test]
- Older system, L66: not found as saved per-page lists (looked in the persistence module list
  of files). L48: no extra data on objects; every saved struct of the document refuses unknown
  fields, though not every file beside it does (corrected 2026-12-10 by cross-check; card G,
  LESSON_DOCUMENT_G.md, L48). [note]
