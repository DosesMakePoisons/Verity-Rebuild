# CL05 · Accepting text and restoring editors

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decision register](../plans/book-magazine/decisions.tsv) · [Contract guide](../plans/CLEANUP_CONTRACTS.md)

John authorised CL05 only. Separate Claude sessions wrote the cases and production changes. Codex verified both, strengthened one test and cleaned up imports. No change to file formats, layout rules, permission, recovery, default project setup or the paused Book and Magazine programme.

## Follow a paragraph

Suppose a designer types into a story on page three and then works on another page. The first editor may still have the only copy of the new paragraph. When the publication accepts it, it must record that editor’s revision. Reading the revision of the editor now on screen would make the first story appear to need accepting again.

Before this move, [Live::sync](../../desktop/src/book/native.rs) both read editors and installed accepted state in one long function. The [editor publication file](../../desktop/src/editor/publication.rs) mixed restoration with view selection, snapshots and text conversion. Preparation now returns a private batch with no editor or view reference. [Editor restoration](../../desktop/src/editor/restore.rs) has its own file. The publication and the editor still have separate revision numbers.

| Decision | Owner, caller and enforcement |
|---|---|
| PUB-109 · C2 C3 | Move prepare_story with restore, contents_fit, restore_for and restore_bound. It resolves each frame occurrence against [Binding](../../desktop/src/editor/binding.rs), builds a plan, restores paragraph actions and accepts them into a local story. It receives no live publication to update. Keep restore_plan with the existing frame conversion used by both restoration and Binding::project. |
| PUB-64 · C2 C3 | The temporary measurement route creates hosts for distinct page indices. [Live::editor](../../desktop/src/book/native/ownership.rs) uses the actual slots and document. Missing hosts refuse before placement. Measured overflow makes contents_fit return false and restore_bound return an error before constructing the editor. A complete restore starts at revision zero with the original camera, focus and magazine flag. [Opening](../../desktop/src/book/opening.rs) supplies story context on failure and restores saved history separately. |
| PUB-107 · C2 C3 C4 | Split prepare_sync from sync. It reads Live, Issue, the editors and the active editor through shared borrows. Count, rescan and revision checks select stories. It includes detached rows only when needed, stages removals, takes each parked snapshot or the active committed snapshot, calculates row differences and checks forward replay. Errors return before installation. No pending state or view enters SyncBatch. |
| PUB-07 and PUB-108 · C2 C3 C4 | Keep sync as the only entry to this split. It calls [accept_revision](../../desktop/src/book/native/history.rs) for a revised document. If archived pages were included, the split must succeed before assigning either document or archive. Only then are affected pages invalidated, removed keys retired and the story bases, versions, issue text, next key and rescan flag updated. If no rows changed, these bookkeeping steps can still record a new Redo branch. A first version seen at load does not count as an edit. |
| PUB-08 · C1 C2 C7 | Keep [accept_with](../../desktop/src/editing/acceptance.rs) in editing. Through the [desktop session](../../desktop/src/book/acceptance.rs) it requests flow, first sync, clearing of the old refusal, history, position and shared text updates, preview draining and artwork capture. Text or artwork changes trigger pagination and final sync before field invalidation. Dirty state is reconciled at the end. A failed first sync without prior flow can record a retryable draft. A later refusal can follow actual adoption. |

The direct sync callers remain Current::sync, open_body, [prepare_replay](../../desktop/src/book/art/replay.rs) and [stage_insert](../../desktop/src/book/art/insert_replay.rs). History, private editor copies, combined replay, measurement and contents checks continue to use the same restore entry. Production dependencies remain desktop to existing Document, Door and Window interfaces. The editing policy depends on its session interface. No new public entry, forwarding layer or storage write. A redundant restore_actions re-export was retired after its only caller moved to a direct import.

## What catches a mistake?

[Four CL05 tests](../../desktop/src/book/regression/cl05.rs) share fixture, snapshot, placement and revision helpers. The module is test-only.

