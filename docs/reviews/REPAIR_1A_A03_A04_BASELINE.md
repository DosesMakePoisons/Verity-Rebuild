# Repair 1A · A03 and A04 first test checkpoint

**Claude approved the historical comparisons and isolated tests only. Live recovery remains blocked.** [Proposed repairs](../plans/REPAIR_1A_A03_A04.md) · [Acceptance plan](../plans/REPAIR_1A_A03_A04_TESTS.md) · [Planning review](REPAIR_1A_A03_A04_REVIEW.md) · [Earlier observations](REPAIR_1A3_ACCEPTANCE.md).

If typing creates a continuation just as you press Add, Verity can have the paragraph and the continuation in memory while the last saved file still has neither. A forced interruption at that point produced **Saved**. Retry was unavailable. No extra blank was inserted. A fresh Add placed it after the page then in view, before the continuation when the host was selected. Both choices preserved the words and the frame chain.

## Evidence from the current application

The tests preserve undesirable observations deliberately. They use disposable publications. A boundary stop asks what has already changed if execution ends here. It does not establish that a normal user can cause the interruption.

| Area | Observation and limit |
|---|---|
| [A03.1–2 · Editor and plan](../../desktop/src/book/regression/growth/release/interrupted.rs) | A forced stop before story acceptance left the draft stamp unchanged. Before host adoption it had changed, with old editor slots and no recorded growth step. Before history the slots had changed too. These synthetic exits bypass the real discard path. There is no recoverable return before recording history at that last point. A real host refusal or a torn user edit remains unproved. A separately injected slot swap produced a real validation error twice. The staged plan survived those errors. Preparing flow again discarded the proposed growth. |
| A03.3–4 · Partial acceptance | A forced stop just after linked installation reproduced false Saved with and without growth. The accepted document had changed, both dirty flags were clear and file bytes were unchanged. The next quiet publication skipped positions and pagination. With an invalid frame page injected into a second edited story, native row preparation returned the real Page error after linked growth. The parked story remained pending. Only the second failed attempt recorded a refusal. No claim of a naturally occurring missing frame. |
| A03 · Artwork and Add | An independent test change to the first page just before growth became part of the artwork observation. Capture ran without recording an artwork step. Preserve this reproducer. Whether real input can leave such an edit outstanding is open. The Add checks locate the linked story by ID after navigation and compare native, manual and displayed order. |
| [A04.1–5 · Finishing the work](../../desktop/src/book/regression/page_baseline/acceptance/interrupted.rs) | Nine forced stops after ordinary native acceptance trace the completed prefix of E06. Before history, Saved appeared on a changed document. Later stops retained history dirtiness. The quiet call drained queued previews but skipped unfinished changed-text steps. The original E06 check still covers first refusal, retry and interruption on entry to final sync. The shared-artwork fixture checks both sides of capture, propagation, one history entry, Undo, independent Redo and quiet repeats. It does not prove every negative capture case. |
| A04.6 · Advice | After shortening, the test caller can see eligibility. Stopping before review left a fresh review possible, but the next ordinary completion supplied no advice. No page was removed. |
| A04.8 · Contents | Before pagination there were eight pages. At entry to final sync, the ninth existed and the queue was empty. After final sync and on normal return the queue was [8, 8, 8]. It identified one page three times. The test compares slot and page key through the next call, which drains it. The ninth thumbnail was already empty. A visibly stale image and a real identity mismatch remain unproved. |

## What the isolated checks establish

The [model](../../desktop/src/editing/recovery_model.rs) and [its tests](../../desktop/src/editing/recovery_tests.rs) exist only in test builds. Each interruption repeats at the same operation, then moves to a later operation and eventually compares with the uninterrupted run. The model records each completed effect and verifies the resulting state on resume. The original refusal comparison rejects a legitimate post-growth state. The proposed check accepts it and detects independent changes to the stamp, slot, key, owner, history or parked editor. It keeps the block through first success, zero changed rows and Redo-only edits.

Other checks cover held artwork, duplicate and cold preview entries, checking the whole queue before clearing it, preserving a stored diagnostic and computing undelivered advice afresh. These are synthetic identities and effects. The model does not perform real layout or prove the desktop adapter can capture that evidence. It does not implement a withdrawal, a persistent journal record or an editor repair.

**G1 covers one projected desktop case.** The separate model checks different Page and Retry permissions for unadopted, partially adopted and uncertain work under the existing private owners. At the [desktop boundary](../../desktop/src/book/regression/page_baseline/pending/recovery.rs) all three deliberately project onto the same existing refused-work value with no refusal receipt. This exercises a shared file block and status. Distinct desktop messages, controls and recovery for each state remain unproved.

- Save, Save As, direct writes, rescue, legacy conversion, finish backup, normal Close, Open including the replacement dialog, and Save and Open shortcuts must return the exact pending reason. The tests check the fallback and translated message, zero prompt consumption and zero entries to the existing combined storage counter. They check file bytes and missing destinations. The prompt sentinel would fail on an unexpected dialog.
- After clearing the projection, positive controls use the same publication. Real writes enter storage. Save As and Open consume the expected test responses and change the associated file. Clean Close succeeds. Legacy conversion preserves its source. An injected incomplete backup can be finished. These controls calibrate the combined counter. They do not independently count each physical write.
- The journal tests cross this projection with four real interrupted storage attempts, keep the earlier success notice from changing the display, and check that primary and backup bytes and the attempt survive. Existing tests cover ordinary refusal, private controls, composition and backup consent. The new states still need those real event paths, separate warning assertions and a demonstrated safe exit.
- Two negative controls prove why the application must stay disconnected. Ordinary publication checks for a refusal receipt and currently passes without one. A Page request still gets permission to check retry even for partially adopted or uncertain work under this projection. A file block or a new label alone cannot protect the paragraph.

