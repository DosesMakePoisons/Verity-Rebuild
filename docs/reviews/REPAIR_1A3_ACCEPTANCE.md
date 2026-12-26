# Repair 1A.3 · Accepting an edit and withdrawing a failed insert

[Acceptance plan](../plans/REPAIR_1A_IMMEDIATE_EXTRACTIONS.md#sequence-to-preserve-in-1a3) · [Planning review](REPAIR_1A_IMMEDIATE_EXTRACTIONS_REVIEW.md) · [1A.2 starting point](REPAIR_1A2_DECISIONS.md)

**Approved for development.** Claude independently reviewed the tests first, reviewed the implementation and then confirmed that all conditions were met. No blockers remained for this step. This does not approve a release. The build logs correctly identify the main `verity-rebuild` checkout. The adjacent folder holds evidence only. See `test-review.json`, `implementation-review.json` and `confirmation.json` there.

## Publisher example

Type a paragraph, then insert a table long enough to require two more pages. Verity accepts the paragraph before trying the table. Interrupting the table after creating those pages or after accepting its artwork must leave the paragraph in place. Undo on a successful table removes the table and its continuation pages together. The paragraph remains. None of these actions confirms a save.

## What the existing application did

Verified the 786 source and build inputs at the [previous checkpoint](REPAIR_1A2_DECISIONS.md). The 116 focused cases passed before changes. Added ten application tests before changing the application logic. The first comparison kept every existing line in saving and insertion, with test-only observations and interruption points. All ten passed on that version and the expanded focused run passed 126 cases.

| Case | Observation |
|---|---|
| [E06 ordinary, parked and Redo-only input](../../desktop/src/book/regression/page_baseline/acceptance.rs) | An Undo back to identical text still changes history. A later Save must preserve Redo. Repeated completion did not add history or change the page set. |
| [Linked story](../../desktop/src/book/regression/growth/release.rs) | A changed host stopped processing before the first synchronisation. A real continuation grew once. Shortening the story returned fresh advice once. |
| Photograph | The drag skipped artwork capture. Releasing it installed the transform and added one history entry. Two subsequent calls did not duplicate it. An artwork-only edit took the pagination path without refreshing story positions. |
| First refusal and later interruption | A missing page mapping made the real first synchronisation fail. Restoring the mapping did not allow incidental retry. On explicit retry the test stopped just before the final synchronisation. The accepted document had changed, the refusal had cleared, history was dirty and the final dirty comparison had not run. Saved pages and disk bytes still matched the previous save. |
| [E07 table](../../desktop/src/book/regression/page_baseline/acceptance/trial.rs) | A known refusal blocked both the normal command and direct trial entry. Two interrupted trials restored the snapshot taken **after** the paragraph and **before** the table. A successful trial grouped the table and supported Undo and Redo. |

The trial comparison covers native document and page identities, three page orders, editor stamps and revisions, words, selections, bindings, artwork including a prior Redo, stored history in both directions, links, field values, positions, assets and image keys, saved pages, dirty flags and disk bytes. Preview caches may be rebuilt. The error at the final synchronisation boundary is an injected stop. It does not demonstrate a safe way to resume. Leave later failures for A03 and A04.

### Corrections to the test equipment

The first history comparison cloned the publication projection but still advanced the real editors' cached history counts. The observer now restores those counts before propagating the result. Release of a photograph records the move in the transform operation. The initial test had expected the ordinary artwork capture to record it again. The final test checks the history delta and both calls.

### Isolated rollback check

The old rollback cleared the pending slot unconditionally. In a standalone negative control the same assignment passed the empty and own-record cases and failed the missing-authority and replaced-record cases. This is a synthetic example of what that assignment permits. Neither a foreign refusal during a real insert nor lost work in that route was reproduced.

## Responsibility after extraction

| Owner | Responsibility |
|---|---|
| [Editing acceptance](../../desktop/src/editing/acceptance.rs) | Order linked flow, first synchronisation, clearing, history, position refresh, invalidations, artwork, pagination, final synchronisation, dirty comparison and fresh advice. Stop on the original error. |
| [Current publication adapter](../../desktop/src/book/acceptance.rs) | Preserve ordinary publication, reviewed publication and both checked retries. Borrow the current editor and publication for one call. Read the existing saved pages and never advance them. |
| [Pending input](../../desktop/src/editing/pending.rs) and [editor evidence](../../desktop/src/book/pending.rs) | Create a distinct in-memory identity when installing an actual refusal. Return a receipt for that exact record. Identical words, cause and revision cannot identify a replacement. |
| [Table and technical insert trial](../../desktop/src/book/insert/trial.rs) | Keep the original rollback snapshot. Carry the error from this trial's publication through the attempt. After restoring the snapshot, ask the pending owner to withdraw the matching record. With no receipt or a different identity the current slot survives. |
| [Saving](../../desktop/src/book/saving.rs) and [journal](../../desktop/src/book/journal.rs) | Retain the original file, backup and confirmation rules. The receipt is never written to the publication. |

Claude approved the tests-first checkpoint and proposed move, requiring explicit receipt transport, unchanged clearing and early exits, the full snapshot, regression comparisons and fresh implementation review. An eleventh desktop test then removed the last newly grown slot before synchronisation, first on the original code and then on the extraction. The real error reached the recorder. The story count had changed, so it returned without recording an author refusal. The positive case for withdrawing a trial-owned record is therefore covered by the [isolated ownership tests](../../desktop/src/editing/ownership.rs) and [acceptance tests](../../desktop/src/editing/acceptance_tests.rs). Those tests also cover failure after reported flow, a later failure and an intervening replacement.

The old model and production rule ran the same four ownership tests byte for byte. The model is a diagnostic control with a stand-in receipt and the original unconditional assignment applied to a supplied slot. Its two expected failures are separate from the application suite.

## Limits

A later error can leave the final dirty flag false with history dirty and the in-memory document changed. The workspace checks both flags. Close calls publication again. The direct dirty check in the combined-history trial journal is compiled only for tests. No reliable continuation or withdrawal after partial acceptance is claimed. This checkpoint does not change gesture policy, history representation, pagination conventions, file compatibility or release status.

## Verification

Counts overlap. Compared with the first application comparison, the release build includes eight additional tests. One is the new-page synchronisation failure suggested in review. The other seven are the acceptance and ownership rule tests. The focused run retains all 116 original tests and adds eleven desktop and seven rule cases. The sequence markers show order and skipped steps. History entries, page sets and repeated calls measure actual effects.

| Check | Result | Evidence |
|---|---|---|
| Editing rules alone | 13 passed | `final-rules.log` |
| Focused editing, recovery and growth | 134 passed | `final-focused.log` |
| Default features and controls | 85 passed | `default.log` |
| Full release | 482 passed, four known R1.04 failures, five separate | `final-release.log`, `comparison-by-name.log` |
| Separate release cases | 5 passed | `final-extra.log` |
| Strict Clippy and formatting | Both Clippy runs passed. All 14 changed Rust files passed formatting. | `final-lint.log`, `final-release-lint.log` |
| Development and release builds | Passed | `build.log`, `shipping.log` |
| Isolation | No journal fault feature or test markers in the release build. The matching debug symbols exclude the recorder, interruption hooks and trial-entry helper. | `feature-tree.log`, `isolation.log`, `symbols.log` |

The [four baseline failures](REPAIR_1_BASELINE.md) are `r1_04_delete_eligibility`, `r1_04_delete_new_library_source`, `r1_04_late_add_focus_change` and `r1_04_late_move_endpoint_replaced`. Their original assertions remain unchanged.

From the repository root, use the following commands. The standalone harness uses `mod editing;` beside a copy of `desktop/src/editing.rs` and the sibling directory, compiled with Rust 2024 and `--test`. It can emit unused-code warnings because it excludes the desktop callers.

~~~powershell
$env:CARGO_INCREMENTAL=0
cargo clippy --offline --locked --manifest-path desktop/Cargo.toml --all-targets --features journal-tests -- -D warnings
cargo test --locked --offline --manifest-path desktop/Cargo.toml --features journal-tests -- editing:: edit_status:: pending::decisions e06_ e07_ growth::table_growth_replay growth::late_growth_failure combined_resize_matches page_baseline::pending r1_02 journal_retry x15_desktop_history installation docket::save_guard fresh_process_docket_journal --nocapture
cargo test --locked --offline --manifest-path desktop/Cargo.toml --release -- --quiet
cargo test --locked --offline --manifest-path desktop/Cargo.toml --release -- --ignored --test-threads=1 --nocapture
cargo clippy --offline --locked --manifest-path desktop/Cargo.toml --release --all-targets -- -D warnings
cargo test --locked --offline --manifest-path desktop/Cargo.toml -- editing:: edit_status:: pending::decisions e06_ e07_ growth::table_growth_replay growth::late_growth_failure combined_resize_matches page_baseline::pending::controls e03b_ book::regression::docket:: --nocapture --test-threads=1
cargo build --offline --locked --manifest-path desktop/Cargo.toml
cargo tree --locked --offline --manifest-path desktop/Cargo.toml -e features
cargo build --release --locked --offline --manifest-path desktop/Cargo.toml
~~~

Local evidence is in the adjacent `verity-rebuild-worktrees/repair-1a3-acceptance` folder. The baseline, tests-first snapshots, exact diff, tested changes and logs are on the same disk. Restoring the two source archives together matched all 792 current source and build inputs byte for byte. The base commit is `48e827182e92e74628a7e1024b5d2003d90b4eee`. The tested source list SHA-256 is `9d85e9aff2e74e814e5f50bd14f49392df8ca0caf5e71b95691ad3709cc9ef26`.
