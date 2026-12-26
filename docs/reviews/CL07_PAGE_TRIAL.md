# CL07 · Page commands and rollback

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decision register](../plans/book-magazine/decisions.tsv) · [Contract guide](../plans/CLEANUP_CONTRACTS.md)

John authorised CL07 only. Separate Claude Fable sessions wrote the cases and the change. Codex checked the implementation and results and flattened one test branch before freezing the controls. No change to design defaults, formats, table placement policy, saved data, visit behaviour or the separate Book and Magazine programme.

## Follow an Add after typing

A designer finishes a paragraph and clicks Add Page. Suppose the page reaches the Undo history check and fails there. The paragraph must survive. The extra page and its history entry must disappear. The next successful Add should create a single page and a single history entry.

| Responsibility | Before | After |
|---|---|---|
| When can the page change be attempted or reversed? | [trial.rs](../../desktop/src/book/pages/trial.rs) owned the checkpoint and ran the candidate operations itself. | Keep Checkpoint, try_page and try_replay together. Both use the same capture and restore. Keep Accepted and surviving_view here so a required fallback can be planned while rollback is still possible. |
| In what order can a proposed change become real? | The parent called separate preparation and acceptance methods in [command.rs](../../desktop/src/book/pages/trial/command.rs). | Move stage_page beside those methods. Only stage_page is available to the parent for running the candidate. Command, next, prepare and accept are private. The parent cannot independently attach or accept a prepared command. |
| How is a new blank proved valid? | [add.rs](../../desktop/src/book/pages/trial/add.rs) checks the draft and resulting page. | Keep prepared, verify, check_order and check_native here. Explicit imports identify their dependencies even after the parent stops importing everything. |

The new file is [cl07.rs](../../desktop/src/book/regression/page_baseline/acceptance/trial/cl07.rs), registered in the existing [trial test module](../../desktop/src/book/regression/page_baseline/acceptance/trial.rs). It reuses the existing fault controls and post-typing comparison. No new production file, forwarding method or replacement Book.

## Where each contract is enforced

- **PUB-21 and PUB-113 · C1 C2 C7.** [page_action](../../desktop/src/book/pages.rs) checks the captured request, settles earlier input and verifies the target and order before try_page. Checkpoint::capture compares observed artwork with current pages and requires matching live and document story counts. A mismatch refuses before page work begins. It records the live and artwork state and the lengths of append-only stories and inline links. It also keeps order, positions, browse, dirty and history flags, close warning, pagination and diagnostic. The accepted text belongs to this checkpoint.
- **PUB-22 and the existing PUB-48 · C1 C2 C6.** Command::prepare forms the proposed sequence, retaining the no-op Move exit. [begin_page](../../desktop/src/book/art/add.rs) reserves the history capture. [reset_candidate](../../desktop/src/book/overflow/outcome.rs) rebuilds order and checks layout. [publish_candidate](../../desktop/src/book/acceptance.rs) runs checked publication. [protect_tables](../../desktop/src/book/insert/runs.rs) checks surviving table links against the earlier order. Only then may Command::accept run. No table rule moved.
- **PUB-92 · C1 C4 C7.** PageEntry::attach checks the captured step and connects growth or movement. Blank::verify checks an Add. Command::verify covers the other actions, including verify_copy for duplicated stories and links. PageEntry::accept checks both covers and expected growth and movement before replacing the temporary stack with the recorded step. The required surviving view is still planned inside the trial. A later visit belongs to [follow-up](../../desktop/src/book/pages/follow_up.rs).
- **PUB-114 · C1 C2 C4 C7.** On page failure, Checkpoint::refuse restores live state, history and pages, truncates appended stories, editors and links, restores the recorded values and withdraws only a matching failed-input receipt. [invalidate_page_order](../../desktop/src/book/docks/sheets.rs) clears destinations and resizes and clears preview slots so a rejected order cannot leave a stale thumbnail. This checkpoint assumes existing story and link prefixes are preserved. It is not a general undo mechanism for arbitrary writes.
- **PUB-115 · C1 C4 C7.** [replay_page](../../desktop/src/book/art/replay.rs) supplies prepare_replay and [replay_insert](../../desktop/src/book/art/insert_replay.rs) supplies stage_insert. try_replay invokes the chosen operation once and restores on error. Replay has its own validation and advances history after synchronisation. Its caller owns any later editor exchange or display. No replay policy moved.

**D exercise · C1 C4 C7.** For an apparent second blank, compare page IDs and native, manual and displayed orders against the accepted paragraph. A leaked page or history step directly after a refusal points to restoration. If the extra step appears on success, inspect the capture token, before and after covers and the attached growth. With one new identity and one new history step, trace the subsequent visit and view before attempting another Add. The checkpoint cannot reverse an accepted page just because a later visit failed.