## Ownership to verify before connection

The local caller inventory is a source search, including definitions and test helpers. It is not a runtime coverage claim.

| Boundary | Where to check next |
|---|---|
| Editor and flow | [Input](../../desktop/src/input.rs) prepares the flow host. [Linked commitment](../../desktop/src/editor/editing.rs) accepts the story, adopts hosts, installs the plan and records history. Resize and editor construction also touch host or story acceptance. [Flow publication](../../desktop/src/book/native/gestures.rs) installs pages, observations, order, versions and text. |
| Native and derived work | [Acceptance adapter](../../desktop/src/book/acceptance.rs) calls [native sync](../../desktop/src/book/native.rs). Revision installation precedes version and queue updates. [Position refresh](../../desktop/src/book/threads.rs) drops destinations before rebuilding. Capture, pagination, fields, dirty comparison and review need distinct completion evidence. Opening also calls native sync directly. |
| Live and private callers | Check input, artwork, assets, fields, history, library, package, reading, settlement, transforms, saving and workspace commands. Separate [page preflight and later publication](../../desktop/src/book/pages.rs), [insert trial](../../desktop/src/book/insert/trial.rs), opening and combined-history rehearsal. Keep the original E07 ownership checks. |
| Navigation | [Focus](../../desktop/src/book/interaction.rs) exchanges editors before showing the page. Check direct Visit, automatic return, Docks, heading jumps, history and transform entry. [TD69](../TECH_DEBT.md#visiting-a-page-can-apply-pending-edits) stays open. |

**Next decision gate.** Prove that an outstanding edit blocks incidental publication, editor exchange and destructive preparation even when there is no refusal receipt. Require explicit Retry after any partial adoption. Keep a verified fresh page retry only for wholly unaccepted work. Prove A05b before enabling a new live pre-adoption block. Preserve the separate gates for manual command recovery, full G1–G4, R1.08 pagination, R1.18 with R4.07, emergency Close, proof and export. No debt item is closed.

## Independent review

Claude initially accepted the historical observations conditionally and withheld approval of the file evidence. The revised tests check each exact refusal, demonstrate matching successful operations and explicitly distinguish the single desktop projection from the three model states. They also label the forced editor cuts and stop at final sync entry after pagination.

On re-review Claude explicitly approved both the historical comparisons and the isolated model with limited synthetic G1 checks. Claude inspected the initial delta, selected revised files and recorded results, without executing the tests or independently verifying the hashes. The standalone compilation emits unused-code warnings because it excludes the desktop. The raw concurrent command log is preserved separately. The paired command record includes the successful release lint exit.

## Verification

The starting point was 48e827182e92e74628a7e1024b5d2003d90b4eee plus the [1A.3 changes](REPAIR_1A3_ACCEPTANCE.md). All 792 starting inputs matched. The final check compared 798 source and build inputs byte for byte against the start archive plus 13 changed Rust paths, including six new test files. The changed-input list SHA-256 is `ed96a08995faf255c85bc30ebddf12ef7fd56908f5fd46d033760572e7b351a1`. The earlier tests and all non-test code remain intact. Generated file and item maps were refreshed.

| Check | Result | Local evidence |
|---|---|---|
| Unmodified run and original observations | 134 focused checks passed before changes. Ten new comparison checks passed before modelling recovery. | baseline.log, comparison.log |
| Standalone editing | All 13 prior and 10 new checks passed with the Rust 2024 standalone test harness. The earlier test draft could not build until the proposed model existed. | rules-red.log, standalone.log |
| Journal-enabled desktop | 157 passed, including every original name and 23 additions | verified-focused.log |
| Default desktop selection | 107 passed, up from 85 | verified-default.log |
| Full release tests | 504 passed, 4 known failures, 5 run separately | revised-release.log |
| Separate release cases | 5 passed | verified-extra.log |
| Development and release builds, strict lint, formatting | Passed in both profiles where applicable | verified-build.log, verified-shipping.log, verified-lint.log, verified-release-lint.log |
| Isolation | Test markers absent from release executable. Interruption, model and synthetic state symbols present in the test build and absent from the shipping executable and matching symbols. Default feature tree excludes journal faults. | isolation.log, symbols.log, stripped.log, verified-feature-tree.log |

Counts overlap. The [four existing failures](REPAIR_1_BASELINE.md) are `r1_04_delete_eligibility`, `r1_04_delete_new_library_source`, `r1_04_late_add_focus_change` and `r1_04_late_move_endpoint_replaced`. Their original assertions remain intact. In the first revised release attempt Windows held the earlier test executable open. The subsequent build succeeded and the full suite ran against the rebuilt executable. The adjacent local folder `verity-rebuild-worktrees/repair-1a-a03-a04-baseline` holds the archives, commands.txt, caller inventory, delta, review responses and logs. The review did not authorise a release.
