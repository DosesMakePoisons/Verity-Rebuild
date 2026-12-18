# Shared language tools and first publication

**Active integration plan · 18 December 2026 · Revision 3**

John approved moving shared language tools, references and calculations ahead of the native insert renderers. An author should be able to change a speed once and see the same result in a sentence, a table, a graph and the reading edition. A new graph should need only a series of values and the existing drawing and measurement tools.

This changes the sequence in [revision 2](FOUNDATION_AND_FIRST_PUBLICATION_2026-12-18.md#where-work-resumes). Keep its [D9 comparison](FOUNDATION_AND_FIRST_PUBLICATION_2026-12-18.md#what-is-connected-at-the-d9-checkpoint), [stages 0–5 and exit tests](FOUNDATION_AND_FIRST_PUBLICATION_2026-12-18.md#replacement-stages-and-exit-tests) and [open decisions](FOUNDATION_AND_FIRST_PUBLICATION_2026-12-18.md#decisions-and-limits). Retain [revision 1's seven phases and evidence rules](FOUNDATION_AND_FIRST_PUBLICATION_2026-12-17.md#phases-2-through-7), the [guide's step numbers](../BUILD_GUIDE.md#10-build-order) and the [Studio sequence](STUDIO_SHARED_TOOLS_2026-12-17.md#16-pagination-contract-for-c4c12). The four-page editing alpha precedes the 25-page Fieldwork publication. Neither waits for Typst removal.

## Build order

| When | Build | Evidence required before the next consumer relies on it |
|---|---|---|
| Stage 0 alongside Studio C7f · phases 2–3, steps 1–4 | Capture the current Docket, unit and numeric cases below. Reuse Studio's readers for source locations, names, quoted text, identity references and decimal literals. Keep field rules with the field. | Existing Docket output, diagnostics and full-document trials still agree. Demonstrate a scoped edit that preserves everything outside its scope. Check the one-inch rule and capture old insert output before changing any renderer. |
| Stage 0 before the first native insert · steps 2–4 | Bind a small set of Document values by identity. Derive one exact calculation and one ordered series in memory. Give the D9 table, page chart and reading export the same resolved grid for a single revision. Keep Typst drawing the comparison page. | Compare actual inputs at all three consumers, including precision, errors and source IDs. Exercise a rename, reorder, duplicate label, missing target and cycle. Keep legacy calculations available. This proves shared data before new drawing work. |
| Stage 1 · phase 4, steps 8–11 | Use the shared readers, reviewed changes and identities for a native callout, then code. Share text measurements and source ranges with story layout. | Run the [callout tests](FOUNDATION_AND_FIRST_PUBLICATION_2026-12-18.md#1--prove-a-callout-then-code) at both widths. A style change can remeasure text without running a formula. |
| Stage 2 · phases 4–5, steps 9–12 | Connect one selected speed in prose to the equation, table, graph and export. Bring this small binding and calculation case forward from phase 7. | Run the [pressure test](FOUNDATION_AND_FIRST_PUBLICATION_2026-12-18.md#2--link-one-sentence-equation-table-and-graph), including grouped Undo, reopen, Redo and export. Add a minimum or maximum caption from the series without changing the grid editor or formula parser. |
| Stages 3–5 · steps 11–15 | Expand tables and graphs, finish math typography and retire Typst after compatibility checks. Reuse the same identities, values, measures and drawing operations. | Keep the [technical insert cases](STUDIO_TECHNICAL_INSERTS_2026-12-17.md), full recalculation comparison, publication proofs X13–X15 and second-installation checks. Retiring the legacy evaluator remains a separate decision. |

Continue C7f, C8 and C9 in their existing order. The small in-memory calculation can run while pagination work continues. The first durable linked edit still needs Door, Record, settled placement and the mixed story and artwork history tests. General constraints, scripting and live data retain their later milestones.

## Ownership and boundaries

| Responsibility | First place to extend | Contract to share |
|---|---|---|
| Reading and diagnostics | Studio [parser](../../crates/studio/src/code/parse.rs), [units](../../crates/studio/src/code/units.rs) and [diagnostics](../../crates/studio/src/code.rs) | Preserve original UTF-8 ranges, line and column, quoting, names, literal digits and decimal places. Keep distinct grammar rules for prose, formulas and math. Check subtraction in `a-b` and a single reference in `@load-cases` as draft cases. |
| Arithmetic and lengths | Numbers [decimals](../../crates/numbers/src/decimal.rs), [ratios](../../crates/numbers/src/ratio.rs) and [measures](../../crates/numbers/src/measure.rs) | Keep whole numbers, exact ratios and decimals. Distinguish physical lengths, data units and relative column shares. Each field sets its range. Preserve authored decimal places before length normalization. |
| Targets and uses | Document [identities](../../crates/document/src/identity.rs) and [text origins](../../crates/document/src/publication.rs) | Distinguish a source ID from each occurrence and its formatting. Resolve names and cell addresses to identities. Rename and reorder preserve the target. Copies need fresh IDs and an explicit rule for links. Reject unsafe deletion and diagnose unresolved imported targets. |
| Formulas and series | Document under [C1–C4](../BUILD_GUIDE.md#12-values-and-code) and the [Document brief](../briefs/DOCUMENT_BRIEF.md) | Preserve authored expressions and bindings. Derive typed results for a revision, with ordered source IDs, units of measure and errors. Distinguish text, blank, zero, absent references and failed calculations. Keep calculation rounding separate from display rounding. |
| Review and history | [Door](../../crates/door/src/group.rs), [Document](../../crates/document/src/change.rs) and [Record](../../crates/record/src/publication_session.rs) | Canvas, Docket text, CLI and later automation propose the same typed changes. Preview privately. Check the base revision and final fit. Accept once as one reversible edit. Rejection, stale input or cancellation leaves the journal and artwork alone. |
| Layout and output | [Text seam](../../crates/text-seam/src/flow.rs), [placement](../../crates/placement/src/lib.rs), [Studio](../../crates/studio/src/pagination/settle.rs) and the desktop display list | Share available width, ascent, descent, baseline, overflow, glyphs, fills, strokes, paths and source ranges. Keep cell, fraction and graph layout local. Send headers, values, equation sources and reading order directly to reading export. |

Math notation can be displayed without evaluation. Only explicitly bound, supported expressions calculate. Reject formula cycles. Keep Studio's bounded pagination passes separate so changes to line width cannot change a formula's answer. Compare with a fresh calculation before adding dependency indexes. An unrelated prose edit should run zero formulas.

Keep the [permitted dependency directions](../../maps/ARCHITECTURE.md). Studio and Door can both use Document. Keep the parser out of Door and the CLI. If a second host needs to read Docket directly, review a small first-party reader and writer depending only on Numbers and Document. Change the parts table and its gate together if approved. This sequence introduces no general utilities crate, new dependency, persisted grammar or file format.

## First comparisons

The core at `fbfd520` supplies the public Studio and Numbers controls. In the separate D9 desktop at `0e9a490`, [grid resolution](https://github.com/DosesMakePoisons/Verity-Rebuild/blob/0e9a4907c199126c73d790c2c5c11df8b992fefe/desktop/src/book/insert/formula.rs#L10-L35) produces strings. The [page chart](https://github.com/DosesMakePoisons/Verity-Rebuild/blob/0e9a4907c199126c73d790c2c5c11df8b992fefe/desktop/src/book/insert/typeset.rs#L195-L207) and [reading bars](https://github.com/DosesMakePoisons/Verity-Rebuild/blob/0e9a4907c199126c73d790c2c5c11df8b992fefe/desktop/src/book/reading.rs#L258-L272) convert them separately to floating point. Printed pixels alone can conceal a lost distinction.

| Case | Comparison |
|---|---|
| `1in`, `72pt` and `25.4mm` | Independently obtain 3,657,600 grid units in both page dimensions. Check a 640 × 840 pt page against explicit unit counts. Preserve the D9 raw-count distinction and require a versioned conversion. |
| Quoted Unicode name and malformed reference | Check UTF-8 offsets and human line and column independently. Keep the [full Docket planner](../../crates/studio/src/code/plan.rs) separate from scoped edits. In a full plan an omitted page can become a verified deletion. |
| `=1.20` and `=1.2` | D9 resolves both to `1.2`. Preserve the same amount and different authored precision. |
| `=1/3*3` | D9 yields `0.9999999999999999999999999999` and chart conversion yields `1.0`. Exact evaluation must give `1/1` before display. |
| `1000000000.00000001` and `1000000000.00000002` | The chart conversion collapses these amounts. Preserve their ordering in the typed series before drawing. |
| Density 1,000 kg/m³, speed 3 then 4 m/s | Pressure changes from 4,500 to 8,000 Pa. Check the selected occurrence, dependent displays and unchanged symbolic equation independently. |

Keep the legacy evaluator for old inputs, including its rounding and approximate functions. Compare old and new results before an explicit, reversible conversion. Opening a file never performs the conversion. Preserve the previous input, results and rendition when conversion fails.

## Parallel work and integration

While D10 is active, use a pinned snapshot and a separate build folder for the cases, private Studio reading tools and in-memory Document trials. Leave D10's publication, exchange, layout, package, desktop, manifests, gates and generated maps to its own worktree. Recheck the actual integration base before connecting consumers. Rebuild maps from the combined sources and rerun both the controls and the changed paths.

Extend [xtask maps](../../xtask/src/maps.rs) after that integration. Show the owner, source, limits, tests, callers and outside requirements for each shared operation. Derive source paths and dependencies mechanically. Distinguish documented callers from verified ones and separate core, desktop and test-only use. Start with Studio's decimal use in the length reader. Keep one generated inventory.

Record each candidate's base, failure, comparison, limits and rollback under [evidence and change control](FOUNDATION_AND_FIRST_PUBLICATION_2026-12-17.md#evidence-and-change-control). Preserve this revision and update the [active pointer](../BUILD_GUIDE.md#10-build-order) with the next dated plan.
