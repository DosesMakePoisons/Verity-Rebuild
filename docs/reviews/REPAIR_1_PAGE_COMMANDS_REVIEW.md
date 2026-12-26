# Repair 1 planning review

**Source** `48e827182e92e74628a7e1024b5d2003d90b4eee`

**Reviewer** Claude Code (`claude-fable-5-2`)

**Reviewed document** [Finish a page command exactly once](../plans/REPAIR_1_PAGE_COMMANDS.md)

**Draft 4 SHA-256** `7e305266739f959a09c2df065153f76118b5642b1efdba42cee56d89fcd0569d`

## Review outcome

**Claude approved the design and the full acceptance plan in Draft 4.** No
blocking conditions remain. Claude's final wording on the design was
“It remains acceptable as written.” On the test plan Claude wrote
“R1.01–R1.26 and all variants are acceptable as written.”

Claude received each complete draft, including the acceptance cases and their
variants, with selected source excerpts. The follow-ups included the preceding
review. Claude had no tools and did not run Verity or the tests. This record
summarises the exchanges. The [repair groupings](../plans/REPAIR_GROUPS.md)
are separate planning advice outside the review.

## Publisher decision

John confirmed the proposed placement in R1.03. If page 4 stays selected when
typing creates a continuation, Add puts the blank page immediately after page 4.
The story continues across the blank. If the publisher selects the continuation
instead, Add goes after that page. If selection changes during the command,
R1.04 requires a fresh choice. This differs from automatic contents siblings,
whose displayed positions follow the existing contents rule in section D.

## What changed during review

Claude gave conditional approval to both the design and the test plan on the
first two drafts. The second review cleared all the first-round conditions.

| First review | Resolution in Draft 2 |
|---|---|
| D-1, T-1 | Section D and R1.21 distinguish a native Move from a change in reading order. Include moving an automatic page, moving relative to one and a changed sequence with unchanged native positions. |
| D-2, T-2 | C5 and R1.08 distinguish a verified standing warning from a new or unverified failure. R1.16 fixes the expected surviving page after Undo. |
| D-3, T-3 | C6 and R1.14–15 specify Select after acceptance, even after a failed visit or Stay here. Check the immediate Ctrl+Z target from both starting modes. |
| D-4, T-4 | Section D and R1.01 and R1.20 specify the native predecessor, manual sequence and displayed positions when adding or duplicating from an automatic contents page. |
| T-5 | C7 and R1.23–24 require the post-command visit to work. Compare independent routes against baseline and keep earlier defects in [navigation debt](../TECH_DEBT.md#visiting-a-page-can-apply-pending-edits). Assets currently uses a slot and object index. |

| Second review | Resolution in Draft 3 |
|---|---|
| D-5, T-6 | C5 and R1.08 require the entire expected display order when retaining a warning. Reject a missing or displaced automatic page even if the diagnostic is identical. Record the original behaviour before attempting the repair. |
| T-7 | R1.03 now fixes both insertion positions, the text links, the Undo and Redo results and the change of selection case. John confirmed placement above. |
| Advisory points | C5 classifies failure paths. Section E includes guarded Undo. R1.18 covers both verified write outcomes and unresolved writes. R1.19 starts with eight legacy pages. R1.21 protects the last manual page even when an automatic page is visible. |

The third review cleared D-5, T-6 and T-7 and approved the design. Claude
kept one condition on the test plan, T-8. Duplicate, Move and Delete all call
the same order reset as Add. Draft 4 extends R1.08, R1.20 and R1.21 to test both
kinds of standing warning, loss of either automatic page and clean retries for
each action. It also pins the copied continuation's role, preserves fragment
fitting and requires an unchanged view and mode on a no-op Move. The fourth
review explicitly cleared T-8.

## Checks to carry into the baseline run

- Claude asked for confirmation that moving A after Q leaves B under P.
  The [current page collection rule](../../desktop/src/book/overflow.rs#L233)
  only advances the end of the contents chain to a later non-automatic page.
  With P as its only non-automatic host and A still marked automatic, this
  supports the expected display [P, B, Q, A]. Verify it on the original build.
- Claude reviewed selected excerpts. The final pass did not independently
  verify every link or replay path. Exercise R1.16's surviving destination,
  R1.21's unchanged native position with a changed reading order, and R1.25's
  Undo and Redo around later independent story growth. Record actual results
  alongside the rest of the baseline before changing behaviour.

## Limits

This review covers planning only. It does not approve implementation, change
Record decisions, close the navigation debt or establish that any test passed.
The current history mechanisms remain in scope for compatibility. The publisher's
choice of one chronological journal with contextual Undo by default and separate
project-wide Undo belongs to later work. Preserve the review against the exact
draft above and record material changes separately for renewed review.
