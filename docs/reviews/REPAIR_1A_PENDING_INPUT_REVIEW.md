# Repair 1A · Independent planning review

**Claude Fable 5.2 approved the [proposed fix](../plans/REPAIR_1A_PENDING_INPUT.md), [acceptance plan](../plans/REPAIR_1A_PENDING_INPUT.md#acceptance-tests-before-production-changes) and starting tests-first work.** No draft blockers remain. The delivery condition below is part of the approval.

**Delivery condition.** Do not ship a restriction on further editing after a failure unless both Retry edit with fresh layout calculation and Undo pending edit have been proved for the applicable cases. A status change alone cannot complete this repair.

| Evidence | Reviewed version |
|---|---|
| Draft 4 SHA-256 | `fbd8a0e315f9e3f6f552a48abf7eb0fb652b6b722083ac28f5bb8569376f5c84` |
| [Baseline source list](REPAIR_1_BASELINE_SOURCE_MANIFEST.txt) | `c48586dc100699d82af56520a268e67bb3680dd77e13e0ba6be05e29b02b82d7` |
| First reproduced failure | [R1.02](REPAIR_1_BASELINE.md#r102-and-r104-failures) kept the paragraph for retry, but the footer status was Saved. The fault was injected. |

## What Claude challenged

| Review | Concern | Resolution in the proposal |
|---|---|---|
| First, B1 | Repeated failure could trap the user in a window they cannot close. | On a separate explicit window Close, default to staying open. Only informed, reconfirmed consent can abandon unsaved work. Open and implicit shutdown cannot use this path. |
| First, B2 | Typing, history, event handling and automatic retries were ambiguous. | Protect the pending text and plan from incidental publication, conflicting changes and ordinary history operations. Distinguish an explicit retry from a fresh request. |
| First, B3 | A previous decision allowing automatic page removal might be applied to later work. | Keep the need to review and recompute the decision on the verified publication. |
| First, B4 | Status tests lacked exact expected outcomes. | [Two tables](../plans/REPAIR_1A_PENDING_INPUT.md#exact-presentation-and-actions) specify labels, warnings and actions together, including simultaneous backup problems. |
| Second, N1 | An edit that causes its own persistent refusal could leave the publisher able only to retry or lose earlier work. | [Undo pending edit](../plans/REPAIR_1A_PENDING_INPUT.md#recovery-while-settlement-has-failed) can withdraw a wholly unaccepted edit on a verified basis. A05b must prove that prior work and both history directions survive. |
| Third, C1 | An outdated layout calculation could leave a valid draft stuck. | Draft 4 distinguishes a stale measurement from a changed editorial target. Retry can remeasure the same preserved text if the story and bindings still match. A05b tests both causes and the safe exit for each. |

The second review cleared B1–B4. The third draft also specifies how to display and preserve text composed through an input method. Normal selection and copy are tested before introducing a separate retrieval mechanism.

## What the implementation must prove

Claude closed C1 on draft 4 and identified three checks for implementation.

1. Compare the accepted story, bindings and layout inputs. [Flow publication](../../desktop/src/book/native/gestures.rs#L220) and [release checks](../../desktop/src/book/native/gestures/measured.rs#L105) can report similar failures for different causes. The error text cannot distinguish a safe recalculation from a changed target.
2. A03 and A05 must exercise the path where a staged plan exists but flow publication returns no change. A different story or a matching revision alone cannot prove the work finished. Check actual adoption and each outstanding obligation.
3. [The editor can commit a linked edit](../../desktop/src/editor/editing.rs#L140) before the publication accepts it. Prove recalculation creates no extra step and withdrawal preserves all earlier history, including Redo. Stop for redesign if this cannot be demonstrated.

Start with the existing failing test and the ordinary first-sync cases. Record current behaviour before introducing any guard. Include the [4B.2a condition](REPAIR_4B_2A_IMPLEMENTATION_REVIEW.md#repair-1-and-remaining-checks) for new pending states before enabling file commands. The four independent R1.04 failures stay open.

## Remaining limits

A permanent failure after partial acceptance and a genuinely changed binding still need proof of lossless recovery or a further design decision. Neither plain text retrieval nor leaving without saving counts as full recovery. Build a separate retrieval mechanism only if testing demonstrates the existing facilities are insufficient.

Claude reviewed four successive proposals in read-only sessions with supplied decisions, baseline evidence and source excerpts. The final review included the editor edit path, staged flow data, release checks, saving, history and input handling. It did not inspect all source, including the flow preview and discard methods. Claude ran no tests. This review approves planning and the start of tests only. It gives no implementation, full Repair 1 or release approval.
