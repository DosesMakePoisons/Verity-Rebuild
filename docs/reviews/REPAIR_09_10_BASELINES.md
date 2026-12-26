# Insert and resize baselines · 09 and 10

[Repair tracker](../plans/REPAIR_TRACKER.md) · [Insert cases](../plans/REPAIR_2_TECHNICAL_INSERTS.md) · [Resize cases](../plans/REPAIR_3_RESIZE_CANCELLATION.md) · [Joint cases](../plans/REPAIRS_1_TO_3_SHARED_CONTRACT.md)

These are comparisons for the next changes. A test that reproduces broken cancellation is successful evidence of the defect. The cancellation still needs fixing. No user decision, storage rule or product behaviour changes here.

## What ran

The adjacent worktrees directory `repair-01-09-10` holds the evidence. The reference for this comparison is the [reviewed local permission checkpoint](REPAIR_1A_RECOVERY_PERMISSIONS.md) on top of `48e8271`. All 800 source and build inputs were verified before work. The changed-input list SHA-256 was `c0d5b41716cf9159fb82dd851aea6d646791e2145ff9e7929b42b388a201ac33`. A plain checkout of the commit would omit earlier repairs.

- **Original executable.** `baseline.log` ran the original journal-enabled debug executable built in the main checkout before any A04 test or implementation edit. It finished with 176 passes, no failures and one skipped timing test. That timing check ran separately on the final release build. A separate selection from that same executable passed 47 checks in `baseline-selected.log`. See `commands.txt` for the filters. The selections overlap.
- **Controlled experiments.** `before.zip` contains the 800 inputs. The isolated copy under `controls/` received observation code only. `probes.diff` produced `controls4.log` (five checks), then `supplement.diff` added comparisons in `supplement2.log` (two). For the combined fixture overlay `baseline-probes.zip` on `before.zip` in a separate directory. Run `cargo test --locked --offline --manifest-path desktop/Cargo.toml --features journal-tests -- baseline09_ baseline10_ --nocapture --test-threads=1` there. Use these as evidence only. The probe widens a field, substitutes dialog responses and interrupts cancellation. None of it belongs in the product tree.
- **Fixture corrections.** The first frame comparison asserted internally before the second fault could run. Comparing the identities directly exposed both outcomes. The first Redo fixture tried to edit an empty linked frame. Showing frame zero first corrected the setup. The successful runs above supersede those fixture errors.

## 09 · Technical inserts

| Area | Observation | Evidence and limits |
|---|---|---|
| One object, repeat Apply, Undo and Redo | Equation, Graph, Plot, Callout, Code and Table each installed one part on the Added blank at slot 8. Page order stayed unchanged. Repeating the model added no asset. Undo removed the part and Redo restored it. | Direct install in `controls4.log`. The native dialog round-trip check ran separately. All six visible user workflows still need testing. |
| Failed input and correction | A malformed row left the pages alone. A division by zero returned the grid with “Publisher edit” and the erroneous formula still present. Cancel made no page change. Correcting the value installed the table and one Undo restored the pages. | `controls4.log`, `supplement2.log`. The latter uses the real [technical command loop](../../desktop/src/book/insert.rs) and scripted dialog responses. Real launch, malformed output and clipboard variants remain separate. |
| Multi-part edits | The 85-row table used slots 8, 9 and 10. Shrinking left both extra pages in place. Regrowth used 8, 11 and 12 ahead of 9 and 10. Undo returned to the short version. | `controls4.log`. Slot numbers were logged. Freshness, part counts and restored order were asserted. Existing `insert_table_pages_and_history` and `table_growth_replay` also exercised reload and grouped history. |
| Failure after growth and after private publication | The existing late allocation failure restored native data, slots, assets, pages and dirty status. The E07 controls retained the preceding paragraph and previous Redo on rollback. One grouped success owned just the table. | `baseline-selected.log`, [growth](../../desktop/src/book/regression/growth.rs), [E07](../../desktop/src/book/regression/page_baseline/acceptance/trial.rs). These include a counter limit and injected stops. No claim about every write between those stops. |
| Copying cost | [The trial](../../desktop/src/book/insert/trial.rs) clones live state, artwork, page and story vectors, order and positions. It retains original asset keys and truncates or invalidates derived state on rollback. | Source inspection. No timing or memory claim. Keep this implementation as the reference until narrower preparation proves equivalent. |
| R2.16 and TD70 | Two automatic contents siblings, slots 8 and 9, follow manual page 1. A table beginning on 8 used 8, 10 and 11. Display order was 1, 8, **9**, 10, 11, 2. Manual order was 1, 10, 11, 2. Undo restored the prior orders. | `controls4.log`. Observed placement, with Undo asserted. The second contents page interrupts the table. Continuous placement remains John's preference pending a decision about locks and priority. |

**Carry into 12 and 18–20.** Capture each missing comparison on the old fixture before changing its route. Include reversed page order, moved and rotated parts, collisions, broken groups, size limits, stale targets, every failure during placement and grouping, pagination diagnostics, replay and file failures, and partial print ranges. The current controls cover parts of R2.01–15 and R2.17–18 and the joint workflow. They do not clear those tests.

## 10 · Resize cancellation

The real [editor](../../desktop/src/editor/resize.rs) takes the gesture before asking the [linked story](../../desktop/src/book/native/gestures.rs) to cancel. The story takes the staged layout before reconstructing and adopting the original frames. The following faults are deliberate stops at these two boundaries. No spontaneous reconstruction or adoption error was observed.

| Scenario | Result |
|---|---|
| Existing pointer workflow | `resize_reflow_cancel_commit_and_undo` exercised mouse movement and release, focus loss, layout comparison, Undo and Redo across composition modes. `automatic_keep_resize_and_cancel_match_fresh` compared fresh layout. `combined_resize_matches_live_and_reopened_history` exercised both selection directions and earlier linked typing. See `baseline-selected.log`. |
| Preview grows two frames to three | Ordinary cancellation restored the two original bindings. Both forced failures left the third binding in the editor. The next Cancel returned success even with the fault still armed. A further Cancel with the fault removed also returned success without restoring the original. The accepted document stayed unchanged. See `controls4.log`. |
| Earlier typing had already grown a third page | The preview contracted the chain to two frames. Either failure left two bindings in the editor while the publication still had three. The gesture was gone. Another Cancel and a trailing finish could not restore the original. See `controls4.log`. |
| Earlier Redo | With a pending text Redo and the growing preview, both forced failures preserved the words and stack depths of zero Undo and one Redo. The frame mismatch remained. See `supplement2.log`. Depth alone cannot prove the entire Redo branch. |

**Carry into 21–22.** Require a recoverable original frame even after permanent failure. Compare exact history contents, slot ownership, preferred horizontal position and selections, stale or independently replaced hosts, no-growth previews, proxy and unrelated controls, the full event matrix, repeated refusal, post-commit synchronisation and display, Close and reopen. The observations above do not prove the proposed fallback or clear R3.01–17 or S.03. No resize repair was made.

## Independent review

Claude approved these two partial baselines after reviewing the original run, supplemental results, probe changes and deferred variants. The [01 review](REPAIR_01_A04_COMPLETION.md#independent-review) records both passes. The detailed responses are in `review.json` and `recheck.json`. Neither verdict clears the R2, R3 or joint acceptance cases. No approval to connect recovery or change resize or insert behaviour follows from this record.
