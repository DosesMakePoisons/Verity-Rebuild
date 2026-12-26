# Repair groups for the Verity desktop Alpha

[Master repair tracker](REPAIR_TRACKER.md) | [Interactive queue](repairs/index.html)

**Planning advice for John · Source `48e8271` · No implementation or proposal rulings**

Plan **page actions, technical inserts and pagination recovery together**. A page
added by hand and a page added to fit a long table both use the same page builder.
The table may need three pages and should have one Undo for the entire insertion.
Give both callers a way to prepare a page without deciding when to accept the edit.
Prove each caller independently, beginning with [Repair 1](REPAIR_1_PAGE_COMMANDS.md).
The [independent review](../reviews/REPAIR_1_PAGE_COMMANDS_REVIEW.md) covers
Repair 1 and its acceptance plan. The groupings below remain proposals.

The first two neighbouring repairs now have planning specifications for
[Repair 2, technical inserts](REPAIR_2_TECHNICAL_INSERTS.md) and
[Repair 3, resize cancellation](REPAIR_3_RESIZE_CANCELLATION.md). Read the
[shared functions and joint tests](REPAIRS_1_TO_3_SHARED_CONTRACT.md)
alongside the [review and remaining placement decision](../reviews/REPAIRS_2_AND_3_REVIEW.md).

[Repair 4, saving and recovery](REPAIR_4_SAVING_AND_RECOVERY.md) starts
with a baseline before changes to the shared paths. Check failed saves with
each affected repair. Investigate general Record replay and Windows file
installation separately. See the [planning review](../reviews/REPAIR_4_SAVING_AND_RECOVERY_REVIEW.md).

## Changes to plan together

Each of the 40 proposals has one primary group below. The groups describe where to
decide a rule once. Some work is to preserve or clarify an existing guarantee.
The shared files column includes inspected callers as well as the original anchors.
Desktop paths are relative to [desktop/src/book](../../desktop/src/book/) unless specified.

| Group | Primary proposals | Where the responsibilities meet | Boundary and publisher check |
|---|---|---|---|
| Page commands and contents recovery | C14 C15 C13 C17 C08 | `pages.rs`, `saving.rs`, `overflow.rs`, `art.rs`, `scroll.rs`, `interaction.rs` | Manual page actions have one acceptance point. Prove Add after typing and a failed visit. Only the parts of focus, pagination and synchronisation required by Repair 1 belong in the first change. |
| Inserts and pictures | C04 C05 C06 C07 | `insert.rs`, `insert/trial.rs`, `insert/typeset.rs`, `../book.rs`, `art.rs`, `pages.rs` | Prepare dialog results, rendering and assets before installation. Let one multi-page table or one photo replacement own its complete Undo. Test late failure with earlier typing intact. Keep both Windows dialogs separate. |
| Resize and continuation layout | C10 C09 | `native/gestures.rs`, `../editor/resize.rs`, `saving.rs` | Keep original hosts until Cancel succeeds. Try two cancellations after a failed restoration. Separately test the real width of a body page after a narrow opener. |
| Story identity, page storage and order | A01 A02 A13 A14 A21 | `native.rs`, `native/ownership.rs`, `pages.rs`, `art/movement.rs` and Document identity rules | Preserve spent numbers and separate page identity, physical slot, Docket, order and folio. Reopen after a move. Preserve old first-sheet order through an adapter. |
| Saving and replay | A15 A16 C18 | `saving.rs`, `opening.rs`, `native/combined.rs`, `native/combined/sequence.rs` | Confirm only the revision actually saved. Verify a failed save after Undo retries storage once. Keep temporary pairs distinct from durable replay. |
| Opening, focus and loading | A12 A17 A18 A19 C11 C12 | `opening.rs`, `native.rs`, `interaction.rs`, `native/stacks.rs`, `../paper.rs` | Identify the file, validate, choose a page, prepare the selected view, restore needed history. Start with an artwork-only cover. Later prove unloading cannot mix two stories' history. |
| Studio review and replay | C01 C02 C03 | `crates/studio/src/pagination/session.rs` | Retain private preview, checked acceptance and reversible replay as a reference. Test stale review, no-op and failed replay. Desktop navigation can fail after a successful edit. |
| Existing storage format | A05 A06 A07 A08 A09 A10 A11 | `crates/record/src/` including `digest.rs`, `types.rs`, `grammar.rs`, `wire.rs` | Verify old files before any structural change. Keep identity, field sizes, numerical bounds, actor codes and streaming choices distinct. Do not change the saved grammar here. |
| Edition delivery | C16 | `publication.rs`, `reading.rs` | Stage EPUB and XHTML for the same revision and range. Fail the second write. Neither partial publication nor overwrite is acceptable. Independent of the manual page transaction. |
| Other safeguards | A03 A04 A20 C19 | Door discovery, Numbers, `package.rs`, `verification.rs` | Four independent checks. Keep permissions, physical units and package compatibility intact. Check the gap exercise's Redo. No extension platform work. |

