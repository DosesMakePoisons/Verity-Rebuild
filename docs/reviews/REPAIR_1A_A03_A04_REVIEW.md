# Repair 1A · Independent review of A03 and A04

**Claude approved all four items in draft 2 for planning and starting tests only.** There are no outstanding planning blockers. This review gives no authority to implement the repair, change production behaviour or release it.

| Scope | [Proposed repair](../plans/REPAIR_1A_A03_A04.md) | [Acceptance tests](../plans/REPAIR_1A_A03_A04_TESTS.md) |
|---|---|---|
| A03 · Linked text and native acceptance | Approved | Approved |
| A04 · Finishing the remaining work | Approved | Approved |

## What changed in review

The first review supported A03 conditionally and withheld A04. The following revisions affect what we will test and when the work may reach the live application.

| Question | Resolution proposed in draft 2 |
|---|---|
| C1 · Can a new block trap the author? | Keep it off live routes until A05b demonstrates fresh layout retry and exact withdrawal of an unaccepted edit, including earlier Redo. This is a stricter connection gate than the earlier delivery condition. A partially adopted edit cannot be withdrawn this way. |
| B1 · Does a contents warning stop typing? | Keep the existing pagination return and diagnostic rules. Resume an outstanding call, preserve a returned result, and leave warning classification and forced recalculation to R1.08. |
| B2 · What if final sync changes another page? | On either success path, invalidate any additional queued previews before completing fields. Do not load a cold page to discard a stale thumbnail. A04.8 compares before and after. Final sync can append entries but does not always do so. |
| B3 · Where can a test interrupt safely? | Mark injected boundaries explicitly. Trace both sides of indivisible operations. Do not put a failing hook inside a destructive queue drain or between artwork propagation and capture. |
| B4 · Who receives the release advice? | The reviewed test caller can inspect it. Current desktop callers discard it. Never store a clearance or introduce automatic removal. |

The first slice is the [unchanged comparison and isolated checks](../plans/REPAIR_1A_A03_A04_TESTS.md#first-slice-and-fault-limits). Track accepted work against the basis after each effect. A retry that finds an equal revision must not treat the earlier continuation as unaccepted. Use a synthetic session and exercise the permission, presentation and file gates before connecting any new recovery state. Stop for review of the evidence.

[Earlier rules](REPAIR_1A_PENDING_INPUT_REVIEW.md) still apply. [TD69](../TECH_DEBT.md#visiting-a-page-can-apply-pending-edits) remains open. Resolving a failure after a manual page change, permanent recovery, emergency Close, withdrawal, structural pagination and release readiness have their own acceptance gates.

## Checks to carry into the tests-only stage

1. **Start A04.8 with contents growth.** Use [the contents continuation fixture](../../desktop/src/book/regression/fields_and_links.rs). [Appending a page](../../desktop/src/book/overflow.rs#L138) adds stories and a preview slot. [Final sync](../../desktop/src/book/native.rs#L269) can then queue previews after the first drain. This is a source-derived candidate. Demonstrate actual queued pages and whether any stale image is displayed separately. A queued index alone does not prove a visible defect.
2. **Identify the exact pages.** The current queue holds numeric indices. Capture the corresponding native slot identities and page keys at final sync for comparison. Do not assume an index is an identity. Demonstrate whether a mismatch can arise. If reachable, put any proposed new block through G1 and prove a usable exit. Otherwise label it synthetic. Review any necessary change to the queue representation before implementation.
3. **Preserve the original comparison.** Record named 1A.3 and E06 expectations alongside any proposed differences. First-sync clearing, the visibility of partial progress and the timing of the last preview invalidation need explicit comparisons. Check both uninterrupted and resumed runs.
4. **Check shared artwork even on a negative result.** [Capture](../../desktop/src/book/art.rs#L77) can call propagation before deciding whether history changed. A false result must leave no unrecorded propagated change. Exercise that alongside independent artwork Redo.
5. **Prove the editor boundary.** [Linked commitment](../../desktop/src/editor/editing.rs#L140) calls story acceptance before adopting hosts. Distinguish a real returned error, a no-change result and a forced stop. Check plan disposal and history recording separately. Keep any irrecoverable split as a reproducer for a separate decision.

## Review evidence

Codex verified the 792 source and build inputs against [1A.3](REPAIR_1A3_ACCEPTANCE.md) before planning and again after review. Claude inspected both versions of the proposals and selected source using read-only access. The first pass included the parent specification and earlier review. The second pass checked the revised documents, prior findings and relevant acceptance, synchronisation, artwork, field and pagination code. Claude did not execute tests, independently verify source hashes or inspect every caller. No new application tests ran in this planning step.

The adjacent local folder `verity-rebuild-worktrees/repair-1a-a03-a04-planning` retains both draft archives and the two review responses. The reviewed documents match these draft 2 SHA-256 values.

| File | SHA-256 |
|---|---|
| REPAIR_1A_A03_A04.md | `43aca2eaccaa4b412b722484840c6438d4aea2e722b13acb7d55b996b9dab515` |
| REPAIR_1A_A03_A04_TESTS.md | `5082756038bbbb7a40ec8e765f7850060043e122628f22dc724b9e7234ccd4b8` |
