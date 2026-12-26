# Repair 4B.2 · Windows implementation and test record

John approved protecting a current journal from the moment it opens and authorised tests first. This settles the Windows decision in the [planning review](REPAIR_4B_2_JOURNAL_RETRY_REVIEW.md). The [Draft 4 specification](../plans/REPAIR_4B_2_JOURNAL_RETRY.md) and its reviewed hashes remain unchanged. This is local implementation evidence. Release acceptance remains open.

## Baseline and failures

Before changing the code, the working files matched the planning review's source and document manifest on main `48e8271`. All 12 existing installation tests passed. The new [Windows tests](../../desktop/src/book/regression/journal_retry.rs) ran against that implementation before the behavioural fix.

* Rename before first Save succeeded unexpectedly. The unlocked reader control saved correctly.
* The separate process locked the first byte beyond the existing file. An initial attempt to read all bytes in the test also touched that locked byte. The corrected control checks length and reads exactly the existing prefix. The first Save failed with Windows error 33. The second Save and the attempt after release both refused the cached writer. Both generations still held the old bytes.
* Added [fault controls](../../crates/record/src/publication_session/trials.rs) before changing retry behaviour. A dedicated desktop test invocation enables the non-default `journal-tests` feature. The thread-local control disarms on return. The [transfer boundaries](../../crates/record/src/publication_session/transfer.rs) use real files, including one-byte and partial writes. On the old path 10 of the first 14 cases failed. A failed backup flush could be followed by a successful Save. A successful primary flush followed by a failed readback could leave a finished save unrecognised.

## What changed

[Book](../../desktop/src/book/journal.rs) retains a read handle denying delete sharing from Open or verified installation, protects the parent path, and verifies identity and link count on actual claims. Templates, legacy imports and backup recovery do not retain this journal guard. A failed writer is dropped. Identity checks bridge fresh claims without treating the guard as proof of unchanged contents. A frozen opening releases the handles and refuses further journal writes there. Save As can adopt a verified copy under a new name.

[Record](../../crates/record/src/publication_session/evidence.rs) tracks the expected predecessor and prepared generation by full length and digest, with an ordered write phase and backup interruption evidence. Inspection uses a fresh exclusive claim, verifies the whole file and replays the journal. A matching finished change is recognised once. An unchanged safe predecessor permits an explicit retry. A failed flush, conflicting evidence or an unsafe file blocks additions. Backup completion requires an independently verified interrupted prefix and explicit consent. It cannot create a missing file. The interrupted writer never resumes.

The synchronous Book owns its pending attempt and consumes the result directly. There is no asynchronous result queue or persisted receipt. After a delayed inspection a proven earlier save can advance the baseline while new edits remain pending. The [footer](../../desktop/src/book/workspace.rs) shows “Check save” for an unresolved attempt even if no visible page changed. The [caption command](../../desktop/src/book/assets/exchange.rs) reports through its command channel. File grammar, normal Undo and the Alpha new-name rule remain unchanged.

## Results on Windows

| Coverage | Observed result |
|---|---|
| J01–02 | Normal and retained saves, incremental read checks and the unlocked reader passed. Five real lock trials each refused twice while held, then saved once after release. Output matched a fresh writer byte for byte. The next Save added zero. Reopening, Undo and Redo matched. |
| J03–05 | Backup contention and creation refusal, initial and retained partial mirrors, empty creation, failed sync, missed readback and a late name-query failure passed. Consent, decline, changed prefix, failed completion flush, loss of creation evidence on reopen, foreign data and a hard-linked sibling were exercised. |
| J06–09 | Primary refusal, one byte, partial change, failed flush and failed post-flush reads or length observation passed. Tested transient inspection failure, protection against rename and deletion before first Save, release on close and refusal after observed shrink even if restored. |
| J10–12 | [Injected desktop trials](../../desktop/src/book/regression/journal_retry/faults.rs) checked newer typing after an uncertain result, optional-only changes, failed Save on Open, cancelled Close, failed load after discard, durable Redo, rescue to a new name and unchanged source generations. Existing 4B.1 installation controls ran in the release suite. |
| J13 | Seven older tests now close their books before deleting fixtures. The separate trial harness re-establishes the file association after its independently authorised external backup repair. Retained history and byte assertions still run. |

* Locked offline desktop release tests passed **385** with **5** existing ignored cases. The dedicated fault-enabled run passed **22** selected tests including caption dispatch. These counts overlap. Record passed **259** tests. Strict Clippy passed for the desktop release and fault builds and Record with and without the feature.
* A release executable edited an issue and a second process reopened and continued it. All eight rendered PNGs matched by hash. The resulting backup matched the exact earlier file and the continued issue differed. The default desktop feature tree selected only Record defaults. The release binary contained neither the fault marker nor the external lock helper marker.

Reproduce the additional checks with disposable files from the repository root.

~~~powershell
cargo test --manifest-path desktop/Cargo.toml --locked --offline --release
cargo test --manifest-path desktop/Cargo.toml --locked --offline --features journal-tests -- journal_retry x15_desktop_history
cargo test -p verity-record --locked --offline
~~~

## Limits

These results cover selected variants of J01–13. They do not certify the entire matrix. Still outstanding are the full Windows alias, unsupported-volume and scanner matrix, deliberate parent and identity races, every interruption during completion, full per-operation counters, interactive dialog timing, export and shutdown checks, and the wider cross-platform and release gates. The fault controls and implementation have no separate independent sign-off. Delayed inspection was tested synchronously. Actual asynchronous delivery remains outside this change. No power-loss or network durability claim follows from successful sync and readback. Evidence of a failed finish is volatile and cannot be recreated by reopening a readable issue.
