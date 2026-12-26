# CL23 · Assembly and responsibility audit

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Find a function or writer](../plans/book-magazine/audit/README.md) · [Assembly](../plans/book-magazine/audit/assembly.md) · [Add, Save and folio walks](../plans/book-magazine/audit/routes.md)

**Held.** John authorised CL23. The current application and all library sources match the CL22 archive. John also approved the existing desktop-only use of winapi-util 0.1.11. The only Rust edits are the [dependency rule](../../xtask/src/parts.rs) and its [regression test](../../xtask/tests/cases/test_use_cases.rs). No launch, format, layout, history or save behaviour changed. Book and Magazine remain paused.

## Findings that prevent closure

1. **Legacy numbering disagrees during layout.** A disposable comparison by native identity found different labels for all eight sample sheets before and after a move. The cover measured 31 and displayed 1. Slot 5 measured 175 and displayed 1 after moving to the front. The existing explicit numbering control agrees at 41. The Rust probe in folio-probe.rs printed the pairs to folio.log. Its success records completion only. The separate audit.py comparison of those logged labels detected 16 disagreements in audit.log. See the folio walk. PUB-39 and PUB-40 own the live table and compatibility choice. Version::confirm consumes candidate layout from settled_output, which takes the docket path. The candidate table is discarded. This demonstrates a measurement discrepancy. Whether it changes a line break or output is unverified. Reconcile the policy for legacy input, test an inline reference at a wrapping boundary, then verify moves, explicit restarts, reopen and published output before closure.
2. **A new copy was intermittently refused after creation.** In two default-parallel runs the release suite passed 948 cases and failed one. First recovery_keeps_good_backup_and_torn_primary and then x15_desktop_history reached [installation confirmation](../../desktop/src/book/recovery/installation.rs). The temporary name still appeared present at the check. It was gone on later inspection. The first new file matched the backup byte for byte. Each test passed five consecutive isolated retries. The cause of the delay remains unverified. No antivirus attribution, settings change, weakened check or automatic adoption. PUB-35 and PUB-136 need a controlled delayed cleanup, identity and link-count checks across the refusal, and repeat runs under load. Preserve the original association until a copy is confirmed.

The three walks distinguish an accepted Add with a failed visit from a rejected trial, an outside edit from a complete replacement and a native destination from its printed number. The [field register](../plans/book-magazine/audit/state.tsv) names each field, its lifetime and remaining access. The [writer list](../plans/book-magazine/audit/writers.tsv) separates assignments from mutable borrows. Group assignments provide navigation for private helpers and tests. They cannot prove sole authority. The saved sequence default remains defined in Sequence::default. The target borrows a list, the command takes an owned copy and opening validates it. Their repeated absence checks are recorded for future consolidation.

## Checks and limits

Separate Claude Opus sessions designed the cases, wrote the field and function-family tables, traced the routes and assembly, and supplied the conditional H14 test and rule. Codex verified the actual callers and sources, corrected draft claims, added the lookup and compiler comparisons, ran all checks and recorded the holds. In particular, the caption command loads a publication, Book proof navigation uses step_from, and the recorded six indirect or test callers explain the difference from the compiled desktop.

- The 28 focused cases passed before and after. The desktop passed 637 development and 700 journal-enabled checks. The same ordinary release executable passed 949 checks with eight workers plus all five separately timed cases. Its inventory retained all 954 previous names. An additional attempt from the wrong working directory failed the package upgrade test with Windows error 3. The same test passed in desktop and failed at the project root. All attempts are preserved.
- All 23 standalone cases passed. Record, Door and CLI passed 384 tests per profile in both comparisons. Ten compatibility cases and 18 publishing comparisons including five refusals passed. Five historical inputs retained their rendered pages. The eight reopened pages and three preview variants matched CL22. The CLI retained the approved journal and backup bytes. Tests overlap.
- The existing host test and new desktop-only test both failed before the allowlist change. All 87 build-tool tests passed afterward. The 13 manifests passed the actual parts rule. Injected forbidden access and a cycle were detected. Opening could not call private reconcile_save. Removing a caller, a field or a writer, duplicating a registered decision and orphaning a bridge were detected in disposable checks. These probes do not detect arbitrary semantic duplicates.
- Strict lint, touched Rust formatting, source maps, inventory, tracker viewer checks, shipping contents and binary provenance passed. No audit probe entered the main build. The viewer check is scripted. The audit does not certify the release, trace every dynamic call or establish preset independence.

## Evidence

The sibling folder verity-rebuild-worktrees/cl-23 contains the requests and replies for cases23, state23, groups23, writer23, bound23 and parts23, plus steps.txt, commands.txt, typed.py, typed-check.log, functions.tsv, call-review.tsv, audit.log, parts-before.log, h14-before.log, parts.log, privacy-build.log, folio.log, retry.log, lower.log, suite.log, verify.log and retained.log. The 1,447-file starting tree matched CL22 at 38a7cd4b7321c2938588862d4d01ac7048635f6cdcd7f450efa6a1dd63c3ab68. The first review identified an outdated map, imprecise wording about the diagnostic and the pending tracker state. The corrected review uses a regenerated and rechecked map, a separate account of the log comparison and the Held state. The reviewed diff and manifest are actual.diff and final.txt. The held snapshot includes the verdict and tracker entry in closed.zip.

## Independent review

Claude Opus accepted recording the held checkpoint and the desktop-only H14 correction. It withheld completion on both findings. The first and second requests and replies are review23-request.txt, review23.json, recheck23-request.txt and recheck23.json. The before and after checks are in verified-approval.log and verified-close.log. The full tree is recorded in closed.txt. A fresh review is required after the exit checks above.

> **9cf4a1425dc1483235203a188a4433357d37a82a9f4b6be6ed6ec34f54213b99 — I ACCEPT recording the held checkpoint and the H14 correction. I WITHHOLD Done.**

~~~text
Slice: CL23
Final inputs SHA-256: 9cf4a1425dc1483235203a188a4433357d37a82a9f4b6be6ed6ec34f54213b99
Claude decision: Withheld
~~~
