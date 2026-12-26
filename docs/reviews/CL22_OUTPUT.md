# CL22 · Live proofs and saved reading editions

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decision register](../plans/book-magazine/decisions.tsv) · [Debugging guide](../plans/book-magazine/README.md) · [Contracts](../plans/CLEANUP_CONTRACTS.md)

John authorised CL22 only. Separate Claude Opus sessions wrote the tests and the Rust changes. Codex corrected the test setup, applied the proposed edits using the archived bodies, clarified the module comments and independently verified the results. CL23 remains queued. Book and Magazine stay paused.

## D · The proof has a correction that the EPUB lacks

A publisher moves the sixth sheet to the front, saves, then corrects a story. The proof should show the unsaved correction without the blue picture outline. A reading edition published from that file should still carry the saved words and moved order.

1. Identify the source before checking layout. The inspector calls [execute](../../desktop/src/book/workspace/actions.rs) for Export. [The folder chooser](../../desktop/src/book/dialogs/commands.rs) passes the live book and editor. The command-line [reading exporter](../../desktop/src/book/publication.rs) instead opens the named file. The first divergence is the revision supplied by the caller.
2. If page-01.png shows the old first sheet, compare rank zero with order[0] at [export_pages](../../desktop/src/book/proofs.rs). If an outline appears, inspect the interaction argument to [paint_page](../../desktop/src/book/painting.rs). Keep the canvas selection active when reproducing it.
3. In book.opf compare the source digest with the verified file body and the content digest with the packaged reading.xhtml. Check the named file and its last save before inspecting the [package writer](../../desktop/src/book/publication/epub.rs). Save the correction and publish to a new directory when it belongs in the reading edition.

## Responsibility and enforcement

| Decision | Owner and caller | Check and effect |
|---|---|---|
| PUB-51, 185 · C3 C6 C7 C8 C9 | export_pages moved from [studio](../../desktop/src/book/studio.rs) to [proofs](../../desktop/src/book/proofs.rs). [Book](../../desktop/src/book.rs) declares the module. The only production caller is export_dialog. | Dispatch admits the route. [guard_publication](../../desktop/src/book/pending/access.rs) checks permission before the chooser and again on entry to export_pages. Empty replies stop at the chooser. [check_overflow](../../desktop/src/book/overflow.rs) reads the recorded error. [field](../../desktop/src/book/navigation.rs) checks stories with visible frames before directory creation. The proof loop writes sequentially numbered RGB files in current order with interaction absent and published rendering enabled. The chooser reports success after return. |
| PUB-52, 193 · C3 C8 C9 | [publication](../../desktop/src/book/publication.rs) keeps command, publish_range and export. [main](../../desktop/src/main.rs) dispatches the two command-line forms. | Positive inclusive numbers become a half-open rank span. The title is trimmed, escaped and checked. [open_file](../../desktop/src/book/opening.rs) opens a concrete path once. The command captures disk_hash, renders static and interactive versions on that book and builds the EPUB in memory before creating the destination. A bad file ends the request. |
| PUB-189, 194 · C3 C6 C9 | [reading](../../desktop/src/book/reading.rs) retains reading_xhtml, reading_range, reading_frame and read_page. Both the full wrapper and the range branch reach reading_range. | [publish_checked](../../desktop/src/book/acceptance.rs) guards cancellation and publication before settling input. Overflow and empty or invalid slices stop rendering. After completeness checks, use the first visible frame of each story, omit running fields for titled excerpts and sort blocks by position. Only the browser version receives interactive controls. |
| PUB-190, 191 · C3 C6 C9 | check_reading_range and check_story_range moved from reading into [reading/range](../../desktop/src/book/reading/range.rs). Only the first is visible to the parent. | [check_reading_parts](../../desktop/src/book/insert.rs) checks insert completeness even for the full span. Shorter spans must include the visible frames of each included story and the targets of equation references. The checks use sheet identities regardless of title. |
| PUB-192 · C8 C9 | edition and the two fixed XML templates moved from publication to [publication/epub](../../desktop/src/book/publication/epub.rs). Only edition is visible to the parent. | The ZIP writer receives static XHTML, seal, modification time and title. It fingerprints the XHTML and includes the source seal in the identifier. Only export writes and syncs book.epub and reader.xhtml. |

The three modules name their imports. They add no dependency on window state or presets. The parent modules retain existing wildcard imports. No public API, command, file version or redirect was added. The on-screen proof controls, inspector, layout, history, saving, insert rules and [verified body reader](../../desktop/src/book/opening/reader.rs) retain their owners. Rechecked the unchanged file opening call (PUB-05), inspector dispatch (PUB-49) and separate artwork replay (PUB-120). The table test helper read_table is another reading_range caller in test builds. Lexical traces include the private edition import and test calls. Compiler checks and direct inspection establish the actual route.

Neither exporter creates an undo entry or saves back to the source. A reading failure discards the command's temporary session. A proof refusal leaves the live work available for correction. Resolve any pending work, overflow or missing field and retry through the chooser. Validation precedes output creation. A later filesystem or rendering failure can leave partial output. Rollback after such failures is unverified. The output owners retain sequential writes, and proofs retain the existing fixed 640 by 840 paper at 200 percent. Changing those policies requires separate work and failure tests.

