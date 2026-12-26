# CL11 · Reading existing publications

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decision register](../plans/book-magazine/decisions.tsv) · [Reading guide](../plans/book-magazine/README.md) · [Contract guide](../plans/CLEANUP_CONTRACTS.md)

John authorised CL11 only. Separate Claude Fable sessions wrote the cases and implementation. Codex verified both. No change to supported formats, defaults, messages, recovery policy or layout rules. Book and Magazine remain paused.

## An old issue with a cross-reference

The words “See page 4” can still appear after a link disappears. The BM02 control removes the link entry and keeps the printed text. When the same entry occurs at index 2 with index 0 missing, the desktop refuses the file with “Unknown publication records”. Door can still read the trim size. If a vendor has also attached an optional record, those bytes must survive a successful Open and Save As exactly. They cannot excuse a missing link index.

## Follow the bytes into an editing session

| Owner | Responsibility and first check |
|---|---|
| [Launch](../../desktop/src/launch.rs) and [Open dialog](../../desktop/src/book/dialogs.rs) · PUB-05, 77 | Stay. They supply the requested path. Inspect the path before interpreting a reader error. Other readers include publishing, asset exchange, detail, resize recovery and verification. |
| [opening.rs](../../desktop/src/book/opening.rs) · PUB-05, 130 | Stay. open_file checks backup status, acquires the handle, reads the identity and supplies bytes to the reader. It retains the original handle through journal storage setup. open_body also serves fresh work, Tideline, combined navigation and resize recovery. The file shrank from 302 lines to 228. |
| New [opening/reader.rs](../../desktop/src/book/opening/reader.rs) · PUB-01, 11, 54, 73, 128 | Move file_body, Stored::read and optional_record together. The 94-line module checks older wrappers, selects the body decoder and validates the decoded issue, assets and history count. It needs neither a file handle nor an active editor. Inspect the wrapper before the body and the decoded issue before editor binding. |
| [native.rs](../../desktop/src/book/native.rs) · PUB-53, 129 | Stay. encode builds VPUB document records and artwork metadata. decode projects the native document with that metadata. unpack consumes the journal records and refuses leftovers. Snapshot and rescue encoding remain separate from normal journal Save. |
| [saving.rs](../../desktop/src/book/saving.rs) · PUB-73, 74 | Update the reference in check_original to use the same file_body as Open. Keep the complementary read_stack and store_stack together. The reader consumes consecutive indices and the native decoder checks what remains. Save permission and replacement policy stay with the current owners. |
| [Session binding](../../desktop/src/book/opening.rs) · PUB-12, 64, 131 | Stay. Stored holds the decoded values shared by reading and binding. editors, load_editors, validate_pages and validate_objects restore and validate a local candidate. bind chooses the first ordered page and a story on it, starts artwork history and installs the active editor. |

## Contract checks and limits

- **Wrapper and version · C2 C5 C8.** A journal goes to Record for reconstruction. A legacy wrapper must have a complete seal matching the body. The wrapper version must agree with whether the body starts with VPUB. A matching seal alone cannot make a newer issue acceptable. The VPUB envelope version and the decoded Issue version are separate checks. The same decoded issue checks require version 1, at least eight pages and at least one story. These are existing compatibility constraints.
- **Records · C2 C7 C8.** Separate keys with a nonempty suffix after `optional/` before [Door](../../crates/door/src/extensions.rs) checks extension requirements and recognized names. Then extract the feature marker, selection, inline entries and artwork stacks. Native unpack reads page records, fragment floors and story history. Check the first missing index and any remaining keys before investigating link display. A bare `optional/` gets no exemption. The desktop keeps the extension requirement when legacy objects carry extensions.
- **Binding · C2 C4 C5 C7.** Decode each picture and keep its metadata, then check history count. Restore bindings and history before snapshotting stories and caching editor state. Validate pages, object geometry, assets and library before choosing the active story. A page with no content or assignment can fail before the later “Cover” lookup. The current first-page story requirement remains. No new direct challenge for a story-free first sheet was added.
- **Adoption.** The body fingerprint excludes the legacy wrapper. After binding, open_body focuses, refreshes positions, publishes and rejects a dirty journal projection. It paginates, synchronizes, restores any linked selection and marks the candidate saved before returning. The caller decides whether to replace the active session. No new authority over a user's existing draft was given to the reader.
- **Access.** The two changed visibility spellings preserve effective access. file_body remains available inside Book. Stored::read stays inside opening. Only the reader can call optional_record now. Rust rejected a direct call from the parent with E0603. Explicit imports show the reader's dependencies. The order of validation still depends on control flow and tests.

