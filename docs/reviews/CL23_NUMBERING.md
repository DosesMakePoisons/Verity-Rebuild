# CL23 · Numbering during page layout

23 December 2026 · First follow-up to the [assembly review](CL23_ASSEMBLY.md). Save confirmation remains held. No change to the project format, stored page numbers, page command permissions or typing.

## What broke

The cover showed 1 and measured 31. A cross-reference reading “See page 6” fit on one line. The earlier candidate used 175, broke at 43 and finished on a second line at 52. The continuous control ended on one line at 50. This demonstrates a difference in line measurement. It does not establish a wrong historical export.

## Where to investigate

- [PUB-40](../plans/book-magazine/audit/routes.md) belongs to [reading_policy](../../desktop/src/book/native/combined/settlement/live/legacy.rs). The revision must match the capture by docket sequence, numbering, number style, visibility and opening page for continuous magazine numbers. Explicit numbering uses the document plan. This compatibility dependency remains.
- [Version::confirm](../../desktop/src/book/native/combined/settlement.rs) checks the shortened proposal against its exact native order before measurement. The same live revision, including an equal copy, uses manual slot order. A different revision uses its verified page sequence. The candidate checks page breaks and discards its table. Only the live table caches results.
- [Studio](../../crates/studio/src/pagination/destinations.rs) builds one reading plan and checks references and destinations. The candidate still compares the previous and proposed revisions. The live sequence compares the accepted revision with itself. The all-docket API remains available.
- [Seven regression cases](../../desktop/src/book/regression/fields_and_links/numbering.rs) cover the two orders, reopen, explicit 41, number fields and wrapping. The printed 175 control crosses the boundary, while 6 fits.

## Work and evidence

Claude Opus authored the cases and implementation. Codex applied, challenged and checked them. The sibling folder verity-rebuild-worktrees/cl-23-numbering contains the requests, replies and logs. The prior held snapshot matched all 1,455 files at 3defc152f98400195b1c6f638c481480589e5f17fcbf56c37b3ad2bfd4af261b. The historical comparison preceded edits.

- Initial test adjustments covered lint, rendering an unchanged link, no-op policies and an independent long-number control. In red.log five cases failed and 24 passed, including the restart. The original source and tests are in before.zip and tests-first.zip.
- The first patch read storage order after a manual move. Two failures remained in first-moved.log and first-last-checked-focused.log despite matching publishing comparisons. A proposed relaxation of order validation was rejected before application. A later pointer comparison passed 29 cases. Codex strengthened Claude’s extra copy check to assert the moved destination itself. On the same revision passed by value the result was 6 instead of 1 in red-clone.log. See clone-first.zip and value.diff. All earlier assertions were retained.
- The first corrected build passed 29 cases. folio-compare.log reconciles all 16 labels against the initial CL23 probe by step and native slot with the displayed numbers unchanged. Check commands.txt, focused.diff, actual.diff and verify.log for the final comparison.
- The first reviewer withheld approval pending direct coverage of the shortened proposal. The [two additional tests](../../desktop/src/book/regression/growth/release/settlement.rs) exercise Combined::capture and Version::confirm. They compare every surviving page by identity with the reopened result, check references moving from 6 to 5 and from 8 to 7, and reject a swapped proposal order. The within-section move updates native order. Moving slot 5 to the front across sections leaves native order different and growth refuses earlier at check_order. This existing limitation is unchanged. The full-document branch of settled_output is used by tests. Production passes the detached revision.
- shortN and shortFixN contain Claude’s added tests. Codex used the book’s own capture to meet the argument limit. The first setup reached the original growth refusal in moved-short.log. The previous production source reproduced the discrepancy in short-old.log. In a disposable copy, mutant.py deliberately restored docket numbering only for changed revisions. Both new tests failed while all seven earlier ones passed. See short-mutant.log. All 31 focused cases passed on the real build.
- Only tests and documentation changed after reviewN. Shipping, historical image and CLI comparisons, Studio tests and compiled call analysis were retained against identical production sources. Both desktop test profiles, lint, compatibility exercises, publishing comparisons, original label comparison and binary checks were rerun. The Studio count includes five names without module prefixes omitted by the previous summary. The revised verifier compares all names.
- The desktop passed 646 development checks, 709 journal-enabled release checks, 958 ordinary release checks at eight workers and five separate timing checks. All 954 earlier ordinary names remain. The new total is 963. The standalone controls passed 23. Studio passed 292 and Record, Door and CLI passed 384 per profile. Counts overlap.
- All ten historical exercises and 18 publishing comparisons passed, including five refusals. Five archived publications retained their rendered pages. The eight reopened sheets and three preview variants matched the previous build. The storage CLI retained byte-identical edits and backup. Shipping, symbol, dependency, formatting, strict lint, launch, map and tracker checks passed. All 13 manifests passed the parts check and it rejected a forbidden dependency.
- Of 176 desktop decisions, 172 matched their compiled caller sets exactly, including both PUB-40 callers. The same four exceptions remain as in the assembly review. The 431 writer records matched byte for byte. The current index covers 889 sources, 7,810 definitions, 185 decisions and 46 Book fields. The Book and Magazine work remains paused.

## Independent review

Claude Opus withheld approval in reviewN.json pending shortened proposal coverage and approved the corrected package in recheckN.json.

> **APPROVE NUMBERING.** You can release the numbering hold and move on to the still-held save confirmation.

The proposal is checked against its own order, which capture derives from manual order. Moving across sections after growth and then releasing a page remains untested. The swapped-order check covers a direct mismatch. The command named baseline-lint-short ran focused tests. The later failed baseline lint caught a five-argument test helper. The final last-checked-lint and last-checked-release-lint passed.

~~~text
Slice: CL23
Final inputs SHA-256: 50dd4a2745890093fa3641fcce6d235dabf25a8638f6164be458c5582774b91b
Claude decision: Numbering approved. Save pending.
~~~
