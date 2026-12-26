# Repair 07 · Two copies that Verity could not confirm

[Tracker](../plans/REPAIR_TRACKER.md) · [Installation rules](../plans/REPAIR_4B_1_SAFE_FILE_INSTALLATION.md) · [Recovery and platform checks](../plans/REPAIR_4_SAVING_AND_RECOVERY.md)

**Keep the issue open and save under a different, unused name.** An unconfirmed copy can already contain the complete publication. A readable file alone cannot establish that the temporary name was gone when Verity checked. The tests found no reason to relax confirmation, adopt that file automatically or remove a name on someone else's behalf.

## What we know about the two incidents

| Incident | Original evidence | Later observation |
|---|---|---|
| [X14, second package return](REPAIR_1A_RECOVERY_PERMISSIONS.md) | The recipient's write to `in2.v11` reported that the copy could not be confirmed and the temporary name might remain. | The test directory is gone. The [package test](../../desktop/src/book/package/tests.rs) removes its directory even on a returned error. No later byte comparison was possible. |
| [Native reading](REPAIR_01_A04_COMPLETION.md) | The initial issue write in [the reading fixture](../../desktop/src/book/reading/tests.rs) produced the same warning. | The 398,263-byte destination still had one link. Its temporary name was absent. Record read eight pages and 62 parts and reproduced the bytes in memory. The file was read only. There is no independent record of the intended bytes at the original check. |

Both original failures occurred in unfiltered parallel release suites under the shared Windows Temp folder. The reading fixture wrote directly in that folder and X14 used a subdirectory. Both failure logs are preserved. The earlier isolated repeats passed. The [confirmation function](../../desktop/src/book/recovery.rs) tests the temporary name before opening the restrictive destination handle, checking its identity and link count, replaying its bytes, finishing the folder and checking the backup name. The specific message in both logs means the metadata lookup found an entry at the temporary name. Those logs contain no file identity for that entry or record of which process, if any, held it. They cannot distinguish delayed cleanup from name reuse. No package defect, scanner attribution or failure frequency is established.

## Matched Windows checks

We rebuilt each historical case and compared it with the same workflow on the approved 06 source. The 07 changes are tests only. Each build used the same disposable test changes. The installer is unchanged in these configurations, so we expected the same results. These comparisons show no regression in the tested workflows. They have little power to detect changes elsewhere. We ran each workflow twice without an extra reader and twice with a reader held across confirmation, in a private temporary directory on the local fixed NTFS drive (see `volume.log` for the drive type, format and parent temporary location). These were single-threaded, exact-test invocations. A reader in the same process held the temporary file by name. These conditions differ from the full original runs. The reader opens the staging file after verification and before hard linking. The paired retry opens a reader at the same point and releases it before linking. The first target is in a private subdirectory called `held`. The retry uses the intended unused path with the same filename. The two paths have distinct file identities.

| Workflow and input | Without the reader | Held through confirmation | Fresh retry with early release |
|---|---|---|---|
| X14, permission checkpoint | 2 passed | 2 refused | 2 confirmed |
| X14, 06 source | 2 passed | 2 refused | 2 confirmed |
| Native reading, 01 review checkpoint | 2 passed | 2 refused | 2 confirmed |
| Native reading, 06 source | 2 passed | 2 refused | 2 confirmed |

Each row represents four runs. The four unforced exact-test passes per workflow provide no evidence about historical cause or frequency. These trials neither simulate nor rule out interference from another test or an external scanner. Each controlled run includes the refusal and a separate successful retry. These are real file operations with deliberately controlled timing. In every held case the warning matched the original. The editor retained its previous file association, dirty flags, saved pages, document and persisted parts. The original source bytes stayed unchanged where there was a source. The temporary handle and destination referred to the same file. The test compared their bytes with the intended issue. It did not compare the internal writer and storage objects directly. The successful retry matched the refused copy byte for byte within each run. The complete X14 and reading workflows then passed with the confirmed copy.

**Why link count is insufficient.** The first new test expected two links at refusal. It failed because Windows already reported one. A separate small timing experiment observed two names and two links before the writer closed. With a second reader still open after the writer closed, the temporary name remained visible to metadata lookup. A new open returned Windows error 5, while the existing handle and destination still yielded identical bytes. On closing the reader the temporary lookup returned error 2. All eight controlled workflow runs showed the same one-link observation at refusal. This reproduces one mechanism for the warning. It cannot identify the cause of the two historical events.

## Unfiltered checks in the shared Temp folder

