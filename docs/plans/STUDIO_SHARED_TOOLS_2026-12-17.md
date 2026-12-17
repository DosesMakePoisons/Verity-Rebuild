# Verity Studio tool design and migration plan

17 December 2026 · Proposed work against 635e3fb and 2fe1d3c

**Goal.** A new tool describes its content, rules and interaction. It reuses placement, selection, commands, history, saving and output. A reader of that content asks for the smallest useful result. For example, a chart asks for labels and values. It has no reason to open the grid, interpret a formula or inspect a rendered table.

See [section 7](#7-carbon-handoff-review-and-migration-decisions) for the Carbon review, long-term architecture and additions to stages A–F.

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
- Next in B, consolidate the remaining shared shortcut descriptions and disabled reasons. Add a headless Pages panel model for docket headers and thumbnails. Exercise it with multiple Document dockets before switching the live editor. Keep focus, expansion and scrolling out of document history.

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

The [six-docket test](../../crates/document/tests/cases/spreads.rs) creates all 30 empty pages, reopens a Document snapshot and checks stable page order, explicit starting numbers and display rows. The front matter uses stored start 1 with folio suppression planned for the format. Automatic continuation, layout content and the Studio file round trip remain open.

Check printed folios 1–28 independently of physical positions. The proposed layout yields 20 display rows. Decide how to handle print parity before imposing sheets. A singleton on screen does not insert a blank authored page.

## 14. Shared values, reader controls and moving diagrams

- **B and C** establish stable targets and control descriptions. Keep temporary reader values, preset selection, time and play state in the view. Reset restores authored defaults. A control can give a disabled reason. Test the supplied foundation, angle, speed, joint, damper, years and view inputs. Corner foundations disable modern view. Modern view permits only 0°, 45° and 90°.
- **D through F** introduce published values with names, units, sources and formula dependencies. Keep source readings separate from computed results. Reject cycles and unit conflicts. Share evaluation across prose, tables, checks, diagrams and charts. Test X7 presets, X8 comparisons and T5 once the source fixtures are available. For T12 retain the supplied discrepancy of −437 calculated versus −457 printed. Verify all 32 cells when the F4 input changes.
- **First vector prototype** uses wind markers along a path and a building outline as an obstacle. Store authored paths, speed, spacing, styles, obstacle IDs and poster time. Evaluate diagram, resolved geometry, controls and absolute time into vector drawing commands. Rebuild routes on geometry or relevant control changes. Add stop, deflection and reflection cases, then oscillation and reactive sway. Label illustrative motion separately from any validated engineering model.
- **Acceptance** requires the same drawing commands at the same time regardless of frame rate or scrubbing order. Print, PDF and thumbnails use the authored poster time. Playing, pausing, changing presets and resetting leave saved bytes and Undo history unchanged. Schedule redraws only for visible playing assets. Editing an authored path, obstacle or default remains an ordinary undoable change.
