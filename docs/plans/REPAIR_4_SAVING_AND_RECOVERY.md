# Repair 4 · Saving and recovery

**Draft 4 for independent review** · Main `48e827182e92e74628a7e1024b5d2003d90b4eee`
· Investigation specification and acceptance plan. No implementation authority.

## What has to happen first

Run **4A before changing the shared publication and save paths**. Keep the
existing behaviour as a comparison and agree what evidence permits another
Save. Continue with the separate page, insert and resize changes in order.
Prove the relevant 4B checks with each one. Bring forward a small, separately
reviewed fix wherever evidence shows a risk of lost work, a false “Saved”,
a duplicated edit or a blocked recovery. Stop that route until it is safe.
There is no reason for every page change to wait for every Windows test.

Suppose you insert a table across three pages, then Undo. The issue looks
just as it did at breakfast. Its Redo now contains three pages of work.
If Save fails, Verity must keep that Redo, tell you what reached disk and
let you save your work without another Undo or another insertion. Seeing
the same pages again proves very little about the history.

| Stage | Work and evidence | When it matters |
|---|---|---|
| 4A · Establish the baseline | Trace all entry points through the actual writer, preserve disposable fixtures, record controls, then introduce the test facilities below and exercise the old paths. Fix the meaning of each outcome below before extracting shared functions. | Before touching shared code. Prove the controls still agree before any behaviour change. Isolated preparation can proceed. |
| 4B · Protect desktop work | Require R4.01–06 and .10–12 on existing routes before accepting any of Repairs 1–3, with explicit limits for .06 and .11. Run .07 with Repair 1, .08 with Repair 2 and .09 with Repair 3. Separate the session guard, evidence returned by storage and desktop messages into reviewable changes if needed. | Use separate results for the common checks and each joint case. Prove the guard before routing a new pending state through Save, Close or Open. |
| 4C · Identify the revision | R4.13–15 on general Record and Door. Compare desktop separately. | Before using those results for consent, repair, proof or publication. Move earlier if a shared caller actually depends on them. |
| 4D · Check platform promises | R4.16–18, independently for each whole-file writer. | Before relying on those Windows guarantees. Any reproduced unsafe replacement or false success blocks that path immediately. |

For every applicable common or joint safety check, require an observed pass
or a separately authorised fix in place with a passing rerun. A reproduced
gap blocks acceptance. The only exception requires John's recorded decision
to keep that route disabled with a demonstrated safe exit preserving all
work. Record this as a restriction, never a pass. Without that decision
the affected repair stays blocked. Future delayed results and the unchosen
replacement policy are outside current acceptance. Their common safety
checks still apply.

### Establish a comparison before changing behaviour

Check the source revision and the planning file hashes in the accompanying
review. Record any drift before using results. First run unmodified controls.
For faults that cannot yet be triggered, make the first **implementation**
step a separately reviewed test-only way to fail the real file operations
inside RecordSession (mirror, primary and reinspection) and desktop save_copy
(temporary file, installation and cleanup). Use real disposable files.
Prove byte-identical deterministic controls, unchanged history, messages
and call order with faults disabled. Fix generated identities in fixtures
and account separately for temporary names. Only then record the injected
old-path baseline. Use a non-default Record feature enabled only in a dedicated desktop
test invocation, with per-attempt fault controls. A dependency does not
inherit the desktop test configuration. Use local test configuration for
desktop-only faults. Check the resolved release features and compiled
shipping targets to prove the hooks are absent. These changes require
separate implementation authorisation. Until then limit 4A to tracing and unmodified controls.
Do not substitute an invented successful recovery for a missing caller.

### Connections to the earlier plans

* [Repair 1](REPAIR_1_PAGE_COMMANDS.md) R1.18 needs R4.01–07. Preserve typed
  work, the accepted blank page and its position even if the visit failed.
  The retry must never run Add or a visit to settle storage.
* [Repair 2](REPAIR_2_TECHNICAL_INSERTS.md) R2.17 and [joint case S.05](REPAIRS_1_TO_3_SHARED_CONTRACT.md)
  also need R4.08. Keep the complete insert and both directions of history.
  Use the agreed ordinary multi-page example. TD70 and R2.16 remain deferred.
* [Repair 3](REPAIR_3_RESIZE_CANCELLATION.md) R3.12, .13 and .17 need R4.01,
  .02 and .09 before a save is possible, then the same storage checks after
  restoration or successful sync. A permanently unsynchronised edit needs
  its own safe recovery decision. A disk retry cannot make it serialisable.
