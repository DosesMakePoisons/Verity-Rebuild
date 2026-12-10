Questions not fully answered: L84 deleted or earlier values in the checkpoint (item 5) and
edit-maker names (item 6).

# Lesson card Q: the clean copy, and two copies of one document

Date: 2026-12-05
Repository: C:\Users\John\Desktop\Projects\verity-design
Commit: a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9 (main)

What I read (all at HEAD, through git show / git grep):
- pubapp-doc/src/persistence/source_package.rs (builder and its two tests)
- pubapp-doc/src/persistence/checkpoint.rs (field list of the checkpoint only)
- pubapp-doc/src/persistence/layout.rs (the claim notes), persistence/refusal.rs
- pubapp-doc/tests/persistence.rs (claim tests, compaction test, by name and doc comment)
- pubapp-harness/src/http/routing.rs (the currency rule), pubapp-harness/src/app.rs (seam)
- pubapp-harness/src/tests/currency.rs (test names), pubapp-harness/src/core (merge run)
- verity-package/src/lib.rs (save modes), verity-package/src/tests.rs (test names)
- verity-journal, verity-witness, verity-package crate headers; verity-shell grep only
- PUBAPP_OPEN_FINDINGS.md rows P8-180, P8-436, P8-586, P8-594, P8-596, P8-613, P8-653
- seer-cards/RECORD_LOOKBACKS.md

This card holds no old code.

Sources: [code] read from source; [test] read from a test's name, body or doc comment;
[note] read from a ledger row or a doc comment that states a history or reason.

Crate purposes (newer engine):
- verity-journal: holds the project and a sealed record of each accepted edit and history move;
  a refused action leaves no record. [code]
- verity-witness: a second, non-authoritative copy of the edit journal, split per page and per
  object, for per-object undo and cross-checking. [code]
- verity-package: the newer engine's single save file: a manifest of page order and an index of
  sealed journal parts, verified and replayed on opening; the witness copy is checked after. [code]

Old words used below, once:
- "portable source package": the older system's history-free copy of a document. [code]
- "claim" / "claim file" (publication.claim): the older system's mark that one writer has a
  package open. [code]
- "currency": the older system's rule that a change names the revision it was made against.
  [code]
- "merge run": a data-merge run (dataset rows into a document), not a merge of two copies.
  [code]
- "diary": a side file in verity-package bound to one journal's history. [code]

## L84. Saving the present state without its history

Older system (pubapp-doc):
1. Yes. A document can build a "portable source package": one zip holding a fresh checkpoint
   of the current state and the files needed to open it, plus asset bytes and an approval
   file. Its header says it does not copy the historical journal and does not change the
   document. [code]
2. What it holds, by name: a creation record; one checkpoint; one commit marker; one journal
   file holding only a journal header (no records); the package manifest of assets; the
   approval file; each asset the registry holds a stored copy of; empty "archive/" and
   "payloads/" directories; a "source-package.json" manifest naming state hash, engine
   identity, approval digests, publication schema and revision, and each file's path, byte
   count and digest. [code]
3. Left behind, by name: the journal's records (so undone and redone records); retained
   generations; session-side records. [code] The test
   a_portable_source_package_is_deterministic_and_reopens_without_history (in
   pubapp-doc/src/persistence/source_package.rs) reopens the unpacked copy and finds zero
   replayed records, the same state hash and the asset's bytes. [test]
4. Assets no longer used: the builder copies every registry asset that has a stored path; no
   check that a page still uses it was found in the builder. [code]
5. Earlier values and deleted text or objects: the checkpoint holds the current state's
   tables (pages, frames, chains, stories, styles, shapes, containers, variants, layers,
   metadata, asset edits and others) and a counters block that includes counts of commands
   and transactions made. [code] Whether any table keeps deleted or earlier values: not found
   (looked at the checkpoint field list only).
6. Makers' names: the checkpoint carries the publication's metadata block, whose fields
   include title, subtitle, contributors, publisher, identifiers, edition and dates
   (pubapp-doc/src/persistence/metadata_wire.rs). [code] Whether any record names who made
   an edit: not found (did not read further).
7. Seals: the copy carries per-file digests and a manifest digest; it is refused unless the
   current state hash equals the approved one, the approval parses and its digest matches,
   and the approval file name is safe. Test
   a_portable_source_package_refuses_a_moved_subject_and_unsafe_approval. [code] [test]
