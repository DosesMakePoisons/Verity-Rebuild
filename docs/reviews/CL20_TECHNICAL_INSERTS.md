# CL20 · Technical insert submission and placement

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decisions](../plans/book-magazine/decisions.tsv) · [Debugging guide](../plans/book-magazine/README.md) · [Contracts](../plans/CLEANUP_CONTRACTS.md)

John authorised CL20 only. Separate Claude Opus sessions wrote the cases and the implementation. Codex checked the cases, strengthened their assertions, applied the proposed edits with the exact source blocks, edited the module comments and ran independent verification. CL21 stays queued. No Book and Magazine programme row changed.

## D · A second table would split the first

The first table has three parts on sheets 8, 10 and 11 in the test's zero-based numbering. Sheet 9 is another contents page. It displays after the table. A publisher now inserts a second three-part table on sheet 8. Allowing a gap in the new table would still separate parts of the first.

1. Follow [New Table](../../desktop/src/book/workspace/actions.rs) or [Edit Insert](../../desktop/src/book/object.rs) into [technical](../../desktop/src/book/insert/session.rs). Compare the selected page, the captured members and the actual reply. The refusal must return the new table's model, including the cell reading “Second table”.
2. Check the proposed display order against the order on entry to [installation](../../desktop/src/book/insert/trial.rs). The [neighbour rule](../../desktop/src/book/insert/runs.rs) checks a previously adjacent pair of surviving parts on a contents source. It excludes the edited group. Both the insert and [page command](../../desktop/src/book/pages/trial/command.rs) call that rule.
3. The trial must withdraw the attempted installation before offering correction. Inspect the saved assets, preview pixels, history and order. Cancel must leave the first table intact. The publisher may instead change that table's own placement. Undo restores the original pages and order.

## Responsibilities and permitted effects

| Decision | Owner and callers | What stays or moves |
|---|---|---|
| PUB-59, 175 | [Session](../../desktop/src/book/insert/session.rs) and [dialog](../../desktop/src/book/insert/dialog.rs) | technical still handles the requested page, activation, capture and feedback. prompt retains the submitted draft and distinguishes correction from a stale target. response retries an adapter failure once during correction. The PowerShell adapter encodes and decodes the reply. No trial writes here. |
| PUB-45, 176–177 | [Submission](../../desktop/src/book/insert/submission.rs) calls the [target checks](../../desktop/src/book/insert/target.rs), typesetting, preview decoder, publication and installation. | Outcome, Refusal, its string conversion and submit moved from session.rs. The test-only install, edit_group and direct moved with their shared entry. The target is verified before comparing the original model. Only changed input reaches composition. Decode every part before publishing earlier typing. Check the target again and check an alternate start when applicable. |
| PUB-47, 178 | [Continuity](../../desktop/src/book/insert/continuity.rs) and [placement](../../desktop/src/book/insert/trial/placement.rs) | Keep the requested start, retained positions and gap rules separate from preparing and checking extra sheets in native and manual order. Display order is derived separately. These existing owners and the blank recipe stay unchanged. |
| PUB-179–180 | [Candidate parts](../../desktop/src/book/insert/trial/parts.rs) | upsert moved from insert.rs and remove_part from trial.rs. Only apply_parts calls them. They update candidate page objects and angles. They cannot write a journal, publish a page or accept history. Check anchors, equation references and shared definitions before shortening. |
| PUB-46, 48 | [Trial](../../desktop/src/book/insert/trial.rs), [pictures](../../desktop/src/book/insert/trial/pictures.rs) and [protected runs](../../desktop/src/book/insert/runs.rs) | install_trial owns admission, checkpoint, protection and restoration. apply_parts coordinates the candidate, picture storage, publication and checks. check_trial_entry stays test-only. The rollback point follows accepted prior typing. A later refusal must preserve that typing. |

[insert.rs](../../desktop/src/book/insert.rs) keeps the model, defaults, formula plot example, validation and merges, part and reading queries, group lookup, selection, preview cache, foreground drawing and test proof helper. They do not install insert parts. The test parents gained one registration each. Existing test functions stayed in place.

The dependency direction is from desktop session to submission, then to trial and its private page writers. The result types and submit are visible within insert. The two page helpers are visible within trial. No forwarding method or new dependency was added. The desktop-facing session still accesses Book and App. The submission still calls the existing Book methods. The parent imports in insert.rs and trial.rs and the shared preview decoder import in book.rs remain for CL23's caller audit. No permission, layout policy or saved format changed.

## Tests and limits

