# Repair 4B.2 · Independent implementation review

**Follow-up.** [Repair 4B.2a](REPAIR_4B_2A_IMPLEMENTATION_REVIEW.md) closed B1, B2, U2 and U3 for the revised build. Claude approved the correction, its evidence and starting Repair 1. The verdicts below describe the earlier build. Full recovery acceptance and release remain open.

**Claude Fable 5.2 approved the start of Repair 1 baseline tests. Implementation approval is conditional. Full acceptance and release are withheld.**

| Decision | Claude’s verdict |
|---|---|
| Current journal implementation | Conditional on B1, the pending-input guard |
| Reported results | Consistent with the supplied code and logs for selected variants. Correct the J11 assessment. Full J01–13 acceptance remains open. |
| Repair 1 | Start tests. Before integration resolve B1 and pin the reviewed source under B2. Withhold acceptance pending the common and joint evidence. |
| Release | Withheld |

Claude found the main retry decisions sound in the supplied code. A proven unchanged primary can be retried, a fully finished write can be confirmed once, and an uncertain flush cannot be certified by reading the file. The failed writer is retired. Earlier results do not clear newer edits. Claude read the fault controls and found no issue with their operation. Separate qualification of the controls remains open.

## Before connecting Repair 1

**B1 was open at this review.** A request to finish an incomplete backup could reach storage with unfinished input. The primary was unchanged in the trials. This was a failure of the J11 guard. The J10–12 summary in the earlier implementation report describes selected passing examples only.

