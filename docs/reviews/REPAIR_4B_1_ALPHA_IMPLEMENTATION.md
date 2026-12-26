# Repair 4B.1 · Alpha decision and first implementation

John chose **a free filename for every whole-file save in Alpha**.
[TD71](../TECH_DEBT.md#deliberate-replacement-of-an-existing-edition)
defers deliberate replacement. This decision follows the [Draft 4
review](REPAIR_4B_1_SAFE_FILE_INSTALLATION_REVIEW.md). The reviewed
specification and its recorded hashes remain historical snapshots.
The change applies to the Windows desktop at base revision `48e8271`.

## Behaviour

* First save, Save As, recovery and legacy conversion require a free
  name without an existing backup. [The chooser](../../desktop/src/book/save.ps1)
  offers an editable name and suppresses the overwrite prompt. The
  operating system decides the final claim, including a late arrival.
* [Save](../../desktop/src/book/saving.rs) on the current journal still
  appends. Save As cannot become an append by choosing that same name.
  If the original changed or cannot be checked, ordinary conversion
  refuses. The interactive command can explicitly rescue synchronised
  work under another name. A failed or cancelled save keeps the issue open.
* [Whole-file installation](../../desktop/src/book/recovery.rs) stages
  a verified publication next to its destination. A hard link must claim
  an unused name. Temporary cleanup belongs to the creating handle.
  A second handle keeps the installed file's identity live during cleanup.
  Book adopts the path only after checking identity, single-name status,
  bytes, replay, folder finish and backup conflict. If publication succeeds
  but confirmation fails, keep the existing session and report the copy.
* [Folder checks](../../desktop/src/book/recovery/directory.rs) target
  a local fixed NTFS drive. They inspect directory handles, deny delete
  sharing, reject reparse points and check identities again. They use
  the already locked winapi-util 0.1.11 as a direct desktop dependency.
  The drive check starts Windows PowerShell for each whole-file attempt.
  Ordinary journal append does not invoke this new check.

## Evidence

Before changing production behaviour, the original code failed nine
checks in the new acceptance set. In the decisive two-process case, one
session's saved digest differed from the actual file. Both sessions
had prepared their editions before the barrier opened. Two existing
protections already passed in the six independently authored cases.

| Scope | Evidence on local NTFS |
|---|---|
| F01–04, F13–14 | [Independent cases](../../desktop/src/book/regression/installation.rs) cover occupied and identical content, a late arrival, retained work and Redo, conversion, a reserved backup and the existing journal. [Two processes](../../desktop/src/book/regression/installation_race.rs) must produce exactly one winner. The loser saves elsewhere. Both distinct texts reopen. |
| F04–05 | [Path cases](../../desktop/src/book/regression/installation_paths.rs) exercise ambiguous names, changed legacy input and a late backup. A real parent move during installation refused. |
| F06–07 | [Failure cases](../../desktop/src/book/recovery/failures.rs) interrupt eight stages. A dedicated child process exits immediately before and after linking. Before linking only the original remains. After linking the new file reopens with its expected extra part and the original is unchanged. A held temporary name blocks adoption. |
| F08 | [Scripted responses](../../desktop/src/book/regression/installation_dialogs.rs) drive the desktop save, Close and Open handlers. The package legacy test exercises recovery after the original disappears. The actual Windows Forms configuration was instantiated separately without showing a window. |
| F09–12 | Successful replacement is outside Alpha. Do not count these cases as passed. |

Claude supplied six independent acceptance cases and separately read an
intermediate implementation. Follow-up changes added dialog tests,
a live identity reference across cleanup, common access-denied wording,
a strict late-backup check and new failure trials. This was not an
independent sign-off on the final implementation.

The initial full debug run found four cases to reconcile. Three history
trials wrote different comparison copies under one filename and now keep
distinct names. A legacy extension trial removed its own input and now
requires conversion refusal followed by explicit recovery. Its checks
for the original opaque extension values remain in place.

## Verification and limits

The final locked, offline desktop release test run passed **380 tests**,
with zero failures and five pre-existing optional checks ignored. Strict
release Clippy passed for all desktop targets. The release application
exercise edited and reopened the issue in separate processes, matched all
eight page images and verified that continuing the edit kept the exact
prior bytes in the backup. Test-only controls are confined to test builds.

Keep the release decision open. The process-exit cases do not simulate
power failure. Real scanner timing, junction swaps, non-NTFS volumes,
network and sync-provider behaviour, a disappearing winner, the full
alias matrix and interactive window behaviour still lack full evidence.
A local NTFS classification alone cannot identify every synchronised
folder. File identity and the folder checks remain subject to platform
qualification. The desktop still reports errors as strings at the Book
boundary. Richer recovery evidence and the failed journal retry from
[4A](REPAIR_4A_BASELINE.md) remain outstanding. No general Record or
Door implementation changed. No repository-wide release gate was run.
