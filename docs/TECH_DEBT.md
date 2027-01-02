# Technical debt register

**81 entries.** The original 70 were reviewed against main at `48e8271`.
TD71 records John's subsequent Alpha decision. TD72 records the Docket
keyboard lockout reproduced during Repair 1A. TD73 covers the other
editing controls during recovery. TD74 to TD78 record John's rulings of
26 December 2026 on formats and page blueprints. TD79 and TD80 hold two
questions he set aside unruled the same day. TD81 records the line breaker
falling back without saying so. The numbers preserve the
original order. Select an ID to read the original evidence, including John's
wording, the reason for a decision and the proposed time to revisit it.

| Register | Open | Partial | Deferred | Watch | Verified | Total |
|---|---:|---:|---:|---:|---:|---:|
| [Defects](#defects) | 4 | 2 | 0 | 0 | 3 | 9 |
| [Technical debt](#technical-debt) | 6 | 10 | 0 | 1 | 0 | 17 |
| [Provisional design decisions](#provisional-design-decisions) | 25 | 21 | 1 | 0 | 0 | 47 |
| [Deferred capabilities](#deferred-capabilities) | 1 | 4 | 3 | 0 | 0 | 8 |
| **Total** | **36** | **37** | **4** | **1** | **3** | **81** |

Each item has one primary category. **Verified** means the named issue has
evidence of resolution on the stated route. **Partial** means a specific part
is addressed in code, tests or documents. **Open** means the main question
remains. **Deferred** records a conscious postponement. **Watch** names an
event that would require review again. The historical “Open” labels below
describe the earlier register.

John asked to revisit items in all four categories. The 47 design entries
count those whose main remaining task is a design choice. Several entries
can share one repair or trial. The [evidence and limits](#evidence-and-limits)
explain what was tested. The last column of each table gives the next check
or proposed decision. Contract references describe the nine provisional
agreements from the publisher discussion. They do not change existing rulings.

## What to do first

The [4A baseline](reviews/REPAIR_4A_BASELINE.md) reproduced both failures.
For Alpha, [4B.1](plans/REPAIR_4B_1_SAFE_FILE_INSTALLATION.md) requires a
new filename for a whole file. Keep the failed journal retry issue separate.

1. **Protect work before extending recovery.** Start [Repair 4](plans/REPAIR_4_SAVING_AND_RECOVERY.md)
   with the desktop save and retry baseline before shared changes in Repairs 1–3.
   Check TD03 on each writer. Keep TD07 as a regression.
   Check TD05 and TD06 together using a file whose last change cannot be
   applied. A reader must know which version is on screen before deciding
   whether to repair it or publish it. Resolve TD08 and TD09 separately on
   Windows before relying on the corresponding durability claim.
2. **Use the planned repairs to collect evidence.** [Repair 1](plans/REPAIR_1_PAGE_COMMANDS.md)
   can test TD69 and the manual part of TD42. [Repair 2](plans/REPAIR_2_TECHNICAL_INSERTS.md)
   protects grouped insertion with the TD70 decision recorded. [Repair 3](plans/REPAIR_3_RESIZE_CANCELLATION.md)
   can check that cancellation never turns preview growth into authored work.
   Run the [joint cases](plans/REPAIRS_1_TO_3_SHARED_CONTRACT.md) before claiming closure.
3. **Settle related questions in one trial.** Use a two-column feature with
   photographs and a stacked headline for TD13–18, TD28, TD44 and TD47.
   Run the old and new line breakers on the same text for TD24 and TD48.
   Review TD29, TD45, TD50, TD56, TD60 and TD66–67 as one set of messages.
4. **Time a real issue before choosing optimisations.** Measure opening,
   movement between Dockets, typing, layout and saving for TD01–02, TD10–11,
   TD21, TD27 and TD38. Keep correctness and speed results separate.

## What the nine provisional contracts cover

The [three provisional architecture decisions](plans/REPAIR_ARCHITECTURE.md)
apply across all nine contracts. See the [Book and Magazine map](plans/BOOK_AND_MAGAZINE_RESPONSIBILITIES.md)
for the proposed repair order and the [independent review](reviews/REPAIR_1A_IMMEDIATE_EXTRACTIONS_REVIEW.md)
for the immediate extraction tests. These decisions leave the register counts unchanged.
The [responsibility atlas](plans/RESPONSIBILITY_ATLAS.md) connects the nine contracts,
proposed file moves and the TD72 investigation.

Here C1 to C9 refer to contracts. The [responsibility review](plans/REPAIR_GROUPS.md)
uses a separate numbering system for proposals. The examples below are
ways to test each agreement. Keep the original evidence even when a later
decision answers part of an entry.

| Contract | Direction already discussed | What still needs proof or a decision |
|---|---|---|
| C1 · Page consequences | Growth follows the action that caused it. Keep earlier typing if Add fails. | TD42, TD69. Distinguish an accepted page, a pending visit and uncommitted growth. |
| C2 · Content and ownership | Local text belongs to the object until linking makes it a project story. Follow the frame chain across Dockets. | TD16, TD39, TD42. Check titles, linked text and artwork when moving, unlinking or removing a page. |
| C3 · Dependencies | Use a compact, verifiable index to identify affected work, including cold pages. Review consequential unseen changes. | TD01, TD11, TD21, TD50. Compare with a full rebuild and prove that an unrelated page needs no reapproval. |
| C4 · Loading and views | Load the hot pages by default. Independent views share the publication. Reserve synthetic documents for an oversized active document. | TD01–02, TD04, TD38. [Opening](../desktop/src/book/opening.rs#L125) still prepares editors. Measure memory and verify untouched history before eviction. |
| C5 · Formats | Formats supply conventions and defaults. Publishers can override individual properties and reset them to inherited values. | TD15–16, TD20, TD44, TD46–47, TD68, TD70. Try a custom page inside a longer run and identify where each setting came from. |
| C6 · Layout and approval | Keep live typing stable. Respect protected work and configurable approval levels. | TD11–29, TD42–50, TD70. Trial actual typography and conflicts with locks. A policy cannot set the best numerical value by itself. |
| C7 · History | One chronological journal, contextual Undo by default and separate project Undo. Preserve other histories. | TD36, TD42, TD69–70. A later photo must survive undoing the paragraph that caused its page. Test Keep page, branching and reopen. |
| C8 · Saving and recovery | Carry full history and the Witness Diary by default. Preserve work across retries. Asset choices can inherit and override defaults. | TD02–10, TD36, TD63. Test revision agreement, incomplete recovery and replay. Evidence in a diary cannot make an incomplete save current. |
| C9 · Proof and output | Approval follows content. Recheck affected output and retain unaffected approvals. | TD06, TD13, TD20, TD40, TD50, TD62. Verify revision, dimensions, typography and accessible reading against the approved result. |

Contract 10 is in the alpha's scope for scripts (TD37) and for the package return
trip with the plot's display options (TD41). John ruled this on 20 December 2026
and confirmed the scope on 26 December 2026. Guide open rulings 8 (how code runs)
and 16 (the package file) still hold both up. No extension design is approved here.

### Decisions we can carry forward

- **TD36.** Use the agreed journal and Undo direction for planning. Keep
  burst length, recovery and history migration open. The old entry predates
  the distinction between contextual and project-wide Undo.
- **TD42.** Use protection of later work as the starting rule. A photograph
  placed on an automatically created page survives Undo of the text that
  created the page. Verify the borderline cases in the register.
- **TD31, TD34, TD45 and TD54.** Keep the revised rounding, retained Numbers
  implementation, current error names and later request definition. Their
  outstanding checks do not require deciding those choices again.
- **TD70.** Keep tables together by default. Respect fixed positions.
  Require the publisher to choose before interrupting the table.

## Defects

Failures, safety risks and differences from an existing rule. Start with what a publisher might lose or misunderstand.

| Original note | Status | Evidence at review | Remaining work |
|---|---|---|---|
| [TD05](#record-misfit-hidden-by-a-reserved-field) · **A second problem can hide a mismatched edit** | Open | [Decoding](../crates/record/src/changes/saved.rs#L208) still returns a reserved-field error before [replay](../crates/record/src/changes.rs#L181) checks the previous title. [Repair 24](reviews/REPAIR_24_REVISION_AND_REPLAY.md) reproduced the mixed case beside both controls. | C8. Retain X0, X1 and X4 together. Settle which finding asks for consent and keep unsupported history read-only. |
| [TD06](#record-can-show-an-earlier-state-without-a-warning) · **Seeing an earlier revision without warning** | Partial | [Door tests](../crates/door/tests/cases.rs#L83) refuse incomplete reads and expose the stopping point. [Written result](../crates/door/tests/cases/written.rs#L273) labels partial replay even with no warning. [Repair 24](reviews/REPAIR_24_REVISION_AND_REPLAY.md) found the first unapplied number missing from inspection lines. | C8/C9. Verify the applied revision and proof choice in the UI. [Desktop magazine loading](../desktop/src/book/opening.rs#L72) follows a separate path. Decide whether Record also warns. |
| [TD07](#record-number-and-predecessor-after-the-first-title-save) · **Repeated journal numbering** | Verified | [Writer](../crates/record/src/append_wire.rs#L65) derives the next number and prior seal. [The commit step](../crates/record/src/append_io.rs#L331) shares that calculation. [Records 3 and 4](../crates/record/tests/cases/grouped.rs#L305) reopened with matching heads. [Three successive reviewed titles](../crates/door/tests/cases/confirmation.rs#L162) also passed. | C8. Retain this regression. The [title-only restriction](../crates/door/tests/cases/trial.rs#L109) remains separate. No blanket permission to append. |
| [TD08](#record-folder-flush-after-windows-publication) · **Windows folder durability** | Open | [Cleanup](../crates/record/src/write/staging.rs#L167) checks the temporary name on Windows. Only the Linux branch flushes the directory. [Wri 3](briefs/RECORD_BRIEF.md#L1500) requires a finish where supported. | C8. [Repair 25](reviews/REPAIR_25_WINDOWS_WRITERS.md) observed a successful folder flush call on one Windows NTFS volume. Resolve the missing Record step, assess new backup names and retain failed-finish tests. A readable file alone cannot prove survival after power loss. |
| [TD09](#record-temporary-name-still-being-deleted) · **Temporary file held by a scanner** | Partial | [Denied lookup](../crates/record/src/write/staging.rs#L57) can now report a possible leftover. [Collision handling](../crates/record/src/write/staging.rs#L371) has coverage. [Repair 25](reviews/REPAIR_25_WINDOWS_WRITERS.md) repeated both controlled timings. Live antivirus timing remains unverified. | C8. Exercise both races with a scanner, separately from TD08. Distinguish refused creation from an uncertain save. |
| [TD11](#observation-laps-run-for-every-document) · **Repeated layout when nothing depends on page numbers** | Open | The [desktop projection](../desktop/src/book/native/combined/settlement.rs#L15) allows eight passes. [Studio](../crates/studio/src/pagination/settle.rs#L199) uses the caller's budget. The audit covered these two paths. | C3/C6. Implement the earlier one-pass rule where neither references nor footnotes depend on layout. Test the five-pass ceiling elsewhere, including cold dependencies. |
| [TD72](#docket-keyboard-lockout-after-refused-text) · **Docket keyboard lockout** | Verified | The [reproduction](reviews/REPAIR_1A_E03B_DOCKET.md) now has [positive exit tests](reviews/REPAIR_1A_TD72_EXIT.md). Block a new field, cancel only an existing entry and keep the paragraph pending. | C1/C7/C8. Claude approved the Docket correction for development. See TD73 for the separate Inspector and gesture issues. |
| [TD73](#unfinished-edits-during-text-recovery) · **Unfinished edits during text recovery** | Verified | [Exit tests](reviews/REPAIR_1A_TD73_EXIT.md) cover six controls, the spacing caret, linked resize cancellation, Undo, Redo and reopen. | C1/C6/C7/C8. Retain these checks through extraction. Revisit keeping a resize across automatic repagination when stale flow plans can be rebuilt. |
| [TD81](#a-line-the-breaker-cannot-set-is-filled-another-way-and-nobody-is-told) · **Line breaker falls back in silence** | Open | [The page's question](../desktop/src/font/composition.rs#L153) fills any line the breaker does not answer by the earlier method. A first margin mark, built 1 January 2027, now says so; the owner has not seen it. | C6/C8. Settle the mark and its sentences by eye. Show it where the guides do not. |

## Technical debt

Existing implementation, verification or documentation work. A partial fix can leave a narrower task.

### Editing, opening and saving

| Original note | Status | Evidence at review | Remaining work |
|---|---|---|---|
| [TD69](#visiting-a-page-can-apply-pending-edits) · **A visit can apply edits** | Open | [15](reviews/REPAIR_15_VISIT.md) separates the post-command visit. [Independent navigation](../desktop/src/book/scroll/visit.rs) can still settle earlier input before switching. | C1/C7/C8. Retain the comparisons for the Pages panel, Page Up and Down, Assets and automatic return. Check later replay conflicts separately. |
| [TD03](#record-writer-interface-and-evidence) · **Who checks the saved revision?** | Partial | [Admission](../crates/record/src/append.rs#L161) checks the revision. Reviewed edits also bind project and report. [Recovery](../crates/record/src/append_types.rs#L243) distinguishes prior evidence from new observations. [Retries](../crates/record/src/append/grouped/recovery.rs#L76) have tests. | C8. Keep verified and uncertain results separate. [Repair 24](reviews/REPAIR_24_REVISION_AND_REPLAY.md) checked grouped admission and failed reinspection. Decide who carries the revision across all editing routes and verify what the publisher sees after failed reinspection. |
| [TD10](#record-save-cost) · **Cost of saving artwork and history** | Partial | [Verification](../crates/record/src/publication_session/verify.rs#L43) compares some blocks directly and hashes the rest. [Windows link checks](../crates/record/src/publication_session/links.rs#L52) still invoke a utility. Old estimates need fresh measurements. | C8. Time primary, backup, link checks and disk waits independently. Do not weaken recovery to meet a speed budget. |
| [TD01](#document-structural-indexes) · **Large Docket lookups** | Partial | [Page lookup](../crates/document/src/links.rs#L110) uses per-Docket positions but still searches Dockets. No evidence that the full experimental index earns its memory cost. | C3/C4. Compare retained revisions and warm and cold lookups at 4, 40, 400 and 4,000 Dockets before choosing indexes. |
| [TD02](#record-fingerprint-speed) · **Opening speed** | Partial | The [sixteen-word change](../crates/record/src/digest.rs#L91) landed. The slowest figure below predates it. [Block verification](../crates/record/src/publication_session/verify.rs#L74) also has a parallel path. | C4/C8. Time opening with a long journal and large artwork. Bring a library or hardware choice to John only if the delay matters. |
| [TD20](#the-window-has-no-stated-scale) · **Physical scale and page sizes** | Open | [Magazine v1](../desktop/src/paper.rs#L1) still uses raw 640 by 840 counts. [Font advances](../desktop/src/font/raster.rs#L93) still use desktop arithmetic. | C5/C6/C8/C9. Audit saved units before external interchange. Test actual trim sizes, covers, foldouts, old files and printed dimensions. |

### Typesetting, integration and evidence

| Original note | Status | Evidence at review | Remaining work |
|---|---|---|---|
| [TD24](#the-comparison-of-the-old-breaker-with-the-new-rests-on-a-list-made-on-paper) · **Explaining changed line breaks** | Open | The [comparison plan](plans/BREAKER_MILESTONE_1_TASKS_2026-12-20.md#L1084) is available. TD48 extends the original list. No integrated comparison was established. | C6/C9. Run one dated comparison for both entries. Retain unexplained differences as faults. |
| [TD48](#the-comparisons-list-grew-by-three-before-the-comparison-has-run) · **Three more explanations for changed lines** | Open | TD24's list grew to 17. The [old search](../desktop/src/font/composition.rs#L102) has a 300-break cutoff. Its effect on the comparison corpus still needs proof. | C6/C9. Isolate letter spacing, balancing and the cutoff independently. Record counts under TD24 and avoid excusing unexplained changes. |
| [TD49](#the-windows-roundings-borrow-two-causes-that-were-named-for-other-work) · **Rounding glyph positions** | Open | [Font advances](../desktop/src/font/raster.rs#L93) still convert using desktop counts. Assigning a shared rounding name does not establish matched output. | C6/C9. Verify each advance against the target and decide whether its rounding needs separate reporting during TD20 and TD23. |
| [TD57](#the-breakers-row-in-the-parts-table-is-ruled-and-not-yet-written) · **Where the breaker belongs** | Open | [Guide table](BUILD_GUIDE.md#L541) and [build checks](../xtask/src/parts.rs#L12) still refer to the text engine. The [main workspace](../Cargo.toml) has no breaker member. | C6. Update guide and checks together on integration. Decide how to distinguish placement errors from breaker errors in tests. |
| [TD61](#doubles-are-ruled-out-of-line-breaking-while-the-measurer-still-uses-them) · **Whole-number line breaking** | Partial | [Guide section 5](BUILD_GUIDE.md#L380) covers the breaker and [Numbers](../crates/numbers/src/lib.rs#L25) denies floating arithmetic. The [desktop composer](../desktop/src/font/composition.rs#L40) still uses it. | C6/C9. Check the new crate at integration. Define the measurement boundary and compare results across machines. |
| [TD30](#the-guide-carries-three-of-twenty-five-owed-amendments) · **Guide and roster amendments** | Partial | [Vocabulary](BUILD_GUIDE.md#L69) has advanced. The [parts table](BUILD_GUIDE.md#L541) still assigns work to the old text engine. The original amendment count is historical. | C2/C6. Reconcile the [amendment draft](briefs/GUIDE_AND_ROSTER_AMENDMENTS_DRAFT_2026-12-19.md) with each current passage. Bring outstanding decisions to John before depending on them. |
| [TD58](#the-guides-words-for-the-text-engine-are-ahead-of-the-rest-of-the-guide) · **Conflicting guide passages** | Partial | [Glossary](BUILD_GUIDE.md#L224) reflects the new division. The parts table and remaining Typst references still need reconciliation. | C6. Update with TD30 and TD57. Retain accurate references while Typst still renders inserts. |
| [TD56](#the-breakers-refusals-were-respelled-the-same-day-they-were-ruled) · **Short error names** | Partial | [New spellings](handoffs/BREAKER_BUILDER.md#L307) supersede TD45's list. The [brief](briefs/TEXT_ENGINE_BRIEF.md#L1278) mentions the old spellings as history. | C6. Use the same six current names in new work. Review actual messages with TD45 rather than reselecting the names. |
| [TD34](#one-build-of-the-line-operations-is-kept-on-a-close-call) · **Choice between two Numbers builds** | Partial | [Independent review](reviews/NUMBERS_LINE_REVIEW_FINDINGS.md#L15) supported the retained build. Treat that choice as settled unless the evidence changes. | Outside the nine. Keep the comparison. Check the next twin's hook and test-file inventory. Track allocation and wording under TD64. |
| [TD35](#the-proofs-of-the-line-operations-have-three-soft-spots) · **Repeatable evidence for Numbers** | Partial | [Follow-up](proofs/NUMBERS_LINE_FAULTS.md#L147) records new fixtures but lacks two repeated fault demonstrations. The old comparison used a scratch program. | Outside the nine. Demonstrate the reordered check and shortened loop are caught, preserve a reproducible comparison and test final wording. |
| [TD65](#one-fault-in-the-badness-operation-is-approved-as-uncatchable) · **Exception for an indistinguishable test fault** | Watch | The [exception](../.cargo/approved-survivors.txt#L183) matches today's formula. The [nested build test](../crates/numbers/tests/cases/build_failure_cases.rs#L229) removes inherited flags. No second direct Cargo launch found in the searched test sources. | Outside the nine. Reprove only if the formula, factor or ceiling changes. Check any new nested test runner for inherited flags. |

## Provisional design decisions

Decisions to try on real work or settle before they become permanent. The notes distinguish John’s words from proposed details.

### Publication, history and performance

| Original note | Status | Evidence at review | Remaining work |
|---|---|---|---|
| [TD36](#one-undo-and-bursts-of-typing-are-ruled-before-either-is-built) · **Typing bursts and Undo** | Partial | [R5](BUILD_GUIDE.md#L505) defines bursts. [Desktop Undo](../desktop/src/book/interaction.rs#L219) still dispatches to separate histories. [Repair 1](plans/REPAIR_1_PAGE_COMMANDS.md) preserves them. | C7/C8. One chronological journal, contextual Ctrl+Z and separate project Undo settle the direction. Try one second and about 200 characters. Prove crash recovery of unfinished typing and preserve branches. |
| [TD42](#page-deletion-is-ruled-on-before-its-checks-have-run-on-the-real-file) · **Deleting pages with authored work** | Partial | [Delete](../desktop/src/book/pages.rs#L101) and [Undo](../desktop/src/book/regression/page_edits.rs#L75) exist. [Release checks](../desktop/src/book/regression/growth/release/evidence.rs) cover photos, links and history. A removal trial alone cannot authorise deletion. | C1/C2/C7. Only unneeded automatic pages without later work, protection or dependencies are candidates. Add Keep page and check title-only, folio-only, publisher-drawn empty frames and later photos. |
| [TD70](#keeping-a-table-together-across-pages) · **Keeping a table uninterrupted** | Decided | [R2.16](plans/REPAIR_2_TECHNICAL_INSERTS.md#r216-variants) keeps the table together by default. | C5/C6 retain wider format choices. C7 keeps the table and growth in one edit. |
| [TD04](#record-opening-limits) · **Opening very large files** | Open | The [metadata budget](../crates/record/src/inspect/parts.rs#L22) and [item cap](../crates/record/src/wire.rs#L237) are enforced. Their suitability for real publications remains unmeasured. | C4/C8. Measure peak memory and large projects before changing limits. Tell the publisher when a reader limit prevented opening. |
| [TD38](#the-alpha-has-no-speed-number) · **Alpha performance targets** | Open | [P5](BUILD_GUIDE.md#L841) and a [release timing exercise](../desktop/src/book/regression/growth/release/interleaved.rs#L157) provide a starting point. Correctness tests cannot set speed budgets. | C3/C4/C6/C8. Measure at four publication sizes. Include repeated Docket visits, independent views, typing and saves. Agree targets before Alpha readiness. |
| [TD63](#records-twin-check-rests-on-a-comparison-made-on-december-12) · **Independent check of the file format** | Open | The old twin comparison covers first save. [New grouped tests](../crates/record/tests/cases/grouped.rs#L305) add regression evidence without an independent second implementation. | C8. Decide whether to repeat the twin build. Preserve the old evidence and agree a reproducible interoperability check before relying on Alpha files. |

### Page and type design

| Original note | Status | Evidence at review | Remaining work |
|---|---|---|---|
| [TD13](#ink-past-a-frames-edge-has-one-rule-where-it-needs-several) · **Ink crosses the frame edge** | Open | The [frame definition](../desktop/src/paper.rs#L35) alone supplies no absorption threshold or warning policy. | C5/C6/C9. Try a framed page, a linked successor and a final frame. Decide when to absorb, flow, warn or stop output. |
| [TD14](#line-spacing-has-a-refusal-where-it-should-have-states) · **Overlapping lines and stacked headlines** | Open | [Desktop leading](../desktop/src/editor/formatting.rs#L252) is clamped to a positive range here. Deliberate overlaps and legacy spacing still need testing. | C5/C6. Try deliberate overlap, zero and negative spacing, and reopening older settings. Preserve designed effects. |
| [TD15](#indents-beside-a-picture-are-ruled-without-having-been-tried) · **Wrapping beside pictures** | Partial | [Placement](../crates/placement/src/lib.rs#L161) already picks the widest opening and its [test](../crates/placement/tests/cases.rs#L374) passed. Desktop [frames](../desktop/src/paper.rs#L49) still supply no obstacles on this route. | C5/C6. Try both sides of photos at several widths. Decide whether the format offers a choice. |
| [TD16](#a-frames-title-is-ruled-only-as-far-as-its-tie-to-the-frame) · **Titles tied to frames** | Open | The title's attachment was decided. [Title separation](../desktop/src/editor/resize/tests.rs#L3) covers a narrower case than free placement and wrapping. | C2/C5/C6. Try overlap, multiple titles and moving, duplicating and deleting the parent frame. |
| [TD17](#running-out-of-frames-is-ruled-without-having-been-tried-on-headlines) · **Headline runs out of room** | Open | The [current composer](../desktop/src/font/composition.rs#L129) does not settle the choice between a fuller first frame and stable earlier lines. | C6. Compare real headings before and after adding a frame. Preserve approved lines and decide whether to offer a fill option. |
| [TD18](#balanced-does-not-yet-balance) · **Balanced headlines** | Partial | [The current penalty](../desktop/src/font/composition/breaks.rs#L41) influences breaks. A passing changed-breaks test does not demonstrate visually even lines. | C6. Try alongside TD17. Decide by eye whether the headline preset needs a dedicated balancing search. |
| [TD28](#letters-give-nothing-and-the-firm-limits-are-untried) · **Stretching letters and spaces** | Open | [Initial rules](handoffs/BREAKER_BUILDER.md#L398) constrain letter adjustment. The existing desktop has its own [spacing logic](../desktop/src/font/composition.rs#L40). | C5/C6. Compare narrow columns with and without letter adjustment. Set firm limits and publisher overrides before presets are fixed. |
| [TD44](#the-first-builds-line-breaking-settings-are-starting-values-nobody-has-seen) · **Initial line-breaking settings** | Open | [Headline settings](handoffs/BREAKER_ADDENDUM_3.md#L80) still leave single-line penalties and headline values to John. The original ten defaults are provisional. | C5/C6. Compare real headings and columns by eye. Set inherited defaults, per-property reset and a measured work limit. |
| [TD47](#ragged-text-is-judged-by-a-fraction-nobody-has-seen) · **Ragged text** | Open | [Existing calculation](../desktop/src/font/composition.rs#L40) uses 0.30. Its visibility on the page and usable range remain design questions. | C5/C6. Compare John's body copy and headings at several widths before choosing separate defaults. |
| [TD50](#how-a-fallback-and-an-overrun-are-shown-is-ruled-before-a-mark-has-been-drawn) · **Margin warnings and review list** | Open | The [proposed findings](handoffs/BREAKER_BUILDER.md#L305) distinguish fallback and overrun. Their appearance, location and wording remain unverified. | C3/C6/C9. Mock up multiple findings across a page break. Decide severity, review obligations and which indications stay off the printed page. |

### Typesetting behaviour and limits

| Original note | Status | Evidence at review | Remaining work |
|---|---|---|---|
| [TD12](#two-builds-of-the-breaker) · **Keep both line breakers?** | Open | [Comparison plan](plans/BREAKER_LAYERING_2026-12-20.md#L270) exists. Separate build worktrees do not establish agreement or integration. | C6. Compare both with the independent checker. Decide whether to keep two implementations, a checker only, or a single implementation. |
| [TD21](#the-full-check-runs-on-every-layout) · **When to run the full layout check** | Open | The full-check policy precedes desktop integration of the [new search](handoffs/BREAKER_BUILDER.md). Its typing cost has not been established here. | C3/C6/C9. Time typing first. Consider shorter live checks only with a reliable full check at the agreed boundaries. |
| [TD22](#the-pieces-of-a-paragraph-are-ruled-on-paper) · **Four kinds of paragraph pieces** | Open | [Guide](BUILD_GUIDE.md#L78) specifies boxes, glue, breaks and tabs. A specification alone cannot show they cover real input. | C6. Try tabs, inline pictures, hanging punctuation, spacing and TeX examples before freezing the representation. |
| [TD23](#the-measurer-is-still-in-the-window) · **Where text measurement belongs** | Partial | Measurement still uses [desktop font code](../desktop/src/font/raster.rs#L93). The [separation plan](plans/BREAKER_LAYERING_2026-12-20.md#L44) distinguishes measurement from breaking. | C6/C9. Compare results across machines and decide where the shaping dependency belongs. |
| [TD25](#a-failed-search-starts-again-where-it-might-have-kept-its-work) · **Restart or keep partial typesetting work?** | Open | [Fallback rules](briefs/TEXT_ENGINE_BRIEF.md#L1236) specify a fresh attempt. No measured trade-off for retaining earlier work was found. | C6. Count real fallbacks and compare speed and line quality before revising the method. |
| [TD26](#the-search-contract-is-ruled-before-the-search-has-run) · **When line searches can stop or merge** | Open | [Search rules](plans/BREAKER_LAYERING_2026-12-20.md#L81) describe the required answer. Integration and equivalence evidence are still needed. | C6. Compare ordinary and difficult paragraphs against exhaustive small cases before relaxing any search rule. |
| [TD27](#the-searchs-limits-are-guesses) · **Work, paragraph and memory limits** | Open | [Builder instructions](handoffs/BREAKER_BUILDER.md) set provisional limits. The measured thresholds remain open. | C4/C6. Time long paragraphs and stress each limit. Check repeatable fallback and reserve enough work to finish. |
| [TD31](#the-two-line-operations-in-numbers-are-ruled-before-either-is-built) · **Spacing and line-quality arithmetic** | Partial | [Both operations](../crates/numbers/src/line.rs#L41) landed. The [brief](briefs/NUMBERS_BRIEF.md#L1295) replaces 4,3,3 with 3,4,3. The Numbers suite passed. | C6. Keep this arithmetic. Check actual paragraph ranges and whether TeX needs all proposed stretch types. |
| [TD43](#the-breakers-ranges-are-sizes-chosen-on-paper) · **Allowed numerical ranges** | Open | [Specified ranges](handoffs/BREAKER_BUILDER.md#L398) still need real publication and compatibility evidence. Limits apply to the saved meaning of layout. | C6/C8. Test extremes, empty slots and TeX. Do not narrow a range without checking earlier files. |
| [TD55](#three-builders-words-replace-three-the-planner-coined) · **Standing give, line facts and declaration** | Partial | [Current terminology](BUILD_GUIDE.md#L116) and [width definition](handoffs/BREAKER_BUILDER.md#L136) reflect the renamed parts. | C6. Verify how a line's own allowance combines with stretchable spaces and which facts a scoring scheme receives. |
| [TD67](#a-sixth-refusal-step_differs-guards-against-a-fault-that-cannot-yet-happen) · **Different measurement steps** | Partial | [Instructions](handoffs/BREAKER_BUILDER.md#L328) distinguish a mismatched step. A single scheme cannot demonstrate switching between two real schemes. | C5/C6. Try Exact and TeX on the same paragraph. Check fresh measurement and reject stale pieces. |
| [TD68](#the-meaning-of-request-was-changed-to-fit-the-interface-the-day-it-was-ruled) · **Settings shared between request and scheme** | Partial | [Guide](BUILD_GUIDE.md#L80) and [scheme design](plans/BREAKER_LAYERING_2026-12-20.md#L228) carry the revised split. This is the later decision for TD54. | C5/C6. Present one set of properties, show inheritance and allow individual reset. Verify that changing schemes preserves the author's effective settings. |

### Language, diagnostics and review

| Original note | Status | Evidence at review | Remaining work |
|---|---|---|---|
| [TD29](#the-names-an-author-is-told-are-fixed-before-any-state-has-been-seen) · **How to explain line-breaking outcomes** | Partial | [Outcome names](handoffs/BREAKER_BUILDER.md#L305) exist. [Placement](../crates/placement/src/placed.rs#L40) still refuses overrun on this path. The earlier decision calls for placing and reporting it. | C6/C9. Review each fallback and overrun with TD45 and TD50. Preserve the published meaning of saved proof records. |
| [TD32](#section-39-of-the-numbers-brief-carries-workings-the-owner-did-not-word) · **Details of the Numbers agreement** | Partial | [Section 3.9](briefs/NUMBERS_BRIEF.md#L818) and [independent review](reviews/NUMBERS_LINE_REVIEW_FINDINGS.md#L13) cover the calculations. Implementation agreement leaves the wording decision with John. | C6. Review the three messages with TD35 and the remaining resource question with TD64. |
| [TD33](#three-meanings-of-place-and-words-ruled-into-the-guide-in-passing) · **Slot, place and size** | Partial | [Terms](BUILD_GUIDE.md#L136) are recorded. [Review notes](plans/NUMBERS_LINE_TWIN_NOTES.md#L82) still leave wording with John. | Outside the nine. Check how readers understand location versus decimal places and which parts of a name need definitions. |
| [TD45](#the-breakers-refusals-are-named-before-one-has-been-given) · **Names and meaning of layout errors** | Partial | The original long names were superseded. [The current list](handoffs/BREAKER_BUILDER.md#L292) incorporates TD56, TD66 and TD67. | C6/C9. Review user-facing sentences together and distinguish problems the author can fix from a Verity fault. |
| [TD51](#sixteen-of-the-breakers-words-are-ruled-before-the-crate-that-uses-them-exists) · **Vocabulary for line breaking** | Partial | [Glossary](BUILD_GUIDE.md#L78) contains the new terms. Actual use in the integrated breaker still needs comparison. | Outside the nine. Read the code and author-facing text together, especially charge versus cost. |
| [TD52](#glue-is-a-borrowed-word-in-a-guide-that-asks-for-plain-ones) · **The word glue** | Partial | [Glossary](BUILD_GUIDE.md#L87) defines the technical term. Author-facing language remains open. | C5/C6. Try plain spacing labels in the first preset editor and decide whether glue remains internal. |
| [TD53](#score-and-badness-are-two-words-kept-apart-by-one-sentence) · **Score versus badness** | Partial | The [guide](BUILD_GUIDE.md#L94) distinguishes a general score from the [specific formula](../crates/numbers/src/line.rs#L41). | C6. Name the TeX score and verify examples when a second scheme is available. |
| [TD54](#request-is-ruled-for-what-the-breaker-is-asked-and-the-plan-still-says-question) · **What a request contains** | Partial | TD68 replaces the original bundle. [Guide](BUILD_GUIDE.md#L80) and [builder instructions](handoffs/BREAKER_BUILDER.md#L140) now separate the scheme and define an answer. | C6. Use TD68 for the current contract. Check residual terminology and avoid conflating a Door request with a paragraph request. |
| [TD59](#candidate-and-answer-are-ruled-and-a-refusal-has-no-word-beside-the-answer) · **Candidate, answer and refusal** | Partial | [Candidate](BUILD_GUIDE.md#L114) and [answer](BUILD_GUIDE.md#L83) are defined. The umbrella name for success or refusal remains open. | Outside the nine. Check the compiled interface and use one name for the candidate limit. |
| [TD60](#finding-has-two-senses-the-breakers-and-a-reviewers) · **Findings and flags** | Partial | [Finding and start](BUILD_GUIDE.md#L107) are defined. The mapping from findings to visible flags remains unproved. | C3/C6/C9. Pair each finding with the action and message tested in TD50. |
| [TD64](#the-line-operations-are-committed-before-the-owner-has-read-their-comments) · **John's review of Numbers comments** | Partial | [Review follow-up](plans/NUMBERS_LINE_TWIN_NOTES.md#L52) records accuracy corrections. [Allocation](../crates/numbers/src/line.rs#L116) still reserves the full list. | Outside the nine. John retains final wording, the meaning of ceiling and the allocation-limit decision. Combine with TD32 and TD34. |
| [TD66](#a-fifth-refusal-piece_range-was-ruled-when-the-orders-were-written) · **Which values trigger piece_range?** | Partial | [Brief](briefs/TEXT_ENGINE_BRIEF.md#L1234) separates a piece from a line width. [Check order](handoffs/BREAKER_BUILDER.md#L381) is specified for builders. | C6. Compare multiple invalid values in both builds. Revisit the diagnosis when letter spacing becomes adjustable. |
| [TD74](#how-a-page-follows-its-blueprint-is-ruled-before-a-page-has-been-tried) · **How a page follows its page blueprint** | Open | Ruled provisionally on paper. [Page facts](../crates/document/src/model.rs#L204) keep a page's own size and a link to a one-field format. Nothing is built. | C5/C6. Try it in the trials, settle it before the save design is signed, and try it by hand once pages are editable. |
| [TD75](#the-order-in-which-places-win-is-ruled-on-a-trial-of-seven-cases) · **Which place wins when settings disagree** | Open | Ruled on a disposable trial of seven cases. [Pagination](../crates/document/src/pagination.rs#L191) is the only layered answer in code. | C5. Check it against the first real caller. Record the resolving order in a saved project before files depend on it. |
| [TD76](#the-edition-order-is-provisional) · **Where an edition's choices rank** | Open | Ruled provisionally on a disposable trial. No edition exists in code. | C5/C9. Let a stored setting name its edition in the save design. Try the order on real pages before it is relied on. |
| [TD77](#page-blueprint-is-a-name-taken-for-now) · **The name page blueprint** | Open | Ruled "for now". The guide says working format and the code says `PageFormat`. | C5. Confirm or replace the name when the names go into the guide. |
| [TD78](#what-happens-to-missing-and-removed-things-is-ruled-before-one-has-been-removed) · **Missing and removed things** | Open | Ruled on paper as a set of five cases. The read-only view for a missing requirement is new work and is unbuilt. | C5/C8. Try it when the first style or kind can be deleted in the window, and settle it before the save design is signed. |
| [TD79](#what-a-format-file-must-carry-is-not-ruled) · **What a format file must carry** | Open | Not ruled. A starting point exists on paper only. | C5/C8. Bring it back before pages and the New screen are designed. |
| [TD80](#the-proofs-and-trial-works-are-set-aside-until-there-is-something-to-use) · **Proofs and trial works** | Open | Not ruled, set aside. Two proofs and six trial works are proposed on paper. | C5/C9. Choose them when the first medium is written out by hand. |

## Deferred capabilities

Future publishing features. Some have narrower working examples. Scheduling and release scope remain separate decisions.

| Original note | Status | Evidence at review | Remaining work |
|---|---|---|---|
| [TD71](#deliberate-replacement-of-an-existing-edition) · **Deliberate file replacement** | Deferred | John requires a new filename for whole files in Alpha. [4A](reviews/REPAIR_4A_BASELINE.md) reproduced a lost edition. | C8. Revisit after Alpha with exact-version protection, archival and crash tests F09–12. |
| [TD19](#profiles-for-other-programs-are-an-aim-not-yet-a-design) · **Profiles for other typesetters** | Deferred | [Scheme design](plans/BREAKER_LAYERING_2026-12-20.md#L200) allows later comparisons. A profile promising exact results for every application remains an aspiration. | C5/C6/C9. Define version, scope and proof for exact matches, emulation and imported fixed breaks. |
| [TD37](#where-a-script-is-run-from-is-ruled-before-the-dockets-part-is-known) · **Numbered-caption script and Docket** | Deferred | [Caption exchange](../crates/door/src/caption.rs#L2) handles a marked caption. It does not demonstrate the proposed numbered-caption workflow. | C1/C2/C7 constrain effects. John confirmed on 26 December 2026 that scripts are in the alpha's scope. The script host waits on guide open ruling 8. |
| [TD39](#the-alphas-two-import-forms-are-chosen-before-either-importer-has-a-brief) · **CAD and notebook import** | Partial | [Restricted DXF](../desktop/src/book/detail.rs#L130) exists. [Notebook tests](../desktop/src/book/reading/tests.rs#L61) use CSV output. This leaves general Jupyter import and editable CAD updating unproved. | C2/C5/C8. Try real source updates without losing local edits. Define editable dimensions, supported entities and formats before considering DWG or solid models. |
| [TD40](#an-equations-source-is-latex-math-before-any-equation-has-been-laid-out) · **Equations** | Partial | [Math shorthand](../desktop/src/book/insert/typeset.rs#L101) rejects backslashes and braces. [Reading checks](../desktop/src/book/reading.rs#L216) cover references. A LaTeX command list and accessible math remain outstanding. | C5/C6/C9. Build examples from John's handouts. Decide unsupported commands, live values, mathematical layout and reader output. |
| [TD41](#the-first-package-is-chosen-before-the-rules-for-packages-are-ruled) · **Package round trip** | Partial | The current [desktop package](../desktop/src/book/package.rs#L4) handles Duotone images. It is a different example from the proposed plot settings. | C8 preserves unknown data. John confirmed on 26 December 2026 that this trip is in the alpha's scope. It waits on guide open rulings 8 and 16. Verify the original plot, preview and upgrade round trip before generalising to importers. |
| [TD46](#the-breakers-small-rules-leave-out-line-breaks-inside-a-paragraph-and-settable-tabs) · **Soft returns and adjustable tabs** | Partial | [Desktop composition](../desktop/src/font/composition.rs#L62) uses fixed 48-unit tabs. The [proposed request](handoffs/BREAKER_BUILDER.md#L140) carries an interval. Neither proves author-defined stops or soft returns. | C5/C6. Test poems and addresses, spaces at breaks, decimal tabs and end-of-line carets. Preserve old tab positions. |
| [TD62](#typst-still-draws-every-technical-insert-and-nothing-of-veritys-can-replace-it-yet) · **Replacing Typst for inserts** | Open | [Composition and rendering](../desktop/src/book/insert/typeset.rs#L47) still produce page images. [Repair 2](plans/REPAIR_2_TECHNICAL_INSERTS.md) deliberately retains the renderer. | C5/C6/C9. Specify tables, math, code and callouts, charts and multi-page flow. Check searchable, accessible, sharp output. Decide profile fidelity separately. |

## Evidence and limits

The audit used the working copy of the register, including TD69 and TD70,
and current main at `48e827182e92e74628a7e1024b5d2003d90b4eee`. The
[page-state brief](briefs/PAGE_STATES_AND_DEPENDENCIES_BRIEF.md) and repair
specifications supplied planning context. The four separate breaker worktrees
are in progress. No results from them are attributed to main.

- **Core checks.** 875 tests passed across Document (102), Door (113),
  Numbers (81), Record (259), Studio (292), Placement (13), Window (13)
  and the output package (2). Counted once per test, excluding an internal
  subprocess rerun. These include repeated journal saves, incomplete replay,
  recovery after a failed write, numerical operations and pagination.
- **Desktop checks.** 148 passed, 2 ignored, 219 outside the selection.
  The selection covered page edits, publishing, ownership, inserts, growth,
  linked editing, recovery, reading, balanced breaks and justified spacing.
  The ignored cases generate full-resolution proofs and time release builds.
  Cargo reported access denied while finalising incremental build caches.
  The test executable completed successfully.
- **Limits.** These runs exercised existing tests. They did not execute the
  proposed acceptance cases as a suite, measure production speed, simulate
  power loss, run real antivirus contention trials or evaluate printed samples
  with John. A passing related test supports only what that test asserts.

For future updates retain each TD number, update its evidence and next check,
and add a new number for a genuinely new issue. Keep linked historical titles
stable. Close a decision when its scope is settled and retain any remaining
implementation or proof obligation explicitly.

## Original notes in numerical order

These 72 notes preserve what was recorded at the time, including historical
statements about missing code, old names, measurements and superseded choices.
The tables above give the current assessment. [Return to the register](#technical-debt-register).

### Document structural indexes

**Open · Debug before or during the benchmarking stage.** Recorded on December 12, 2026.
The four-page alpha keeps the current Document lookups. The experimental indexes remain outside the build.

#### What to reproduce

The experiment added a page-owner tree and shared ordered maps for docket names and asset
fingerprints to Document at `5ebd904`. A lookup could reject a duplicate name or an invalid move
much sooner, but successful edits still checked the whole revision. With 4,000 extra dockets,
4,000 assets and 4,001 pages, opening the same snapshot went from 6.09 ms to 8.45 ms.

Keeping two revisions exposed a larger problem. Updating a shared map copied untouched keys.
The figures below count extra live heap bytes after one edit, with the earlier revision held.

| Edit | Untouched entries | Current | Experiment |
| --- | ---: | ---: | ---: |
| Rename one docket | 32,768 dockets | 9,151 | 2,486,590 |
| Add one asset | 32,768 assets | 3,976 | 2,568,672 |

#### How to resolve it

1. Measure the page-owner tree separately. Compare successful moves in both early and late
   dockets, refused lookups, opening, title changes and retained revisions. Repeat at group
   sizes 4, 40, 400 and 4,000 with the same inputs and build settings.
2. Trace the full copies made by `Arc::make_mut` on the two ordered maps. Test sharing unchanged
   branches across revisions. Vary the number of untouched dockets and assets independently.
3. Check the [Gen 13 retention rule](briefs/DOCUMENT_BRIEF.md#L1424) and
   [T7 sharing cases](plans/DOCUMENT_TASKS.md). Compare exact refusals, findings, reads,
   writes, identity ceilings, forward and backward replay, failed edits and fresh reopen.
4. Record the measurements and decide which indexes, if any, earn their opening and memory
   cost on real editing workloads. Close this item with the decision and supporting evidence.

### Record fingerprint speed

**Open · Decide when opening a real project is timed (P5).** Recorded on December 12, 2026.
The four-page alpha keeps the current fingerprint. No fast path is in the build.

#### What to reproduce

Record's own SHA-256 (`crates/record/src/digest.rs` at `4776dfe`) gives the right answers and is
slow. It was timed on an Intel Core Ultra 7 270K Plus, release build, best of seven runs, beside
a plain hand-written version, a hand-written fast path on the processor's SHA instructions, and
the `sha2` crate at version 0.10.9. All four agreed on every input tried.

| Test | Record | Plain | Fast path | `sha2` crate |
| --- | ---: | ---: | ---: | ---: |
| One 256 MB buffer, in MB/s | 143 | 413 | 3,676 | 4,597 |
| 1,000,000 chained records of 200 bytes, in ns each | 1,729 | 590 | 113 | 86 |
| 1,000,000 chained records of 1,000 bytes, in ns each | 7,211 | 2,484 | 320 | 250 |

Three further facts.

- `asset_fingerprints` works every asset byte twice: once for its 8,192-byte piece and once for
  the whole asset. Changing that would change what is saved, so it is outside this item.
- The fast path is safe code with no pointers and one unsafe call, made after the processor's
  instruction sets are checked. It reaches about three quarters of the crate's speed. That last
  quarter was measured and not chased: a pointer load was no faster, and reading sixteen bytes
  as one 128-bit number was slower.
- Why Record's version runs at a third of the plain one's speed has not been traced. The likely
  cause, untested, is that `compress` moves all sixteen schedule words on each of its 64 rounds.

The timing program is not in this repository, because it uses the `sha2` crate to prove against.
It was written in a Claude session on December 12, 2026, as `sha256-fast-path`, and is the
owner's to keep.

#### How to resolve it

No answer here changes a saved file or a seal: SHA-256 gives the same 256 bits however it is
worked. So the alpha can keep the current code.

1. Time the opening of a real project, as P5 asks: the checking of seals on a long journal, and
   the fingerprinting of large assets. Stop here if neither shows.
2. Done on December 12, 2026: `compress` now works the message schedule sixteen words at a
   time, with no index, under the workspace lints. It measured about 340 MB/s on the same
   machine, the plain version's speed. The figures in the table are from before that change.
3. Decide between three ways to the rest of the speed, each of which needs the owner's ruling:
   the `sha2` crate as pinned outside code in Record (H14), with Record's own code kept as the
   check it must agree with; a fast path of Verity's own, in a crate of its own, with its one
   unsafe call (H6); or neither.
4. If a fast path of Verity's own is ruled in: write the path for ARM processors, which could
   not be written or tested on an Intel machine; force the plain path in the gate, so both are
   tested on every machine; plant faults in the fast path; and look again at the last quarter of
   the speed.
5. Check records and assets on spare cores (P1, P4). Each record's seal can be checked alone,
   because the seal before it is already in the file.
6. Close this item with the measurements and the ruling.

### Record writer interface and evidence

**Open. Review before general journal editing.** Owner decision on December 13, 2026.

The alpha requires the expected sealed revision on every title edit. Compare it with the
last applied revision under the same lock as the write. A mismatch gives `changed_elsewhere`.
The unchanged result retains the checked state. An uncertain save needs a typed distinction
between a fresh observation and the last state known before the attempt.

Before lifting the first-save restriction, review these choices with Door. Decide whether
the session should hold the revision instead of each command, which additional file changes
must invalidate an edit even when the applied seal matches, and how to present a failed
reinspection without showing stale evidence as current. Keep the same-size replacement,
unchanged damaged file, competing writer, failed rollback and failed reinspection cases.
Revisit the title-only snapshot size calculation before adding other kinds of writes.

### Record opening limits

**Open. Revisit before sharing documents across versions.** Owner decision on December 13, 2026.

The alpha returns `reader_limit` before reading a metadata body over 64 MiB, decoding more
than 1,000,000 items in one body, or reading candidate metadata beyond eight times the file
length plus 16 MiB across both scans. Asset payloads are outside these limits. The refusal
does not establish damage. Measure large real publications and peak resident memory before
changing these provisional ceilings. Review the limit sentence and detail names with Door.

### Record misfit hidden by a reserved field

**Open. Settle before consent or repair.** Record review 350236a, finding 1, December 13, 2026.

Give a joined title change the wrong earlier title. Alone it gives `does_not_fit` and
`word_needed()` is true. Populate a reserved project field as well and the reader reports
only `field_not_supported`. It still shows record 2 and refuses to append, but no longer
asks for the author's word. In `changes/saved.rs`, decoding stops before Document can
check the earlier value.

Decide which finding takes precedence when the modeled fields already prove a misfit.
Keep the review's X0, X1 and X4 cases together. Check the misfit alone, both conditions
and a fitting change with the reserved field. Verify the finding, the need for the author's
word, the last applied state and unchanged bytes. Unsupported history must stay read-only.

### Record can show an earlier state without a warning

**Open. Address before Door displays a file.** Record review 350236a, finding 2, December 13, 2026.

A sound change with a supplied input or a new actor on the roll can join as record 3
while the displayed document remains at record 2. The findings can be empty and the
warning absent. Neither tells Door that it has reached the last saved state.

Door must check coverage, `Inspection::unsupported` and `Report::first_unapplied` and
show where application stopped. Decide whether Record also supplies a warning. Test
both examples (Y1 and Y2) beside a fully applied change and a file with separate damage.
Show which revision the author is seeing. Unsupported history alone requires no consent.

### Record number and predecessor after the first title save

**Open. Block any second append until resolved.** Record review 350236a, finding 4, December 13, 2026.

The public writer admits only an ordinary first save. Behind that check, `append_wire.rs`
writes number 3 and the starting snapshot's seal. `append_io.rs` also reports number 3.
Bypassing the check in a private test gave `Accepted` for another record 3. Reopening
reported `record_out_of_turn` and ignored the second title.

Derive the next number and predecessor once from the checked revision under lock.
Use that decision for the saved bytes and the returned head. Keep the public refusal
and byte-preservation test until the writer can extend history. Then accept two changes
in sequence and reopen after each. The joined and applied heads must match the returned
head, the intended titles must appear and the clean control must have no findings.

### Record folder flush after Windows publication

**Open. Resolve Wri 3 step 5 before Door writes.** Record review 350236a, finding 5, December 13, 2026.

On Windows, `Cleanup::confirm` checks the temporary name after linking the destination.
It skips the parent folder flush. On the tested Windows 11 NTFS volume an ordinary user
could flush a directory handle opened with write access. The read-only control failed
with access denied. This establishes availability on that volume only. Survival after
power loss remains untested.

Decide whether to attempt the flush or amend Wri 3 for Windows. If attempted, test that
it follows the link and precedes success. Inject failure through the disk interface and
retain the failed step and fresh inspection under Wri 6. A readable target cannot prove
durability. Keep a lingering temporary name separate from a failed folder flush.

### Record temporary name still being deleted

**Open. Reexamine before Door saves on Windows.** Owner decision on December 15, 2026.

Another program holding the temporary file could make a verified save report `write_outcome_unknown`.
"Access denied" on that name now means the name may remain. The target is still verified in full before
success. A missing folder no longer counts as proof that the name is gone, because the save may have moved
with it. Reexamine with the simulated scanner, with the machine's real virus scanner running, and
together with the folder flush (Wri 3 step 5). Expect no uncertain report for a verified save. A second,
rarer race can refuse a save before anything is written. It is true but unhelpful, and is not fixed.

### Record save cost

**Open · Brief before a document is long enough for saving to be felt.** Recorded on December 19, 2026.

Every save that writes re-reads and re-hashes the whole file and its backup, syncs to disk twice
and, on Windows, starts `fsutil.exe` up to three times to count hard links. Read from the code on
December 19, a save costs about 95 ms on a file of a few kilobytes, and the re-reading grows with
the file. The split between starting processes, syncing and virus scanning has not been measured.

The cost showed first in the tests. Several Record tests make many saves and sat near the
three-second limit, so they failed the gate whenever the machine was busy. The owner raised that
limit to six seconds on December 19, 2026. One test was also cut from eight editions to two.
The higher limit hides slowness that is real.

Decide whether the hard-link count can be checked once for each writer, or through a Windows file
call, and whether a save can verify only what changed since the last verified save. Both change
the save-safety design, so both need a brief and a ruling first.

### Observation laps run for every document

A layout needs an observation lap, an extra lap run only to see whether anything moved, only when
a page shows something the layout itself decides: a page number in a reference or a contents
list, or a footnote's room. A document with none of these is final after one lap.

Today the window does not tell the two apart. It runs its settling loop for every document, with
a limit of eight laps where the ruled limit is five, and it measures before it tests whether
anything moved (`desktop/src/book/native/combined/settlement.rs` and
`crates/studio/src/pagination/settle.rs`, read on December 19, 2026).

The owner ruled on December 19, 2026 that a document's settling need is page numbers, footnotes,
or neither, and that one whose need is "neither" is laid out once with no settling check. The
limit of five laps stays for the documents that need it. His words: "we should just be running
extra passes for these use cases, I don't want to be doing it every time." (He called a lap a
pass and a run of them a round until his ruling of December 20, 2026.)

Build the settling need and skip the loop when it says "neither". Bring the loop to the ruled
five laps and the ruled order of its stops at the same time. Until then, every document pays for
a check that only a few need.

### Two builds of the breaker

The owner ruled on December 19, 2026 that the breaker's search and its Exact scheme are each
built twice, once by each model family, and that a simple checker tries every possible set of
breaks on small paragraphs. The two builds must agree before the first rules number is frozen.
He asked for this to be marked as debt "to revisit and possibly consolidate".

Two builds are a cost that lasts. Every change to the search is made twice, and every scheme
added later raises the question again. The second build exists to test the brief and to check
the first build's answers. Once that is done, keeping both may not be worth what it costs.

Revisit when the two builds first agree on every case, and again when the first rules number is
frozen. Decide then whether one build is kept and the other retired, whether the second stays
only as a check that the gate runs, and whether a later scheme needs a second build at all when
an outside program can check it, as real TeX can check a TeX scheme. Nothing is built yet.

### Ink past a frame's edge has one rule where it needs several

The owner ruled on December 19, 2026 that printed letters may pass a frame's outer edge by
default, that a frame has a switch to keep them inside at its top and bottom, and that the
author is told when ink crosses the edge of a frame with a border or a background.

He asked for more than that one rule. His words: "we can also just make rules and error/warning
states for this too. If there is a linked next frame then it overflows obviously, if its inside
what can be absorbed. Mark as tech debt and see what we can make it do for the best user
experience."

Design the states before the switch is built. The ones he named: where a linked next frame
exists, a line whose ink will not fit goes on to it; where the excess is small enough to be
absorbed, it is absorbed and nothing is said. Still to work out: what "can be absorbed" means
for ink, as a stated amount; which cases are a warning and which an error; what happens in the
last frame of a story, where there is no next frame; and how each state is shown. Nothing is
built yet.

### Line spacing has a refusal where it should have states

The owner ruled on December 19, 2026 that a leading or a set gap which would put a line on or
above the line before it is refused when it is entered; that lines merely close enough for
their letters to overlap are drawn as set, with a quiet mark; and that an old file holding a
refused value is placed and reported. His condition: "don't allow us to lose any functionality
like the stacked headline, write states and keep it as tech debt to revisit later."

So no effect a designer can get today may be lost. Tight leading with overlapping letters, as
in a stacked headline, must keep working. Write the states out before this is built: ordinary;
close; on top or backwards; and found in an old file. Say for each what the author sees.

Revisit the refusal itself. A pitch of nought, or a negative one, is refused under this ruling.
If a wanted effect turns out to need one, such as one line printed over another on purpose, the
refusal should become a state with a warning. Decide that when display type is first tried on
real pages. Nothing is built yet.

### Indents beside a picture are ruled without having been tried

The owner ruled on December 19, 2026 that when a paragraph's indents leave too little room in
a strip, only the widest band is considered; the strip is passed over; the text goes on to
the next linked frame when no strip fits; and a line that can never fit is drawn with its
indent cut down, and flagged. He added: "revisit once we get the rest of the program going to
test use cases."

The ruling was made on paper. The other choice was to try the strip's next-widest band
before passing the strip over, which uses more of the room but can put neighbouring lines on
different sides of a picture. Try both on real pages with pictures of several widths once
text wraps round pictures in the window. Decide then whether the choice of band becomes a
line breaking preset field. Nothing is built yet.

### A frame's title is ruled only as far as its tie to the frame

The owner ruled on December 19, 2026 that a title belonging to a frame is its own box, tied
to that frame, and not part of the story's text. On whether the story's text wraps round the
title where the two overlap, he said: "B/C, I think this will be easier to play with when the
pages are more editable."

So the tie is ruled and the wrapping is not. The proposal is that an overlapping title is an
obstacle like a picture, under the same wrapping rule and the same states, which needs no new
machinery. Try it once frames and their titles can be moved about in the window. Also open
until then: whether a frame may have more than one title, and what moving, copying and
deleting a frame does to its title. Nothing is built yet.

### Running out of frames is ruled without having been tried on headlines

The owner ruled on December 19, 2026 that a paragraph which can only be partly placed is
broken as a whole, and the lines that fit are placed, so that adding a frame never moves the
lines already there. He added: "mark as tech debt to revisit on headlines."

The cost shows in short display text. With room for one line 10 wide and words of 6, 3 and 3,
the best whole paragraph puts the first word alone, so one word is placed where two would
fit. A check on December 19 found this under the headline preset and not under the body
preset. Try headlines on real pages. Decide then whether "fill the room" becomes a choice in
a line breaking preset. Nothing is built yet.

### "Balanced" does not yet balance

Every paragraph saves one of three values for how it is broken. One is called balanced and is
meant for headings. Today's code breaks the paragraph as a whole under that name and lets the
last line be a quarter empty. It does not even the lines.

The owner ruled on December 19, 2026 that from the first rules number the value means a
whole-paragraph break with the paragraph's own numbers for unjustified text, and that a
heading's lines are evened by the Headline preset's charges. He added: "mark as tech debt to
try balancing on headlines."

Charges alone do not promise even lines, so a heading may still come out uneven under a
setting called balanced. Try headings on real pages, in the same trial as the entry above.
If the preset does not even them, build a true balancing search, as InDesign's Balance Ragged
Lines does. Nothing is built yet.

### Profiles for other programs are an aim, not yet a design

The owner's aim, in his words of December 19, 2026: "It's not just tex, we want to be able to
make profiles for any typesetting language, so we can import and exactly copy them too.
indesign, typst, all of them." He asked for it to be kept as an aspiration and not ruled.

What is ruled that day: the search asks a scheme eight questions, so a scheme can match its
original exactly; the TeX scheme matches real TeX on a stated subset, is built once before the
first rules number is frozen, and is proved against real TeX.

What is proposed and not ruled:

- A profile names its target program and version, and states its level: exact and proved;
  imitation by presets; or "as set", where import carries the original's line endings in as
  fixed lines until the author edits the paragraph.
- TeX can reach exact. Typst can reach exact one version at a time, but it appears to score in
  floating-point numbers, which the core forbids, so matching it needs a ruling of its own.
  InDesign and Quark do not publish their methods, so they can reach imitation and "as set"
  only.
- The TeX target is Knuth's original, as its source file defines it.
- An exact profile is proved against the real program, run as a developer's tool, with its
  answers saved in the repository so the gate never needs the tool. Whether such a tool may be
  installed is not ruled, and any download is asked for at the time.
- Each new profile starts with a paper like `docs/plans/SCORING_SCHEMES_ON_PAPER_2026-12-19.md`,
  since the eight questions were found from TeX alone. Typst's paper has not been written.
- Matching a page needs the same pieces as well as the same breaks, which is separate work on
  the measurer for each program.

Revisit when the TeX scheme is about to be built.

### The window has no stated scale

The guide's unit is the grid step, 50,800 to the point (`crates/numbers/src/length.rs`). The
window does not use it. It stores plain counts in the same `Length` type and treats one count
as about one screen pixel at full size: its page is 640 by 840, a 14-point font is stored as
14, and a frame 240 wide is stored as 240. No code says what size one count is. Read by the
guide's rule that frame is about five thousandths of a point across. Read on December 19, 2026
from `desktop/src/paper.rs`, `desktop/src/display.rs` and `desktop/src/font/composition.rs`.

The window's text engine works in steps of 1/10,240 of a count and brings line stops back to
whole counts by a named rounding, `line_place`. Other conversions there divide with no name:
a glyph's advance (`desktop/src/font/raster.rs` 93), tab stops, and a title's width. The old
breaker in the window scores lines in floating-point numbers.

The owner ruled on December 19, 2026, in the words "B now, A as the stated destination":
one window count is exactly one point, which is 50,800 guide units; everything new, the
breaker first, works in the guide's unit, with counts multiplied going in and answers kept
fine and turned into pixels only when drawn; and the window's full move to the guide's unit,
with real paper sizes, is the destination.

That move is the debt. Do it before the save is promised to anyone outside. It touches page
sizes, every frame and picture rectangle, font sizes and the test documents. Not yet read:
whether saved documents hold counts in places the guide says are guide units. If they do, the
move converts saved files, which costs little while there are no outside documents. The
unnamed divisions above need names under N3 at the same time, and the old breaker's
floating-point scoring goes when the new breaker replaces it.

Two more findings of the same day, both for the step where text wraps round pictures. No font
rise or fall is read anywhere: the window reads only a font's whole height, and Document's
only rise-like figure is eight tenths of the size for every font. And no live code hands a
picture to a frame: every frame is built with an empty list of obstacles, the window may not
use shape work, the door offers no way to describe a picture, and a picture has no saved
setting that says text avoids it.

### The full check runs on every layout

The owner ruled on December 19, 2026 that the full check of a landed result runs in every
build and on every path, including the one that hands back a whole kept answer at once. His
words: "A for now, possible run at snapshots and saves later."

The check proves a layout is sound in structure. It does not prove the breaks are the best.
Its cost while typing has not been measured. Measure it once the new breaker is in the window.
If it is too slow to run on every layout, run it at snapshots and at saves, as he suggested,
and keep a shorter check between them. Until then it runs always.

### The pieces of a paragraph are ruled on paper

The owner ruled on December 19, 2026 that a paragraph reaches the breaker as a row of four
kinds of piece: a box, glue, a break point and a tab; that a line may end only at a break
point the measurer supplied, so glue alone never grants a break; and that the give letters
have is carried on the boxes. His words: "A, but we will revisit later, tech debt it."

The four kinds are fixed into the first rules number, since they are what the search reads.
Revisit them before that number is frozen, once the measurer has made pieces from real text.
Look at whether four kinds are enough for tabs, inline pictures, hanging punctuation and
letter spacing; whether the TeX scheme's paragraphs can all be expressed in them; and whether
anything had to be bent to fit. Nothing is built yet.

### The measurer is still in the window

The owner ruled on December 19, 2026 that the breaker is a new part which may use Numbers
alone, and that the measurer stays in the window for now. His words: "A, but revisit later,
tech debt it."

The breaker gives the same answer for the same pieces on every machine. The measurer does not
yet carry that promise. It reads font files and uses outside shaping code, and it sits in the
one part still outside the gate's stricter rules, so the pieces it makes can change when a
library changes. Revisit when the breaker is working in the window. Decide then whether the
measurer moves into the core, which is a ruling on outside code under H14, and whether the
breaker's row in the parts table needs anything beyond Numbers. Nothing is built yet.

### The comparison of the old breaker with the new rests on a list made on paper

The owner ruled on December 19, 2026 that the old and new breakers are compared on the same
paragraphs; that every difference is assigned to one cause on a list fixed beforehand; that a
difference which fits none is a fault; and that the dated results are kept. His words: "yes,
the list fixed beforehand, but tech debt it."

The list has fourteen causes, each from a ruling or from what the readers found in the
window's code. It was written before either breaker had been run against the other, so it may
be wrong in both directions: a real cause may be missing, and a listed one may never occur.
Revisit it after the first run. Strike causes that never appear, add any that the owner then
rules, and say for each how many paragraphs it moved. When the old breaker is removed, the
list and its results stay as the record of what changed. Nothing is built yet.

### A failed search starts again where it might have kept its work

The owner ruled on December 19, 2026 that when the whole-paragraph search runs out of budget
or finds no legal answer, the paragraph is set afresh by first fit, with six states deciding
what is relaxed and what the author is shown: found; found on the second try; out of budget;
no legal answer; a word broken by last resort; a single letter running past the edge. His
words: "yes, first fit with the six states, but tech debt it."

Starting again throws away whatever the search had worked out. The other choice was to keep
that work and finish the rest by first fit, which gives better lines at the top but is hard
to state exactly, so two builds might differ. Revisit once the breaker is built and timed.
Count how often a real paragraph falls back, and decide then whether keeping the search's work
is worth stating. The budget's number, and how much of it is held back so the fallback can
always run, are both provisional until then.

### The search contract is ruled before the search has run

The owner ruled on December 19, 2026 that ways of reaching a break are kept apart by every
difference that can change what follows: the place in the text; which line it is, until all
remaining lines are one width; how tight the previous line was; how many lines in a row have
ended in a hyphen; anything the break carries onto the next line; and any request for a line
more or fewer. Two ways may be merged only when everything open to one is open to the other at
the same cost. The Exact scheme never stops early without proof. A line squeezed past its full
allowance cannot be set. His words: "yes, rule the search contract, but tech debt it."

The contract makes the search correct at the price of work. With a hyphen limit of nine and
four classes, up to forty ways may be kept at one break. Nothing has been timed. Revisit when
the breaker is built: measure the work on ordinary paragraphs and on hard ones, and see
whether a proved early stop, or a tighter rule for merging, can be added without changing any
answer. The try-everything checker and the second build are what would show a change of
answer.

### The search's limits are guesses

The owner ruled on December 19, 2026 that the search has three separate limits: on the pieces
in one paragraph, on the ways of reaching a break kept at once, and on the work done. Work is
one unit for each line judged, counting those rejected, each extra try, and each comparison
between two ways. The search stops at a fixed point in a fixed order, so the same paragraph
falls back at the same moment on every machine. His words: "yes, rule the three limits, but
tech debt it."

The starting numbers are provisional: work 2,000,000; pieces 100,000; ways kept 50,000; and
enough held back for one first-fit pass. None has been measured. They rest on arithmetic, and
the plan's earlier worst case was four times too low. A limit decides which paragraphs fall
back, so it changes lines and belongs to the rules number. Measure all three on real and on
deliberately hard paragraphs once the breaker is built, and settle the numbers before the
first rules number is frozen.

### Letters give nothing, and the firm limits are untried

The owner ruled on December 19, 2026 that the line breaking settings have two kinds of limit.
Firm ones
are never crossed in any state: how far spaces and letters may shrink, how far letters may be
stretched, and the line's edge. Soft ones are crossed only in the ruled states, when no legal
answer exists or the author asks "must": a space's stretch, and the loosest line the settings
allow. When one source of give reaches a firm limit, what is left is shared among the
sources that still have room, and the line is scored by what can be drawn. He also ruled that
in the first build letters give nothing, so only spaces stretch and shrink. His words: "yes,
rule both, but tech debt it."

The pieces keep a place for letter give, set to nought. The proposed limit on stretching
letters, two in a hundred, comes from one study of readers and has not been tried on a page
here. Without letter give, justified text in narrow columns shows wider gaps and more
paragraphs reach the state of no legal answer. Try letter give on real pages, in narrow
columns especially, before the first rules number is frozen, since switching it on changes
lines. Decide then its limit and whether tightening letters is firm at the same figure.

Letter give was built on December 27, 2026 (`docs/handoffs/BREAKER_ADDENDUM_5.md`), and tried
on real type beside today's lines at the limits today's engine has: a gap opens by up to 1/80
of the type size and closes by up to 1/125. Both ways are firm. Still to do: try it on whole
pages in Verity's window, and rule the limits by eye. The two in a hundred was not tried.

### The names an author is told are fixed before any state has been seen

The owner ruled on December 19, 2026 that the engine's answer carries the method used and, if
it fell back, the reason, each under a name fixed before any code uses it; that an overrun
line is placed and reported, not refused; and that `line_place` is the ruled name for rounding
a position along a line, to the nearest, taken once from the running total, with sharing by
weights rounding under it. His words: "yes, rule both, but tech debt it."

The names are for states that have only been described: the search found its answer; found
on the second try; first fit by choice; out of budget; no legal answer; a word broken by last
resort; an overrun; forced. Their spellings are the lead's to settle with the word keeper. A
published name is hard to change once it is in a saved proof. Revisit after the comparison of
the old breaker with the new: check that every state met has a name, that no name went
unused, and that an author understands each one. Settle them before the first rules number
is frozen. Today Placement refuses an overrun and the answer has no field for a method.

### The guide carries three of twenty-five owed amendments

The owner ruled on December 20, 2026 that three amendments go into the guide for the first
build step: five words in section 2 (shortfall, give, strain, badness, weight); two additions
to N3 (`line_badness`, and sharing a length by weights under `line_place`); and one sentence in
the build order, that Numbers is extended before the breaker is begun. His words: "yes, rule
the three, but tech debt it."

The other entries of `docs/briefs/GUIDE_AND_ROSTER_AMENDMENTS_DRAFT_2026-12-19.md` are owed
and not ruled. Until each is, the guide says things his rulings have outgrown: that the engine
chooses a line's frame; that a docket has one text; the retired typesetter's name in S3, S7
and S10; "round" and "pass" where he ruled lap and observation lap; and the roster's "one
build is then kept" for twin builds. Bring each group to him before the step that first leans
on it, as the draft's "When" lines say. Nothing may be built against a passage that a ruling
has outgrown.

One reading is the lead's own. The ruling of December 10, 2026 said a new rounding cause is
ruled with the part that first uses it and built then. The lead reads the two Numbers
operations as the first piece of the breaker's own work, so that ruling is kept. The owner
was told this reading when he ruled the three.

### The two line operations in Numbers are ruled before either is built

The owner ruled on December 20, 2026 the eight points the planner raised for the first build
step, as recommended. His words: "yes, rule the eight, commit and push, but tech debt it."

The operations are `line::badness` and `line::share_by_weights`. Badness takes the strain as
an exact ratio, so a give of nought never reaches Numbers. A strain below nought is scored by
its size. At the ceiling of 10,000 the true loss is handed back. The strain's top and bottom
may reach 2^37 steps, refused past that as `strain_range`. Sharing hands back each place with
its own loss. Weights that cannot share are refused as `no_weight` or `weight_range`. And the
running total governs: ten among three equal weights is 3, 4, 3, where the Numbers brief's
section 7, ruled on December 10, 2026, gave 4, 3, 3 by largest leftover fractions. That
earlier contract is withdrawn and the brief is owed the amendment, which is the task list's
task T2.

The lead's recommendation, which he said yes to as a whole, also held that the pieces carry
TeX's kinds of stretch from the first build, since adding them later would reopen both builds
of the search. He did not speak of that point himself; this is the lead's statement of what the
recommendation held. It is built ahead of need.

Revisit when both builds of the two operations agree. Check that the names read well in the
breaker's code, that `strain_range` has never refused in practice, and that nothing in Numbers
or the seam still relies on the withdrawn 4, 3, 3. Revisit the kinds of stretch when the TeX
scheme is built: if it does not use them as built, take them out before the first rules
number is frozen. The plans are `docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md` and
`docs/plans/BREAKER_LAYERING_2026-12-20.md`.

### Section 3.9 of the Numbers brief carries workings the owner did not word

The owner said yes on December 20, 2026 to section 3.9 of `docs/briefs/NUMBERS_BRIEF.md`,
which holds the two line operations as statements Lin 1 to Lin 8. His words: "yes, commit and
push, but tech debt it." Both builders of the first build step work from it.

Most of 3.9 is what he had ruled. Ten points in its closing list are workings of the
planner and the brief writer that he did not word. That he was shown them is the lead's
statement. They are: the limit is on the ratio in lowest terms; `strain_range` is checked
first; the bounds and the form of the ceiling test; that badness never lands on an exact half;
that the loss at the ceiling is always below nought; that a total may be of either sign; that
weights in one proportion give the same places; that no place is refused; that a weight below nought is `weight_range` even
where the others are nought; and two worked rows added after a check. A checker confirmed
each by exact fractions. Both builds of the operations have since been compiled and run, and
agreed on 608,534 seeded inputs. The closing list also holds an eleventh point, the proposed
sentences of the three refusals, which the next paragraph covers.

Still his to do: the one-line sentences of the three new refusals are proposed wording, and
the guide has him word what an author reads. Revisit when both builds of the operations
agree: if either builder had to decide something 3.9 does not say, 3.9 was loose there, and
the point comes back to him. The exact types are written into 3.9 once the interface has
been compiled, which is task T5 of `docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`.

### Three meanings of "place", and words ruled into the guide in passing

The owner ruled on December 20, 2026 that a place where a line may stand is a **slot** in the
briefs, as the code's `Slot` already has it; that "size" stays in the meaning of badness and
is defined as a number without its sign; and that the guide's word list gains share, place
along a line, ceiling and size. "Line" and "range" are left as ordinary words, though the
word keeper found that six proposed names lean on them. His words: "yes, rule slot, size and
the four words, but tech debt it."

"Place" still has two meanings in Numbers: a decimal's places, and a place along a line. They
are told apart only by their setting. H10 says a name is a plain word from section 2, and
"line" and "range" are in ruled names without an entry there, so the rule is applied more
loosely than it reads. Revisit when the word keeper reads the kept build of the two
operations: if a reader of the code mistakes one "place" for the other, rename one; and
decide then whether H10 means every word of a name or only its terms of art.

### One build of the line operations is kept on a close call

The owner chose on December 20, 2026 to keep the Claude builder's build of `line::badness` and
`line::share_by_weights`, and to throw the other family's twin away once the kept build is
committed. His words: "yes, keep the Claude build, but tech debt it." That was a yes to the
lead's recommendation as a whole, which also proposed that no special handling is added for
a list of places that cannot be given memory, and that no case pins the wording of the three
new refusals' sentences until he has worded them. He did not speak of either himself. The
review by the other family raised the memory question again on its own; a checker found the
planned use is held to about 100,000 weights by the breaker's limit on pieces.

The two builds gave the same answer or refusal on 608,534 seeded inputs and passed the same
cases, so the choice rests on how the code reads. A Claude reader preferred the Claude build
at about 60 per cent and called the two close. The reader knew which build was which, and is
of the builder's own family, so the preference is weak evidence. Four things are carried
across from the twin: accurate used-by lines in `rounding.rs`; bound comments written beside
the steps; constants kept local, with the limit written as two to the power 37; and the
used-by lines both builds left stale in other files.

Revisit at the review by the other model family (task T21): if it finds the kept build
harder to follow or less safe than the twin was, say so to the owner before the step closes.
The twin's worktree is kept until the kept build is committed.

Two smaller debts from the same step. The planner's task list named three existing test
files that needed lines where five did, and both builders worked round it the same way: a
task list for a part with tables of its public names should be checked against those tables
before the builders start. And the twin's checked-in hook points at the main checkout's guard
launcher, not its own worktree's, so the twin's guard runs from `main`'s copy: mend the hook's
path before the next twin build.

### The proofs of the line operations have three soft spots

The owner said on December 20, 2026 to put the record of the first build step on `main`
before the review: the comparison of the two builds, the list of planted faults and the
hand-off for the review. His words: "yes, commit and push, but tech debt it."

Three things in that record are weaker than they read.

- **Three sentences are unguarded.** The one-line sentences of `strain_range`, `no_weight` and
  `weight_range` are proposed wording. No case reads them, so three planted faults that
  changed them were caught by nothing. Pin them with a case once the owner has worded them.
- **The comparison of the two builds lives outside the repository.** Each build wrote its
  answers for 608,534 seeded inputs through a scratch program of the lead's, and the two files
  were compared. The case writer's scans check answers against its own reckoning and write no
  file. So the comparison cannot be run again from the repository. If a twin build is made
  again, the program that writes the answers belongs with the cases.
- **One gap was first reported closed when it was not.** A planted fault in the order of
  sharing's checks was caught only by the seeded scan. The lead described the missing case
  wrongly, and the first five rows added did not catch the fault. Four more did, and the lead
  planted the fault again to prove it. A row added for a planted fault should be shown to
  catch that fault before the list says so.

Revisit when the review by the other model family is in, and before the step is closed.

### One Undo, and bursts of typing, are ruled before either is built

The owner ruled on December 20, 2026 that there is one Undo order across text, pictures,
formats, values and scripts, with typing joined to it in chunks. His words: "We need to
figure out how to group text undo into the main undo in chunks, which is probably just what
the other programs do. I just dont want to be saving every letter press." He then ruled the
details, which were the guide's open ruling 3: "yes, rule the burst rules, but tech debt it."
They are now in R5.

Today the window keeps two histories, one for text and one for artwork, so the one order does
not exist. Merging them is the work, and it touches how history is saved, since Undo must
still work after a reopen. Read how the two are kept before anyone plans it.

Two numbers are provisional: the pause that closes a burst, started at one second, and the
size limit, started at about 200 letters. Neither changes what must be kept for good. Set them
once the owner has typed with them. The recovery note for an open burst is a new file written
while a document is open, so the save-safety watch reads its design before it is built.

### Where a script is run from is ruled before the Docket's part is known

The owner ruled on December 20, 2026 that in the alpha the numbered captions script is run
from the window, with a preview he accepts, after it has first been proved from the command
line. His words: "yes, run it from the window, but tech debt it because part of it may live
in the docket too."

So the ruling fixes where he runs it, and not where every part of it lives. The Docket is
where typed values, formulas and functions are written today. Some of a script, its inputs,
its source or its preview, may belong there and not in a separate window panel. Nothing is
designed, and no way of running a script has been chosen (guide open ruling 8).

Revisit when the script host's brief is taken up: decide what of a script is written and
shown in the Docket, what the window adds, and whether running one from the Docket is the
same act as running it from the window. The plans put the window's preview at build-order
step 10, so this ruling pulls that work forward.

### The alpha has no speed number

The owner ruled on December 20, 2026 that no speed number is set for the alpha now. Each
speed test is measured at 4, 40, 400 and 4,000 pages and recorded, and budgets are set from
those measurements afterward, as guide rule P5 says. His words: "yes, measure first, but tech
debt it."

So the alpha's speed tests pass by being run and written down, which a slow program also
passes. Until budgets exist, the measurements are judged by him at the window. What is owed
before anything can be measured: the November scorecard brought into the repository, since
the comparison cannot be run again from here today; typing timed with the full check on every
layout; a long paragraph timed through the new search once it is built; and a save of the
alpha's document timed, where only a figure read from the code exists. Set the budgets when
all four are recorded, and before the alpha is called ready.

### The alpha's two import forms are chosen before either importer has a brief

The owner ruled on December 20, 2026 that the alpha's CAD importer reads DXF and its notebook
importer reads a Jupyter notebook. His words: "yes, DXF and Jupyter, but tech debt it." He had
ruled just before that the CAD importer brings in editable flat geometry, with a view of a
solid model open for later: "B and open to c later."

Both forms were chosen on paper. No importer has a brief, and no DXF or notebook has been read
by this code. DXF has many versions and programs write loose files, so what is refused by name
is unsettled. DWG, which most drawings are kept in, is left out. A notebook whose plot was
saved only as a picture of dots gives Verity only that picture, and other notebook forms would
need Verity to run code, which waits on guide open ruling 8.

Owed from editable geometry and not ruled: what happens to edits made in Verity when the CAD
source is updated, whether a dimension comes in live or as lines and text, and which entities
are mapped with which named rounding.

Revisit when the importers' brief is drafted, and again once a real drawing and a real
notebook of the owner's have been brought in: decide whether DWG and a second notebook form
are needed, and what the solid model view would take.

### An equation's source is LaTeX math before any equation has been laid out

The owner ruled on December 20, 2026 that an equation's kept source is LaTeX math, read from a
stated list of commands. His words: "yes, LaTeX math with a stated list, but tech debt it."

The ruling fixes the written form and nothing past it. No list of commands exists. Laying an
equation out is a part of its own that has no brief: the rules for fractions, roots and
scripts, and a font made for mathematics. What the importer shows for a command outside the
list is unsettled (guide rule I3). How an equation is tied to a value so its shown result
follows waits on guide open ruling 8. MathML is expected as something written for readers, in
the accessible PDF and the EPUB, and that is not ruled.

Revisit when the equation part's brief is drafted: fix the list from the equations in the
owner's own handouts, decide whether the layout follows TeX's rules exactly as the TeX scheme
does for lines, and decide what is written for readers.

### The first package is chosen before the rules for packages are ruled

The owner ruled on December 20, 2026 that the package which makes the return trip of guide
rule X14 is one that owns a plot's display options. His words: "yes, the plot's display
options, but tech debt it."

The package part's brief is unruled, and nothing of it is built. The choice was made because
it is small, and it proves one thing: data a program cannot read comes through that program
unharmed, beside a last-drawn picture. It does not prove that an importer can live outside
the core, which guide rule G5 asks of formats and CAD import. The alpha's importers are
therefore built before anything shows they can be packages. The owner also ruled the same day
that alpha files always open later by converting, so a package's saved data must convert too,
and the upgrade leg of the trip is the first proof of that.

Revisit when the package part's brief is ruled, and again after the trip has passed: decide
which importer becomes a package first, and what moving it out of the core takes.

### Page deletion is ruled on before its checks have run on the real file

The owner ruled on December 20, 2026 that deleting a page is switched on in the real file for
the alpha, once its checks have been run against the real file. His words: "yes, switch page
deletion on after the checks, but tech debt it."

Today deletion is switched off in the real file and works only in the trial copy, where alone
its checks (C8c) have run. The ruling says when it may be switched on, and not what "a page
with authored work" means in every case: a page holding only a frame's title, a page number,
or an empty frame the author drew is not settled. Whether an empty page is removed without
asking, or only when the author deletes it, has not been tried. The owner ruled the same day
that alpha files always convert, so a deleted page's identity must never be given to another
page in a saved file.

Revisit when the checks are moved to the real file, and again once pages are editable enough
to try it on a handout: decide what counts as authored work on a page, and whether empty
pages are removed as text shrinks.

### The breaker's ranges are sizes chosen on paper

The owner ruled on December 20, 2026 the four published ranges of the numbers the breaker
takes, all provisional. His words: "yes, rule the four ranges, but tech debt it." A break
point's own charge runs from 0 to 1,000,000. The last-resort charge runs from 0 to 1,000,000.
A piece's charge runs from -1,000,000 to 1,000,000, so that a scheme may reward a break; the
Exact scheme declares nought upward. Every width, stretch, shrink and tab interval runs from
nought to 2^37 units, about 954 metres.

Only the first came from the brief. The other three were the planner's proposals. None has
met a real paragraph, and the proof that no sum can grow too large under these ranges and the
limit of 100,000 pieces is owed with the build. The cap on empty slots is not set and waits
on decision 8. No scheme yet rewards a break, so the range below nought is untried.

A range may be widened later without changing an earlier answer. Narrowing one could refuse a
file that once opened, and the owner ruled the same day that alpha files always convert.

Revisit when the search has run on the owner's own documents, and again when the TeX scheme
is built: confirm the proof, set the cap on empty slots, and decide whether the TeX scheme
needs any range these do not give.

### The first build's line breaking settings are starting values nobody has seen

The owner ruled on December 20, 2026 the ten line breaking settings of the breaker's first
build, with their ranges and starting values, all provisional. His words: "yes, rule the ten
settings, but tech debt it." They are: the way of searching (whole paragraph, the paragraph's
own stored choice winning); a space's least width, 2/3; its greatest width, 3/2; the loosest
strain allowed, none; the line charge, 10; uneven neighbours, 3,000; a lone last word, 2,500;
the last line, free; the last-resort charge, 1,000,000; the work limit, 2,000,000.

None has been seen on a page. Two are the planner's proposals: the last-resort charge sits at
its cap because the brief says it is "to be set by eye", and the work limit's ceiling equals
its starting value so it can be lowered and not raised until it is timed. No setting is shown
to the author or saved in this build, and the last line's third choice, free down to a
fraction of the width, is left out.

Revisit at the comparison of the old breaker with the new, when the numbers first act on real
paragraphs: judge each by eye, set the last-resort charge, and time the work limit. Revisit
again before presets are saved, since a starting value then becomes part of a rules number.

### The breaker's refusals are named before one has been given

The owner ruled on December 20, 2026 the breaker's four refusals. His words: "yes, rule the
four refusals, but tech debt it." They are `width_out_of_range`, for a width, stretch, shrink
or tab interval outside its range; `no_widths`, for a question that gives no line widths;
`setting_out_of_range`, for a line breaking setting outside its range; and a fourth for a
scheme that declares a number outside what it said it would use. A Numbers refusal is passed
on under its own name.

Only the first name came from the brief. The fourth's meaning is ruled and its spelling is
not: the planner wrote `scheme_out_of_range`, and the word keeper has read none of the four.
That fourth refusal marks a fault in Verity, not in a document, and nothing yet says how it
is told apart from a refusal an author can act on. No sentence for an author is written for
any of them.

Revisit when the word keeper has read the breaker's names, before the crate is built, and
again when the first refusal is shown in the window: settle the fourth spelling, write the
sentences, and decide how a fault of Verity's own is shown.

### The breaker's small rules leave out line breaks inside a paragraph and settable tabs

The owner ruled on December 20, 2026 the small rules the brief left to the planner. His
words: "yes, rule the small rules, but tech debt it." Several spaces in a row make one break
point, after the last of them. Spaces at a break that is taken take no room, at the end of
the line or the start of the next, and the window keeps where they are. No room is kept for
the caret. An empty paragraph is one line with no pieces. A forced break stands only at the
paragraph's end. A tab moves to the first stop strictly after where it starts, with stops
every 48 points from the line's start; spaces before the last tab on a line neither stretch
nor shrink; a line may break before any tab.

Two things are taken away for now. A typed line break inside a paragraph does not exist, so
an address or a poem needs a paragraph for each line. Tab stops cannot be set, and the 48
points is the earlier build's number, where other programs use 36. A tab that lines up on a
decimal point is not built. The caret drawn past a full line's edge has not been seen.

Revisit when the window types into the new breaker: try the caret at a full line's end and
spaces typed at a break. Revisit again when line breaking settings are shown to the author:
add the typed line break and tab stops the author sets.

### Ragged text is judged by a fraction nobody has seen

The owner ruled on December 20, 2026 that a line which is not justified is judged by its
shortfall over a fixed fraction of its width, with its spaces neither stretching nor
shrinking, and that the fraction starts at 3/10. His words: "yes, rule ragged text at 3/10,
but tech debt it." The setting runs from about 1/5 to 1 and is provisional.

The 3/10 is the earlier build's number. It has not been judged on a page, and the lower end
of the range is written "about". A smaller fraction holds the edge closer and takes odder
breaks to do it; a larger one lets the edge wander. The meaning ruled for "balanced" is a
separate matter and does not use this number.

Revisit at the comparison of the old breaker with the new: look at ragged paragraphs of the
owner's own at several fractions, fix the range's lower end, and decide whether headlines
want a number of their own.

### The comparison's list grew by three before the comparison has run

The owner ruled on December 20, 2026 that the list of causes for the comparison of the old
breaker with the new gains three, making seventeen. His words: "yes, add the three causes,
but tech debt it." The three: letters give nothing in the first build; the stored value
"balanced" has its ruled meaning, where the old breaker scores a line by its slack over its
width; and the old breaker's silent limit of 300 break points. A cause is accepted for a
paragraph only when it is shown to account for the difference. This adds to the entry "The
comparison of the old breaker with the new rests on a list made on paper".

The first cause touches nearly every justified paragraph, so it could hide a real fault. How
a cause is shown to account for a difference is proposed and not built: for letters, the new
breaker run a second time with the letter give allowed for. No such check is designed for the
other two. The list was fixed beforehand and has now been changed once, on paper.

Revisit when the comparison first runs: count how many paragraphs each cause explains, check
that the first is never the only evidence for a paragraph, and bring any further cause to the
owner by name before it is added.

### The window's roundings borrow two causes that were named for other work

The owner ruled on December 20, 2026 the causes of the window's three roundings. His words:
"yes, rule scale and line_place, but tech debt it." A glyph's advance brought from the font's
units to guide units is rounded under `scale`. A space's give and the ragged give, made whole
from fractions, are rounded under `scale`. Places brought back from guide units to window
counts are rounded under `line_place`, as today.

No new cause was made, because a new cause reopens Numbers, which is built twice. The price
is a coarser trace: a glyph's advance and a scaled picture share one name, so the cause alone
cannot pick out every advance that was rounded. The advance is the rounding the match with
TeX depends on, and its rule is to the nearest, once for each glyph, never on a running
total. Nothing yet checks that rule. The third rounding should shrink when the window moves
to guide units (entry "The window has no stated scale").

Revisit when the measurer moves out of the window (entry "The measurer is still in the
window"), since Numbers is opened then: decide whether a glyph's advance gets a cause of its
own, and prove the advances against TeX's before the TeX scheme is built.

### How a fallback and an overrun are shown is ruled before a mark has been drawn

The owner ruled on December 20, 2026 that a fallback and an overrun are shown by a mark in
the margin beside the paragraph. His words: "yes, rule the margin mark, but tech debt it."
As put to him: the two fallbacks (`fell_back_out_of_budget`, `fell_back_no_legal_answer`) are
quiet notes, and a last-resort break and an overrun are warnings, the overrun the stronger.
Pointing at the mark shows one sentence. Nothing prints.

The window drew no such mark until January 1, 2027, when a first one was built for fallbacks
alone (entry "A line the breaker cannot set is filled another way and nobody is told"). A
last-resort break and an overrun still have none. The mark's look, its place when a paragraph crosses frames or
pages, and what happens when one paragraph has several findings are not designed. The four
sentences are the lead's proposals and the owner has not worded them. There is no list of
findings to go with the marks. The mark will be the place later findings are shown too, an
overflowing frame or a missing font, and that wider use has not been ruled.

Revisit when the first mark can be seen on an editable page: settle its look and the four
sentences by eye, decide whether a list of findings is wanted beside the marks, and rule what
else may use the mark.

### Sixteen of the breaker's words are ruled before the crate that uses them exists

The owner ruled on December 20, 2026 sixteen words for the guide's word list, with the
meanings put to him. His words: "yes, rule the sixteen words, but tech debt it." They are
piece, box, break point, tab, class, charge, cost, scheme, search, way of searching, try,
memory, tie order, fallback, last-resort break and overrun.

The meanings were written by the lead from the brief and the word keeper's read, and the
owner did not word them. No code uses them yet. "Charge" and "cost" are close in everyday
speech and are kept apart only by their meanings: a charge is one item added, a cost is one
line's whole sum. Four further matters were left for separate rulings: glue, score, the name
for what the breaker is asked, and three words the planner coined. The word keeper also found
names in the plan that use a ruled word in a second sense, and those are not yet renamed.

Revisit when the breaker's interface is first compiled, and again when the owner reads the
crate's comments: check that each word is used as defined, and that charge and cost have not
run together.

### "Glue" is a borrowed word in a guide that asks for plain ones

The owner ruled on December 20, 2026 that the piece of space that may stretch or shrink is
called glue. His words: "yes, rule glue, but tech debt it." It is entered in the guide's word
list beside piece and box.

The word is TeX's, and its own author thought "spring" would have been truer. It was kept
because the sources and the ruled brief use it, and because the plain words collide: a space
is also a character the author types, and "set gap" is a ruled word in the distributor. It is
not yet entered in `docs/WORDS.md`. The settings "space, least width" and "space, greatest
width" speak of the font's typed space and keep their names.

Revisit when the owner reads the breaker's comments, and when line breaking settings are
first shown to an author: decide whether glue stays a word for builders only, and what an
author is shown in its place.

### Score and badness are two words kept apart by one sentence

The owner ruled on December 20, 2026 that score and badness are two words. His words: "yes,
rule score and badness as two words, but tech debt it." Score is the general word: how a
scheme rates one line on its own scale, before any charges. Badness is one particular score,
the exact formula in the guide, which the Exact scheme uses. Every badness is a score, and
not every score is a badness.

People who write about this method say badness for any such rating, and TeX's own word for
its rating is badness too. So the TeX scheme's score will be called "TeX's badness" by every
source a builder reads, while the guide keeps badness for the Exact formula alone. Nothing
yet names the TeX scheme's score, and no code has had to hold the two apart.

Revisit when the TeX scheme is built: name its score, and check that no comment, test or
finding says badness where it means another scheme's score.

### "Request" is ruled for what the breaker is asked, and the plan still says "question"

The owner ruled on December 20, 2026 that what the breaker is asked for one paragraph is
called a request. His words: "yes, rule request, but tech debt it." It holds the paragraph's
pieces, the widths of its lines, its settings and its scheme. The eight questions a scheme
answers keep that name.

The plan and the layering still call it the question, in names such as `Question`,
`Question::new` and `QuestionParts`, and none is renamed yet. The guide also uses "request"
in its ordinary sense for what is sent to the door. The two are the same sense, something
asked of a part, but nothing says whether a request to the door and a request to the breaker
are one kind of thing in code. "Answer" is used as a word and has no entry in the guide.

Revisit when the planner renames the breaker's names, before any order is written: check
that no "question" is left for the bundle, enter "answer" in the guide, and decide whether
the door's requests and the breaker's share anything but the word.

### Three builders' words replace three the planner coined

The owner ruled on December 20, 2026 three words. His words: "yes, rule the three words, but
tech debt it." Standing give is the give a line has of its own, whatever is set on it; the
planner had called it the background. Line facts are what the search tells a scheme about one
line; the planner had called them facts. Declaration, the planner's word, is kept for what a
scheme states about itself before it is used.

The plan and the layering still use the planner's names, such as `Width { width, background }`
and `Facts`. Standing give has one case so far, ragged text, and it is not yet said whether a
justified line may have one too, or how a standing give and the glue's give are added. What
line facts hold is listed in the plan and not ruled item by item.

Revisit when the planner renames the breaker's names, and when the breaker's interface is
first compiled: rename the three, and rule what a standing give adds to when a line has glue
that stretches as well.

### The breaker's refusals were respelled the same day they were ruled

The owner ruled on December 20, 2026 that the breaker's refusals follow the short pattern
Numbers uses. His words: "yes, rule the short pattern, but tech debt it." They are
`width_range`, `setting_range`, `scheme_range` and `no_widths`. This replaces the long
spellings ruled earlier the same day and recorded in the entry "The breaker's refusals are
named before one has been given", and it settles the fourth spelling that entry left open.

The short form can be misread: `width_range` may be taken for the range of widths and not
for a width outside it. Numbers carries the same small doubt, and its meanings are written
beside each name. The plan, the layering and the brief still carry the long spellings.
`no_widths` is plural where Numbers has `no_weight`, because one is a list.

Revisit when the first refusal is shown in the window: check that the sentence an author
reads leaves no doubt the name could, and that every document carries the short spellings.

### The breaker's row in the parts table is ruled and not yet written

The owner ruled on December 20, 2026 the breaker's row in the parts table of guide section 9,
with the window and the stand-in engine each allowed to use the breaker. His words: "yes,
rule the breaker's row, but tech debt it." The row: Text breaker; holds boxes, glue, break
points, tabs, line breaking settings, schemes and the searches; whole numbers; may use
Numbers. It replaces the text engine's row. A row for the measurer is added only when the
measurer leaves the window.

Nothing is changed yet. The guide's table and the gate's own table in `xtask/src/parts.rs`
must change in one commit, with the crate, or the gate fails. The stand-in engine today has a
line breaker of its own; making it a simple measurer on the real breaker is ruled and not
planned as a task, and a fault in the breaker will then show in placement's tests. Whether
the window's measurer also needs the seam's types is unconfirmed.

Revisit when the crate is made: change the guide and the gate together. Revisit again before
the stand-in is rebuilt: decide whether placement's tests should keep one fixed breaker of
their own for telling a placement fault from a breaker fault.

### The guide's words for the text engine are ahead of the rest of the guide

The owner ruled on December 20, 2026 the word list's entries for Typst, text engine, breaker,
measurer and stand-in engine, with "placer" struck. His words: "yes, rule the six entries,
but tech debt it." The entries are in guide section 2. The wording is the draft writer's; the
rulings behind it are the owner's of December 19.

The word list now says things the rest of the guide does not. Other sections still speak of
the placer and of Typst breaking lines: the parts table, the rules on doubles (F1 to F3), the
seam rules (S1 to S10) and the build order. Until those are amended the guide disagrees with
itself. The Typst entry carries a sentence about native inserts that is true today and must
be struck when Typst is retired. The seam's entry still says "question and answer", while the
breaker's bundle is now called a request.

Revisit as each owed amendment is ruled, and again when Typst is retired: strike every
"placer" outside the word list, and bring the seam's entry into line with the words ruled
for the breaker.

### "Candidate" and "answer" are ruled, and a refusal has no word beside the answer

The owner ruled on December 20, 2026 two words. His words: "yes, rule candidate and answer,
but tech debt it." A candidate is one way of breaking a paragraph as far as a given break
point, which the search is still keeping. An answer is what the breaker gives back for a
request: the lines, and a fixed name saying how they were reached. Both are in guide section
2, with line breaking settings and line breaking preset, which were ruled earlier and had not
been entered.

The limit of 50,000 was ruled as "ways kept" and is now a limit on candidates kept; the
documents still use both phrases. A refusal is not an answer, so the pair the breaker hands
back has no single word, and the plan gives it none. The guide's seam entry still speaks of a
"question and answer" in another sense.

Revisit when the breaker's interface is first compiled: use one phrase for the limit, and
decide whether what the breaker hands back, an answer or a refusal, needs a word of its own.

### "Finding" has two senses, the breaker's and a reviewer's

The owner ruled on December 20, 2026 two words. His words: "yes, rule finding and start, but
tech debt it." A finding is something the breaker's answer reports about one line or one
paragraph, under a fixed name. A start is the break point a line begins after. Both are in
guide section 2, with "flag", which was ruled earlier and had not been entered.

The reviews also use "finding", for what a reviewer reports about the code, and the roster
has a finding checker. The two senses do not meet in one sentence today. The breaker makes a
finding and the window shows it as a flag, and nothing yet says which findings become which
flags, or whether every finding is shown.

Revisit when the first margin mark is drawn: list each finding beside the flag it becomes,
and decide whether the reviewers' word or the breaker's should change if the two are ever
confused.

### Doubles are ruled out of line breaking while the measurer still uses them

The owner ruled on December 20, 2026 the new wording of guide rules F1, F2 and F3. His words:
"yes, rule F1, F2 and F3, but tech debt it." The core computes in whole numbers except inside
shape work, and that now covers the breaker. Strict doubles are used for exactly three jobs,
and breaking text into lines is not one of them. "Typst version" in F3 became "shaping code
version".

The measurer reads fonts and shapes text with outside code that uses doubles inside. It lives
in the window, outside the core, so F1 holds today. When it moves into the core, F1 and F2
are visited again (entry "The measurer is still in the window"). Nothing in the gate yet
refuses a double in the breaker; the rule is on paper. Other sections still say otherwise:
the parts table gives the text engine strict doubles, rule H3 and section 19's opening speak
of Typst, and open ruling 6 still asks about Typst.

Revisit when the breaker's crate is made: add the check that refuses a double in it. Revisit
again when the measurer leaves the window: rule where its doubles end and whole numbers
begin, and prove a glyph's advance is the same on every machine.

### Typst still draws every technical insert, and nothing of Verity's can replace it yet

The owner ruled on December 20, 2026 the new wording of seam rules S3 and S7 and of section
11's opening sentence. His words: "yes, rule S3 and S7, but tech debt it." Just before, he
said: "WE have gotten to the point where we can stop relying on typst even more than before.
We want to match its function, but we don't have to care about it using doubles and their
exact data flow."

A reader then listed what Typst does in the code today. It does not break Verity's lines; the
window measures and breaks its own text. Typst does one job, in
`desktop/src/book/insert/typeset.rs`: it lays out a technical insert, or the Docket's data
proof, and draws each page as a picture. What it lays out, and Verity's own code cannot:
tables (column widths, merged cells, a repeating header, rules); equations; code blocks,
callouts and text blocks; charts, whose geometry Verity works out and Typst draws; and the
breaking of an insert across pages. Verity reads fonts and draws glyphs for main text only.

So "match its function" means those five kinds of layout, none of which has a brief. An
insert today is a picture of dots: it cannot be selected, searched, read aloud or printed
sharp, which the alpha's accessible PDF and print PDF both need. The equation was already
owed by the ruling on LaTeX math. S3 keeps a sentence about the window's Typst that is struck
when Typst goes. The lead reads the owner's words as also meaning a Typst profile need not
match Typst's line ends exactly; he did not say that, and it is not ruled. S1, S2, S8 and
S10 still carry the old wording, and S2 still has the engine choosing the frame.

Revisit when the importers' and exporters' briefs are drafted: write a brief for each of the
five kinds, decide the order they replace Typst in, and put to the owner what a Typst profile
must match.

### Record's twin check rests on a comparison made on December 12

The owner ruled on December 20, 2026 that the comparison of the two Record builds made on
December 12 is recorded as the Record twin check for the first save, and that a fresh twin is
decided when the saving design is taken up. His words: "yes, record the December comparison,
but tech debt it."

Record was built twice on December 12, 2026, apart: by a ChatGPT model (called Astra in the
reports) and by a Claude Fable session. The reports kept in
`verity-rebuild-worktrees\record-alpha-night` say both wrote the same two example files byte
for byte and each opened the other's files, at 4, 40, 400 and 4,000 pages. `MORNING.md` there
recommends the ChatGPT build, and the Record on `main` descends from it (commit `4776dfe`,
checked to be an ancestor of `main`). The Claude build passed 55 to 58 of 65 frozen cases and
was not chosen. Both builders' worktrees are empty now, and whether the Claude build's source
survives is not known. The lead told the owner earlier that only one Record build had ever
existed; that was true of the repository and wrong about the history.

What the comparison covers is the first save only. Title journalling, grouped changes and
everything added to Record since have one build behind them. The reports sit outside the
repository and their figures have not been run again. The owner ruled the same day that
alpha files always open later by converting, which leans on the saved form more than before.

Revisit when the saving design is taken up, and before any alpha file is kept: decide whether
Record is built a second time from the brief as it then stands (roster rule W1), bring the
December reports into the repository or state where they are kept, and write the twin check
as a case the gate can run.

### The line operations are committed before the owner has read their comments

The owner ruled on December 20, 2026 that the kept build of `line::badness` and
`line::share_by_weights` is committed before he reads its comments. His words: "yes, commit
the Numbers build first, but tech debt it." Code standard rule H11 has the owner write the
comments.

The comments on `main` are therefore the builder's, corrected three times for accuracy and
not for wording: once after the clarity read, once after the review by the other family, and
once when every "Used by" line in the eight changed source files was checked against the
code. Two words are known to be loose and were left for him: "answer" for a computed badness
in `line.rs`, and "a position along a line" in `rounding.rs`, where the guide says place.
"Ceiling" is used in the brief both for the number 10,000 and for the test that decides
whether the cap applies; the code's comment tells them apart and the brief does not. Whether
sharing should refuse by name when memory runs out is open with him too.

Revisit when the owner studies the Numbers code: he rewrites the comments, rules "ceiling",
and answers the memory question. Until then no later step should copy these comments'
wording as a model.

### One fault in the badness operation is approved as uncatchable

The owner ruled on December 20, 2026 that one surviving fault in `line::badness` is approved.
His words: "yes, approve the survivor, but tech debt it." The fault changes "less than" to
"less than or equal" in the test that decides whether the cap applies
(`crates/numbers/src/line.rs`, "replace < with <= in badness"). Its exact record is in
`.cargo/approved-survivors.txt`, beside the seven ruled on December 11.

The two forms differ only when the cube of the strain is exactly 100, which needs a fraction
whose cube is 100, and there is none. So no test can tell them apart. The lead's fault
planting found the same fault uncaught, and the review by the other family checked the
argument on its own. The approval rests on that piece of arithmetic and nothing else.

The same Deep gate run first failed for another reason, since mended: fault planting caps
lints at warnings (the lead's change of December 19), and the Numbers case that proves a
dropped rounding does not build inherited that cap. The case now starts its build with no
inherited compiler flags. Other cases that start a build of their own may have the same
weakness and have not been looked for.

Revisit if the badness formula, its cap or its factor of 100 ever changes: the argument must
be made again for the new numbers, and the record will stop matching and fail the gate until
it is. Look once, before the breaker's Deep gate, for other cases that start their own build.

### A fifth refusal, `piece_range`, was ruled when the orders were written

The owner ruled on December 20, 2026 a fifth refusal for the breaker. His words: "yes, rule
piece_range, but tech debt it." `piece_range` is given for any number a piece carries outside
its range: a width, a stretch, a shrink, a break point's own charge, a piece's charge, a tab
interval, or a letter give that is not nought while letters give nothing. `width_range` keeps
only the widths of the lines. The others stand: `setting_range`, `scheme_range` and
`no_widths`.

The planner had stretched `width_range` over a piece's charge and a letter give, which the
ruling of that morning did not name. This is the third spelling of the breaker's refusals
ruled in one day, each before a refusal had been given. Which of a piece's numbers is checked
first, when two are out of range, is the planner's reading and not ruled. The letter give's
refusal is a stopgap: it goes when letters are allowed to give.

Revisit when the two builds are first compared: check that both give the same refusal for
every out-of-range piece, and that no caller needs to know which number of the piece was out
of range. Revisit again when letters give: decide what a letter give outside its range is
called then.

### A sixth refusal, `step_differs`, guards against a fault that cannot yet happen

The owner ruled on December 20, 2026 a sixth refusal for the breaker. His words: "yes, rule
step_differs, but tech debt it." `step_differs` is given when the step a request's numbers
are counted in differs from the step the scheme declares.

The step was put into the declaration and the request the same day, as an exact ratio of
guide units, on the lead's reading of the owner's ruling that a declaration states "the size
of its step". A whole count cannot state TeX's step: one scaled point is 3,175/4,096 of a
guide unit. With one scheme, Exact, every step is one and the refusal can never be given. It
is the first refusal of a third kind, two things that should match and do not, where the
others say a number is out of range or missing. Nothing yet says how the window chooses the
step it measures in when a paragraph's scheme changes.

Revisit when the TeX scheme is built: prove the refusal is given when pieces measured for one
scheme are handed to the other, and rule how the window measures a paragraph again when its
scheme changes.

### The meaning of "request" was changed to fit the interface the day it was ruled

The owner ruled on December 20, 2026 a changed meaning for "request" in the guide's word
list. His words: "yes, rule the request's meaning, but tech debt it." A request is now a
paragraph's pieces, the widths of its lines and the settings the search reads; the scheme is
handed over beside it. That morning's entry had the scheme and all its settings inside the
request.

The change follows the interface, where a scheme is a swappable part handed to the breaker
beside the request, so one request can be tried under several schemes. So settings now live
in two places: those the search reads, in the request, and those a scheme reads, in the
scheme. Which setting is which is the plan's division and has not been put to the owner one
by one. The entry for "line breaking settings" still speaks of one table of named fields.

Revisit when line breaking settings are first shown to an author, and when the TeX scheme is
built: check that an author sees one table whatever the split inside, and that no setting
has to move from the request to a scheme or back.

### Visiting a page can apply pending edits

**Current evidence.** [Slice 15](reviews/REPAIR_15_VISIT.md) verifies the post-command visit and a guarded Undo offer while the accepted Add remains current. The Pages panel, Page Up and Down, Assets and automatic return passed the recorded comparisons before and after the change. Keep the independent routes open for broader coverage of reflow, changed targets, pending work and failures. Keep direct sheet activation, outline and search jumps and history replay under TD69. They were outside the before and after comparisons. The original observation follows.

**Open · Check during Repair 1 (C14, C17 and C08).** At `48e8271`,
[`App::visit`](../desktop/src/book/scroll.rs#L333) changes the active page and view,
then calls [`Book::publish`](../desktop/src/book/saving.rs#L5). That call can apply
pending edits in memory, capture artwork history and run pagination. A visit can
therefore report an error after the view or publication has already changed.
[`page_action`](../desktop/src/book/pages.rs#L116) also calls `publish` before and
after changing page order, then visits the result. Retrying Add Page after a failed
visit risks adding a second page. This is a failure path to test.

Check direct page selection, Page Up and Page Down, a jump from Assets and the visit
after Add Page. Also check [the automatic return to a parent page](../desktop/src/input.rs#L82)
when reflow hides the current page. Before moving or removing the call, establish where
each route finishes pending work. A visit that only changes the view must leave the publication,
Undo, Redo and saved status unchanged. With pending typing or linked artwork, check
that the edit and its consequences are applied once to the original targets, even
when reflow changes the destination. Never silently visit a replacement page.

Force failures while [switching editors](../desktop/src/book/interaction.rs#L5) and
during the final synchronisation. Keep the prior view usable and account for any
accepted work. If Add succeeded, report that the page exists and retry only the visit
by page identity. Check that one page Undo removes just that addition and that Redo,
save and reopen preserve the earlier edits, page identities and order. Keep this
item open until the successful, failed and retried routes have regression coverage.

### Keeping a table together across pages

**Publisher decision recorded · [Repair 2, R2.16](plans/REPAIR_2_TECHNICAL_INSERTS.md#r216-variants).**
John approved uninterrupted tables by default. Defer movable automatic
contents siblings until after the table continuations. Respect a fixed
start. With fixed contents offer a new start. If both are fixed ask the
publisher. An interruption requires explicit permission. Keep the table and
all added pages in one artwork edit. General placement priorities and locks
for other formats remain separate under Contracts 5 and 6.

### Deliberate replacement of an existing edition

**TD71 · Deferred by John.** In Alpha, first save, Save As, recovery and
conversion of older publications must use a free name. Ordinary Save
continues to append to the verified current journal. A collision must
preserve the other edition and leave this session available for retry.

Revisit after Alpha. Confirm how Record Wri 3 applies and obtain any
required amendment. Require explicit consent for the exact reviewed
version, a separately verified archive and storage that protects the
occupant through commit. Prove continuous availability across interruption
and refuse changed or recreated occupants. See [4B.1](plans/REPAIR_4B_1_SAFE_FILE_INSTALLATION.md)
F09–12 and the [review](reviews/REPAIR_4B_1_SAFE_FILE_INSTALLATION_REVIEW.md).
The [Alpha implementation record](reviews/REPAIR_4B_1_ALPHA_IMPLEMENTATION.md)
separates the tested new-name path from remaining release checks.

### Docket keyboard lockout after refused text

**TD72 · Verified on the tested routes.** The [original investigation](reviews/REPAIR_1A_E03B_DOCKET.md)
found a loop between Escape and F5. The [correction](reviews/REPAIR_1A_TD72_EXIT.md)
keeps the Docket available for inspection after a text refusal. Escape or
Cancel discards only an already open Docket entry. The paragraph and any
additional uninserted text remain available. Retry cannot replay Add.
See [TD73](#unfinished-edits-during-text-recovery) for the remaining controls.

### Unfinished edits during text recovery

**TD73 · Verified for the first ordinary refusal.** The [investigation](reviews/REPAIR_1A_E03B_CONTROLS.md)
reproduced lost controls, premature history changes and a displaced caret.
The [repair](reviews/REPAIR_1A_TD73_EXIT.md) preserves the earlier text
and provides a separate confirmation or cancellation for the preview.
Automatic linked resize requires explicit cancellation before Retry.
Separate recovery work remains for failures after flow or local installation.

### How a page follows its blueprint is ruled before a page has been tried

**TD74 · Open. Revisit before the save design is signed.** The owner ruled on December 26, 2026,
provisionally. His words: "Can we go with your recomendations for now but leave it as tech debt
and come back to it later". A page blueprint is the reusable page definition that pages share.

What was taken for now: a page's size belongs to its blueprint and a page may hold an exception;
a blueprint also carries where frames go, with authority set by who places in that medium, so
frames the program places follow the blueprint and frames the author places are only what a new
page starts with; parent pages stay a separate job; changing a page's blueprint does not protect
it from removal; a page differs from its blueprint by an exception, by being left out of one
edit, or by a variation, with no separate custom state.

Not settled: what makes a page the author's, where a change lands by default, and what happens
to a page's exceptions when its blueprint is switched. Two parts are costly to change once files
exist: whether a page's size may be absent, meaning "as its blueprint says", and whether a frame
records who placed it. Today linking or varying a page's format marks a generated page as the
author's, which would stop its automatic removal.

Revisit during the format trials, again before the save design is signed, and again when pages
are editable enough to try it by hand.

### The order in which places win is ruled on a trial of seven cases

**TD75 · Open. Revisit when the resolver has a real caller.** The owner ruled on December 26,
2026, after seeing a trial run on plain data under three orders. His words: "Yes, order A". A
setting is answered from the medium, then the format, then the project, then a docket, then a
single spot, and the narrower place wins. A change that has no visible effect says so at once
and names what overrides it. He also said "yes to the set": a second source merges setting by
setting; two sources setting one thing for one docket are refused unless merged on purpose;
there is no "kind of docket" place for now; removing a source is shown first, each value falls
to the next place, and it is one Undo; a docket may take styles and page blueprints from another
format; reset removes the statement and never writes the inherited value in.

The trial was seven invented cases and no real document. The orders differed in two of them.
The order is code and costs nothing to store. Changing it after files exist would move pages in
them, unless a project records which resolving order it was made under, as the rules number
does for line breaking. The save design owes that record, the place each stored setting sits
at, the source of each style, kind and page blueprint, and "not stated" kept apart from "stated
and equal".

Revisit when the resolver has its first real caller, and before the resolving order is first
recorded in a saved project.

### The edition order is provisional

**TD76 · Open. Revisit once editions can be tried on real pages.** The owner ruled on December
26, 2026. His words: "Yes order 1 and make sure everything that is needed for revisions foes
into the designs for 8 and 9". He had asked for it to be "tech debt so we can revisit it".

An edition is one output of a project, such as print or large print. The order taken for now:
styles shared by every edition, then the edition's own styles, then hand changes shared by
every edition, then hand changes made in one edition. A notice lists the hand changes that beat
an edition. In the trial a caption set smaller by hand stayed small in large print, and a
docket with its own body size took the edition's size like everything else.

No edition exists in code. The save design must let a stored setting name the edition it
belongs to; adding that after files exist means converting them. Deleting an edition removes
only what was stated for it.

Revisit once editions can be tried on real pages, and before any saved project holds one.

### Page blueprint is a name taken for now

**TD77 · Open. Revisit when the names go into the guide.** The owner ruled on December 26,
2026: "Lets do page blueprint for now and move on". It names the reusable page definition that
the guide calls a working format and the code calls `PageFormat`. He also ruled medium,
template and format as names the same day.

The risk noted when it was chosen: Verity brings in CAD drawings, where a blueprint is a
technical drawing, and a building does not change when its blueprint is edited, while a shared
edit must reach the pages that use it. The other candidate was page setup.

Revisit when the four names go into the guide's word list.

### What happens to missing and removed things is ruled before one has been removed

**TD78 · Open. Revisit before the save design is signed.** The owner ruled on December 26,
2026: "yes to the set, but mark as tech debt to revisit".

The set has five cases. Bad new input is refused, saying where, and the draft is kept. Unknown
data marked optional is kept untouched. A missing requirement, where the project's own copy
lacks something its text uses, opens in a read-only view that refuses harmful changes. A style
or kind in use may be deleted with a preview of its users and a chosen replacement, as one
Undo; it is never refused outright and never falls back in silence. Something known but no
longer offered after the medium is switched is kept and marked idle. A missing package is not a
missing requirement.

Not settled: the read-only view is new work and is unbuilt.

Revisit when the first style or kind can be deleted in the window, and before the save design
is signed.

### What a format file must carry is not ruled

**TD79 · Open. Not ruled. Revisit before pages and the New screen are designed.** Asked on
December 26, 2026 what a format file must carry to be imported safely, the owner said: "idk,
can we leave this on debt and move on to 17?"

The starting point on paper is a plain format file with its own small contract. A file-form
version is read first. An unknown required thing is refused with nothing changed, and optional
data is marked as optional. The file is self-contained or it is refused. Everything is copied
into the project, names are labels, and nothing runs on import. A file may hold a single format
section. It is written in the Docket language. None of this is a ruling, and nothing should be
built from it yet.

Revisit before pages and the New screen are designed.

### The proofs and trial works are set aside until there is something to use

**TD80 · Open. Not ruled. Revisit when the first medium is written out by hand.** Asked on
December 26, 2026 which proofs and trial works to hold the format work to, the owner set the
question aside: "it needs actual testing and use before being validated".

The starting point on paper is two proofs, kept apart, and six trial works. The first proof is
that his own format works with both supplied formats and the bundled sample removed. The second
is that an old issue still opens and behaves as it did. The trial works are a one-page poster, a
twelve-page gallery programme, a trade book, a feature magazine with one hand-made feature, a
screenplay and one comic page.

Revisit when the first medium is written out by hand.

### A line the breaker cannot set is filled another way and nobody is told

**TD81 · Open. Revisit when the owner has seen the margin mark in the window, and before anyone
but the owner sets a publication with Knuth-Plass text.** The breaker has set Knuth-Plass text in the
window since December 31, 2026. Where it gives no line the page can take, the line is filled as
far as it goes by the earlier simple method, and nothing on the page says so. The owner said the
same day to record this as debt.

Two causes reach a page. A planned line runs past its edge by more than one glyph, as three
wide letters do in a frame too narrow for two. A first-line indent leaves the lines after the
first no width, as in a one-line paragraph with a large start indent and a large negative
first-line indent. A frame narrower than a letter is a third cause, but the page refuses that
story outright, so no such line is ever drawn.

The base style the window loads holds a first-line indent of -50,800, a value in another unit.
A trace of the code on January 1, 2027 found that every paragraph the program writes states its
own indent, so none takes the base value. A file made by hand could leave it unstated. The page
then refuses that paragraph before the breaker is asked, so the fault is a page that will not
lay out, not a quiet fallback. Two tests of January 2, 2027 run it: the page is refused as
outside its band, under all three ways of breaking lines, and one such paragraph stops the
whole publication from opening, with the file on disk unchanged. The error names the story
and says in plain words that a paragraph's first line starts outside its frame, with the
program's own words after them. It does not say which paragraph. The plan tests ask the engine directly and stated no indent until December 31, 2026,
so their first lines were never set by the breaker.

The program then does something other than what the author chose. The owner ruled on December
20, 2026 that a fallback is shown by a note in the margin. A first mark was built on January 1,
2027: the line carries its cause, the window draws a small dot left of the frame beside the
paragraph, and pointing at the dot shows one sentence. The same mark shows the breaker's own two
fallbacks, which the window had thrown away. Tests prove each cause reaches a placed page and
draws its mark.

The owner has not seen the mark in a window. The four sentences are the lead's. A paragraph
with one split word gets the mark for no legal answer, which will be the commonest mark and may
be more than he wants. Since January 2, 2027 the mark shows for every story on every page of
the editing view, not only the one being edited. It does not show with frames hidden, in Select
mode or beside a rotated frame, and the mark of a linked copy goes while that copy is the one
being edited. A dot beside a frame close to the spine or to another column can be cut off or
sit over the neighbour. Pictures of the mark and its sentence can be drawn by hand from the
test `draw_the_mark_and_its_sentence`; nobody has yet pointed at a dot in a live window.

The comparison counts fallbacks since January 1, 2027. Of its twelve sample paragraphs, each set
at three widths, six of the thirty-six settings get a mark: the web address at all three
widths, the German long words at two, and the notice at its narrowest. All 57 marked lines
carry the breaker's no legal answer. None is a line the window filled itself. The plain prose
samples get no mark at any width.

Not settled: how often each cause happens on real pages, and whether the base style's indent
should be put right when a file is opened, so that such a file opens.

Revisit when the owner has seen the mark in the window, and before anyone but the owner sets a
publication with Knuth-Plass text.
