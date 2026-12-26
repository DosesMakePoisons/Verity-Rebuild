# Repair 24 · Which revision is the publisher seeing?

**Investigation of R4.13–15 only.** [Repair 4](../plans/REPAIR_4_SAVING_AND_RECOVERY.md) separates these checks from fixes and from the Windows installation investigation. No application, file format, consent rule or dependency changed. TD03 and TD06 retain Partial status. TD05 stays Open. The separate holds on resize recovery and table placement remain.

Imagine a title changed from *Atlas* to *New*. A file can contain three joined records and still show *Atlas* from record 2. An empty list of findings cannot establish that the latest edit was applied. For a partial view the publisher needs “Showing record 2. Record 3 could not be applied. Use a compatible reader before editing or publishing.” This is proposed wording.

## Identity, locking and recovery · R4.13

| Case and owner | Observed result | Limit or next step |
|---|---|---|
| 13a · [Record admission](../../crates/record/src/append.rs), [Door confirmation](../../crates/door/tests/cases/confirmation.rs) | The append locks before inspection and holds the handle through judgment. A trial only reads. Independently varying number, seal, project or report returned changed_elsewhere in both grouped trial and append. The last two retained the applied head. No attempted write or byte change. | Check the opening evidence again at confirmation. A successful trial reserves nothing. |
| 13a · ordinary title without a reviewed basis | At the same applied seal, adding a damaged byte kept an unchanged title as NothingToAdd with consent outstanding. A different title got word_needed. With a clean file the change reached record 3. Replacing just the project in a correctly resealed header conflicted with the records and gave not_a_save on opening and append. | A real coherent different project with the same sealed snapshot was unavailable. In a separately labelled synthetic checked state, varying only project returned StartingFileRequired on the plain route. With a basis it failed admission. TD03 remains open on broader binding. |
| 13b · [Title append](../../crates/record/tests/cases/title_append.rs) and [rollback](../../crates/record/tests/cases/append_recovery.rs) | The same-length replacement from Atlas to Amber refused the old seal. A competing process could not append under the original writer's lock. A short write with verified rollback preserved the original. Failed rollback triggered fresh inspection. Failed reinspection retained prior evidence. An unchanged title retained the damage warning. | Never label the prior state as freshly checked. No automatic retry follows a storage error. |
| 13c · grouped reviews through Door | Lunch, Dinner and Dessert reopened at records 3, 4 and 5. Raw predecessor bytes matched the prior sealed revision each time. Returned, joined and applied heads agreed. Verified ends and file lengths were 1,699, 2,062 and 2,427 bytes. Second confirmation of each stale review refused without writing. | TD07 applies to this grouped route. The [title-only trial](../../crates/door/tests/cases/trial.rs) still requires a starting file for another title. |
| 13d · [Fresh observations](../../crates/record/src/append_io.rs) | The [grouped recovery cases](../../crates/record/src/append/grouped/recovery.rs) distinguish a prior state, an applied attempt and an unverified tail. A failed finish and rollback leaving only actor registration joined 3 but applied 2. Record returned UnverifiedTail, an uncertainty warning and no consent request. The old basis refused a repeat. | An actor entry alone cannot establish that the title changed. These are injected faults on disposable files. |

For **PriorVisible**, reopen and require a fresh explicit request. For **AttemptVisible**, the new change is visible, durability remains uncertain and repeating the stale request refuses. For a torn **UnverifiedTail**, keep the file for inspection and respect the damage warning and consent requirement. On the title-append route, for **NotObserved** (open failed) or **InspectionFailed** (read failed), the diagnostic says “Fresh recovery failed. Showing the last checked state.” The write, failed rollback and failed check remain distinct. Retain the publisher's work and obtain fresh evidence before further writing. General Record exposes these outcomes to callers. A complete recovery interface was outside this check.

## Conflicting evidence · R4.14

The X0, X1 and X4 comparison used the same starting snapshot and one joined change, plus a clean control. The reserved value is an extension on the new project value. Only the prior title and extension varied.

