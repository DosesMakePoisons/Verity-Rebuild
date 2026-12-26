# CL17 · Printed numbers and stable cross-references

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decisions](../plans/book-magazine/decisions.tsv) · [Debugging guide](../plans/book-magazine/README.md) · [Contracts](../plans/CLEANUP_CONTRACTS.md)

John authorised CL17 alone. Separate Claude Fable sessions wrote the cases and the implementation. Codex ran the controls, applied the source templates, reviewed imports and callers, compared the functions and challenged the result. Book and Magazine remain paused and CL18 stays queued.

## D · Two headings have the same title

A note reads “Read See page 4 then See page 8”. Both pages have a heading called Twin. Move page 8 ahead of page 4. The note now reads “Read See page 5 then See page 4”. The headings keep their story IDs, page identities and stored slots 3 and 7. Their order in the outline reverses. Save and reopen, then look up each story ID and compare its label again.

Start with the [two links](../../desktop/src/book/regression/fields_and_links/cl17.rs) before moving a page. A disposable build that looked up the first identical title already showed page 4 twice. A different build that returned reading order indices instead of stored slots first failed after the move with slots 4 and 3. These failures distinguish a wrong destination from a correct destination used in the wrong coordinate system.

## Responsibilities and enforcement

| Decision | Where to follow the call | What may change |
|---|---|---|
| PUB-39 · Stay | [live.rs](../../desktop/src/book/native/combined/settlement/live.rs) keeps live_table, reading_table, explain and reading_positions. The last two handle errors and the pass that remeasures linked text with provisional labels. | Cache the confirmed table or error on first use. Compute with the accepted order, current positions and live native document. The measurement callback works with temporary layout and positions. |
| PUB-40 · Move | From live.rs to [legacy.rs](../../desktop/src/book/native/combined/settlement/live/legacy.rs). Only the live reading subtree can call magazine_numbers. Only the child can call same_numbering. | Compare docket sequence and numbering, style, visibility and opening with the bundled base. Leave the choice of Reading and its existing fallback in reading_table. No writes. |
| PUB-159–161 · Move | From live.rs to [routes.rs](../../desktop/src/book/native/combined/settlement/live/routes.rs). page_route and page_side serve page fields and templates. route converts the story and optional paragraph to a native key. destination_slot takes the confirmed page back to the displayed slot for proof_link and jump_dest. | Both lookups share live_table. They can populate its cache. They cannot change focus, order or publication facts through their shared receiver. Formatting stays with fields and navigation. |
| PUB-75, PUB-162 · Move | From threads.rs to [targets.rs](../../desktop/src/book/threads/targets.rs). resolve_link and find_dest use the story key and eligible paragraph serial. inline_at checks a hit and its route. inline_targets_resolve checks both ends during replay. find_link and locate keep the origin, offset and intact text check together. | Read link and story data. A hit can request the confirmed table. The compiler rejects a direct call to locate from threads.rs. The parent still needs find_link and resolve_link for replacements. |
| PUB-163 · Stay | [threads.rs](../../desktop/src/book/threads.rs) keeps replacements_with and its callers. replacements asks for a confirmed label. inline_copy can instead receive a measurement callback. | Skip absent occurrences. For an unresolved heading, editing shows a question mark for each stored digit. Full substitution returns “Missing inline heading”. Opening still does not run the replay check. |

No function split or retired. All 39 function signatures and bodies in the two original modules matched after accounting for visibility and location. Twelve moved. The other thread functions stay beside their existing responsibilities. They maintain heading positions, display names and command choices, project and substitute text, translate caret offsets, navigate, mark paragraphs, insert links and duplicate stored link data. The serialized representation and digit default stay intact. PUB-106 still settles typing in jump_dest before asking for a slot. Only the new test module registration changed in the old regression file.

The new children use explicit imports and no forwarding functions. The effective reach of existing Book methods stays within its original boundary. The two legacy helpers and occurrence lookup have narrower scopes. The compiler checked one forbidden call in a separate copy (E0603). Methods on Book still have its broad read access. This move does not establish a format-independent reader or change a preset.

## When to rebuild

Opening starts empty. [Acceptance](../../desktop/src/book/acceptance.rs) implements discard_destinations for the editing session. Withdrawal, artwork replay, link insertion and refresh_positions also clear the table. [Order invalidation](../../desktop/src/book/docks/sheets.rs) clears it with previews after reordering, including the contents solver. Follow the actual invalidation before looking for a stale printed number. A test-only direct document replacement leaves the previous result cached until refresh. The cell has no independent revision comparison.

The [fields](../../desktop/src/book/fields.rs) and [display](../../desktop/src/book/fields/display.rs) consumers keep their own text and visibility rules. [Navigation](../../desktop/src/book/navigation.rs) translates source hits and selects proof destinations. [Settlement](../../desktop/src/book/native/combined/settlement.rs) still checks candidate output separately. Forcing those measurements to reuse an accepted table would mix different document states.