Use one guard at [Save](../../desktop/src/book/saving.rs#L167), before prompting or publishing, and on [direct backup completion](../../desktop/src/book/journal.rs#L318). Include Save As, direct writes, Close and Open. Check unfinished Docket entries, object drags, active frames and gestures. Preserve input and require zero writes to both files. After Apply or Escape, completion must still require consent and a separate Save. Add tests for these routes first, then rerun the selected 34 and the full release suite. Recheck how the [Docket shortcut](../../desktop/src/book/transform/docket/input.rs#L178) handles valid input before it reaches Save.

**B2 recorded after Claude’s review.** The [source manifest](REPAIR_4B_2_SOURCE_MANIFEST.txt) identifies the base commit and all 41 changed or untracked files in desktop, crates and the root Cargo files. Each digest covers raw workspace bytes. The list digest covers the sorted file rows, each with two spaces before the path and one LF at the end. Recheck the list and issue a fresh manifest for the corrected build. This is a prospective baseline. It cannot retroactively identify every earlier test build.

## Evidence checked

* Main `48e827182e92e74628a7e1024b5d2003d90b4eee` plus the working changes. The [approved specification](../plans/REPAIR_4B_2_JOURNAL_RETRY.md) and [implementation report](REPAIR_4B_2_ALPHA_IMPLEMENTATION.md) were reviewed together. Claude Code read supplied source, test code, excerpts and results with tools disabled. Codex ran the checks locally.
* The stored logs show 385 desktop release passes and five ignored cases, 259 Record passes, and 22 targeted passes including caption handling. A fresh run combining the 22 cases and 12 installation cases passed all 34. The counts overlap. The test list and output came from the Windows desktop build with the optional interruption controls enabled.
* The retained release executable matched the executable in the exercise. All eight stored page images matched their reopened counterparts by hash. The backup matched the prior issue and the continued issue differed. This checks the earlier exercise artifacts.
* A separate disposable build exercised an unfinished Docket entry during backup recovery. The 34 selected checks passed again with the ordinary test binary rebuilt from the working source. The extra trials used separate copies. No application or test source was changed in the working tree.

### Reproduction of the shared Save guard gap

1. In a disposable journal start the Docket regression fixture, save once, then add an optional part. Inject `Fault::Created` to interrupt the backup immediately after creation. Verify the sibling has zero bytes.
2. Start editing the width and enter a single minus sign. Queue a scripted Yes for Finish backup. Ctrl+S rejects the invalid number. The backup remains empty.
3. Call [Book::save](../../desktop/src/book/saving.rs#L167) directly with the same unfinished entry. The queued confirmation is consumed. The backup grows from zero to 398,263 bytes while the entry remains pending. The primary stays byte-identical. The assertion requiring no backup write fails.

The keyboard route protected the entry. The shared function reaches the backup question before the checks inside [store](../../desktop/src/book/saving.rs#L82). The trial demonstrates a missing check at that boundary. It did not show lost author work or an unsolicited write without consent.

### Follow-up observations by Codex

Claude saw the invalid-entry trial. The following observations were made after Claude returned the verdict. Each backup trial used a new disposable file. Yes or No was supplied through the scripted dialog facility. No primary bytes changed.

| Trial | Observed outcome |
|---|---|
| U2 · Ctrl+S with 510 entered for a width of 552 | The shortcut applied 510, cleared the pending entry and finished the backup. The issue remained unsaved. Reconcile the existing shortcut convention with J11 before connecting the new page states. |
| U2 · Dispatch Save directly with the same valid entry | The width stayed 552 and the entry stayed pending, but the backup was completed. This exercised command dispatch, not a physical toolbar click. |
| B1 · Active object drag | The Save handler completed the backup during the drag. |
| U3 · Decline completion | The backup stayed empty. The footer said “Check save” and both message fields were empty. Explain that the backup remains incomplete and identify the available choices. |
| U1 · Windows folder junction | The same bytes opened at the direct path and decoded successfully. Through a junction the load failed with “Choose a local NTFS folder without links for this copy.” Investigate a safe read-only open with Save As before release. No claim about all redirected or synced folders. |

### What counts as starting Repair 1

The [parent plan](../plans/REPAIR_4_SAVING_AND_RECOVERY.md#L21) permits isolated preparation. Capture [R1.01–04](../plans/REPAIR_1_PAGE_COMMANDS.md#L245) on the current editor before changing the behaviour. Prove the shared checks before connecting new pending states. Require observed results on R4.01–06 and .10–12 for the applicable routes before accepting Repair 1. Deliberate whole-file replacement remains deferred under TD71.

Run [R1.18](../plans/REPAIR_1_PAGE_COMMANDS.md#L262) with [R4.07](../plans/REPAIR_4_SAVING_AND_RECOVERY.md#L176). Type enough on page 4 to create a linked continuation, add one blank page between them and fail the visit separately. Check each disk outcome, one Add, the earlier typing and story chain, correct Undo and Redo and a fresh reopen. Navigation and saving must never repeat Add.

## Remaining evidence

Prioritise R4.02 pending-input routes, file and backup identity changes, equal-length substitutions, denied replay, deliberate part removal and recovery-copy failures. Record the result for every applicable common route. The parent plan requires a demonstrated safe exit and John's recorded restriction for any deliberately disabled route. A restriction is never a passing result.

Before release complete the remaining Windows alias, utility, volume and scanner checks, backup completion interruptions, operation counts, interactive prompts, export and shutdown traces, and portable Record checks. Bring forward any issue affecting a route used by Repair 1. The five ignored desktop tests are two long-text timing trials, warm artwork save latency, repeated frame release timing and full-resolution page export. The separate eight-page comparison does not close the export case. Repeat caption attribution after a separate invocation remains a hypothesis.

### Review references

Claude Code reviewed 35 files in full or in excerpts, including the approved plan, implementation report, production and test code. Claude did not run the tests. The digest of those files’ sorted hash rows was unchanged after review.

* Review input list SHA-256 `5921f38a11f6a061780c804770b94b451cdf2987f37543ada01bd2a03e581e73`
* Named 34-case log SHA-256 `1da6061a735e315cc486b4d8a240fcc05b3f1242e06be4f3b39e5185b8236327`
* Release executable SHA-256 `2d1ba6f1f48d0482416a38d49fa88f1ee7cfd6d9b738c2d522d5da4097e564a7`
