# Recovery of an interrupted resize

John authorised separate recovery of the original layout, the proposed layout and competing work. The earlier [Held review](REPAIR_22_RESIZE_ACCEPTANCE.md) documents the starting behaviour and the restrictions that remain in place for normal Save, Close and Retry.

## Publishing example

An editor corrects a paragraph and reduces its first frame. A ninth page appears. If confirmation fails, F5 still retries when safe. F7 opens a comparison. Each column has a page list in reading order, a proof with artwork and details of the frames. Stay here keeps the interrupted edit. Choose a layout and a folder to save every version under a new name.

- Before.v11 keeps the correction, the former frame and the prior Undo and Redo history.
- Resized.v11 keeps the new frame, the same continuation identities and a single geometry edit. Undo removes that resize. The following Undo removes the correction.
- Current.v11 appears for a competing publication. It preserves that version independently, including a changed frame, different Docket or page mapping.

Recovery opens each candidate in memory, installs complete publications using the existing protected new-file procedure and reopens each file while retaining the file and folder protections. The chosen editor replaces the blocked one only after the whole set passes. The original file stays untouched. Cancellation, an occupied name or failed verification leaves the session open. If a later copy fails, earlier completed copies may remain. Choose a fresh folder for another attempt.

## Limits

This is an explicit operation in a running session. The checkpoint before F7 is in memory. There is no automatic crash recovery or atomic multi-file save. Ordinary editing and saving remain blocked during an unresolved resize. The recovery path needs a writable destination. Source files with inconsistent or unreadable data must still fail verification. Windows platform qualification and the separate joint check are outside this slice.


## Review evidence

The sibling evidence folder is `repair-22-recovery`. Archive checks against slice 10 and the 882 inputs from the earlier 22 review preceded editing. The archived version lacked the pending resize route. See `archive-check.log`, the original comparisons in the earlier review and `decisions.md`.

Three initial failures in `red.log` demonstrate the missing exit. A recorded competitor after growth lost a one-point change in `conflict-red.log`. A consistent newer story and native document then exposed an unnecessary refusal in `variants-red-release.log`. The first development rerun hit a locked test executable. The release rerun reproduced the refusal. The fixes and extra cases requested in `review22.json` appear in `corrections.diff`. The checks in the previous review that print BLOCKED end before F7. The new tests take that additional step.

The two [history controls](../../desktop/src/book/regression/growth/release/cancel/events/accept/rescue/variants.rs) compare every saved part with normal acceptance for the same page count and frame removal. They verify both directions of replay and a pre-existing Redo. [Recovery tests](../../desktop/src/book/regression/growth/release/cancel/events/accept/rescue.rs) cover the interrupted ninth page, file collision, changed frame, Docket, slot mapping, blocked confirmation and a conflict on either side of growth.

The separate test build in `probe.py` exercised F7 through the Windows dialog, with hidden automated choices and a temporary destination. It loaded and switched actual page proofs, chose Resized and closed the recovered issue. The default issue with a linked story sent 872,895 bytes. Duplicating the illustrated cover 32 times sent 4,461,713 bytes. In these two runs the initial checkpoints took 0.35 and 0.70 ms. The automated F7 operations took 1.42 and 1.92 seconds. Rendering is synchronous. These two samples are not performance limits. `proof-demo.log` and `ui.log` cover the comparison. Neither is a manual visual review or a test of the folder picker.

## Verification

The final inputs are 888 files on `48e8271`. Modified-input SHA-256 `ef04966dd992abf376fd383014a41d89e075a0cf55badf2e45216f5d7c97bb12`. The reviewed diff against the earlier 22 covers 19 paths. Development passed 478 tests, the release selection with journal checks passed 577 and standalone checks passed 23. Both strict lint runs, source maps, touched formatting, feature tree and shipping build passed. Development reported incremental cache notices.

The first full run on these inputs passed 825 and failed X14. During package return a new copy existed but the temporary name still appeared during confirmation. The test directory was gone at inspection. See `x14-confirmation.log` and `x14-observation.log`. The isolated package and three [07 checks](REPAIR_07_COPY_CONFIRMATION.md) passed, then the entire release suite passed 826 on the same inputs. This is another observation of the existing warning. Its cause remains unknown. No change to file confirmation or platform approval follows.

All five separate tests passed in isolation. The verification log matches the reviewed diff to all 888 inputs, including all 824 earlier cases and seven new ones. It checks 21 journal interruptions, the shipping executable and matching symbols, and excludes the test and disposable probes. Four pre-existing formatting differences are outside the changes. The shipping executable SHA-256 was `9ead0bc0fae796ca0336c383b8355ccf3c23cf150f5f08edab2aa879f4d94179`.

## Approval and restrictions

Claude explicitly approved marking 22 Done and proceeding to 26 in `recheck22.json`. If the story and native document both changed and disagree, F7 refuses the whole set, including Before and Resized. No known desktop input reaches this case. The session remains open. A competing frame change injected without an Undo entry has no separate step. Current undoes it along with the resize or earlier edit.

The three-pane control check is reproducible with `python -B ../verity-rebuild-worktrees/repair-22-recovery/check-ui.py` from the main tree. It uses sample images. The real stdin demonstration used two columns and automated responses in a separate test build. The shipping dialog, other native dialogs and larger issues need platform qualification. The X14 warning occurred during overlapping suites. A similar refusal on F7 keeps the session open.
