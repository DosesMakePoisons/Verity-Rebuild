# Repair 1A · First synchronisation

**Development checkpoint. Not ready to ship.** This is the first part of the [approved plan](../plans/REPAIR_1A_PENDING_INPUT.md). The [review condition](REPAIR_1A_PENDING_INPUT_REVIEW.md) still applies. Do not distribute the editing restrictions before verified replanning and Undo pending edit are available together.

## Publisher result

After a paragraph and a failed Add, the editor keeps the paragraph. The publication still has its old page count and the saved file remains unchanged. The footer reports **Edit pending** and the message explains that no page was added. **Retry edit** (F5 or the button in the Find position) applies the text alone. It does not run the previous Add or write the file. **Unsaved changes** follows a successful retry. A separate verified save returns the status to **Saved**. A fresh Add through page dispatch can retry the earlier text after validating its own request.

The original [R1.02 interruption](../../desktop/src/book/regression/page_baseline.rs#L290) still withdraws the page mapping. Its underlying sync error must still be “Page”. The test now also checks the explanation. The command retains the paragraph through a fresh Add, immediate Undo and Redo, saving while undone and reopening.

### What changed

- [Status and failed input](../../desktop/src/book/pending.rs) examine active and parked editor changes separately from accepted work and file verification. The failure retains affected draft stamps, revisions, original frame and page bindings, accepted document and recovery text in memory. The editor retains its history. A retry against a different binding is refused.
- [Publication and file commands](../../desktop/src/book/saving.rs) check private input first. Ordinary text settles before file decisions. A known failed first sync blocks file actions and implicit publication. A focus event cannot silently retry. [Native sync](../../desktop/src/book/native.rs#L203) keeps its revision evidence on cache invalidation. A changed Redo branch still requires saving even if the restored text looks identical.
- [The toolbar and footer](../../desktop/src/book/workspace.rs#L165) show a pending edit alongside an interrupted backup. **Check save** keeps priority in the footer. Finishing a backup still needs consent and does not save the open edit.
- Ordinary typing, general Undo/Redo, competing editor actions and visits tested here cannot overwrite the rejected revision. The failed-edit banner offers **Ctrl+C** for plain text. Text received from an input method during failure stays separate. Ctrl+C retrieves that text first, without automatic insertion. The test substitutes a copy function and simulates refusal and success. It did not touch the system clipboard. F5, the temporary Find button substitution and the copy shortcut are implementation choices for this stage.

## Evidence

Started with the [51-entry baseline](REPAIR_1_BASELINE_SOURCE_MANIFEST.txt) and the reviewed Draft 4. The [first-sync source manifest](REPAIR_1A_FIRST_SYNC_SOURCE_MANIFEST.txt) records 62 modified or untracked inputs over the same base commit, including earlier repairs. The implementation and tests for this stage touched 22 Rust files. No change to the file format, Record, Door or the history representation.

The original false Saved test and six initial tests failed together before the production edit. Three additional checks also failed before implementation. They exposed the absent retry control, changed host acceptance and failed Close/Open status. Later tests preceded each related correction, including missing backup feedback, lost revision evidence on invalidation, unmarked Redo, competing input and composed text. The legacy conversion control passed without a correction.

| Coverage | Observations |
|---|---|
| [Status and retry](../../desktop/src/book/regression/page_baseline/pending.rs) | Template, current file and legacy conversion, parked text, invalidation, Undo before sync, repeated failure, changed identity, F5, pointer retry and subsequent no-op Save. |
| [Input and file routes](../../desktop/src/book/regression/page_baseline/pending/routes.rs) | Failed typing, history keys, new text frame, focus and visit, changed host, composed text, copy, chooser ordering, direct and dispatched file requests, interrupted backup and separate consent. |
| Storage observations | Test-only counters track entry to append, writer claim, reconciliation and installation. Blocked cases using the counter reached none of those functions. Successful installation and append exercised the counter. This is in addition to byte comparisons. No claim about every OS write across all J11 routes. |
| Windows reruns | 64 focused and recovery checks passed, including all 18 new tests. The release run passed 422 with four known R1.04 failures and five ignored. All five passed separately in sequence. Both Clippy checks below passed. |

## Where responsibility lives

| Decision | Current owner | Limit |
|---|---|---|
| What edit is outstanding, and does a retry still refer to the same work? | [pending.rs](../../desktop/src/book/pending.rs) records the failed input and checks the retry. It also derives the status from editor, publication and storage evidence. | It still handles some messages, Add wording, composition and copying. Its record covers a first ordinary refusal. |
| Which work has already been accepted in memory? | [saving.rs](../../desktop/src/book/saving.rs#L33) coordinates linked text, synchronisation, artwork history and pagination. [native.rs](../../desktop/src/book/native.rs#L203) checks the editor revisions. | Several fallible steps share one success or error result. The caller cannot tell which later steps remain after partial acceptance. |
| Did the write reach disk? | [Record](../../crates/record/src/publication_session/evidence.rs#L119) inspects the attempted write. [journal.rs](../../desktop/src/book/journal.rs#L247) reconciles it and [recovery.rs](../../desktop/src/book/recovery.rs#L164) controls whole-file installation. | This is disk recovery. It does not implement the proposed chronological command journal or Witness Diary. |
| May Add proceed, and where should the view go? | [pages.rs](../../desktop/src/book/pages.rs#L116) checks the request and invokes the earlier edit path. | Target checks, page changes, history and visiting the result still share a command path. |

Most desktop functions here are methods on the same Book. Splitting files helps locate a rule. Access to shared state still allows other paths to bypass it. The [shared plan](../plans/REPAIRS_1_TO_3_SHARED_CONTRACT.md#L36) calls for earlier work to be applied once. The next boundary should give Add, Save and Visit one way to learn whether an edit is pending, partly accepted with a known next step, or complete at a checked revision. Keep state transitions private to that owner. The command decides whether it can proceed, storage confirms a write and the interface explains the outcome. Test interruptions between steps and retries through different commands.

## Remaining work

1. Before release, prove Retry edit against a stale layout and implement **Undo pending edit** with preservation of prior Undo and Redo. A persistent failure can currently leave the user unable to continue editing or close normally. Plain text copying is only a fallback. The separately confirmed emergency window Close path is still outstanding. No application installer or release was produced.
2. Cover A03, A04 and A05b. A failure during linked flow, after adopting a continuation, refreshing positions, capturing artwork, pagination or final sync needs stage-specific evidence and recovery. The current record targets the first ordinary sync refusal only. It does not rebuild a stale linked plan. Do not infer that a later failure can be safely repeated.
3. Complete the user-interface and storage matrix. Test physical Windows interaction, clipboard and input methods, cancellation and permanent failures, older confirmations and optional-only changes, proof/export and shutdown. The program's input dispatch and a substitute clipboard were used here. This does not certify every control, private trial, editor exchange or platform interaction.
4. Keep the four [R1.04 failures](REPAIR_1_BASELINE.md#r102-and-r104-failures) visible. They concern the last manual page, a newly protected artwork source, a late focus change during Add and a replaced Move destination. None is resolved by first-sync recovery. Independent implementation review is outstanding.

## Repeat from the main repository

~~~powershell
$env:CARGO_INCREMENTAL=0
cargo test --locked --offline --manifest-path desktop/Cargo.toml --features journal-tests -- page_baseline::pending r1_02 journal_retry x15_desktop_history installation docket::save_guard fresh_process_docket_journal --nocapture
cargo test --locked --offline --manifest-path desktop/Cargo.toml --release -- --quiet
cargo test --locked --offline --manifest-path desktop/Cargo.toml --release -- --ignored --test-threads=1 --nocapture
cargo clippy --offline --locked --manifest-path desktop/Cargo.toml --all-targets --features journal-tests -- -D warnings
cargo clippy --offline --locked --manifest-path desktop/Cargo.toml --release --all-targets -- -D warnings
~~~

Local logs are retained under `desktop/target/proof/input-05ba65e883fd` until build cleanup. The first five rows below belong to the final source manifest. The remaining six are earlier failing runs on successive pre-fix inputs. SHA-256 values identify the files.

~~~text
5840f1a3899e23fefde35e8d019c0d5a406557930014e9b449f2bb3b676529f6  a1-recovery.log
e121c113dc220708cd81f4d39154a0a2957e9436f5146068e0848320048a59b2  a1-release.log
f1449d911c73a4954f382d6a4574813653e0de5f0331042eb869a3d12ed6bb01  a1-extra.log
439d3cd32dbc1ecac71ebb3856cbf1d26162ab3405552538621be9d5030dd2da  a1-lintfinal.log
3060b16655a8c6b558ab4e2baee62f388336cbf838662b07afb30d9587e68d20  a1-default.log
445b746a09655518efb39bdaa0a61bde56ddfe074ebcf17e8a4b4a3f527de9c0  a1-red.log
ca3f4186de009261eb47b9e315e643dc26254bef8d0e561cd0f211bb86c767bd  a1-redmore.log
cddd95b73ac6444815676fbf8c4aca344ccc7374788ee71d69d3194995b3bfe6  a1-redwarn.log
2a63529e5da5768f74fcdc3b45013e102149c9fbe5d0f47ee86174605e79d268  a1-redcache.log
e0e2a225739c6437f4379a6ea5811c881fc6fcb7bc9d0165775e2fe583421293  a1-redinteract.log
dca3639daf5b36017fabc019ea8d8afa9db6123ef9cca5a410761fae889c1a0b  a1-ime.log
~~~
