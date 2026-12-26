# CL13 · Save, verified copies and recovery

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decision register](../plans/book-magazine/decisions.tsv) · [Debugging guide](../plans/book-magazine/README.md) · [Contracts](../plans/CLEANUP_CONTRACTS.md)

John authorised CL13 only. Separate Claude Fable sessions wrote the tests and implementation. Codex checked the moves, compared the results and updated the register. Book and Magazine remain paused. Page and text conventions stay with CL14.

## A copy appears, but the issue still says Unsaved

A publisher makes two corrections, undoes the second and chooses Save As. A second editor takes the chosen filename just before the link is made. The first editor must keep the original association, dirty flags and redo. In a different run, the new name appears but the operation stops before confirming it. The copy can contain exactly the intended bytes and still lack the checks needed for adoption. Refuse another attempt at the occupied name. Save to a free name, reopen it and redo the second correction.

Start at the first difference. If the other editor's file changed, inspect the final hard link in PUB-35. If our own copy exists, inspect confirmation in PUB-136 and the acquisition of storage protection in PUB-34. If the title or saved state changed prematurely, compare the stored identity, hash and page snapshot before the call to mark_saved in PUB-37. The [file tests](../../desktop/src/book/recovery/failures/cl13.rs) keep independent observations of the issue, filename, identity, revision, byte count, flags and both text states.

## Where the decisions live

| Before | After and permitted effects |
|---|---|
| [saving.rs](../../desktop/src/book/saving.rs) had 191 lines | The 126-line command file keeps Intent, write, write_mode, check_file_action, save, review_backup, save_before_close and close. These choose the intent, ask for a path or consent and handle cancellation. Title and serialize stay with their existing callers. No format or message changes. |
| store was interleaved with the commands | [saving/store.rs](../../desktop/src/book/saving/store.rs) · PUB-34. Both write_mode and save call the same operation. Check the draft, publish, validate the destination and assemble the full inventory. Append only to the same eligible journal. For a fresh copy hold the source guard across installation, secure storage and then adopt the new association. Rescue retains its existing exception. This module cannot choose a name or seek consent. |
| check_original and mark_saved were separate methods among Save and Close | [saving/revision.rs](../../desktop/src/book/saving/revision.rs) · PUB-65, 37. check_original compares the file identity and decoded body fingerprint, returning a held file or a refusal. mark_saved clears both dirty flags and copies the current pages. Open, verified installation, append and reconciliation still supply the evidence. The helper does not certify a disk write. |
| [recovery.rs](../../desktop/src/book/recovery.rs) held the installation algorithm alongside destination rules and tests | [recovery/installation.rs](../../desktop/src/book/recovery/installation.rs) · PUB-35, 136. Move absent, claim, verify, Installation, confirm and install. Keep the witness through temporary-name cleanup. Check identity, link count, replay, directory flush and backup absence. Keep the final handle and folder until adoption. Store, resize recovery and combined journal installation still use recovery's existing names. The parent keeps backup and destination rules, sibling naming, error translation and test hooks. It fell from 372 to 246 lines. |
| [journal.rs](../../desktop/src/book/journal.rs) held both normal and interrupted writes | [journal/reconciliation.rs](../../desktop/src/book/journal/reconciliation.rs) · PUB-36, 137–139. Move step, failed, reconcile_save, finish_backup, after_refusal and confirm_previous. Only those last three entry points can ask the private reconcile_save to settle a pending attempt. Journal retains pins, pending state, writer claim, append and notices. It fell from 376 to 237 lines. |
| [directory.rs](../../desktop/src/book/recovery/directory.rs) owned Windows checks | Stay · PUB-60. Pin ancestors and query a fixed local NTFS drive using only its letter. The [new direct tests](../../desktop/src/book/recovery/directory/cl13.rs) reject network and relative prefixes before access and accept the local temporary drive, including a nonexistent path with shell punctuation. No network access or physical removable drive was required. |

### An earlier revision reached disk

Record decides whether a pending write can retry, was saved, needs backup completion or cannot be verified. A completed earlier Save can update the saved page snapshot while newer edits stay dirty. Inspect confirm_previous and the verified writer's comparison with the current document and parts. Completing a backup takes separate consent and leaves current work open. The [fault cases](../../desktop/src/book/regression/journal_retry/faults.rs) and the backup consent case in PUB-36 cover this separately from installing a fresh file.

