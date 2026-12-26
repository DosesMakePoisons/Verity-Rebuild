# Repair 4A · Desktop saving baseline

**Both priority failures reproduced on disposable publications.**
Source `48e827182e92e74628a7e1024b5d2003d90b4eee`, Windows build 26300,
NTFS, Rust 1.98.1. The [reviewed plan](../plans/REPAIR_4_SAVING_AND_RECOVERY.md)
and the inputs in its [review record](REPAIR_4_SAVING_AND_RECOVERY_REVIEW.md)
matched their recorded hashes. No production changes or policy decisions.

## What needs attention first

1. **Prevent a successful Save As from losing another edition.** Two ordinary
   saves to the same destination both succeeded. Only one new edition was
   left at that destination or among its archives. Both desktop sessions
   cleared their unsaved indicators. This affected a name that began free
   as well as one that already held an edition. A preliminary name check
   alone cannot make either proposed replacement policy safe.
2. **Recover a failed journal save without repeating the edit.** A lock on
   the first byte to be appended caused a genuine write failure after the
   backup completed. Once the lock was gone, two further attempts to save
   through the same desktop session still failed. Work and history stayed
   in memory. A separate copy to an uncontested new name recovered both.

Under the approved stop rule these are **blocked for acceptance** on their
affected routes. This includes relying on ordinary Save As for an exclusively
new destination, and accepting save retry in Repairs 1–3. Work on independent
preparation may continue. No command has been disabled. The choice between
new-name-only and deliberate replacement remains open.

## R4.11 · Two publishers choose the same filename

Two independent Book instances in separate threads wrote to one disposable
path. Each used a valid publication carrying a different optional record.
The reference files stayed separate. The purpose was to prove which bytes
survived. A and B had the same length and distinct contents. O was the
pre-existing edition. The two sessions ran in one process and started their writes together. The operating system
determined their order.

| Trial | Observed result | Evidence |
|---|---|---|
| Ordinary copies in sequence | The second replaced the first and retained that first edition exactly. | Control passed. |
| Fresh recovery installation, free name | One succeeded. The other refused the occupied name with Windows error 183. The winner's bytes matched. | Control passed at the copy routine. |
| Ordinary copy routine, free then occupied targets | Both calls succeeded on the first trial in each setup. Only A survived. The occupied setup retained O twice. | Reproduced independently of session handling. |
| Full Book write, initially free | On the sixth pair both returned success. B survived with no previous file. The first five pairs left both editions available. | Failure reproduced. |
| Full Book write, initially occupied | On the first pair both returned success. B survived and both previous files contained O. | Failure reproduced. |

The table describes the initial trials. Each successful Book write was checked for the chosen path and both dirty
flags cleared. This used the real write path after filename selection.
No native chooser was automated. The test proves a missing successful
edition among the installed files. It did not destroy the separate source
fixtures or measure how often the race happens in normal use.

