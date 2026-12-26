# CL16 · Contents growth, reading order and rollback

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decision register](../plans/book-magazine/decisions.tsv) · [Debugging guide](../plans/book-magazine/README.md) · [Contracts](../plans/CLEANUP_CONTRACTS.md)

John authorised CL16 only. Separate Claude Fable sessions supplied the initial cases and the implementation. Codex added a growth failure case, corrected the setup of a full checkpoint test, traced the consumers, compared the source and ran the checks. Book and Magazine remain paused. CL17 retains folios and link targets. No preset, saved format or default changed.

## D · A continuation is in the wrong place

In the sample issue a publisher makes a frame on the second page a contents frame. The headings need a further sheet. The new sheet occupies physical slot 8, counting from zero. It appears third in the reading order. A second pass confirms that order. Repeating the same command internally with the same inputs needs no new pass. A forced recalculation takes one pass and adds no duplicate.

If that sheet follows the cover instead, check the tail recorded by collect_pages and the parent used by arrange_pages before inspecting the displayed number. In a disposable copy, attaching it to the first sheet produced a different order in cl16_growth_appends_a_ninth_sheet_after_its_lead. If the order is correct, follow the heading position and destination consumers below.

**Which pages should survive a refusal?** The checkpoint determines the answer. Forcing four unsuccessful passes during first growth restores the eight original sheets. Forcing the same failure on an already accepted nine-sheet issue preserves all nine. Each reports “Contents page numbers did not stabilize. Resize the contents frame.” The next ordinary call with unchanged inputs keeps the warning. A forced retry recomputes and clears it on success.

## Responsibilities and enforcement

[overflow.rs](../../desktop/src/book/overflow.rs) went from 394 lines to 147. It still owns the ordinary entry points, four-pass limit, rollback and page queries. Three private children now hold the decisions that used to sit between them. The register links each rule to its callers, controls and failure checks.

| Decision | Code and permitted effects | How to check it |
|---|---|---|
| PUB-152 · Reuse | [inputs.rs](../../desktop/src/book/overflow/inputs.rs) reads the relevant frame roles, first runs, rectangles, heading rows, table parts and customizations. Only the existing diagnostic evidence needs access to the individual rows, custom flags and frame pages. | Compare cached and freshly collected inputs. paginate skips equal inputs. repaginate always tries. With no contents frames or automatic sheets there can be no input record. |
| PUB-154–155 · Reading order | [order.rs](../../desktop/src/book/overflow/order.rs) identifies visible leads, asks for each flow and collects occupied pages and authored tails. arrange_pages reads the saved sequence, skips removed or unused uncustomized sheets and applies the existing table arrangement last. | Only plan_pages can cause growth through fill_shared. These functions cannot install a new reading order independently. Compare native slots, manual sequence and displayed order separately. |
| PUB-156–157 · Growth | [continuation.rs](../../desktop/src/book/overflow/continuation.rs) measures the remaining entries, requests native slots, appends the header, body and footer with their editors and page records, replaces the native state and measures again. The fixed recipe stays visible here. | A zero capacity identifies the exact heading before allocation. An interrupted append may already have added editors. A compiler check prevents the parent from calling append directly. The comparison-only fill_chain stays under the test configuration. |
| PUB-30, PUB-153 · Ordinary rollback | settle installs each changed order and invalidates destinations and previews. repaginate records a diagnostic on failure, restores live and order, truncates pages, stories, observed artwork, editors and preview slots, refreshes inputs and clears a hidden browse target. | Check the lengths and identities. Restored preview capacity does not imply that rendered preview pixels were retained. The test-only TURNS counter counts plans that reach the order comparison. An earlier failure can have zero completed plans. |
| PUB-158 · Command trials | [outcome.rs](../../desktop/src/book/overflow/outcome.rs) uses the same solver. A previously standing warning can survive only with matching evidence, expected order and page count. [Page](../../desktop/src/book/pages/trial.rs) and [insert](../../desktop/src/book/insert/trial.rs) checkpoints own the wider restoration. | Follow the caller on refusal. Ordinary truncation alone cannot restore a change to an existing page. A matching message alone cannot establish a repeated warning. See the [Repair 13 review](REPAIR_13_PAGINATION.md). |

The original Auto, signature, customized and frame helpers stay with the shared page representation. Manual page creation also uses frame. total, rank, number, reading, page_name, check_overflow and parent_if_hidden stay beside the installed order. The former public paths for Inputs, Diagnostic and Standing remain intact. The moved functions use explicit imports. No new command, global helper or alternate publishing route was introduced.

## Consumers of the settled order

