# Foundation consolidation and first publication

Active development plan · 17 December 2026 · Revision 1 · Baseline 4e8661f plus the Comment26 working changes

Our next production candidate should let an author edit a formatted story, close the publication, reopen it in a fresh process and continue the same work. Each phase must advance that workflow. The December 23 checkpoint is an opportunity to review evidence, not a promised ship date.

This plan sets current integration priorities. It supersedes the sequence of stand-alone identity and coordination investigations. The [build guide](../BUILD_GUIDE.md#10-build-order) retains the original part numbers, long-term obligations and rulings. Keep the [Numbers](NUMBERS_PLAN.md) and [Document](DOCUMENT_PLAN.md) plans as design history. Where an experiment would change a ruling, record the conflict and seek a decision before adoption.

## The publication we will build

Start with an eight-page magazine containing two linked text frames, a story with several paragraphs, character emphasis, paragraph styles, a caption anchored to an image, curved wrap and one calculated relationship. Grow the same fixture in stages. Keep a small, deterministic version suitable for regression tests. Use a repeated phrase such as “alpha echo echo” to show that an anchor follows the intended occurrence when the author edits the first paragraph.

The author changes the opening paragraph, splits and rejoins text, moves a frame and observes reflow. Save, close, reopen in a new process, undo and redo across text and frame edits, then reopen again. Compare object identity, content, order, style references, anchors and revision history. Compare layout under the same engine and font inputs. Also interrupt a save and check recovery. An incomplete layout may be saved with a publishing warning. A structurally invalid edit must leave the last accepted state intact.

## Principles and responsibilities

- Document owns durable identities, authored content, relationships and constraints. A selection can refer to a stable entity and position while the viewport stays local to the session. Define what a split, join, deletion or later revision does to that position.
- Numbers owns exact units, conversion, precision limits and rounding. Shapes owns geometry and must explain any further refusal. Separate the evidence needed for a rounded point from the conservative enclosure needed for wrap.
- Typography, composition and layout derive glyphs, runs, lines and pagination from authored state. Cached output must be reproducible from stated inputs. Observe and explain numerical losses, overset and unresolved constraints.
- Door gives the window, CLI and future automated clients one path to inspect, propose and explicitly accept changes. A preview is bound to its inputs and base revision. Record preserves accepted changes, verification and recovery evidence. State what is visible, acknowledged and durable at each boundary.
- Preserve local operation, independent readability, reversible changes, human authority, and the distinction between structural and publishing validity. A proposal for a new format, dependency or precision policy remains a proposal until reviewed.

## Phase 1 · Consolidate the foundations

Begin with a reproducible grid-crossing case. In parallel with the first publication design, collect the following evidence. Prefer small isolated experiments. Do not build a new general framework before the fixture needs it.

| Work | First experiment | Evidence required for a decision |
|---|---|---|
| 1A · Numbers and Shapes | Compare both directions of a child-grid crossing at scale 2^60 / (2^60 + 1) with direct and unrounded Numbers operations and an independent integer calculation. Include signs, ties, range boundaries and ordinary ratios. | Reproducible results with exact losses and refusals. Identify where the first representation fails. Compare a minimal correction with a shared conversion, retaining single rounding and existing limits. |
| 1B · Geometry | Recheck 30 and 60 degree axis ties, off-axis controls, skew, scale, inverse placement, nested grids, large coordinates and rotated wrap. | Distinguish a refusal from a wrong answer. Compare against an independent reference. Preserve the X11 bit trace and the placement test expecting uncertainty. Record compatibility consequences before changing either. |
| 1C · Durable text | Trace one paragraph split and reversal from Door through Document to Record. Inventory borrowed draft state, style and asset references, identity allocation and selection rebasing. | A minimal schema and command proposal with a small executable round trip or a precise account of the missing production interfaces. Explain which state remains derived or session-local. |
| 1D · Validation and composition | Compare local and full validation on title, page, format and paragraph-shaped changes. Count shaping, line, verification and reflow work for edits near the start, middle and end. | Measure the baseline first. Compare incremental validation against the full validator and incremental layout against fresh composition. Include unchanged edits, overset, changing wrap and changes that propagate to the end. |
| 1E · Identity, history and recovery | Compare the existing reviewed save path and Bound20 controls with a minimal persistent Record session on private copies. Count opens, scans, plans and writes separately. | Test replacement by an identical copy, competing and late writers, stale review, partial append, missing reply, restart and explicit reconciliation. An unchanged file alone never authorizes a repeat. Explain which responsibilities still require durable coordination. |
| 1F · Longevity | Sketch one authored story and its edits in the current stream, a portable package with journal, and a working representation with deterministic export. | Compare repair, unknown required and optional objects, asset cost, older readers, clean copies and independent reading. Establish compatibility requirements before freezing bytes. |

Keep the current file identity and interrupted-operation controls as acceptance cases. Pause further isolated coordination rounds unless a publication test exposes a concrete gap. A pinned file handle alone cannot establish a previous operation's outcome. The session design, external store, indexes, splice operations, fixed-point rotation, package format and execution runtime are all open choices.

**Phase 1 exit.** Produce a decision record for each row with evidence, failures, uncertainty and alternatives. Show how a paragraph can travel through one coherent document model. Select the smallest production change, state compatibility and computational costs, and specify its regression and rollback plan. Resolve blocking decisions before landing. Phase 1 need not implement every proposed optimization or finish the magazine.

## Phases 2 through 7

| Phase | Build | Demonstration required to move on |
|---|---|---|
| 2 · First durable document | Project, pages, linked frames, stories, paragraphs, inline spans, styles, basic colour, durable anchors and asset references. Use a stand-in engine where needed and label its limits. | Create and edit through Door, save through Record, close, reopen and continue editing with the same identities and authored values. |
| 3 · Editing lifecycle | Selection, typing groups, splits, joins, formatting, frame moves, chronological Undo and Redo, recovery and checkpoint limits. Compare reversible text and list splices with whole-value writes. | Demonstrate the mixed-edit lifecycle above. Distinguish immediate session history, durable history and named publication revisions. Test new edits after Undo, stale proposals, clean export and interrupted writes. |
| 4 · Professional composition | Pinned fonts, OpenType shaping, Unicode and bidirectional carets, inline objects, paragraph layout, incremental pagination, images, vector paths, wrap, colour intent and device-independent drawing. | Edit the magazine on screen. Verify stable anchors, correct line and frame transitions, diagnostics and reproducible rendering. Use a simple authored relationship until phase 7. |
| 5 · Scale | Use the phase 1 harness on real publications. Exercise 1, 16, 100, 400 and 1,000 pages, then 10,000 as a stress case. | Publish distributions for edit-to-visible time, memory, allocations, opening, saving, reflow and recovery. Explain work proportional to changed content and worst-case propagation. Agree budgets from measurements. |
| 6 · Open publication | Choose and document the representation, versioning, extension handling, resource preservation, history policies, reader fallbacks and distribution copies. | Independent reader extracts meaningful content. Exercise older and newer readers, missing specialists, repair and the package return trip. Verify a clean copy contains no private revision history. |
| 7 · Programmable documents | Expressions, dependencies, constraints, data binding, components, specialists and proposals from scripts or AI under the same author controls. | Change an input and explain the resulting layout. Handle cycles and missing dependencies explicitly. Demonstrate preview, rejection without mutation, acceptance and reversal. |

Start compatibility, accessibility, real-engine trials, XHTML output and the guide's acceptance and package proofs as soon as their inputs exist. Keep the existing exporter, importer, collaboration and publishing obligations on the longer roadmap. Phase numbers describe integration priorities and do not renumber guide steps or waive required tests.

## Evidence and change control

1. Record the revision, working diff, toolchain, machine, fixture, seed, commands, expected result, samples and failures. Separate one-time setup from steady-state work. Compare release profiles on the same machine. Keep old runs and failed attempts.
2. Repeat focused cross-crate tests when a boundary changes. Keep independent checks and the guide's gates, including B10a for targeted blind comment review. For each proposed landing include compatibility, checkpoint capacity, scheduling, recovery and independent review.
3. Keep this revision intact. For a changed plan create a new dated file, link its predecessor, list decisions changed and evidence, and update only the active pointer. Preserve working snapshots before editing, including uncommitted changes. Avoid publishing local evidence or private fixtures with the product.
