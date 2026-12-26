# CL06 · Interrupted editing

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decision register](../plans/book-magazine/decisions.tsv) · [Contract guide](../plans/CLEANUP_CONTRACTS.md)

John authorised CL06 only. Separate Claude Fable sessions wrote the cases and the implementation. Codex checked both, adjusted the imports and comments, and verified the results. No change to project creation, saved data, design policy, editing rules or the paused Book and Magazine programme.

## Following an interrupted paragraph

A designer types enough copy to fill one more page and clicks Add Page. The text flows onto a ninth page in the test issue. The operation stops before the new text finishes synchronising. Retry must finish the paragraph once. It must leave the ninth page in place, create no manual page history and leave the file untouched. A later explicit Save can write it.

Previously [pending.rs](../../desktop/src/book/pending.rs) combined the proof of which drafts failed with copy, composition and close feedback. [refusal.rs](../../desktop/src/book/refusal.rs) now owns FailedInput, Evidence and five moved function bodies. [Book](../../desktop/src/book.rs) still stores the failed input and the separate stop record. The first route verifies a wholly unaccepted draft. The second checks the publication and editor state at the interruption and continues from the saved step. Neither record tells Retry to repeat Add or Save.

| Decision | Owner, caller and enforceable boundary |
|---|---|
| PUB-15 and PUB-110 · C2 C7 | Move remember_refusal and capture_draft. [Current::remember](../../desktop/src/book/acceptance.rs) calls the former only on the first refused sync. A story count mismatch or no changed drafts means no receipt. Otherwise it holds the preview and installs a refusal with the accepted document, changed drafts and cause. Each draft keeps its words, revision, stamp, ordered frames and original editor slots paired with page IDs. Capturing these facts borrows the editor. Only matching receipts allow withdrawal by a private trial. |
| PUB-16 and PUB-111 · C2 C7 | Move check_retry, matches_drafts and Evidence::matches together. A fresh page request through retry_input or an explicit retry through retry_text first needs [permission](../../desktop/src/book/pending/access.rs). [Refusal::retry](../../desktop/src/editing/pending.rs) checks composition and accepted document equality. Check every changed editor in order, including parked stories, and reject extra or missing drafts. Require all frame hosts, live slots and current page IDs to match. A changed target is noted in feedback. Acceptance still owns settlement and clearing the receipt. |
| PUB-17 · C1 C2 C3 C7 | Keep settle_input and [accept_live](../../desktop/src/book/acceptance/resume.rs) where they are. install advances Proposal to First after flow. First(false) on refusal can record ordinary drafts. First(true) retains the installed growth. After first sync the stage stays Uncertain until confirmation, then Finish carries the remaining completion. A failed verification cannot silently restart the proposal. |
| PUB-18 and PUB-112 · C1 C2 C7 | Keep retry_edit, Stopped::verify and resume with that stage. [Dispatch](../../desktop/src/book/workspace/actions.rs), [resize](../../desktop/src/book/workspace/resize.rs) and [close](../../desktop/src/book/acceptance/choices.rs) call retry_edit. With a stop, ask permission, take it, check composition and the [expected basis](../../desktop/src/book/acceptance/isolated.rs) and run only the saved step. A failed attempt restores the stop and latest cause. A fresh measurement is limited to an eligible proposal. Withdrawal verifies again after confirmation. Neither path owns file writing or Add. |

Keep changed_editors in pending. Permission and refusal share its scan. Its visibility extends to the book module to reach the moved methods. The test interruption fixture uses the same scan. Keep copy_pending, hold_composition, refuse_page_input and loss_message there. Only the last now reads the story ID through a borrowed accessor. Evidence fields remain private. The existing generic pending record and [completion](../../desktop/src/editing/completion.rs) rules are unchanged. There is no new bridge or dependency.

## Checks and debugging

The [three new cases](../../desktop/src/book/regression/page_baseline/pending/cl06.rs) use the existing interruption fixtures. All 43 selected earlier controls passed, then all 46 passed before and after moving the code. The assertions are identical. Rustfmt sorted the registration line before controls after the first formatting check. The early comparison builds have the earlier declaration order.

| Case | Observation |
|---|---|
| cl06_first_sync_refusal_keeps_active_and_parked_evidence | Interrupt Add with two changed stories. The loss warning includes both drafts. Change only the parked page ID. Retry refuses, keeping the document and parked words. Restore the ID to settle both. Page order, manual history and file bytes hold. |
| cl06_growth_stop_retries_changed_basis_and_fault_then_finishes_once | Stop Add after flow. Change the continuation page ID and retry, restore it and interrupt twice more, before first sync and during positions. Retry finishes without adding another page. Check pending words, slots, final text, order, history, current page and file. |
| cl06_save_stopped_after_growth_resumes_without_saving | Two consecutive attempts hit the same AfterGrowth stop. Retry completes the text with unsaved status. The file changes only after an explicit save. |

**D exercise · C1 C2 C7 C8.** Trace [page_action](../../desktop/src/book/pages.rs) through retry_input and settlement. A failure returns before a manual trial. The F5 route goes through retry_edit to resume, which has the saved stage and no page command. Inspect the original page IDs before interpreting any message. In disposable copies, ignoring the changed host first diverged at the parked retry on line 192. Restarting at Proposal instead of First diverged at the expected AfterGrowth failure on line 104. Each returned unexpected success and failed its test while a neighbouring control passed. A third copy tried to read the private ID directly from feedback. Rust rejected it with E0616. No disposable change entered the build.

## Where the original code went, CL01 through CL06

The comparison uses each closed predecessor and the corresponding source diff. The original files still have work to do.

