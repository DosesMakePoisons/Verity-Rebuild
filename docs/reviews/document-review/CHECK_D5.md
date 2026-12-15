# Finding check: D5 (Gen 13, cost of keeping the earlier document)

Verdict: CONFIRMED.

Case: tests/storage.rs (reviewer's, copied unchanged) and tests/d5_check.rs (checker's) in
C:/Users/John/AppData/Local/Temp/claude/s/243095104908/scratchpad/check-repro/d5.
Measurement: live heap bytes freed by dropping the new revision while the earlier one is still
held. Shared Arc nodes are not freed while the earlier revision holds them, and the writes and
reads are dropped before the baseline, so the figure is bytes held only by the new revision.
Every figure was identical over three rounds and in debug and release builds.

| Pages in docket 1 | Rename docket 1 | Rename an empty second docket (control) | AddPage at end of docket 1 |
|---|---|---|---|
| 0 | 1,468 | 1,470 | 1,732 |
| 1,000 | 14,636 | 6,414 | 27,972 |
| 10,000 | 87,404 | 2,670 | 168,228 |
| 100,000 | 811,804 | 7,406 | 1,618,292 |
| 1,000,000 | 8,012,124 | 4,110 | 16,014,996 |

From 100,000 to 1,000,000 pages, the rename grows by 7,200,320 bytes, which is 8.0 bytes for
each untouched page (one u64 Identity). The control stays bounded, so row sharing works. The
growth comes only from the docket row's Vec<Identity> being cloned whole
(replay.rs:105 replace_own; model.rs:181 Row.order). A list write (AddPage) costs 16 bytes per
untouched item: the row is cloned at replay.rs:129 and the splice then reallocates.

Corrections: change.rs:261-273 does not exist (the file has 214 lines). The rename is at
change.rs:150-162. model.rs:175-182 and replay.rs:104-111 are correct.
