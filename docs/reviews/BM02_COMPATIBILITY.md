# BM02 · Keeping older issues readable

23 December 2026 · Compatibility baseline for Record and Door · [Serial tracker](../plans/BOOK_AND_MAGAZINE_TRACKER.md) · [Acceptance tests](../plans/BOOK_AND_MAGAZINE_TESTS.md#bm02--keep-older-issues-readable) · [Trace a lost reference](../plans/book-magazine/README.md)

An old issue can print “See page 4” even after the link has disappeared. Check the stored destination and navigation as well as the printed pages. The new baseline distinguishes missing records, missing targets and real but unintended targets. It gives future changes a way to catch each one.

## Scope and provenance

No publishing decision moved. Before and after, [Record](../../crates/record/src/publication_session.rs) verifies journal frames and replays document rows and named parts. [Door](../../crates/door/src/measure.rs) checks an outside proposal and its reviewed revision. The [desktop](../../desktop/src/book/opening.rs) still reads the wrappers, interprets publication data, binds editors and links, and decides how to present them. Book still collects a complete inventory. No caller surrendered a responsibility. The shared system's independence from the sample remains unproved. BM03 and later work stay queued.

[BM01](BM01_INVENTORY.md) supplied 987 verified inputs at `ec860b61d64cba9a2cefcb4411d76dfb9cbd88ea6b7cc887dab569f2bdec2550`. HEAD was `48e827182e92e74628a7e1024b5d2003d90b4eee`, including separate uncommitted work inventoried in start.txt. All paths below refer to the sibling `verity-rebuild-worktrees/bm-02/` unless linked. The before state combines bm-01/final.zip, before.zip, start.txt and status-start.txt. The additional xtask manifest matches the working file. final.zip, final.txt, plan-after.zip, actual.diff and probe.diff cover the reviewed inputs and edits. closed.diff includes closure bookkeeping. The review note, live status, generated HTML and file counts are outside the substantive digest. The tracker’s identities, scopes, ownership, sequence and groups are inside it.

Claude supplied cases.md, the history, legacy, damage and twins probes, and the nine new register entries PUB-68 through PUB-76. Codex integrated and checked them, tightened the missing and redirected expectations, added independent byte, page, gap, writer and real CLI checks and verified callers. Each original Claude request and reply is retained by name. The [decision register](../plans/book-magazine/decisions.tsv) retains the previous 70 entries. The new entries complement PUB-01–03, PUB-34 and PUB-65. Code references point to existing tests. The additional executable cases live only in the evidence copy, under probe/desktop/src/book/regression/bm02. Rebuild this harness for future comparisons.

## A · Read actual older work

The planned Dec 19 edited control remains in the set. The main control is an older Dec 17 linked issue because it already contains a durable link, artwork history and two text steps. The companion adds just two optional records, the three opaque bytes 04 00 ff from a separate rescue issue and a trim measurement of 210. Only the deliberate two-title challenge adds another link. The new copies are derived controls. Five independent originals, paths, lengths and hashes are in originals.json. facts.py and pins.py read the stored fields independently of Record. Record verifies the journal seals.

- A1–A2 · The linked file has 179 rows, 66 parts, one generation and counter 221190815744. pins.py checks eight page identities, a 640 × 840 cover object, both stories, three frame identities and bounds, source spans, paragraph text, heading level and the exact artwork and text step hashes. The companion preserves every row and original part. The desktop copy makes the default one-digit width explicit in inline/0. The initial byte comparison caught this 122 to 133 byte change (control.log, pins-initial.py). The final comparison requires the exact decoded fields including that default and byte equality of all 65 other original parts. No general normalisation is allowed.
- A3 · bm02_pages compares all 4,300,800 pixels of eight nonblank 640 × 840 proofs in order at 100 percent between the original and reopened copy. The shipping publisher compares reading output separately. This establishes equality on these controls, not a visual assessment of design quality.

## B · Save, reopen and replay

- B1 · bm02_older opens the edited and optional journals and two sealed wrappers, C11-1 JSON and C11-2 VPUB. Record directly reads only journals. The desktop handles both wrappers and refuses an in-place conversion. A new name is required. All four open as new journals with equivalent pages, geometry, stories, artwork, assets, heading order, links, optional bytes and editor histories. Occupied destinations are protected.
- B2–B3 · bm02_history checks the original and companion, every linked byte and the target paragraph. It saves a new copy, reopens it, undoes both text steps and redoes both. It adds “A”, saves again and checks all unaffected stories, page objects, assets, the new history entry and the unchanged Save. bm02_replay separately verifies zero bytes written and all four history transitions. bm02_edit inserts “N” through desktop typing on another branch. compare.py requires the exact single changed row, spans, style extent, source floor advance and one new history step. Undo after reopening returns to the archived text and reference. Both reading outputs differ only by the respective letter.
- bm02_writer demonstrates why PUB-68 and PUB-69 differ. Omission during a merge preserves the optional part and writes zero bytes. Explicit replacement removes only that part. The previous bytes are the backup and the old revision is refused. Desktop append uses replace_checked, while the probe also covers public replace_magazine_parts. A first copy goes through base and its replay check (PUB-70).
- outside.py and bm02_outside exercise the real CLI and Door on copies. Three older journals start without trim. The companion goes from 210 to 215. Each invalid token fails, one approved edit appends a generation, a repeat fails, and the backup equals the prior file. Only trim and the BM02Proof attribution change. The desktop reopens the CLI result with its link, histories and opaque data. The measurement API exposes no page or history view. Caption behaviour stays covered by the earlier baseline and the library tests.
- publish.py and compare.py check the shipping executable, reading.xhtml inside each EPUB and the browser reader. All five original readings match their fresh copies. The optional and outside edits leave the linked issue's reading output intact. The comparison covers the reading document, not whole archive bytes or interactive EPUB navigation.

## C · Refuse unsafe work

bm02_damage first proves a complete base can replay. A missing last byte makes Record, Door and the desktop refuse. Required object extensions version 2 is structurally readable and claimable by Record. Door and the desktop reject it with unsupported_object_extensions. A scripted desktop Open retains the prior file, document, revision and draft stamp on both failures. The optional omission is identified by name in both Record and desktop results. bm02_writer also removes one byte after an accepted generation. An intact prefix does not authorise continued editing. No repair is attempted.

outside.py checks view, preview and application refusals. approval.py gets a real preview on each clean copy, substitutes a damaged file and verifies application is refused without writing or creating a backup. A refused request never counts as an accepted edit. A successful edit, its backup and refusal of repeat approval are checked separately. The publisher refuses both truncations, the unsupported feature, a gap and a dangling target without creating output.

## D · Find the first divergence across C2, C7 and C8

1. The original inline/0 points from story 11 (`58469149c3bd428092e39a8a905d555a`, origin 2, offset 0) to story 26 (`8f314f3b0360427baa1f8decb125fb48`, paragraph serial 4). The text “é ” takes three bytes. Byte 5 inside the reference leads to “We find a seat on the warm stone step” on page four.
2. Follow PUB-02 → PUB-71 → PUB-01 and PUB-74 → PUB-75. Stored::read takes consecutive records. Stored::bind retains them. bm02_damage compares the saved fields with the loaded inline object, independently finds the story and serial, and checks inline_at. In [threads](../../desktop/src/book/threads.rs) resolve_link uses find_dest. Its three callers handle navigation, replay eligibility and label replacement. See trace.log and the troubleshooting guide for the reverse path to Save.
3. The first difference in each controlled fault is the saved record. bm02_gap removes inline/0. No link loads but the old number still prints unchanged. Leaving inline/2 alone lets Door read trim but the desktop refuses leftover records. bm02_damage changes only inline/0. An absent destination loads with no binding and an editing label of “?”. Full substitution and publication refuse “Missing inline heading”. A valid sibling instead resolves to “The last light” and only the printed number changes from 4 to 3.
4. bm02_twins labels two stories “Bay”. The new link goes to page three. Changing its target alone from story 23 to 32 gives page five while the original link stays on four. Both destinations resolve. The identity check detects the wrong one and the reading documents differ only at that digit. The software cannot infer intent. Keep the known good copy and compare target identity before publishing.

## Verification and limits

commands.txt records the tools and commands. See before.log, repair.log, facts.log, pins-before.log, baseline.log, release.log, journal.log, libraries.log, outside.log, publishing-before.log, exercise.log, approval.log, published.log and compare.log. The 851 ordinary release names matched BM01. Selected runs passed 27 release and 12 journal cases, plus 114 Door, 10 CLI and 259 Record tests. The earlier release, development, journal, standalone, timing and shipping gates are inherited on verified unchanged product inputs. No new full product or timing run is claimed. Previous holds and exclusions continue, including the unverified live antivirus timing check. There is no new product build to ship. The shipping executable digest is `8924f347f6375401dcc629a0e1857b732af4e8c8c2f659180afdb571902d9bb7`.

All ten BM02 cases ran serially on the same isolated development build, alongside the real CLI comparisons. See build-final.log, lint-final.log, checks.log and trace.log. Initial workspace checks lacked xtask/Cargo.toml. The matching manifest was restored in the probe. An early lint flagged a panic in the verifier, replaced with an explicit error. The initial control harness is retained as control-initial.rs. The final build uses Claude’s bm02_history. No discarded run supplies a passing result. The outside test reads the actual CLI result instead of simulating the command inside the probe. An independent comparison of the before inventory restricts changes to the tracker, register, guide, generated material and this review.

## Independent approval and remaining coverage

The fresh read-only review is in review02-request.txt and review02.json. Claude’s verdict follows verbatim.

> **I approve marking BM02 Done on final inputs SHA-256 `07ee1db568c46115cf51c5f938d572c6422e9ad1961634c8584c547031ffc4f4`.**

```text
Slice: BM02
Final inputs SHA-256: 07ee1db568c46115cf51c5f938d572c6422e9ad1961634c8584c547031ffc4f4
Claude decision: Approved
```

No blockers or rechecks were requested. Claude inspected the diff, evidence and selected source files. The full reply names the files outside that inspection. Codex independently recomputed all 1,132 manifest entries and verified the archive after approval and before closing (approved-verify.log). The closing checks are recorded in closing.log, product-final.log and verified.log.

- The PUB-72 and PUB-73 control `conversion_requires_a_free_name_and_preserves_the_original` passed in repair-23/last-checked-suite.log, line 217. It was outside the BM02 selections. The new bm02_older case exercised conversion directly. The ignored `studio_export_all_pages` full-resolution PNG export was excluded. The eight-page pixel comparison used the stated 100 percent view.
- The first divergence in every link fault was in the saved parts. No test induced an independent decoder or binding fault with intact stored fields. The wrong destinations were on different pages. A substitution on the same page could leave even the visible page number unchanged.
- The dangling link was opened and publication refused. Saving another copy of that dangling link remains untested. Door read the gap case. A write through Door to that desktop-refused file remains untested.
- These limits stay visible for future work on the affected readers, writers and link rules. No new architectural or release approval follows from this baseline.
