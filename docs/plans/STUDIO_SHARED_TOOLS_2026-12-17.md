# Verity Studio tool design and migration plan

17 December 2026 · Proposed work against 635e3fb and 2fe1d3c

**Goal.** A new tool describes its content, rules and interaction. It reuses placement, selection, commands, history, saving and output. A reader of that content asks for the smallest useful result. For example, a chart asks for labels and values. It has no reason to open the grid, interpret a formula or inspect a rendered table.

See [section 7](#7-carbon-handoff-review-and-migration-decisions) for the Carbon review, long-term architecture and additions to stages A–F. [Section 15](#15-hand-editable-docket-page-and-format-code) places editable code alongside the Pages panel work. [Section 16](#16-pagination-contract-for-c4c12) sets the current pagination contract and C4–C12 execution order.

**First delivery.** Protect pasted data, then migrate Edit and Remove for a single selected object across the existing interface. Use a table, picture and shape on the same page. This small change tests the selection and command design before applying it across Studio.

Use [desktop](../../desktop) for the application and [crates](../../crates) for the engine. Keep the incremental experiment as a historical comparison. The earlier [integration](PRODUCTION_INTEGRATION_2026-12-17.md), [live publishing](LIVE_PUBLISHING_2026-12-17.md), [selection](STUDIO_SELECTION_2026-12-17.md) and [technical insert](STUDIO_TECHNICAL_INSERTS_2026-12-17.md) plans provide context. Use the [desktop guide](../../desktop/README.md) and tests to establish shipped behavior. Both /math and /eq currently create display equations. Linked chart data, true inline math and vector output are future work.

## 1. Problems to close

The review reran the existing release test binary with 141 passing tests. The grid probes below exercised the Windows Forms script programmatically. Add them as regression tests. Code findings still need end-to-end checks before declaring a user-visible failure.

| Priority and evidence | Problem | First change and proof |
| --- | --- | --- |
| P0 · reproduced | Pasting One, an empty line and Three over three populated rows puts Three in row two and leaves stale data in row three. | Preserve interior empty records and clear their destination cells. Treat a final record terminator separately. Check exact cell coordinates and dependent totals. |
| P0 · reproduced | One spreadsheet column containing 1,200 can overwrite its neighbor. A quoted tab can break CSV. | Separate spreadsheet paste from explicit CSV import. Prefer clipboard format metadata. For ambiguous plain text offer a visible delimiter choice and preview. Parse quoted records before applying any writes. Test commas, tabs, multiline text, Unicode, grid limits and cancellation. |
| P1 · reproduced | A grid width of 12 reaches a validator requiring 20–2000 and gets a row-count error. | Share limits with the dialog, clamp interactive drags and identify the offending column on import. Test 19, 20, 2000 and 2001. |
| P1 · code | Selection is split between an object index and transform IDs. Remove can disappear. A rendered insert can get picture controls. | Resolve one target set and compute permitted actions once. Compare the rail, ribbon, context menu, Ctrl+K and keys after switching modes. |
| P1 · code | Every Apply creates new images. Every continuation embeds the entire model. All saved assets are decoded on open. | Skip identical edits, measure growth, share source by group and retain assets reachable from live or restorable state. Validate branching history before reclaiming anything. |
| P1 · code and open design | Shrink leaves pages. A duplicated continuation has a fresh group, the old preview and a complete model. A page move can separate reading order from part order. | Define ownership and copy behavior in section 5. Test growth, shrink, duplication, movement, deletion and reopen from a middle part. |
| P1 · investigate | The text removal branch can leave field metadata and transform steps referring to a removed story. UI reachability is uncertain. | Trace each entry point. Keep text removal out of the object migration. Refuse unsafe deletion before mutation. Test history validation and reopening with headings, links and transforms. |
| P2 · investigate | Inline page numbers change length, and shared style projection and inline resolution have separate paths. | Exercise 9 ↔ 10 and 99 ↔ 100 with mixed runs, non-ASCII text and styled copies. Check caret, click target, print and source after Undo. |
| P2 · code | Leading space before = is handled differently by display and referenced cells. Charts space samples equally. | Classify a cell once for both consumers. Document literal text and blank behavior. Distinguish categorical labels from numerical X coordinates before adding numeric plots. |

## 2. The common language

Keep these boundaries small. Start with ordinary Rust functions and existing enums. Names below are proposals. Introduce a shared type when two real callers agree on its meaning. Keep a single caller's policy beside that caller.

| Question | Shared answer | Ownership and limits |
| --- | --- | --- |
| Which thing? | Typed page, story, frame, artwork and insert group IDs | Resolve to current indices at the point of use. Keep existing durable IDs. A visible page number, list position or display label can change. |
| What is selected? | A borrowed selection with page, ordered targets, primary target and optional text range or cell range | Selection owns target identity. The editor owns caret and text range mechanics. A gesture owns its temporary preview. Validate on focus, page change, deletion and history replay. |
| What may I do? | A query for a specific action yielding available, disabled with reason, or irrelevant | Compute from existing facts. For a group check every member and the operation's rules. Recheck at execution if the document changed. |
| How do I ask? | A typed action plus optional target and arguments | Keep workspace Do and existing feature actions. Replace numeric command codes and string insert names in migrated paths. Use labels, aliases and shortcuts only for presentation and input. |
| What can I read? | Small borrowed results such as bounds, resolved destination, styled text, measured block or data range | Consumers request the result and its revision. Keep source editing, calculation, persistence and drawing private to the producer. |
| What changed? | A checked edit with affected IDs, changed properties and the information needed for reversal | Use existing document replay, editor proposals and artwork steps. Compute dependent edits before committing. Cache invalidation follows successful changes. |
| What should I display? | Resolved content and geometry consumed by the display list | Canvas, preview, thumbnails and export share content. Selection handles, guides and caret are interactive overlays. |

### Dependency direction

1. Input translates a gesture, shortcut or menu choice into an action. A focused cell or text editor gets first use of its own editing keys.
2. Resolve the target and availability against the current publication. Pass the handler only relevant facts. Never look up a tool by its translated label.
3. The feature prepares a proposed edit. Resolve affected links, placement and page ownership against a draft. Validate the complete result, including a failed last page.
4. Commit one user operation. Preserve the existing distinction between text and artwork history until a mixed operation has an explicit undo policy. Cancel, refusal and unchanged Apply produce no history or dirty flag.
5. Publish the affected revision and invalidate dependent results. Defer expensive work until a consumer needs it. Keep a full recompute path as a correctness comparison.

A component update currently runs inside artwork history capture. Move it into preparation, so history records the completed before/after state. Undo replays that state without running propagation a second time. Start with explicit calls for components and table consumers. Add an index of readers only if measurements justify it. Avoid a global event bus, plugin runtime or universal object trait.

## 3. Tool-by-tool migration

Paths below are relative to desktop/src. Each row gives a practical boundary and an acceptance check. The stage column refers to section 6.

### Interaction and the workspace

| Tool and current code | Shared work and feature-specific work | Acceptance | Stage |
| --- | --- | --- | --- |
| Keyboard, pointer, focus and gestures · main.rs, editor/tools.rs | Give a dialog, active gesture, focused editor and workspace an explicit input order. Each returns handled or pass-through. Keep snapping and drag calculations local. | Escape cancels only the active interaction. Test lost focus, IME, AltGr, typing slash in URLs and fractions, and Ctrl+S during a drag. | B |
| Rail, ribbon, menus and shortcuts · bar.rs, book/studio.rs, book/workspace.rs, workspace/search.rs, transform/context.rs | Each feature supplies typed actions and descriptions. Keep the compact label and placement local to each surface. Generate shortcuts and aliases from the same record. | Same target and durable change from every supported route. Detect conflicting bindings within a focus scope. | B |
| Ctrl+K, slash, reference and library pickers · workspace/search.rs | Reuse pages::COMMANDS, field_commands and library_rows. Separate command data from dock painting. Enumerate dynamic targets by stable ID when opening or changing revision. Filter the list on typing. | Search reflects rename and reorder. A stale choice cannot act on the new occupant of an index. Escape preserves literal slash text. | B |
| Docks, presets, tabs, lock and custom layout · book/docks.rs, docks/input.rs, paint.rs, sheets.rs | Share panel IDs, row descriptions and hit rectangles. Keep layout persistence and scrolling in the workspace. | Narrow and wide layouts hit the drawn control. Restoring a layout leaves document history clean. | B |
| Select, marquee, right-click, multi-select · book/transform.rs, transform/marquee.rs, context.rs, ui.rs | Adapt single_art and single_text to one selection query. Capture the clicked target at menu open. Use the same stacking order for paint and hit testing. | Overlapping table, text and image choose the visible target. Shift-click, Ctrl+A and mode changes preserve intended membership. | B |
| Move, resize, rotate, align, precision fields, G/X/Y · transform.rs, transform/rotate.rs, render.rs, ui.rs, editor/resize.rs | Share bounds, coordinate conversion and a checked transform proposal. Text requests reflow. Anchored objects follow once. Keep precision input and pointer previews separate. | Drag and typed dimensions agree. A refused member cancels the group. One Undo restores every member. | C |
| Scroll, zoom, facing pages, thumbnails and preview · view.rs, book/scroll.rs, studio.rs, workspace.rs | Share page-to-screen conversion and visible page lookup. Preserve distinct browsing and editing focus. | Clicking either spread page maps to the correct object after zoom, reordering and scrolling. | C |

### Text, pages and publishing

| Tool and current code | Shared work and feature-specific work | Acceptance | Stage |
| --- | --- | --- | --- |
| Type, range selection, editing and linked stories · editor.rs, editor/editing.rs, publication.rs | Use story identity, paragraph serial and UTF-8 occurrence positions. Keep line and caret mapping in the editor. Provide named style and run accessors over existing serialized arrays. | Identical words retain distinct targets after split, join, copy, edit and reopen. | C |
| Fonts, line breaking, balanced and Knuth–Plass composition · font.rs, font/composition.rs | Keep the engine contract for measured runs and cache identity. A composer supplies breaks and metrics. UI chooses a composer through one named action. | Compare incremental and cold rows, caret stops, overset and rendered pages after text, font and width changes. | C |
| Formatting, title fitting, indent, Tab, gap, height and leading · editor/formatting.rs, typography.rs, tools.rs | Route pointer, keyboard and inspector values through the same formatting operation. Keep paragraph defaults separate from line overrides. | A linked continuation respects the paragraph origin. Tab, Shift+Tab, Ctrl+Tab and Backspace retain their documented behavior. Test refusal and Undo. | C |
| Page add, duplicate, delete, move and numbering · book/pages.rs, docks/sheets.rs | Keep physical pages and reading order distinct. Prepare an ID map for a copy, remap internal references, preserve external ones and ask each owning feature about dependent objects. | Duplicate linked content and reorder pages. Check heading destinations, angles, anchors, folios, library links and table groups after reopening. | D |
| Outline, Tideline defaults, headings, running headers, folios and references · book/navigation.rs, fields.rs, threads.rs, tideline-links.json | Reuse Dest, reading order and occurrence provenance. Keep template defaults in the template adapter. Resolve a destination to a label, location and status for all readers. | Same target from outline, inline link, frame field and proof. Missing destinations are visible and block incorrect export. | D |
| Contents and auto continuation · book/overflow.rs, threads.rs | Share page ownership and ordered placement with inserts. Keep heading collection, line capacity and pagination convergence in contents. | Test several contents frames, changed page digits, removed pages, customized overflow and nonconvergence. A failed update preserves the last valid publication. | D |
| Images, replace, reuse, Fit/Fill, metadata and captions · book/assets.rs, assets/panel.rs, read.ps1 | Use picture eligibility, asset ID and bounds. Keep file decoding and metadata in the importer. Caption reads the selected source's label. | A technical preview never offers photo replacement. Replacing one source updates intended copies and captions, with correct Undo. | B, D |
| Components, linked text, artwork and shared styles · book/library.rs | Separate content links from style links. Resolve source and local overrides before rendering. Share the result with fields and inline links where combinations are supported. Reject unsupported combinations at assignment. | Test edit source, detach, rename, remove source, mixed formatting, missing source, Undo and reopen. | D |
| Preview, page proofs and PNG export · display.rs, book.rs, book/studio.rs, verification.rs | Resolve page content once per relevant revision. Reuse drawing order, colours and bounds. Keep output dimensions and interactive overlays separate. | Compare unchanged pages with baseline images. Export all visible pages in reading order with no selection chrome. | C, D |

### Technical tools

| Tool and current code | Shared work and feature-specific work | Acceptance | Stage |
| --- | --- | --- | --- |
| Grid, resize, CSV, clipboard, fill down, merge and split · book/insert/editor.ps1, insert.rs | Move validation and edit semantics behind grid operations reused by the dialog and future canvas. Keep Windows controls as input adapters. Preserve underlying values in merged cells. | All P0 probes plus rectangular paste, last cell, overlapping merge, split, resizing and cancel. | A, E |
| Table layout, widths, borders, padding, headers and splits · insert.rs, insert/typeset.rs | One source per group. Layout supplies part bounds and row ranges. The canvas uses measured cell edges for hit testing. Keep repeated headers and merged spans in table layout. | Repeated header points back to the same source cell. A divider drag at zoom commits once. Check the 24-page limit before changing pages. | E |
| Formulas and functions · insert/formula.rs | Share one classifier and decimal evaluator. Give references a range reader. Keep formula spelling separate from results and expose cell-specific diagnostics. Start with full recalculation as the comparison. | Direct and referenced cells agree. Test blanks, cycles, overflow, invalid ranges, fill down and trigonometric units. Compare incremental results with full resolution. | A, E |
| Graph, bar, line, points and sampled plot · insert.rs, insert/typeset.rs | Preserve existing embedded data. Introduce a range reader for embedded and later linked sources. Chart owns axis mapping, labels and marks. Plot supplies sampled series. | Identical embedded and linked values draw identically. Test missing values, negatives, all zeros and X values 0, 1, 10 under both axis modes. | F |
| Equations, code and callouts · insert.rs, insert/editor.ps1, insert/typeset.rs | Reuse edit, validate, measure, place and render. Keep math shorthand, literal code and styled text distinct. Preserve embedded fonts and restricted Typst input. | F2 reopens original source. Invalid math leaves the last good block unchanged. Literal punctuation survives. Test multiline and Unicode input. | E |
| Future inline equations and numbered objects · font/composition.rs, book/threads.rs, fields.rs | Supply width, ascent, descent and baseline to story layout. Give numbered blocks a stable destination. Keep equation syntax out of navigation. | Reflow through linked frames, cursor on both sides, copy, reference, renumber, Undo and reopen. Decide alias migration before changing /math. | F |

## 4. Engine and durable state

Keep the engine independent of Studio menus, PowerShell and Typst. Most work here is protecting existing contracts. Change an engine interface only when a desktop test demonstrates a missing guarantee.

| Code | Responsibility and proposed treatment | Verification |
| --- | --- | --- |
| crates/document · publication, model, rows, counts, validation, replay, story actions and sessions | Retain typed rows, persistent indices, ownership, occurrence provenance and checked replay. Use the existing identity allocator. Keep presentation-only state out of document rows. | Link and input limits, replay cost, failed edits, UTF-8 boundaries and no reuse of undone fragment identities. |
| crates/door, placement, text-seam · story editing, placed, cache, cursor and flow | Preserve compatible snapshots, geometry and font tokens, shared runs, checked placement and conservative fallback. Keep each cache owned by the computation it accelerates. | Compare hot and cold results for stale styles, changed exclusions, room resize, overset and paragraph movement. Retain 129-page comparisons. |
| crates/shapes · grids, obstacle and transform | Share tested grid crossings, rotation bounds and rounding rules. Convert screen units at the view boundary. Preserve explicit uncertainty. | Retain grid comparisons and rotated obstacle tests. Test extreme coordinates and ambiguous boundaries. |
| desktop/src/book/native.rs, book.rs · Live, Issue and editor/publication.rs | Keep one conversion boundary between editable state and durable rows. Introduce named accessors without changing legacy bytes. Validate the reconstructed issue and history before adopting a new encoding. | Open versions 1–3, save a separate copy, reopen and compare IDs, links, text, pages and history. |
| desktop/src/editor/history.rs, book/art.rs | Keep text and artwork stacks readable. Move propagation out of capture. A mixed edit must have one coordinated reversal or be refused before mutation. | Undo and Redo after reopen, edit after Undo, linked peers, detached anchors and deleted targets. Verify exact dirty state on no-op. |
| crates/record · publication, publication_session, session, digest, append, journal, project and export | Keep base snapshot, incremental changes, seals, writer ownership and previous revision backup. New content supplies referenced parts through the existing storage boundary. | Conflict, truncated tail, changed file, failed backup, save retry and reopen. Compare the backup to the prior revision. Never reclaim bytes in place. |
| crates/window, desktop build files, fixtures, xtask and experiment checks | Keep examples and input tests aligned. Preserve the offline build, locks, Tideline fixtures, proof scripts, review checks and archived comparisons. | Run affected workspace tests, desktop release suite, smoke and proof comparisons. Record evidence against the exact source revision. |

## 5. Two worked examples

### Edit a table and update a chart

A grid edit proposes one changed cell. The table resolves values and reports which ranges changed. An embedded chart stays independent. A linked chart reads the requested range and decides its own axis scale. The table and chart each measure their output. Prepare any continuation changes, then commit together. Undo restores the source and affected placements. Reopening resolves the same results without opening either editor.

Use a full table calculation first. Count formula evaluations, pages composed, chart redraws, PNG decodes and bytes added. Introduce dependency tracking only where the measurements show repeat work. Editing an unrelated story should cause zero formula evaluations.

### Grow, shrink or duplicate a table

Proposed policy for review before changing existing behavior:

- Group ID owns editable source. Each part identifies its group, sequence position and rendered asset. A page records whether it was generated for that group and whether the author customized it.
- Grow after the last part. On shrink remove obsolete parts. Hide only untouched pages created solely for those parts, preserving physical slots needed by history. Keep authored and customized pages.
- Offer an explicit whole-table copy or a static copy of a single displayed fragment. A page duplicate must never silently turn one displayed fragment into a second complete editable table. Until the choice exists, explain and refuse ambiguous copies.
- Move linked parts together or refuse a move that would scramble them. Define deletion of a whole group separately from deletion of a host page. Test middle, first and final parts.
- Read old repeated models and verify agreement before sharing. Preserve conflicting originals and report the conflict. Keep current file writes compatible during the first migrations. If a new representation requires a version bump, specify the reader, writer, Save As and recovery tests together.
- Separate decoded preview eviction from durable asset cleanup. Include hidden pages, source objects, linked instances and both history stacks in reachability. Preserve prior backup generations. Start with a report of unreachable assets and prove recovery on a separate compacted copy.

## 6. Delivery order and exit checks

Each stage is a set of small independently testable changes. Retire the old path for a migrated operation after parity checks. Avoid maintaining two competing implementations.

| Stage | Deliver in order | Ready to move on when |
| --- | --- | --- |
| A · Protect data | Add failing grid fixtures. Fix record parsing and ambiguity, width diagnostics, formula classification and unchanged Apply. Record file size, memory and edit cost for repeated edits. | Exact input matrices and refusal tests pass. Reapplying an unchanged table adds no assets or history. |
| B · One selection and command path | Adapt existing selection readers. Migrate Edit and Remove for single artwork, then photo actions. Move descriptions out of paint code. Expand to rail, palette, keyboard, context and docks. | Table, photo, shape, text, mixed and empty selections expose only valid actions. Every route either reaches the same handler or gives the same reason. |
| C · Shared edits and geometry | Name formatting and command arguments. Migrate one transform from preview through validation and history. Reuse for group transforms, text metrics and views. | Pointer and numeric operations match. Failed edits leave state intact. Cold and incremental layout agree. |
| D · Relationships and recovery | Prepare component propagation before capture. Resolve destinations consistently. Validate page remapping and removal. Add reachability reporting and save/reopen fixtures. | No stale references from a supported operation. Undo, Redo, branch, backup and reopen pass across linked changes. |
| E · Table ownership and canvas | Establish group source and page policy, then add on-canvas cell editing, divider drag and live recalculation using the same grid operations. Keep the dialog available for bulk work. | A multipage edit from any part survives the full lifecycle. Unrelated content stays untouched. Compare costs with A. |
| F · Prove extension | Add a linked chart reader first. Use existing targets for equation references next. Schedule inline math separately after metrics tests. | Adding a reader requires no chart-specific branch in grid editing, history or selection. Existing files and shortcuts still work. |

### Test organization and release evidence

Move relevant cases from book/regression.rs into feature test modules as each area changes. Keep cross-feature scenarios in an integration suite. Retain editor/comparison.rs, long.rs, formatting_tests.rs, paragraph_regressions.rs, tab_tests.rs, book/tests.rs and verification.rs as independent checks. Do not mix broad test moves with behavioral changes.

For each stage run focused failures first, then the affected crate tests. For a release candidate follow [the desktop guide](../../desktop/README.md) and [build guide](../BUILD_GUIDE.md). Include extended release tests, formatting, strict Clippy, both smoke modes, the long comparisons and unchanged magazine proofs. Exercise the real Windows grid and pointer paths manually alongside scripted tests. Record timings, changed pages, memory, file growth and expected visual differences in a fresh evidence directory. Keep the prior binary and publication copies available for comparison.

**Growth check for every new tool.** List the existing target, input actions, useful read results, owned data, affected readers, undo unit and output path. Document the one behavior that needs new machinery. If adding a consumer requires editing its producer's UI, saving code and unrelated tools, narrow the interface before expanding it.

## 7. Carbon handoff review and migration decisions

The supplied Carbon audit adds a longer-term destination to stages A–F. Its three stated decisions are recorded below as design targets. Changes to workspace membership, dependencies, durable formats and application behavior remain future implementation work.

**Main revision.** Give each piece of authored data one owner. The current Issue contains page metadata and artwork that the engine document does not yet represent. Live synchronizes story rows. Migrate one complete operation at a time. A second representation can temporarily serve as a read-only comparison. Never allow independent writes to both. Keep the previous reader until old publications and their history can be reopened.

### How the two sequences fit together

| When | Decision and scope | Evidence required before removing the old path |
| --- | --- | --- |
| A · repository and validation | Inventory H9 file sizes, test placement, maps, workspace lint coverage and cache locking against [the code standard](../CODE_STANDARD.md). Separate mechanical fixes from behavior changes. Preserve existing local edits and the nested checkout. Test paragraph validation at the publication and story boundaries before tightening either. | Compare advances 0, 7, 8, 96, 97 and 255 at start, interior and end of text. Include UTF-8 boundaries, normal height 100, valid overrides and invalid style indices. Distinguish a reset action from a stored override. Document conversion of existing files. |
| B · headless Studio and commands | Target a headless crates/studio with desktop as the Windows shell. Start with selection, action eligibility and panel models independent of winit, fonts and dialogs. Keep active text session ownership separate from what is selected. Use typed wrappers over existing IDs until rows exist. | Exercise identical actions headlessly and through the shell. Trial both packages in the root workspace with common lints, dependency review and a reproducible offline lockfile before retiring the desktop lockfile. |
| B–C · controls and dialogs | Share button, action row, editable field, popover, focus and cancel handling. Start with library rename. Separate OS file, folder, colour and confirmation services from in-app metadata and grid editors. Move image tag reading behind an importer. | Check each proposed dependency against H14, including pinning, supported dialogs, offline availability and build impact. Match metadata, keyboard, clipboard, focus and cancellation behavior before retiring each PowerShell call. |
| C · genuine frame identities | Replace the default [three-slot lookup](../../desktop/src/editor/publication.rs#L15) with the publication's resolved page and frame IDs. Reuse restore_for as a migration seam. Share immutable font data and retain request-specific shaping state. | Use the normal application open path for a four-frame story and a long linked issue. Compare cold layout, frame navigation, undo, save and reopen. Count font loads on open. The long fixture already injects a different slot resolver. |
| C–D · typed publication edits | Start with a mixed move of one image and one text frame. Define named rectangle, angle and paragraph properties with explicit unit conversion at legacy, layout and screen boundaries. Route checked changes through Door. Then migrate page order, fields, component links and insert sources. | Compare resulting rows, display, links and refusal behavior with the previous path. Retire each sync branch as its last writer moves. Remove publication_base and history import helpers only after checking their remaining consumers. |
| D · durable unified Undo | Target one chronological timeline with forward and reverse changes, selection before and after, a persisted cursor and a saved revision. Group typing and continuous gestures deliberately. Keep transient view changes outside the timeline. | Type, move a group, change a field, delete a frame, then Undo twice, save and reopen. Redo twice. Branch after Undo and verify identity allocation and asset retention. Existing independent stacks lack a trustworthy global order. Preserve their legacy behavior behind a migration boundary rather than guessing chronology. |
| D · incremental persistence | Supply accepted row and binary part changes to Record. Keep the existing full comparison as a test oracle. Replace [per-step publication snapshots](../../desktop/src/book/native.rs#L464) with versioned history entries. Keep readers for legacy versions. Separate storage errors from invalid edits and conflicts. | Compare final document, attachments, cursor and backup after every prefix. Benchmark 0, 100 and 1,000 edits on equal current content. Track bytes read, encoded, appended and decoded. Delta encoding alone cannot guarantee bounded reopen time. Evaluate checkpoints only after measuring replay. |
| E–F · typesetting and output | Isolate Typst behind a measured-content interface. Keep source, dependency and rendering decisions separate. Add vector glyphs, fills, paths, clips and transforms to the shared display path in small steps. Keep retained previews readable. | Compare screen, proof and a future PDF on equations, tables, rotated text, transparency and fonts. Inspect the PDF for vector content and font fidelity before claiming vector output. |

### Which changes belong inside the edit?

Carbon proposes propagation after commit. Split that pass according to whether the result must survive saving and Undo. A linked artwork update or a newly owned continuation page changes stored state. Prepare it with the original edit, resolve page-number feedback until stable within a bounded pass, then commit together. A failed dependent change leaves the original document and history untouched. After commit, invalidate thumbnails, cached layout and other replaceable results using the affected IDs. Undo and Redo restore the recorded state directly.

### Audit qualifications

- [Draft](../../crates/document/src/story.rs) already stores shared paragraph allocations. Measure edited-paragraph copying and the cost of cloning the array of references separately.
- [The version 3 writer](../../desktop/src/book/native.rs#L349) already emits binary asset parts. The remaining costs include in-memory Base64 conversion, eager decoding, history snapshots and [whole-document comparison on save](../../crates/record/src/publication_session.rs#L46).
- The [build guide](../BUILD_GUIDE.md) marks S3 as proposed. Isolating the renderer is a useful design goal. A formal dependency ruling and the actual gate result are separate questions.
- Verify skipped-line accounting on incremental resume, rounding equivalence, grid stepping and cache ownership with focused comparisons before changing the engine. Preserve conservative fallback and exact geometry checks.

## 8. First implementation checkpoint · 17 December 2026

Working tree based on 2fe1d3c. The tested candidate is in the worktrees evidence folder under Integration-A/Foundation27/Runs/studio-shared-20261217-160115/commands. The installed shortcut is unchanged.

- **A delivered.** Grid paste preserves empty rows and quoted multiline fields. Plain comma text prompts for interpretation. Width limits, formula classification and unchanged Apply have focused tests. Publication validation and story editing share advance and height checks. Composer and alignment indices are checked. Document decision 39(d) was reviewed because both full and local validation call the same final paragraph predicate, whose inputs are confined to that row.
- **A measured.** Three release trials of a 52-row table in Tideline recorded 16.1–17.9 microseconds for the unchanged install path with zero new assets. The test process peaked near 136 MB. One changed cell increased the saved file from 1,037,111 to 1,691,724 bytes. These are single-fixture measurements. File growth includes journal and history data. See table-trials.csv.
- **B started.** The insert rail, keyboard, slash picker and search share typed insert actions. A single object check drives insert editing and removal in both selection modes. Removing an object no longer falls through to irreversible text deletion. Confirmed removal selects the artwork history route so Ctrl+Z can restore it. Tests cover mixed and text selection refusal, stale IDs, Undo, Redo and reopen.
- **Verification.** All 149 extended release tests and the root workspace suite passed. Both smoke modes passed. All eight reopened pages matched and the 16 original and edited baseline proofs were unchanged. Strict desktop Clippy passed in debug and release. Native dialog tests used scripted controls. Manual clipboard, focus and mouse checks remain.
- **Continue B.** Move photo and shape actions to the same typed eligibility checks. Capture a stable target when opening menus and test page changes while a menu is open. Consolidate the remaining numeric commands, then isolate headless selection and panel logic. The root workspace and desktop still use separate lockfiles. The inventory lists six core and twenty desktop Rust source files over 400 physical lines. Preserve existing review edits to maps and source comments. Cache locking, test placement and the wider gate review remain open.
- **Later work.** Current storage still retains prior previews. Page ownership, multi-part removal semantics, chronological Undo, native dialog replacement, long story identities and vector rendering remain scheduled. No format migration is part of this checkpoint.

## 9. Stage B · selection and commands · 17 December 2026

Compared with the first checkpoint, 17 desktop source files lost a net 31 lines and two regression files gained a net 63. Counts use physical Rust lines under desktop/src, separating regression and tests paths. Evidence is under Integration-A/Foundation27/Runs/studio-actions-20261217-161024/final.

- Removed all 26 references to Do::Command and the numbered dispatcher. File operations, text actions and page visits now use named operations. Search builds its rows when opened and filters indices while typing. Typing in File expands it to full command search.
- Direct editing and Select share one set of typed object and frame IDs. The editor still owns the text caret. A right-click menu checks its page and target again before acting. Reordering objects preserves the selected photo.
- The ribbon, search and context menu share eligibility checks for editing inserts, replacing artwork, toggling Fit, filling shapes and removing objects. Place always adds an image. Replace explicitly changes the target. Existing file and angle keys stay compatible.
- 652 workspace tests and 152 desktop release tests passed, including the three normally skipped. Both smoke runs, save and reopen, backup and continued editing passed. All 16 original and edited page PNGs matched the previous checkpoint. Both long-document sweeps matched 129 page pairs each. Formatting and debug and release Clippy passed. Manual desktop interaction remains unverified.
- Next, isolate the selection and action rules from Book and the window code. Exercise the rules with plain data and compare with shell tests before moving them into a headless package. Use library rename as the first shared control. The larger workspace migration, storage and history changes remain open.

## 10. Stage B · headless Studio and shared fields · 17 December 2026

- The new verity-studio package has no dependencies and inherits workspace lints. It owns typed selection membership, single-target queries, object action labels and eligibility, and short field cleanup. Page traversal still determines z-order. Desktop translates document rows, edits the publication and owns the window. Both lockfiles remain in use.
- Library rename and photo metadata use one Windows form adapter. Cancel and unchanged values return before selection changes or the success message. Native controls handle text editing. The adapter still launches Windows PowerShell. Keyboard focus, clipboard and IME require interactive verification.
- The staged snapshot passed 655 workspace tests. The desktop passed 153 release tests including the scripted one-field and two-field forms. Both smoke checks, continued editing and backup checks passed. All 16 original and edited images matched the previous checkpoint. Both long-document sweeps matched 129 pairs. Evidence is in Integration-A/Foundation27/Runs/studio-rules-20261217-1797542788539.
- The quick gate still flags oversized files and separate package registration and lint issues for verity-c11 and carbon20-probe. The Studio package passes its own strict checks. Keep these failures visible during migration.
- Next, share panel row data and hit testing, then consolidate input priority and focus handling. Verify stale search targets and narrow layouts before expanding the headless API. Trial workspace integration and dependency checks before retiring the separate desktop lockfile.

## 11. Stage B · dock rows and input priority · 17 December 2026

- Type, Arrange, Story, Output and Library share PanelRows in verity-studio. The actual entries determine the scroll limit and visible rectangles. Desktop builds the commands in docks/rows.rs. Search imports Type and Arrange commands there. Row panels draw into a viewport-sized buffer. Pages, Inspector and Images retain their specialized renderers.
- Assets uses the same bounds for painted controls and pointer input. A click on an image row outside the plus button jumps to the placement. A gap between rows does nothing. Image drawing reuses the placement list used to size the panel.
- Dialogs and active drags receive input before passive dock handling. Regression tests reproduced right-click cancellation failures on direct artwork and over a dock before the fixes. Only releasing the left button finishes a direct artwork move. Losing window focus clears an unfinished dimension edit.
- The new tests cover cell edges, partial rows, one to three columns, a real dock moved and resized during editing, focus loss, cancellation and image reuse. The isolated snapshot passed 657 workspace tests. The quick gate has 29 existing failures, down from 30. They concern file sizes and two separate packages' registration and lints.
- All 158 desktop release tests passed, along with both smoke checks, backup and continued editing, and strict Studio and desktop Clippy. All 16 page PNGs matched the previous build. Both normal and narrowed long-document sweeps matched 129 page pairs. Evidence is in Integration-A/Foundation27/Runs/studio-panels-1797544354126/final. Interactive desktop checks remain open.
- Next, check focus and command routing for text input, including AltGr, IME and slash entry. Verify stale search targets before expanding workspace integration. The lists still rebuild on relevant events, including Output checks on wheel input. Measure that cost on a large issue before introducing a cache.

## 12. Stage B · keyboard input, search and spread grouping · 17 December 2026

- Keyboard dispatch lives in desktop/src/keyboard.rs. Composition previews stay in the interface. Committed strings go to search or editable text without invoking slash or letter commands. Number fields share replacement, deletion, select-all and length rules. The toolbar keeps its five-character limit and transform fields keep seven.
- Search stores the page, active story and typed selection at opening. Page jumps, story and paragraph references, and library commands also check destination IDs at dispatch. A stale result closes the picker with an explanation. The mouse uses the painted row rectangle. Popup menus compare the page ID as well as the item ID.
- The Document Facing type now computes spread indices, counts and inclusive page ranges within one docket. Canvas navigation and thumbnail grouping share the rules. Existing books still use the Single or FirstRight view toggle. FirstLeft is tested in the model. Single-page thumbnails still use a compact two-column grid.
- The 165 desktop release tests, both smoke checks, save and continued editing passed. All 16 page images matched the previous checkpoint. Both long-document sweeps matched all 129 pairs each. Desktop and Document strict Clippy passed. Composition and AltGr coverage uses simulated events. Physical keyboard and IME candidate placement remain unverified. See Integration-A/Foundation27/Runs/studio-input-1797545237657/final.
- Follow the [current Stage B execution order](#current-stage-b-execution-order) in section 15. The checkpoints above describe the state when each was tested.

## 13. Dockets, reusable formats and the 30-page book fixture

Use the supplied *Four Legs and a Block of Cheese* outline as a provisional acceptance fixture. The page counts are planning estimates. The underlying book files and numerical presets have not been verified here.

### Activation order

1. Read the ordered project dockets and their page IDs from [Document](../../crates/document/src/model.rs). Build display rows from the docket ID, name, facing, first number and ordered page IDs. Restart spread grouping at every boundary, including empty dockets. Keep the page ID independent of the printed folio. Collapsing a header changes only the view.
2. Route the existing [docket and page changes](../../crates/document/src/change.rs) through shared actions. Creation, rename, reorder and empty-docket deletion already exist. Add checked updates to facing and starting number, plus a cross-docket move with explicit insertion position. Define continuous versus fixed numbering separately. Preserve existing fixed starts when loading older files.
3. Replace the single-owner assumption in [foundation and grow](../../desktop/src/book/native.rs) when the active document can preserve docket membership through growth, save, reopen and history replay. Existing [text frames](../../crates/document/src/publication.rs) already carry page identities. Migrate artwork ownership and remaining desktop indices. Refuse a destructive operation until its story, link, library and overflow effects can be committed atomically.
4. Extend PageFormat beyond its current border width with typed margins, columns and running elements. Reuse LinkFormat and VaryFormat. After one edit, update affected folios, contents, running heads, overflow, cross-references, glossary links, index and thumbnails. Exercise Undo, Redo, branching, backup and reopen.

| Docket | Physical pages | Proposed facing and folios | Initial formats and examples |
| --- | --- | --- | --- |
| Front matter | 1–2 | Single, unnumbered | Cover and FrontMatter for title, colophon and contents |
| Part I · Normal Math | 3–5 | FirstRight, start at 1 | PartOpener and BodySpread for D1, F1, C1 and T1 |
| Part II · Intended Math | 6–11 | FirstRight, continue | PartOpener, BodySpread and InteractiveSpread for X1, D6 and D7 |
| Part III · Failure Math | 12–19 | FirstRight, continue | The same three formats for the wind controls, T5, T10 and joint checks |
| Part IV · Fix Math and chapter 13 | 20–25 | FirstRight, continue | The same three formats for the timeline, F4, T12 and X8 |
| Appendix and back matter | 26–30 | FirstRight, continue | ReferenceGrid for K1–K20, glossary, references and index |

The [six-docket test](../../crates/document/tests/cases/spreads.rs) creates all 30 empty pages, reopens a Document snapshot and checks stable page order, explicit starting numbers and display rows. The baseline stores a fixed start of 1 for front matter. C5 tests folio suppression and automatic numbering in a separate headless variant. Live layout and export integration remain open.

Check body folios 1–28 independently of physical positions in the baseline with 20 display rows. FirstRight groups spreads. Explicit physical opening rules and implied blanks are tested separately in [section 16](#16-pagination-contract-for-c4c12).

## 14. Shared values, reader controls and moving diagrams

- **B and C** establish stable targets and control descriptions. Keep temporary reader values, preset selection, time and play state in the view. Reset restores authored defaults. A control can give a disabled reason. Test the supplied foundation, angle, speed, joint, damper, years and view inputs. Corner foundations disable modern view. Modern view permits only 0°, 45° and 90°.
- **D through F** introduce published values with names, units, sources and formula dependencies. Keep source readings separate from computed results. Reject cycles and unit conflicts. Share evaluation across prose, tables, checks, diagrams and charts. Test X7 presets, X8 comparisons and T5 once the source fixtures are available. For T12 retain the supplied discrepancy of −437 calculated versus −457 printed. Verify all 32 cells when the F4 input changes.
- **First vector prototype** uses wind markers along a path and a building outline as an obstacle. Store authored paths, speed, spacing, styles, obstacle IDs and poster time. Evaluate diagram, resolved geometry, controls and absolute time into vector drawing commands. Rebuild routes on geometry or relevant control changes. Add stop, deflection and reflection cases, then oscillation and reactive sway. Label illustrative motion separately from any validated engineering model.
- **Acceptance** requires the same drawing commands at the same time regardless of frame rate or scrubbing order. Print, PDF and thumbnails use the authored poster time. Playing, pausing, changing presets and resetting leave saved bytes and Undo history unchanged. Schedule redraws only for visible playing assets. Editing an authored path, obstacle or default remains an ordinary undoable change.

## 15. Hand-editable docket, page and format code

**Planned after the shared Pages model.** Let authors edit a readable view of one selected item. Document owns the authored data. The sheet holds a draft, the persistent identity of its subject and the revision it came from. Save the publication through the existing project journal. Regenerate the text from the committed revision on open, Apply, Undo and Redo.

### Current Stage B execution order

**B11a, B9, B8, B10 and B12 reached tested checkpoints. The B11b trial is complete. Keep separate lockfiles pending lint and dependency review.** Slice IDs stay stable for earlier handoffs. This table gives execution order. The aim is one read model for the Pages panel, command targets and code output, followed by one checked edit path. The full desktop workspace trial can proceed independently.

| Order | Slice | Deliverable | Exit check |
| --- | --- | --- | --- |
| 1 | B11a · minimum dependency review | Decide the smallest permitted path for Studio to read Document. Prefer a direct internal dependency for the headless model. Keep the parts table, build guide, manifests and affected lockfiles consistent. Defer Numbers until unit conversion needs it. | Studio builds and tests offline with workspace lints and no window, font or dialog dependencies. |
| 2 | B9 · headless Pages model | Traverse real project and docket order once. Expose docket headers and spread rows with stable IDs, explicit folios and working format links. Reuse Facing for spread boundaries. Keep collapse state in the view. | The six-docket fixture yields 30 pages and 20 spread rows plus six headers. Empty dockets retain their headers. Collapse, reopen, rename and reorder preserve identities and leave reads free of side effects. |
| 3 | B8 · shared commands | Use the Pages model to define labels, shortcuts, availability and refusal reasons for page and docket actions. Reuse the pattern for remaining commands where the surfaces duplicate rules. | Search, menus, dock and keyboard resolve the same targets and refuse stale or unavailable actions consistently. |
| 4 | B10 · checked docket operations | Resolve targets against the live revision. Exercise existing Document changes headlessly. Connect safe desktop reads first. Enable each live mutation only when its ownership, history and save path can preserve it. | A moved or replaced row cannot redirect an edit. A supported change survives Undo, Redo and reopening. Unsupported actions explain the missing capability. |
| 5 | B12 · code slice 1 | Format the B9 model and plan edits using the B10 operations. Start with the headless docket projection below. Review the Numbers dependency here. | Unchanged input produces zero changes. Invalid drafts cannot publish a valid prefix. Every supported operation agrees with its control equivalent. |
| Independent | B11b · workspace trial | Trial desktop integration and shared lint and dependency coverage in isolation. Preserve both lockfiles until the trial proves offline reproducibility. | Compare debug and release checks, dependency graph, gate results and the existing publication proofs before adopting a shared lockfile. |
| Later | C · code slice 2 | Add checked changes for facing, numbering, cross-docket moves, page size and authored geometry. Extend the projection to pages and formats as their properties become editable. | Controls and code produce equivalent authored rows and links. |
| Later | C–D · code slice 3 | Expose the draft sheet through Pages, Inspect and command search. Connect grouped history and recovery. | One Apply produces one undoable edit. Undo, Redo and reopen preserve all affected identities. |

**First implementation checkpoint.** Start with [Document traversal](../../crates/document/src/document.rs), [spread rules](../../crates/document/src/spreads.rs) and the [book fixture](../../crates/document/tests/cases/spreads.rs). Share fixture data where practical. Verify Single, FirstLeft and FirstRight, including odd and even page counts and a reordered docket. Compare stable IDs and the Document snapshot before and after view-only operations. Avoid adding a parallel editable page list. Leave legacy publication growth, saved formats and live desktop mutations unchanged in this checkpoint.

**Baseline at 400638c.** The last isolated run passed 660 workspace tests and 165 desktop release tests. The quick gate reported 28 existing failures. Compare failure names as well as totals. Run focused tests after each change and the workspace suite at the checkpoint. For desktop behavior changes, also run the release, smoke, reopen and page comparison checks. Record results and the next open slice here.

### B11a and B9 checkpoint · 17 December 2026

- Studio now depends directly on Document alone. Numbers remains transitive. Both lockfiles, the parts table, the build guide and generated maps reflect this boundary. The Document test-fixtures feature shares the book builder with Studio tests without bringing it into the normal desktop build.
- [Pages rows](../../crates/studio/src/pages.rs) borrow header facts and follow the project and each expanded docket once. Facing groups neighbouring pages. Each page carries its stable identity, fixed-start folio and optional working format ID. The caller owns collapsed IDs. Front matter still stores folios 1 and 2. Suppression and automatic continuation remain open.
- [Studio checks](../../crates/studio/tests/pages.rs) cover six headers, 20 spreads, 30 pages and body folios 1–28, all three facing modes, odd and even runs, empty dockets, collapse and expansion, rename, docket and page reorder, format links, unchanged snapshots and reopening.
- Focused tests, workspace formatting, strict Document and Studio Clippy and 663 locked offline workspace tests passed. The isolated LF-normalized snapshot had the same 28 quick gate failures by name and rule as the input checkpoint. The existing Record append comment edit changed its reported length from 417 to 418. Evidence is in Integration-A/Foundation27/Runs/studio-pages-400638c-1217. Desktop behavior was unchanged and desktop release and visual proofs were not rerun.
- Next, B8 should derive shared command labels, shortcuts, availability and reasons from stable page and docket targets. Check stale targets across surfaces before B10 enables any live changes. B11b remains independent.

### B8 shared commands checkpoint · 17 December 2026

- [Studio commands](../../crates/studio/src/pages/commands.rs) supply page captions, spread steps, shortcut hints, edit checks and docket labels and refusals. A captured spread checks docket and page identity at their original author positions. Hidden pages still prevent docket deletion. Docket edits remain unavailable in the legacy publication.
- Desktop uses its persisted artwork IDs and reading order for the existing commands. Search, the insertion picker and the Pages dock share page actions. Page Up and Page Down, search, the footer, preview and toolbar share spread stepping. At a boundary the view stays on the current page. Thumbnail drops check both endpoints. Pending publication can repaginate the book, so page edits recheck their targets before writing the sequence.
- A [keyboard regression](../../desktop/src/book/regression/keyboard.rs) reproduced Enter resetting the browsed page before search could detect a stale target. An open picker now gets the key first. Other cases cover reordered results, a replaced drop destination, consistent navigation and the final-page refusal. [Headless tests](../../crates/studio/tests/pages.rs) check moved, replaced and renamed targets, collapse, deletion reasons and spread boundaries.
- 665 locked offline workspace tests and all 169 desktop release tests passed, including the three normally skipped. Formatting, strict Studio Clippy and desktop debug and release Clippy passed. Both smoke checks, save, reopen, further editing and backup passed. All 16 original and edited page PNGs matched the input checkpoint and the eight edited pages matched after reopening. Manual interaction remains unverified.
- The isolated quick gate still reports the same 28 failures by name and rule. Existing oversized files changed from 791 to 800 lines in desktop workspace, 3361 to 3367 in desktop regression and 417 to 418 in Record append (prior comment edit). Evidence is in Integration-A/Foundation27/Runs/studio-commands-400638c-1217.
- Next, B10 should exercise existing Document docket changes headlessly, including Undo, Redo, stale targets and reopen. Keep new live mutations disabled until publication growth, ownership, history and save can preserve the result. B11b remains a separate workspace trial.

### B10 checked docket operations checkpoint · 17 December 2026

- [DocketEdit](../../crates/studio/src/pages/dockets.rs) inserts after a captured header, renames it, moves it to another header’s ordinal or deletes an empty docket. A move uses the destination’s original position as the final index after removal. Both headers must still match project position, identity and authored facts. Document supplies validation, the new revision, writes, reads and no-op outcomes.
- [Five headless tests](../../crates/studio/tests/dockets.rs) cover all four operations through snapshot reopen, backward replay, reopen and forward replay. The 30-page fixture retains page identities, local order and fixed starts. Tests reject stale sources and destinations, a replacement with identical facts, a newly populated collapsed docket, invalid names and invalid starts. Undo retains spent identities across a new branch.
- Output lists stored docket names as read-only rows using the same header traversal as Pages. [The desktop test](../../desktop/src/book/docks/tests.rs) saves a prepared empty docket through the magazine journal and reopens it. The snapshot matches, the row has no action and reading it leaves the publication clean. Live docket edits remain disabled. Page growth still rebuilds the foundation, and desktop artwork ownership and Undo do not yet preserve docket edits.
- 670 locked offline workspace tests and all 170 desktop release tests passed. Both smoke runs, save, reopen, continued editing and backup passed. All 16 original and edited page PNGs matched B8, and the eight edited pages matched after reopen. Normal and narrowed long-document sweeps each matched 129 pairs. Formatting, strict Studio Clippy and desktop debug and release Clippy passed. The isolated quick gate reported the same 28 failures as B8. Evidence is in Integration-A/Foundation27/Runs/studio-dockets-400638c-1217. Manual desktop interaction remains unverified.
- Next, B12 starts with one headless docket projection and the Numbers dependency review. Reuse the checked rename and page targets. Test unchanged input, exact unit round trips and rejecting a whole invalid draft before any publication. B11b remains independent.

### B12 headless docket code · 17 December 2026

- [The formatter](../../crates/studio/src/code.rs) reads one selected docket and writes stable decimal identities, quoted names, facing, fixed start, ordered page dimensions and working format links. Quotes and backslashes are escaped. [The parser](../../crates/studio/src/code/parse.rs) expects the field order below and consumes the entire draft. Its first error identifies a one-based line and Unicode character column plus a half-open UTF-8 byte span.
- Studio now uses Numbers directly for [decimal conversion](../../crates/studio/src/code/units.rs). The parts table, guide and both lockfiles reflect the two internal dependencies. Input accepts pt, mm and in with nearest rounding, exact halves away from zero. Output rounds to six decimal places in points and strips trailing zeros. Half a millionth of a point is 0.0254 grid steps. Even the maximum positive length fits the 18-digit decimal at that precision. The desktop foundation still feeds raw counts 640 and 840 to Length. These print as 0.012598pt and 0.016535pt. No legacy sizes changed.
- [The planner](../../crates/studio/src/code/plan.rs) checks membership and field restrictions against the opening Document. It previews rename, reorder, insert, link, detach and verified empty-page removal. The default planner refuses omissions. Only plan_with_verified_empty_pages accepts a host’s list of pages checked for external content and incoming references on the same revision. A Document text frame always blocks deletion. The frame check currently scans a snapshot only on removal.
- Use changes() to inspect the preview and checked_outcome(current) to obtain the complete detached result. The latter compares the full opening Document with the current Document, including edits that spend no identity. It does not save or update history. A desktop host must still verify its artwork and history revision independently. No sheet, command binding or live Apply is enabled.
- [The acceptance tests](../../crates/studio/tests/code.rs) round-trip all six dockets and compare an edited trial with individual Document operations, backward and forward replay and reopening. The last insertion in a two-insert trial exhausts the identity counter after a successful rename and insertion. The original snapshot stays unchanged. [The magazine test](../../desktop/src/book/tests.rs) verifies saved bytes, the live snapshot, history parts and dirty flags across successful and refused drafts.
- 678 locked offline workspace tests and 171 desktop release tests passed, including all three normally skipped tests. Formatting, strict Studio Clippy and debug and release desktop Clippy passed. Both smoke runs, save, reopen, further editing and backup passed. All 16 page PNGs matched B10, and all eight edited images matched after reopen. Both long-document sweeps matched 129 pairs each. The isolated quick gate reported exactly the same 28 failures as B10. Evidence is in Integration-A/Foundation27/Runs/studio-code-400638c-1217. Manual desktop interaction remains unverified.
- Next, run B11b in isolation with both lockfiles preserved. Stage C should address page ownership and grouped history before any live code sheet. Keep facing, fixed starts and existing sizes read-only until their checked operations exist. Angles belong to the later geometry projection.

### B11b desktop workspace trial · 17 December 2026

**Keep the workspaces separate for now.** The Windows build works with one lockfile. The shared checks still fail. The trial used isolated B12 copies without the nested checkout and a fresh external build directory. Both original lockfiles retained their hashes. Evidence and commands are in Integration-A/Foundation27/Runs/studio-workspace-400638c-1217/README.md.

- **Resolution.** Seeding from the desktop lock added three local packages. The combined lock contains the exact union of 432 packages including 419 external packages, with unchanged versions, sources and checksums. Windows dependency and feature trees matched for core and desktop. The combined trial moved desktop’s development debug setting to the root. A follow-up scoped it to the desktop and external crates to retain core debug information. Both profiles checked successfully.
- **Behavior.** With existing desktop lint settings, locked offline debug and release checks and Clippy passed. Debug passed 846 tests with three ignored. Release passed 678 core and 171 desktop tests including those three. Both smoke checks, save, reopen, backup and continued editing passed. All 16 page PNGs matched B12 and all eight edited pages matched after reopen. Normal and narrowed sweeps each matched 129 page pairs. Manual interaction remains unverified.
- **Enforcement.** Baseline and membership alone gave the same 28 quick gate failures. Registering the six internal desktop dependencies and inheriting workspace lints removed two findings and exposed 13 external dependencies without H14 rulings plus the lint failure, for 40 total. Separate gate binaries verified each copy. Shared Rust checks rejected 117 unreachable public items in the application and 124 in the test build. Clippy reported 3,109 application errors and 4,127 test-build errors in each profile. Those totals overlap. The two diagnostic CSVs agree on 4,190 distinct combinations of source span, rule and message.
- **Dependencies.** The baseline root passed the license, ban and source checks. Full offline metadata for the desktop alone and the combined dependency check stopped at uncached r-efi 7.2.0. The Windows-only check passed sources and flagged 297 license requirements under the existing allowlist, seven duplicate-version groups and five wildcard paths. Exact pins for the five paths and four external version ranges removed the wildcard finding without changing the desktop tree. The license and duplicate findings remain. No exceptions were added.
- **Next.** Stage C can proceed independently with page ownership and history. Before integration, review the 13 external dependencies, complete offline coverage, resolve duplicate and license policy findings and reduce the desktop lint backlog in tested batches. Start with public visibility, then address arithmetic and indexing in the modules being changed. Repeat the isolated comparison before changing either source workspace.

### C1 page ownership during growth | 17 December 2026

- [Growth](../../desktop/src/book/native/ownership.rs) adds a page after its source in the live docket. New pages inherit source size and working format. Contents uses the last frame in the existing chain. The allocator skips the rest of an active story's identity range before allocating a page. Legacy JSON and standalone history still use the capture foundation.
- Physical artwork slots stay append-only. Story projection and sync use the same slot-to-page identities. Magazine saves add a `page-slots` part only when physical and docket order differ. Older files default to Document order. Older readers that reject unknown parts cannot open files containing this part. The VPUB reader now retains its Document.
- [Regression coverage](../../desktop/src/book/regression/ownership.rs) exercises linked dockets, duplicate, Undo, journal save, reopen, Redo, a second reopen and growth in the appendix. Malformed maps and stale slots are refused. Multiple generated contents pages retain their order.
- **Checks.** 678 offline workspace tests and 173 desktop release tests passed. Both 129-pair layout sweeps, both smoke modes, exercise, backup creation and reopen passed. All 16 sample images matched B12 byte for byte. Formatting and desktop Clippy passed in debug and release. The isolated quick gate retained 28 existing failures with line counts changing in four oversized files. Proof folder `studio-ownership-400638c-1217`.
- **Next.** Undo still hides the physical page and keeps its Document row for Redo. Reading-order moves and deletes remain sequence edits. Group Document and artwork history before enabling live docket changes. Cover branching, failed publication, backup and reopen. Then replace the editor's default frame lookup with resolved identities.

### C2 grouped history for Add and Duplicate | 17 December 2026

- Each new Add or Duplicate attaches the page ID, physical slot, docket ID and predecessor to the existing artwork step. [Page history](../../desktop/src/book/native/history.rs) checks the target and isolates the page, stories, paragraphs and frames. Undo removes those rows from the active Document while preserving the spent identity counter. Redo replays them with the original IDs and format link. A stale target or a story crossing the page boundary blocks replay.
- Save stores detached rows in individual magazine parts using [Record's row grammar](../../crates/record/src/publication.rs). Reopen validates the rows against the Document and slot map. Older history without the growth marker retains its sequence behavior. Older readers cannot open files containing detached parts. Branching clears Redo but retains detached data for physical slots that the desktop still indexes. Ordinary active story typing avoids rebuilding the combined projection.
- [Regression cases](../../desktop/src/book/regression/ownership.rs) check exact multi-docket snapshots after Redo, multiple Undos, a failed backup, retry and byte comparison, reopening on the Redo branch, new identities after branching, stale replay and a truncated attachment.
- **Checks.** All four ownership cases, 679 offline workspace tests and 175 desktop release tests passed. Both 129-pair layout sweeps and all 16 C1 sample image comparisons matched. Both smoke modes, exercise, reopen, formatting, Record Clippy and desktop debug and release Clippy passed. The isolated quick gate retained 28 existing failures. Only the line count of native.rs changed among the failures. Proof folder `studio-grouped-400638c-1217`.
- **Next.** Extend grouped replay to page moves within a docket. Keep cross-docket moves, deletion and generated overflow on the existing sequence path until their linked effects are covered. Add rollback for late navigation or pagination errors before enabling live docket edits. Global text and artwork chronology remains Stage D work.

### C3 grouped moves within a docket | 17 December 2026

- A [manual move](../../desktop/src/book/art/movement.rs) now prepares a checked Document MovePage and an artwork sequence change as one history step. The physical artwork slots stay fixed. Undo and Redo verify the moving page, target, docket and crossed interval before accepting the trial. An unchanged sequence preserves Redo. Earlier sequence-only steps retain their original behavior.
- [Regression cases](../../desktop/src/book/regression/ownership.rs) cover both directions, before and after placement, linked formats, a saved Redo branch, previous revision backup, a newly added page, branching after Undo, no-op placement and unchanged cross-docket behavior. A stale interval leaves the order and history intact. Reopening rejects a saved movement redirected to another identity.
- **Checks.** Nine ownership cases, 679 offline workspace tests and 180 desktop release tests passed. Both 129-pair layout sweeps and all 16 C2 sample image comparisons matched. Both smoke modes, exercise, reopen, byte-identical backup, formatting and desktop debug and release Clippy passed. The isolated quick gate reported the same 28 failures as C2. Proof folder `studio-moves-400638c-1217`.
- **Boundary.** Cross-docket moves and moves involving automatic pages still change only the reading sequence. Deletion and generated overflow keep their existing history. Older builds that ignore the movement field cannot replay both orders together.
- **Next.** Exercise rollback for late navigation and pagination errors before widening live edits. Follow [section 16](#16-pagination-contract-for-c4c12) for C4–C12. Cross-docket moves follow dependency handling in C10.

### First projection

This historical example uses B12 syntax. C5 still reads its fixed start. The [C5 checkpoint](#c5-shared-docket-pagination) shows the current nine-field header. The following illustrative docket has three existing pages. The final line shows how an author adds a page. The formatter always prints the identities of existing rows.

```text
docket #d7 "Part I · Normal Math" {
  facing: first-right
  first_number: 1
  page #p8  { size: 640pt x 840pt, format: #fmt4 }
  page #p9  { size: 640pt x 840pt, format: #fmt5 }
  page #p10 { size: 640pt x 840pt, format: none }
  page      { size: 640pt x 840pt, format: #fmt5 }
}
```

- Use one decimal identity with a checked kind prefix. Reserve `#d`, `#p`, `#fmt`, `#s`, `#f` and `#o` for dockets, pages, formats, stories, frames and objects. Names and folios may change. Never resolve a reference by title or list position. Quote and escape names deterministically. Treat `#` as part of a reference or colour token.
- The scope is exactly one docket. Require its existing header ID. A missing page ID requests creation. Omission of an existing page requests deletion and must appear in the change preview. Refuse missing headers, duplicate IDs, unknown IDs, wrong kinds, pages owned elsewhere and trailing unparsed text. Project-wide docket creation, reordering and deletion stay explicit commands.
- Use [Numbers measures](../../crates/numbers/src/measure.rs) for `pt`, `mm` and `in`, and typed angles for `deg`. Specify a decimal precision and named rounding that round-trip every supported grid value. Test a single grid step as well as ordinary page sizes. Audit the [desktop foundation](../../desktop/src/book/native.rs) before interpreting legacy dimensions. A raw length count of 640 and a width of 640pt differ by a factor of 50,800.

### Checked planning and commit

1. The `verity_studio::code` module exposes `format_docket(document, id)` and `plan_docket_edit(document, id, draft)`. Return a checked plan or diagnostics with line, column, offending span and reason. The [parts table](../../xtask/src/parts.rs) permits Document and Numbers under [the build guide](../BUILD_GUIDE.md). Keep the desktop adapter responsible for the window and draft lifetime.
2. Parse the entire draft, preserve source spans and compare typed values with the opening revision. Normalize equivalent measures and whitespace. If there is no semantic difference, return an empty plan. A clean sheet follows canvas edits. If the revision changes during typing, keep the dirty draft and require a refresh or an explicit reconciliation before applying.
3. Use [existing changes](../../crates/document/src/change.rs) for rename, page insertion, same-docket moves, empty-page deletion and format link or detach. Work against a private trial revision in order. Resolve each newly allocated page identity from its successful insertion before planning its format link. Never predict identities from the largest visible ID. Recompute positions after each move.
4. In slice 1, print facing, starting number and existing page sizes but reject edits to them with a specific diagnostic. Reject `continue` until numbering policy exists. Check membership, existing content and incoming references before deletion. Refuse removal where desktop-owned content cannot yet be verified. Never silently drop unsupported edits.
5. Check each transition against the trial revision. Discard all trial results on any refusal. A list of changes alone provides no atomicity. At Apply, recheck the base revision and publish the collected writes and dependencies through one grouped transaction. Run the shared update pass once. Until grouped Undo and recovery are available, keep planning headless.

### Page and format sheets

Page code will show the owning docket, physical size, working format and paper colour. Print frames with story references, rectangles and angles. Print artwork with references to insert sources, diagrams and obstacle IDs. Keep story prose, previews and embedded asset bytes out of these sheets. Preserve unprojected properties on every edit.

Format code will initially expose the border width already present in [PageFormat](../../crates/document/src/model.rs). Add margins, columns and running elements when the model owns them. Distinguish editing a shared definition with `SetFormat` from making a variation for selected pages with `VaryFormat`. Preview every affected page before a shared edit.

Register `EditDocketCode`, `EditPageCode` and `EditFormatCode` once. Ctrl+Enter applies the complete draft. Escape reverts the draft without touching publication history. Typing, selection, scrolling and diagnostics remain local to the sheet.

### Acceptance on the six-docket fixture

Use the [30-page test](../../crates/document/tests/cases/spreads.rs) and add two working formats and a protected page. Round-trip all six dockets. Rename one, reorder its pages, insert two pages with different format links and remove one empty page. Verify the other five dockets and every surviving identity. Repeat with an invalid final operation, stale revision, malformed unit, duplicated ID and a protected deletion. Check exact diagnostic locations and unchanged live bytes, dirty flag and history. Once the sheet ships, repeat through keyboard and pointer actions, grouped Undo, Redo, save and reopen.

## 16. Pagination contract for C4–C12

**Adopted 17 December 2026 after C3.** This is the execution order for pagination. It supersedes earlier scheduling notes for this work. C4 starts with a headless trial. C1–C3 describe the working desktop baseline. Live docket controls stay gated on rollback, grouped history and recovery.

### Ownership and placement

[Document](../../crates/document/src) owns durable facts, identity allocation, checked changes and replay. [Studio](../../crates/studio/src) plans edits against an immutable revision, asks content owners to measure, resolves placement and dependencies, and returns one validated proposal. C4–C5 run without a window, desktop Issue, pages::Sequence or a Record session. Record transports the same facts at the persistence boundary. Keep the desktop adapters for [pages](../../desktop/src/book/pages.rs), [overflow](../../desktop/src/book/overflow.rs) and [fields](../../desktop/src/book/fields.rs) working until each replacement matches its behavior in C6–C9.

| Concept | Meaning |
| --- | --- |
| Identity | A durable page ID survives moves, renumbering, promotion and replay. References use IDs. |
| Position | The current location in the ordered dockets and pages. Keep the emitted output position separate because it includes implied blanks. |
| Folio | The resolved number and formatted label, with a separate visibility decision. Suppression leaves counting intact. |
| Spread | The display grouping and side within a docket. Restart grouping at each boundary. Collapsing a docket changes only the view. |

Text measures lines and breaks. Tables measure rows, repeated headings and parts. Contents and index measure entries with resolved labels. Each reports its owner ID, fitted range, legal breaks and remaining demand. One allocator places those ranges in order, reuses eligible continuations first and proposes any page changes. A part keeps its source owner even if its host page becomes authored.

| Durable page role | Rule |
| --- | --- |
| Authored | Keep until the author explicitly removes it through a checked edit. |
| Continuation | Record the generating story, table group, contents or index block. Only its unmodified, surplus pages qualify for automatic contraction. |
| Reserved | Keep deliberate blanks, opening pages and space set aside for later use, even when empty. |

Promote a continuation to Authored in the same edit when the author places an object, overrides the page format or folio, manually moves the page, explicitly targets the page with an external reference, or chooses **Keep page**. Preserve the page ID. Reflow of the generator's own frames or parts and a reference following a heading never promote the host. Removing a customization later does not silently demote it. Undo of the promoting edit restores the prior role.

Before contraction, verify ownership, policy, remaining content, links and protections on the draft. Refuse ambiguous removal. Retain all rows and assets needed by history. Undo restores the exact contracted IDs and placements. Redo replays the recorded change. Independent growth after contraction or branching uses fresh identities above the spent ceiling.

### One docket schema

C5 defines one typed `DocketPagination` in Document. These are its nine fields. Document::apply validates them, Record round-trips them, and GUI controls and Docket Code project the same values and produce equivalent changes. Resolve publication defaults through one shared path. Keep explicit overrides distinguishable from inheritance.

| Field | Values or reference |
| --- | --- |
| `numbering` | Continue, restart at 1, or start at an explicit valid number |
| `number_style` | Decimal, lower or upper Roman, lower or upper alphabetic |
| `opening_page` | Next available, left or right physical side |
| `facing` | Existing Single, FirstLeft or FirstRight spread grouping |
| `folio_visibility` | Show, hide, or suppress on the opening page |
| `overflow` | Manual or automatic continuation |
| `contraction` | Retain surplus pages or remove eligible continuations |
| `opening_format` | Working format ID or inherited default |
| `continuation_format` | Working format ID or inherited default |

Map legacy `first_number` to an explicit start and preserve existing facing. Use next available for older files without an opening rule. Keep one authoritative value for each fact. Validate format targets, numeric bounds and unsupported input before publication. B12 continues to reject unsupported edits until the corresponding checks exist. Test old files, unchanged code with zero writes, GUI/code equivalence, journal reopen, Save As and backup recovery.

### Print parity and folios

Resolve a single ordered output plan before measuring dependent fields. Track physical side independently from the number counter, including across fixed restarts. Only an explicit opening requirement on a nonempty docket can require a parity blank. An existing reserved blank already counts. A singleton spread, a collapsed header and an empty docket add nothing.

If the next side conflicts with the opening, emit one implied blank in the plan. It consumes a physical side and one unprinted folio in the continuing run. Apply any explicit restart to the opening content page. The blank has no authored ID, history row, format link or editable slot. Pages may show an **Implied print blank (4)** marker. Screen folios, contents, running references, index, proof and PDF use this same plan. The exporter emits the planned blank exactly once.

Keep the [section 13 fixture](#13-dockets-reusable-formats-and-the-30-page-book-fixture) as the no-forced-opening baseline with 30 stored pages, 20 spread rows and body folios 1–28. In the parity variant use two hidden front pages, start Part I at 1 on the right, then continue with explicit right openings. Part I ends on 3. The implied verso consumes 4. Part II opens on 5. With the existing 3, 6, 8, 6 and 5 body-page runs, the final body folio is 29 and output has 31 sides. Repeat after adding one page to Part I. Its fourth page replaces the implied blank and Part II still starts on 5.

### C4 trial and convergence

1. Capture the base revision, stable targets, focus and affected dependencies. Stage the edit, measurements, page changes and proposed navigation on a draft. Use stable owner and part keys for provisional allocations so retries do not invent fresh IDs on every pass.
2. Resolve order, sides, implied blanks and folios. Resolve references and remeasure affected content. Feed changed breaks and continuation demand back into placement. Track `page_count_changed` per docket on every pass.
3. Compare a deterministic state key containing ordered docket page counts, referenced target IDs and folios, and continuation counts by owner. Include order, placement and break boundaries, parity, resolved labels and any other inputs that can change the next pass. Equal counts alone can hide a moved heading or a different line break. If hashing, verify equality against the actual state.
4. Check consecutive equality first. Accept a fixed point only when no dependent work remains. A state repeated from an earlier nonadjacent pass signals a cycle. Compare intervening states and name the changing target, docket or owner in the diagnostic, for example **Contents entry “Appendix” alternates between folios 99 and 100**. Bound passes and allocation separately for states that never repeat. Report exhaustion distinctly.
5. Validate the entire result including references, final page, focus and navigation. Recheck the base revision at Apply. Publish the source edit and all durable effects in one Undo step. A refusal, stale revision, cycle, late failure or exhausted budget discards the draft and preserves the live snapshot, selection, order, dirty flag and both history stacks. A no-op preserves Redo. Undo and Redo restore recorded facts directly.
6. After commit, invalidate affected layout and thumbnails. Persist rules, roles, owners, page identities, format links, authored breaks and history. Rebuild computed folios, implied blanks, spreads and preview caches from durable facts. Reopening must reproduce the settled result.

### Delivery and exit checks

| Slice | Deliver and prove |
| --- | --- |
| C4 | Headless draft, settle and atomic publication with deterministic measurement fixtures. Test immediate stability, multi-pass convergence, equal counts with changed breaks, a 99 ↔ 100 cycle, budget exhaustion, stale Apply, late navigation failure and unchanged history on refusal. |
| C5 | Implement the nine-field schema, legacy defaults, numbering and parity in Document and Studio. Prove the two book variants, empty dockets, fixed restarts, suppressed numbers and identical controls/code edits through headless tests. Verify Record round trips at the boundary. |
| C6 | Share allocation, placement and promotion across generators. Test each promotion trigger, generator-only reflow, retained IDs and the first desktop adapter against the headless result. |
| C7 | Integrate text flow using real page and frame IDs. Exercise linked frames, explicit breaks, keeps, widow and orphan rules, manual overflow, cold layout and incremental resume. |
| C8 | Contract only eligible surplus pages. Exercise protected pages, retained assets, exact Undo and Redo, branching with fresh IDs, failed save, retry and reopen. |
| C9 | Route contents, index, heading destinations, running heads and cross-references through the settled plan. Repeat the cycle test with real measurements, digit changes and multiple continuation frames. Retire only proven legacy paths. |
| C10 | Check cross-docket ownership changes and deletion together with story, link, library and overflow effects. Refuse an unsafe final change without committing a prefix. |
| C11 | Verify screen, proof and PDF against C5's output plan. Compare opening sides, hidden folios, explicit and implied blanks, destinations and final page counts through reopen. |
| C12 | Benchmark 500 pages, compare cold and incremental results and record visited pages, measured frames, passes, dependency updates, allocations and elapsed time. Exercise both local edits and changes that must propagate. |

**Fast path.** On a local edit to page 250, stop when the outgoing flow boundary is unchanged, the docket's page count is unchanged and no order, policy, parity, heading text, target position, index entry or other referenced value changed. Use change reports and reverse dependencies to establish this without scanning the book. Require constant page work for this case, zero folio, contents or index rebuilds and zero visits to other dockets. As counterexamples, move a heading across a page break without changing its text or the page count, edit an index term, and change an opening side. Update only affected dependents until their inputs stabilize. Compare each result with a full layout.

### C4 headless checkpoint · 17 December 2026

- [Document groups](../../crates/document/src/change.rs) validate commands on private revisions and return ordered writes and dependencies. A net no-op spends no provisional identities. Docket page counts use stored membership lengths.
- [Studio pagination](../../crates/studio/src/pagination.rs) measures a candidate against a fixed author edit. The host supplies a complete ordered dependent proposal on each pass. [Settlement](../../crates/studio/src/pagination/settle.rs) reuses an unchanged proposal, tracks count changes by docket and compares exact revisions, placements, breaks, blank requests and resolved references. A stable result requires confirmation and no pending work. Repeated states identify the oscillating destination or owner. Pass and page limits have separate diagnostics.
- [Apply and replay](../../crates/studio/src/pagination/session.rs) check session revision and final page focus before changing live state. A single reversible group retains source and dependent writes, reads and focus. A held review expires even after Undo. A failed measurement, invalid placement or navigation request leaves the session and both history stacks intact.
- **Checks.** The [ten pagination cases](../../crates/studio/tests/pagination.rs) passed in debug and release, including the 99 ↔ 100 cycle, equal-count reorder, linked format reads and fresh branch identities. All 689 offline workspace tests passed. Workspace formatting and strict Document and Studio Clippy passed. The isolated quick gate retained the same 28 failures as C3. Proof folder `studio-settle-400638c-1217`.
- **Boundary.** C4 uses deterministic measurement fixtures, page-level focus and in-memory history. Desktop adapters, real layout, Record persistence and the C12 fast path are outside this checkpoint. The current loop visits the dockets and retains bounded exact candidate states. It does not prove constant work on a 500-page book.
- **Next.** C5 implements DocketPagination and the common folio and parity plan. Preserve legacy fixed starts. Verify the 30-page and 31-side variants before connecting desktop controls.

### C5 shared docket pagination

**17 December 2026.** [DocketPagination](../../crates/document/src/pagination.rs) owns the nine fields. The headless [control command](../../crates/studio/src/pages/dockets.rs) and [Docket Code](../../crates/studio/src/code/plan.rs) use the same checked SetPagination change. An unchanged projection produces no writes. Numeric starts accept 1–999999. Continue and restart remain distinct. Older compact headers retain settings they cannot express.

A current header for Part II can read as follows. Existing page lines still belong between the header and closing brace.

```text
docket #d12 "Part II" {
  facing: first-right
  numbering: continue
  number_style: decimal
  opening_page: right
  folio_visibility: suppress-opening
  overflow: automatic
  contraction: retain
  opening_format: inherit
  continuation_format: inherit
}
```

- **Output.** [One output plan](../../crates/studio/src/pagination/output.rs) counts physical sides and emits a label and visibility flag even for hidden folios. Each real page retains its ID. The optional blank has no page ID. Pages consumes these numbers even when preceding dockets are collapsed. The [six-docket cases](../../crates/studio/tests/folios.rs) cover 30 stored pages, 31 output sides, the blank at 4 and Part II at 5. Growing Part I replaces that blank without moving the next opening. The baseline keeps body folios 1–28.
- **Storage.** Record preserves the original scalar for legacy settings. Extended settings use a versioned group in the same field. Older readers cannot open extended rows. [Record cases](../../crates/record/tests/folios.rs) check unknown versions, native grouped append, replay, magazine journal reopen, Save As and exact prior bytes in the backup. The Rust DocketFacts constructor now takes pagination in place of separate facing and first-number fields.
- **Decision 39(d) review.** The structural index counts both format links, including repeated targets. Whole validation and [local replay](../../crates/document/src/validation/local.rs) read the same edge list and check target kinds. Removing a referenced format fails even when the docket was untouched. A written docket must pass the fixed-start bounds. New projects check links against the initial rows. Membership balances and the restricted text-content shortcut are unchanged. The review guard now covers both new modules.
- **Checks.** 697 offline workspace tests, 15 release folio and pagination cases and 180 desktop release tests passed. Both smoke modes, exercise and reopen passed. All 16 C3 sample images and both 129-pair layout sweeps matched. The backup matched the saved publication byte for byte. Formatting and strict workspace and desktop Clippy passed. The isolated quick gate dropped from 28 failures to 26 with no additions. Document validation and Record projection now meet H9. Proof folder `studio-folios-400638c-1217`.
- **Boundary.** The host supplies publication defaults. Legacy settings remain explicit. Overflow and contraction are saved policies. No desktop controls, automatic allocation or PDF renderer changed in C5.
- **Next.** C6 shares continuation allocation and promotion. Start with generator ownership, stable placement, explicit Keep page and protection triggers. Compare the first adapter against existing contents overflow before retiring any live path.

## 17. Shared continuation allocation and page protection

The docket owns page order. A page role records who can release the page. A generator owns its frames and parts independently. Removing a frame can leave a protected page in place. Physical parity blanks remain output-only.

| Slice | Contract |
| --- | --- |
| C6a | Store a checked page role, validate active dependencies and preserve it through Record and history. Complete below. |
| C6b | Build one headless allocator in Studio. Accept measured demand, stable generator and docket IDs, ordered placements and policy. Reuse current placements, respect manual overflow and use only explicitly assigned reserved space where permitted. Grow within the docket. Return a proposed placement and surplus list. |
| C6c | Classify protection triggers from typed edit intent. Promote in the initiating edit, preserving page ID. A direct `Target::Page(Identity)` promotes. Story, paragraph and object targets follow content through reflow and never protect the host. Apply the other Section 16 triggers, excluding generator-only changes. |
| C6d | Expose Keep page, Reserve page and explicit assignment or release through checked commands. Show the reason for protection. Removing an object or reference never silently demotes a page. |
| C6e | Feed proposals into C4 settlement. Check the final draft and publish one reversible group. Failure leaves the revision, counters and history intact. |
| C6f | Use contents overflow as the first live adapter. Compare placement, format links and output with the existing desktop path before switching. |
| C6g | Prove shared behavior across docket boundaries, reservations, protection, repeated settlement, failure, Undo, Redo and reopen. C7 integrates story flow. C8 performs automatic contraction after rechecking eligibility. |

**Regrowth rule for C6b.** Insert immediately after the last page currently holding a frame or part of that generator. Use the explicit start anchor if it has no placement. If a photo protects page 14 and its generated frame is released, the final story frame is on 13. A new continuation goes between 13 and the photo. The photo keeps its ID and becomes page 15. Never infer an insertion point from a past owner, folio or former span.

### C6a checkpoint, 2026-12-17

- [PageRole](../../crates/document/src/model.rs) is a required field on PageFacts. New and legacy pages default to Authored. Continuation carries one live owner. Reserved carries optional purpose and allowed_owner. An unassigned reservation blocks automatic placement. An assignment permits only that generator and never gives permission to contract. A supplied purpose follows the existing 1 to 200 character name rules.
- [SetPageRole](../../crates/document/src/pagination.rs) is the explicit Document primitive. Only Story rows currently supply durable generator identities. Extend the accepted kinds when other generators have durable rows. Clear or reassign active dependencies before deleting their owner, or resolve both in a single checked replay. Promotion retains no created_by link. Undo retains the previous role. Door rebinds page and generator operands.
- **Decision 39(d).** [Validation](../../crates/document/src/validation.rs) counts both the working format and generator edges. Story has a distinct kind. Both whole and local checks require that exact target kind. With content present, the shortcut only permits same-kind paragraph or frame replacements. Removing the last story therefore forces full validation. Without content, no active owner can resolve. Purpose checks run on written rows.
- **Record.** Authored pages retain the legacy optional format scalar. Extended page field 4 stores version 1, optional format, role tag and payload. Tag 1 carries a required owner. Tag 2 carries optional text and an optional owner. Older readers reject extended rows. [Regression tests](../../crates/record/tests/roles.rs) cover malformed fields, command and replay refusal, generator removal, promotion, Undo and Redo, publication round trips, magazine journal and exact backup bytes.
- **Checks.** 701 offline workspace tests and 180 desktop release tests passed. Strict Clippy and formatting passed. Both smoke modes, exercise, reopen and backup comparison passed. All 16 sample images matched C5. Both layout sweeps matched 129 page pairs each. The isolated quick gate retained the same 26 failures as C5. Proof folder `studio-roles-400638c-1217`.
- **Next.** C6b implements the placement rule above. Automatic promotion, contraction and live overflow behavior remain unchanged in C6a.

### C6b checkpoint, 2026-12-17

- [Studio allocation](../../crates/studio/src/pagination/allocation.rs) accepts one owner, docket, optional explicit first host, measured exclusive ends and the existing defaults and limits. Each end is a positive, strictly advancing break chosen by the content engine for one page. The allocator reads the story's actual ordered frames in the requested docket. Consecutive frames on one host count once. A run without local frames needs an explicit host. Reversed placements and conflicting assignments fail before publication.
- **Reuse and growth.** Keep the ordered occupied hosts first, including any promoted pages still carrying a frame. Manual overflow reports unplaced demand without claiming new space. Automatic overflow reuses an adjacent run of this owner's continuations or specifically assigned reservations. Stop at the first other page. Insert any remaining pages there, even at the end of a docket. Use the last occupied host's size and the resolved continuation format for new pages. Keep existing page formats and reservations intact.
- **Output.** Return C4 fragments, the count of unplaced page ranges, released hosts, surplus continuations, resolved contraction policy and proposed changes. Released hosts can include authored or reserved pages. Only unused continuations belonging to this generator in this docket appear in surplus. Neither list authorizes deletion. C6b makes no frame edits and never promotes, demotes or removes existing pages.
- **Trial discipline.** Read new IDs from successful Document insertions on a private draft. Check the creation budget after capacity reuse. For multiple runs, start each retry from the same source and apply each proposal to the draft before allocating the next owner. C4 enforces the combined page budget. Independent proposals made against one unchanged source can otherwise claim the same IDs.
- [Seven tests](../../crates/studio/tests/allocation.rs) exercise the six-docket book, protected-page regrowth, assigned and unassigned space, multiple owners, inherited formats, manual overflow, invalid order and stale anchors, page limits, stable retry, grouped Undo and Redo. The photo case uses an authored host to represent the protected page. Desktop artwork remains outside this headless slice.
- **Checks.** 708 offline workspace tests, 30 focused release tests and 180 desktop release tests passed. Formatting and strict workspace Clippy passed. Both smoke modes, edit, reopen and exact backup comparison passed. All 16 sample images matched C6a and both sweeps matched 129 page pairs each. The isolated quick gate retained the same 26 failures as C6a. Proof folder `studio-allocate-400638c-1217`.
- **Next.** C6c classifies author intent and typed reference targets. Keep generator-only reflow separate from direct page edits and preserve role and page identity through Undo. C6e will connect the shared proposal path to settlement. The two-owner test exercises that path without installing a live adapter.
