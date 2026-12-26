# From a publishing problem to the enforcing function

[Cleanup tracker](CLEANUP_TRACKER.md) · [Current decisions](book-magazine/decisions.tsv) · [Search](book-magazine/index.html) · [Other worked routes](book-magazine/README.md)

## A cross-reference wraps earlier than the printed page

Compare the same native page across proposed and accepted revisions. [PUB-40](../../desktop/src/book/native/combined/settlement/live/legacy.rs) chooses the reading policy. [Studio](../../crates/studio/src/pagination/destinations.rs) measures it. Check the explicit starting number, manual order and the reference after a continuation is removed. The [numbering review](../reviews/CL23_NUMBERING.md) records the one-line and two-line controls.

## Save As created a copy but the publication still has its old name

Start at [confirmation](../../desktop/src/book/recovery/installation.rs) and trace PUB-136 back to PUB-35. Only the observation of temporary cleanup may repeat. A single link is insufficient while the temporary name resolves. The [controlled delay tests](../../desktop/src/book/recovery/failures/delayed.rs) compare the identity, contents, original association and outcome of a fresh retry. See the [debugging routes](book-magazine/audit/routes.md) for both directions.

## A publisher clicks Retry and sees two blank pages

Count **page identities and manual history entries** before Add, after the trial and after Retry. Keep continuations caused by earlier typing separate. If a second manual addition first appears during Retry, start with PUB-24 and its dispatcher. If it was present before Retry, inspect PUB-92 and the trial. If there is only one new identity and one manual entry, compare the stored sequence, displayed order and view.

The route below describes the code at the BM03 baseline. The names are inspection points for tests-first work. No cleanup test run or approval is implied.

| Decision | Current enforcement and permitted effect | What to challenge |
|---|---|---|
| PUB-49, PUB-50, PUB-19 | [execute](../../desktop/src/book/workspace/actions.rs) routes Do::Page to [page_action](../../desktop/src/book/pages.rs). A search result must pass [resolve](../../desktop/src/book/workspace/search/catalog.rs). Request::capture and check call into the page eligibility path before settling typing. | Try the page dock and search. Change the selection. Compare `search_rejects_changed_selection_on_enter` with a real Add. A direct call to page_action skips dispatch. |
| PUB-20, PUB-13, PUB-07, PUB-08 | [retry_input](../../desktop/src/book/acceptance.rs) asks editing to settle earlier input. The [editing decision](../../desktop/src/editing/permission.rs) and acceptance route can refuse. A first sync refusal retains the draft. A completed paragraph can survive a later refusal. | [r1_02_pending_paragraph and r1_02_failed_sync_then_retry](../../desktop/src/book/regression/page_baseline.rs). Inspect the draft, accepted text, manual history and disk separately. |
| PUB-90, PUB-91 | [Request::verify](../../desktop/src/book/pages/target.rs) runs twice around Placement::capture. The first guard checks identity, any move endpoints and current eligibility. The second repeats that check. Placement::checked_sequence then compares native, displayed and manual order with the post-typing capture. These checks read the publication. | [Changed focus](../../desktop/src/book/regression/page_baseline/pending/end_to_end.rs) exercises identity. [Changed manual order and native reorder](../../desktop/src/book/regression/page_baseline/stale/guard.rs) exercise order challenges. The register's `r1_04_late_add_focus_change` alone cannot establish all three comparisons. |
| PUB-21, PUB-22, PUB-48 | [try_page](../../desktop/src/book/pages/trial.rs) captures a checkpoint **after** typing. stage_page prepares, rebuilds, publishes the candidate and protects tables before calling accept. Refusal restores the checkpoint and withdraws only a matching failed-input receipt. | [paginate13_add_final_layout](../../desktop/src/book/regression/page_baseline/acceptance/trial/pagination.rs). Compare pages, editor and story lengths, links, order, positions, flags, history, pagination and prior diagnostic. Review every trial write against capture and restore. |
| PUB-92 | [Command::accept](../../desktop/src/book/pages/trial/command.rs) attaches growth, asks [Blank::verify](../../desktop/src/book/pages/trial/add.rs) to check an Add and accepts the entry. A required surviving view is still prepared inside the reversible trial. Only a successful trial hands a changed result to navigation. A no-op Move can return no change. | [add14_attach and add14_sequence_art](../../desktop/src/book/regression/page_baseline/acceptance/trial/addition.rs) interrupt a change. [joint23_issue](../../desktop/src/book/regression/page_baseline/acceptance/trial/preparation/workflow.rs) compares the interrupted and ordinary issue. Also check [failed survivor preparation](../../desktop/src/book/regression/page_baseline/visits.rs) on Delete. |
| PUB-23, PUB-24, PUB-33 | [finish_page](../../desktop/src/book/pages/follow_up.rs) can report a failed visit after acceptance. Missed::capture retains a request. Do::FollowUp reaches follow_up, which checks the request and current edits. Again resolves and shows the existing page. Only Undo asks [undo_missed_add](../../desktop/src/book/art/undo_add.rs) to reverse an eligible entry. Stay dismisses the offer. | [visit15_retry, visit15_saved_retry_is_view_only and visit15_undo_refuses_changed_entry_and_dependencies](../../desktop/src/book/regression/page_baseline/visits.rs). Check one manual addition, unchanged saved parts and clean flags after a saved Retry. A fresh Add is a separate request. |

