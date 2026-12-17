# Production integration review, 17 December 2026

This is the earlier integration checkpoint. [Live publishing](LIVE_PUBLISHING_2026-12-17.md) supersedes its desktop storage and installation notes.

Use [desktop](../../desktop) as the sole development app. Engine changes now live in crates. The old incremental experiment reconstructs a pinned historical comparison. The previous installation remains in Integration-A/Phase2/Development and the verified executable is in its Production subdirectory. The earlier shortcut is preserved as previous.lnk in the evidence folder.

## Decision and limits

* Shapes uses wide grid crossing arithmetic and conservative outward obstacle bounds for rotated wrap. The independent grid comparison passed 448 cases. An ambiguous exact transformed point can still return uncertainty.
* Document has persistent radix-16 rows, an AVL count index and typed Story, Paragraph and Frame values. Inline formatting and provenance use UTF-8 byte boundaries so identical words can retain different origins. ColorSpec covers tagged sRGB and Display P3, device CMYK, Lab and spot tint with overprint. The desktop palette currently emits sRGB. Other spaces need output conversion and UI work.
* Door owns the cached layout and checks the document, owner, styles, ordered paragraph allocations, engine and font token, direction, rooms, title rule and geometry. Runs are shared by Arc. A rectangular resize reuses the unaffected prefix and can reuse the tail after flow state converges. A paragraph crossing the boundary can require earlier work. Release delta checks reuse proven runs and verify the changed window and joins on supported plain flows. Debug checks and unsupported cases retain full validation. Finding differences and copying row references can still scale with total length.
* RecordSession pins the file handle and checks it again before appending. Failed commits block further use of the session. Same-size damage is tested. The long fixture creates pages through this session. Interactive desktop saves still use a complete Record publication envelope. They do not yet append incremental edits through RecordSession.
* The desktop still edits a live Door story Draft and converts it to Document rows at save time. Text and frame history use snapshots, which can be expensive. Object undo history is session-local. Image and page metadata still use tagged JSON. Moving live edits to row transactions and persisting their deltas remains the main integration work.
* The desktop DisplayList carries fills, glyphs and images in page units. PDF/X-4, GPU and Wasm backends are deferred. The publication format remains provisional.

## Document 39(d) shortcut review

The local proof starts with a valid prior document and requires every write to fit the prior state exactly in the requested direction. Project and base style protections still apply. For ordinary rows, replacement kinds must agree for local validation. Sorted before and after multisets conserve page and docket membership independently. Unsupported lists, additions or removals carrying nonempty orders and other unsupported changes go through full validation. A docket must remain.

StructuralIndex counts exact key namespaces and incoming links. Make, remove and replace update those counts. A kind change with surviving incoming links requires full checking since an unwritten source could become invalid. Final changed rows are checked for valid values, targets and uniqueness. The persistent count tree avoids copying a whole shared map per update.

When either side has publication content, local checks are restricted to same-kind paragraph and frame replacements with unchanged ownership constraints. These validate spans, frame bounds and target pages. Ownership, list and page changes require graph validation. The local cost bound does not apply to every operation.

Reviewed the shortcut marks in xtask/tests/cases/shortcut_review_cases.rs and expanded coverage from five files to eight by adding counts.rs, rows.rs and publication.rs. Replay tests compare 128 additions and their reversals with full reopening. The 128 versus 8192 cost check remains enabled. Broken references and invalid UTF-8 offsets are rejected.

## Compatibility

The desktop reads legacy Verity-C11-1 JSON and writes Verity-C11-2 with a VPUB 1.0 payload, SHA-256 integrity check and replacement backup. Keep a separate legacy copy for use with older builds. The Record row codec adds tags 32 through 34. The publication envelope distinguishes major and minor versions and skips optional tags 0x80 through 0xff. Unknown required tags fail. Skipped data may be lost on resave. This is not a frozen .vdoc specification.

## Verification

Local evidence is in Integration-A/Foundation27/Runs/20261217T054500. The folder includes the starting changes, failed attempts, logs, proof binaries, render comparisons and launch check. Core tests passed 649 cases. Desktop tests passed 61 standard and two long cases. The final long rerun passed in 76.37 seconds. See long-final.log and final-summary.txt. Strict Clippy still fails in both workspaces. See lintcore.log and lintdesktop.log. This is a development build.

The real-font fixture used 900 paragraphs, 44,820 words and 134 frames with 129 occupied. Both 129-page render sweeps matched full composition. Across 102 single-character placement requests the incremental median, p95 and maximum were 0.4015, 0.803 and 10.136 ms. Full composition measured 129.834, 132.858 and 135.618 ms. These measurements exclude UI presentation and file saving.

| Resize frame, zero based | Incremental ms | Full ms | Incremental line calls | Full line calls |
|---|---:|---:|---:|---:|
| 1 | 124.186 | 127.866 | 3598 | 3627 |
| 64 | 60.787 | 128.076 | 1823 | 3628 |
| 126 | 2.467 | 128.220 | 75 | 3626 |

Resizing pages 2, 65 and 127 preserved the identity of 29, 1,805 and 3,551 earlier lines respectively. Early changes can affect nearly the entire story.

The editor exercised indentation, joins, linked reflow, image and text changes and independent process reopening with Undo and Redo. All 19 reference renders matched the earlier editor byte for byte. All eight pages from a legacy magazine matched the template. The installed executable presented five native frames during smoke testing.
