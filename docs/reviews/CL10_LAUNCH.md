# CL10 · Launch requests and examples

23 December 2026 · [Cleanup tracker](../plans/CLEANUP_TRACKER.md) · [Decision register](../plans/book-magazine/decisions.tsv) · [Trace a mistyped path](../plans/book-magazine/README.md) · [Contract guide](../plans/CLEANUP_CONTRACTS.md)

John authorised CL10 only. Separate Claude Fable sessions supplied tests and implementation. Codex checked the move and the results. The Book and Magazine programme stays paused.

## A designer opens Tideline.v11

A publisher can save a fresh issue as **Tideline.v11**. Opening that path loads the saved issue with its own story identities. The filename gives it no sample links. Only the explicit sample switch selects the built-in issue at launch. If the filename is mistyped, the diagnostic names that path. A proof request on the bad path creates no output directory.

## Where to look

| Decision and owner | What moved or stayed and why |
|---|---|
| PUB-04, 124, 125 · C4 C5 C8 · [launch/intent.rs](../../desktop/src/launch/intent.rs) | Move Request, RunMode, Launch and parse out of launch.rs as one unit. Keep typography, publication, set_mode, set_request, set_cycles, set_preview, switch, validate, check_extras and allow with the arguments they interpret. This module needs only native strings, paths and the parent result alias. It never opens a file, editor or window. |
| PUB-63, 77, 126, 127 · C4 C5 C8 · [launch.rs](../../desktop/src/launch.rs) | Keep start, book_app, open, sample_app, shell, headless and fail together. These choose the constructor, build the window state and report failure. Explicit imports replace the glob. Launch shrank from 242 to 98 lines. The argument module has 149 lines. No forwarding layer. |
| PUB-05 · C4 C5 C8 · [opening.rs](../../desktop/src/book/opening.rs) | Keep the concrete-path reader with the backup check, read handle, file identity, body validation and journal binding. The [Open dialog](../../desktop/src/book/dialogs.rs), export, asset exchange, detail command, resize recovery and verification callers keep their direct reader. A dialog changes the session only after success. |
| PUB-78 · C4 C5 · [creation.rs](../../desktop/src/book/creation.rs) | Keep fresh and fresh_body beside the neutral page and story construction. The current default sequence supplies the slots. The empty-page rule supplies independent frames. The existing eight-page start stays in place. Project setup and choosing a format belong to the [separate product brief](../plans/PROJECT_CREATION.md). |
| PUB-06, 79, 80 · C5 C9 · [tideline.rs](../../desktop/src/book/tideline.rs) | Keep the example bytes, link table, accessors and target classification with the catalogue. [Navigation](../../desktop/src/book/navigation.rs) uses the keys to find live targets, labels and outline entries. Explicit roles take precedence. A saved issue with matching keys retains its legacy meanings. The [Duotone example](../../desktop/src/book/package/install.rs) also opens the sample directly and [package compatibility](../../desktop/src/book/package.rs) still reads embedded data. |

## How the contracts are enforced

1. [main](../../desktop/src/main.rs) handles the dedicated commands first. For a normal launch, start asks parse to resolve the native arguments. Follow the first stored request into set_request when requests compete. File paths remain native strings through parsing, including non-Unicode paths. The displayed diagnostic uses the existing path display conversion.
2. The parser keeps the optional request and all its setters private. It rejects competing requests while collecting arguments. It checks the resulting mode, cycles and allowed extras before returning. The absence of a publication request resolves to New through publication. A typography run uses the trial editor directly. Studio smoke still takes the publication path.
3. The caller can read the resolved choice through publication. Rust blocked direct access to the private request from launch.rs. The three types, parse, publication and the mode, cycles and extras fields remain visible within launch. Default construction and access to those other fields remain possible. The compiler does not guarantee that every future caller will parse first. The single dispatch path, source checks and tests enforce that convention today.
4. For publication modes, book_app calls open before building a shell or producing a proof. Open chooses exactly one constructor. A missing path keeps its name in the error. Parse failure uses headless on the raw arguments. After parsing, a failed interactive open uses the existing native diagnostic. Neither path retries with sample content. Inspect the chosen mode and the arguments to fail before investigating a missing window.
5. All three publication constructors use open_body. No change to decoding, validation, saved records, binding, history or defaults. Binding by legacy story key remains a dependency on sample conventions. This cleanup does not establish full format independence.