## What the tests show

The original 47 selected checks passed. With two new cases the same 49 passed before and after the change. The first lint check caught excessive nesting in a test. Codex flattened the branch, reran lint and all 49 checks and froze the test files before production work. No assertions were changed.

| Case | Reproducer and expected result |
|---|---|
| cl07_add_faults_share_one_typing_checkpoint | Save an issue, type and accept a paragraph. In that same issue stop Add before publication, then immediately after growth attachment. Check the same earlier snapshot each time. Compare editor bindings and selection, pages, story bytes, links in saved parts, positions, flags, pagination, diagnostic, history, focus and disk. One subsequent Add succeeds with the original paragraph intact. |
| cl07_replay_restores_the_unsaved_checkpoint_both_ways | Start with typing and Add without a save between them. Stop Undo at ReplaySync and Redo at ReplayOrder. Retry each by shortcut. Verify the original stack, slots and unsaved flags on refusal, the opposite stack on success and unchanged file bytes until explicit Save. Reopen to check order, history and text. |
| Existing controls | paginate13_add_final_layout checks failed layout. add14_attach and add14_sequence_art cover attachment and cover damage. replay16_undo_sync and replay16_redo_sync exercise saved history. joint23_issue exercises a longer publishing sequence. table20_undo_final_sync and table20_redo_final_sync both passed separately on each side of the move. |

Three disposable challenges checked the boundaries. Removing story truncation left a rejected page's stories behind. The first divergent check was the stored story comparison in the trial fixture at line 126. Bypassing replay restoration left the wrong native document at line 121. Each altered build failed the intended new test and passed the other. The compiler rejected an import of the private Command from trial.rs with E0603. The page action entry point remains unchanged.

## Verification and limits

All 569 development, 632 journal-enabled release and 23 standalone cases passed. The release run passed 881 checks and the five separately run cases also passed. These groups overlap. The comparison retained all 884 earlier release test names. Both strict lint configurations, touched formatting, inventory, source maps, tracker checks, viewer script, shipping build and binary checks passed. Windows reported incremental cache notes. No warning was suppressed.

The shipping build reopened the edited publication with eight identical page images and the expected backup. Three preview outputs matched CL06. Ten compatibility checks passed. The publishing comparison accounted for 13 successes including twins and five expected refusals. These checks cover the recorded examples. No claim is made about all possible layouts. A type check prevents access to the private command from its parent. Tests and code review still enforce ordering inside that module. The register covers 106 decisions and the inventory tracks 407 paths. A search for capture alone also finds unrelated operations.

The evidence lives in the sibling folder `verity-rebuild-worktrees/cl-07`. The preceding 1,646 CL06 review inputs matched. The 1,371 starting files had manifest SHA-256 `b1144ff656751726d3a61b47716781fd53b2e48a85a8f5201e211d5869750f34`. See start.txt, before.zip, archive.log, historical.diff, cases.json, tests-first.zip, build07.json, steps.txt, commands.txt, structural.log, challenge.log, privacy.log, verify.log, binaries.log, pixels.log and publish-reconcile.log. The actual changes are in focused.diff and actual.diff. The review uses final.txt with the source archive final.zip. The closed tree including this record goes in closed.txt and closed.zip.

Shipping SHA-256 `56fea5a377f61069168514a0bc2592ffb818244ca598e697bc5b8042cd1ae8ac`.

## Independent review

A fresh Claude Fable session reviewed CL07. The request and complete reply are in review07-request.txt and review07.json. Codex recomputed all 1,651 inputs and compared the source archive before recording the verdict. See verified-approval.log, verified-close.log and closing.log for the checks before and after this record, its file map entry and the status change.

> **APPROVE marking CL07 Done on this exact SHA-256 `27dddb9c42fb704d974cfde7264e61f28a67de7d8782d2a3b251a49ef65b3204` (final.txt), against closed CL06 tree `b1144ff656751726d3a61b47716781fd53b2e48a85a8f5201e211d5869750f34`.**

The required digest match passed. The reviewer sampled the evidence and relied on Codex for generated output and the oversized replay failure log. Codex confirmed the native document assertion at line 121. The reviewer raised no blockers. The interruption wrapper proves the first Add stop, while the attachment probe matters on the second attempt. Ordering inside command.rs is covered by direct comparison and existing checks. The disposable changes targeted restoration and privacy. Page replay also shares the checkpoint, as the caller trace shows. Temporary dependency libraries were cleared separately from the preserved inputs and binaries. The only changes to the reviewed tree after approval were this record, its file map entry and the status.

~~~text
Slice: CL07
Final inputs SHA-256: 27dddb9c42fb704d974cfde7264e61f28a67de7d8782d2a3b251a49ef65b3204
Claude decision: Approved
~~~