[Installation](../../desktop/src/book/recovery.rs#L46) checks a sibling and
the destination, [preserves and rereads](../../desktop/src/book/recovery.rs#L89)
an existing edition, then performs a replacing rename. These steps leave
time for a different version to arrive. The observed results establish the
outcome. The exact interleaving was not instrumented.

## R4.03 and R4.04 · A backup succeeds before the primary fails

Five independent locked trials produced the same result. An external reader
locked one byte at the old end of the journal. It released the lock and
exited before either retry. With the same helper reading without a lock,
the save succeeded and appended 8,602 bytes. No writer internals or errors
were simulated. The exact failing system call is inferred from the source.

| Step | Observation |
|---|---|
| Save unchanged | “Already saved”, zero appended bytes, no backup created. |
| Type a correction and Save | Windows error 33 on locked bytes. The primary and new backup both equalled the original 398,320 bytes. Both dirty flags remained set. |
| Retry twice after release | Both returned “Publication changed or interrupted. Reopen or use Save as.” The original hash, path, both files, document and all 64 pending parts remained unchanged. |
| Save a separate copy | The new file reopened. Contents and parts matched the intended revision, including opaque data. Undo and Redo restored the two expected documents. Both original files still held the old generation. |
| Independent comparison | Only after the desktop released the handle, a fresh Record writer verified the same original file and accepted the exact pending inventory. It appended 8,602 bytes once. An immediate repeat appended zero. The backup still matched the original. |

[Record](../../crates/record/src/publication_session.rs#L200) closes the
writer after mirroring and before the primary append. Only successful
completion reopens it. [Book](../../desktop/src/book/saving.rs#L118)
retains the existing writer on error and claims a new one only when none
is present. The existing backup-creation test fails earlier, before this
transition. The fresh writer comparison is an experimental control.
Never assume a failed write left the original unchanged, reopen over
unsaved edits, or blindly repeat an append.

## Other controls and limits

* **R4.01 and .06.** Tested a new template, legacy conversion to an unused
  name and an existing journal. In each case a typed change survived a
  save, reopen and unchanged save with zero bytes added. A second edit
  added 6,206 bytes, retained the exact prior generation and reopened
  with the expected document, inventory and working Undo and Redo. The
  legacy original stayed intact. An immediate success matched the saved
  digest. Delayed results are inapplicable to these synchronous calls.
* **R4.02.** The invalid Docket entry control refused Save and Close.
  An existing resize test refused a save during a drag and retained work
  through an early backup failure. The full Close, Open, export, shutdown
  and cancellation matrix remains untested.
* **R4.03–05.** The equal-backup fresh writer control passed. Other
  interrupted backups, partial writes, name-query failures, uncertain
  finishes, readback or reinspection failures, external changes and
  complete revision matching under damage still need separate evidence.
  Desktop append has no demonstrated rollback route.
* **R4.10–12.** Existing tests cover backup opening, a torn primary,
  locked temporary cleanup, previous-file retention and optional parts.
  Observing current replacement behaviour settles neither candidate
  policy. A successful uncontested rescue gives no guarantee under
  concurrent arrival. Windows alias and durability checks remain open.
* **Coverage.** These controls exercise the built-in publication and its
  linked story, artwork and optional records. They do not cover every
  planned two-Docket variant, interactive message, platform or power
  failure. The injected-fault portion of 4A remains outstanding. No
  test feature or internal injection point was needed for these two risks.

## Route map for the next review

| Entry | Owner and consequence |
|---|---|
| [Shortcuts](../../desktop/src/book/workspace/search.rs#L153) and [menus](../../desktop/src/book/workspace/menus.rs#L62) | [Actions](../../desktop/src/book/workspace/actions.rs#L62) calls [Save or Open](../../desktop/src/book/dialogs.rs#L48). Save selects the current name or opens a chooser. A zero byte count can mean an already saved journal. |
| [Window Close](../../desktop/src/main.rs#L255) and Open | [Close](../../desktop/src/book/saving.rs#L160) checks pending Docket input and publishes before deciding whether to prompt. Yes uses ordinary Save. Open calls Close before loading a replacement. Guard unresolved edits before that publication. |
| [Visit](../../desktop/src/book/scroll.rs#L333) and [input](../../desktop/src/input.rs#L183) | Both can publish to Book. This can settle pending edits even without a disk write. Review TD69 and trace the first change before blaming the navigation command. Export has its own [dialog](../../desktop/src/book/dialogs.rs#L74). |
| [Write](../../desktop/src/book/saving.rs#L66) | After its guards, Book publishes and assembles the inventory. Same journal goes through RecordSession. A new file, Save As or legacy conversion uses a whole copy. A recovery opening requires a fresh destination. The successful return updates the saved baseline. |
| [Other callers](../../desktop/src/book/assets/exchange.rs#L59) | Caption application claims the writer before writing. [Detail output](../../desktop/src/book/detail.rs#L225) explicitly requests a fresh name. [Package example](../../desktop/src/book/package/install.rs#L70) and [verification](../../desktop/src/book/verification.rs#L31) also call Book. Trace shared effects when fixing the writer. General Record and Door have independent controls. |

## Provenance and repeatability

* Before the trials, 113 Door and 259 Record library tests plus seven
  desktop tests passed on the original tree. The seven cover early backup
  failure, optional data, recovery and a **test-only** Undo/Redo journal.
  The separate desktop build repeated those seven with two more existing
  controls (Docket refusal and artwork) and five observation cases.
  All 14 completed in one build. An observation case finishing successfully
  means the experiment ran. It does **not** mean a defect passed acceptance.
* The separate `repair-4a-controls` directory sits under the worktrees
  folder. The only registration in the copied desktop source is
  `mod four_a;` in the existing test-only regression module. The module
  and its four companion files live under `src/book/regression`. Checked
  all original source files against main, accounting for that registration
  and line endings. The copied manifest resolves the same original crates
  by relative path. The lockfile, template and shared capture match.
  No shipping feature, writer hook or internal fault point was added.
* The initial separate build needed an explicitly created target directory
  and the original shared capture fixture beside the test binary. The main
  desktop build reported incremental cache access warnings. The isolated
  build used no incremental compilation and disabled linker debug output.
* Claude reviewed the preliminary cases and results, confirmed both
  reproductions and advised checking provenance, leftover files and the
  external reader. The combined build added an unlocked-reader comparison
  and destination inventory checks. Claude did not execute the trials or
  certify the later build. No release gate was run.
* The combined run again lost an edition through both ordinary Book
  scenarios. A separate repeat of all five observations in that same
  executable is saved in `combined.txt`. In the repeat **A** survived both
  Book trials. One lower-level occupied trial instead detected the change
  and refused it. This timing variation is expected. Inspect the per-trial
  results, including any inconclusive outcome. There were no unaccounted
  temporary files in the contested output directories.
* In the repeat, `combined-evidence/inventory.json` records the lengths
  and SHA-256 values of 31 files. Folder 0 holds the retry experiment
  **after** the independent comparison. Its backup is the original.
  Folder 1 holds the two Book sessions, 2 the copy routine, 3 the normal
  generations and 4 the unlocked reader. In folder 1, `source-0` is O,
  `source-1` is A and `source-2` is B. The contested destinations contain
  A alone and A with two copies of O respectively. Independent byte
  comparisons confirmed the inventories.
* The direct Save helper retained a previous “Already saved” report field
  on failure. The return value was an error and the work remained dirty.
  [Keyboard input](../../desktop/src/input.rs#L272) clears reports and
  [the error handler](../../desktop/src/pointer.rs#L25) supplies another
  message. Verify what is actually shown before drawing a UI conclusion.
  The retry message's suggestion to reopen risks discarding unsaved work.
  The next Save in the losing concurrent session remains untested.

| File | SHA-256 |
|---|---|
| Draft 4 | `cd0671c1d853337aceb1f933d01bd3074560ec7befc44120c2f5e5b9cc9cba1c` |
| Combined test executable | `15d676a6b18f60658b7e9830087dfb1b2855b09f319548410cf25c06bfa106e8` |
| Combined observation log | `105e3b42272e08262102273407fb088bbc71109aa57afef9d60210ff9ba9a187` |