- **Restoring a linked story** · `cl05_ordinary_and_bound_restore_place_the_same_text` compares line ends by host, the last source offset including its separator, serialized snapshots, revision zero, docket and repeated page hosts. Both restores leave the live state unchanged.
- **Refusing an incomplete frame** · `cl05_incomplete_placement_refuses_without_an_editor_or_adoption` checks overflow on both routes, the separate missing-host error and success after increasing the frame height. In a disposable build, bypassing the remainder check returned an editor and failed the test.
- **D · Unaccepted text appears current** · `cl05_refused_first_sync_leaves_the_accepted_revision_alone` removes the host mapping for one sync. After restoring the mapping it compares the live state, stored story, draft and both revisions. The next sync adopts once. The following one is quiet. `cl05_parked_draft_is_adopted_at_its_own_revision` requires distinct revisions. A disposable build that used the active revision for both first diverged at the parked story’s edited check. Inspect the version captured in prepare_sync, then the insertion into versions.
- **Recovery boundaries** · `e06_clean_active_parked_and_redo_only` exercises identical rows with different history. `e06_first_refusal_then_late_error_keeps_the_existing_partial_effect` distinguishes failure before and after acceptance. `a03_handoff_archive_split_and_removal_are_one_batch` stops twice immediately before the split. Source inspection confirms the result must succeed before the two assignments. The test does not inject a failure inside the split. `durable_reopens_two_archived_pages_in_their_original_order` checks restored order and replay after reopening.
- **Enforcement** · The compiler rejected attempts to clear the accepted version table and stored stories in prepare_sync. That proves the shared-borrow restriction for those writes. Source review covers the editor calls and ordering. The batch is private to the native module and its descendants. Other existing native operations, including linked growth, still have their own revision responsibilities. This review does not claim exclusive ownership of every document write.

The preparation function stays together so a maintainer can follow the first change, archive decision, snapshot and checked replay in order. The editor restore helpers retain their original bodies. The legacy magazine flag and paper size remain visible in the constructor. Recovery changes and new format choices are outside CL05.

## Evidence

The local directory is `../verity-rebuild-worktrees/cl-05/` from the project root. The 1,662 CL04 review inputs matched. The 1,365-file starting manifest `start.txt` has SHA-256 `e0fa5580605b2837f990f513856518da2729d1ab879001a7d6754c2bb1c91862`. See `before.zip`, `historical.diff`, `cases.json`, `tests-first.zip`, `build05.json`, `steps.txt`, `commands.txt`, `structural.log`, `challenge.log`, `borrow-build.log` and `verify.log`. The complete change is in `actual.diff`, with hand-edited changes in `focused.diff`. The reviewed manifest is `final.txt` with `final.zip` and separate map and status snapshots. Closure is recorded in `closed.txt` and `closed.zip`.

The 26 existing checks passed. The four new tests brought the focused run to 30, all passing on both sides of the change with identical assertions. Two additional archive cases passed on both builds. Strict lint found the obsolete re-export when the new module imported restore_actions directly. Removing the unused name resolved it. Both strict lints, formatting, source maps, references and viewer passed. The register covers 100 decisions across 404 paths. Windows reported incremental cache notes. No compiler warning was waived.

Ten compatibility probes passed. Publishing gave 13 successes and five expected refusals. Eight edited page images matched on reopen and three typography previews matched CL04. The [existing compatibility limits](BM02_COMPATIBILITY.md) remain. The shipping executable matched its symbols and source dependencies, with no CL05 test markers. Its SHA-256 is `6fc7d26d686129c955d5f2ae7fc48046aab59e6dd79043cb8620ef54fde4e942`.

Development passed 564, journal-enabled release 627, ordinary release 876, isolated checks 5 and standalone editing 23. All 877 CL04 release test names remain alongside the four new cases.

## Independent review

A fresh Claude Fable session reviewed the actual restoration and sync changes, guard order, tests, compiler challenges and selected evidence. See \`review05-request.txt\` and \`review05.json\`. The reviewer sampled the manifest and relied on the verification results for generated output, compatibility, publishing, images and binaries. Codex recomputed all 1,645 entries and checked the frozen archive before recording approval. See \`verified-approval.log\`, \`verified-close.log\` and \`closing.log\`.

> **APPROVE marking CL05 Done** on final.txt SHA-256 `e01b04821a4c85eb96adfdea1a10246caa1dad80d2c92af723b720439f3184ce` against closed CL04 baseline `e0fa5580605b2837f990f513856518da2729d1ab879001a7d6754c2bb1c91862`.

Approval required an exact manifest and archive match. Both matched. The reviewer clarified the archive stop point above and noted that the missing-host case requires an error distinct from overflow without pinning its exact wording. No blockers were raised. The only changes after review were the status, this dated record and its file map entry.

~~~text
Slice: CL05
Final inputs SHA-256: e01b04821a4c85eb96adfdea1a10246caa1dad80d2c92af723b720439f3184ce
Claude decision: Approved
~~~
