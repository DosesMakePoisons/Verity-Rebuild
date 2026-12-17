# Publication save and artwork review

17 December 2026. This updates the storage, artwork and lint findings in [Live publishing](LIVE_PUBLISHING_2026-12-17.md). The [desktop](../../desktop) directory remains the one development app.

## Save contract

Opening verifies the complete sealed journal. The first same-file writer claim verifies the file again under lock and seeds the prior-revision backup on the first changed save. Save As builds a complete base. Later saves retain both handles. For each file being updated, Record checks length and modification time, the first and last complete 32 KiB blocks, one rotating block and the partial tail. It synchronizes and reads back every appended byte, advancing the backup to the previous revision before updating the primary. A streaming SHA-256 prefix supplies the exact file digest. An uncertain primary append closes the writer. Reopen or use Save As after a refusal.

The repeated read budget per file is at most 128 KiB plus appended data, including the previous change when advancing the backup. A warm save in the artwork test read 216,567 bytes across both files and appended 1,745 primary bytes. The earlier save after an image change read 311,382 bytes on a 629,955-byte journal. These counts exclude initial writer acquisition. In-memory row comparison, attachment encoding and retained history still depend on content size.

A silent same-length change with unchanged metadata can escape detection until rotation or reopening. The regression alters block two counting from zero, observes two successful checks and a refusal on the third. This is simulated damage. It does not establish hardware power-loss behavior. The independent GroupEdit file path keeps its existing contract.

## Artwork

Committed page changes record before and after page state and detached caption links. Both directions persist as individually keyed records. Reopening checks stack continuity, bounds and asset references. A fresh artwork edit discards the artwork redo branch. Text history remains separate. Image data stays in assets and prior assets can remain referenced by history. The two artwork controls appear in the right panel when space permits. Old files start without these steps. Keep a separate copy for older builds that may reject the new version 3 keys.

## Document decision 39(d) review

The review marks cover changes to the local proof and its supporting structures. Replacement preserves kind. For documents with authored content, the local path requires both prior and proposed rows to represent the same supported kind, paragraph or frame. Changes to authored structure use full validation. The structural path balances page and docket memberships independently, preserves counted incoming references and checks the affected keys, targets, order and values on the final state. Forward and reverse replay use the same obligations. A missing or incompatible row cannot qualify as a same-kind content replacement.

Radix insertion follows the identity digits. Collapsing a single remaining leaf preserves its full key and removal updates the count. AVL rotations retain ordered keys and reconstruct subtree metadata. The review test still checks source marks. Both decision tests passed after the review. Text Seam callers now pass rooms, direction, first-room policy and clearance together as CompositionPlan. Placement uses that API. External callers using the old argument list need updating.

## Checks and evidence

Core passed 650 tests in each of the normal and all-feature runs. Desktop passed 66 standard tests and three explicit release cases. Both workspaces passed formatting and strict all-target Clippy in development and release profiles. The spelling configuration recognizes the Windows Constantia stem, an escaped accented fixture, the plural PNG abbreviation and three exact Git patch headers. Historical patches remain untouched.

A separate process reopened the saved issue, exercised both histories, saved a further edit and preserved exact backup bytes. All eight pages matched across reopening and all 16 template and edited renders matched the prior build. Two 129-page sweeps matched full composition. Resizing pages 2, 65 and 127 retained 29, 1,805 and 3,551 earlier lines respectively. The single-request test compared 102 real-font edits.

Evidence and failed runs are under Integration-A/Foundation27/Runs/publication-20261217-0912 in the adjacent worktrees directory. Reproduce with desktop/Recheck.ps1, the ignored release tests in desktop/README.md and locked offline workspace tests. These checks cover the development build. They do not certify a commercial release.
