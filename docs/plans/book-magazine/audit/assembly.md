# CL23 assembly audit

Follow the three [failure walks](routes.md) and the [Book state register](state.tsv) alongside this inventory. Paths generally start at desktop/src/book. Caller counts below refer to the compiled Windows desktop with default features. The audit preserves existing application behaviour.

## Residual Magazine authority

The bundled Capture is still the root of Magazine behaviour. `main.rs:83–96` loads `shared.bin` beside the executable. If that file is missing it falls back to the compile-time path `crates/door/tests/fixtures/shared.bin`, so a development fixture is a fallback if that path still exists. `launch.rs:13–51` passes the same `&Capture` to every constructor (PUB-77, 126, 127), and `Book.cap` (`book.rs:137`) holds it for the life of the publication.

| Crossing | Source | What it decides | Legacy owner kept |
|---|---|---|---|
| Base document | `native.rs:41` `foundation`, `Capture::publication_base` (`door/src/lib.rs:152`) | Every built or fresh issue starts from the capture's dockets | Yes |
| Numbering inference | `live/legacy.rs` `reading_policy`, `same_numbering` (PUB-40) | Chooses `Reading::Magazine` or the legacy docket reading | Yes |
| Studio reading | `studio/src/pagination/destinations.rs:59–112` `Reading::Magazine`, `magazine` | Continuous decimal folios in manual order | Yes |
| Record naming | `verity_record::magazine`, `open_magazine`, `save_magazine`, `magazine::base` (PUB-68–70, `store.rs:20`, `journal.rs:193`) | Journal format and part inventory | Yes |
| Tideline | `tideline.rs:5,45` embedded issue and link table, `link`, `bound_to`, `article` (PUB-06, 79, 80) | Labels and folios of issues derived from the sample, found by stable story key | Yes |
| Editors | `preparation.rs:39` `live.editor(b.cap, …)` | Measurement basis for every new editor | Yes |

`fresh` (`creation.rs:5`, PUB-78) writes no sample records. It still passes through `foundation`, so new work inherits the capture's dockets and numbering policies. That means `reading_policy` also selects continuous numbering for fresh work until a policy changes. This is current behaviour and remains a dependency. It is not evidence that presets are independent.

`publication_base` clones the whole document each time it is called. `reading_policy` calls it for each new candidate measurement and each rebuild of the live table. Both pass the revision being measured.

### Adapter constraints and removal conditions

- **`reading_policy`** may read the given revision and the capture. It writes nothing. Its callers are `reading_table` and `settled_output`. It can be removed once stored docket policy alone yields 41 and 1 in both directions in `cl17_legacy_numbers_yield_to_an_explicit_policy_after_refresh`, with `front_two_digit_links` unchanged, for every issue `foundation` can produce.
- **`Reading::Magazine`** in Studio has one known desktop caller, in `live/legacy.rs#reading_policy`. It can be removed after `reading_policy` is removed and the Magazine sequence is expressed as `Dockets` defaults.
- **Tideline links** may be read only by story key. They are not reached on the fresh or file paths unless a story key matches. They can be removed once no openable issue carries those keys or the bindings are stored in the file. CL10 and CL11 reopen cases give the check.
- **Record `magazine` API** names a storage format, not a choice of preset. Renaming it is product work under `PROJECT_CREATION.md`.
- **Capture fixture fallback** can be removed once a packaged `shared.bin` is always present. Retirement still needs a launch check with no fallback source path.

## Studio, panel and system APIs

Desktop takes page command types from Studio (`pages.rs:22–23` `Edit as Action`, `Target<String>`), along with `ObjectAction` and `ObjectKind` (`book.rs:18`), `contraction::Decision` (`native.rs:58`) and `Reading`/`confirm_sequence` (`live.rs:7`). The dock route (`docks/sheets.rs`) and search route (`workspace/search/catalog.rs`, PUB-50) only enter `App::execute` (PUB-49). Neither supplies a rule to Add, Save or folio resolution. No Studio panel type (`studio/src/panel.rs`) appears on those three paths.

The platform adapters are these.

- **PowerShell dialogs.** `dialogs.rs` `exchange` and `choice` (PUB-38, 61) and `insert/dialog.rs` `run_dialog` (PUB-59) return replies only.
- **Drive check.** `recovery/directory.rs:26` `local_ntfs` (PUB-60) passes only a drive letter through an environment variable.
- **File identity.** `winapi_util::file::information` is used at `directory.rs:6,17` and `journal.rs:7,74`. `std::os::windows` sharing flags are used in `revision.rs:16–19`, `journal.rs:46–52` and `directory.rs:52–57`.

These adapters must not decide whether to discard work or clear dirty state. All five compiled callers of mark_saved are listed in the Save walk (PUB-37). A rollback can separately restore older flags.

## Dependency structure

In `parts.rs:196–208` the desktop may use Numbers, Document, Record, Door, Window, Studio and out-package. `desktop/Cargo.toml:14–20` lists exactly those seven, as allowed by the build tool. `crates/record/Cargo.toml:19–20` declares rustix in the exact form that `manifest.rs:166–174` accepts.

The desktop already pinned `winapi-util` 0.1.11 for file identity checks in recovery, directory inspection, installation and the journal. On 23 December 2026 John approved this existing desktop-only use under Build Guide H14. The parts table now includes that one pair. Both the prior host check and the new pin and scope test failed before the table change and passed after it. Record and Door must still refuse it, and the host must refuse unlisted packages. No dependency or version was added. The [new test](../../../../xtask/tests/cases/test_use_cases.rs) checks the exact pin. The [parts table](../../../../xtask/src/parts.rs) governs approval by crate name.

