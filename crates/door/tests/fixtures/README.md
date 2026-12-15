# Record opening controls at 40e01ff

Each file begins with the 1,337 bytes of `crates/record/tests/fixtures/atlas.bin`. That prefix ends at snapshot 2 with title Atlas and one actor, Ada. The table gives the expected values, confirmed by opening the files with `verity_record::open_file`. Positions are zero-based. The consent column reports `report.word_needed()`, which by itself grants no permission to edit.

| File | Input after snapshot | Coverage | state_at | last_joined | verified_end / captured_len | unsupported | Finding | Consent |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| supplied.bin | Title New with one supplied item named source containing bytes abc | Prefix | 2 | 3 | 1744 / 1744 | kind 3 | none | false |
| actor.bin | Maker 1 adds person 2 named Next to the roll | Prefix | 2 | 3 | 1577 / 1577 | kind 1 | none | false |
| later.bin | actor.bin followed by title New at 4 | Prefix | 2 | 4 | 1948 / 1948 | record 3 kind 1 | none | false |
| after-edit.bin | applied.bin followed by person 2 Next at 4 and person 3 Last at 5 | Prefix | 3 | 5 | 2188 / 2188 | record 4 kind 1 | none | false |
| applied.bin | Title New without supplied input | Current | 3 | 3 | 1708 / 1708 | none | none | false |
| damaged.bin | Final seal byte of applied.bin XOR 1 | Prefix | 2 | 2 | 1337 / 1708 | none | unsound_run | true |
| missing.bin | Asset row 3 refers to the fingerprint of ASCII bytes other file, with no payload | Current | 3 | 3 | 1689 / 1689 | none | asset_bytes_missing | false |

The supplied.bin and actor.bin unsupported markers carry the complete joined head and begin at byte 1337. The first unapplied position names record 3 there. The returned document is still Atlas and the roll still contains only Ada. Both applied.bin and after-edit.bin display New. In later.bin the title edit remains unapplied after the roll boundary at byte 1337. In after-edit.bin the applied title survives and only Ada is visible. Its first unapplied position is record 4 at byte 1708. Both Current files have no first unapplied position. The missing asset finding is at byte 1689 with length zero after record 3. Repeated lookups preserve that finding and the document. Only damaged.bin issues a warning. Its first unapplied position has no record number and its finding spans 371 bytes from offset 1337 after record 2.

## Shared formats in a clean copy

The shared.bin fixture starts from the checked Document in Record's copy-retained.bin.
The author ordered docket 9 before docket 1. Pages 19 and 18 in docket 9 use working
formats 23 and 8. Pages 12, 20 and 4 in docket 1 use 8, 23 and 8. Format 8 comes from
original 7 and asset 6. Format 23 comes from hidden original 22 and asset 21. Local
format 24 is unused. The clean copy contains no asset payloads, so both sources have
missing-byte findings while journal replay completes. No Record changes are needed
to read it. SHA-256 is 3bbfb475ab91b249af86c1212e0cfa8f86f95811a6c4c884f5beb1de4b5ba834.

## Strict decision base controls

Four clean snapshots have the same project ID (32 bytes of value 55) and record
number with different seals. Each uses the copy-retained Document with one extra page 18. Docket 9 is
empty. In docket 1 the order is 4, 12, 18 except in reordered.bin where it is
12, 4, 18. Format 8 has no users in no-users.bin, users 4 and 12 in two-users.bin
and reordered.bin, and all three pages in three-users.bin. These are alternative
snapshots of the same project. The separate atlas.bin and applied.bin
pair proves an actual title append with unchanged format membership.
