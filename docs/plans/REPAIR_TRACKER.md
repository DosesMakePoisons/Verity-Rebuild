# Verity repair tracker

[Open the interactive tracker](repairs/index.html) · [Original group map](REPAIR_GROUPS.md) · [Technical debt](../TECH_DEBT.md) · [Alpha exit tests](ALPHA_DEFINITION_AND_EXIT_TESTS_2026-12-20.md)

**All 26 slices have scoped approval.** [The joint check](../reviews/REPAIR_23_JOINT.md) followed a correction, a blank page, a three-page table and a cancelled resize through interrupted work, Undo, Redo, Save and reopening. The separate Book and Magazine programme remains queued.

This is a proposed working order for the [four specified repairs](REPAIR_GROUPS.md). A slice is a reviewable piece of work, including a baseline or verification where it deserves its own evidence. The IDs below are tracking numbers. They do not rename the repair specifications. The [nine contracts](../TECH_DEBT.md#what-the-nine-provisional-contracts-cover) remain provisional. The 40 proposals are still proposals.

## Current position

- **12 earlier checkpoints** include three baselines and nine development steps. Some have narrow approvals, others have development evidence only. No whole repair has cleared all its tests.
- **26 of 26 slices have evidence and scoped approval.** 01–06 cover the Repair 1A sequence through the verified text recovery workflows. 07 investigates copy confirmation. 08 checks common desktop saving. 09 and 10 capture [original insert and resize behaviour](../reviews/REPAIR_09_10_BASELINES.md). 11 protects the page chosen for a command. 12 separates page preparation from acceptance. 13 covers pagination and rollback. 14 verifies the new Add entry. 15 separates the follow-up visit. 16 checks Add replay and saving. 17 checks the other manual page commands and reviews Repair 1. 18 checks private insert preparation. 19 checks installation and Undo ownership. 20 checks insert replay, reopening and interrupted Save. 21 covers resize cancellation and recovery. 24 records the revision and replay investigation. 25 records the Windows writer investigation with live antivirus timing unverified. 22 covers resize acceptance, interrupted Save and recovery. 26 covers table placement across automatic contents pages. 23 checks the three repairs together on the same revision. Counts do not estimate elapsed time or Alpha completion.
- **10 groups cover 40 proposals and 99 shortlisted blocks.** Some proposals are checks of an existing guarantee. Work outside Repairs 1–4 is listed by group below and still needs sizing. The broader Alpha programme, 73 debt entries and later Contract 10 are separate from the 26.
- **Latest evidence** comes from [joint verification](../reviews/REPAIR_23_JOINT.md). The release passed 846 tests plus five in isolation. The shipping executable matches the approved [table placement build](../reviews/REPAIR_26_TABLE_PLACEMENT.md). During [resize recovery](../reviews/REPAIR_22_RECOVERY.md) the full rerun passed 826 plus five in isolation. The [07 warning](../reviews/REPAIR_07_COPY_CONFIRMATION.md) recurred during package return. Its cause remains unknown. [Revision and replay](../reviews/REPAIR_24_REVISION_AND_REPLAY.md) and [Windows writers](../reviews/REPAIR_25_WINDOWS_WRITERS.md) retain open questions including consent, replay display, folder durability, junction compatibility and live scanner timing.

## Serial queue

**The repair queue is complete.** Claude approved 22, then 26, then 23. Leave the separate Book and Magazine programme queued. The 24 and 25 investigations are complete with live antivirus timing unverified.

For each check, name the owner of the rule, the facts each caller supplies and any remaining Book or Magazine assumptions. Use the [responsibility map](BOOK_AND_MAGAZINE_RESPONSIBILITIES.md) to record follow-up work. Keep changes to format ownership separate from these storage checks.

## Recommended sequence

Read the numbers as stable IDs. “After” records the proposed dependencies for finishing a slice. A shared review of files can cover several slices. Each change of behaviour still needs its own failing case, recovery check and review.

| When | Main work | Work that can run alongside | Why group it this way |
|---|---|---|---|
| Resize recovery | 22 done | Separate approval | Preserve each layout and prior work in verified copies. |
| File checks | 24 and 25 done | Separate reviews | Keep the open decisions in each investigation visible before relying on the results. |
| Contents placement | 26 done | Separate approval | Keep tables together by default and respect fixed positions. |
| Compare together | 23 done after 17, 20, 22 and 26 | Common file checks repeated on the same revision | One publication must survive the combined workflow. Keep platform checks separate. |

Retain both historical observations and the paired file checks from 07 when qualifying a writer. Capture missing insert and resize comparisons on the archived source before changing the corresponding route. Record separate findings for 24 and 25 even where the same files are used. The order is based on shared callers, consequences and risks. There are no measured duration estimates.

## Where one pass saves work

| Shared files | Plan together | Keep separate |
|---|---|---|
| [Acceptance](../../desktop/src/editing/acceptance.rs), [desktop adapter](../../desktop/src/book/acceptance.rs), [access](../../desktop/src/book/pending/access.rs) | 01–06 share one record of completed operations. Use the same active and parked story fixtures. | A04 finishes work. A03 establishes what entered the publication. A05b can withdraw only a verified unaccepted draft. |
| [Pages](../../desktop/src/book/pages.rs), [native identity](../../desktop/src/book/native.rs), [insert trial](../../desktop/src/book/insert/trial.rs), [artwork](../../desktop/src/book/art.rs) | 09, 11–14, 18–19 share page construction, identity, order and failure injection. Extract the behaviour-preserving part first. | Undo Add removes one blank. Undo a table removes the table and its own growth. Neither undoes earlier typing. |
| [Gestures](../../desktop/src/book/native/gestures.rs), [resize](../../desktop/src/editor/resize.rs), [editor history](../../desktop/src/editor/history.rs) | 02–03, 10, 21–22 compare the same hosts, selections, slots and Redo branches. | A proposed frame stays private. Once geometry was accepted, retry only unfinished work. |
| [Focus](../../desktop/src/book/interaction.rs), [visits](../../desktop/src/book/scroll.rs), [story history](../../desktop/src/book/native/reflow_history.rs) | 04, 15–16 share target checks and a failed navigation fixture. | Validate before mutation. A failed visit cannot repeat Add. Leave broad opening and unloading changes for later. |
| [Save](../../desktop/src/book/saving.rs), [journal](../../desktop/src/book/journal.rs), [installation](../../desktop/src/book/recovery.rs) | Reuse 08 with 16, 20 and 22. Pair R1.18 with R4.07, R2.17 with R4.08, and R3.12, .13 and .17 with R4.09. | Save confirms the actual revision. Test each writer independently. Keep X14 and Windows checks visible. |

The original audit links nine proposals to [opening](../../desktop/src/book/opening.rs) and five each to pages and native state, counting primary and supporting references. Opening is a large overlap, but changing residency first would change the assumptions behind recovery and Undo. Keep [the original atlas](RESPONSIBILITY_ATLAS.md) as historical evidence.

## Work queue

Use **Ready** for independent starts, **Waiting** for unfinished predecessors and **Held** for a decision. Use **Active** once work starts, **Review** when evidence is ready and **Done** only after the exit check and required review. Paths start at `desktop/src/` except for `crates/`. Tests are references to the plans, including their variants. A reference does not claim a pass.

| ID | Group | Slice | Kind | State | After | Checks | Files | Exit and evidence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 01 | Recovery | Build A04 completion in isolation | Isolated build | Done | — | A04.1–8 G1 | `editing/completion.rs` `editing/acceptance.rs` `book/acceptance.rs` `book/acceptance/isolated.rs` `book/native.rs` | Stop after each completed operation. Resume only what remains, including any previews queued by final sync. Keep warning policy unchanged. Live A04.1–8 variants, G1, queue identity and genuine sync failure remain open. [Isolated checks](../reviews/REPAIR_01_A04_COMPLETION.md) |
| 02 | Recovery | Hand off linked text and growth | Isolated build | Done | 01 10 | A03.1–5 A04.7 | `editor/editing.rs` `book/native/gestures/adoption.rs` `book/acceptance/isolated/handoff.rs` `book/acceptance/isolated.rs` | [Isolated handoff](../reviews/REPAIR_02_A03_HANDOFF.md) keeps the paragraph and its actual pages while a second story waits. Undo the first sheet’s artwork independently. Live recovery, measurement retry and withdrawal remain open. |
| 03 | Recovery | Give an unaccepted draft a safe exit | Isolated build | Done | 02 | A05b A03.5 | `editor/boundary.rs` `book/acceptance/isolated/withdrawal.rs` `book/native/gestures/adoption.rs` | Retry one stale measurement or withdraw one verified linked replacement. Preserve both history branches, selection and other work. Refuse withdrawal after adoption. Keep real input and command guards open. [Isolated checks](../reviews/REPAIR_03_A05B_WITHDRAWAL.md) |
| 04 | Recovery | Check callers before they change anything | Guard | Done | 02 | A05 G2 TD69 | `book/interaction.rs` `book/native/reflow_history.rs` `book/scroll/visit.rs` `input.rs` | [Caller checks](../reviews/REPAIR_04_CALLERS.md) protect the old editor and page on refusal and separate unfinished Add from a completed page with a failed visit. TD69 and full live G2 coverage remain open. |
| 05 | Recovery | Connect recovery to live input | Build | Done | 03 04 08 09 10 | A03 A04 A05 A06 A07 A08 A09 G1 G2 G3 J11 | `book/pending/access.rs` `book/acceptance.rs` `book/workspace/edit_status.rs` `book/saving.rs` | [Live recovery](../reviews/REPAIR_05_LIVE_RECOVERY.md) preserves pending text, supports copy and verified retry, and limits withdrawal to an unaccepted linked edit. F5 cannot replay Add or Save. Both warnings remain visible. End-to-end verification stays in 06. |
| 06 | Recovery | Verify Repair 1A end to end | Verify | Done | 05 | A01–10 A03.6 G1–4 R1.02–03 | `book/regression/page_baseline/pending/end_to_end.rs` `book/regression/page_baseline/pending/controls/recovery.rs` | [End-to-end verification](../reviews/REPAIR_06_END_TO_END.md) covers the false Saved regression, repeated stops, page 4 and continuation placement, backup consent, Undo, Redo and fresh process reopen. Late changes of target and eligibility are covered by 11. |
| 07 | Evidence | Investigate both unconfirmed copies | Check | Done | — | X14 F06–08 R4.12 R4.16 | `book/recovery.rs` `book/package/tests.rs` | [Copy confirmation](../reviews/REPAIR_07_COPY_CONFIRMATION.md) compared both earlier workflows with current code. A held reader reproduced refusal and a fresh destination succeeded. The historical cause remains unknown. Preserve confirmation and escalate any unsafe result. |
| 08 | Evidence | Complete the common desktop save checks | Check | Done | — | R4.01–06 R4.10–12 J01–13 F01–08 F13–14 | `book/saving.rs` `book/journal.rs` `book/recovery.rs` | [Common checks](../reviews/REPAIR_08_COMMON_SAVE.md) counted zero writes on refusal through desktop routes, including toolbar, window Close, drags and rotation. 05 repeated the checks with live records. Keep the wider platform gaps open. |
| 09 | Evidence | Capture insert behaviour before shared changes | Partial baseline | Done | — | R2.01–15 R2.17–18 S.01–02 | `book/insert.rs` `book/insert/trial.rs` `book/pages.rs` | Record one- and multi-part controls, failed growth, model retention and rollback. Preserve the copying baseline. Record the current R2.16 placement without adopting it. Remaining R2 and S.01–02 variants go to 12 and 18–20. [Insert baseline and remaining variants](../reviews/REPAIR_09_10_BASELINES.md) |
| 10 | Evidence | Capture resize behaviour before shared changes | Partial baseline | Done | — | R3.01–17 S.03 | `editor/resize.rs` `book/native/gestures.rs` `input.rs` | Record successful, cancelled and interrupted gestures, including earlier typing and Redo depth. Both faults were injected. Replaced hosts, exact Redo and remaining R3 and S.03 variants go to 21–22. [Resize baseline and remaining variants](../reviews/REPAIR_09_10_BASELINES.md) |
| 11 | Pages | Reject a changed page target | Guard | Done | 06 | R1.01–05 A03.6 | `book/pages.rs` `book/pages/target.rs` `book/docks/sheets.rs` `book/workspace/search/catalog.rs` | [Page target review](../reviews/REPAIR_11_PAGE_TARGETS.md) covers all four original failures, reflow, both Move endpoints, search, thumbnail dragging and refusal during gestures. Repeat the last check at installation once it exists. |
| 12 | Pages | Extract shared page preparation | Move | Done | 11 09 | R1.06–07 R1.19 R2.02 R2.10 R2.12 | `book/pages/preparation.rs` `book/pages.rs` `book/insert/trial.rs` `book/regression/page_baseline/acceptance/trial/preparation.rs` | [Shared preparation](../reviews/REPAIR_12_PAGE_PREPARATION.md) covers a blank, a three-part table, editor and snapshot failures, rollback and replay. 13 checks the two later Add failures found here. Keep them covered through 14. |
| 13 | Pages | Keep pagination changes private until verified | Build | Done | 12 | R1.07–09 R2.14 S.04 | `book/overflow/outcome.rs` `book/overflow.rs` `book/pages/trial.rs` `book/insert/trial.rs` `book/acceptance.rs` | [Pagination and rollback](../reviews/REPAIR_13_PAGINATION.md) covers failed appends, order rebuilds, final sync, standing warnings, changed tables and linked cancellation. See 17 for the remaining page warning variants. |
| 14 | Pages | Accept Add with exactly one history entry | Build | Done | 13 | R1.10–13 R1.19 | `book/pages/trial/add.rs` `book/art.rs` `book/art/add.rs` `book/pages/trial.rs` | [Add history](../reviews/REPAIR_14_ADD_HISTORY.md) verifies one fresh step, the added page and all three orders. Refusal preserves both stacks and accepted input. Further generated changes require separate proof. |
| 15 | Pages | Retry a failed visit independently | Build | Done | 14 | R1.14–15 R1.23–24 R1.26 TD69 | `book/pages/follow_up.rs` `book/scroll/visit.rs` `book/interaction.rs` `book/art/undo_add.rs` | [Visit recovery](../reviews/REPAIR_15_VISIT.md) keeps earlier work, retries only the same destination and guards the separate Undo offer. Keep independent routes under TD69. |
| 16 | Pages | Prove Add replay and interrupted Save | Verify | Done | 15 08 | R1.16–18 R1.25 R4.07 | `book/art/replay.rs` `book/pages/trial.rs` `book/overflow/outcome.rs` | [Add replay and interrupted Save](../reviews/REPAIR_16_ADD_REPLAY.md) checks both directions, later growth, conflicts and recovery after Save stops. |
| 17 | Pages | Extend the page rules and review Repair 1 | Build | Done | 16 | R1.20–22 R1.04 R4.07 | `book/pages/trial/command.rs` `book/art/add.rs` `book/art/replay.rs` `book/overflow/outcome.rs` | [Manual commands and Repair 1 review](../reviews/REPAIR_17_PAGE_COMMANDS.md) covers native and legacy actions, contents warnings and replacements, protected pages and no-op Redo. Keep wider navigation and the joint workflow separate. |
| 18 | Inserts | Prepare an insert privately | Build | Done | 09 12 | R2.01 R2.03 R2.07–11 | `book/insert.rs` `book/insert/target.rs` `book/insert/session.rs` `book/insert/dialog.rs` `book/insert/editor.ps1` | [Private preparation](../reviews/REPAIR_18_INSERT_PREPARATION.md) checks the page and every physical member. Correct one cell or cancel without losing earlier work. Unchanged Apply preserves Redo. Stale requests require a fresh selection. |
| 19 | Inserts | Install the whole table or none of it | Build | Done | 18 16 | R2.02 R2.04–06 R2.12–15 S.01–02 | `book/insert/trial.rs` `book/insert/trial/placement.rs` `book/insert/trial/pictures.rs` `book/art/install.rs` | [Insert installation](../reviews/REPAIR_19_INSERT_INSTALLATION.md) verifies one matching Undo entry, picture rollback, growth and shrinkage. Undo leaves the earlier blank and typed continuation intact. |
| 20 | Inserts | Verify insert replay and interrupted Save | Verify | Done | 19 08 | R2.17–18 R4.08 S.05–06 | `book/art.rs` `book/art/insert_replay.rs` `book/insert/session.rs` `pointer.rs` `book/regression/page_baseline/acceptance/trial/tables.rs` | [Insert replay](../reviews/REPAIR_20_INSERT_REPLAY.md) verifies both directions of history, one whole table after reopening, display retry and 28 interrupted Save cases. |
| 21 | Resize | Make cancellation recoverable | Build | Done | 06 10 | R3.01–10 R3.17 | `editor/resize/cancel.rs` `book/native/gestures.rs` `book/settlement.rs` `input/frame.rs` | [Resize cancellation](../reviews/REPAIR_21_RESIZE_CANCELLATION.md) keeps the original frame through repeated failures. A late release cannot accept the preview. F6 restores unsaved text and history even if Retry Cancel keeps failing. |
| 22 | Resize | Verify resize acceptance and interrupted Save | Verify | Done | 21 08 | R3.11–17 R4.09 S.03–04 | `editor/resize.rs` `book/native/gestures/rescue.rs` `book/resize_recovery.rs` `input/frame/sync.rs` | [Resize and Save](../reviews/REPAIR_22_RESIZE_ACCEPTANCE.md) and [recovery](../reviews/REPAIR_22_RECOVERY.md) verify independent copies, interrupted installation, reopened histories and a safe exit. |
| 23 | Joint | Check all three repairs on one revision | Verify | Done | 17 20 22 | S.01–06 R4.07–09 G4 | `book/regression/page_baseline.rs` `book/regression/linked_editing.rs` `book/regression/journal_retry.rs` | [Joint verification](../reviews/REPAIR_23_JOINT.md) compares clean and interrupted runs, automatic contents placement, the untouched appendix, proof pixels, reopened history and the repeated file checks. Platform limits and the 07 warning remain open. |
| 24 | Storage | Verify revision identity and replay | Check | Done | — | R4.13–15 TD03 TD05 TD06 | `crates/record/src/write.rs` `crates/door/src/story.rs` `book/native/combined.rs` | [Revision and replay](../reviews/REPAIR_24_REVISION_AND_REPLAY.md) verifies the investigation only. TD03 and TD06 remain Partial. TD05 remains Open. A partial view cannot establish current output. |
| 25 | Storage | Check each Windows writer | Check | Done | 07 24 | R4.16–18 TD08 TD09 U1 | `crates/record/src/write.rs` `book/recovery.rs` `book/journal.rs` | [Windows writers](../reviews/REPAIR_25_WINDOWS_WRITERS.md) records R4.16–18 and U1. Live antivirus timing is unverified. The missing Record folder finish and desktop junction refusal remain unresolved. |
| 26 | Inserts | Keep tables together across contents pages | Build | Done | 19 | R2.16 TD70 | `book/insert/trial.rs` `book/overflow.rs` | [Table placement](../reviews/REPAIR_26_TABLE_PLACEMENT.md) keeps automatic contents behind the table, respects fixed positions, offers a different start and preserves explicit exceptions. Earlier files retain their order. |

## Recorded checkpoints

These are earlier pieces of evidence. A baseline establishes behaviour, including defects. A development checkpoint records a bounded implementation. Follow its linked evidence for approval limits.

| Checkpoint | Kind | Result | Limit or purpose |
| --- | --- | --- | --- |
| 4A | Baseline | [Save and recovery risks](../reviews/REPAIR_4A_BASELINE.md) | Reproduced unsafe whole-file replacement and failed journal retry. |
| 4B.1 | Development | [New filenames for whole files](../reviews/REPAIR_4B_1_ALPHA_IMPLEMENTATION.md) | Keep an occupied name safe. Ordinary journal Save still appends. Replacement stays deferred under TD71. |
| 4B.2 | Development | [Journal retry and file protection](../reviews/REPAIR_4B_2_IMPLEMENTATION_REVIEW.md) | Protect the open file and separate a storage retry from replaying an edit. The follow-up below covers earlier conditions. |
| 4B.2a | Development | [Save with unfinished input](../reviews/REPAIR_4B_2A_IMPLEMENTATION_REVIEW.md) | Closed the immediate conditions for starting Repair 1. Broader file and platform checks remain. |
| R1 | Baseline | [Page commands](../reviews/REPAIR_1_BASELINE.md) | Recorded the original Add behaviour and four failing changed-target cases. Retain the failing assertions. |
| 1A | Development | [First synchronisation](../reviews/REPAIR_1A_FIRST_SYNC.md) | Protect an ordinary refused draft and its saved status. Live partial acceptance remains open. |
| TD72 | Development | [Docket exit](../reviews/REPAIR_1A_TD72_EXIT.md) | Cancel the field without losing the paragraph. Verified on the recorded routes. |
| TD73 | Development | [Other editing controls](../reviews/REPAIR_1A_TD73_EXIT.md) | Keep a private gesture separate from text recovery, including cancellation and history. |
| 1A.2 | Development | [Decisions and presentation](../reviews/REPAIR_1A2_DECISIONS.md) | Separate the editing decision from the wording shown in the workspace. |
| 1A.3 | Development | [Acceptance and rollback](../reviews/REPAIR_1A3_ACCEPTANCE.md) | Separate the acceptance sequence and preserve exact ownership of a refusal during rollback. |
| A03+A04 | Baseline | [Interrupted acceptance](../reviews/REPAIR_1A_A03_A04_BASELINE.md) | Reproduced false Saved under interruption and unfinished previews. Verified the isolated model within its limits. |
| Access | Development | [Shared recovery permissions](../reviews/REPAIR_1A_RECOVERY_PERMISSIONS.md) | Protect known stops even without Retry. Partial and uncertain states are still simulated. |

## Proposal coverage

Each proposal has one primary group. Contract numbers here refer to the nine provisional agreements. Proposal A03 and A04 concern discovery and measurement. Repair 1A tests A03 and A04 concern editing. A suggested touchpoint does not complete an entire proposal.

| Original group | Proposal IDs | Contracts | Touchpoints | Remaining scope |
| --- | --- | --- | --- | --- |
| Page commands and contents recovery | C14 C15 C13 C17 C08 | 1 3 6 7 8 | 01–06, 11–17 | Share preparation and revalidation. Separate accepted typing, manual changes, pagination recovery and visits. Keep TD69 open beyond the tested routes. |
| Inserts and pictures | C04 C05 C06 C07 | 1 2 6 7 8 | 09, 12, 18–20, 26 | Exercise inserts as the second page-builder caller. Scope photo replacement and the two dialog scripts separately. Check the approved table placement separately. |
| Resize and continuation layout | C10 C09 | 1 2 5 6 7 | 02, 10, 21–22 | Share story bindings and host evidence. Cancel the private resize before reusing its hosts. Defer width conventions to the format work. |
| Story identity, page storage and order | A01 A02 A13 A14 A21 | 1 2 4 7 8 | 11–12, 16–17 | Isolate legacy order translation while protecting IDs. Scope project story ownership and spent identifiers before changing residency or durable history. |
| Saving and replay | A15 A16 C18 | 7 8 | 07–08, 16, 20, 22, 24–25 | Reuse revision and failed-write evidence. Keep desktop history, Record replay and a future chronological journal distinct. |
| Opening, focus and loading | A12 A17 A18 A19 C11 C12 | 2 3 4 5 7 8 | 04, 15, then design | Combine file recognition, validation, view selection and editor restoration in one design pass. Prove a cover with no text. Require dependency and history evidence before unloading pages. |
| Studio review and replay | C01 C02 C03 | 1 6 7 | 12–16 as reference | Compare private preparation, acceptance and replay together. Retain existing guarantees. Change Studio only for a demonstrated gap. |
| Existing storage format | A05 A06 A07 A08 A09 A10 A11 | 2 7 8 | 24–25 as checks | Build one old-file corpus for all representation checks. Decide any grammar, numbering or compatibility change separately. |
| Edition delivery | C16 | 3 8 9 | Separate investigation | Stage both outputs from one approved revision. Fail the second write. Reuse file evidence and preserve the existing edition. |
| Other safeguards | A03 A04 A20 C19 | 5 6 7 8 9 | 07 for X14 evidence | Keep discovery, physical units, package compatibility and gap Redo as four separate checks. The two copy observations do not establish a package defect. |

## Decisions and outstanding scope

- **R2.16 / TD70** is complete for table placement on contents pages. General locks and future format defaults remain separate. Earlier applications may drop the placement choice on Save.
- **TD71** keeps deliberate replacement after Alpha. Use a new filename for a whole file. F09–12 stay deferred. Ordinary journal Save retains its current behaviour.
- **TD69** remains open. A visit can apply pending edits. Verify ordinary visits, manual follow-up, hidden-parent return, failed visits and retry separately. Keep permanent recovery, emergency Close, output and platform checks visible.
- **Beyond these slices** come cross-Docket story ownership, the dependency index, independent hot views, cold-page history, format ownership and overrides, alternative histories, the Witness Diary and protected proof. Scope those against the nine contracts before estimating them. Keep extensions and AI under deferred Contract 10.
- A new unsafe result, duplicate effect, work loss, changed file meaning or unverified history transition stops that route. Preserve the failing example. A passing repeat does not erase the first observation.

## Plans and evidence

| Area | Governing material |
|---|---|
| Repair 1A | [Input and A05b](REPAIR_1A_PENDING_INPUT.md) · [A03/A04 order](REPAIR_1A_A03_A04.md#safe-order) · [Cases and G1–4](REPAIR_1A_A03_A04_TESTS.md) · [Extraction evidence](../reviews/REPAIR_1A3_ACCEPTANCE.md) |
| Repair 1 | [Page commands](REPAIR_1_PAGE_COMMANDS.md) · [Planning review](../reviews/REPAIR_1_PAGE_COMMANDS_REVIEW.md) |
| Repairs 2 and 3 | [Technical inserts](REPAIR_2_TECHNICAL_INSERTS.md) · [Resize](REPAIR_3_RESIZE_CANCELLATION.md) · [Shared tests](REPAIRS_1_TO_3_SHARED_CONTRACT.md) · [Placement condition](../reviews/REPAIRS_2_AND_3_REVIEW.md) |
| Repair 4 | [Investigation](REPAIR_4_SAVING_AND_RECOVERY.md) · [Installation](REPAIR_4B_1_SAFE_FILE_INSTALLATION.md) · [Journal](REPAIR_4B_2_JOURNAL_RETRY.md) · [Remaining evidence](../reviews/REPAIR_4B_2A_IMPLEMENTATION_REVIEW.md) |
| Ownership | [Architecture decisions](REPAIR_ARCHITECTURE.md) · [Book and Magazine map](BOOK_AND_MAGAZINE_RESPONSIBILITIES.md) · [Original proposal groups](REPAIR_GROUPS.md) |

## Maintaining the tracker

Edit the tables in this file. Keep IDs stable. When a slice finishes, attach its implementation and review evidence in the final column, update successor states and revise the summary and recommended sequence. Keep the baseline checkpoints as history. Rebuild the offline view with `python -B docs/plans/repairs/refresh.py` from the repository root. The browser filters do not change progress.

The starting baseline was the [reviewed permission checkpoint](../reviews/REPAIR_1A_RECOVERY_PERMISSIONS.md), including local changes over `48e8271`. The source and build inputs matched that checkpoint when this queue was prepared. This is a planning record. The tracker records approvals only within the scope of the linked reviews. It changes no technical debt status or release decision.
