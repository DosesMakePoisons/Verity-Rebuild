# Repair 1 · Page command baseline

**R1.01–04 on Windows, before implementation.** In both debug and release builds, 15 of 20 acceptance variants passed and five failed. A separate control caught deliberately incorrect orders. All five failures required controlled interruptions. Ordinary Add, linked growth and real reflow did not reproduce them.

The [approved Draft 4](../plans/REPAIR_1_PAGE_COMMANDS.md#L245) still matches the [planning review](REPAIR_1_PAGE_COMMANDS_REVIEW.md). The starting source matched all 46 entries of the [4B.2a manifest](REPAIR_4B_2A_SOURCE_MANIFEST.txt) over commit `48e827182e92e74628a7e1024b5d2003d90b4eee`. The [baseline manifest](REPAIR_1_BASELINE_SOURCE_MANIFEST.txt) records the test build. The earlier review remains attached to its original source.

## Publisher outcomes

| Case | Passed | Failed | What happened |
|---|---:|---:|---|
| [R1.01 · Add](../../desktop/src/book/regression/page_baseline.rs#L196) | 4 | 0 | Text and Select both ended in Select. Immediate Ctrl+Z removed the Add. Redo restored its identity and placement. This held for an ordinary page and the first of two automatic contents siblings. |
| [R1.02 · Pending paragraph](../../desktop/src/book/regression/page_baseline.rs#L290) | 1 | 1 | The paragraph survived Add and Undo. An interrupted first sync preserved the text for retry, but the status still read “Saved”. |
| [R1.03 · Continuation](../../desktop/src/book/regression/page_baseline.rs#L362) | 2 | 0 | With the original page still visible, Add placed the blank before the continuation. With the continuation visible, Add placed it afterwards. Undo left the linked text intact. |
| [R1.04 · Changed target](../../desktop/src/book/regression/page_baseline/stale.rs) | 8 | 4 | The existing check caught changes to rank, visible page and identity. A new reason to forbid deletion and changes after the check could still get through. |

### R1.01 and R1.03 details

The ordinary case opened an eight-page legacy file with no explicit sequence and pressed Add in the Pages panel using simulated pointer input. Saving under a fresh name preserved the original bytes. The explicit-order issue was saved and reopened with multiple Dockets, shared artwork, two automatic contents siblings and an available Redo. It used workspace command dispatch. In the local sequence below P is the parent, A and B are contents siblings, Q is the next ordinary page and N is new. The tests compare the complete orders.

| Add from A | Before | After |
|---|---|---|
| Docket order | P A B Q | P A N B Q |
| Manual reading order | P Q | P N Q |
| Display order | P A B Q | P A B N Q |

The linked story started with two short frames on H in one Docket. A final word generated L. The fixture kept the other seven magazine pages to detect unrelated changes. All three orders included H L after typing, then H N L or H L N according to the visible source. The story still ran directly from H to L. The continuation was present before Add changed page history. This confirms separation at page Undo. It does not establish attribution in a future unified journal.

The [shared comparison](../../desktop/src/book/regression/page_baseline.rs#L100) checks the new page and Docket, order, earlier page data, assets and library links, serialised stories and frame chains, both artwork stack lengths, unsaved flags and immediate Undo/Redo. It saves and reopens with Add applied, undoes, saves and reopens while undone, then redoes. The negative control alters display, manual order and slot mapping separately without changing page count.

### R1.02 and R1.04 failures

| Controlled interruption | Observed result | Required protection |
|---|---|---|
| Withhold the slot mapping from the first native sync, then restore it | The command returned “Page”. The disk file and accepted publication stayed unchanged. The editor kept the paragraph. Both dirty flags remained false and [the footer status](../../desktop/src/book/journal.rs#L181) was “Saved”. A fresh attempt succeeded once, including replay and reopen. | Show unresolved input until it is accepted or deliberately discarded. Preserve the accepted saved version separately. |
| After initial Delete checks, leave only the selected page in the manual sequence | “Invalid page sequence” was returned. The live manual list was empty while the display still listed the page. | Recheck eligibility and leave the newer one-page state intact on refusal. |
| Make the target a valid shared artwork definition after initial Delete checks | A fresh eligibility check would have refused. Delete returned success and removed the source page from reading order. The physical page and definition remained. | Protect newly shared sources through acceptance. |
| Switch visible focus from H to L after validation | Add succeeded after L and created one history entry. H was the original request. | Refuse and ask for a fresh insertion point. |
| Replace the Move destination’s page ID at the same slot and rank after validation | Move returned success and changed all three orders, recording a step against the changed destination. | Check the original identities and basis again before any installation. |

**Other R1.04 results.** Real text growth shifted the displayed rank of the Add target, Move source or Move destination in three separate runs. Each command refused, preserved the new text and continuation and succeeded on a fresh request. Five controlled cases also passed. Before validation, a focus switch, a hidden Add target, a replaced Add target and a replaced Move destination were all rejected. A Move destination hidden after validation was refused with “Missing move target”. A missing destination and a replaced destination require separate tests.

## Boundaries of this evidence

Only tests changed. Two [test-build-only calls](../../desktop/src/book/pages.rs#L123) observe or interrupt the real command after input publication and immediately before the first live change. The current code has no separate private candidate installation to interrupt. Repeat the late cases at the real installation point once one exists. The interruptions simulate state changes in memory. They establish what the command permits under those conditions, without establishing that an ordinary user can produce that timing. No physical window interaction or user files were involved.

The tests intentionally retain five failing assertions, with no exclusions. This is a baseline. The [common acceptance requirements](../plans/REPAIR_1_PAGE_COMMANDS.md#L218) remain open, including full checkpoint equality, exact journal and peer attribution, derived caches, all retry and reopen combinations for interrupted operations, and joint recovery evidence. No implementation or independent implementation approval is claimed.

**Recommended next step.** Protect pending text and its save status first. Then repeat the complete target and eligibility checks against the accepted input and again before installing a page change. Build the candidate privately so a refusal cannot empty the live order. Keep the existing placement and Undo results under test.

## Reproduction and evidence

Run from the main repository root. The first two commands return test failures on this baseline. The related suite passed 64 checks and skipped one full-resolution export, which passed separately. Strict Clippy with recovery test controls, formatting on the six touched Rust files and the Git diff check passed.

~~~powershell
$env:CARGO_INCREMENTAL=0
cargo test --offline --locked --manifest-path desktop/Cargo.toml page_baseline -- --nocapture --test-threads=1
cargo test --offline --locked --manifest-path desktop/Cargo.toml --release -- page_baseline --test-threads=1 --nocapture
cargo test --offline --locked --manifest-path desktop/Cargo.toml --features journal-tests -- journal_retry x15_desktop_history installation docket::save_guard fresh_process_docket_journal regression::page_edits regression::ownership regression::publishing --nocapture
cargo test --offline --locked --manifest-path desktop/Cargo.toml --release -- studio_export_all_pages --ignored --nocapture
cargo clippy --offline --locked --manifest-path desktop/Cargo.toml --all-targets --features journal-tests -- -D warnings
~~~

The logs are retained locally under `desktop/target/proof/r1-c48586dc1006` until build cleanup. SHA-256 values follow.

~~~text
c309fb89a07ef83e704014b8da19ec48389cd826b308eed3f4f758c2bf3161a8  r1-debug.log
78a9aa06e8ca8f6bca816373fdb802c0950ded694218e2d2b646e3d37a18e710  r1-release.log
c00c2d59879cbb1e73812706f52865621c6db5f1959bd79d8eb49115396e1ca0  r1-related.log
d1f9943a226ea9552ecf9b508f7899a989a00c6ae07bfe403fce49b73382b269  r1-export.log
88dae0c3ed2f909b868c241b9fe421740ebcf7f1786654eb135c0450a6af967d  r1-lint.log
~~~
