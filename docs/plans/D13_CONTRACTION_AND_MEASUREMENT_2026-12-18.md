# D13 · Page contraction and shared measurements

**18 December 2026 · In progress on `codex/round-d13` from [D12](D12_NATIVE_LAYOUT_AND_SERIES_2026-12-18.md) at `c4f880e`**

Run [C8a–e](STUDIO_SHARED_TOOLS_2026-12-17.md#c8-release-surplus-pages-without-losing-authored-work) alongside [physical measures](NATIVE_FORMATTING_AND_FIRST_PUBLICATION_2026-12-18.md#physical-measures). Use the same page identities, page facts and exact lengths across Studio and the native editor. Keep the two [pre-alpha checks](DOCKET_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md#before-the-four-page-editing-alpha) in their existing positions.

## What works in Studio

**C8a.** [Allocation::review_surplus](../../crates/studio/src/pagination/contraction.rs) reports a decision for each candidate on the draft after frame release. It reuses the linked story and policy checks, measured fragment order, UTF-8 break positions, full paragraph coverage and Document’s frame occupancy check. A host callback on that same draft must account for artwork, direct page references and other dependencies. References to surviving story content follow the story. Missing evidence blocks eligibility.

| Result | Example | Effect |
| --- | --- | --- |
| Eligible | Empty continuation owned by this story with removal enabled and all checks clear | Candidate for a later removal proposal |
| Retain | Authored or reserved page, foreign owner, surviving frame, retained space or independent photo | Keep the page with its reason |
| Unresolved | Missing story, invalid text coverage, missing page, conflicting demand or incomplete host evidence | Recheck before proceeding |

The [three-page test](../../crates/studio/tests/cases/allocation/contraction.rs) constructs a detached revision in memory. Both continuations have frames before release. Afterwards the photo keeps the middle page and the empty last page qualifies. The operation issues no writes, removes no pages and spends no identities. The caller must remeasure after edits. Equal-length changes can leave valid byte positions while changing layout. Bind the measurement to the current revision before any deletion. Real desktop resource inspection and reversible detachment remain ahead.

**Physical lengths.** The [Studio reader](../../crates/studio/src/code/units.rs) accepts `mm`, `cm`, `in`, `inch`, `inches` and `pt`, with or without a space. Signed offsets and positive page dimensions share one conversion. Centimetres use ten times the Numbers millimetre ratio. Keep the source spelling, typed places, selected unit, rounding direction, cause and signed grid loss available while reading. Display conversions return their own rounding result. They never replace the input.

| Example | Checked behavior |
| --- | --- |
| `1inch`, `2.54 cm`, `25.4mm`, `72pt` | Exactly 3,657,600 steps |
| `5.00 mm` | Approximately 0.1969 inches at four places. The placement remains 720,000 steps. |
| `0.00001mm` | One step, 0.44 step below the exact input |
| `size: 8.5inch × 11 inches` | Same new page as `Letter` or `US Letter`. The reader also accepts `x`. |
| `size: A4` | 210 × 297 mm. A nearby custom input stays custom even if it rounds to the same grid point. |

[Paper and trim comparisons](../../crates/studio/src/code/paper.rs) recognize portrait and landscape and check both authored neighbors in the docket. Reserved and generated pages are skipped. An acknowledgement belongs to the exact current page, proposed trim and neighbors. A reorder or size change may bring the warning back. The caller holds the acknowledgement in memory.

[The physical tests](../../crates/studio/tests/cases/code/physical.rs) check a new page through Document snapshot reopen, Undo and Redo. Existing page sizes remain read-only. Formatted source still uses canonical points. The original spelling is available in the live measurement only. Recognize live input exactly. For a reopened page, compare stored grid dimensions with the preset because formatted A4 points are rounded. The current reader uses `A4`, `Letter` and `US Letter` with the capitalization shown. Positive offsets have no leading `+`. Revisit accepted spellings when wiring native hints. The Windows Docket, journal and export formats are unchanged.

## Next work in this round

1. **C8b.** Archive the actual linked frame IDs, chain positions, geometry, assets, references and navigation needed to reverse detachment. Connect desktop evidence to the read-only decision. Verify exact Undo and Redo before enabling deletion.
2. **Shared measures.** Build one versioned adapter for legacy native page counts. Preserve raw 640 × 840 counts until the conversion is explicit. Check measured output and file reopening before connecting physical placement, muted hints and [neighbor warnings](DOCKET_PAGE_DESIGN_2026-12-18.md) to the native window.
3. **C8c–e.** Revalidate a complete removal proposal, settle layout, restore focus and selection, invalidate affected previews and exercise history, save failures, backup and recovery. Keep C9 after these checks.

## Verification and interface changes

Run `cargo test --locked --offline -p verity-numbers -p verity-studio` followed by Quick and Full. Compare [the item map](../../maps/ITEMS.md) with `c4f880e`. Studio adds `measure`, `Measurement`, `PhysicalUnit`, `Paper`, `TrimComparison` and the contraction review with its evidence, decisions and reasons. Four Rust files and this plan are new. No files moved or disappeared. Numbers keeps its public interface. There are no new dependencies, architecture edges or stored fields.
