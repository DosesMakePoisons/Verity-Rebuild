# CL12 · Journal replay, outside edits and complete saves

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decision register](../plans/book-magazine/decisions.tsv) · [Reading guide](../plans/book-magazine/README.md) · [Contract guide](../plans/CLEANUP_CONTRACTS.md)

John authorised CL12 only. Separate Claude Fable sessions supplied the cases, Rust changes and inventory fix. Codex verified them. The Book and Magazine programme stays paused. File installation, drive checks, reconciliation and marking a revision saved stay with their existing owners for CL13.

## A trim edit must preserve the rest of the issue

An outside editor changes the trim from 210 to 215 mm. The editor reviews the change and sends the approval back. The new generation contains the trim and attribution. The original paragraphs, artwork, histories and unrelated vendor bytes must survive. If another edit has landed in between, the old approval cannot authorise a different revision. The existing desktop session cannot save over it either.

A full desktop Save supplies every part that should remain. In the test, removing one optional vendor payload from the open copy simulates a deliberate omission. The replacement must drop it, keep the outside measurement and attribution, and retain the required extension marker. Sending the exact same inventory as a partial edit must instead retain the omitted payload. This test exercises storage semantics. It adds no command for deleting vendor data.

## Where to look

| Decision | Owner, callers and permitted effects |
|---|---|
| Consent and partial edits · PUB-03, 68, 71, 76 | Stay. The [command line](../../crates/cli/src/exchange.rs) supplies the caller’s explicit approval. Door checks the [caption](../../crates/door/src/caption.rs) or [measurement](../../crates/door/src/measure.rs) proposal and token. Measurement checks [supported attachments](../../crates/door/src/extensions.rs) before preview or acceptance. Caption has its own stricter checks. Record claims the reviewed revision and merges only the supplied parts. |
| Open and claim · PUB-02, 132, 133 | Move frame and replay out of [publication_session.rs](../../crates/record/src/publication_session.rs) into private [replay.rs](../../crates/record/src/publication_session/replay.rs). Public read and the writer’s from_claim share replay. A claim also builds the part location index. Only explicit [recovery](../../crates/record/src/publication_session/recovery.rs) calls frame separately to look for a shorter prefix. Ordinary Open still refuses a torn final frame. Replay owns no file handle, UI or write decision. The parent shrank from 524 to 468 lines. |
| Full inventory · PUB-72, 134 | Move magazine_parts and finish_parts out of [saving.rs](../../desktop/src/book/saving.rs) into [parts.rs](../../desktop/src/book/parts.rs). Save, continuation trials, growth replay, journal snapshots and history replay share the same live records and linked selection. Private layout recovery also calls finish_parts with its own proposed records. It adds the stacks, optional bytes and required marker. Assembly may refresh existing caches. It cannot approve an edit or install a file. The saver shrank from 229 to 191 lines. |
| Numbered entries · PUB-74, 135 | Move store_stack and read_stack together to parts.rs. [Book](../../desktop/src/book.rs) changes their private import. Artwork, story history, the reader and layout recovery still use one JSON numbering rule. Reading stops at the first missing number. Native unpack refuses leftover records. |
| Replacement and new files · PUB-69, 70 | Stay. [append_journal](../../desktop/src/book/journal.rs) supplies the complete inventory and pinned file checks to [replace_checked](../../crates/record/src/publication_session/evidence.rs). Record retains attempt evidence, delta encoding, mirror handling and the merge or replace choice. A first copy uses base and must replay to the same document and parts. |

## Failure checks

The four [CL12 cases](../../desktop/src/book/regression/optional/cl12.rs) use the real journal, a private temporary directory per case and existing capture and seed helpers. The outside test recomputes the expected preview and checks every replayed part. The consent test tries a copy, another measurement and a newer revision, then attempts a stale desktop Save twice and checks both files. The replacement test compares replay with the complete inventory and independently contrasts Record merge and replacement. The damage test checks truncated data, changed payload, broken chain and final seal, then reopens the complete generation.

In disposable builds, changing the outside call to replacement lost unnamed records. Changing checked replacement to merge retained the removed record. Ignoring the token allowed an unapproved change. Skipping the seal check let the damaged last frame through. Each fault failed its intended test while the neighbouring sealed-file control passed. Rust also refused direct desktop access to the private frame decoder. The four test bodies were frozen before moving production code.

## Trace and evidence

The original inventory accepted additions only under desktop/src. The new Record file failed registration and could disappear from the assignment list without a warning. [Inventory](../plans/book-magazine/inventory.py) now checks the journal directory alongside desktop/src. The focused check rejects missing, duplicate, unrelated, malformed and unassigned paths. The register covers 126 decisions and 418 paths. Its caller search is lexical. Confirmation still requires reading the call and checking the test.

## Results

All 17 focused cases passed before and after the move. The 384 Record, Door and command-line tests passed in both profiles on both versions. The desktop passed 582 development checks, 645 journal-enabled release checks, 894 ordinary release checks and five separately run timing checks. All 895 previous desktop tests remain. The 23 standalone checks also passed. Selections overlap. Strict lint, touched Rust formatting, source maps, the inventory, the tracker viewer script, shipping contents and binary provenance passed. The public item map did not change.

Ten compatibility cases passed. The current release command-line tool matched the archived tool byte for byte on the edited trim journal and its backup. Three preview approvals were refused after intervening damage. All 18 publishing comparisons matched CL11, including five expected refusals. All 40 page images from five historical files, eight reopened pages and three typography previews matched. These are fixture comparisons. The viewer script checks links and controls without a visual inspection.

The sibling folder verity-rebuild-worktrees/cl-12 contains steps.txt, commands.txt, archive.log, cases.json, tests-first.zip, build12.json, index12.json, structural.log, challenge.log, privacy-build.log, index-red.log, index-green.log, current-cli.log, publish-reconcile.log, reader.log, binaries.log, retained.log and verify.log. The first shipping build succeeded but the evidence copy lacked a destination folder. Repeating that gate after creating the folder preserved the executable and symbols.

The CL11 predecessor matched all 1,858 approved inputs. The 1,385-file starting tree had SHA-256 2a5b05f5dbe98b35eda21e47cfab8fcca3f1b9c85adbb76220a627e145f28067. Review uses focused.diff, actual.diff, final.txt and final.zip. The closed archive also includes the decision and updated tracker.

Shipping SHA-256 218a87dbb14b0bd59e4978901e82674e939fb7d88a9247851a5cde2d870dc456.

## Independent review

A fresh Claude Fable reviewer approved marking CL12 Done on 23 December 2026. The reviewer inspected the complete focused diff, checked the recorded tests and sampled the full manifest and generated diff. Codex ran the checks and independently rehashed the entire manifest. Approval depends on matching it before and after the status, review and map updates. See review12.json, verified-approval.log and verified-close.log.

The trim example above comes from the command-line comparison. The Rust cases use a span of 2000 mm. The stale desktop claim has direct assertions but no isolated mutation of its digest check. The consent mutation stops at the first rejected copy. The wrong measurement and newer revision have their own assertions. The torn-tail test creates a base through the seed helper and does not force an internal mismatch in base. Automatic detection of unassigned files covers desktop/src and crates/record/src/publication_session. Other new library files still need explicit inspection.

~~~text
Slice: CL12
Final inputs SHA-256: 69de84cac5bbd5ab276499612e1d683d8ef1ae3366a743f575d476c50f7bf1e7
Claude decision: Approved
~~~
