# Native formatting and first publication

**Active integration plan · 18 December 2026 · Revision 5**

John asked to place all 164 formatting tasks in the build order, prioritizing shared Verity tools and minimizing outside dependencies as Typst is removed. This revision schedules the work. The [task catalog](FORMATTING_TASKS_2026-12-18.md) records the intended author experience and comparison sources. Proposed spellings still need author trials.

Keep [revision 4](DOCKET_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md) for the Docket language, review path, scripting boundaries and pre-alpha checks, [revision 3](SHARED_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md) for shared owners and comparisons, [revision 2](FOUNDATION_AND_FIRST_PUBLICATION_2026-12-18.md#replacement-stages-and-exit-tests) for replacement stages 0–5, and [revision 1](FOUNDATION_AND_FIRST_PUBLICATION_2026-12-17.md) for publication phases and evidence. Use the existing [guide steps](../BUILD_GUIDE.md#10-build-order) and [Studio C7–C12 order](STUDIO_SHARED_TOOLS_2026-12-17.md#16-pagination-contract-for-c4c12). These schedules overlap.

## What changes first

1. **D12 closeout.** Keep the two existing proofs together. Consolidate the graph scale as a small, separately reviewable change before final review. No new renderer, syntax, saved identity or package belongs in that change.
2. **[D13](D13_CONTRACTION_AND_MEASUREMENT_2026-12-18.md) begins C8a alongside shared physical measurements.** Finish C8b–e before C9. In parallel, continue stage 0 compatibility, the physical-unit comparison, Docket vocabulary trials and the shared ownership map. Use C9 destinations for later references. Keep a single C10–C12 sequence for moves, output comparison and performance.
3. **Before the four-page editing alpha**, close both [existing release blockers](DOCKET_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md#before-the-four-page-editing-alpha). Step 3 protects a competing Save As destination. Step 4 protects a calibrated CAD detail from Duotone through reading export. The later importer work does not defer this check. Keep all earlier acceptance cases.
4. **Prove a native callout, then literal code**, after stage 0 units and ownership. Use those consumers to prove a shared style, text measurements and editable geometry. Bring forward a single linked pressure example before broadening tables, charts and math. The four-page alpha precedes the 25-page Fieldwork publication. Neither waits for the catalog or final Typst retirement.

## Before finishing D12

The [D12 candidate](D12_NATIVE_LAYOUT_AND_SERIES_2026-12-18.md) at base `1afbe50` already has two useful shared paths. [Series](../../crates/document/src/calculation/series.rs) holds ordered source and occurrence identities within one read, with exact magnitudes and original quantities. The [text cache](../../crates/text-seam/src/cache.rs) retains checked lines and recomputes boundary decisions. Preserve these limits. Do not persist the temporary occurrence numbers or equate measurement counts with native latency.

**One recommended change, still to build.** The [page chart](../../desktop/src/book/insert/typeset.rs) and [reading bars](../../desktop/src/book/reading.rs) both call [Grid](../../desktop/src/book/insert/grid.rs), then separately calculate the range around zero. Have Grid prepare the checked drawing values, low, high and usable span for both consumers. Keep the first implementation private to the existing desktop insert code. Share one prepared result for a bound export where both outputs are requested. Keep orientation, pixel or point conversion, label placement and CSS formatting with the output. Never use approximate coordinates to reconstruct an exact value, a rank or a table label.

- Preserve the existing legacy floor for very small ranges, the full nonzero span for bound series and a defined scale for all zeros. Keep table-only output independent of plot limits. Preserve the current row, finite-value and magnitude refusals.
- Compare all-positive, all-negative, mixed, all-zero, very small signed and near-equal exact values. For −1.5, 0 and 4.5 the reading zero is 25% from the left and the print zero is 75% down the plotting height. The two visible lengths are in a 1 to 3 ratio. Check against known answers, including unchanged legacy output, independently of the shared helper.
- Reuse the [series comparisons](../../desktop/src/book/insert/series.rs), [signed reading case](../../desktop/src/book/reading/tests.rs), [native pressure edit](../../desktop/src/book/regression/docket/series.rs) and [incremental flow comparison](../../desktop/src/book/regression/growth/incremental.rs). Check rejection without a saved edit, Undo, Redo, unchanged file bytes and fresh layout. Review the final D12 diff independently. If the extraction changes legacy output, isolate or revert it and retain the two existing controls.

**Avoid going further back.** Keep D11's fixed artwork header for this proof. Before adding placement fields, replace the positional exclusion used by [series collection](../../desktop/src/book/insert/series.rs) with a shared field role owned by the selected scope. Test an extra geometry field and a legitimate custom value together. Before saving links across objects, establish durable identities and migration. Before enabling live wrapping, give allocation and final placement identical exclusions. These have later consumers and would expand D12 beyond its current comparisons.

## Where shared work lives

Follow the [architecture directions](../../maps/ARCHITECTURE.md) and [ownership table](SHARED_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md#ownership-and-boundaries). Build the smallest shared operation in the existing owner at its first use. Demonstrate the second caller before widening a boundary.

| Shared work | Owner and first consumers |
|---|---|
| Names, units, hints and errors | [Studio](../../crates/studio/src/code/units.rs) reads source locations and typed fields. [Numbers](../../crates/numbers/src/measure.rs) owns arithmetic, ratios and physical conversion. Page dimensions and placement offsets have distinct range rules. |
| Meaning, identities and effects | [Document](../../crates/document/src/identity.rs) owns sources, occurrences, values and relations. Studio resolves user wording. [Door](../../crates/door/src/group.rs) checks a private proposal. [Record](../../crates/record/src/publication_session.rs) keeps the accepted change. Share this path across visual edits, Docket and reviewed actions. |
| Fonts, space and story coverage | [Text seam](../../crates/text-seam/src/flow.rs) supplies measured rows, baselines and ranges. [Placement](../../crates/placement/src/lib.rs) accepts frame obstacles. The [native frame builder](../../desktop/src/book/native/gestures.rs) still passes an empty list. Pass matching revisioned geometry to allocation and final composition. Invalidate affected frames and check against a cold result before optimizing. |
| Points, outlines and marks | [Shapes](../../crates/shapes/src/lib.rs) distinguishes local and page points. The [display list](../../desktop/src/display.rs) currently has fills, images and glyphs. Add tested paths and strokes there for leaders, axes, rules, fraction bars and ornament. Keep table sizing, equation layout and graph scales with their features. |
| Destinations and output | [Studio pagination](../../crates/studio/src/pagination/settle.rs) settles revision-specific destinations. Keep ordered text, data, equation source and semantics available to [reading output](../../desktop/src/book/reading.rs) independently of the drawing. |

**Vocabulary work can start now.** Test the [authoring examples](DOCKET_AUTHORING_2026-12-18.md), [grammar](DOCKET_GRAMMAR_2026-12-18.md) and [page proposal](DOCKET_PAGE_DESIGN_2026-12-18.md). One entry per concept should supply the accepted spelling, search words, allowed object, type, default, units, conflicts, examples, accessible name and support status for the reader, inspector, help and completion. Try “point to”, “follow”, “keep”, “match”, “wrap”, “repeat”, “apply” and “lock”. Let users predict what will change before seeing syntax. Show hints outside source. Distinguish approximate display from actual loss. Record keyboard and spoken feedback.

**Keep the tools findable.** Extend the existing [map generator](../../xtask/src/maps.rs) after integration as scheduled in revision 3. Start with precision in the length reader and the two chart consumers. Record owner, file, callers, comparison, limits and external requirements. Distinguish planned and verified use. Avoid a catch-all utilities crate or another hand-maintained ownership inventory.

## Task placement

Each number has one primary delivery point in the [catalog](FORMATTING_TASKS_2026-12-18.md). Earlier work provides prerequisites. Later integration and regression checks still apply. The examples below set a first useful comparison for each group. They do not add 164 release gates.

- [Physical measures](#physical-measures) · Steps 1–4
- [Targets and editing](#targets-and-editing) · Steps 2–4 · Studio D
- [Page contraction](#page-contraction) · C8a–e
- [Settled destinations](#settled-destinations) · C9a–g
- [Drawing commands](#drawing-commands) · Steps 7 and 10
- [Text and paragraph measurement](#text-and-paragraph-measurement) · Steps 8 and 11
- [Placement and story flow](#placement-and-story-flow) · Steps 8–11
- [Native callouts and code](#native-callouts-and-code) · Stage 1 · steps 8–11
- [Relationships and page proof](#relationships-and-page-proof) · C10–C12 · Studio D
- [Linked values](#linked-values) · Stage 2 · steps 9–12
- [Tables and charts](#tables-and-charts) · Stage 3 · Studio E and F
- [Math typography](#math-typography) · Stage 4 · Studio F
- [Required imports](#required-imports) · Step 12
- [Reading and release](#reading-and-release) · Steps 13–15
- [Styles and editions](#styles-and-editions) · Phase 7 · after steps 5 and 10, extensions at 16–18
- [Specialist designs](#specialist-designs) · Step 18 · as needed

### Physical measures

**Steps 1–4** · Tasks 046, 055, 160

Extend the Studio reader and Numbers. Keep explicit source units, exact length, typed precision, origin, rounding direction and loss. Use one versioned adapter for legacy desktop page units. Separate distances, percentages with a named base, angles and scientific quantities.

**First comparison**  Compare one inch, 25.4 mm, 72 pt and 3,657,600 grid steps through reopen and measured output. A 5 mm hint may abbreviate inches. An input of 0.00001 mm loses 0.44 step on placement. Neither rewrites the source. Recognize Letter, compare both A4 neighbors and allow an intentional exception.

### Targets and editing

**Steps 2–4 · Studio D** · Tasks 001, 002, 006, 010, 021, 066, 158, 159

Start the [shared publishing actions](DOCKET_PAGE_DESIGN_2026-12-18.md#one-operation-for-each-publishing-action) as vocabulary and example trials alongside C8. Use the same operation for a button, gesture, Docket edit and eventual reviewed script. Distinguish persistent properties, one-time commands and layout questions. First compare proportional resize, compression and three crop choices with a second placement following at a locked gap. Test individual field locks, placement in thirds and conflicting anchors before enabling edits. Keep the live page and history work in its existing sequence.

Give Document stable source IDs and separate uses for placements, ranges, terms, rows and samples. Reuse the same target lookup, style scope, preview and locks from the canvas and Docket. Start with one style and one selection. Add chapter and whole-publication scopes when their targets can be resolved.

**First comparison**  Rename and reorder repeated labels. Two crops share one asset. Preview matching captions, inherited settings and protected exceptions. Replacing a block respects a lock. A frozen width detaches, a locked link follows. A deleted target stays unresolved. One accepted change survives Undo, reopen and Redo.

### Page contraction

**C8a–e** · Tasks 060

Start with a read-only decision per surplus page after frame release. Then detach reversibly, validate the whole removal, restore focus and exercise file recovery. Keep ownership by page identity.

**First comparison**  An automatic surplus page disappears. A page with authored furniture, protected work or an intentional blank survives. Compare fresh layout, selection and history after reopen.

### Settled destinations

**C9a–g** · Tasks 009, 047, 049, 075–080, 084, 086, 139

Settle one destination table for parity, displayed folios, running heads, links, generated lists, contents and index marks. Mark first occurrences by identity. Reuse the existing pass budget and cycle diagnostics.

**First comparison**  Inserting a contents page moves a target to the opposite side. Check the physical page, label, running head, index range and reference together. Report a non-settling loop without installing a partial result.

### Drawing commands

**Steps 7 and 10** · Tasks 013, 014, 067–070, 073, 074

Start with Shapes points, transforms and paths. Extend the existing desktop display list with the smallest path and stroke commands needed for a leader and table rule. Add clips, joins, dashes, paints and swatches as consumers appear. Share a bounded repeat along an edge before filling an area.

**First comparison**  Use the same stroke for a connector and a chart axis. Test local to page coordinates after rotation, arrowheads at either end, clipped output and zero or excessive repeats. A 104 mm run accepts seven 10 mm motifs with six 5 mm gaps and 2 mm left at each end. Reserve each corner once.

### Text and paragraph measurement

**Steps 8 and 11** · Tasks 022–041, 043–045, 087–090

Use the text seam, font and real-engine trials for glyph runs, available width, baselines, source ranges and line decisions. Bring basic type, direction, paragraph spacing and keeps first. Exercise advanced font axes, language-specific details, decorations and list variants as separate cases.

**First comparison**  Compare local and cascading breaks with fresh layout. Preserve both caret positions at a shared break. Check mixed scripts, missing glyphs, an inline fraction, a protected number with its unit and a kept heading. Show the actual font and cause of a moved line.

### Placement and story flow

**Steps 8–11** · Tasks 007, 008, 017, 042, 048, 050–054, 056–059, 061, 063, 095, 157

Use the [caption fit trial](DOCKET_PAGE_DESIGN_2026-12-18.md#caption-fit-in-both-directions) to compare automatic height, reserved lines and a maximum line count. Measure a two-to-three-line change and offer explicit repairs. Exercise [overlap, stack order and wrapping](DOCKET_PAGE_DESIGN_2026-12-18.md#thirds-spacing-and-overlap) separately. Check the same preview, single history step and reopened result through each editing route.

Connect one rectangular image and its caption to both allocation and final placement. Keep one story with views of the exact current frame ranges. Build shared available-space and intrinsic measurements for margins, columns, fitting and panels. Add multiple obstacles, rotation, drop caps, contours and multiple clear intervals in that order.

**First comparison**  Move a picture between two frames. Recheck old and new occupied bands, displaced lines, keeps, downstream words, both selection ends and overset. Compare with a cold layout. A folded excerpt and its word count match frame 3. Empty frames wait. A whole story is counted and read once.

### Native callouts and code

**Stage 1 · steps 8–11** · Tasks 011, 015, 018, 091, 092

After stage 0, give one callout a role, title, body, style and selection in both editors. Then add literal code. Start a straight leader once paths and target geometry exist. Use the selected occurrence of a word, original image point or code range.

**First comparison**  Resize, crop and rotate the photo. The caption follows the visible edge and the note follows the lantern. When the crop hides it, offer a decision. Insert a line before a code annotation. Copy literal code without the gutter or any execution.

### Relationships and page proof

**C10–C12 · Studio D** · Tasks 020, 064, 081, 161, 162, 164

Use C9 destinations for cross-page leaders, notes and panel references. Check linked excerpts against source edits. C10 checks moves and deletions. C11 compares page and reading results. C12 measures native edits and propagation. Extend more complex relationships after their base cases.

**First comparison**  Move one endpoint to another docket. Offer paired page references or refuse the unsafe group. Compare visual order, actual reading order, blanks, overset, callouts and footnotes. Benchmark 500 pages with font work, layout passes, time, allocations and affected frames.

### Linked values

**Stage 2 · steps 9–12** · Tasks 016, 116, 135

Bind the selected prose occurrence, symbolic equation, result, table, graph, caption and reading output to one Document revision. Keep calculation order independent of pagination. Page totals require settled layout and a separate bounded check.

**First comparison**  Change speed from 3 to 4 m/s at 1,000 kg/m³. All numeric outputs move from 4,500 to 8,000 Pa while the formula remains symbolic. A pinned sample follows the same row after sorting. A highest-value rule can move and must handle ties.

### Tables and charts

**Stage 3 · Studio E and F** · Tasks 096–106, 119, 120

Give one table stable row, column and cell identities. Keep track sizing, merging and continuations in the table. Use typed series and shared scales for plots. Put rounding, alignment and uncertainty in display settings. Start with native data and add external readers only at the appropriate importer step.

**First comparison**  Edit an 85-row table from the middle. Repeat headers and keep subtotals with the right rows through growth and contraction. Compare numeric x gaps for 1, 2 and 4 against categorical spacing. Include missing values, equal-looking points, mixed signs and a failed late placement.

### Math typography

**Stage 4 · Studio F** · Tasks 012, 107–115

Test one inline fraction and a tall symbol early. Finish fraction, radical, script, limit, alignment, matrix, case, brace and delimiter layout here. Reuse measured baselines, paths and source ranges. Notation alone does not request calculation.

**First comparison**  Attach a note to the second occurrence of a symbol. Preserve selection through a reformat. Check the real-font S10 page with inline math, caption, footnote and a turned figure. Retain the previous rendition and source on unsupported input.

### Required imports

**Step 12** · Tasks 019, 118

Use the existing equation, notebook plot and CAD acceptance cases. Preserve original source, named revision, scale and fallback. Reuse the same two-point geometry for a dimension line and leader.

**First comparison**  A refreshed 1:50 detail retains the sealed measurement. Changing the page view cannot alter the source distance. A failed refresh leaves the previous publication and references intact.

### Reading and release

**Steps 13–15** · Tasks 134, 147–156

Start meaningful XHTML in step 4. Carry semantic roles, text alternatives, equation source, headings, table relationships, metadata and reading order beside drawing commands. Reuse that content for EPUB and print proofs. Check PDF profiles separately. Defer optional delivery variants until needed.

**First comparison**  Trace one revision through screen, reading order, script-free output, PDF and a second installation. Reject missing meaningful content. Check scale, bleed, clipping, fonts, repeated decoration, private data and explicitly selected attachments. Exercise X13, X14 and X15.

### Styles and editions

**Phase 7 · after steps 5 and 10, extensions at 16–18** · Tasks 003–005, 065, 071, 082, 083, 085, 130–133, 136, 138, 163

After the first scoped rule and reviewed change path, build reusable styles, slots, edition choices and repeatable groups. Reuse the edge motif for two-axis tiles, the track solver for mosaics and the target model for citations and glossary entries. Leave automatic execution, layout queries in scripts and live data under their existing decisions.

**First comparison**  Preview three records with one missing photo, compare a translated edition and verify that answer material is absent from the student release. Explain required versus preferred constraints. Confirm an inert reopen and one Undo for an accepted group.

### Specialist designs

**Step 18 · as needed** · Tasks 062, 072, 093, 094, 117, 121–129, 137, 140–146

Use named shapes, ports, paths, anchors, labels, styles and data for specialist layouts. Begin with a saved design and a real publication. Defer additional formats, complex routing, map projections, notation engines and other specialist algorithms until there is evidence of need.

**First comparison**  Compare two actual uses of a shared operation before widening it. A diagram must keep an ordered explanation. Preserve unknown source and a usable fallback. Check repeat bounds, offline resources and package round trips before broadening support.

## Dependency and release decisions

- **Build in Verity first.** Package examples describe desired results only. Reproduce the behavior with original implementations in existing parts. This plan adds no dependency, interpreter, plugin host, crate, storage schema or automatic import. Prefer a smaller supported case or defer a specialist feature before proposing outside code. Keep the existing rulings for justified exceptions, fonts, the real text-engine trial and execution permissions.
- **Keep script and extension work in order.** Step 5 still starts with typed inputs and one reviewed caption action after Door and Record. Step 6 proves the package return trip. Step 10 introduces explicit preview in the window. Step 14 repeats the full trip. Step 17 retains its shared-work obligations. Reusable formatting and linked data must work without scripts. Opening a document never runs an authoring action.
- **Retire Typst at stage 5.** Keep it confined to comparison and compatibility during replacement. Preserve the existing callout, code, table, graph and equation cases. Check fresh-process open, edit, save, recovery, Undo, Redo, proof and script-free reading on supported cases with Typst disabled. Retain original source, values and fallback for old material. Record direct and indirect desktop dependencies before and after, binary size, build time and native runtime cost. Verify the dependency has left the release tree. Specialist packages and complete parity with the catalog are outside this exit test.

## Evidence and change control

For each landing record base, changed inputs, failing and passing examples, independent comparisons, costs, limitations, compatibility, rollback and blind review. Keep the existing map, gate, evidence and comment-review rules. The rollout order applies to native work. The catalog is a set of author goals, without an assertion that the syntax or feature is available today. Preserve this revision and update the [active pointer](../BUILD_GUIDE.md#10-build-order) when adopting the next dated plan.