## Wildcard imports

`use super::*` chains run from the crate root through `book.rs:1` into `pages.rs:5`, `pages/target.rs:3`, `pages/preparation.rs:3`, `live.rs:6`, `journal.rs:3`, `recovery/directory.rs:2`, `tideline.rs:2`, `creation.rs:2` and `native.rs:2`. `desktop/Cargo.toml:97` allows `wildcard_imports`, so lint gives no protection. Two risks follow.

- **Hidden settlement dependencies.** `live.rs` gets `Arc`, `DocketPagination`, `Facing`, `PASSES`, `Measurement`, `Error` and `update_positions` from `settlement` without naming them.
- **Field access.** Every descendant of the book module can see its private fields, and `preparation.rs:58–73` writes seven of them in `Batch::stage`.

CL03 already lists the `target.rs` wildcard. The removal check is a body-preserving change to explicit imports, then deleting line 97 with `desktop lints` passing. Compilation establishes that today’s used names resolve. It cannot prevent a new dependency from entering through a glob. The wildcard inventory includes tests. Narrow those imports when changing each family.

## Bridges and forwarding functions

| Function | Source | Status |
|---|---|---|
| `request` | `pending/access.rs:68` (PUB-14) | Thin fact bridge to `decide` (PUB-13). It reads only. Six compiled callers. It also checks pending resize and cancellation. Keep until each has a narrower source of facts and the same refusal tests |
| `check_edit_boundary` | `access.rs:78` (PUB-105) | Guard-only request(File) used at five sites. Keep until all five can check file permission without settling an edit |
| `has_input`, `recovery_active` | `access.rs:18,40` | One-line forwards. Six and nineteen compiled call sites respectively. Keep the work and recovery predicates read-only until callers can query the narrower session owner |
| `page_side` | `routes.rs:18` | Forwards `page_route` (PUB-159). Three compiled calls from resolve and template. field_target calls page_route directly. Keep until all consumers take resolved sides |
| `create_page` | `preparation.rs:77–85` | `#[cfg(test)]` only. Forwards `prepare_page` and is invisible to product. Growth and ownership cases call it. Retire after they can use preparation directly without expanding its visibility |
| `Storage::installed` | `journal.rs:109` | Checks identity, then `open`. Has a distinct purpose, so it stays |
| Headless commands | `main.rs:98–101` via `book.rs:4,17` re-exports of `caption_command` and `package_command` | Dispatch before normal launch. Caption execution loads Capture and opens the named journal. Package inspection and installation have their own file checks. Keep until the command-line routes have equivalent entry points |

## Duplicate decisions and design assumptions

1. **Saved sequence default.** `Book::sequence` (`pages.rs:56`) and `edit_target` (`target.rs:29–32`) each choose between the first sheet's sequence and `Sequence::default()`. Both agree today. CL01 put the rule in `page_order` (PUB-93–95). There is one constructor for the fallback values. sequence needs an owned working copy, edit_target borrows the stored list for a rank lookup and initial validates before copying. They repeat the absence check. Preserve those calling conventions until a borrowed accessor can replace all three without cloning every target. Replay also projects historical copies in art/linked.rs and art/movement.rs. Check cl01 and manual17 before retiring any read.
2. **Paper colour.** `creation.rs:19` uses `0xffffff` and `preparation.rs:29` uses `0xfff8e9` for Add. These are separate decisions (PUB-96) with preset values hard-coded at the call site. Keep each value with its existing operation.
3. **Eight-page assumptions.** `fresh_body` takes `Sequence::default().pages` (PUB-94). The reader refuses issues with fewer than eight pages (PUB-11). `main.rs:60` `proof_key` clamps to page index 7 in the editor-only fallback. With a Book, keyboard.rs uses step_from first for page keys. Keep these local defaults visible. Replacing the eight-page start is product work.
4. **Legacy docket fallback.** `live/legacy.rs#reading_policy` fixes `DocketPagination::legacy(Facing::Single, 1)` when inference answers no. Record it with PUB-40 as the same legacy owner.
5. **Destination cache.** `Book.destinations` (`book.rs:143`) has no revision comparison and is cleared only by explicit invalidation (PUB-39, 153). This is existing behaviour and stays a stated limit.

## Mode switches, aliases and indirect callers

Trial, Smoke and Preview build `editor::sample` with no Book (`launch.rs:17–23`, PUB-63). Run, StudioSmoke and Check go through `book_app`. New, Tideline and File each reach exactly one constructor (`launch.rs:43–50`). Tideline's only alias is `untitled = "Tideline"` (`tideline.rs:72`). The file path reaches `open_file` only with a concrete path (PUB-05). The mode dispatch precedes publication construction. The two compiled direct calls to foundation are rows::build and ownership::legacy. Both use Capture.

## Audit decision

**CL23 findings.** Before the shared reading policy, candidate layout measured different labels from the live reading table. The [folio walk](routes.md) shows the first divergence, the tested examples and the exit check. A separate intermittent file confirmation refusal is recorded in the dated review. See the [Save As route](routes.md) for the bounded cleanup check and the remaining limits.

Book still holds session, editing, view and storage state. Wildcard imports and mutable access through Book remain real dependencies. No forwarding method was removed on the strength of a name search. The audit does not retire the Book or Magazine implementations, create a custom format or replace the existing start. Those product decisions remain separate.
