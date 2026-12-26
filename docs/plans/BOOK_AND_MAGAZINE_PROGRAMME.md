# Verity publishing architecture · Book and Magazine

[Serial tracker](BOOK_AND_MAGAZINE_TRACKER.md) · [Search by file or decision](book-magazine/index.html) · [Planned tests](BOOK_AND_MAGAZINE_TESTS.md)

**Serial programme.** The [tracker](BOOK_AND_MAGAZINE_TRACKER.md) records the authorised scope and results. Proposed boundaries remain subject to tests and independent approval. This plan alone authorises no product change, deletion, conversion or release.

## Organise the publishing system by responsibility

The programme has two outcomes. Shared publishing behaviour has a clear home, with a readable route from a publisher's action to the rule, state change and test. Book, Magazine and custom designs use those same services. Apply the first outcome to every function on those routes, including shared libraries, recovery, output and platform code. A function already in the right place can stay there. Record unrelated issues for their own programme.

### How to group and layer the work

Group code by the publishing decision it serves. Within that subject, separate the rule, the operation that applies it and the outside effects where they change independently. Keep the main operation readable in execution order. Use the following questions when placing a function.

| Question | Responsibility | Boundary to check |
|---|---|---|
| What is true of this publication? | Document owns authored facts and stable identities. The publication session identifies the accepted revision. | A view, a saved snapshot and a layout cache each have a distinct purpose. None can silently replace accepted work. |
| Which rule applies? | The relevant owner decides from the smallest sufficient facts. Examples include format inheritance, page eligibility, measurement and replay checks. | Give the rule a descriptive name, explicit inputs and a result that explains refusal. Exercise it independently of windows, prompts and display strings. |
| What changes together? | The command coordinates preparation, validation and acceptance. The history owner records the consequences with their cause. | Show the acceptance point, rollback and remaining work together. Keep tightly coupled checks close enough to read as one operation. |
| What crosses an outside boundary? | The appropriate adapter obtains input, invokes a renderer or performs file and operating system work. | Pass the result and its evidence back to the owner. A file chooser cannot certify a saved revision. |
| What does the publisher see? | A view presents state and turns actions into requests. The application connects the parts. | Shortcut, toolbar and search routes reach the same decision. A change of label or view cannot grant permission. |

