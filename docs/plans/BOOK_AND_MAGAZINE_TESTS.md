# Book and Magazine · acceptance tests

[Serial tracker](BOOK_AND_MAGAZINE_TRACKER.md) · [Evidence and approval](BOOK_AND_MAGAZINE_PROGRAMME.md#evidence-and-independent-approval)

**Acceptance criteria.** See the [tracker](BOOK_AND_MAGAZINE_TRACKER.md) for actual results. Each ID below describes a test obligation. Create independent executable cases before changing the corresponding behaviour. Record the concrete test names and results against the ID. A row may require several checks. Keep earlier regression cases even when moving their home.

## How to compare results

- **A** exercises the decision on plain facts, real storage or a reproducible inventory. **B** uses the real caller and observes the publication. **C** challenges the boundary and checks what survives. Include a successful control. If a new caller is still missing, name the first actual consumer and the later integration obligation. A substitute alone cannot establish desktop coverage.
- Keep read-only originals and use disposable copies with expected identities, paragraph text, object bounds, links, history, revision, assets and optional bytes recorded independently. Compare pages and reading output as well as stored facts. Check refusal before and after acceptance separately. Preserve earlier accepted work, private drafts and recoverable warnings as appropriate. Unchanged commands add no history.
- Maintain a small corpus across the programme. Include the older magazine, explicit Tideline, artwork-only poster, custom publication with foldout, book with chapter opener, magazine with a local override, a long linked story and a supported technical insert. Record fixtures that initially fail, then promote them to regressions as the corresponding capability lands.
- Before signing off a product change, run the focused cases, affected neighbours, earlier repair regressions and applicable project gates. Cover development, release, journal-enabled and standalone routes. Run timing-sensitive checks in isolation. Check strict lint, touched formatting, source maps, shipping contents and binary against source. For baseline or evidence-only work, state which comparisons apply and why. Reconcile named differences and run the combined suite on the final build. No silent exclusions or substituted counts.
- Preserve the [approved repairs and remaining limits](BOOK_AND_MAGAZINE_PROGRAMME.md#relationship-to-repairs). An excluded variant stays visible in the review. Never report an unrun, blocked or unavailable check as passing.

## Tracing a failure

**D** checks whether another maintainer can locate and explain a failure. The codes identify relevant [provisional publishing contracts](../TECH_DEBT.md#what-the-nine-provisional-contracts-cover) for inspection. They grant no new contract approval. Use the [decision record](BOOK_AND_MAGAZINE_PROGRAMME.md#how-to-trace-a-decision) to connect the symptom, owning function, dependency path, first divergence, safe retry or refusal and named test. Walk back from the rule to all affected callers. A route already exercised in A–C can supply this evidence. Record gaps in the baseline and verify their disposition before retirement.

## Cases by slice

### BM01 · Account for every caller

- **A** Compare the archived inputs and working tree, including added and untracked paths. Trace symbols and indirect callers beyond the file index. Every decision has a named owner, consumers and a proposed disposition.
- **B** Record the existing results for opening an issue, editing, Save and output. Reconcile missing tests and known holds by name.
- **C** Omit a known caller in a disposable copy of the inventory. The comparison must identify the exact omission.
- **D** C1 C2 C3 C4 C5 C6 C7 C8 C9 · Start with a failed Add after typing. Trace each responsible function and caller in both directions. Detect an omitted caller and a duplicate decision in a disposable inventory.

### BM02 · Keep older issues readable

- **A** Read a preserved older .v11 issue containing text, artwork, optional data, history and links. Compare decoded identities, geometry and stacks against independent expected values.
- **B** Use Record, Door, desktop and applicable CLI callers. Save a new copy, reopen and replay. Check untouched bytes where promised and compare meaning everywhere.
- **C** Truncate a copy or supply an unsupported required feature. Reject unsafe editing, protect the original and preserve unknown optional parts.
- **D** C2 C7 C8 · Follow a missing link on reopening from the saved part through decoding and binding. Identify the first layer where its identity differs.

### BM03 · Separate Tideline from opening a file

- **A** Distinguish an explicit sample request, a new document and a requested path before filtering paths. Only the sample request selects Tideline.
- **B** Open Tideline and follow an article link. Open an unrelated publication and check it has no sample links or stories.
- **C** Request a mistyped, missing or invalid file at launch and through Open. Report the failure without substituting Tideline or replacing live work.
- **D** C4 C5 C8 · Trace a mistyped path from launch to the loader. Show exactly which decision could substitute a sample and which caller reports the error.

### BM04 · Give accepted work one home

- **A** Change page order with two similar stories. Verify stable page, frame, story and object identities and one accepted revision across callers.
- **B** Edit a paragraph then inspect it through another view and the save preparation route. Both must observe the same accepted text and revision.
- **C** Reject stale bindings and failed candidate installation. The accepted revision and previous history remain available.
- **D** C2 C3 C4 · Give two stories the same visible title. Follow the stable identity through acceptance, view refresh and save preparation to locate a stale copy.

### BM05 · Separate views from content

- **A** Map visible pages to stored identities with a cold page between them. Preserve untouched data and history while changing the active set.
- **B** Set two views to different pages and zoom levels. Edit through one and revisit through the other. Content agrees while view settings remain local.
- **C** Fail an attempted page load. Keep the prior usable view and pending text. Compare loaded editors and memory against the baseline.
- **D** C3 C4 · Trace an out-of-date page in a second view. Distinguish an old revision, a failed load and a cached drawing without changing the publication.

### BM06 · Route typing through one decision

- **A** Exercise the existing editing owner with active and parked text, preedit, private drafts and accepted prefixes. Changing message text cannot change permission.
- **B** Type then Add, Visit and Save separately by shortcut, control and direct command. Check exactly which input was accepted and whether the next action began.
- **C** Interrupt settlement, hide warnings and retry. Keep draft and selection, finish only the outstanding work and never repeat the original command.
- **D** C1 C2 C7 C8 · Trace an interrupted paragraph from the input route to the acceptance point and the first outstanding operation. Show why Retry cannot run Add.

### BM07 · Keep Undo tied to its cause

- **A** Record a paragraph that creates a continuation and a later independent photograph. Undo the cause while protecting later authored work and stable slots.
- **B** Exercise Undo, Redo, branch, save to a new name and reopen. Compare text, artwork, order and history against the supported baseline.
- **C** Replay against a conflicting revision. Reject a stale inverse without dropping another history or creating an extra step.
- **D** C1 C2 C7 · Identify the command responsible for a continuation. Trace its inverse and the check protecting a photograph placed there later.

### BM08 · Isolate Save and recovery

- **A** Compare verified writes, interrupted attempts and later edits. Confirming an earlier revision must leave newer changes unsaved.
- **B** Exercise Save, Save As, Open and direct writes with a private field, then with accepted edits. Check chooser order, explicit consent, disk contents and reopen.
- **C** Interrupt backup completion and race for a new name. Preserve prior files and distinguish an uncertain copy from verified success. Exercise approved resize recovery before closing.
- **D** C7 C8 · Trace a disputed Saved message from accepted revision through backup, write and verification to the view. Identify who may clear the dirty state.

### BM09 · Resolve individual design choices

- **A** Resolve a custom default, a publication choice and a single page override. Report the value and source of each property. Reset one property and inherit the latest applicable value.
- **B** Feed the result to the design preview or first real consumer. Compare two differently named designs with equal settings. Geometry and permissions agree.
- **C** Reject a cycle or unresolved required setting precisely. An unrelated override survives and an unchanged request contributes no history.
- **D** C5 C6 · For a wrong folio position, list the candidate values and locate the one resolver that determines the winning source. Verify the panel merely displays it.

### BM10 · Carry design choices with the work

- **A** Distinguish inherited, explicitly equal and locally different values. Round-trip all three with stable identity and the design facts needed to resolve them.
- **B** Save a customised spread and reopen without its originating catalogue. Compare appearance and sources. Reset one property and save again.
- **C** Remove a required dependency from a test copy. Preserve readable data and refuse unsafe writes. Hold if durability would require an unapproved representation change.
- **D** C2 C5 C8 · Trace a lost local override through encoding, decoding and resolution. Distinguish an omitted value from an explicit value equal to the default.

### BM11 · Open artwork without a story

- **A** Validate a single artwork page with no story, a cover followed by text and an older issue separately. General validity must not depend on eight pages or first-page text.
- **B** Create or open the poster, select and move artwork, save and reopen. Count one page and zero invented stories, frames or folios.
- **C** Try a dangling link and a damaged legacy issue. Reject invalid relationships while keeping the previous publication intact.
- **D** C2 C4 C5 · Follow a poster refused for missing text. Identify the legacy check and prove the general opening route has no dependency on that check.

### BM12 · Choose the page recipe

- **A** Resolve a truly blank page, a body with folio, a cover and a different-width foldout. Match requested geometry and keep old raw 640 × 840 counts unchanged.
- **B** Compare selected page recipes at two zoom levels and on a spread. Verify page bounds and object positions independently of display scale.
- **C** Reject impossible geometry before installation. A local foldout choice must leave its neighbours unchanged.
- **D** C1 C5 C6 · Trace an incorrect foldout width from the design choice through page preparation. Identify the unit conversion and show the view cannot redefine trim.

### BM13 · Keep page actions independent

- **A** Prepare Add, move, duplicate and removal against stable targets after typing. Distinguish accepted input, the page operation and any later visit.
- **B** Add a blank beside a numbered body page by menu and shortcut. Compare actual frames, sequence, Undo, Redo and reopened order.
- **C** Invalidate the target or fail a follow-up visit. Keep earlier typing and exactly the accepted page work. A retry must never add the page twice.
- **D** C1 C4 C7 · Trace a reported duplicate blank by page identity, history and display order. Distinguish acceptance, a retried visit and duplicate drawing.

### BM14 · Remove writing rules from Magazine mode

- **A** Apply identical paragraph and frame facts under different design names. Compare indent limits, wrapping inputs and edit eligibility. Change only one setting and isolate its effect.
- **B** Use toolbar, keyboard and drag to edit the same paragraph and frame. Compare old magazine behaviour and a custom design with equivalent values.
- **C** Cancel a resize during linked flow. Restore the private geometry and preserve unrelated edits. Reject stale frame identity without moving text.
- **D** C2 C5 C6 · Trace a changed indent from the authored setting through the writing rule and frame preview. Identify any remaining design-name shortcut.

### BM15 · Protect linked text and growth

- **A** Measure linked paragraphs flowing across Dockets. Compare incremental placement with a full rebuild, including a cold target and an authored continuation.
- **B** Type until a new page is needed, add a photo there, then shorten the story. Verify reading order, frame links and protection of the photo.
- **C** Interrupt or abandon growth. Keep the accepted prefix and authored pages, remove trial effects only and verify retry does not duplicate continuations.
- **D** C1 C2 C3 C6 · For unexpected growth, locate the first mismatch among page recipe, measurement, proposed continuation and acceptance. Show which owner may release a page.

### BM16 · Settle folios, links and contents

- **A** Resolve folios, running labels and contents references for two editions. Preserve stable paragraph targets and the continuous numbering of old issues.
- **B** Insert front matter, follow a contents link and compare its destination with proof and export. Reopen and verify a local folio override.
- **C** Reject a dangling or non-converging target without publishing stale results. Repeat the approved R2.16 placement cases across contents growth and shrinkage.
- **D** C1 C3 C6 C9 · Trace a wrong contents folio from its destination through pagination to reading order. Check that a growing contents list respects a continuous table.

### BM17 · Move object changes out of Book

- **A** Submit the same proposed rotation and anchored frame change through one eligibility rule. Check the entire candidate and ownership of any reversible change.
- **B** Move artwork by drag and by inspector. Compare stored geometry and Undo. Escape a private value and verify Save never applies it.
- **C** Use a locked target or a stale selection. Refuse the change, retain recoverable input and create no history entry.
- **D** C2 C6 C7 · Trace a refused object move from pointer and keyboard to the same target check. Locate the boundary between private preview and accepted artwork.

### BM18 · Preserve originals and reuse

- **A** Place one original twice with different crops, a caption and a linked component. Verify shared identities and distinct local geometry.
- **B** Edit one placement, save and reopen without an optional tool. Compare original content, caption relationship, other placement and preserved package data.
- **C** Cancel replacement or make a source unavailable. Keep original bytes and bindings, report the problem and never execute an extension on open.
- **D** C2 C3 C8 · Follow a missing picture from placement to original bytes and package references. Separate a missing source from a stale preview.

### BM19 · Give inserts their own transaction

- **A** Prepare a supported table or equation with editable source and measured host geometry. Validate group ownership and trial rollback.
- **B** Insert through the real controls, edit, undo, redo, save and reopen. Compare the editable model, artwork group and generated pages.
- **C** Use invalid input, cancellation, a corrected resubmission and an unchanged submission. Preserve the draft where applicable and avoid duplicate work. Include R2.16 fixed positions, explicit interruption, legacy order and reopening.
- **D** C1 C5 C6 C7 · Trace a split table through the saved choice, part identities, manual order and automatic pages. Identify the decision responsible for the gap and the history that owns growth.

### BM20 · Connect the desktop to shared commands

- **A** Given the same pending edit and disk state, compute command availability independently of the visible panel, toolbar mode and wording.
- **B** Compare search, menu, keyboard, pointer and direct invocation for a permitted action and a refused one. Confirm a stale search result rechecks its target.
- **C** Hide a warning or close a panel during refusal. Preserve both editing and storage facts and keep forbidden export from reaching a chooser.
- **D** C4 C7 C8 · Compare a shortcut and a menu action on a blocked edit. Show where they meet and prove changing the warning text cannot change permission.

### BM21 · Proof and export one settled edition

- **A** Resolve one edition at a known revision. Compare page order, bounds, links, alternatives, captions and table data against the settled result.
- **B** Compare preview, proof and actual exported content. Change zoom and selection. Neither controls nor selection outlines appear in output.
- **C** Change content after proof preparation. Invalidate affected results and refuse stale output or approval. Opening a preview alone grants no approval.
- **D** C3 C6 C9 · For a stale proof, compare the accepted revision, dependency changes, settled order and export input. Identify the first obsolete result.

### BM22 · Publish a custom design first

- **A** Remove both built-in designs from the catalogue. Define a photo poster and a mixed-size programme using only the common properties.
- **B** Create, reuse and customise the design, reset a single choice, save and reopen on a clean installation. Check the poster still has zero stories.
- **C** Give a custom design the display name Book. It gains no chapter behaviour or editing privilege and cannot overwrite the supplied design by name.
- **D** C5 C6 C8 · Trace a reused custom design back to its saved defaults. Show where local overrides win and that the catalogue name grants no special authority.

### BM23 · Make Book a format customer

- **A** Compare the Book recipe for a cover and chapter opener with an equivalent custom design. Verify identical resolved facts through the public format route.
- **B** Start a book, override one opener, change the default and reset the override. Check the cover, remaining openers, Undo and reopened output.
- **C** Remove the Book catalogue entry after saving. Reopen using the publication's own facts. Editing the book must never modify the reusable source design.
- **D** C5 C6 C9 · Diagnose an incorrect chapter opener. Follow the Book defaults and local choice into the common resolver, page recipe and proof.

### BM24 · Make Magazine a format customer

- **A** Compare a Magazine article, running label and folio with equivalent custom settings. Verify no magazine flag selects editing or storage behaviour.
- **B** Create a new issue without Tideline, customise one spread and save. Separately reopen the older magazine and check links, labels, numbering and history.
- **C** Remove the Magazine design and sample from the catalogue. Older files still use the compatibility reader and the saved issue retains its own choices.
- **D** C2 C5 C9 · Trace a wrong running label through the article, inherited setting and field result. Separate the Magazine design from the legacy reader.

### BM25 · Retire the general Book container

- **A** Check allowed dependencies and trace remaining names, aliases, mode switches and callbacks. Every exception identifies a compatibility or design owner and its test.
- **B** Build and exercise the shared publishing path with neither built-in design registered. Trace direct, desktop, CLI and recovery callers to their successors.
- **C** Introduce a forbidden dependency in a disposable fixture. The boundary check must identify it. A reader with a historical name must still pass.
- **D** C1 C2 C3 C4 C5 C6 C7 C8 C9 · Follow the remaining indirect calls and imports. Show that an injected cycle, a second authority and a bridge with no remaining purpose are each detectable.

### BM26 · Prove independence end to end

- **A** On one verified build, compare the full inventory with the final ownership register. Require a tested disposition for every caller, duplicate and retained bridge.
- **B** Create, edit, save, recover, reopen, proof and export the poster, mixed publication, book and issue. Reopen the archived magazine and compare against BM02.
- **C** Repeat interrupted Save, conflict, cancellation, Undo and Redo on the same build. Any lost work, forced built-in dependency or unresolved required recovery blocks completion.
- **D** C1 C2 C3 C4 C5 C6 C7 C8 C9 · Give the independent reviewer a symptom from the joint workflow. Use the register to find the responsible function, contract, reproducer and first divergence. Trace back to every affected caller.
