# CL02 · Building a page draft

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decisions and callers](../plans/book-magazine/index.html#BM13)

John authorised CL02 only. Claude moved the draft data and eight functions from [page commands](../../desktop/src/book/pages.rs) to [page drafts](../../desktop/src/book/page_draft.rs). Codex compared every moved body and every remaining command function with the CL01 archive. No layout values, project creation behaviour, history policy or file format changed.

## Where a change belongs

| Decision | Enforcement and allowed effect | Check |
|---|---|---|
| PUB-96 and PUB-25 · C1 C5 C6 | empty_page constructs an empty body at the supplied slot and paper colour. [Fresh creation](../../desktop/src/book/creation.rs) supplies white and names the page. blank adds a numbered folio. Batch::push supplies the existing paper for manual and insert blanks. | cl02_blank_add_matches_fresh_body_geometry_with_new_identities checks actual fresh work against Add. add14_blank challenges later verification. |
| PUB-97 · C1 C2 C7 | duplicate takes a shared Book and returns detached page, story and link data. renew assigns fresh keys. A copied insert still calls separate on the copy. [Batch preparation](../../desktop/src/book/pages/preparation.rs) allocates editors and installs only a ready batch. | manual17_linked_copy and manual17_copy_stop cover shared items, rollback, retry, Save and reopen. |
| PUB-98 · C2 C6 | copy_story isolates the selected linked frame using its editor. fit_fragment works on a local copy. An empty frame refuses in [Editor::isolate](../../desktop/src/editor/publication.rs) before staging. Single-frame continuation snapshots retain their separate path. | cl02_refused_duplicate_keeps_identities_stories_and_slots verifies the document, original IDs, orders, editor and link counts, flags and Undo availability. A subsequent Add gets the next slot. Generated keys may be spent on refusal. |
| PUB-99 · C2 C3 | copy_levels selects headings located on the copied sheet. The duplicate builder maps anchors. remap updates shared references, rotation keys and supported field targets. [Inline::duplicate](../../desktop/src/book/threads.rs) maps the source and preserves an outside destination. | cl02_duplicate_remaps_object_angle_anchor_heading_and_link checks fragment text, fresh identities, heading level, rotation, caption anchor and link. pages_duplicate_thread_heading_and_inline exercises navigation and reopen. |

The three [new cases](../../desktop/src/book/regression/cl02.rs) run through actual page commands. [Command verification](../../desktop/src/book/pages/trial/command.rs) compares the installed copy against the saved candidate. [The trial](../../desktop/src/book/pages/trial.rs) still owns rollback. The [target guard](../../desktop/src/book/pages/target.rs), reading order, live checks, visit handling and history are unchanged.

## Debugging a copied caption or link

Begin with the original and copied object IDs. Follow the caption frame's anchor and the rotation key for the copied object. If they still name the source, inspect renewal and remapping before installation. If the candidate is right, inspect the batch and verify_copy. Check an inline link by its actual destination, even if the displayed words still match.

In an isolated copy, a paragraph heading on the duplicated page became the new destination. A heading on another page kept its identity. Both resolved before and after the move. An exploratory test supplied a story as a whole-story destination without checking eligibility. That target was unavailable and already unresolved before duplication. The corrected probe checked actual destinations. The unavailable case was recorded separately.

## Boundaries and limits

The new sibling stays two module levels below the crate. Draft, its fields, blank and duplicate are now visible throughout Book to support preparation and verification. Previously they were private to pages and its children. empty_page already had Book visibility. No interface was exported outside Book. The move does not isolate the builder from reading Book fields. A shared borrow prevents direct writes to the page list. In disposable copies Rust rejected such a write and rejected a call to the private renew helper from preparation. Tests also caught a one-unit shift in the body and a one-unit rotation error.

## Reproduction

The verified starting snapshot was `bc26679c540b0bbe11d4dc9b1038075d256f4378e2f03ff30cebcc06b7b24791` across 1,357 working files. Evidence is in `../verity-rebuild-worktrees/cl-02/`. See steps.txt, commands.txt, before.zip, tests-first.zip, actual.diff, focused.diff, final.txt and final.zip. The historical comparison covered 355 desktop paths. Claude supplied the tests and reorganised the long copy case. Codex corrected the initial test lifetime error and fresh fixture assumptions before the final baseline. Claude supplied the full module and exact source edits in build02.json. Codex installed that patch unchanged after baseline3 passed.

Use structural.log and pub-25 and pub-96 through pub-99 logs for ownership. The draft file has 172 lines. The command file fell from 280 to 127. The searchable inventory now has 399 paths and 90 decisions. Public item and architecture maps are unchanged. See challenge.log, privacy*.log and links-before-checked.log alongside links-after.log for independent challenges, including the earlier diagnostic attempts recorded in steps.txt. The controls stayed outside shipping.

The 19 focused checks passed before and after. Development passed 553, the journal-enabled selection passed 616, ordinary release passed 865, all five isolated checks passed and standalone editing passed 23. All 867 previous release test names remain. Both strict lints and touched formatting passed. Windows reported incremental cache finalisation notes. Ten archived compatibility probes passed. Publishing comparisons included 13 successes and five expected refusals. Eight page images matched after reopening and three typography previews matched CL01. The [earlier compatibility limits](BM02_COMPATIBILITY.md) remain.

The separately exercised release binary has SHA-256 `8a455d99dda69f1869e2193dc10c3e653db1eeac6d4e391cb49b7ba2cc0aa668`. See verify.log, binaries.log, pixels.log and compat-compare.log. The installed application remains untouched.

## Independent review

The fresh Claude Fable reviewer examined the focused diff, code, consumers, tests and selected evidence. The reviewer relied on verification summaries for the full suite and lint results. See review02-request.txt and review02.json for the original request, reply and limits.

> Verdict: APPROVE marking CL02 Done
>
> I approve on exactly these inputs: final inputs SHA-256 `542dd1e982987ccac2977869faa9bd25689b88febb5af843149afd5edc96ae72` (final.txt), against closed CL01 baseline `bc26679c540b0bbe11d4dc9b1038075d256f4378e2f03ff30cebcc06b7b24791`.

Codex independently rehashed final.txt and recomputed all 1,647 reviewed entries against the tree before marking Done. Both checks matched the approved digest. See verified-approval.log. The tracker, dated review and regenerated file map close separately. The full post-verdict working tree has its own digest in closing.log and its own archive in closed.zip.

The reviewer asked about 12 printed matches for 13 successful publishing cases. The thirteenth is twins.v11. Its comparison checks two headings named Bay and one reference each to pages 3 and 4, then compares the redirected version with page 5. It does not print the ordinary match line. Codex reopened all 13 browser and EPUB outputs and verified those special assertions and the five expected refusals in post-publish.log. No application changes were needed.

~~~text
Slice: CL02
Final inputs SHA-256: 542dd1e982987ccac2977869faa9bd25689b88febb5af843149afd5edc96ae72
Claude decision: Approved
~~~