We also ran the 522-test X14 reconstruction, the 533-test reading reconstruction and the 607-test 06 reconstruction once each in sequence. Each used the default parallel test runner and the shared Windows Temp folder with the controlled reader disabled. In this mode the disposable adapter calls the regular writer directly. Both workflows passed on each run. Only the four known R1.04 tests failed in each suite. Five tests per suite remained excluded. The current 610-test suite also ran with the normal unmodified routes. See `parallel.py`, `parallel.log`, `parallel-check.log` and `checked-suite.log`. The X14 child processes each emit a pass line for the same test. These lines represent one package workflow per suite.

These runs reproduce the shared location and general suite conditions. Concurrent process activity and operating system timing at the original failures are unknown. The passes cannot determine the original cause or how often the warning occurs.

## Regression coverage

The [three new tests](../../desktop/src/book/recovery/failures/confirmation.rs) cover the following parts of F06–08, R4.12 and R4.16.

- Hold a reader through confirmation on a new issue and on an edited issue. Verify refusal, cleanup after release, refusal of the occupied destination, then a separate fresh save and reload.
- Reuse the released temporary name for different bytes and a different identity before inspection. Confirmation refuses and leaves both files intact. This exercises the confirmation function directly.
- Exercise Save As and Save on Close on a new issue with unsaved typing and Redo. Both return the warning, the issue stays unassociated and the edit remains available. The Save As case alone checks that the old success notice clears. A fresh Save As followed by reload, Redo and Undo preserves the edits.

The scenarios use scripted dialog answers, real Windows file handles and test-only observation. They do not qualify other volumes, power-loss durability, every rescue or writer path, automatic retry or every UI route. The broader Windows matrix remains in 25. No repeated unsafe replacement, removal of another owner's file or false success was observed in these checks. Escalate any such observation on its affected path. No release approval.

## Reproduction and evidence

Evidence is in `C:/Users/John/Desktop/Projects/verity-rebuild-worktrees/repair-07`. The earlier logs are copied as `x14-original.log` and `reading-original.log`. See `later-observation.log`, `inspect.rs`, `inspect.log`, `timing.rs`, `timing.log`, `first.log` and `observed.log`. The original reading file was inspected without changing it. The first lint runs caught a comment layout and redundant closure, corrected before final verification.

- `prepare.py` checks the archived manifests and reconstructs disposable sources. The X14 version is the 800-input `repair-01-09-10/before.zip` matching the permission checkpoint. For reading, the earlier `candidate.zip` failed to compile because of an ambiguous type in an unrelated test. The 803-input `reviewed.zip` qualifies the type as `verity_door::Capture` and matches the 533-test inventory. The final 01 archive has an additional test. We reconstructed the source for the comparison. The original executables were unavailable.
- `overlay.py`, `probe.rs` and `run-probes.py` build and run the paired comparisons. The early launcher assumed the main checkout's binary suffix. The corrected launcher uses Cargo's reported executable. The successful X14 build is recorded in `candidate-overlay.log` and the later two in `overlay.log`. The three probe diffs are identical. The original fixtures and directory helper match across versions. The installer differs only by a test-only journal counter outside these default builds. The comparison code exists only in the evidence directory.
- `compare07.py` verifies the original logs, source differences, executable digests, individual outcomes and release test inventory. See `comparison.log`, `verified-final.log`, `commands.txt`, `final.diff`, `final.zip` and `manifest.txt`. All 827 starting inputs matched 06. The two changed paths are in the test-only recovery failure module. The final 828 inputs have modified-input SHA-256 `0a65ce238c318603ed6336671ebfab5d0544199fad81911348f088b8f6a41ec3` over `48e8271`.

The general release suite passed 601 tests and retained the same four R1.04 failures assigned to 11. All 607 earlier test names remain among the 610. The five excluded tests passed separately. The overlapping selections passed 269 release tests with journal faults, 197 development tests and 23 standalone rules. Both strict desktop Clippy checks, changed-file formatting, maps and the shipping build passed. The checked regression markers were absent from the shipping executable and its symbols. Windows noted access denied while finalizing some incremental caches. Builds completed.

One verification command initially redirected its output to the earlier 06 evidence directory. I restored the two affected logs to their original bytes using the pre-change check and the archived inventory and digest. All 41 entries match `checksums06.txt`. See `prior-integrity.log`. A separate PowerShell pass checked every file. Claude independently ran `sha256sum -c checksums06.txt` in the earlier directory and reported all 41 matching, including the two restored logs. See `independent-powershell.log` and `hashcheck.json`. The 07 checks then ran in the correct directory.

## Independent review

Claude approved the bounded investigation in `approval07.json` after checking the revisions to `corrected07.md`, including the differences between the controlled and historical conditions. The initial review is in `review07.json`. The volume evidence describes the drive containing the temporary directories. The independent checksum verification covers the 41 listed items only. The 06 comparison log was regenerated from retained evidence and matches its recorded digest. Claude reviewed supplied results without rerunning the application tests. The wider F06–08, R4.12 and R4.16 checks remain open.
