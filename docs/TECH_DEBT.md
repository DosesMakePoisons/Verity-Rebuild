# Technical debt

## Document structural indexes

**Open · Debug before or during the benchmarking stage.** Recorded on December 12, 2026.
The four-page alpha keeps the current Document lookups. The experimental indexes remain outside the build.

### What to reproduce

The experiment added a page-owner tree and shared ordered maps for docket names and asset
fingerprints to Document at `5ebd904`. A lookup could reject a duplicate name or an invalid move
much sooner, but successful edits still checked the whole revision. With 4,000 extra dockets,
4,000 assets and 4,001 pages, opening the same snapshot went from 6.09 ms to 8.45 ms.

Keeping two revisions exposed a larger problem. Updating a shared map copied untouched keys.
The figures below count extra live heap bytes after one edit, with the earlier revision held.

| Edit | Untouched entries | Current | Experiment |
| --- | ---: | ---: | ---: |
| Rename one docket | 32,768 dockets | 9,151 | 2,486,590 |
| Add one asset | 32,768 assets | 3,976 | 2,568,672 |

### How to resolve it

1. Measure the page-owner tree separately. Compare successful moves in both early and late
   dockets, refused lookups, opening, title changes and retained revisions. Repeat at group
   sizes 4, 40, 400 and 4,000 with the same inputs and build settings.
2. Trace the full copies made by `Arc::make_mut` on the two ordered maps. Test sharing unchanged
   branches across revisions. Vary the number of untouched dockets and assets independently.
3. Check the [Gen 13 retention rule](briefs/DOCUMENT_BRIEF.md#L1424) and
   [T7 sharing cases](plans/DOCUMENT_TASKS.md). Compare exact refusals, findings, reads,
   writes, identity ceilings, forward and backward replay, failed edits and fresh reopen.
4. Record the measurements and decide which indexes, if any, earn their opening and memory
   cost on real editing workloads. Close this item with the decision and supporting evidence.
