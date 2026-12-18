# First publication and native typesetting

**Active integration plan · 18 December 2026 · Revision 2**

John approved the direction and sequence for replacing Typst on 18 December. Start with compatibility and one native callout. Prove a linked calculation before finishing mathematical typography. Keep the four-page editing alpha first, followed by the 25-page Fieldwork publication. Neither milestone needs to wait for the final removal of Typst.

This revision extends [Foundation consolidation and first publication, revision 1](FOUNDATION_AND_FIRST_PUBLICATION_2026-12-17.md). Keep its seven phases, evidence rules and exit tests. The [build guide](../BUILD_GUIDE.md#10-build-order) retains its numbered steps. The numbers 0–5 below refer only to replacing Typst. The [Studio plan](STUDIO_SHARED_TOOLS_2026-12-17.md#16-pagination-contract-for-c4c12) defines C7–C12 and the later work on relationships, tables and graphs.

## Where work resumes

**Next in Studio is C7f.** Resume a linked story at the earliest affected break and compare every changed frame, caret, break and overflow position with a fresh layout. Include a local edit and one that propagates through the book. Run the stage 0 checks below alongside this work. Preserve a cold layout as the independent comparison when testing cache changes.

| Build order | Publication work that continues | Native typesetting work |
|---|---|---|
| Phases 2–3 · guide steps 2–4 | Finish the edit, save, close, reopen, Undo and Redo path. Check recovery against a known revision. | **0** Record legacy behavior, physical sizes and identities. Prepare a reversible conversion trial. |
| Phase 4 · steps 8–11 | C7f incremental layout, C8 safe release of surplus pages and C9 settled destinations and generated matter. Keep real-font paragraph trials moving. | **1** Prove a callout through the editor and Docket text, then literal code. Start when stage 0 establishes the unit and ownership rules. |
| Phases 4–5 · steps 9–12 | C10 check moves and deletion across dockets. C11 compare screen and output. C12 measure local and cascading edits at 500 pages. | **2** Bring forward one exact calculation from phase 7. Use the same destinations and history as Studio. Include its dependent updates in the output and scaling checks. |
| Phases 4, 6 and 7 · steps 11–14 | Studio D covers relationships and recovery, E covers table ownership and F covers linked readers. Preserve the [technical insert cases](STUDIO_TECHNICAL_INSERTS_2026-12-17.md). | **3** Expand native tables and charts. **4** Finish display and inline math. Exercise the revised handout and package return trip as each part becomes available. |
| Phase 6 compatibility and release checks · steps 13–15 | Reopen, revise and export on a second installation. Verify the published outside-edit profile. | **5** Remove Typst from the application once the supported workflows pass without it. Decide when to retire the legacy decimal evaluator separately. |

A small linked example can run on a private draft while C8 and C9 progress. Enable it for authors only when its references, growth and mixed text/artwork history survive a save and reopen. General scripts, packages, international typography and PDF work retain their own acceptance cases.

## What is connected at the D9 checkpoint

The core at `fbfd520` and the separate application on `experiment/round-d9-desktop` at `0e9a490` have identical `crates/` trees. The application has its own Cargo manifest and lockfile. Desktop paths below refer to that revision. The [C7e report](STUDIO_SHARED_TOOLS_2026-12-17.md#c7e-checkpoint-2026-12-18) describes the last Studio integration checkpoint included here. Earlier references to C6b as the pushed baseline are historical.

| Path | Working evidence | Remaining connection |
|---|---|---|
| Docket text → proposed edit | [Studio](../../crates/studio/src/code/plan.rs) parses page and docket settings, checks edits privately and refuses a stale revision. | Add scoped story and insert views. Commit through the same reviewed edit used by the canvas. A preview alone never changes a file. |
| Story → frame → page | [Door](../../crates/door/src/story/measurement.rs) measures linked hosts. [Studio](../../crates/studio/src/pagination/allocation/linked.rs) plans continuation pages. D9 `desktop/src/book/native/gestures.rs` uses both for ordinary stories with at least two frames and explicit automatic overflow. | That path measures afresh and can release trailing generated frames. C7f handles reuse. C8 handles surplus pages. Manual overflow and single frames still have different desktop behavior. |
| Edit → save → reopen | [Document](../../crates/document/src/model.rs) has typed story, paragraph and frame rows. [Record](../../crates/record/src/publication_session.rs) saves the publication journal and backup. D9 keeps page artwork and assets in publication parts. | Preserve identities across the two representations. Demonstrate one reversible edit covering prose, objects and page changes. Retest interrupted writes and retry with the production reader. |
| Insert → page and reading edition | D9 `desktop/src/book/insert/typeset.rs` renders five kinds to PNG. `desktop/src/book/reading.rs` still emits table data, equation source and numbered targets. The [outside-edit profile](../CAPTION_EXCHANGE.md) covers selected captions and named whole millimetres. | Supply native geometry and source ranges to the page. Keep meaningful output and prove updates across views. The profile does not provide arbitrary Docket editing. |

Treat separate recovery, cache and desktop candidates as trials until integrated and rechecked. The [production gate](../../xtask/src/gate.rs) still lists X13, X14 and X15 as pending. Passing a desktop example supplies evidence for that example only.

## Replacement stages and exit tests

### 0 · Establish the comparison

1. Capture D9 callouts, code, tables, graphs and equations with their source, placement, reading output and history. Include a rotated object, a math cell, a graph with its table, the trigonometric plot and a continuation group. Record fonts, engine versions, build cost, memory and edit time. Compare one inline fraction and a tall symbol early to expose missing baseline metrics.
2. Check the desktop convention of 72 page units per inch against [Numbers](../../crates/numbers/src/measure.rs). D9 `desktop/src/book/native.rs` constructs pages with raw counts 640 and 840. [Studio’s existing test](../../crates/studio/tests/cases/code.rs) reads those counts as 0.012598 × 0.016535 pt. Define an explicit, versioned conversion. Verify a 640 × 840 pt page and a one-inch rule through editing, reopening and measured output. One inch must be 72 pt, 25.4 mm and 3,657,600 grid units. Never infer a file’s unit convention from its dimensions alone.
3. Validate repeated models, part order, page ownership, references and assets before proposing one logical owner per group. Retain the original when parts disagree. Compare old and new rendering per supported object, including nested content. Opening an old file must cause no conversion, journal write or page movement. Preview each conversion and make acceptance reversible.

### 1 · Prove a callout, then code

Use one styled, selectable callout at two frame widths. Resolve styles and pinned font inputs, return glyphs, rules and text ranges in grid units, and paint from that answer. Resize without pressing Apply, change a style, edit through Docket text, copy a selection and reopen. Check the canvas, thumbnail, page proof and reading edition. A stale proposal, cancellation or unchanged edit must leave the publication and history alone. Then test literal code with tabs, long lines and an explicit wrap or overflow rule.

Keep the [text interface](../../crates/text-seam/src/flow.rs) independent of the renderer. The [stand-in](../../crates/stand-in/src/lib.rs) is synthetic and D9’s font trial has restricted script, length and attachment coverage. Test unsupported text and unavailable fonts explicitly. Compare fresh and incremental answers with the same inputs and across machines with identical font bytes. Check visual differences separately.

### 2 · Link one sentence, equation, table and graph

Extend the pressure example in D9 `desktop/src/book/reading/tests.rs` as a new live case. Retain the imported CSV case independently. Select `q = rho * v^2 / 2` in prose, choose **Add Graph**, assign x to speed and y to pressure, set density to 1,000 kg/m³ and bind speed to one chosen occurrence in the sentence. Mark the pressure as a displayed result.

Change 3 m/s to 4 m/s. Expect 4,500 Pa to become 8,000 Pa in the sentence, table, graph and reading edition together. The formula stays symbolic. Numeric x positions 1, 2 and 4 have gaps in the ratio 1 to 2. Existing categorical charts keep equal spacing. Selecting the point must identify its inputs. One Undo restores the previous edition. Close, reopen, redo and export without the authoring host. Test duplicate words, deleted targets, cycles, incompatible units and failed final placement.

### 3 · Expand tables and charts

Give the docket one table with stable row, column and cell identities. Resolve external references to those identities. Support embedded and linked data, fixed and relative widths, merges, repeating headers and continuation frames. Test inserting and moving rows, editing from a middle part, growing and shrinking the existing 85-row example, protecting a photo page and rolling back a late failure. Reflow must advance or report the blocked item. Compare linked updates with full recalculation and count work after an unrelated edit.

### 4 · Finish mathematical typography

Preserve original notation, version, source and reference target. Specify the supported shorthand from saved examples and the palette. Check fractions, scripts, radicals, sums, integrals, stretchy delimiters, matrices and cases with pinned math font metrics. Verify baseline, line height, selection, numbering and references for inline and display equations. Keep the S10 trial page with a caption, footnote, inline equation and text wrapping around a turned figure. Report unsupported notation at its source and preserve the legacy rendition.

### 5 · Remove Typst

Run the application with Typst disabled. Check fresh-process open, edit, save, Undo, Redo, recovery, proof rendering and script-free reading export for each supported kind and combination. Preserve old source, actual fallback content and verified values wherever needed. If a reading result cannot be recovered, identify the missing result and refuse the affected export. Keep the compatible path until this works. Verify the release dependency tree, build time and executable size before deleting the old renderer. A package count alone cannot establish readiness.

## Decisions and limits

- **One editable model.** Extend Studio’s existing Docket grammar. Use stable identities with optional readable names. A scoped view preserves objects it omits. The project journal records accepted edits. Layout answers are derived from versioned inputs. Keep sufficient rendition data for unsupported content and missing packages.
- **One way to edit.** Canvas, Docket text, CLI and future scripts or AI use Door for the same review and acceptance. A private proposal can ask for fit, overflow, affected pages and errors. Scripts commit one group and never run again on reopen. The host language remains open.
- **Separate display and calculation.** Use the [C3 arithmetic rules](../BUILD_GUIDE.md#12-values-and-code) for new calculations. Drawing a radical requires no numerical square root. Preserve the old division, precision and `SIN`, `COS`, `SIND`, `COSD` and `SQRT` results until migration is verified. Approximate functions need a decision on domains, error bounds and rounding.
- **Scope of approval.** Keep Typst confined to the desktop comparison and compatibility work. The [text engine rules](../BUILD_GUIDE.md#11-the-text-engine) remain the reference for isolation and the difficult trial page. Their Typst-specific paragraph choice remains open under ruling 6. Preserve the [Document brief’s equation distinction](../briefs/DOCUMENT_BRIEF.md) between notation and rendition when evaluating a parsed representation. Ruling 8, the persisted grammar, font distribution, new dependencies, crate boundaries and file format changes require separate decisions.

For each stage, record the source revisions, first failing case, comparison, remaining limits and rollback path. Follow [revision 1’s evidence and change control](FOUNDATION_AND_FIRST_PUBLICATION_2026-12-17.md#evidence-and-change-control). Keep this revision intact and update the [active pointer](../BUILD_GUIDE.md#10-build-order) when the next dated plan is adopted.