## Controls and limits

All five controls ran before and after the move. Their setup helpers construct the two headings, note and marked paragraph, inspect actual field text and compare native identity with the label. They use the normal application commands except for deliberate changes to test data in the last three cases.

| Test in fields_and_links/cl17.rs | Checked result |
|---|---|
| cl17_identical_titles_keep_their_own_targets_when_pages_reorder | Distinct links, new labels, stable native pages, stored slots and reopened story lookups. The title and slot challenges both failed as expected. |
| cl17_one_target_keeps_its_page_while_the_printed_number_changes | Adding contents changes the label. The inline text, field and route agree. Export succeeds. Removing contents restores page 8. |
| cl17_a_missing_serial_shows_a_placeholder_and_refuses_the_jump | Unmarking the target keeps the source. The click goes dead, the jump fails without moving focus and full substitution refuses. Restoring the heading restores the label. A substituted zero was detected. |
| cl17_a_stale_field_names_its_page_and_blocks_settled_output | A stale serial or missing story produces a field error and blocks settlement. Permitting a stale serial failed the binding assertion. |
| cl17_legacy_numbers_yield_to_an_explicit_policy_after_refresh | Cached page 1 becomes 41 on refresh. Settled output agrees on 41. Restoring the legacy policy returns to 1. Ignoring the starting number failed this test. |

The five challenges ran one at a time in a disposable copy. Each also passed an unaffected neighbour. The new export case checks success and field text. The image comparisons below cover archived fixtures. An existing valid but unintended target can still resolve, and a missing destination can survive opening until use. No file validation rule, saved format, message or printing default changed.

## Results

All 79 focused cases passed before and after the move. The 384 Record, Door and command-line tests passed in both profiles on both versions. The desktop passed 619 development checks, 682 journal-enabled release checks, 931 ordinary release checks and five separately run timing checks. All 931 previous desktop tests remain. The 23 standalone checks also passed. Selections overlap. Strict lint, touched Rust formatting, source maps, the inventory, the tracker viewer script, shipping contents and binary provenance passed. The public item map stayed unchanged.

Ten compatibility cases passed. The current release command-line tool matched the archived tool byte for byte on the edited trim journal and its backup. Three preview approvals were refused after intervening damage. All 18 publishing comparisons matched CL16, including five expected refusals. All 40 page images from five historical files, eight reopened pages and three typography previews matched. These are fixture comparisons. The viewer script checks links and controls without a visual inspection.

The sibling folder verity-rebuild-worktrees/cl-17 contains steps.txt, commands.txt, archive.log, cases.json, tests-first.zip, build17.json, baseline1.log, moved.log, structural.log, challenge.log, privacy-build.log, inventory.log, current-cli.log, publish-reconcile.log, reader.log, binaries.log, retained.log and verify.log.

The CL16 predecessor matched all 1,941 approved inputs. The 1,413-file starting tree had SHA-256 dd28614bbed7b855b9504cd00faac30fdbbfbfaa9f575c708f291c41bf8bdeb5. Review uses focused.diff, actual.diff, final.txt and final.zip. The closed archive also includes the decision and updated tracker.

Shipping SHA-256 3a445897ab5dfa952947b85a5868721ca023b1158bc6a5c4daef2f0d2ebcc937.

## Independent review

On 23 December 2026 a fresh read-only Claude Fable review approved closure without blockers. The request and full reply are in review17-request.txt and review17.json. Claude inspected the files and evidence. Codex recomputed the digest. See verified-before.log, verified-approval.log, verified-close.log and closing.log for the comparisons and closed tree.

The new policy case compares confirmed and provisional labels under the explicit start at 41 only. Provisional settlement uses docket numbering. Live reading can infer legacy magazine numbering. Whether these two paths agree under the bundled defaults remains unverified. This distinction predates the move.

The new Twins are story headings in separate stories. Reopening checks their labels by story ID. It does not check the reopened note or its page identities. Separate [paragraph cases](../../desktop/src/book/regression/growth/release/destinations.rs) also passed for identical paragraph headings in the same story and a missing serial. The targets module summary omits the paragraph field caller, recorded under PUB-162.

Codex also checked the cache clears that the reviewer did not inspect directly. They occur after withdrawing linked work, when restoring a fresh isolated flow, and after restoring links during artwork replay.

> **Decision: APPROVE marking CL17 Done on final inputs SHA-256 `ddfa8f49c5ec55304357afaa06ba0591203f0ed7f3edaa7e310950f039db34b0`** (final.txt), compared against the CL16 closed tree SHA-256 `dd28614bbed7b855b9504cd00faac30fdbbfbfaa9f575c708f291c41bf8bdeb5`.

~~~text
Slice: CL17
Final inputs SHA-256: ddfa8f49c5ec55304357afaa06ba0591203f0ed7f3edaa7e310950f039db34b0
Claude decision: Approved
~~~
