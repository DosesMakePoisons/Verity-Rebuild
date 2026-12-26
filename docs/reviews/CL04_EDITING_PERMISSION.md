# CL04 · Who may accept an edit?

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decision register](../plans/book-magazine/decisions.tsv) · [Contract guide](../plans/CLEANUP_CONTRACTS.md)

John authorised CL04 only. Claude wrote the test cases and implementation in separate sessions. Codex checked the patch, corrected a comment and refined the test fixtures. Editing policy, stored publications, messages, page behaviour, retry evidence and the Book and Magazine programme remain unchanged.

## Where to look

A designer types a paragraph, then clicks Add Page. If the editor cannot accept that paragraph, the draft must stay available. Even a status line that says “Saved” cannot let Add use the refused text. When an edit has already been partly applied, Retry must continue only the outstanding work.

Previously the code for checking and settling an edit lived in [saving.rs](../../desktop/src/book/saving.rs), even for a page visit. The work query lived alongside draft evidence in [pending.rs](../../desktop/src/book/pending.rs). Four functions moved without changing their bodies or effective visibility.

| Decision | Placement and enforcement |
|---|---|
| PUB-103 · C1 C2 C7 | Move input_work and has_input to [pending/access.rs](../../desktop/src/book/pending/access.rs). A recorded stop takes precedence. Without one, a changed story count or the first changed active or parked editor means ordinary work. Keep changed_editors private in the parent because evidence capture and comparison share it. Status uses the same query. |
| PUB-104 and PUB-14 · C1 C7 C8 | Keep private_input, request and allowed in access. The adapter gathers one private owner and reads work. It translates a typed block through [edit_status](../../desktop/src/book/workspace/edit_status.rs). A shared borrow rules out ordinary writes. An error label is never read back as a decision. |
| PUB-105 · C1 C7 | Move check_edit_boundary beside request. It asks for File permission and drops a successful result without publishing. History, insert targeting, page follow-up and visits use it. The existing check_file_action name serves storage, closing and keyboard shortcuts plus direct tests. It delegates this same check and may be removed when those callers use the shared entry directly. |
| PUB-106 · C1 C2 C7 | Move settle_before_change beside retry_input in [acceptance.rs](../../desktop/src/book/acceptance.rs). This mutable entry asks for File permission and publishes only on Settle. It serves Save, backup completion, text and object changes, insert sessions, jumps and history. It cannot retry stopped work. |
| PUB-13 and PUB-20 · C1 C2 C7 C8 | Keep [decide](../../desktop/src/editing/permission.rs) and retry_input separate. The former uses plain values. The latter validates a permitted retry before settling the editor. [page_action](../../desktop/src/book/pages.rs) owns the current request and alone proceeds to the page trial. A refusal leaves that trial unstarted. |

The desktop depends on editing values and the current book and editor. The permission module takes no window, label, disk handle or document. The access module now imports its dependencies explicitly. It still needs Book and Editor to gather facts. The adapter also looks up refusal wording after the typed decision. Separating the entire session and its views remains later work.

## Conditions that look similar

[Workspace dispatch](../../desktop/src/book/workspace/actions.rs) handles a pending resize first. Only RetryEdit goes to resize recovery. Otherwise it checks cancellation and the command class. Page, File and Retry classes may reach their own checks. For Other, a stopped edit takes precedence over a held preview. The publication guard checks only recovery scope. Neither cheap guard scans parked editors or starts settlement. The full request separately rejects a pending resize except for Retry and checks cancellation before calling decide.

In the table, assume no private owner and no earlier refusal. These are the decisions before retry evidence is validated.

| Earlier work | File | Page | Explicit Retry |
|---|---|---|---|
| Clean | Proceed | Proceed | No pending edit |
| Ordinary typing | Settle | Settle | No pending edit |
| Unaccepted draft | Block | Check retry evidence | Check retry evidence |
| Partly accepted | Block | Block | Check continuation |
| Uncertain acceptance | Block | Block | Block |

- **Private input** · First match wins. Docket precedes a linked resize marked CancelFirst for Retry, then rotation, transform or gesture drag, active frame or adjusting tools, and finally an active field during recovery or a held preview. File checks private ownership even for ordinary typing. Page checks it in decide only for stopped work. For explicit Retry without a stop, NoRetry wins. With a stop, Docket and linked resize take priority over the scope decision.
- **Page eligibility** · [Request::check](../../desktop/src/book/pages/target.rs) separately checks workspace drag, frame and tools, plus gestures, transform and dock drags, protected definitions and the last manual page for Delete. A held preview also blocks. The command repeats eligibility and identity checks after typing and immediately before mutation. A dock hint cannot bypass them.
- **Preview** · [hold_preview](../../desktop/src/book/settlement.rs) distinguishes an active frame, adjusting tools, gesture, transform drag or field from the stored settlement state. A linked frame can require cancellation before Retry. The stored state can block ordinary dispatch while publication alone would allow it. Before release, a changed resize with active recovery refuses. Other pending input must publish before release.
- **Visit** · [prepare_visit](../../desktop/src/book/scroll/visit.rs) asks for the read-only File check and rejects held previews and missing destinations. It captures the page key and native slot, publishes when requested or when input exists, then checks order, key and slot again. A [missed visit](../../desktop/src/book/pages/follow_up.rs) also needs the current receipt. It refuses active drags, fields, preedit, outstanding input or proposals, an active frame, adjusting tools and held previews. These checks protect an already completed command from replay.