8. A test that searches the result for something deleted: not found (looked at both tests in
   source_package.rs and grep for the builder's name in pubapp-doc and pubapp-harness).
9. The harness hands this copy to job artifacts (pubapp-harness/src/routes/job_artifacts.rs).
   [code]
10. Separately, journal compaction exists: the test
   journal_compaction_releases_payloads_no_retained_generation_needs (pubapp-doc/tests/
   persistence.rs) has a compacted package reopen. [test]

Newer engine (verity-package):
11. No save without history found. The save has two modes only, Create (refuses an existing
   file) and Replace (renames over it); both write the journal's sealed edits and an undo
   floor. [code] Tests reopen with undo and redo still working, e.g.
   opens_in_another_process_with_lengths_marks_and_history. [test] Looked in
   verity-package/src for mode, history, fresh, clean, squash, rewrite.

Faults: none found on the ledger for the clean copy (grep of PUBAPP_OPEN_FINDINGS.md for
source package, clean copy, without history, deleted text, privacy).

## L85. One save opened twice; two copies brought together

Older system, one package opened twice (pubapp-doc):
1. The second writer is stopped. Opening takes an exclusive operating-system lock on the
   package's claim file; a second document, in the same process or another, is refused with
   "package open elsewhere". Readers are not stopped. [code]
2. A claim file left by a killed writer does not refuse the next open, because the lock, not
   the file, is the claim; the file is never deleted while a package lives. On Windows the
   handle also denies delete and write sharing. [code]
3. Tests (pubapp-doc/tests/persistence.rs):
   a_held_lock_on_the_claim_file_refuses_a_second_writer;
   a_claim_file_left_by_a_writer_that_is_gone_does_not_refuse_the_next_open. [test]
4. Faults: P8-613 (off Windows a writer killed by a signal left the claim file and the
   package was refused until hand deletion) and P8-653 (a cleanly closed Windows package kept
   its claim file and every open off Windows refused it). Both rows describe the claim as a
   file whose existence is the claim; the code now says the old refusal kind "is constructed
   by nothing since the claim became a lock". Both SHOULD FIX; both open per the sweep, which
   lists a code closure signal for P8-653 only. [note] [code] (corrected 2026-12-05 by
   cross-check) Catching test: the two tests above by their doc comments; the rows name no
   test I read.
5. P8-436: three package tests leaked their scratch root and collided on reused process ids,
   answered 409 "destination already exists". SHOULD FIX; not on the sweep's open list; the
   row is in the ledger's closed section and says CLOSED 2026-09-17. [note] (corrected
   2026-12-05 by cross-check)

Older system, two writers on one open document (pubapp-harness, browser and server):
6. Every change must name the revision it was made against; a change naming another revision
   is refused 409 Conflict ("expected revision rN and the publication is at rM") and applies
   nothing; a change naming none is refused as malformed. The check runs under the same lock
   as the apply. The last save does not win and nothing is combined; the stale side must
   reload. [code]
7. A retried text splice already applied is re-acknowledged, not refused or applied twice.
   [code] [test: a_retried_splice_is_reacknowledged_though_its_revision_has_moved]
8. Tests in pubapp-harness/src/tests/currency.rs include
   a_mutation_that_names_no_revision_is_refused_and_changes_nothing,
   a_splice_against_text_another_door_changed_is_refused_and_lands_nowhere,
   typing_after_another_doors_write_opens_a_fresh_burst,
   every_shell_post_carries_expected_exactly_when_its_route_needs_it,
   native_text_and_session_admission_rechecks_merge_ownership_under_the_write_lock. [test]
9. Faults:
   - P8-586 (MUST FIX, row says CLOSED 2026-10-03 at c8ece28): the text lane ignored the
     revision and applied a splice computed against text another door had changed, landing
     mid-word. Caught by the audit's execution; the closing test named above for splices.
     [note]
   - P8-180 (SHOULD FIX, closed): undo and redo skipped the refusal path, so a
     stale-revision refusal reached the console unhandled. The row says a stale refusal could
     not be manufactured from the driver; a refusal seam was added for that (DC-69). Not on
     the sweep's open list; the row is in the ledger's closed section and says closed
     2026-08-15. [note] [code] (corrected 2026-12-05 by cross-check)
   - P8-594 (SHOULD FIX, open per the sweep): a door that rolls back a refusal still moved
     the revision and journal, so the tab's queued gestures became stale. [note]
   - P8-596 (SHOULD FIX, open per the sweep): copy furniture named the wrong revision after
     its first await and stopped at the third group member. [note]
   - P8-477 (SHOULD FIX, closed): after a stale reply reverted a block another writer moved,
     the next ack stamped the server's digest onto the reverted text. Not on the sweep's open
     list; the row is in the ledger's closed section and says CLOSED 2026-09-17. [note]
   Catching test for P8-180, P8-594, P8-596, P8-477: none read. P8-586 is likewise in the
   closed section and not on the sweep's open list. (corrected 2026-12-05 by cross-check)
10. A data-merge run owning the document refuses opening and reads ("a merge run owns the
   document"). [code]

Two copies each edited, then brought together:
11. Older system: not found. Looked for merge, three-way, fork, reconcile in pubapp-doc/src
   and pubapp-harness/src; "Reconciled" there is what opening did to retained entries, and
   linked-data refresh plans a source refresh, neither combining two copies. [code]
12. Newer engine: not found. verity-package has no lock or revision check (grep for lock,
   claim, concurrent, exclusive in verity-package/src and verity-shell/src); Replace mode
   renames the new file over the old, so of two saves to one path the later stands. [code]
   Create mode refuses an existing file: test
   interrupted_write_and_create_collision_leave_the_old_package. [test]
13. Newer engine: a diary from a forked history is refused even with the same project and
   page: test a_diary_from_a_fork_is_unavailable_even_with_the_same_project_and_page. [test]
14. Newer engine, verity-shell: two cores each claim an edit session in the test
   equal_revision_geometry_from_another_core_cannot_replace_the_current_snapshot
   (verity-shell/src/native/edit.rs); read by name only. [test]

Faults for the newer engine on this question: none found on the ledger.