- [Refused edit and Redo](../../desktop/src/book/regression/page_baseline/acceptance/trial/requests/membership/cl20.rs) edits a selected continuation. Division by zero in D2 must return the exact formula message and preserve the whole draft. Try both the original model and Cancel. Each sequence composes only the bad draft, enters no trial and keeps the previous Redo usable. Redo actually moves the frame.
- [Neighbour protection](../../desktop/src/book/regression/page_baseline/acceptance/trial/pagination/placement/cl20.rs) drives the dialog loop through a late placement refusal and Cancel. It compares the full checkpoint and image pixels, exercises the allowed edit on the first table, checks every part, then undoes it.
- The new tests script replies. The neighbour case uses controlled three-page prints. The invalid formula uses real composition. Existing cases exercise the PowerShell adapter with scripted actions. These checks do not assess interactive usability or every possible combination of overlapping tables.

All 30 functions across the three original modules and two new modules matched byte for byte from fn through the closing brace. Seven moved, including the conversion and three test helpers. The verification also compared the frozen tests, inspected imports and checked caller names and the files left in place.

## Deliberate failures

Each fault ran in a separate build with a passing neighbouring case. The source files were restored and checked afterwards.

| Fault | What caught it |
|---|---|
| Return a default table instead of the submitted draft | The second dialog model lost the invalid cell. |
| Bypass unchanged Apply | An unexpected trial first tripped a growth assertion in the trial observer. With just that observer removed in the disposable copy, the clean case still passed and the faulty case composed twice instead of once. |
| Ignore the protected neighbour refusal | The second insert succeeded and left the expected Cancel reply unused. |
| Leave a stored picture behind after rollback | The restored asset map differed from the checkpoint. |
| Keep a shortened table's surplus objects | table26_edit_shrink found three parts where only one should remain. |

The compiler also refused the deliberate attempt to call trial::parts::upsert from insert.rs. The parent cannot bypass the private parts module. See challenge.log, double.log and privacy-build.log.

## Results

All 99 focused cases passed before and after the move. The 384 Record, Door and command-line tests passed in both profiles on both versions. The desktop passed 633 development checks, 696 journal-enabled release checks, 945 ordinary release checks and five separately run timing checks. All 948 previous desktop tests remain. The 23 standalone checks also passed. Selections overlap. Strict lint, touched Rust formatting, source maps, the inventory, the tracker viewer script, shipping contents and binary provenance passed. The public item map stayed unchanged.

Ten compatibility cases passed. The current release command-line tool matched the archived tool byte for byte on the edited trim journal and its backup. Three preview approvals were refused after intervening damage. All 18 publishing comparisons matched CL19, including five expected refusals. All 40 page images from five historical files, eight reopened pages and three typography previews matched. These are fixture comparisons. The viewer script checks links and controls without a visual inspection.

The sibling folder verity-rebuild-worktrees/cl-20 contains steps.txt, commands.txt, archive.log, cases20.json, tests-first.zip, build20.json, baseline1.log, moved.log, structural.log, challenge.log, double.log, privacy-build.log, inventory.log, current-cli.log, publish-reconcile.log, reader.log, binaries.log, retained.log and verify.log.

The CL19 predecessor matched all 1,975 approved inputs. The 1,431-file starting tree had SHA-256 7e6c184bbe9b283b10aeae0739fd08264c7e9e2ea36044159b4b8a1c6dad8614. Review uses focused.diff, actual.diff, final.txt and final.zip. The closed archive also includes the decision and updated tracker.

Shipping SHA-256 b00839917c1f4fc74439219b125d56c31008489801a6dc6a1dab077601ed8030.

## Independent review

On 23 December 2026 a fresh read-only Claude Opus session approved CL20. The reviewer checked the diff, active callers, scope of the new modules, rollback, the frozen tests and five fault results. Codex independently verified the 1,968 inputs and source archive. See review20-request.txt, review20.json, verified-before.log, verified-approval.log, verified-close.log and closing.log.

The reviewer noted that the ignored neighbour refusal triggered the scripted reply count first. This catches the unexpected success before the explicit state comparison runs. The controlled prints and scripted dialog limits above remain. No blockers. The CL20 status in the tracker header and row records the pause before CL21.

> **Verdict: APPROVE.** CL20 can be marked Done. The approval is bound to final inputs SHA-256 `939b3fca76a9ac27e5d04abd467dfed4c2763d72047914484db3611e4592fda4` (final.txt, 1,968 entries), on CL19 closed tree SHA-256 `7e6c184bbe9b283b10aeae0739fd08264c7e9e2ea36044159b4b8a1c6dad8614`.

~~~text
Slice: CL20
Final inputs SHA-256: 939b3fca76a9ac27e5d04abd467dfed4c2763d72047914484db3611e4592fda4
Claude decision: Approved
~~~
