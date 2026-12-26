# Repair 05 · Recover a pending paragraph

[Tracker](../plans/REPAIR_TRACKER.md) · [Pending input](../plans/REPAIR_1A_PENDING_INPUT.md) · [A03 and A04](../plans/REPAIR_1A_A03_A04.md) · [Caller checks](REPAIR_04_CALLERS.md) · [Common save checks](REPAIR_08_COMMON_SAVE.md)

A publisher adds a paragraph and asks for another page. If the paragraph has already grown onto a continuation when processing stops, the issue shows **Edit pending**. **Retry edit** (F5) finishes the paragraph on the same pages. The publisher still chooses whether to add a blank page or save the issue. Neither command is replayed.

## What the publisher can do

- Ctrl+C retrieves pending story text without formatting. With an uninserted composition, copy that first. A failed copy keeps the words available. The publication keeps the formatted draft.
- For a rejected automatic linked change, F5 checks the source and the editor. A changed allocator with unchanged rows can be measured once from the formatted text. A replaced story, changed host, new session or changed history cannot borrow that permission.
- Before acceptance, **Undo pending edit** (F4 or toolbar) shows the old and rejected text. The publisher can keep the draft or confirm its withdrawal. The earlier selection, editor revision and both history branches return. The one-step receipt in [Door](../../crates/door/src/story/editing.rs) keeps the previous host binding. [Document](../../crates/document/src/story/session.rs) retains the displaced Redo branch and restores the original fragment counter. A separate publication allocation remains spent and unsaved. The saved representation is unchanged.
- Ordinary first-sync refusals retain their existing verified retry and copy route. Withdrawal is limited to a verified unaccepted linked text edit. After adoption, retry can only complete outstanding work. If installation cannot be verified, mutation stays blocked. Text remains available. An artificially parked uninstalled proposal cannot be reassigned. No user route to that state has been demonstrated.
- A window Close that first encounters the problem stops. The next deliberate window Close can offer Stay open, Retry and stay open, or Leave without saving. A second prompt must confirm losing pending text, earlier work and history. Cancellation, unavailable consent or a changed basis keeps the issue open. Closing as part of Open cannot reach the loss exception. This is a loss decision, never successful recovery.
- A save problem keeps **Check save** in the footer alongside the edit warning. Retry does not write, finish an interrupted backup, mark anything saved or grant consent. Completing a backup and saving the new issue are separate decisions.

## Evidence and scope

The existing checkout matched the 04 archive before work. The [live cursor](../../desktop/src/book/acceptance/resume.rs) records the next operation using the [same completion order](../../desktop/src/editing/completion.rs) as the isolated cases. Full comparisons run on interruption and recovery. A normal linked installation records its queue and allocator without copying the history tables. The sequence change on page one leaves the prior artwork for capture. A held preview can be cancelled across an interruption on a verified basis.

| Check | Result |
|---|---|
| [Live publication and commands](../../desktop/src/book/regression/page_baseline/pending/live.rs) | Interrupted first sync, completion and linked growth retain the paragraph and the original page. A repeated stop can resume again. An accepted paragraph survives a separate Save and reopen. |
| [Linked correction](../../desktop/src/book/regression/growth/release/withdrawal/live.rs) | Repeated refusal, cancellation, failed restoration, selection, Redo and stale measurement are covered. A corrected edit can follow. |
| [Save and display](../../desktop/src/book/regression/page_baseline/pending/recovery.rs) | Three actual interruption states crossed with Retry, Inspect, Incomplete and Frozen. Both warnings survive stale success messages. Refusals retain disk and backup bytes. |
| [Writer counters](../../desktop/src/book/regression/page_baseline/pending/controls/storage.rs) | Save, Save As, Open, Ctrl+S, window Close, direct write, proof and export were checked. The shared keyboard handler runs after platform-specific key filtering. Scripted answers exercise the desktop decisions. Separate Windows Forms automation checked the three prompts, safe defaults and six outcomes with long Unicode text. |
| [Private controls](../../desktop/src/book/regression/page_baseline/pending/controls/recovery.rs) | Cancelling a rotation, dimension, frame, artwork, spacing or transform preview leaves the accepted parked story available to finish. This does not settle the separate forced resize faults in 21. |

The earlier traces remain in the 01–04 archives. Some historical test names still describe those defects so the test inventory can be compared directly. Their current assertions require the repaired result. The separate contents assignment scenario remains outside the live text entry condition.

The evidence directory is `C:/Users/John/Desktop/Projects/verity-rebuild-worktrees/repair-05`. See `tests-first.log`, `more-red.log`, `g3-first.log`, `door-first.log`, `export-first.log`, `matrix3.log`, `private-first.log` and `claude-first.log`. The first editor reconstruction lost old page bindings and incremental work. The replacement retains a single reversible step in place. The first full run after that change restored those tests. The warning matrix also exposed an absent preview slot after shortening a story. The display now skips only the omitted draft frame.

## Final checks

Claude approved the bounded live recovery changes on the formatted candidate after checking the suite results and corrected digest in the evidence. See `approval05.json`. Claude reviewed the logs without running the tools. The general suite log records a fresh compile of `verity_c11-f20c2790d32dfcb3.exe`. The original executable digest check covered the shipping and focused test builds only.

The initial independent review withheld approval. Three new failing tests showed that a private frame could strand a committed proposal, F4 could give a misleading answer and an unsettled editor could enter a private insert trial directly. The recheck accepted all three fixes and the private cancellation follow-up subject to the general suite. See `review05.json`, `changes05.diff`, `recheck05.json` and `pinned05.log`. The recheck request cited the pre-format digest by mistake. The 467-line comparison used the formatted files. All 825 candidate inputs match the final archive byte for byte. The modified-input SHA-256 is `99c4ecfd3353d3dce246a9f787e1cac2c3a92f3bc0db3d425330c67f7f913119` over `48e8271`. The delta from 04 covers 70 files including the common 08 tests.

- The general release suite passed 594 cases. The four failures were exactly the known R1.04 cases for 11. All five separate tests passed. The increase from 589 was five new cases after review.
- Development selection 190, release selection with journal tests 261, isolated rules 23. No earlier test names dropped from those selections. Document 101, Door 114 and Record 259 passed. These selections overlap.
- Strict Clippy passed for the desktop and affected crates. Formatting passed for the changed Rust files. The four unrelated formatting differences remain untouched. Debug builds reported Windows access-denied notes when finalizing some incremental caches. The builds completed.
- `commands.txt`, `manifest.txt`, `final.zip`, `final.diff`, `verified-final.log` and `dialogcheck.log` record the inputs and checks. The default release build excludes the tested journal and interruption hooks and the disposable baseline probes. The shipping and test executables matched their symbol files.

## Limits

The tests use synchronous commands, scripted dialog decisions and injected interruptions. They do not establish a naturally occurring failure at every step, system shutdown behavior, the full Windows storage matrix or recovery in every damaged publication. The emergency decision is confined to the explicit window event. A non-linked drag can still give a generic changed-target explanation on Retry. Ordinary first refusal has no F4 withdrawal. Keep the separate end-to-end acceptance of Repair 1A for 06, including a negative control for a changed basis during private cancellation. Preserve the earlier unconfirmed X14 and native reading observations for 07. No release approval or commit.

