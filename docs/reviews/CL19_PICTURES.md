# CL19 · Original pictures, previews and companion captions

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decisions](../plans/book-magazine/decisions.tsv) · [Debugging guide](../plans/book-magazine/README.md) · [Contracts](../plans/CLEANUP_CONTRACTS.md)

John authorised CL19 alone. Separate Claude Fable sessions supplied the initial controls and authored the implementation. Codex checked the tracker, tightened the tests, applied the templates, edited explanatory comments, compared the sources and ran verification. CL20 remains queued and the Book and Magazine programme stays paused.

## D · A second Duotone adjustment looks too dark

A publisher replaces a picture with a 3000-pixel-wide PNG. Verity keeps its exact bytes and dimensions, with a 2400-pixel-wide preview. Apply Duotone at 100%, then set it to 40%. Start with the saved source key and compare it to the first rendition key. Check the stored PNG before inspecting the preview. Its width should still be 3000 pixels.

For the first white pixel in the test, a fresh 40% treatment gives red, green, blue and alpha values of (255, 243, 221, 80). Applying 40% to the earlier result gives (244, 217, 165, 80). All four sample pixels distinguish these two routes. Codex checked the expected values independently using the package's integer weights and rounding. See pixel-controls.log. A correct stored PNG with an incorrect thumbnail points to the preview path.

## Responsibilities and permitted effects

| Decision | What moved | What it can do |
|---|---|---|
| PUB-41–42, PUB-170 | import, import_named and import_photo moved from [book.rs](../../desktop/src/book.rs) to [assets/import.rs](../../desktop/src/book/assets/import.rs). | Take the requested picture bytes and details, recheck a selected target, decode, then replace or place. A new frame keeps the existing default rectangle. Replacement preserves the frame and caption mode. Capture artwork changes, then store metadata, display pixels and the encoded original under the new key. |
| PUB-66 | decode moved from book.rs to [assets/preview.rs](../../desktop/src/book/assets/preview.rs). | Use the original format, dimensions and encoded file length to produce Info before making a thumbnail. No Book or disk access. Opening, import, technical inserts, detail and Duotone still request display pixels here. |
| PUB-43, PUB-171–172 | CaptionView, Review, hex, printable, read, render, report and compare moved from [exchange.rs](../../desktop/src/book/assets/exchange.rs) to [exchange/proposal.rs](../../desktop/src/book/assets/exchange/proposal.rs). | Read one eligible placement, validate text, reconstruct the original view and bind the review to path, actor and proposal. No file writes. The command still owns token and attribution checks, writer claim and journal updates. |
| PUB-44, PUB-173 | original and asset_hash moved from [package.rs](../../desktop/src/book/package.rs) to [package/original.rs](../../desktop/src/book/package/original.rs). | Read stored settings and fingerprints. Use Saved::needs_render to keep a rendition, reject a conflict or choose the retained source. The caller still decodes the selected asset bytes. |
| PUB-67 | render moved from package.rs to [package/render.rs](../../desktop/src/book/package/render.rs). | Accept bytes, manifest and strength. Apply the effect at full resolution and return PNG bytes. No Book access. The caller separately requests a preview and stores the new rendition. |

The two readers now take their allocation request from MAX_DECODE_BYTES in [assets.rs](../../desktop/src/book/assets.rs). It is the same 192 × 1024 × 1024 byte value at both sites. This is a request to each image reader. It does not bound the process or the total memory of several images. Only preview decoding has the 2400-pixel thumbnail step.

The structural check compared 49 functions across the four original modules and five new children, including the existing asset test. Thirteen functions moved. For comparison it restored the two numeric expressions and normalized line wrapping and a trailing argument comma on original. The first comparison had flagged that formatting. No function was split or retired. The two caption data types moved beside their checks. Only the fields used by the command remain visible to the parent. The private printable check belongs to proposal.

## What stays and why

- [Book](../../desktop/src/book.rs) keeps its stored data, ok, uid and editor proxy. The private decode import lets opening/reader, detail, insert/session and package continue to use their existing name. It introduces no wrapper and cannot write any state. Import calls the new owner directly. For the CL23 audit, remove the parent import when those four paths import preview::decode directly and the caller inventory and builds agree.
- [Assets](../../desktop/src/book/assets.rs) retains Photo construction, empty and replacing rules, original Info and ppi, scale, filename, title, caption formatting and rendition references. It also keeps chooser reply parsing, cleaning, metadata editing, placement lookup, reuse, display helpers and asset_action. The chooser and restoration of selection on decode failure remain in [dialogs](../../desktop/src/book/dialogs.rs). The two import entry points for embedded and named bytes still reach the same placement operation.
- [Exchange](../../desktop/src/book/assets/exchange.rs) keeps caption_command, output and execute together. Opening the journal, handling recovery and checking current proposals precede claiming the writer. A preview produces a report only. The proposal module reads a shared Book, so its read access is still broad. The command is the only writer on this route.
- [Package](../../desktop/src/book/package.rs) retains release_version, discover, load, embedded_template and compatible (PUB-174). It keeps attached, settings, the strength dialog and apply_duotone. The last operation checks gesture state, publishes, checks the selection and library link, obtains a source decision, renders, decodes a preview and installs the settings and rendition. Package discovery still uses the bundled example. No new package format, automatic effect on open or changed asset policy.
- PUB-05 still opens the requested file. PUB-58 still owns the forms for metadata and strength. Existing test functions stayed in place. The two test parents gained one module registration each.

## Tests and limitations