## Checks and debugging evidence

The [new cases](../../desktop/src/book/regression/launch/cl10.rs) use the existing [launch fixtures](../../desktop/src/book/regression/launch.rs) and real start function. The [parser controls](../../desktop/src/launch/requests.rs) retain their existing location and imports. All eleven controls and both new cases passed before and after the move with the same assertions. Dispatch and failure handling match the prior bytes. The moved code matches after accounting for eight visibility prefixes.

- **cl10_headless_check_names_the_typo_and_refuses_a_competing_sample** checks the full requested name in both argument orders. It also verifies the exact refusal for a competing sample, unchanged nearby file bytes and directory entries, and no proof output. Giving that conflict the two-file diagnostic failed at line 54.
- **cl10_studio_smoke_keeps_a_lookalike_file_apart_from_the_sample** opens the saved lookalike, fresh work and the explicit sample. It checks the file and title, tests for sample bindings and follows the sample link to the expected story and page. Mapping the new-work switch to Tideline failed at line 81.
- Each deliberately altered copy passed the other new case. A third build failed with E0616 on a direct read of the private request. Existing BM03 controls cover a normal launch error, native path preservation, dialog cancellation and retaining live work, conflicting modes and a saved fresh edit.
- Shipping checks compared all eight pages of the archived issue and sample with the BM03 references. An implicit blank launch matched explicit New and reopened identically. Mistyped, missing, directory, broken and conflicting inputs failed as expected. Blank, sample, archived issue and typography smoke runs each presented five frames.


## Results and limits

The 575 development, 638 journal-enabled release and 23 standalone checks passed. The release suite passed 887 cases with five more timing cases run separately. All 890 earlier test names remain. These selections overlap. Both strict lint builds, touched formatting, source maps, inventory, viewer, tracker, shipping and binary checks passed. The 18 retained build files matched the temporary targets byte for byte. The public item map stayed identical. The inventory covers 413 paths and 118 registered decisions. Its lexical results are leads for checking actual callers.

Ten compatibility checks passed. The edited issue reopened with all eight page images matching CL09 and its backup intact. All three typography previews matched. Publishing produced 13 successes including twins and five expected refusals. These comparisons use recorded fixtures. Interactive launch diagnostics use the existing test dialog substitute. No new project chooser or file policy is introduced.

Evidence is in the sibling folder `verity-rebuild-worktrees/cl-10`. CL09's 1,675 inputs matched. The starting manifest covers 1,379 files with SHA-256 `f2b571b8cf38e207ba9cb80ba603ef9c80a9526a54ce121794ebb43cad534dbb`. See before.zip, archive.log, cases.json, tests-first.zip, build10.json, structural.log, challenge.log, privacy.log, launch.log, smoke.log, retained.log, binaries.log and verify.log. Steps.txt records the temporary cache space incident, verification of the unchanged checkout, incremental cache notes and the retry to retain the shipping build. The review uses focused.diff, actual.diff, final.txt and final.zip. Closed.txt and closed.zip include final documentation.

Shipping SHA-256 `89c81e011c348bd1a74d6f10c6d51b8286392c2fa657d01253a931afe8c601c8`.

## Independent review

A fresh Claude Fable session reviewed CL10. The request and complete reply are in review10-request.txt and review10.json. Codex recomputed all 1,725 inputs and compared the source archive before recording the verdict. See verified-approval.log, verified-close.log and closing.log for the checks before and after this record, its file map entry and the status change.

> **APPROVE marking CL10 Done** on final inputs SHA-256 `5b8386dbf73f2002bc26f0c95da8610c0c8711e82d3711ef76e0df3f91595e52` (final.txt), against CL09 closed tree `f2b571b8cf38e207ba9cb80ba603ef9c80a9526a54ce121794ebb43cad534dbb`.

Claude found no blockers and conditioned approval on the before and after digest checks. The reviewer inspected the live launch code, focused diff, test and executable evidence and tracker changes. Claude read part of the manifest and left generated output and hash verification to Codex. The eleven controls comprise six launch cases, four parser cases and the CL02 blank geometry check. The temporary build cache was removed after verifying the retained files.

~~~text
Slice: CL10
Final inputs SHA-256: 5b8386dbf73f2002bc26f0c95da8610c0c8711e82d3711ef76e0df3f91595e52
Claude decision: Approved
~~~