These are responsibilities within the existing [dependency rules](../BUILD_GUIDE.md#9-the-parts-and-what-each-may-use). They do not prescribe five new folders or a chain of forwarding calls. Trace **who calls whom** separately from **which modules may depend on which**. Keep dependencies pointing toward the rule and its data. Where an operation needs an outside service, use the existing narrow interface and supply the implementation at assembly. Check callbacks and indirect dependencies for cycles.

Compare the current home with the proposed one using a concrete change. For example, changing a folio convention should touch the design or its resolver and tests. Changing how a panel shows its origin should stay in the panel. Prefer the arrangement that keeps one decision together, gives it a small public surface and lets a reader find its callers and failure paths. Explain any extra indirection, shared abstraction or public dependency by the problem it solves. Reject duplicate decisions, vague utility collections and a new central object with the old mixed powers.

### How to trace a decision

At BM01 reconcile the [living maps](../BUILD_GUIDE.md#22-living-maps) with the actual tree, including new repair files. Use generated facts for files, symbols and dependencies wherever available. Identify missing coverage explicitly. Keep one entry per consequential decision in the ownership register and link to the maps and tests. Group private helpers under their decision. Trace a helper separately when it changes state, grants permission or crosses a boundary of its own.

| Record once per decision | What a maintainer should be able to find |
|---|---|
| Identity and purpose | Stable decision reference, applicable provisional contract, publisher action and the rule in one sentence. Keep the reference when the implementation moves. |
| Owner and callers | Current and proposed module and symbol, all entry points, permitted dependencies, state each may change and any temporary bridge with its removal condition. |
| Contract | Required facts and revision, result, acceptance point, side effects, refusal, preserved work, retry owner and history consequences. Mark genuinely inapplicable items. |
| Debugging and evidence | Observable symptom, smallest reproducer, first useful inspection point, named passing control and failure test, implementing slice, review and any open limit. |

Update the entry with each move. Use the same reference in the source map, tests and review where supported. Check in both directions, from a failing test to its owner and from the owner to its callers and affected tests. A stale symbol, missing caller or duplicate authority requires correction. For diagnostics, prefer existing structured results and test observations. Any new failure detail should distinguish the operation, stage, relevant identity, accepted effects and safe next action without exposing manuscript content or introducing a permanent activity log.

### Worked example · a blank page appears twice

Start with the publisher's report that retrying a visit added a second blank. Under C1 and C7, the page command owns one addition and navigation owns the later visit. Check the page identity and history immediately after [stage_page](../../desktop/src/book/pages/trial.rs) and before [finish_page](../../desktop/src/book/pages/follow_up.rs). Then follow the captured request into `follow_up`. A successful visit must leave the accepted page and its single history entry intact and retire the stale offer.

If two additions exist before the retry, investigate acceptance and history. If the second appears only on retry, examine the visit handler and the route that dispatched it. If one identity appears twice on screen, compare reading order with the view. Start with [visit15_retry](../../desktop/src/book/regression/page_baseline/visits.rs) and [joint23_issue](../../desktop/src/book/regression/page_baseline/acceptance/trial/preparation/workflow.rs). This is a diagnostic exercise using the repaired behaviour.

## What a publisher should be able to do

Design a one-page poster with one photograph, save it, recover it after an interrupted save and produce the correct page without a story. Start a book with chapter openers or a magazine with running labels through the same format system. Change the folio on one spread, change the publication default and see which value won. Reset just that folio. Reopen on a machine without the originating design in its catalogue. An older magazine must retain its original design, text, links and history.

**The direction of use matters.** Book, Magazine and the publisher's own designs supply data to one format resolver. Commands consume its resolved facts. The engine can operate without either built-in design. The desktop chooses designs, collects intent and shows outcomes. The name of a design, the presence of a sample and the name of a file reader confer no editing powers.

## Who decides what

| Responsibility | One authority | What the old caller gives up |
|---|---|---|
| Publication | Document holds durable content, identities, relationships and authored choices. One session coordinates the accepted revision and live bindings. | Book gives up its general container. Views and cached rows cannot become another copy of the truth. |
| Design | The format resolver reports an effective value and its origin per property. A design supplies defaults. The publisher can override and reset a property. | Book and Magazine give up special construction paths. No generic rule branches on a design name or a renamed magazine flag. |
| Editing and commands | Existing editing rules settle earlier work. Each command owns its own candidate, checks and acceptance. History associates consequences with their cause. | Panels, messages and menus give up permission checks of their own. A retry cannot silently repeat a command. |
| Composition | Measurement, page protection and destination resolution consume explicit geometry, content, order and choices. | A continuation recipe cannot authorise deletion. A chapter heading cannot dictate storage order. |
| Assets and technical content | Asset owners retain originals and relationships. Object and insert commands validate their own changes. | Dialogs and scripts give up final placement and history decisions. |
| Persistence | Record and its compatibility readers preserve representation. Storage verifies the saved revision and owns interrupted writes. Windows owns protected installation. | A chooser, activity message or design cannot declare a save complete. Keep the existing public magazine API and Door callers. |
| Presentation and output | Each view owns focus, selection and scale. Proof and export consume a verified edition and revision. | A screen view cannot define trim, reading order, proof approval or the publication's current revision. |

Apply the [architecture decisions](REPAIR_ARCHITECTURE.md), [parts rules](../BUILD_GUIDE.md#9-the-parts-and-what-each-may-use) and [file standard](../CODE_STANDARD.md#7-files-and-modules). Prefer a focused file for a responsibility and keep a coherent operation together. Use existing owners where possible. Keep publishing rules callable with plain facts, without an application, controls or messages. Separate platform effects. Never resolve a move by exposing Book's fields, cloning the whole publication or transferring the same assortment of decisions to a new catch-all type.

## Sequence and limits

1. **BM01–03.** Capture current behaviour, old files and callers. Keep Tideline available by explicit request. Check the current fallback on a mistyped path before changing it.
2. **BM04–08.** Separate the publication, views, editing, history and storage. Carry current behaviours across one boundary at a time. Keep small forwards while callers move.
3. **BM09–14.** Prove the common format rules first on plain custom data. Preserve choices on disk before relying on them for new work. Separate legacy limits from general opening. Pass recipes and writing facts to existing commands.
4. **BM15–21.** Move the remaining shared decisions out of Book and out of Magazine modes. Check composition, references, objects, assets, inserts, all desktop routes and output separately.
5. **BM22–24.** Build and reuse the publisher's own design first. Bring Book and Magazine through the identical public route, one independent review each. Compare equivalent properties across differently named designs.
6. **BM25–26.** Retire general ownership only after the last caller has moved. Prove independent operation and compatibility together on the final build. Record outstanding limitations even when unrelated to this programme.

These are review scopes. Split an oversized move into consecutive, separately tested and approved parts before coding. Keep the parent open through the final integration check. Preserve stable IDs, append letter suffixes to parts in the evidence and stop on any withheld part. Separate behaviour changes from moves. A boundary already in place needs current proof and can stay where it is.

## Relationship to repairs

Plan to follow the [repair work](REPAIR_TRACKER.md). No automatic handoff in either direction. At start, check actual statuses, approved inputs, outstanding decisions and local drift. Preserve uncommitted work. Reuse earlier evidence only for the scope it proves.

- **Repairs 22 and 23.** Preserve the approved [resize recovery](../reviews/REPAIR_22_RECOVERY.md) and [joint workflow](../reviews/REPAIR_23_JOINT.md). Carry the cancellation, competing-copy, visit, replay, saving and proof comparisons into affected slices.
- **Repairs 24 and 25.** [Revision and replay](../reviews/REPAIR_24_REVISION_AND_REPLAY.md) and [Windows writers](../reviews/REPAIR_25_WINDOWS_WRITERS.md) concluded as investigations. Retain the [copy confirmation warning](../reviews/REPAIR_07_COPY_CONFIRMATION.md), unresolved durability, consent, replay and junction questions, and unverified scanner timing. Preserve the restrictions on replacing whole files.
- **Repair 26, TD70.** Retain [approved table placement](../reviews/REPAIR_26_TABLE_PLACEMENT.md), including automatic contents growth, explicit gaps, locked choices and legacy order. Keep wider defaults and general locks separate.
- Keep the [nine provisional contracts](../TECH_DEBT.md#what-the-nine-provisional-contracts-cover) and [grouped proposals](REPAIR_GROUPS.md) at their own status. No general file migration, new journal, Witness Diary, plugin system, replacement renderer or new physical interpretation of old counts is authorised. Bring unresolved design, compatibility or loss decisions to John with a concrete publication and consequences. Preserve originals.

## Evidence and independent approval

**Every slice follows the same order, including baseline and final verification.**

1. Record John's scope, the last approved input manifest, current working inputs including untracked files, separate build location and relevant repair checks. Verify drift against the exact archive before edits. Inventory each decision, old owner, all callers, successor, facts passed, failure effects and retained exceptions. Start from the [historical map](BOOK_AND_MAGAZINE_RESPONSIBILITIES.md) and [file index](BOOK_AND_MAGAZINE_FILES.md). Trace indirect calls, scripts, fixtures, library users and new files too.
2. Follow the [independent roles](../AGENT_ROSTER.md#2-rules-every-agent-obeys) with tests first. Have the case writer define examples from the brief before production changes. Keep case writing, implementation and review separate. Capture the named baseline for moves and verification. For a behaviour change, demonstrate the relevant failure first with a passing control. Compare affected archived paths before editing. Never manufacture a failure for a pure move.
3. Make only the authorised change. Record the focused and wider [test evidence](BOOK_AND_MAGAZINE_TESTS.md), exact commands, tool versions, failures, retries and remaining overlaps. Preserve a before and after archive, full diff including added files, input hashes, binary provenance and logs outside shipping in a sibling folder such as `verity-rebuild-worktrees/bm-01/`. Keep a separate folder for each slice.
4. Supply the brief, tests, actual diff and evidence to a fresh independent Claude review from the main tree. Pipe the saved request into `claude -p --no-session-persistence --tools Read --allowedTools Read --permission-mode dontAsk --add-dir "<absolute evidence directory>" --output-format json`. Retain the original reply and every recheck. A successful process exit or an approval of a plan, hold or earlier revision cannot close a slice.
5. For each blocker, add or strengthen the failing check first, correct the problem, rerun affected checks and seek a fresh verdict on final inputs. Hold if Claude is unavailable, cannot inspect the evidence, withholds approval or needs John's decision. Stop the sequence. Never skip to the next row.
6. Verify the reviewed digest again. Only after all checks and explicit approval, record Done, link the review, refresh both views of this tracker and check them. Keep review and status bookkeeping separate from the reviewed product inputs. If those inputs change before handoff, reopen the affected review and check dependencies. No staging or commits.

### Review request

> John wants Book and Magazine to use the same publishing system as an independent design. Review only [BM ID and scope] against [baseline] and [final manifest digest]. Inspect the diff, tests, logs, archived comparisons and affected callers yourself. Which decisions moved, which callers surrendered them and which still bypass them? Trace the slice’s D case from symptom to responsible function and test. Can you follow the normal and failure paths, and are the dependencies justified? Identify any split that hides the decision, duplicated authority or missing contract link. Could a failure lose work, misreport Save, alter an old issue or require a built-in design? Check the independent rule and real publishing route, refusal, retry, history and compatibility. Identify missing evidence and blockers with paths and a reproducer. Explicitly approve marking this slice Done on these exact inputs, or withhold approval and state why. Do not modify files.

### Review record

Link the affected decision entries and show the before and after dependency paths. Record the D case, the first point where results diverge and the test that exposes it. Explain what became easier to read or diagnose and any remaining detour. Use a dated review with scope and exclusions, predecessor, owner and caller changes, before and after manifests, test IDs mapped to names and results, archive and log locations, remaining risk, Claude request and reply locations, verbatim verdict, rechecks and final verification. Include these three lines with the actual ID, digest and outcome for a completed review.

```text
Slice: BMnn
Final inputs SHA-256: <64 hexadecimal digits>
Claude decision: Approved
```

## Exit standard

A maintainer can trace each shared decision to its owner, allowed dependencies, callers, tests and failure handling. Every old route has a recorded disposition and an exercised successor or a justified compatibility purpose. No general Book container or Magazine switch controls publication behaviour. The shared engine passes without either design. The publisher can use and change each design, and old work survives. The final independent review must cover the combined result. This closes only the programme. Alpha and release decisions remain separate.