The [picture controls](../../desktop/src/book/package/tests/cl19.rs) use a narrow PNG fixture, queued chooser replies and independent checks of original bytes, metadata and rendered pixels. The [caption controls](../../desktop/src/book/assets/exchange/tests/cl19.rs) create private journals and run the real command argument handler for view, preview and acceptance. No new production hook.

| Control | Observable result |
|---|---|
| cl19_large_placement_retains_original_and_bounded_preview | A 3000 × 5 PNG receives a new key and the default frame. Existing stored assets remain unchanged. Metadata and caption details describe the original. |
| cl19_large_replacement_keeps_slot_and_survives_reopen | Replacement keeps ID, rectangle, fit and Title mode. The previous bytes remain in the publication. Reopening confirms the new object and rebuilds its preview. |
| cl19_failed_decode_leaves_placement_preview_and_original | Unknown bytes during placement and a truncated PNG during replacement leave the pages, selection, image buffers, metadata, originals, artwork history and history flag intact. The same route accepts valid data. |
| cl19_duotone_renders_the_retained_original_at_full_size | Four exact RGBA samples at two strengths, a full-size 3000 × 2 result, bounded previews, unchanged original bytes, retained source key and matching fingerprint. |
| cl19_stale_caption_is_refused_after_another_caption_is_accepted | A second approved title supersedes the first proposal. Old acceptance and preview fail without changing the file or creating a stale report. A fresh review succeeds. |
| cl19_stale_caption_is_refused_after_an_unrelated_saved_edit | A fit change on a different picture leaves the proposed title's original text unchanged. The saved revision still invalidates the old proposal. A fresh acceptance appends to the newer bytes. |

The first unrelated-edit setup moved a frame beyond the page by directly editing the rectangle. Reopening refused that invalid geometry before proposal validation. See initial-caption.rs and initial-baseline1.log in the evidence folder. Codex replaced that test setup with a fit change, verified it after reopening and retained the stale refusal and fresh success assertions. Both test modules then passed strict lint and the original implementation before they were frozen. The direct malformed setup bypassed the normal placement commands.

Five separate faulty builds dropped the first stored byte, reduced the preview to 1200 pixels, reused the prior rendition, forced opaque alpha or ignored the revision header. Each failed at the intended check with an unaffected neighbour still passing. The incorrect second render gave exactly the first pixel predicted above. The compiler also rejected a call to printable from the exchange parent (E0603).

The new tests use small PNGs. They do not force a 192 MiB allocation refusal or cover every format or the native file chooser. The stale-edit cases run successive edits rather than a simultaneous writer race. The dedicated placement and processing checks use the current sample. No claim of independence from installed presets is made.

The first binary check expected the test helper with_missing_step to appear by name in the optimized journal symbols. Its name was absent there. The revised check requires the symbol in the ordinary release test symbols and the helper's unique Missing Undo control diagnostic in both test executables. Both the name and message must be absent from shipping code and symbols. See initial-binaries.log, initial-binaries.py and binaries.log. No production changes or rebuild.

## Results

All 28 focused cases passed before and after the move. The 384 Record, Door and command-line tests passed in both profiles on both versions. The desktop passed 631 development checks, 694 journal-enabled release checks, 943 ordinary release checks and five separately run timing checks. All 942 previous desktop tests remain. The 23 standalone checks also passed. Selections overlap. Strict lint, touched Rust formatting, source maps, the inventory, the tracker viewer script, shipping contents and binary provenance passed. The public item map stayed unchanged.

Ten compatibility cases passed. The current release command-line tool matched the archived tool byte for byte on the edited trim journal and its backup. Three preview approvals were refused after intervening damage. All 18 publishing comparisons matched CL18, including five expected refusals. All 40 page images from five historical files, eight reopened pages and three typography previews matched. These are fixture comparisons. The viewer script checks links and controls without a visual inspection.

The sibling folder verity-rebuild-worktrees/cl-19 contains steps.txt, commands.txt, archive.log, cases.json, tests-first.zip, build19.json, baseline1.log, moved.log, structural.log, challenge.log, privacy-build.log, inventory.log, current-cli.log, publish-reconcile.log, reader.log, binaries.log, retained.log and verify.log.

The CL18 predecessor matched all 1,946 approved inputs. The 1,423-file starting tree had SHA-256 720705814773842b16851e8b08befdb22fe3d2e10b5a9f8a3fd6f35cb81a93c4. Review uses focused.diff, actual.diff, final.txt and final.zip. The closed archive also includes the decision and updated tracker.

Shipping SHA-256 4d1463c9e4017d55e6d50265041f08646ba5bd1e1be04c5dec3e355fea4714e5.

## Independent review

On 23 December 2026 a fresh read-only Claude Opus session approved CL19 against the 1,975 reviewed inputs. The reviewer compared the moves to the live source, checked visibility and caption write order, recalculated the Duotone pixel and inspected the five fault results. Codex independently checked the manifest and archive. See review19-request.txt, review19.json, verified-before.log, verified-approval.log, verified-close.log and closing.log.

The reviewer accepted the adjusted binary check. The allocation refusal and simultaneous writer race remain untested. The parent decode import remains for four callers until CL23. Cursor in package.rs is only imported for tests. No blockers.

> **Verdict: APPROVE** marking CL19 Done on final inputs SHA-256 `da3c813733b4b4dae48fb1759899603bb623febd50d9a5fca6b3f5a4d9f71400` (final.txt, 1,975 entries), compared against the CL18 closed tree SHA-256 `720705814773842b16851e8b08befdb22fe3d2e10b5a9f8a3fd6f35cb81a93c4`.

~~~text
Slice: CL19
Final inputs SHA-256: da3c813733b4b4dae48fb1759899603bb623febd50d9a5fca6b3f5a4d9f71400
Claude decision: Approved
~~~