## Evidence and challenges

The [new regression file](../../desktop/src/book/regression/optional/cl11.rs) uses the [existing optional-record fixtures](../../desktop/src/book/regression/optional.rs) and real Book::open_file. Codex reused the existing Tideline bytes for the legacy fixture. All 19 original controls and three new cases passed before and after with the same assertions. The three moved bodies match their originals. The only Save change is the reference to the shared wrapper check.

| Case | What failed in the disposable build |
|---|---|
| cl11_sealed_legacy_opens_and_a_bad_seal_or_wrapper_leaves_the_file | Skipping the seal check admitted damaged work. The case also checks an altered body, mismatched wrapper, path, body fingerprint and unchanged file. |
| cl11_resealed_issue_must_carry_the_supported_version_and_shape | Allowing older versions admitted version 0. The control reserializes and reseals a valid issue, then separately tries a newer version, older version, seven pages and no stories. |
| cl11_opaque_record_crosses_open_copy_and_reopen_but_a_gap_is_refused | Dropping optional parts lost the vendor payload. The case compares its six binary bytes through copy and reopen, then checks a rebuilt journal with an out-of-sequence inline entry. The separate BM02 gap probe repeats the gap with a genuine saved link. |

Each changed build passed its neighbouring control. CL10 and CL11 opened copies of five archived files covering legacy JSON, VPUB and journals. All 40 page images matched. The input hashes stayed unchanged. A damaged seal and a wrapper mismatch produced identical diagnostics without creating proof output.


## Results and limits

The 578 development, 641 journal-enabled release and 23 standalone cases passed. The regular release suite passed 890 cases and all five isolated timing checks passed separately. All 892 previous test names remain. Selections overlap. Both strict lint builds, touched formatting, source maps, inventory, viewer, trackers, shipping, binary and source checks passed. The public item map stayed identical. The inventory covers 415 paths and 122 decisions. Its lexical results still need inspection of the actual calls.

All ten compatibility checks passed. The first publishing comparison started before a fixture was ready. After fixture generation finished the full rerun produced 13 successful outputs and five expected refusals. The edited issue reopened with eight matching pages, its backup intact and all three typography previews matching CL10. Launch and smoke checks passed. These comparisons cover recorded fixtures.

Evidence is in the sibling folder `verity-rebuild-worktrees/cl-11`. The 1,725 CL10 inputs matched. The starting manifest covers 1,382 files at SHA-256 `cd2c0e6d36e2fb99e2b14722caea864bab2e03e7a0a77c987ef9944f5024155c`. Large retained binaries sit under `S:/verity-rebuild-worktrees/cl-11` through directory junctions. See steps.txt, archive.log, cases.json, tests-first.zip, build11.json, commands.txt, structural.log, challenge.log, privacy.log, reader.log, retained.log, binaries.log and verify.log. The review uses focused.diff, actual.diff, final.txt and final.zip. Closed.txt and closed.zip include final documentation.

Shipping SHA-256 `099fa0b1837814cb89e79379ca5d207d8c5d0c269926612017e063aab39489f0`.

## Independent review

A fresh Claude Fable session reviewed CL11. The request and complete reply are in review11-request.txt and review11.json. Codex recomputed all 1,858 inputs and compared the source archive before recording the verdict. See verified-approval.log, verified-close.log and closing.log for the checks before and after this record, its file map entry and the status change.

> **APPROVE marking CL11 Done**, bound to final inputs SHA-256 `1d9b9af6beb2573115d99ae545d489a912405e859ce81e7f120907b8b07af422` (final.txt), over CL10 closed tree `cd2c0e6d36e2fb99e2b14722caea864bab2e03e7a0a77c987ef9944f5024155c`.

Claude reviewed the code and recorded evidence, sampled the manifest and left execution and full hash verification to Codex. Approval required the same digest before and after closure. Claude found no blockers and identified four limits.

- The new cases cover a normal first-page binding without forcing the “Cover” refusal.
- The new gap case uses a synthetic later record. The disposable BM02 check uses a real saved link.
- The wrapper mismatch has a direct assertion and a shipping comparison. There is no separate mutation of that branch or new CL11 case for an unrecognized header.
- The VPUB open is covered by the shipping comparison and prior tests. The new Rust cases concentrate on sealed legacy JSON and journal records.

~~~text
Slice: CL11
Final inputs SHA-256: 1d9b9af6beb2573115d99ae545d489a912405e859ce81e7f120907b8b07af422
Claude decision: Approved
~~~
