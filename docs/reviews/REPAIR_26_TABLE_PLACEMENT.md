# 26 · A table across automatic contents pages

John chose uninterrupted tables by default. Claude reviewed the initial expectations in `plan26.json` and approved the revised [Draft 4 variants](../plans/REPAIR_2_TECHNICAL_INSERTS.md#r216-variants) in `matrix26.json` before implementation. Evidence is in the sibling folder `repair-26`.

## Publishing behaviour

A table starts on the first of two automatic contents pages. If it needs two more pages, readers see all three parts before the second contents page. The order of manually placed pages stays the same. Undo removes the whole table and its added pages in one action. Redo restores the placement even after saving while undone.

The table editor offers the following choices for that conflict.

| Choice | Effect |
|---|---|
| Keep table together | Defer automatic contents siblings behind the table. |
| Lock table start | Keep part one where it was placed and move eligible contents. |
| Lock contents position | Leave the submitted table in the editor and offer a different starting page. |
| Lock both positions | Wait for the publisher to release a constraint or permit a gap. |
| Start after contents | Start the new table on the last available contents sibling. Keep the initiating page in view with selection cleared. Existing tables keep their starting pages. |
| Allow contents to interrupt | Keep the contents pages together, even between table parts. |

The choices belong to the table. General page locks and future format defaults remain separate. The existing insert model and artwork history retain a placement preference. Files without one keep the earlier sibling order. **Earlier builds can display the gap again and lose the preference when saving.** Keep editions using the new setting in this build.

## Checks

- `archive.log` confirms the existing automatic-sibling order and manual growth rule in the original archive. `red.log` shows four initial failures on the approved 22 implementation. Explicit interruption already worked.
- [Placement checks](../../desktop/src/book/regression/page_baseline/acceptance/trial/pagination/placement.rs) exercise manual, native and displayed order, refusal with submitted cells, Undo, Redo, Save and reopening both ways.
- [Variants](../../desktop/src/book/regression/page_baseline/acceptance/trial/pagination/placement/variants.rs) cover real table composition, a third contents sibling, hiding surplus siblings, changing the choice on Edit, shrink, legacy model data and code. The alternative start initially accepted a replacement page in `variants-red.log`. It now verifies the requested sibling again before entry.
- The Windows editor test selects and reopens every choice using the actual dialog script with automated responses. It does not assess the visual appearance of the dialog.

## Follow-up review

Claude's first code review in `review26.json` found edge cases beyond the initial examples. The original ten checks and results are in `first`. Four of the five variants were passing controls. The stale alternative failed. Each is included by name in the later selections and suite.

- The [follow-up tests](../../desktop/src/book/regression/page_baseline/acceptance/trial/pagination/placement/follow.rs) produced five failures in `follow-red.log`. They cover a start on the main contents sheet, a later page command, a competing insert, growth after choosing the last sibling and deleting part one on a sheet that still has artwork. All five passed in `follow-green.log`. The report after choosing the alternative and changing a cell in the Windows editor for a legacy table and a graph also passed.
- A one-page table at the same starting position masked the longer table in `short-red.log`. Page arrangement now considers each table on that sheet. Artwork alignment and visual overlap remain the publisher's responsibility.
- The placement choice applies to existing contents pages when accepting the table. Additional automatic contents pages follow its accepted run, including after a start chosen on the previous last page. A cell edit keeps that start. Choosing a fixed position for a fresh conflict still requires a decision.
- An Add, Duplicate, Move or competing insert that would break an existing continuous pair at a contents start is refused before acceptance. Pages can still be added after the table. This protection covers pairs with both sheets present. It leaves existing removal and incomplete-group rules in place. The presence of each table part participates in deciding when to update reading order, even when another picture keeps the sheet visible.
- The placement rule is in `book/insert/continuity.rs`. The cross-command checks are in `book/insert/runs.rs`. Page commands and inserts still own their original checkpoints and rollback. Automatic contents pagination applies the rule to display order. The current publication supplies page identity, source fields and sequence. Later format ownership and general locks remain separate.

## Practical limits

If Add on the main contents sheet would put a page between parts of a table starting on an automatic sheet, the command can refuse even though the main sheet looks outside the table. Select the last table page to add after it. The refusal message could be more specific. Fixed contents checks may also refuse a start on a manual sheet when its automatic pages are already elsewhere. That arrangement has not been reproduced. Direct page deletion of a continuation and arbitrary combinations of replay were outside the new examples. Ordinary deletion of the first object and grouped Undo and Redo are covered.

Claude's follow-up in `follow26.json` found no blocking source issue. The final suite confirms the shared-start example by name. The reviewed Draft 4 hash, TD70 wording and all 18 named passes are collected in `review-index.txt`.

## Final inputs and verification

On `48e8271`, 893 source and build files matched the evidence archive. Fourteen paths changed against approved 22, including five new files. Modified-input SHA-256 `b6f4c26cddbbb54416bb4c1ba5d4fb2e4b68999d08280a8bc37098b493ac40a5`. Diff SHA-256 `5abdc0faba3f55fd0b6b7ea162a0687835e3f4aad88a16f88d6375d5e43f5a0f`.

Development passed 496, journal-enabled release passed 595, standalone passed 23, full release passed 844 and five more passed separately in isolation. All 831 previous tests remain. All 18 new cases passed in the three desktop runs including the eleven distinct initial failures. The first two strict lint attempts required simpler functions. Both final lint modes, touched formatting, source maps, shipping build and feature check passed. Development reported incremental cache notices. Four pre-existing formatting differences are outside the changes.

`verified.log` matches the live sources to the archive and diff, checks all 21 resize journal interruptions, matches the three executables to their symbols and verifies that testing and disposable controls stay out of shipping. Shipping SHA-256 `8924f347f6375401dcc629a0e1857b732af4e8c8c2f659180afdb571902d9bb7`. Recheck from the main tree with `python -B ../verity-rebuild-worktrees/repair-26/verify-final.py`.

## Approval

Claude explicitly approved marking 26 Done in `recheck26.json` after reading the final source differences and evidence. The reviewer used the recorded verification and the planning excerpts. Local verification was run separately. The approval covers the table and contents conflict. Windows qualification and the [07 warning](REPAIR_07_COPY_CONFIRMATION.md) remain open.
