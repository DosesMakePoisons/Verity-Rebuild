# E03b · Docket input and a refused paragraph

**Open defect TD72. Stop the extraction at this comparison.** After a forced text synchronisation failure, an open Docket can still start a width entry. Enter and Escape then demand Retry edit. F5 demands that the user apply the entry or press Escape. The on-screen Apply action cannot finish it. Clicking Cancel in the Docket works in the tested layout. The [planned exit check](../plans/REPAIR_1A_IMMEDIATE_EXTRACTIONS.md#acceptance-tests-first) therefore fails for keyboard access. No production behaviour changed.

## What a publisher would see

Use the test issue with the two-frame story on page slot 2. Open the Docket with F6 and return to text with Escape, leaving the panel visible. The test temporarily withholds the mapping from the last frame's page onward for one input-method commit of “Lantern”. The first native sync returns “Page”. Restore every mapping immediately. No failure or Docket flag is set by the test.

1. Click the Docket's next-asset arrow twice. F5 can still recover the text at this point.
2. In a fresh run, click the artwork width row as well. Merely entering the field is enough. The text is still pending.
3. Enter and Escape get the same pending-text warning. F5 demands the Docket edit be resolved first. The Retry button click is intercepted. Apply reaches publication and fails. Save and normal Close are blocked.
4. Click **Cancel** in the Docket, then press **F5**. The text is applied once and remains unsaved. Cancel abandons the Docket entry. Do not rely on it to preserve a changed width. If the input method delivered more text during refusal, the separate retrieval step is required before retry.

## What the five tests establish

| Test in [docket.rs](../../desktop/src/book/regression/page_baseline/pending/docket.rs) | Observation |
|---|---|
| [Width first](../../desktop/src/book/regression/page_baseline/pending/docket.rs#L42) | Change width from 552 to 510. The Add click stops at the private entry. Enter and Apply accept 510. Escape and Cancel keep 552. A fresh click at the same Add position works in every control. |
| [Refusal first](../../desktop/src/book/regression/page_baseline/pending/docket.rs#L136) | Reproduced the keyboard loop. A painted Cancel button allowed recovery. The text revision and caret survived, no unintended write occurred, Undo and Redo returned the two expected texts, and a separate Save and reopen preserved the story, page order, artwork width and artwork history counts. |
| [Direct Add](../../desktop/src/book/regression/page_baseline/pending/docket.rs#L193) | With a changed width of 510, deliberately stage an editor paste outside normal event publication, invoke Add directly and inject the first-sync error. Both drafts remain until Cancel abandons 510. Retry retains the paste without adding a page or writing. This does not establish a normal UI path to two changed drafts. |
| [Extra input](../../desktop/src/book/regression/page_baseline/pending/docket.rs#L233) | A normal width key is refused. An input-method commit of 510 during the block is held separately. After Cancel the copy callback receives 510, then toolbar Retry succeeds. Neither the original story nor the width gains those digits. |
| [Panel control](../../desktop/src/book/regression/page_baseline/pending/docket.rs#L261) | F5 works with the same Docket open and the asset selected before the field is opened. |

These tests characterise the current behaviour. Their passing result confirms the reproduction. Replace the lockout observations with positive exit checks for the eventual fix. The tests use the application event path for pointer and input-method events and the desktop's logical key handler for named keys and shortcuts. They use disposable files and a substitute clipboard. They do not simulate physical devices or establish how often the initial sync failure occurs without injection. Other private states in E03b remain to be investigated.

## Why it happens and proposed repair

[Input routing](../../desktop/src/input.rs#L213) gives the Docket pointer handler a turn before the [general pointer guard](../../desktop/src/pointer.rs#L121). Its [row handling](../../desktop/src/book/transform/docket/input.rs#L256) can open a new entry. When an entry exists the [footer](../../desktop/src/book/transform/docket/input.rs#L217) intercepts other clicks. The [key handler](../../desktop/src/keyboard.rs#L67) sends keys to pending recovery before the [Docket handler](../../desktop/src/keyboard.rs#L87). [Retry](../../desktop/src/book/saving.rs#L25) checks private input, while [Apply](../../desktop/src/book/transform/docket.rs#L290) must publish before it can commit the width.

**Proposed separate correction.** Refuse new Docket edits during a recorded failure before the row opens. Keep inspection and retrieval available. For an existing private entry provide a keyboard and pointer way to cancel that entry alone. A modified entry must remain recoverable until the publisher explicitly decides its fate. Prove that neither edit is silently accepted or lost, that an earlier refusal cannot replay Add, and that the ordinary width controls still work. Do not bypass either protection to resolve the loop. Review this behaviour change separately from the [approved extraction moves](REPAIR_1A_IMMEDIATE_EXTRACTIONS_REVIEW.md).

## Evidence

The [first-sync source list](REPAIR_1A_FIRST_SYNC_SOURCE_MANIFEST.txt) matched before the investigation. The only source differences are the test module declaration in `pending.rs` and the new test file. The updated 63-input list has SHA-256 `af8539eb642498eabc9666c31382d8cfe50c08139e8046c32099a8f5520ee350` using the same comparison with `48e8271`.

The focused run passed 69 tests, including the 64 previous cases. The default-feature Docket run passed 22, with overlap. Formatting of both test files and strict Clippy passed. No release run or implementation approval.

~~~powershell
$env:CARGO_INCREMENTAL=0
cargo test --locked --offline --manifest-path desktop/Cargo.toml --features journal-tests -- page_baseline::pending r1_02 journal_retry x15_desktop_history installation docket::save_guard fresh_process_docket_journal --nocapture
cargo test --locked --offline --manifest-path desktop/Cargo.toml -- e03b_ book::regression::docket:: --nocapture --test-threads=1
cargo clippy --offline --locked --manifest-path desktop/Cargo.toml --all-targets --features journal-tests -- -D warnings
~~~

Local evidence is in the adjacent worktrees folder under `repair-1a-e03b-investigation/`. The files below include the before and after test module and the new Docket tests.

~~~text
9e41664215aa8204d03ce3919e3d301d0bdb2530c815723b8d81ff8cf5558bb7  pending.before.rs
556d6144af95dccd6d52d50dc0c1cab07258a1ef8af24b2c0b8823358b302d60  pending.after.rs
709f585e3859245c3ee61f4bbab9719f6af2e4699e0c2897148330ed15bcfae2  docket.rs
9418d8a4938334e17376dddfe4dde64b544caf25fcc5c82cc6f67944ce3d206d  docket-default.log
c44aaa9fe7f312f38829d2900a64964fbd483af5f3ad33c3876a9ff343471d28  docket-focused.log
8a95354dee47aa291a4f86eaf03f275d091692cc0ce15c0ae8ffec2ca477a03f  docket-lint.log
~~~
