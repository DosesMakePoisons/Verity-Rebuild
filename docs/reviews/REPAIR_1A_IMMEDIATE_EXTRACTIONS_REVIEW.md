# Repair 1A · Review of the immediate extractions

**Claude Fable 5.2 approved the planning package on the third pass.** The earlier objections are closed for planning. Starting tests first is approved once John authorises the work. The review gives no implementation, file deletion or release approval.

| Scope | Final decision |
|---|---|
| [Responsibility map](../plans/BOOK_AND_MAGAZINE_RESPONSIBILITIES.md) and [file index](../plans/BOOK_AND_MAGAZINE_FILES.md) | Approved for planning. Individual file moves still need source checks. |
| 1A.2 · [Facts, permission and presentation](../plans/REPAIR_1A_IMMEDIATE_EXTRACTIONS.md#owners-and-contracts) | Approved. Preserve existing behaviour while separating the decision from its wording. |
| 1A.3 · [Acceptance and rollback](../plans/REPAIR_1A_IMMEDIATE_EXTRACTIONS.md#sequence-to-preserve-in-1a3) | Approved. Read the existing Book field for saved pages. Storage confirms the generation. |
| [Draft 3 tests E01–E09, including E01b and E03b](../plans/REPAIR_1A_IMMEDIATE_EXTRACTIONS.md#acceptance-tests-first) | Approved. Characterise existing behaviour first. Test each boundary before its production move. |

## What changed during review

| Pass | Finding | Resulting requirement |
|---|---|---|
| 1 | A publisher types through an input method while a refused paragraph is still on screen. | Keep subsequent uninserted text outside the story in the refusal record. Ordinary preedit remains in the desktop bar. Retry cannot silently insert either string. |
| 1 | A high-level list of acceptance steps omitted several checks. | Follow the [full sequence](../plans/REPAIR_1A_IMMEDIATE_EXTRACTIONS.md#sequence-to-preserve-in-1a3), including flow, the early clear, gesture conditions, history-only dirtiness and fresh review. Read the existing saved pages. Keep the writers in place. |
| 1 | The inventory did not explicitly identify the draft stamp and spacing guard dependencies. Export depends on workspace dispatch. | The index now names those dependencies separately. The workspace denies competing commands by default. Include a missing path that falls back to the sample in later opening tests. |
| 2 · B1 | Save after a refused Add may still say “No page was added.” | E04 records this existing wording on the same refusal. Test a separate Save-only failure too. Correcting the wording would be a distinct behaviour change. |
| 2 · B2 | A keyboard or pointer refusal can hide a missing Export guard. | E01b calls Export directly through command dispatch as well as through the controls. Require the actual guard, an exhaustive command classification and a working positive control. |
| 2 · B3 | Existing tests assert messages at the Book boundary. | Preserve those assertions through temporary adapters. Add tests of the decision without the interface or wording. |
| 2 · B4 | A private edit and a refusal might leave no usable way to apply or cancel. | E03b checks reachable combinations through actual input routes. Stop on a trapped draft or implicit acceptance. This risk has not been reproduced. |
| 2 · B5 | Uncommitted repairs and logs under the build folder were an inadequate rollback point. | Codex verified and archived the [source and evidence](../plans/REPAIR_1A_IMMEDIATE_EXTRACTIONS.md#baseline-and-recovery-point) separately. Compare the four failures and five separately passing tests by name. Preserve reversible changes without committing unrelated work. |

## Evidence and limits

Claude Fable 5.2 reviewed the working tree using read-only tools in the first pass. It read the planning documents and inspected selected source, including pending input, saving and trial rollback. The second pass used the complete amended map, the new extraction specification, existing plan and review, checkpoint report and manifest, selected full files and source excerpts. The third pass received Draft 3, the revised map, relevant passages from the index and architecture check, the prior objections and additional source including the command list and input routing.

Codex checked the 250 distinct inventory entries, compared the 62 source inputs with the existing manifest and verified all 815 source and build inputs, two checkpoint documents and eleven logs in the separate archive. Claude did not verify the archive itself. The review covers a plan and selected paths. It does not certify every function in the inventory. Neither party ran implementation tests during this planning review.

## Checks to carry into implementation

Record these cases alongside the approved tests. These are implementation watchpoints, not findings of lost work.

1. **E03b first.** Codex checked the remaining callers after the review. [Keyboard dispatch](../../desktop/src/keyboard.rs#L67) sends a key to pending recovery before [the Docket handler](../../desktop/src/keyboard.rs#L87). [Docket pointer input](../../desktop/src/input.rs#L213) can be handled earlier. Establish whether the two drafts can coexist through actual user actions. If so, prove the publisher can exit safely. A mouse escape alone would not prove keyboard access.
2. **E04.** A second sync refusal on F5 can replace the record and lose the earlier Add explanation. Conversely, a refused Add can mark a record first created by Save. Record both orders separately.
3. **E05.** [Existing ordinary preedit](../../desktop/src/keyboard.rs#L28) may consume recovery keys. Check whether it can coexist with the held input and whether F5 and copy still work. Include input-method disable and a failed copy.
4. **E07.** At trial entry there must be no existing refusal. Identify the record created by the trial's own publication, if any. Restore only that trial's changes and clear its obsolete evidence on rollback. A record unrelated to the trial must survive. Do not infer ownership from timing alone. Stop if the distinction cannot be proved.
5. Keep the [original review conditions](REPAIR_1A_PENDING_INPUT_REVIEW.md). A later failure, layout recalculation, safe withdrawal and emergency close remain outside these moves. The first-sync implementation is still development-only.

**Rollback limit.** Codex chose a verified local snapshot to preserve the uncommitted tree without a commit or tag. It is on the same disk as the project. It protects against a failed move, not disk loss.

## Reviewed files

| Document | SHA-256 |
|---|---|
| [REPAIR_ARCHITECTURE.md](../plans/REPAIR_ARCHITECTURE.md) | `b1cc732f57a477385e7fdeb3a431d5cf07dbf3687ad19ea7bd07340864582c64` |
| [BOOK_AND_MAGAZINE_RESPONSIBILITIES.md](../plans/BOOK_AND_MAGAZINE_RESPONSIBILITIES.md) | `93256fdca53b4bdd5af4b88d7e92a43984b9fe58c3ca1f845b5772df580b3ff7` |
| [BOOK_AND_MAGAZINE_FILES.md](../plans/BOOK_AND_MAGAZINE_FILES.md) | `b1267d423d34951c82c1eb4f537a9765cebbb6373c4f9bddd3436d3d39d73950` |
| [REPAIR_1A_ARCHITECTURE_CHECK.md](../reviews/REPAIR_1A_ARCHITECTURE_CHECK.md) | `98e26b56d314e863cf1d937566a7ab3a9bdb7c6868e8c73840d662565762d0c6` |
| [REPAIR_1A_IMMEDIATE_EXTRACTIONS.md](../plans/REPAIR_1A_IMMEDIATE_EXTRACTIONS.md) | `4d3952c966da9144c0f8430c885aab3300b2680df9d18acbfc1655524c07e57a` |
