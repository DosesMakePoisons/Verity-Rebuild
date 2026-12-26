# Verity cleanup · who owns each decision?

**Paused · 23 December 2026 · CL23 complete.** Book and Magazine remain paused. Fable proposed the sequence of responsibilities. Codex checked the page route and split the larger proposals into smaller reviews.

[Worked example and enforcement record](CLEANUP_CONTRACTS.md) · [Find a function, caller or test](book-magazine/index.html) · [Original BM tracker](BOOK_AND_MAGAZINE_TRACKER.md) · [Separate project creation requirements](PROJECT_CREATION.md)

A maintainer following **Add Page** should find the request, the rule that can refuse it, the operation that changes the publication, the point where the change sticks and the test for a failed visit. A maintainer changing the wording should be able to leave all those rules alone. Apply that standard to every publishing command, including indirect callers, recovery and output.

## Where code belongs

Group by the decision that would have to change. Within that subject, keep the following responsibilities distinct. These are questions for placing code. They do not prescribe a folder per layer.

| Responsibility | Owns and may change | May ask for | Must leave to others |
|---|---|---|---|
| Publication facts | Document owns identities and authored content. The session owns the accepted revision and editor bindings. | Valid values and existing Document and Door operations | View selection, disk claims and new design policy |
| Rules | One named decision over the necessary facts, with a result or reason for refusal | Plain values, identities, existing policy and measurements | Prompts, writes to live work and duplicate permission in a caller |
| Command | Capture intent, settle prerequisites, prepare a candidate, verify and accept or restore it | Rules, session, history and narrow service interfaces | Writing window state or certifying storage itself |
| History and storage | History owns cause, entry and replay. Storage owns verified bytes, revision and recovery evidence. | Document facts, existing Record and Door boundaries and platform results | Choosing whether to discard work, changing a draft or granting a command |
| Desktop and outside services | A view owns focus, drafts in controls and feedback. Adapters own file, system and renderer calls. Assembly supplies implementations. | Checked commands, verified snapshots and explicit replies | A second permission rule, an independent revision or implicit retry of a completed edit |