## Tests and challenges

- **PUB-51** · [cl22_png_proof_follows_moved_order_and_live_text_without_selection](../../desktop/src/book/regression/publishing/cl22.rs) checks the moved first sheet, the corrected sheet against a fresh render and the pre-edit picture, file count, dimensions, retained selection and a real outline pixel on the canvas. The first setup relied on whichever story was active after the move. The live image matched the old one. Refocusing the original story and checking caret visibility fixed the setup before the baseline was frozen. The clean render shares the painter with export, so independent typography correctness is unverified.
- **PUB-52, 189, 192** · [cl22_export_seals_the_saved_body_and_omits_later_typing](../../desktop/src/book/publication/cl22.rs) calls export directly. Both outputs contain Quillwort after the moved sheet. Only the live session contains Zephyr. The test checks both identifier components, compares both renders against a reopen, verifies the source bytes and checks that an invalid span or damaged input creates no directory.
- **PUB-190, 191, 194** · reading_range_requires_whole_table, reading_range_requires_equation_even_without_title and excerpt_omits_explicit_running_headers_but_keeps_references exercise [the range rules](../../desktop/src/book/reading/tests.rs). native_reading covers an accepted partial span. author_roles_depth_overflow_and_missing_reference requires an empty parent after refusal. cl17_a_stale_field_names_its_page_and_blocks_settled_output checks the reported page.
- **PUB-52, 192, 193** · Both retained executables published pages 1 through 8 from legacy, VPUB and journal files. Independent XML and ZIP checks verified the trimmed, escaped title, unaltered inputs and both digests. The identifier uses the verified payload for the first two formats and the whole journal for the third. Browser bytes and all unpacked EPUB entries matched across builds after excluding only the modification time. A single page of a linked story, reversed range, page zero, blank title and truncated file gave the same refusals and no output directory.
- **Disposable changes** · Painting by index or enabling interaction on every sheet failed the first-sheet comparison. Enabling interaction only on the active sheet failed the live-sheet comparison. Zeroing the source seal failed the identifier check. Ignoring a field error left a directory and ignoring incomplete inserts returned a partial table. Each modified build still passed epub_contract. Calling check_story_range directly from reading.rs failed with E0624. The five main challenges, extra selection check and visibility probe stayed outside the source tree.

All 38 existing functions in the affected production files matched byte for byte from the function keyword through the closing brace. The XML templates matched as well. The original test failure and corrected baseline are retained. No assertion changed after the freeze.

## Results

All 20 focused cases passed before and after the move. The 384 Record, Door and command-line tests passed in both profiles on both versions. The desktop passed 637 development checks, 700 journal-enabled release checks, 949 ordinary release checks and five separately run timing checks. All 952 previous desktop tests remain. The 23 standalone checks also passed. Selections overlap. Strict lint, touched Rust formatting, source maps, the inventory, the tracker viewer script, shipping contents and binary provenance passed. The public item map stayed unchanged.

Ten compatibility cases passed. The current release command-line tool matched the archived tool byte for byte on the edited trim journal and its backup. Three preview approvals were refused after intervening damage. All 18 publishing comparisons matched CL21, including five expected refusals. All 40 page images from five historical files, eight reopened pages and three typography previews matched. These are fixture comparisons. The viewer script checks links and controls without a visual inspection.

The sibling folder verity-rebuild-worktrees/cl-22 contains steps.txt, commands.txt, archive.log, cases22.json, tests-first.zip, build22.json, baseline1.log, moved.log, structural.log, challenge.log, ranges-old.log, ranges-new.log, privacy-build.log, inventory.log, current-cli.log, publish-reconcile.log, reader.log, binaries.log, retained.log and verify.log.

The CL21 predecessor matched all 1,984 approved inputs. The 1,441-file starting tree had SHA-256 e43dcb549d8f1bd9274a4384a9a69249750ef966d25b11131744e5858b1ea86e. Review uses focused.diff, actual.diff, final.txt and final.zip. The closed archive also includes the decision and updated tracker.

Shipping SHA-256 65aed8169f4bae50b715dd3e9fc0c87db9c06524b3bbb14977779c6a57d7c242.

## Independent review

On 23 December 2026 a fresh Claude Opus reviewer approved the exact inputs with no blockers. The reviewer checked the diff, sources and evidence read-only. Codex recomputed the manifest and checked the archive before and after closure. The shared painter and partial output risk remain as described above. The test-only table helper still reaches the range checks through reading_range. See review22-request.txt, review22.json, verified-approval.log, verified-close.log, closing.log and closed.txt in the CL22 evidence folder.

> e83e33ce5859b98088c6399df4fdbc57bb63a56bcbe10e9fba16204efb5569ac — **APPROVE** marking CL22 Done on these final inputs (final.txt).

~~~text
Slice: CL22
Final inputs SHA-256: e83e33ce5859b98088c6399df4fdbc57bb63a56bcbe10e9fba16204efb5569ac
Claude decision: Approved
~~~