## Tests and diagnosis

[CL04 regression cases](../../desktop/src/book/regression/cl04.rs) use the existing desktop fixture. The helper add_with_display runs the actual Add command with a hidden or misleading message. Simulated stops establish the decision at each scope without manufacturing a retry receipt. The existing integration cases exercise real refusals and recovery.

- **D · Add appears available after interrupted typing** · Start with recovery_scope, input_work and private_input. In `cl04_dispatch_admits_routes_that_decide_and_publication_refuse`, an intentional change allowing Page to retry a partial edit first diverged at CheckRetry. The correct decision blocks. `cl04_admitted_page_route_cannot_add_over_stopped_work` checks all three scopes, page count, order, live document and retained stop. A fresh Add succeeds once the synthetic stop is cleared. `e01_display_cannot_grant_permission` and `a05_failed_input_is_not_a_manual_page_candidate` check real drafts. `live05_growth_resumes_once_no_manual_page_or_save` covers recovery.
- **Wrong reason when a field is open** · `cl04_private_owner_is_request_specific_and_preview_is_not_pending` caught a deliberately widened linked-resize branch. File incorrectly requested finishing a drag instead of confirming or cancelling the field. Inspect private_input before changing the label. `e03_private_input_precedes_all_file_routes` and `r1_05_private_drag_or_resize_blocks_all_page_commands` cover real controls.
- **Unexpected acceptance** · `cl04_boundary_checks_without_settling_ordinary_typing` compares the accepted document and story bytes before and after checking, then verifies the exact draft after settlement and a clean decision. `e01_visit_still_publishes_an_ordinary_paragraph`, `g2_visit_keeps_original_editor_until_its_input_is_accepted` and `gate08_first_refusal_on_each_file_route` exercise callers and refusal.

The mutation checks run one fault at a time in a disposable copy. The ordinary typing control passed in both. These examples do not exhaust every combination of concurrent private controls. The permission tests establish the current behaviour only. Adoption, restoration and recovery implementation remain with CL05 and CL06.

## Evidence and limits

The local evidence directory is `../verity-rebuild-worktrees/cl-04/` from the project root. The approved CL03 inputs matched all 1,630 entries. The 1,363-file starting manifest `start.txt` has SHA-256 `f4bcf97730e024a560f4ee75a30d7738b1e262b66f0cf94465f6e0ee392eeaed`. See `before.zip`, `archive.log`, `historical.diff`, `cases.json`, `build04.json`, `steps.txt`, `commands.txt`, `structural.log`, `challenge.log` and `verify.log`. The complete change is in `actual.diff` and the hand-edited changes in `focused.diff`. Review inputs are recorded in `final.txt` with the source archive `final.zip`. Status and map snapshots are separate. The closed tree including the dated review is in `closed.txt` and `closed.zip`.

The initial fixture expected the same message with and without a held preview. It now checks the extra Escape guidance. All 44 checks passed before and after the move. Strict lint then caught a deeply nested test. Extracting the display helper preserved the same assertions, verified by inlining it for comparison. The final tests in `tests-first.zip` ran again against the reconstructed CL03 code and the working tree. Both `baseline3.log` and `moved3.log` passed all 44. The final inventory refresh records the test extraction. One disposable fault initially failed to compile because it left a parameter unused. Narrowing it to File made it executable. The archived read-only fixtures were verified in place on the second run. All attempts are accounted for in `steps.txt`.

Strict development and release lint, touched formatting, reference checks, maps and viewer passed. Windows reported incremental cache notes. Ten archived compatibility probes passed. Publishing produced 13 successes and five expected refusals. Eight pages matched on reopen and three typography previews matched CL03. The [earlier compatibility limits](BM02_COMPATIBILITY.md) remain. The shipping executable matched its symbols and source dependencies, with no CL04 test markers. Its SHA-256 is `cfdee94aa737c0162c2d10de4132bc0af93ae78883476ccd378f14b46d0a925b`.

Development passed 560 in `checked-selection.log`. Journal-enabled release passed 623, ordinary release 872, isolated checks 5 and standalone editing 23. All 873 CL03 release names remain. The register follows 97 decisions across 402 paths.

## Independent review

A fresh Claude Fable session reviewed the actual changes, decision table, guards, tests, both baselines and the deliberate faults. See \`review04-request.txt\` and \`review04.json\`. The reviewer sampled caller lists and generated output and relied on Codex's checks for compatibility, publishing, images, binaries and remaining references. Codex independently recomputed the manifest and verified all 1,662 entries and the archive before recording approval. See \`verified-approval.log\`, \`verified-close.log\` and \`closing.log\`.

> **Verdict: APPROVE marking CL04 Done on final inputs SHA-256 `6d8ad4982f80aafd35d663939cc6ccd5c78d24c3bc24ee8902b3076c16ba631a`, against CL03 baseline `f4bcf97730e024a560f4ee75a30d7738b1e262b66f0cf94465f6e0ee392eeaed`.**

The review required an exact digest and archive match before closure. Both checks passed. No other blockers were raised. Only the status, dated review and file map entry changed after review.

~~~text
Slice: CL04
Final inputs SHA-256: 6d8ad4982f80aafd35d663939cc6ccd5c78d24c3bc24ee8902b3076c16ba631a
Claude decision: Approved
~~~