## Where to share work and where to stop

1. **Design the page builder with both callers in view.** [Manual creation](../../desktop/src/book/pages.rs#L172)
   and [insert growth](../../desktop/src/book/insert/trial.rs#L88) share `create_page`
   and `reset_order`. [Artwork replay](../../desktop/src/book/art.rs#L241) resets order too.
   A page builder can return prepared resources. Its caller owns the acceptance
   boundary. Preserve the three different recovery points. A failed manual Add
   leaves earlier work intact, a failed insert loses all its new parts together,
   and a failed replay leaves the original history cursor in place.
2. **Design retries and focus together.** [Visit](../../desktop/src/book/scroll.rs#L333)
   calls [publish](../../desktop/src/book/saving.rs#L10) after it changes the view.
   Trace the original edit before separating those jobs. Share the checked navigation
   operation with the later focus redesign. Do not change editor residency yet.
3. **Plan the next two bounded repairs now.** For resize cancellation (C10), keep both
   [editor](../../desktop/src/editor/resize.rs#L221) and [host](../../desktop/src/book/native/gestures.rs#L282)
   restoration state until success. For [failed inserts](../../desktop/src/book/insert/trial.rs#L5)
   (C06), try failure after page two, asset placement and grouping, then retry. Preserve
   model input and prior work. Run these as distinct changes with their own evidence.
   Keep the geometry fix C09 for the format phase. C16 can proceed independently.
4. **Separate the order and identity translation before opening changes.** Isolate
   A13, A14, A19 and A21 without changing old file meanings. Keep C18's current
   baseline rule. Require revision matching before any deferred save. Test replay
   refusal with A15 and A16 before changing which stories remain loaded.
5. **Resolve missing design work before enabling eviction.** The shortlist does not
   assign genuine cross-Docket story ownership, cold dependency coverage, unified
   history, storage of alternative branches or witness evidence. Review these
   separately. The [current save loop](../../desktop/src/book/native.rs#L307) treats
   an empty editor slot as the active story. Require distinct active, resident and
   unloaded states and verify untouched history after saving before unloading anything.
   Instrument early. Use synthetic documents only for a measured oversized active document.

The deferred work on extensions remains outside this plan. A shared source file alone
is weak evidence for merging repairs. For example, the export and the gap exercise
both reach `main.rs` but do not share an acceptance decision.

## Neighbouring repairs to scope before editing shared files

These planning boundaries leave Repair 1 unchanged. Repair 4 covers saving separately.
Agree the caller's responsibilities before extracting any shared operation. Keep
each change independently reversible and check the other callers before and after it.

| Candidate | Prepare together | Prove independently | Defer |
|---|---|---|---|
| Multi-page insert (C06 with C05, C07, C15) | Give the [insert caller](../../desktop/src/book/insert.rs#L199) the same page preparation and explicit pagination outcome as manual Add. Render and validate all parts first. | Fail the second new page, the last picture and final grouping in turn. Preserve submitted values, earlier typing and both history directions. Retry once. One Undo removes all new parts and pages. A manual Add still has its own single step. | New insert types, changing the two dialog protocols or redesigning the typesetter. |
| Resize cancellation (C10 with C09, C17) | Identify who holds the original frame plan, selection, hosts and slots while a trial is visible. Keep each available until restoration succeeds. | Drag to create a provisional continuation. Fail reconstruction and adoption separately. Cancel again. No growth survives, the selection returns and Undo still addresses the prior real edit. Check an unchanged drag and a successful resize. | Changing continuation dimensions or touching the publication format during this fix. |
| Accepted edits and saving (remaining C17, C13, C18) | Name the accepted revision, changed objects, history changes and diagnostic. Use the same outcome for ordinary typing, Add, replay and insertion. Confirm disk state separately. | Fail final synchronisation after growth, retry unchanged contents inputs and fail save after Undo. A retry never repeats the edit. Before deferred writes, prove an older save confirmation cannot mark newer work saved. | Storage migration, continuous saving, recovery-note encoding and alternative-history representation. |

The first shared design question is who may install a prepared page. The manual
page command owns one Add. The insert command owns all pages needed for that one
insert. A cancelled gesture owns none. History replay restores the recorded action
without starting a fresh one. Build a shared helper only for the parts that actually
have the same inputs, effects and failure guarantee.

## Which proposals cite exactly the same files?

Counting both primary blocks and supporting references, only two pairs have
identical complete file lists. Neither pair calls for a rewrite.

| Pair | Every cited file | Shared work |
|---|---|---|
| A15 and A16 | `desktop/src/book/native/combined.rs` and `desktop/src/book/native/combined/sequence.rs` | Check that restoring a linked edit gives the same publication and history. Document the distinction between temporary paired actions and stored history in the same pass. |
| C02 and C03 | `crates/studio/src/pagination/session.rs` and `crates/studio/tests/cases/pagination.rs` | Trace acceptance, Undo and Redo together. Retain the existing checks and use them as a reference for desktop commands. |

Six more pairs share two files each but reach other files too. The first three
explain why the opening work needs one design even if it lands in stages.

| Pair | Two shared files | What to consider together |
|---|---|---|
| A12 and A17 | `opening.rs`, `pages.rs` | Which editor opens on a publication whose first page has no text? |
| A12 and A18 | `opening.rs`, `native.rs` | Which stories have editors, and which only have stored history? |
| A12 and C08 | `opening.rs`, `interaction.rs` | Can a view take ownership of a prepared editor without losing the previous one on failure? |
| A13 and A14 | `native.rs`, `native/ownership.rs` | How do stable story and page identities survive a change of position? |
| A05 and A06 | Record `digest.rs`, `wire.rs` | Which stored fingerprint and asset boundaries must remain readable? |
| A09 and A10 | Record `types.rs`, `snapshot.rs` | Which actor codes and numeric values can a saved file represent? |

The most useful shared work for Repair 1 comes from tracing calls beyond those
file lists. Both manual Add and a multi-page insert call the same builder. They
need different Undo boundaries even when the pages look identical.

## Exact file overlap in the responsibility review

The two review ledgers under `Verity-responsibility-review` are external to this
checkout. In `map-06-rulings` and `map-07-coordination`, group the `blocks.csv`
rows by file and count distinct ruling IDs. All 99 block IDs (78 architectural,
21 coordinating) match their recorded Git file versions at `48e8271`. Across 28
files, **9 contain primary blocks for multiple proposals**. Those are the first
nine rows below. A repeated block range under a single proposal counts once for
this purpose.

Add the paths cited in the `support` column of both `rulings.csv` files, dropping
the line suffix. **21 of 57 files** then appear under multiple proposals, including
one test file. The final column lists only the extra IDs. These are review
references, not a prediction of files to edit. Additional callers found by tracing
the code, such as `scroll.rs` and `art.rs`, are discussed above.

| File | Primary proposals | Additional supporting references |
|---|---|---|
| [desktop/src/book/opening.rs](../../desktop/src/book/opening.rs) | A12 A17 A18 A19 C11 C12 | A05 C08 C18 |
| [desktop/src/book/pages.rs](../../desktop/src/book/pages.rs) | A17 A21 C14 C15 | A12 |
| [crates/studio/src/pagination/session.rs](../../crates/studio/src/pagination/session.rs) | C01 C02 C03 | — |
| [desktop/src/book/native.rs](../../desktop/src/book/native.rs) | A13 A14 | A02 A12 A18 |
| [crates/record/src/types.rs](../../crates/record/src/types.rs) | A09 A10 | A05 |
| [desktop/src/book/native/gestures.rs](../../desktop/src/book/native/gestures.rs) | C09 C10 | C17 |
| [crates/record/src/digest.rs](../../crates/record/src/digest.rs) | A05 A06 | — |
| [desktop/src/book/interaction.rs](../../desktop/src/book/interaction.rs) | A12 C08 | — |
| [desktop/src/book/saving.rs](../../desktop/src/book/saving.rs) | C17 C18 | — |
| [crates/record/src/wire.rs](../../crates/record/src/wire.rs) | A11 | A05 A06 |
| [desktop/src/book/insert.rs](../../desktop/src/book/insert.rs) | — | C05 C06 C07 |
| [desktop/src/book/native/ownership.rs](../../desktop/src/book/native/ownership.rs) | — | A13 A14 A21 |
| [crates/record/src/grammar.rs](../../crates/record/src/grammar.rs) | A07 | A10 |
| [crates/record/src/snapshot.rs](../../crates/record/src/snapshot.rs) | — | A09 A10 |
| [crates/studio/tests/cases/pagination.rs](../../crates/studio/tests/cases/pagination.rs) | — | C02 C03 |
| [desktop/src/book.rs](../../desktop/src/book.rs) | C04 | A19 |
| [desktop/src/book/insert/trial.rs](../../desktop/src/book/insert/trial.rs) | C06 | C15 |
| [desktop/src/book/native/combined.rs](../../desktop/src/book/native/combined.rs) | A15 | A16 |
| [desktop/src/book/native/combined/sequence.rs](../../desktop/src/book/native/combined/sequence.rs) | A16 | A15 |
| [desktop/src/main.rs](../../desktop/src/main.rs) | — | C16 C19 |
| [desktop/src/paper.rs](../../desktop/src/paper.rs) | A19 | A04 |