### What changed in the tests

The file controls share facts, words, fixture and settle. The third case changes bytes while preserving file identity, checks both direct write modes and declines rescue before choosing a destination. The two drive cases use the platform helper directly. Registration is test-only. No new hooks, public functions, file format, overwrite action or default were added.

All five cases detected deliberately broken builds in a disposable tree. Marking saved before the hard link changed the state on a collision. Adopting the visible path on installation failure lost the original association. Ignoring the fingerprint accepted the changed source. Accepting unsupported prefixes bypassed refusal, while requiring an existing folder wrongly coupled the drive check to the chosen path. Each neighbouring control passed. The first fingerprint probe failed compilation due to unused imports. The corrected probe kept the calculation and ignored its result. No production code or frozen test changed for this retry. A separate compile check refused a direct call to reconcile_save from opening.rs.

The register now follows 130 decisions over 424 paths. The existing inventory still relies on lexical references, followed by inspection of the actual callers. The public item map is unchanged.

One publishing exit line was missing from the shared log. All 18 jobs ran again to a separate folder. The diagnostics and output contents matched apart from each new EPUB export time. See republish.log for the recorded timestamp pairs.

## Results

All 32 focused cases and the separate 21 journal fault and recovery cases passed before and after the move. The 384 Record, Door and command-line tests passed in both profiles on both versions. The desktop passed 587 development checks, 650 journal-enabled release checks, 899 ordinary release checks and five separately run timing checks. All 899 previous desktop tests remain. The 23 standalone checks also passed. Selections overlap. Strict lint, touched Rust formatting, source maps, the inventory, the tracker viewer script, shipping contents and binary provenance passed. The public item map did not change.

Ten compatibility cases passed. The current release command-line tool matched the archived tool byte for byte on the edited trim journal and its backup. Three preview approvals were refused after intervening damage. All 18 publishing comparisons matched CL12, including five expected refusals. All 40 page images from five historical files, eight reopened pages and three typography previews matched. These are fixture comparisons. The viewer script checks links and controls without a visual inspection.

The sibling folder verity-rebuild-worktrees/cl-13 contains steps.txt, commands.txt, archive.log, cases.json, tests-first.zip, build13.json, original-journal.log, moved-journal.log, structural.log, challenge.log, privacy-build.log, inventory.log, current-cli.log, publish-reconcile.log, reader.log, binaries.log, retained.log and verify.log.

The CL12 predecessor matched all 1,916 approved inputs. The 1,389-file starting tree had SHA-256 995e3f681d643f2542325c3becc21013c85867e7b189707b5b71dbe520e23502. Review uses focused.diff, actual.diff, final.txt and final.zip. The closed archive also includes the decision and updated tracker.

Shipping SHA-256 fb4988f61ff2ddb6ca956cef60900a9289293f9af641f78046bf5e7a6d9c7b7d.

## Independent review

A fresh Claude Fable reviewer approved marking CL13 Done on 23 December 2026. The reviewer read the full focused diff and manifest, checked the source and logs, and sampled the generated diff. Codex ran the tests and independently rehashed the 2,010 inputs before and after closure. See review13.json, verified-approval.log and verified-close.log.

Claude noted that the original opening-module probe also lacked a Path import. After approval, Codex ran a separate check outside the reviewed inputs. A copy of append_journal tried to call reconcile_save directly. Rust rejected this with E0624 as the only compiler error. See post-privacy/probe.log. This tests the narrower access from the journal itself.

The drive tests use a fixed local NTFS temporary drive. Claude also raised an unconfirmed pre-existing question about saved_pages. The pending attempt retains pages only in the Read phase. A separate investigation could determine whether an earlier write can be recognised as saved in another phase and then be followed by a failed append, leaving the page snapshot empty. This sequence has no confirmed reproducer. CL13 preserves the original rules.

~~~text
Slice: CL13
Final inputs SHA-256: 89b18a05ad58bbd4e1fa64640d610e58452115b0fa2545b75b8191b8a02b6025
Claude decision: Approved
~~~