| Slice | Destination | What moved out of the original and what stayed |
|---|---|---|
| [CL01](CL01_PAGE_ORDER.md) | New [page_order.rs](../../desktop/src/book/page_order.rs) | [pages.rs](../../desktop/src/book/pages.rs) gave up the saved Sequence, its default, initial order, validation and manual movement. Live availability and removal stay with page commands. |
| [CL02](CL02_PAGE_DRAFTS.md) | New [page_draft.rs](../../desktop/src/book/page_draft.rs) | Eight builders moved from pages.rs. They make blank pages, duplicate stories and fragments, renew identities and reconnect links. [Preparation](../../desktop/src/book/pages/preparation.rs) still assembles the trial. |
| [CL03](CL03_PAGE_REQUESTS.md) | New [page_feedback.rs](../../desktop/src/book/page_feedback.rs) and existing [pages/target.rs](../../desktop/src/book/pages/target.rs) | Feedback and reporting left pages.rs. The target file gained page_target, resolve_page and check_page. The page_action command still coordinates the request and trial. Across CL01 to CL03, pages.rs went from 327 physical lines to 72. |
| [CL04](CL04_EDITING_PERMISSION.md) | Existing [pending/access.rs](../../desktop/src/book/pending/access.rs) and [acceptance.rs](../../desktop/src/book/acceptance.rs) | input_work and has_input moved from pending.rs to access, joined by check_edit_boundary from [saving.rs](../../desktop/src/book/saving.rs). settle_before_change moved from saving to acceptance. Saving still handles files. No new production file. |
| [CL05](CL05_ACCEPTANCE_BINDINGS.md) | New [editor/restore.rs](../../desktop/src/editor/restore.rs) and existing [book/native.rs](../../desktop/src/book/native.rs) | Five restoration functions moved from [editor/publication.rs](../../desktop/src/editor/publication.rs), which keeps shared conversion, snapshots and view handling. Live::sync now delegates read-only preparation to prepare_sync in the same file and still installs the accepted revision. |
| CL06 | New [book/refusal.rs](../../desktop/src/book/refusal.rs) | [pending.rs](../../desktop/src/book/pending.rs) gave up first refusal evidence and retry validation. It keeps the shared editor scan and pending feedback. [acceptance/resume.rs](../../desktop/src/book/acceptance/resume.rs) keeps the next unfinished stage. |

The six new regression files add coverage without replacing older cases. [CL01](../../desktop/src/book/regression/cl01.rs), [CL02](../../desktop/src/book/regression/cl02.rs), [CL03](../../desktop/src/book/regression/cl03.rs), [CL04](../../desktop/src/book/regression/cl04.rs) and [CL05](../../desktop/src/book/regression/cl05.rs) sit together. [CL06](../../desktop/src/book/regression/page_baseline/pending/cl06.rs) uses the existing private pending-edit fixtures. The reviews record the reasoning, while the [searchable index](../plans/book-magazine/index.html) connects each decision to callers and tests.

## Verification and limits

The 567 development, 630 journal-enabled release and 23 standalone checks passed. The release run passed 879 cases plus the five isolated cases, including timing checks, run alone, preserving every one of the 881 previous test names. These selections overlap. Both strict lint runs, touched formatting, source maps, inventory, viewer script, tracker checks, build, dependency and binary checks passed. The release executable and symbols exclude the new test markers. Windows reported incremental cache notes during builds. No lint exceptions were added.

Ten compatibility exercises passed. Browser and EPUB comparisons accounted for 13 successes including twins and five expected refusals. The shipping build reopened the edited fixture with all eight page images identical. Its backup matched the prior file. Three preview outputs matched CL05. This covers the recorded fixtures, without claiming every possible composition, printer or design. The inventory covers 406 paths and the register links 103 decisions. Shared method names still need a reader to identify the correct type. CL06 adds no new permission rule and does not finish the separate BM06 programme row.

Evidence is in the sibling folder `verity-rebuild-worktrees/cl-06`. CL05's 1,645 review inputs matched. The starting manifest of 1,368 files has SHA-256 `d7ed53567122edc4178c96d5b464f9e615a7755ae682c6c764a271dd539574b9`. See start.txt, before.zip, archive.log, historical.diff, cases.json, tests-first.zip, build06.json, steps.txt, commands.txt, structural.log, challenge.log, privacy.log, verify.log, binaries.log, pixels.log and publish-reconcile.log. The review used focused.diff and the complete inputs in final.txt with the source archive final.zip. The closed tree including this record goes in closed.txt and closed.zip.

Shipping SHA-256 `955ea0fcf945de086ac7220179b131fcecaae737e12aafd4244f64f78331fc07`.

## Independent review

A fresh Claude Fable session reviewed CL06. The request and complete reply are in review06-request.txt and review06.json. Codex recomputed all 1,646 inputs and compared the source archive before recording the verdict. See verified-approval.log, verified-close.log and closing.log for the checks before and after this record, its file map entry and the status change.

> **APPROVE marking CL06 Done on final inputs SHA-256 `09674b41598bb3e6ead838c298475dd06e2fd942e410289f0ca534a2efb57376`** (final.txt), compared with the closed CL05 tree `d7ed53567122edc4178c96d5b464f9e615a7755ae682c6c764a271dd539574b9`.

The required digest match passed. The reviewer sampled logs and relied on Codex verification for the full suite, generated output and manifest. Two coverage limits remain. The two-story test distinguishes first frames and relies on the fixture for the rest of the active story. The altered page check affected every draft. The three new tests do not separately vary the number of changed editors. Keep the existing e04_retry_checks_each_original_binding_and_editor control and recheck those assumptions if the fixture changes. Neither finding blocked approval.

~~~text
Slice: CL06
Final inputs SHA-256: 09674b41598bb3e6ead838c298475dd06e2fd942e410289f0ca534a2efb57376
Claude decision: Approved
~~~