| Change | Applied | Finding | Author's word | Further title change |
|---|---|---|---|---|
| Fits, no extension | 3 | None | No | Control for complete replay |
| Wrong prior title | 2 | does_not_fit | Yes | word_needed |
| Fits, extension populated | 2 | field_not_supported | No | Inspection only |
| Wrong prior title and extension | 2 | field_not_supported only | No | Inspection only |

All three incomplete files stayed byte-identical. **TD05 reproduced.** [Saved-field decoding](../../crates/record/src/changes/saved.rs) stops before ordinary replay can check the earlier title. John needs to decide whether a mismatch provable from known fields should also ask for his word. Keep unsupported history read-only under either ruling. Recheck these cases together with malformed fields and later damage before accepting a change.

## What reaches a reader · R4.15

- **Y1 and Y2.** Supplied input and actor registration each joined 3, applied 2 and stopped at byte 1,337 before record 3. Unsupported history alone had no finding, warning or consent request. Door's explicit prefix answer retained the stop, revision and title. Complete requests and decisions refused. A fully applied change showed New at 3.
- **Separate damage.** Adding one torn byte to each of the three fixtures produced a damage warning and consent request. The first two retained stop 3. The applied control still showed New at 3 with an unidentified next record at byte 1,708. Each damaged case refused complete use and retained its bytes.
- **TD06 reproduced in presentation.** [Door's inspection lines](../../crates/door/src/lines.rs) print the applied state and prefix label but omit the first unapplied number. The structured report retains it. The command-line reader refused all six incomplete examples before evaluating the requested format. For the two complete examples the same question reached the domain check and returned no_such_thing because format 8 was absent. Successful reads are covered in the CLI controls. Expose the stop at inspection and decide separately whether unsupported history alone deserves a Record warning. Verify both interfaces again, including the mixed title. No general proof or export interface consuming this partial view was established. Keep that use blocked until coverage and revision are verified.
- **Desktop comparison.** [Book recovery](../../desktop/src/book/recovery.rs) refused the torn primary, protected both original names and reopened the fresh copy. The [combined journal tests](../../desktop/src/book/regression/growth/release/retry.rs) exercise verified-prefix recovery separately. The desktop magazine reader has its own storage checks. Its result gives no authority to publish a partial general Record document.

## Reproduction and scope

Evidence is in `../verity-rebuild-worktrees/repair-24/` relative to the project. Start with `commands.txt`, `check.log`, `probes.diff`, `probes4.log`, `release-probes.log` and `inspection.log`. From the main tree, `run.py` checks the 22 archive and runs the original library controls. `probe.py 4` applies the disposable comparisons in the evidence folder only. `cases.py` repeats them in release and exercises the command-line reader. `gates.py` runs the desktop checks including separate timing tests. `verify-final.py` compares inputs, test names, binaries and the probe diff. Keep timing work isolated. Earlier probe iterations include an incomplete metadata control and a harness type error, both superseded.

The reviewed Repair 4 specification hash matched. The 882 source and build inputs matched the 22 archive over `48e8271`, modified-input SHA-256 `75213946a263c4f096449d1a55fdb555e75966f6bc6294c2de63209cf882ad3a`. There is no product diff. All test additions were confined to a disposable copy. No shipping Rust files required formatting.

Both development and release passed 114 Door and 259 Record tests and seven additional disposable probes. The CLI passed 10 tests. Desktop passed 471 development and 570 journal-enabled selections, 819 full release, five isolated and 23 standalone. The name sets matched the preceding archive. Strict lint, source maps, release features, shipping build, source and binary checks passed. The disposable probe marker was absent from the shipping executable and symbols.

## Independent review

Claude explicitly approved marking 24 Done as an investigation only, with no blockers. See `review24-request.txt`, `review24.json` and `digests.txt`. The review covered the proposed changes, probe diff, code and evidence. Claude relied on the verifier for the desktop counts. This grants no policy, defect closure or release approval.

The runs were on Windows. Unix behaviour remains untested. The actor-only state was deliberately planted by the rollback hook using the fixture. The test covers reconciliation and refusal of the old basis. It does not show that a normal writer leaves that file. Carry fresh review against the actor-only state to TD03. The additional probe printed the title and the existing Door controls asserted it. The inspection commands and file digests are in `inspection.log`. Some disposable checks overlapped ordinary desktop selections. The five separate checks ran in isolation.
