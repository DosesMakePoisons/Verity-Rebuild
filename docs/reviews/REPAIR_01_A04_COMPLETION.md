# Repair 01 · Finish an accepted edit in isolation

[Master list](../plans/REPAIR_TRACKER.md) · [Contract and order](../plans/REPAIR_1A_A03_A04.md#safe-order) · [Cases](../plans/REPAIR_1A_A03_A04_TESTS.md) · [Insert and resize baselines](REPAIR_09_10_BASELINES.md)

**Scope.** After successful first synchronisation, keep one record of the next unfinished operation. If pagination has already created a contents page, the edit must be able to finish without creating another. A change to that page or its owner interrupts recovery for inspection. This implementation is compiled only into tests. The publisher still uses the original [acceptance path](../../desktop/src/editing/acceptance.rs). The live false Saved case, explicit Retry and withdrawal remain open.

## Ownership

- [Completion](../../desktop/src/editing/completion.rs) owns the sequence and progress. The first successful handoff records history dirty even if only Redo changed. Both uninterrupted and resumed work use the same steps. A quiet call still drains old previews. A private drag skips capture. Advice is computed again after interrupted delivery. Reusing completed work is refused.
- The existing [desktop operations](../../desktop/src/book/acceptance.rs) own position updates, artwork capture, pagination, synchronisation, fields and preview invalidation. The [isolated adapter](../../desktop/src/book/acceptance/isolated.rs) calls those operations with an explicit comparison before each step. It lives outside normal input, permission, storage, trial and command dispatch.
- The adapter copies test data to compare before and after. It is deliberately too expensive and incomplete for live use. Real recovery needs compact evidence from the owners of those changes. Never use this fixture to load cold pages or clone a publication while typing.

## Evidence

The adjacent worktrees folder `repair-01-09-10` contains the before and final archives, `red-tests.zip`, `final.diff`, commands and logs. The base is `48e8271` with earlier local changes. The prior [permission checkpoint](REPAIR_1A_RECOVERY_PERMISSIONS.md) matched all 800 inputs. The final modified-input list SHA-256 is `2d4d361b26ad4390cdc7bdd1abd1544df4b3366186e7935bdeb7c7d69eccf5b7`. All 803 final source and build inputs were compared to the final archive. Seven paths differ from the starting point, all confined to tests. No change to file meaning, live behaviour or warning policy.

**Before implementation.** Three [desktop tests](../../desktop/src/book/regression/page_baseline/acceptance/completion.rs) failed against the existing path in `red2.log`. A quiet retry restarted flow instead of finishing final sync. History appeared clean after a Redo-only change. Contents growth left the new slot queued three times. The first journal-enabled build could not relink a running baseline executable. The three failures were reproduced with the default build. The same expected outcomes then ran against the isolated entry. Nine more checks extend coverage. No claim that all twelve started red.

| Cases | What the isolated fixture demonstrates |
|---|---|
| A04.1–2 | Step through the text sequence one operation at a time. Redo survives unchanged native rows. A quiet queue with duplicate entries preserves its warm cache on an invalid index or mismatched cached key. A valid drain leaves an unrelated preview intact. |
| A04.3 | Propagation and artwork history are recorded once. Undo reverses the change. A private drag retains its owner until actual release. |
| A04.4–5 | Exhaust the native counter during contents growth. Preserve the stored error across the normal cache check and caller refusal. Fail before final sync and continue there. Preserve the saved reference and recompute dirty state. |
| A04.6–7 | [Linked story checks](../../desktop/src/book/regression/growth/release/interrupted.rs) interrupt delivery, refuse an altered slot list and re-evaluate advice. Repeated final stops preserve growth, identities, text history, focus and the original file. |
| A04.8 | A real contents-page addition queues slot 8 three times. A second drain runs once before fields. There is no second drain on empty input. Swapped slots, a replaced key, lost queue entry, changed active story or later text block progress before the queue is consumed. A cold preview stays cold. |

**Direct comparison.** The final test warms the new page deliberately. It checks the exact authored bytes across the drain, fresh preview pixels, original page objects, orders, asset contents, text, positions, history depths, dirty flags, slots and native snapshot against ordinary publication. Independent runs generate fresh display keys. The first comparison exposed those differences in `comparison.log`. The final comparison maps exactly the six fresh story and frame keys for the three added stories by their creation order. It retains native identities and checks all snapshot rows. The original path needs a later quiet event to empty its queue. The isolated path finishes immediately.

## Before live use

1. A03 must verify adoption and transfer ownership without a gap, including the first page's pending artwork, parked stories, original draft, attached page identities, revisions, native bookkeeping, archive and histories. The test fixture starts after successful first sync and deliberately bypasses permission checks. It cannot be used as a retry entry.
2. A bare queued index cannot prove which cold page was intended before the handoff. Record the slot and page key when work is queued. Validate every entry against its owner before consuming any. Prove changed or removed story cases, affected fields and shared text, and safe handling of stale or detached pages.
3. Prove actual failure boundaries within position calculation and final synchronisation, or preserve uncertain progress. A stop before final sync does not prove rollback after an internal change. Check warnings, protected and unresolved advice, backup consent, retries with mixed input, navigation and private commands on live paths. Keep structural pagination in Repair 1.
4. Require A05b and the applicable G1–4 gates, including direct callers, before live exposure. Pending work must prevent false Saved and unsafe Close. Review the live implementation independently.

## File confirmation observation for 07

Alongside [the earlier X14 observation](REPAIR_1A_RECOVERY_PERMISSIONS.md), `checked-release.log` records a separate failure of `book::reading::tests::native_reading`. The message was “A copy was created at …reading-18f3a05f95faf7e813.v11 but could not be confirmed. Keep your work open and save under another name. Check … .verity-18f3a05fcc6d6a18124.tmp. The temporary name may remain.” The full paths are in the log. Later inspection saw a 398,263-byte destination and no temporary name. That cannot establish the state at confirmation. Five isolated reruns passed. The complete repeat had 524 passes, four R1.04 failures and five separate tests, which passed. Preserve both observations. There is no diagnosis or authorisation to weaken the [confirmation rule](../../desktop/src/book/recovery.rs).

## Checks on the final source

| Selection | Evidence |
|---|---|
| Journal-enabled focused release | 178 passed, including all 166 prior named checks and 12 new ones. See `final-focused.log` and `verified.log`. |
| Default focused | 115 passed in `final-selection.log`. The standalone editing selection had 23 existing tests pass in `standalone.log`. The new cases use the desktop test adapter. |
| Full release | 525 passed and four known R1.04 failures in `final-suite.log`. Delete eligibility, a new library source, changed Add focus and a replaced Move endpoint stay open for 11. |
| Separate release | Five passed in `final-extra.log`. The earlier `checked-extra.log` also finished with five passes. |
| Build and isolation | Strict desktop lint in both configurations passed. The shipping build passed. Test-only markers were present in the release test binary and absent from the application. See `clippy.log`, `clippy-release.log`, `shipping.log` and `verified.log`. |
| Formatting and maps | All seven touched Rust files passed formatting. The whole desktop check reported existing formatting differences in `book/fields/display.rs`, `book/regression/one_row.rs`, `editor/formatting.rs` and `editor/indent_bounds_tests.rs`. All four match the original archive. File and item maps were regenerated. |

Selections overlap. The new comparison is the only change after the first independent review. The full suite still fails. No release approval.

## Independent review

Claude reviewed the source changes and logs in a fresh, read-only session. The first verdict approved the isolated implementation and its bounded evidence. It requested the completed separate release log and preservation of the copy failure. It accepted the partial insert and resize evidence while withholding closure until the original run finished and the missing cases were covered or explicitly assigned. See `review.json`. Claude did not execute tests or verify the archived inputs. Codex performed those checks.

**Follow-up verdict.** Claude approved 01 as an isolated test-only implementation with bounded evidence and approved 09 and 10 as partial baselines. See `recheck.json`. Claude read the full final change, both probe sets, review records and selected logs in a fresh session. The new page is compared across runs through the native snapshot and rendered pixels. The original page objects and story paragraphs are compared directly. Real sync errors, interruption during heading calculation, cross-page shared text, unresolved or protected review, incomplete backup and consent, and ordinary input routes are still unproved here. A04.1–8 and G1 remain open for live use. This approval covers no subsequent slice.
