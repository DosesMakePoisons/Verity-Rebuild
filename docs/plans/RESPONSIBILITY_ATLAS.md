# Verity responsibility atlas

[Open the interactive atlas](atlas/index.html) · [Read the eight-page edition](atlas/Verity-responsibilities.pdf) · [Read the original investigation](../reviews/REPAIR_1A_E03B_DOCKET.md)

**Update after the snapshot.** The [TD72 correction](../reviews/REPAIR_1A_TD72_EXIT.md) now passes the Docket exit checks. The plates and file counts below preserve the pre-fix baseline. The new rule lives in [editing/docket.rs](../../desktop/src/editing/docket.rs).

This is a planning snapshot at TD72, with local changes over `48e8271`. The [three architecture decisions](REPAIR_ARCHITECTURE.md) and [nine contracts](../TECH_DEBT.md#what-the-nine-provisional-contracts-cover) are provisional. The [independent review](../reviews/REPAIR_1A_IMMEDIATE_EXTRACTIONS_REVIEW.md) covers the earlier planning package. This atlas grants no permission to move or delete files. The 40 proposals keep their individual review status.

## Reading paths

| Question | Start here | Follow through |
|---|---|---|
| What replaces Book? | [Ownership](atlas/index.html#owners) and [formats](atlas/index.html#formats) | Compare a chapter opener, a foldout and a poster. Keep existing recipes and file readers working while shared rules move out. |
| Which files should change first? | [File moves](atlas/index.html#moves) and [repair order](atlas/index.html#order) | The first three new paths are proposed. Read the [exact responsibilities and tests](REPAIR_1A_IMMEDIATE_EXTRACTIONS.md) before changing a caller. |
| What should happen to my paragraph? | [Add after typing](atlas/index.html#typing) and [Docket lockout](atlas/index.html#lockout) | Compare the [intended result](REPAIR_1_PAGE_COMMANDS.md) with the [controlled reproduction](../reviews/REPAIR_1A_E03B_DOCKET.md). The keyboard exit failed at this checkpoint. |
| Who owns each decision? | [Nine contracts](atlas/index.html#contracts) and [shared files](atlas/index.html#overlap) | Compare [the responsibility map](BOOK_AND_MAGAZINE_RESPONSIBILITIES.md) and [the repair groups](REPAIR_GROUPS.md). |
| Where does a change reach? | [File finder](atlas/index.html#files/desktop/src/book/saving.rs) and [proposal C17](atlas/index.html#proposals/C17) | Select a file to see its disposition and linked proposals. Open a proposal to see its proposed owner, failure case and other files. |

## Handover at the time of the snapshot

1. Preserve the [first refusal checkpoint](../reviews/REPAIR_1A_FIRST_SYNC.md) and the [Docket tests](../../desktop/src/book/regression/page_baseline/pending/docket.rs). These five tests describe existing behaviour. The keyboard loop is a separate correction requiring review. Verify that opening a new field cannot trap the publisher, that an existing changed field remains recoverable and that retry never repeats Add.
2. After the exit check passes, separate permission from wording in 1A.2. Exercise both the controls and the commands directly. In 1A.3, move the order of edit acceptance and test the limits of trial rollback. Compare named passes and known failures with the reviewed baseline after each move. Preserve a recovery copy before changes.
3. Handle late failures and partial acceptance as [behaviour changes](REPAIR_1A_PENDING_INPUT.md). Then share only the preparation that [page commands, inserts and resize](REPAIRS_1_TO_3_SHARED_CONTRACT.md) genuinely have in common. Preserve accepted work, independent history, file protection and compatibility throughout.

## What is counted

The [reviewed inventory](BOOK_AND_MAGAZINE_FILES.md) contributes 250 paths. The current view adds the Docket test, [Door’s story stamp](../../crates/door/src/story.rs), [editor tools](../../desktop/src/editor/tools.rs) and 14 paths from the proposal evidence alone. The existing inventory already includes the editor’s resize check. Together these give 267 paths, of which 173 are Book and its files. A group description can apply across several files.

The finder records 43 changed, 20 added and 204 unchanged files at this checkpoint. Seven of the 28 primary paths have changed. Recheck the actual code and callers before relying on old line references. For the wider repository see the generated [architecture](../../maps/ARCHITECTURE.md), [file](../../maps/FILES.md) and [public item](../../maps/ITEMS.md) maps.

The earlier review covers 99 blocks. The two ruling sheets in the adjacent `Verity-responsibility-review` folder are `map-06-rulings/RULING_SHEET.md` and `map-07-coordination/RULING_SHEET.md`. The atlas reads their accompanying rulings and block tables. A primary file contains a shortlisted block. An additional reference cites a file for evidence and excludes proposals already counted as primary for that file. Counts measure overlap, not effort or priority.

## Difference from the saved repository maps

Compared with the maps at `48e8271`, the file map grows from 983 to 1,033 entries. It adds 50 paths, removes none and reports changed lengths for 38 existing files. This includes earlier local repairs and documentation. The map generator indexes selected file types, so the guide links to the interactive and print editions directly.

The desktop dependency list now includes `winapi-util`. Record exposes the existing journal evidence types `Attempt`, `CheckFile`, `Phase` and `Resolution` with their operations. The trials module requires the `journal-tests` feature. No application dependency, public item or source file was added by creating the atlas.

## Refreshing the snapshot

Open `atlas/index.html` in a browser. The diagrams and indexes work offline. Links into the source tree require the original folder layout. To refresh the embedded index, run `python -B docs/plans/atlas/refresh.py` from the repository root with Python 3.11 or later. Optionally pass the path to the review folder as the first argument. The refresh checks inventory coverage, proposal grouping and missing paths before writing.

Review changes to the editorial diagrams, checkpoint labels and counts separately. Print the refreshed atlas to PDF with background graphics enabled, CSS page size, no margins or browser headers. Check all eight pages. The two searchable indexes are interactive only. Run `cargo xtask maps` for the repository maps. The source, decision records and tests remain authoritative.
