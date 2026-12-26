# Repair 1A · Docket recovery after refused text

**Development fix, verified on the tested routes.** The [earlier five cases](REPAIR_1A_E03B_DOCKET.md) preserve the failure as evidence. The live tests now expect a safe exit. The [extraction review](REPAIR_1A_IMMEDIATE_EXTRACTIONS_REVIEW.md) covered planning. This behaviour change has no independent implementation or release approval.

## Publisher outcome

| When | Expected result |
|---|---|
| Typing failed to synchronise | Inspect the Docket and browse assets. Editing a value, adding a line and changing the artwork are blocked. F5 retries the text. A fresh field can open afterwards. |
| A width draft already exists alongside a refused paragraph | The draft stays in place. Plain Escape or pointer Cancel discards only that entry. Enter, Apply, history and file actions cannot resolve either draft implicitly. The toolbar offers Retry again once the entry is gone. |
| An input method delivered more text | The extra text remains separate through cancellation. Retrieve it with Ctrl+C before retrying. The test substitutes a clipboard callback. |
| Another transform field already has a target | The Docket arrows cannot redirect that field to a different asset. The transform field's own exit is a separate E03b question. |
| The text retry succeeds | The paragraph is applied once. Add must be requested again. The result remains unsaved until a verified write. |

The [access rule](../../desktop/src/editing/docket.rs) uses two facts, a recorded text refusal and an open Docket entry. Browsing also checks whether the selection is already in use. No window or publication is needed to test those decisions. [Book](../../desktop/src/book/transform/docket.rs) supplies the facts. The [pointer handler](../../desktop/src/book/transform/docket/input.rs), [key handler](../../desktop/src/keyboard.rs), [panel](../../desktop/src/book/transform/docket/paint.rs) and [toolbar](../../desktop/src/book/workspace/menus.rs) use the decision. The existing pending record still owns the paragraph and uninserted text. The existing file guard retains priority. The storage protocol and saved format are unchanged.

## Evidence

- Before implementation, four of six updated Docket cases failed. Two opened a conflicting field, Escape returned the text warning, and Retry suggested Apply. A further test exposed the stale F5 instruction in the banner. A separate selection test caught a change from object 1 to object 0 while a transform field was open.
- After correction, 73 focused tests and 26 default-feature tests passed. The runs overlap. Both include the two access checks and [seven Docket cases](../../desktop/src/book/regression/page_baseline/pending/docket.rs). The tests cover text, caret, history, page order, artwork, storage calls, Undo, Redo, Save and reopen across the relevant routes.
- Strict Clippy, formatting of the touched files and the development build passed. The full release suite was outside this check.

The sample width, asset numbers and button positions belong to the desktop fixture. Keep them out of the shared rule. The refusal is injected by temporarily withholding a frame mapping. Pointer and input-method tests use application events. Named keys use the logical key handler. The two-draft and transform probes stage direct Add requests and do not establish how often these states occur through normal typing. The remaining rotation, frame, artwork, spacing and transform exits still need separate [E03b checks](../plans/REPAIR_1A_IMMEDIATE_EXTRACTIONS.md#acceptance-tests-first).

## Reproduce

~~~powershell
$env:CARGO_INCREMENTAL=0
cargo test --locked --offline --manifest-path desktop/Cargo.toml --features journal-tests -- editing::docket page_baseline::pending r1_02 journal_retry x15_desktop_history installation docket::save_guard fresh_process_docket_journal --nocapture
cargo test --locked --offline --manifest-path desktop/Cargo.toml -- editing::docket e03b_ book::regression::docket:: --nocapture --test-threads=1
cargo clippy --offline --locked --manifest-path desktop/Cargo.toml --all-targets --features journal-tests -- -D warnings
cargo build --offline --locked --manifest-path desktop/Cargo.toml
~~~

Local evidence is under `repair-1a-td72-exit/` in the adjacent worktrees folder. The verified pre-change archive covers 774 tracked and untracked files in the desktop, crates and root Cargo input set. The changed-input list over `48e8271` went from 63 entries to 67. Its new SHA-256 is `c5f5a43b76ad79ab0caa8b5f47c85e26a62d48914a8be75cc318cfa5178a9210`. The additional public-item map and architecture checks refer to the working tree, which already contains the earlier repairs.
