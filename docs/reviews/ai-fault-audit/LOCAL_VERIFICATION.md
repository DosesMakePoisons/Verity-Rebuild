# Local verification for the Duet audit

[Summary](SUMMARY.md) · [Independent checks](VERIFIED_FINDINGS.md) · [Duet task](https://claude.ai/duet/chan_01QxWTSm1Q35VG1NuFv2jd3Q?pane=tasks&task=ucab7bb51d749646efd858cea59ea8a35)

The working tree already contained uncommitted edits at upload. Git HEAD remained `7addd1a50abab50c90f1d7499f9189691355909f`. I ran `git status --short` before and after. This audit wrote only to the report directory in the repository and made no commits. Duet worked on an isolated snapshot. No build or tests ran.

The input archive SHA-256 was `7f488df9c41cd66bc390b212631ac5098ed35ff578a6832780dcab97aec15f5a`. The downloaded archive passed ZIP integrity checks. All 17 Markdown files were saved unchanged.

## Local changes since capture

At verification, 41 snapshot paths differed and 8 additional files were present in the source directories. Recheck the cited lines before making changes. This comparison matches literal paths in the confirmed findings table. Changes to callers and dependencies may also affect other findings.

| Changed snapshot path | Confirmed findings naming this path |
|---|---|
| `crates/document/src/attachment.rs` | — |
| `crates/document/src/change.rs` | — |
| `crates/document/src/publication.rs` | DEEP_CORE_A-11, SEAMS_FABLE_NUMBERS_TEXT-02, SWEEP_2A-04 |
| `crates/document/src/story.rs` | — |
| `crates/document/src/story/actions.rs` | — |
| `crates/document/src/story/session.rs` | DEEP_CORE_A-06, SWEEP_2A-15 |
| `crates/document/tests/cases/publication.rs` | — |
| `crates/door/src/proposal.rs` | — |
| `crates/door/src/story.rs` | DEEP_CORE_C-01, DEEP_CORE_C-02 |
| `crates/door/src/story/linked.rs` | SWEEP_2D-14 |
| `crates/placement/src/lib.rs` | — |
| `crates/record/src/publication.rs` | — |
| `crates/record/tests/roles.rs` | — |
| `crates/studio/src/pagination.rs` | — |
| `crates/studio/src/pagination/allocation.rs` | — |
| `crates/studio/src/pagination/flow.rs` | — |
| `crates/studio/src/pagination/settle.rs` | — |
| `crates/studio/tests/allocation.rs` | — |
| `crates/studio/tests/flow.rs` | — |
| `crates/studio/tests/support/story.rs` | — |
| `crates/text-seam/src/cache.rs` | DEEP_UI_A-01, SWEEP_1A-10, SWEEP_1A-12, SWEEP_1A-16 |
| `crates/text-seam/src/cursor.rs` | DEEP_UI_A-06, SEAMS_FABLE_NUMBERS_TEXT-07, SWEEP_1A-12 |
| `crates/text-seam/src/flow.rs` | SWEEP_1A-17 |
| `crates/text-seam/tests/flow/check.rs` | — |
| `desktop/src/book.rs` | DEEP_UI_D-04, SEAMS_FABLE_DESKTOP_CORE-01, SWEEP_4C-01, SWEEP_4C-12 |
| `desktop/src/book/native.rs` | DEEP_UI_D-06, DEEP_UI_D-09, SEAMS_FABLE_DESKTOP_CORE-02, SEAMS_FABLE_DESKTOP_CORE-05, SEAMS_FABLE_DESKTOP_CORE-12, SEAMS_FABLE_NUMBERS_TEXT-01 |
| `desktop/src/book/native/linked.rs` | — |
| `desktop/src/book/native/linked/measurement.rs` | — |
| `desktop/src/book/native/ownership.rs` | — |
| `desktop/src/book/overflow.rs` | — |
| `desktop/src/book/regression/growth.rs` | SWEEP_4E-07 |
| `desktop/src/editor.rs` | — |
| `desktop/src/editor/binding.rs` | — |
| `desktop/src/editor/editing.rs` | — |
| `desktop/src/editor/history.rs` | DEEP_UI_C-09 |
| `desktop/src/editor/long.rs` | — |
| `desktop/src/editor/publication.rs` | SWEEP_4B-15 |
| `desktop/src/editor/resize.rs` | DEEP_UI_C-13 |
| `desktop/src/keyboard.rs` | DEEP_UI_C-02 |
| `desktop/src/main.rs` | SWEEP_4B-01 |
| `xtask/tests/cases/shortcut_review_cases.rs` | — |

## New paths outside the snapshot

- `crates/document/src/story/rules.rs`
- `crates/studio/src/pagination/allocation/linked.rs`
- `crates/studio/tests/flow/spill.rs`
- `crates/text-seam/src/cursor/rules.rs`
- `crates/text-seam/tests/flow/rules.rs`
- `desktop/src/book/native/gestures.rs`
- `desktop/src/book/native/linked/spill.rs`
- `desktop/src/book/native/reflow_history.rs`