| Follow this symptom | Read these callers |
|---|---|
| Stale heading or contents row | [Publication acceptance](../../desktop/src/book/acceptance.rs), [artwork](../../desktop/src/book/art.rs) and [opening](../../desktop/src/book/opening.rs) reach ordinary pagination. [refresh_positions](../../desktop/src/book/threads.rs) discards destinations and reconstructs heading positions from the current stories and editors. [entries_by and flow](../../desktop/src/book/threads/contents.rs) use visible pages and reading rank to order and number rows. |
| Stale thumbnail, field or destination | [invalidate_page_order](../../desktop/src/book/docks/sheets.rs) clears the destination cache and sizes and empties previews on changed order. [Field invalidation](../../desktop/src/book/fields/display.rs) removes entries whose displayed content changed. [resolve](../../desktop/src/book/fields.rs) partitions contents and routes other fields to their existing targets. |
| Wrong sheet after navigation or Undo | [Visit planning](../../desktop/src/book/scroll/visit.rs), [scrolling](../../desktop/src/book/scroll.rs), [page targeting](../../desktop/src/book/pages/target.rs) and [replay](../../desktop/src/book/art/replay.rs) consult the displayed order. [Reset](../../desktop/src/book/pages.rs) starts from the saved sequence, invalidates views and forces a new calculation. Native flow publication and Undo of a missed Add can clear cached pagination. |
| Output differs from the editor | [Page export](../../desktop/src/book/studio.rs) and [reading export](../../desktop/src/book/reading.rs) check the diagnostic before producing output. [Recovery comparison](../../desktop/src/book/resize_recovery/comparison.rs) walks the current display order. |

The input snapshot, current native slots and current editor bindings provide the evidence for these checks. No new revision counter was added. The separate consumers.log lists lexical leads before and after the move. It includes test helpers and unrelated receivers with the same names. It cannot prove dynamic dispatch by itself.

## Controls and limits

The [seven composition tests](../../desktop/src/book/regression/page_baseline/acceptance/trial/pagination/cl16.rs) cover growth, a cache hit and forced retry, exhaustion during and after growth, repeated full diagnostics, zero capacity and an interrupted append. The first direct setup for the full checkpoint lacked published story identities. The corrected case creates the contents frame through the editor command before comparing saved parts, editor drafts, history, order and diagnostic. The other low-level cases deliberately exercise composition without publishing. The earlier contents_parity, overflow_automatic_pages_and_navigation and page-trial tests remain in place.

Five disposable changes shorten the loop, disable input reuse, omit order restoration, retain orphan editors or attach the continuation to the wrong parent. Each is paired with a passing neighbour. The first attempt to misplace the page left a variable unused and the compiler refused it. The repeated check explicitly discards that variable so the test can inspect the wrong order. See initial-baseline1.log, initial-controls.rs, initial-challenge.log, challenge.log, privacy-build.log and consumers.log. No fault injection was added to production. The forced limit checks exercise the existing failure path. They do not claim a naturally oscillating manuscript.

## Results

All 55 focused cases passed before and after the move. The 384 Record, Door and command-line tests passed in both profiles on both versions. The desktop passed 614 development checks, 677 journal-enabled release checks, 926 ordinary release checks and five separately run timing checks. All 924 previous desktop tests remain. The 23 standalone checks also passed. Selections overlap. Strict lint, touched Rust formatting, source maps, the inventory, the tracker viewer script, shipping contents and binary provenance passed. The public item map stayed unchanged.

Ten compatibility cases passed. The current release command-line tool matched the archived tool byte for byte on the edited trim journal and its backup. Three preview approvals were refused after intervening damage. All 18 publishing comparisons matched CL15, including five expected refusals. All 40 page images from five historical files, eight reopened pages and three typography previews matched. These are fixture comparisons. The viewer script checks links and controls without a visual inspection.

The sibling folder verity-rebuild-worktrees/cl-16 contains steps.txt, commands.txt, archive.log, cases.json, tests-first.zip, build16.json, baseline1.log, moved.log, structural.log, challenge.log, privacy-build.log, inventory.log, current-cli.log, publish-reconcile.log, reader.log, binaries.log, retained.log and verify.log.

The CL15 predecessor matched all 1,958 approved inputs. The 1,408-file starting tree had SHA-256 b3eec7f4cafa5fe0a1ed8177b4ab00230ccac6bc428b3d7535d0c3a556495651. Review uses focused.diff, actual.diff, final.txt and final.zip. The closed archive also includes the decision and updated tracker.

Shipping SHA-256 2abbc5a51824ab74e2adb51fa2d255996a20880cf159e87083ddc40e5dad02f2.

## Independent review

A separate read-only Claude Fable session approved CL16. It compared the live source and focused diff, tests, caller records, sampled evidence and generated entries. Codex ran the tests and verified all 1,941 entries. See review16-request.txt, review16.json, verified-approval.log and verified-close.log in the sibling evidence folder.

The reviewer recorded these limits without blockers.

- Exhaustion was forced. The small Shape checks compare editor presence and preview count. The separate published retry fixture checks a fuller checkpoint. During growth the diagnostic is recorded against the attempted layout before truncation. That case checks the message. It does not establish that the failed attempt qualifies as standing evidence after restoration.
- Command-trial rollback continues to rely on the existing paginate13 cases. The new tests exercise ordinary pagination. PUB-152's empty-input return was checked in the unchanged source and has no new dedicated case.
- The consumer scan is lexical. It cannot establish indirect calls on its own.

Claude's verdict follows verbatim.

> **Decision: APPROVE marking CL16 Done on final inputs SHA-256 `da974de1cf573177d826cd84a652a83b86f37aef801278f4d88ef6115be54870`** (final.txt), compared against the CL15 closed tree SHA-256 `b3eec7f4cafa5fe0a1ed8177b4ab00230ccac6bc428b3d7535d0c3a556495651`.

~~~text
Slice: CL16
Final inputs SHA-256: da974de1cf573177d826cd84a652a83b86f37aef801278f4d88ef6115be54870
Claude decision: Approved
~~~
