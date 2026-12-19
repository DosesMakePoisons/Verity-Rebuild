# D12 · Native linked layout and ordered data

**18 December 2026 · Starting at `1afbe50` on main**

Build these two parts together in the native app. Follow the [Docket sequence](DOCKET_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md) and the [shared data comparisons](SHARED_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md#first-comparisons).

1. **Studio C7f.** Use the active story’s checked cache for automatic linked text and frame resizing. Revalidate the native chain, coverage and proposed hosts on every pass. Compare the incremental and fresh answers, including rows, soft breaks, overset and both selection endpoints. Count line measurements for a local edit and a cascading edit. Use the old remainder when appending compatible frames. Reconsider earlier keeps from the natural lines before the last repair. Preserve the full calculation when styles, fonts, hard starts or geometry are incompatible.
2. **Stage 0, steps 1–4.** Bind ordered uses of exact D11 quantities in memory. One revision supplies the table, page graph and reading table with bars. Retain source and occurrence identities, authored places and dimensions through output. Test errors, repeated labels, reorder and the pressure change. Keep the legacy evaluator and Typst comparison renderer. Do not migrate publication data.

Continue with C8 contraction and C9 destinations. Run [the two pre-alpha checks](DOCKET_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md#before-the-four-page-editing-alpha) before the four-page editing alpha. Keep testing the [authoring vocabulary](DOCKET_AUTHORING_2026-12-18.md) with non-programmers now. General script execution starts at step 5 with one reviewed caption action after Door and Record, with explicit window preview at step 10. Persistent cross-object bindings, prose and displayed equations belong to stage 2.

## Trying D12

In the Windows editor choose a standalone shape or picture. Open Docket with F6. Click Flow, then + Add and enter `value @reference = 6000 [Pa]`. Press Enter. Use **Export table and graph** or F9, then choose a folder. Increase `@speed` from 3 to 4 with + and export again. In the pressure group the first bar changes from below the reference to above it. Read the same values in `values.xhtml` with scripts disabled.

- [Document](../../crates/document/src/calculation/series.rs) binds occurrences to sources within one read. Replacement previews retain this scope. Reopening or rereading creates a new scope. Display labels can repeat and move without changing the binding. The current UI groups custom declarations by dimension, then declaration order. It omits the five artwork placement fields.
- [The desktop adapter](../../desktop/src/book/insert/series.rs) passes one exact grid per dimension to both print and reading. Axis coordinates are approximate. Exact values stay in the tables even when bars coincide or a label is too wide to draw. Legacy magazines keep their existing evaluator. The proof creates new files only on explicit export. It adds no persistent link to a magazine insert.
- [Door](../../crates/door/src/story/measurement.rs) borrows a checked live proposal for each proposed chain and reprojects the final placement into editor frame numbers. [The text cache](../../crates/text-seam/src/cache.rs) retains the natural lines of a story with grouping rules in addition to its final answer. Its shared glyph runs stay immutable. The balancing pass can still revisit the entire story. Only line measurements were counted here. Input latency, memory on a full publication and artwork invalidation cost remain C12 work.

## Shared graph scale

The [revision 5 closeout](NATIVE_FORMATTING_AND_FIRST_PUBLICATION_2026-12-18.md#before-finishing-d12) uses one lazily prepared scale per immutable [grid](../../desktop/src/book/insert/grid.rs). The first graph request checks row limits, converts drawing marks and includes zero in the bounds. The page and reading views of a bound export borrow the same result. Separate legacy grids share the calculation but keep their existing minimum span. Table-only output does not require plottable numbers. Exact labels and comparisons stay independent of drawing coordinates.

Test mixed signs, one-sided ranges, zero, tiny ranges, collapsed drawing positions and invalid input with the series tests below. For −1.5, 0 and 4.5, the baseline belongs 25% from the left in reading output and 75% down the page plot. Keep the previous page and reading results as comparisons.

## Review checks

Cancelling a linked resize restores the original page IDs and host document along with the frame plan and both selection endpoints. Discard an unaccepted text trial and clear any staged publication before an independent rectangle edit. Reject paper that cannot hold the starting frame. When copying a linked fragment, trim whitespace only inside the visible range.

Compare keeps across two page assignments of the same frames and compare the native forced page start against a fresh placement. Use the export button and F9 with an out-of-range amount to test both input paths without opening a dialog. Both should name the value. The exported reading file has a Docket title and distinguishes the density, speed and pressure tables. The existing graph marks and exact data stay unchanged.

## Public interfaces and rollback

Document adds `Trial::series`, `Series`, `Sample`, `SeriesError` and `Unit::symbol`. The series exposes ordered rows, units, refresh, display rename and row moves. Door adds `Story::reflow` with `Reflow::measure` and `Reflow::place` for a checked proposal. The existing architecture directions stay unchanged. The two extra editor comparisons are test helpers. The internal desktop resize completion now returns a result so callers can handle restoration failures. Review the [generated item changes](../../maps/ITEMS.md) against `1afbe50`. To roll back, run the D11 build against the same magazine. Generated data proofs stand alone.

## Repeatable evidence

Run the [native comparisons](../../desktop/src/book/regression/growth/incremental.rs) in the desktop workspace with `cargo test --release --locked --offline automatic_ -- --nocapture`. In the four-frame, 26-paragraph case, the local edit measured 1 line against 52 with the cache disabled. The cascading edit measured 25 against 56. Adding capacity measured 39 against 156. Counts cover allocation and final placement. The tests compare fresh rows, frame geometry, breaks, caret occurrences, selections and remainder. [Text seam cases](../../crates/text-seam/tests/flow/continuation.rs) cover empty chains, Unicode remainder, growth, release, keeps and hard breaks.

Run `cargo test --release --locked --offline series_ -- --nocapture` for [exact consumer comparisons](../../desktop/src/book/insert/series.rs) and the [native pressure edit](../../desktop/src/book/regression/docket/series.rs). The proof checks 4500, 8000 and an unchanged 6000 reference, pixel files through Undo, the reading values and the original saved bytes. No new runtime, dependency or file format is required.
