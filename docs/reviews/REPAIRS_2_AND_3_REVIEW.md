# Independent planning review of Repairs 2 and 3 and the shared contract

**Source** `48e827182e92e74628a7e1024b5d2003d90b4eee`

**Reviewer** Claude Code (`claude-fable-5-2`)

Claude approved all three designs. The joint acceptance plan and Repair 3
acceptance plan are approved. **Repair 2's acceptance plan carries one
condition.** John must confirm the split placement in R2.16 before anyone
implements that variant. Claude found no other outstanding issue in the 41
cases and their variants.

| Reviewed Draft 3 | Design | Acceptance plan | Cases |
|---|---|---|---|
| [Shared contract](../plans/REPAIRS_1_TO_3_SHARED_CONTRACT.md) | Approved | Approved | S.01–06 |
| [Technical inserts](../plans/REPAIR_2_TECHNICAL_INSERTS.md) | Approved | Conditional on R2.16 | R2.01–18 |
| [Resize cancellation](../plans/REPAIR_3_RESIZE_CANCELLATION.md) | Approved | Approved | R3.01–17 |

## Subsequent publisher decision

John authorised uninterrupted tables by default, respect for fixed positions and explicit exceptions. Draft 4 of Repair 2 records the replacement R2.16 matrix. Claude approved implementing Draft 4 in `repair-26/matrix26.json` after the initial conditions in `plan26.json`. Reviewed SHA-256 `e4741c9e6f946dfdf760b81a384c725bc819b90d9fd6e9fbdf79adf1937a9ca6`. The subsequent clarification keeps initiating A unselected when the publisher starts the new table on B. The following deferral describes Draft 3 only.

## Placement decision deferred after the original review

John prefers uninterrupted tables and asked to revisit content priorities and
locks later. [The technical debt entry](../TECH_DEBT.md#keeping-a-table-together-across-pages)
tracks that decision. R2.16 remains pending. The reviewed drafts and Claude's
original verdicts above are unchanged.

A table starts on the first of two automatically generated contents pages.
The existing insertion convention would display the first table part, the
second contents page, then the remaining parts. The proposed test preserves
that gap. Treat the sequence as a baseline to investigate until the publisher
settles the rule. Review any revised expectation before implementation.

## Review scope

Claude received all three documents in full, including every case and variant,
plus selected source excerpts. The follow-up included Claude's earlier findings.
Claude used no tools and executed no tests. [Repair 1](../plans/REPAIR_1_PAGE_COMMANDS.md)
remains at its [separately approved Draft 4](REPAIR_1_PAGE_COMMANDS_REVIEW.md).
This review concerns the next two proposals and how they work with Repair 1.
It grants no implementation authority and certifies no runtime behaviour.

## What changed

The first review approved the shared design and placed conditions on the joint
cases and both individual plans. Claude checked the placement examples, including
the reversed table pages, automatic contents siblings and the different rules for
a standing layout warning. Three issues required revision.

| Concern from Claude | Resolution proposed in Draft 2 | How to check it |
|---|---|---|
| B1. Could a table land on the wrong page? | The normal blank page has a body and folio. Require the intended page to be active and visible with a frame. Refuse a frameless cover while the editor belongs to a different page. | S.01, S.02, S.05, S.06 and R2.10 |
| B2. Could failed cancellation trap unsaved work? | Retain an independent way back to the accepted editor before showing a linked trial. If normal restoration keeps failing, return to that editor with earlier unsaved work. Close stays open and presents recovery choices until safe. | R3.04–07, R3.13 and R3.17 |
| B3. Could another input erase a recorded resize before the book synchronises it? | Keep the recorded change and matching growth together. Block conflicting commands and flow replacement. Retry only synchronisation. | R3.12–13 |

Claude cleared B1, B2 and B3 in the second review and approved the second
drafts. They also clarify stale requests, hidden insert parts, shrinkage
followed by regrowth, rendering limits, composition modes, ordinary file replay
and the separate combined-history rehearsal. The extra persistent-failure case
brings the total to 41 new cases. The 26 existing Repair 1 cases remain in force.

The final review checked five further clarifications in Draft 3. S.03 tries
Close during failed cancellation. R2.11 validates membership before either
unchanged-Apply shortcut. R2.16 explicitly reserves the placement choice for
John. R3.12 tests permanent synchronisation failures before and after growth.
R3.13 records an unsafe recovery as blocked. The final verdicts above apply
to these exact revisions.

## Reviewed copies

| Draft 3 document | SHA-256 of the reviewed file |
|---|---|
| Shared contract | `bf9c5f6ef3a785da3dd0c4cd7e25b1533817db09c22cc627ea3684018a9a2577` |
| Repair 2 | `6833e93b9b7aeb9f40709f7ddb522c95d5d4e78973c05762c3c0d0d8f976a535` |
| Repair 3 | `a8a9b449d97429b9a24448801f13a4ffb5879da4978fdaf545704022404f9efe` |

## Boundaries for implementation review

- Verify that a table which starts on the first of two automatic contents
  pages follows the placement specified in R2.16. Confirm the displayed
  sequence independently of the native page order.
- Test recovery with unsaved typing and with an available Redo. A genuinely
  conflicting newer publication must never be overwritten. If recovery for
  a stale binding or persistently unsynchronised recorded resize needs a
  broader design, record that dependency and block completion. Returning to
  the original frame is reserved for cancelling an unaccepted trial.
- Establish baseline results and keep a result for every variant. A successful
  planning review cannot demonstrate that the original defect occurred, that
  the repair works or that storage and history remain compatible.