Draw the **call path** and the **permitted dependencies** separately. A command can ask for a file through an interface without making the policy depend on a Windows dialog. Apply the [existing dependency rules](../BUILD_GUIDE.md#9-the-parts-and-what-each-may-use) and check the actual manifests and callbacks. Keep format-specific values visible at their source. Shared operations should eventually consume those values without asking which preset was selected.

- Keep cooperating helpers near the decision. Extract a helper when it has a distinct purpose, writes different state or is genuinely shared. Leave a cohesive operation readable from top to bottom. Apply the [function and file rules](../CODE_STANDARD.md#5-functions).
- For every touched function choose **stay**, **move**, **split** or **retire** and give the reason. Include private helpers, callbacks and tests. Record simple helpers together under their parent. A file may contain several decisions.
- Start with a body-preserving move and explicit imports. Review any narrowing of inputs or change in control flow separately. Use the smallest visibility required. Reject new global helpers, generic managers, chains of forwarding calls, and a replacement for Book with the same powers. Give each temporary bridge its callers, forbidden writes and removal check.
- Preserve current formats, saved data, defaults, messages, history and refusal behaviour. A desired change goes to a separate brief. If existing behaviour looks wrong, capture the reproducer and stop the affected move before changing the rule.

## Taking responsibilities out of Book

Use [the current Book fields and functions](../../desktop/src/book.rs) to find actual writes. The following are candidates to test one decision at a time. A move is incomplete if the old caller can still make the same decision independently.

| Current examples | Boundary to prove |
|---|---|
| doc, live, editors, failed_input, resume | CL04–06 distinguish a draft from accepted work. Only the acceptance route may adopt it. Restore and refusal must preserve the correct binding. |
| order, positions, pagination, destinations, inline | CL01, CL07 and CL16–17 separate stored slots, derived reading order and destinations. Name who invalidates each derived value and which revision rebuilds it. |
| page, browse, docks, missed_visit, gesture, transform | CL08, CL15 and CL21 keep window and gesture state local. A pending visit refers to an already accepted result. |
| art, history_dirty, saved_pages, dirty | CL07, CL09 and CL13 distinguish a history effect from an acknowledged disk revision. Trace every set and clear, including rollback. |
| writer, storage, optional, disk_hash, file_identity | CL11–13 keep evidence of the opened file and verified replacement with storage. A chooser supplies a destination only. |
| import_photo, decode, images, metadata, doc.assets | CL18–19 distinguish placement, preview and original bytes. A decode or selection failure must leave all three consistent. |

On each move identify the smallest capability the caller needs. Replace direct writes with the responsible operation where that improves enforcement. Prove that the former caller has lost the authority, then retire its bridge. A method moved to another file can still mutate all of Book. Such a move earns a readability improvement only until a narrower boundary is demonstrated.

## Serial tracker

Read down the table. Each row waits for approval of the previous row. **PUB** lists primary inspection assignments in the [existing register](book-magazine/decisions.tsv), using the numeric part of each ID. Other callers and affected decisions still need checks. A primary inspection can conclude that the current owner is right. The final row revisits all routes.

| ID | Responsibility and proposed work | PUB | Observable check before and after | State | Tests | Claude | Evidence |
|---|---|---|---|---|---|---|---|
| CL01 | Saved page order. Group the stored sequence, validation and initial order. Leave the live placement guard in target. | 91 93–95 | Move a page, reopen, then challenge a stale order. Preserve the newer sequence. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL01_PAGE_ORDER.md) |
| CL02 | Page drafts. Group blank and copy construction, story fragments, remapped IDs and links. Keep batch installation in preparation. | 25 96–99 | Duplicate a linked frame. Refuse a bad copy without leaking an ID or story. Compare blank geometry. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL02_PAGE_DRAFTS.md) |
| CL03 | Page requests. Keep page_action readable. Locate target checks with Request and feedback with presentation. | 19 90 100–102 | Add after typing through the dock and search. Change focus before mutation. Keep accepted typing. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL03_PAGE_REQUESTS.md) |
| CL04 | Editing permission. Keep decide authoritative for editing. Compare the distinct page, pending, preview and visit guards condition by condition. | 13 14 20 103–106 | A display hint cannot authorise an edit. Refused input cannot seed a page. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL04_EDITING_PERMISSION.md) |
| CL05 | Acceptance and bindings. Trace sync, accept_with and restore_bound. Isolate accepted revision changes from editor and view state. | 07 08 64 107–109 | Compare ordinary and bound text. Refuse incomplete placement without claiming adoption. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL05_ACCEPTANCE_BINDINGS.md) |
| CL06 | Interrupted editing. Keep evidence of the original draft, retry validation and resume beside the operation they protect. | 15–18 110–112 | Interrupt after growth. Retry only the outstanding work once. No implicit Add or Save. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL06_INTERRUPTED_EDITING.md) |
| CL07 | Page trial. Keep preparation, publication, table protection and history acceptance in order. Identify the checkpoint shared with replay. | 21 22 92 113–115 | Break final layout or attachment. Restore all trial effects and retain prior typing. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL07_PAGE_TRIAL.md) |
| CL08 | Visits and follow-up. Separate planning a destination from showing it. Keep missed requests and their one-use choices with navigation. | 09 10 23 24 116–119 | Fail a visit after Add. Retry shows the same page. Reject a stale request. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL08_VISITS.md) |
| CL09 | History. Group replay and rollback with their state. Keep story, artwork and missed-Add eligibility distinct. | 31–33 120–123 | Undo linked growth after unrelated artwork. Refuse stale Undo and preserve both stacks. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL09_HISTORY.md) |
| CL10 | Launch and examples. Inspect the existing launch, file and Tideline boundaries. Keep the BM03 split where it holds. | 04–06 63 77–80 124–127 | A typo reports the requested path. Sample links and fresh work remain separate. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL10_LAUNCH.md) |
| CL11 | Reading existing work. Separate container detection, metadata, version checks and binding from launch. | 01 11 12 53 54 71 73 74 128–131 | Reopen legacy and journal copies. Compare opaque records. Refuse bad seals and gaps as today. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL11_READER.md) |
| CL12 | Journal and outside changes. Keep replay and replacement in Record, extension checks in Door and external consent with its caller. | 02 03 68–70 72 76 132–135 | Compare an outside partial edit with a complete Save. Preserve unrelated parts and refuse stale evidence. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL12_JOURNAL.md) |
| CL13 | Save and recovery. Separate store, original checks, verified install, reconciliation and marking saved. Keep drive checks at the platform edge. | 34–37 60 65 136–139 | Compete for a filename and interrupt replacement. Reopen and compare revision, dirty state and redo. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL13_SAVE.md) |
| CL14 | Page and text conventions. Locate existing page_size, fits and paragraph_style facts. Keep controls separate from measurements. | 26 27 62 140–144 | Compare legacy counts, frame edges, indents and Undo. Keep both existing indent paths. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL14_CONVENTIONS.md) |
| CL15 | Resize. Separate private drag geometry, commit or cancel, and recovery of conflicting layouts. | 28 29 145–151 | Cancel, commit and undo. Rescue all candidates before opening a recovered copy. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL15_RESIZE.md) |
| CL16 | Composition. Keep continuation decisions, pagination and rollback together. Identify consumers of a settled order. | 30 152–158 | Exercise growth and the existing pass limit. Compare restored pages and the diagnostic. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL16_COMPOSITION.md) |
| CL17 | Folios and links. Isolate legacy numbering inference. Share the confirmed reading table and stable link targets. | 39 40 75 159–163 | Move two identically titled destinations. Verify target identity, printed number and missing-link response. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL17_FOLIOS.md) |
| CL18 | Objects and definitions. Group object eligibility and shared-definition validation separately from gestures and local placement. | 41 55–57 164–169 | Reject mixed selection. Change a linked style, preserve local pictures, undo and reopen. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL18_OBJECTS.md) |
| CL19 | Pictures and packages. Separate import, original bytes, preview decode, caption exchange and full-resolution processing. | 42–44 66 67 170–174 | Compare original and preview, reject a stale caption and check Duotone against the original. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL19_PICTURES.md) |
| CL20 | Technical inserts. Separate the dialog from submission, placement, trial installation and protection of neighbouring tables. | 45–48 59 175–180 | Cancel, resubmit unchanged and force a placement failure. Preserve the draft, history and protected neighbours. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL20_TECHNICAL_INSERTS.md) |
| CL21 | Desktop routing. Group dispatch, captured search targets, field edits, dialog replies and close consent by their actual decisions. | 38 49 50 58 61 181–188 | Compare available entry points. Reject stale search, discard nothing on Cancel and require existing close consent. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL21_DESKTOP_ROUTING.md) |
| CL22 | Proof and reading output. Keep live proof eligibility separate from the sealed file used for a reading edition. | 51 52 189–194 | Compare page order and unresolved fields. Check the source revision or seal and omit view overlays. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL22_OUTPUT.md) |
| CL23 | Assembly and audit. Trace remaining Book and Magazine responsibilities, callers, wildcard imports, exceptions and unused bridges. | All | Follow failed Add, partial Save and wrong folio both ways on one build. Recheck legacy work and all active boundaries. | Done | Passed | Approved | [23 Dec 2026](../reviews/CL23_SAVE_CONFIRMATION.md) |