* Apply R4.10–12 to every path that offers a copy, migration or rescue.
  Retain all original cases and variants. These connections add evidence,
  without changing the reviewed plans or settling the 40 proposals.

## What the source establishes

| Boundary | Current evidence and question to investigate |
|---|---|
| Editor to Book | [publish_reviewed](../../desktop/src/book/saving.rs#L10) can synchronise typing, flow, capture artwork, paginate and synchronise again. [Visit](../../desktop/src/book/scroll.rs#L333) can publish. Trace TD69. [Close](../../desktop/src/book/saving.rs#L160) publishes before checking dirty. [Open](../../desktop/src/book/dialogs.rs#L49) calls Close. The checks inside write alone cannot protect pending work. |
| Book to desktop journal | [write_mode and magazine_parts](../../desktop/src/book/saving.rs#L49) assemble the full inventory. [append_journal](../../desktop/src/book/saving.rs#L118) updates the disk hash, byte count and current saved pages on success. An error can leave a cached writer. [Opening](../../desktop/src/book/opening.rs#L23) also establishes a baseline. An initial clean template need not have an existing file. |
| Desktop journal to disk | [RecordSession](../../crates/record/src/publication_session.rs#L143) checks the opened digest. Replacement accounts for omitted parts. A no-change operation can return zero. After mirroring the old primary to .bak it closes the writer for the attempted append and re-enables it on success. A failure in between can therefore strand ordinary retry even before a primary byte changes. Reproduce through Book. |
| Recovery evidence | [Backup resumption and recovery](../../crates/record/src/publication_session/recovery.rs#L12) have strict evidence requirements. [Combined journal helpers](../../desktop/src/book/native/combined.rs#L5) include test-only wiring. Demonstrate a production caller before claiming coverage. Bytes added on the last save are not the verified total length. |
| Copies | [Desktop recovery](../../desktop/src/book/recovery.rs#L15) distinguishes a new recovery name from ordinary Save As and legacy replacement. Compare with [general Record staging](../../crates/record/src/write/staging.rs#L57). They have different installation and cleanup rules. |
| General Record and Door | [Append admission](../../crates/record/src/append.rs#L161), [recovery observations](../../crates/record/src/append_types.rs#L223) and [partial replay](../../crates/door/tests/cases.rs#L83) supply useful controls. Passing those tests alone says nothing about desktop magazine retry. |

Preserve [Record Wri 3–7](../briefs/RECORD_BRIEF.md#L1500) on their governed
routes. Apply the same evidential standard to the proposed desktop outcomes
below. Record any scope conflict for a ruling. C17 and C18 in the coordination
review are proposals. Contracts 1, 7, 8 and 9 are provisional design guidance.
Keep existing file grammar and compatibility. This work requires no new receipts
on disk, automatic saving, history migration, Witness Diary implementation,
asset policy, cold-page eviction or change to contextual Undo. The saved
command history and the evidence about an attempted write answer different
questions. A diagnostic or future diary entry cannot establish file contents.

## Proposed handoff

1. **Session and editor** check for unfinished input, a gesture, restoration
   or pending synchronisation before any implicit publication, navigation,
   replacement of the session or write. Preserve the owner's allowed recovery
   actions. Let ordinary pending typing settle once. Distinguish failure to
   settle, an accepted edit awaiting synchronisation and a display-only failure.
   None authorises replay. An explicit ordinary discard stays a separate choice.
2. **Book** supplies one stable, complete accepted revision and the expected
   destination and predecessor. Include document identity, Dockets, pages,
   stories, links, native assets, selection where stored, history in both
   directions, feature requirements, opaque optional bytes and deliberate
   removals. Capture the expected full revision, including unchanged parts. A repeated
   publish is safe only if demonstrably idempotent. Count it. An edit since
   the failure needs a new capture and attempt after resolving the predecessor.
   A synchronous comparison is enough today. Do not force every page into a
   view or treat unknown or unloaded content as deleted.
3. **Storage** checks ownership, identity and expected base at the point of
   writing. Return facts about primary, backup and temporary file separately.
   Record the failed step, last verified point, visible revision, completion
   of required finish steps, remaining uncertainty and whether this writer can
   continue. Distinguish observations made now from prior evidence. Reopen
   and verify under fresh ownership after an uncertain result. Retire the
   suspect writer first. Refuse stale or changed files, including equal-length
   replacements. Never decide from an error string or page count.
4. **Book and the interface** compare the observed result with the exact attempt.
   Advance the saved baseline only for that verified destination and revision.
   Keep subsequent edits and history dirty. An old result cannot change a
   different open session. Show the last verified revision, what remains in
   memory, any uncertain edits, assets or history, and a safe next action.
   Warn after a known failed write even if recovery verifies everything.
   Consent to repair damage is separate from acknowledgement of a warning.

| Evidence after an attempt | Allowed response |
|---|---|
| No write, verified unchanged base with no uncertain finish, or confirmed durable rollback | Preserve unsaved work. Once the cause is resolved, recheck base and backup and retry storage only. A torn backup blocks ordinary append. |
| Exact intended revision and history verified, all required finishes established | Confirm that revision once, including a verified no-op. No duplicate append. If the live revision advanced, only the older one is saved. |
| Intended contents visible but a required finish is unproved | Say the copy is visible and its safety is uncertain. Keep work unsaved, stop writes there and offer recovery. Reading the bytes again cannot certify a failed finish. |
| Wrong file, partial tail, unreadable storage, conflicting evidence or missing trusted reference | Preserve both generations and live work. Report what is known. No blind retry, guessed truncation, relabelling an earlier version as current or forced reload. |

For either unresolved disk outcome, offer a **fresh verified copy** when
the live revision is complete and synchronised. Preserve the originals.
Only after verifying the new destination and required finishes may the
session adopt it and clear the matching dirty state. If verification fails,
keep the session and work available. Never manufacture an omitted part.
A recovered prefix must remain clearly identified as such.

## Acceptance plan

Use isolated temporary directories, old compatible fixtures and a new
two-Docket issue. Include an untouched story, a linked continuation, original
art, undoable and redoable work and opaque optional data. Preserve reference
bytes before each trial. Run each fault in isolation beside a successful
control. Observe the real caller and a fresh independent reader. At every
stop compare live state, history cursors, pending work, both dirty flags,
file association, writer usability, primary and sibling bytes, complete part
inventory and the exact message and enabled choices. Count commands and
writes separately. Verify the next permitted action, another save and a
fresh reopen including Undo and Redo. Where reopening fails, record refusal
and the surviving recovery route. Use a controlled delayed result to test
ordering without introducing background saves.

Run R4.01–12 on Windows. Record expected and observed results per
platform. For portable Record checks also exercise Unix where available.
[Name checks](../../crates/record/src/publication_session/links.rs#L20)
differ. Windows can prevent a replacement while open. Unix can detect a
different file at the same path. Accept prevention or verified refusal,
never a write to the wrong file. For .05, .10 and .11 try hard links,
symbolic links, junctions, case variants, short 8.3 names, trailing dots
and spaces, and alternate stream suffixes. Refuse ambiguous destinations.
Record unavailable aliases and filesystem limitations separately.

### Desktop journal and shared commands

| ID | Trial and required evidence |
|---|---|
| R4.01 | A clean template has no file until first installation. Score the supported legacy case through verified conversion to a free name under .11, allowed by both options. In-place conversion is observation only pending a ruling. Compare its stored and opened projection even if marked clean. A current journal appends. For each, type, save, reopen, save unchanged as a journal and save a second edit. Verify identity and complete inventory each time, exact prior generation in the backup after changed appends, no phantom change or extra journal entry on no-op. Never report a refused save as “Already saved”. |
| R4.02 | Try Save, Save As, window Close and Open with unfinished Docket input, an active drag and ordinary unsynchronised typing separately. Exercise Cancel, a failed save on Close and a failed Open after either saving or choosing discard. A failed load must leave the old session usable with accurate saved status. Trace export and system shutdown separately. Test any implicit publish and check that export cannot silently present stale pages as current. Guard before implicit publication, preserve pending work and the active session on refusal. Ordinary typing settles once. Explicit normal discard still works. |
| R4.03 | Refuse backup creation, interrupt its initial copy and interrupt extension of an existing ancestor separately. Also try unrelated, ahead and torn backups. Also start a fresh writer with a complete backup identical to the verified primary. With exclusive ownership and valid names, accept that prefix with zero bytes to extend, then append the change exactly once to the primary. For all backup failures the primary stays intact. Retry only after verifying the exact base and safe backup. Resume only with proven ownership and exact prefix including the empty case. Otherwise preserve both and test rescue to a fresh name. |
| R4.04 | After successful mirroring fail the single-name check (including the Windows link query) with zero primary bytes changed and backup equal to primary. Include an unavailable Windows link utility and a volume that cannot answer the query. Identify whether refusal first occurs before or after mirroring. Restore verified names and use the fresh writer control in .03. Independently fail the primary before writing, partway through, during finish and during readback. Try Save again through Book. Verify the cached closed writer is never reused, the warning and action match the evidence table, and no second command or duplicate bytes appear. Include independent failure to reopen. |
| R4.05 | Supply unchanged prior, confirmed rollback where supported (expected inapplicable on desktop), exact complete attempt with finish evidence, identical pages with missing history, complete bytes without finish evidence, foreign replacement of equal length, unexpected growth and unknown tail. Use separate controls for a changed path and a stale handle. Only the matching verified outcome can clear work. Changed length stops additions in that opening. |
| R4.06 | Current saves are synchronous. Mark delayed delivery inapplicable in 4A and check immediate matching. At the result boundary compare session, path, predecessor, captured revision and attempt identity. Simulate a delayed result before enabling deferred confirmation, then change text, change only Redo, switch publication or save a newer revision first. A stale result cannot clear newer work, move the baseline backwards or redirect a session. A subsequent save starts from the verified actual predecessor. |
| R4.07 | Repeat R1.18 after typing on page 4 creates a continuation. Add immediately after page 4 before that continuation. Fail the visit separately. Exercise all disk outcomes. Verify one blank page, intact chain and earlier typing, one Add in history and working Undo and Redo. |
| R4.08 | Repeat R2.17 and S.05 with failures after Apply, Undo and Redo in separate runs. Include saved-looking pages with changed Redo. Verify exact grouped pages, IDs, assets and cursor positions after recovery and reopen. Neither settlement nor retry repeats an action. |
| R4.09 | Repeat R3.12, .13 and .17 including stale adoption, permanent failures and the retained original frame. Also try Open. No implicit publish, discard, export or disk rescue of an unresolved stage. John authorised explicit recovery into separate complete publications. Compare layouts and independently verify every copy before leaving. Keep the source untouched. After successful recovery save and reopen the correct pre-drag or committed state and test the next Undo. Permanent failure with no safe exit remains blocked. |

### Copies and compatibility

| ID | Trial and required evidence |
|---|---|
| R4.10 | Open a backup and try the original, backup names including case and aliases, occupied targets, a free target with a .bak sibling and a genuinely fresh name. Only a safe new name succeeds. Fail cleanup after linking. Report the created copy and leftover, prevent append through shared names, preserve both sources and retry elsewhere. |
| R4.11 | For ordinary desktop Save As and legacy conversion test both policies below. Run changed legacy bytes, occupied destination, failed preservation, changed occupant between check and installation, late backup sibling and successful installation. Check unchanged sources on refusal and exact retained generations on success. Account for any preserved .previous-*.bak remaining after refused installation. |
| R4.12 | Rescue complete live work from an uncertain original. Fail temporary creation, writing, finishing, verification and installation separately. No false path switch. Then succeed under a new name, reopen and compare unknown optional parts byte for byte, required features, deliberate removals, inactive story histories and original art. Reject unsupported required content safely. |

**R4.11 · John requested both alternatives be tested and left policy open.**
First characterise the current desktop route on disposable fixtures. Compare
two candidate behaviours separately in isolated trials.

* **New name only.** Refuse every occupied destination, including conversion
  in place. Install exclusively at a free name and keep the original intact.
* **Explicit replacement.** Require a deliberate choice tied to the verified
  occupant, preserve and verify its exact bytes separately, and replace only
  if that same occupant is still protected through installation. Otherwise
  refuse and offer a new name. Test refusal and cancellation as well as success.

Both refuse changed sources, unexpected occupants and backup conflicts.
General Record Wri 3 and fresh recovery always require a free name. If Wri 3
governs the desktop replacement in question, the second alternative would
need an explicit amendment. Do not infer one. Evidence on the common safety
checks and a verified fresh route can clear unrelated cases. Withhold acceptance of a desktop replacement policy until John rules.
Existing replacement remains live and unchanged while unrelated work
proceeds. This plan does not disable it. A reproduced loss, wrong-file
replacement or other safety failure on that live route still triggers the
stop rule above. Disabling it would need John's recorded restriction and
a demonstrated safe exit. Never score either option as selected in advance.

### General Record, Door and Windows

| ID | Trial and required evidence |
|---|---|
| R4.13 | [TD03, writer evidence](../TECH_DEBT.md#record-writer-interface-and-evidence) and [TD07, numbering](../TECH_DEBT.md#record-number-and-predecessor-after-the-first-title-save). **13a** Every append checks the expected revision under lock. A reviewed request with a basis also checks project and report. Vary each bound input independently and require stale refusal. Without a basis, record actual results for changed project or report at the same revision and refer wider binding to TD03. Do not infer refusal or expand authority. **13b** Include same-size replacement, unchanged damage, competing writer, failed rollback and failed reinspection. Preserve the last checked state as prior evidence only when current inspection fails. **13c** For this regression the TD07 verified register row supersedes its historical open note only for the tested grouped route. Repeat reviewed grouped titles through [records 3, 4 and 5](../../crates/door/tests/cases/confirmation.rs#L162). Reopen and check head, predecessor, applied state and verified end. A second confirmation of a stale review refuses without writing. The [title-only trial](../../crates/door/tests/cases/trial.rs#L109) still requires a starting file for another title. **13d** Force prior visible, attempt visible, unverified tail, no observation and failed inspection. Distinguish actor registration alone from an applied edit. Verify warnings, consent and safe next actions without replay. See .16 for whole-file publication observations. |
| R4.14 | TD05. Keep X0, X1 and X4 together. Test wrong prior title alone (misfit, author word needed), fitting change with reserved field (unsupported alone, no consent) and both together. Record findings, consent, last applied state and unchanged bytes. Unsupported history stays read-only. Proposed mixed rule below requires a ruling. |
| R4.15 | TD06. Test supplied input and actor roll examples Y1 and Y2, complete replay and separate damage. Compare joined record 3 with applied record 2 even with empty findings. Complete-only requests refuse incomplete replay. Explicit partial views name the applied point and first unapplied record, preserve damage warnings and cannot silently proof or export as current. Check desktop torn journal refusal separately. |
| R4.16 | TD08. Interrupt before and after file finish, installation and folder finish where supported. Record actual ordering, remaining names and exact bytes. General whole-file creation refuses occupied targets. Distinguish unsupported folder finish, actual failure and verified completion on each tested Windows volume. Check Recovery::Publication for verified, different and unreadable targets after a failed finish. None proves durability. Record unsupported folder confirmation on non-Linux Unix separately. No power-loss promise from a readable file. |
| R4.17 | TD09. Simulate a proven name collision, access denied with no proven collision, missing name, invalid path or drive, a scanner holding the temporary name during creation and a delayed deletion after installation. Retry only a proven collision with a fresh name. Never remove a stranger's file. Denied lookup after installation alone means possible leftover on general Record. If target and finishes verify, report that separately without implying uncertain publication. A missing file differs from a missing directory or drive. Cross these cases with a failed folder finish. Check desktop hard links independently. |
| R4.18 | Repeat the two scanner timings with a real scanner on disposable files and document system, volume, observed errors and repeatability. Confirm actual platform support for the finish step. Separate simulated faults from observed races. Missing reproduction or unsupported guarantees remain explicit limitations. |

For TD05 I recommend reporting both facts when known fields independently
prove a mismatch, retaining the request for the author's word on that
mismatch. Never guess unknown semantics or allow consent to bypass unsupported
history. Preserve earlier structural checks. Record the present result first
and obtain a ruling on precedence before changing behaviour. For TD06 require
a visible applied revision at the point of use. Decide separately whether
Record should also issue a warning for unsupported history alone.

## What closes the investigation

Deliver a route and ownership map, reproducible fixture and fault list,
before/after evidence per case, publisher-facing messages, and a decision
list for any missing safe exit, consent, replacement or platform guarantee.
Record observed pass, reproduced gap, blocked or inapplicable with a reason
per route and variant. Identify the affected earlier case and smallest
separately reviewable remedy for each gap. Rerun that case and its neighbours
before closing a defect. Record unimplemented UI paths explicitly.
An investigation can document an open issue. A blocked safety check cannot
count as a passing repair. Keep TD10 performance work separate.