## Example evidence for PUB-24

**Agreement.** C1 page consequences, C4 loading and views, C7 history. After a failed visit, Again may change the view, selection, feedback and outstanding offer. It must preserve accepted work, history and saved bytes. A changed request must refuse. A missing offer does nothing. A failed second visit must leave the outstanding offer usable.

**Where it is enforced.** The choice enum limits the available branches. The request comparison, edit checks and Missed::resolve are runtime guards. The Again branch calls show_visit. The absence of a second Add depends on control flow. The enum alone cannot guarantee it. Inspect callbacks too.

**What to run.** In [visits.rs](../../desktop/src/book/regression/page_baseline/visits.rs) pair `visit15_retry` with `visit15_repeat_failure_then_fresh_add`, `visit15_stale_order_and_identity` and `visit15_retry_does_not_apply_later_draft`. Trace the real button through execute. Record counts and identities at the first divergence, with no manuscript text in diagnostics.

**Proposed CL08 check.** Navigation may request a visit and the separate checked Undo. Flag direct page trial calls from follow_up. Review indirect dispatch as well. Compare the edit checks with Request::check before sharing anything. A preview, a pending proposal and an active field can affect the routes differently. Preserve the existing distinctions.

## What each slice records

Use [one register](book-magazine/decisions.tsv). Keep the stable PUB ID when a decision moves. The BM field identifies the original programme. The CL table assigns the next inspection. Facts that need a new authority receive a new ID. Retain retired IDs and name their successor. The [nine contracts](../TECH_DEBT.md#what-the-nine-provisional-contracts-cover) are provisional lenses, including ownership, dependencies, format, layout, saving and output beyond this example. A test of one route cannot settle an entire contract.

| Record | Required evidence |
|---|---|
| Decision and boundary | Publisher action, contract IDs, current and proposed file and symbol, callers including callbacks, allowed imports, inputs, identity or revision, result and sole writer of each effect. |
| Enforcement | Name each guard as path and symbol, its mechanism, when it runs, and the exact effect it prevents. Distinguish a checked value, visibility rule, runtime refusal, build check, regression test and manual review. Mark unsupported claims **unverified**. |
| Failure and retry | State before and after acceptance, rollback coverage, work retained, history and disk effects, safe retry owner, visible symptom and first useful observation. |
| Proof and remaining gaps | Named control and challenge, real entry point, exact assertions, build variants, result, reviewer, digest, exception owner and removal condition. Link the dated review. |

As a separately reviewed documentation change, plan to extend the existing register and its readers together with **guard** and **how** fields for the decisions being checked. Keep multiple guards paired with their mechanisms. Mark unmapped entries explicitly. Test the parser, inventory and searchable view against missing pairs and stale references before migrating. Today the register has ten fields. Until that change is approved, put enforcement evidence under the PUB ID in the slice review and link it from the CL table. Keep run results in the dated review. Avoid a second ownership list.

### What can be checked automatically

- Run `python -B docs/plans/book-magazine/inventory.py --check` and `python -B docs/plans/book-magazine/refresh.py --check` at the project root. Use `python -B docs/plans/book-magazine/inventory.py --trace PUB-24` to follow a decision, or give it a test or function name. Walk back to every affected caller.
- Use compilation and visibility for access boundaries, the parts check for crate dependencies, runtime challenges for invalid states and test logs to demonstrate that named cases actually ran. A pointer to a test is only a lead.
- Prefer explicit imports in changed code. Flag unexpected references, such as a trial displaying a window, target inspection mutating Book, or navigation starting a page trial. Check aliases, callbacks and transitive effects by reading the route. Preserve the existing trial's read-only planning of a surviving destination.
- Where practical, use a disposable copy to break one guard at a time and confirm the expected check catches it. For example, vary each of the three captured orders independently. Never ship a probe. Record any unchallenged condition.

### What requires a reader

A reviewer traces the ordinary action and one refusal without relying on the author. Check whether two similar guards protect different stages, whether a restored checkpoint covers all writes and whether another caller can bypass the rule. Show the first differing fact and the smallest responsible function. If the evidence only shows a matching name, a passing neighbouring test or an empty search, leave the claim open.