Each row is a review boundary. If a row needs several independent moves or exceeds the [change guidance](../CODE_STANDARD.md#10-changes), split it into named serial children **before editing**. Give each its own tests, approval and evidence. The parent stays open until all children pass. Avoid doing a later row merely because a caller crosses it.

## First move to review

Start in [pages.rs](../../desktop/src/book/pages.rs). The saved manual order and removed slots travel with the first physical page. The unrelated [history Sequence](../../desktop/src/book/native/combined/sequence.rs) orders replay states. Keep those types distinct.

1. Trace the existing order from [Page](../../desktop/src/book.rs) to creation, opening, native checks, overflow, artwork, insert placement, contents and replay. Identify every reader and writer, including direct field access. Record a new PUB decision for saved order if the inventory confirms the gap. PUB-91 covers **staleness** only.
2. Capture unchanged controls for initial order, removal, manual movement, Save and reopen. Use `manual17_native_and_sequence_moves` and the [stale-order challenges](../../desktop/src/book/regression/page_baseline/stale/guard.rs). Add missing cases first for empty, repeated, out-of-range, overlapping removed slots and a sequence on the wrong sheet. Compare the serialized fields and error text.
3. Evaluate a sibling `desktop/src/book/page_order.rs` for `Sequence`, its default, `move_manual`, `validate` and `initial`. Prefer direct imports at the existing depth. Inspect `remove` first. It is private to pages and its children today. Preserve that restriction, for example by leaving its inherent method beside the command. Keep the Book-dependent `enabled` query with its caller-side facts unless it can move without coupling the saved type to the session. Reject a wider write surface.
4. Keep `reset_order`, live placement, trial, draft assembly, view and messages outside that file. No editor, live publication, prompt or storage calls in the saved-order rule. Retain the exact current default and the first-sheet representation. Review explicit dependencies, both verification calls and all existing test probes. If the split makes these invariants harder to see, keep the cohesive code and document the evidence.
5. Show the before and after functions, callers, imports and allowed writes. Check that only location, visibility within the existing boundary and necessary references changed. A clean diff alone cannot establish equivalent behaviour.

## How a row closes

1. Record John's authorised range, verify predecessor evidence and account for the complete working tree, including untracked files. Compare affected originals and archived paths before edits. Preserve uncommitted work. Keep separate evidence and builds per row.
2. Follow the [independent roles](../AGENT_ROSTER.md#2-rules-every-agent-obeys). A separate case writer records a passing control, actual caller, challenge and debugging exercise first. Claude implements the authorised move. Codex independently checks the code and results. Keep the same assertions before and after. A pure move needs a passing baseline. A discovered defect has its own failing test and decision.
3. Update the [contract evidence](CLEANUP_CONTRACTS.md) and inventory with the change. Apply the [test and build checks](BOOK_AND_MAGAZINE_TESTS.md#how-to-compare-results) to existing behaviour, including affected repair cases, development, release, journal and standalone routes, isolated timings, strict lint, touched formatting, maps, shipping and binary provenance. Preserve failures, retries and limits.
4. Follow the [independent Claude review procedure](BOOK_AND_MAGAZINE_PROGRAMME.md#evidence-and-independent-approval) with the CL ID. A fresh reviewer inspects the actual diff, tests, evidence, input digest and remaining exceptions. Fable's planning work grants no approval. An unavailable reviewer, withheld approval, changed inputs or unexplained failure stops the queue. Record the blocker, owner and next check. Test a correction first and obtain a fresh verdict.
5. Track **Queued → Working → Review → Done**, or **Held**. Record actual tests, independent Claude verdict and a dated link under `docs/reviews/` with the [review record](BOOK_AND_MAGAZINE_PROGRAMME.md#review-record). Verify the exact digest again before Done and before advancing. This table alone records CL status. Stop at the authorised boundary. No staging or commits.

## Coverage and finish

BM01–03 remain the approved starting evidence. BM04–08 inform session, editing, navigation, history and storage. BM09–12 supply existing format, reader and page facts only. BM13–21 supply the current command and output routes. BM22–24 and new design capabilities remain product work. CL23 uses the audit questions from BM25–26 for current behaviour only. All original BM rows keep their status.

Reconcile the [395 starting paths](book-magazine/paths.tsv), later additions, linked crates and indirect callers at each affected boundary. At CL23 account for every touched and remaining publishing function by decision, including previously unlisted helpers and tests. Show which Book fields still hold state, who can write each one and why each remaining dependency exists. Retire a bridge only after its last caller moves. Prove there is one authority per decision and no hidden dependency on a panel, sample or preset for a shared operation. Record any continuing legacy policy at its actual owner and any unresolved duplicate as a hold.

A clean structure makes Book and Magazine easier to supply as format choices. Demonstrating a new custom format, replacing the eight-page start and proving independence without installed presets require the [separate product work](PROJECT_CREATION.md). Cleanup alone cannot certify those capabilities.
