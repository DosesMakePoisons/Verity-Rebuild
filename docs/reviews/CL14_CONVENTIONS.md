# CL14 · Page measurements and paragraph rules

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decision register](../plans/book-magazine/decisions.tsv) · [Debugging guide](../plans/book-magazine/README.md) · [Contracts](../plans/CLEANUP_CONTRACTS.md)

John authorised CL14 only. Separate Claude Fable sessions wrote the tests and implementation. Codex compared the source, ran the checks and updated the register. Book and Magazine stay paused. Resize stays queued for CL15.

## A caption fits until it moves one count to the right

A publisher puts a 48 by 28 caption frame at (592, 812). Its right and bottom edges exactly meet the version 1 page. Move it to (593, 812) and it must fail. A picture can be smaller. Start with PUB-26 for the page counts, PUB-62 for the rectangle and PUB-140 for the text frame. Check the rectangle before investigating the frame key. A zero key on a bad rectangle still gives the rectangle error.

| Decision | Before and after | What enforces it |
|---|---|---|
| PUB-26 | Native foundation still uses page_size in [paper](../../desktop/src/paper.rs). Counts and conversion to lengths are unchanged. | The version 1 page is 640 by 840 raw counts. The file provides no physical scale. The legacy reopen test and cl14_legacy_counts_and_page_size_stay_640_by_840 check these values. |
| PUB-62, PUB-140 | The editor restore plan and native frame plan still use text_frame. It and [transform validation](../../desktop/src/book/transform.rs) used to supply separate copies of (48, 28). Both read TEXT_MINIMUM in paper now. | fits checks dimensions before subtraction and includes the exact edge. Nontext starts at 1 by 1. The bounded fallback for rotated objects stays in valid_item. The [seven frame cases](../../desktop/src/book/tests/cl14.rs) cover counts, key order, error strings, exact and crossed edges, extremes and unrotated items. |
| PUB-143, PUB-144 | [Keyboard](../../desktop/src/keyboard.rs) still reaches [editing](../../desktop/src/editor/editing.rs). Publication Tab requires a caret and skips a continuation. Ordinary Tab within a single paragraph inserts text. | page_four_keys, inline_tab_editing_and_history and the [seven new editor cases](../../desktop/src/editor/indent_bounds_tests/cl14.rs) check the routes, adjacent tab removal, steps, limits and history. |
| PUB-27, PUB-141, PUB-142 | [Formatting](../../desktop/src/editor/formatting.rs) used to combine the calculations with selection and actions. format_actions now calls paragraph_style in [paragraph](../../desktop/src/editor/formatting/paragraph.rs). | Only formatting and its children can reach the calculation. It takes overrides, a change and the existing magazine flag. The private indent helper guards typed First and Left bounds. Selection, character actions, leading resets and applying changes stay with the command. Existing crossed-bound tests cover refusals. |

## D · Shift+Tab moves a paragraph to the wrong place

First compare the caret, selection and any adjacent tab. For an indent step, inspect the flag passed to paragraph_style. Publication steps from zero reach 48, 96 and 120. The reverse from 120 reaches 96. The sample uses 18 and reverses from 120 to 102. Reversing a stored publication indent of 100 reaches 52. Check the returned override before looking at the action list or Undo. Another forward step at 120 must preserve both history stacks. The sample test drives forward formatting with IndentStep and reverse with Tab. It also exercises a literal tab separately.

In a disposable copy, the first wrong result appeared at the edge, the width minimum, the first magazine step, the sample reverse step or the capped forward step. Each deliberate change failed its named test while a neighbouring control passed. A separate experiment bypassed the no-change return. The same value still preserved history, so the editor test alone could not distinguish it. A direct check of the original and moved rules requires None at both limits and detects that bypass. A compiler check refused direct access to indent from the parent.

## Limits and evidence

The magazine flag, fixed page, legacy diagnostics and rotated extent limits remain. No new project setup, unit conversion, resizing policy or file change was introduced. The error message still spells out the text minimum. Tests keep that wording visible. The new frame matrix checks unrotated items. The complete transform fallback was compared to the original.

The initial lint run identified two redundant error conversions in the tests. Both were removed before freezing the controls. The first edge challenge returned an error instead of a panic. The harness now checks the exact error. Three pre-existing formatting differences in indent_bounds_tests.rs were left intact. Comparing the entire raw and formatted files before and after showed only the same new test registration. The other seven Rust files passed full formatting checks. See initial-baseline-lint.log, initial-format.log, initial-challenge.log, history-challenge.log, rule-probe.log and indexes.log.

## Results

All 27 focused cases passed before and after the move. The 384 Record, Door and command-line tests passed in both profiles on both versions. The desktop passed 601 development checks, 664 journal-enabled release checks, 913 ordinary release checks and five separately run timing checks. All 904 previous desktop tests remain. The 23 standalone checks also passed. Selections overlap. Strict lint, touched Rust formatting, source maps, the inventory, the tracker viewer script, shipping contents and binary provenance passed. The public item map did not change.

Ten compatibility cases passed. The current release command-line tool matched the archived tool byte for byte on the edited trim journal and its backup. Three preview approvals were refused after intervening damage. All 18 publishing comparisons matched CL13, including five expected refusals. All 40 page images from five historical files, eight reopened pages and three typography previews matched. These are fixture comparisons. The viewer script checks links and controls without a visual inspection.

The sibling folder verity-rebuild-worktrees/cl-14 contains steps.txt, commands.txt, archive.log, cases.json, tests-first.zip, build14.json, baseline1.log, moved.log, structural.log, challenge.log, privacy-build.log, inventory.log, current-cli.log, publish-reconcile.log, reader.log, binaries.log, retained.log and verify.log.

The CL13 predecessor matched all 2,010 approved inputs. The 1,396-file starting tree had SHA-256 e7cb86cdc9ee018a1f6d04cc3d1e48770a7c5ab6b0e1f97cf8671c7ca937d721. Review uses focused.diff, actual.diff, final.txt and final.zip. The closed archive also includes the decision and updated tracker.

Shipping SHA-256 5770ad78e0f48f0b1826ba0cc660c0301cd63b92565ac834e7a3e25502712f29.

## Independent review

The separate read-only Claude Fable reviewer approved the exact inputs. The reviewer inspected the complete focused diff and live sources and relied on Codex for executing tests, checking generated files and verifying both manifests. The remaining literal dimensions in the diagnostic and rotated fallback and the limits of fixture comparisons were recorded without blockers. See review14-request.txt and review14.json in the sibling evidence folder. Codex rechecks the digest before and after closure in verified-approval.log and verified-close.log. The dated review, tracker status and file listing are the only closure changes.

Claude's verdict follows verbatim.

> **APPROVE marking CL14 Done** on final inputs SHA-256 `dc4639a0bf83b7bda7f7849877926bfebde2fb45751acb1e27a0b2cb4e408cdb` (final.txt), against CL13 closed tree SHA-256 `e7cb86cdc9ee018a1f6d04cc3d1e48770a7c5ab6b0e1f97cf8671c7ca937d721`.

~~~text
Slice: CL14
Final inputs SHA-256: dc4639a0bf83b7bda7f7849877926bfebde2fb45751acb1e27a0b2cb4e408cdb
Claude decision: Approved
~~~
