# Technical debt

## Document structural indexes

**Open · Debug before or during the benchmarking stage.** Recorded on December 12, 2026.
The four-page alpha keeps the current Document lookups. The experimental indexes remain outside the build.

### What to reproduce

The experiment added a page-owner tree and shared ordered maps for docket names and asset
fingerprints to Document at `5ebd904`. A lookup could reject a duplicate name or an invalid move
much sooner, but successful edits still checked the whole revision. With 4,000 extra dockets,
4,000 assets and 4,001 pages, opening the same snapshot went from 6.09 ms to 8.45 ms.

Keeping two revisions exposed a larger problem. Updating a shared map copied untouched keys.
The figures below count extra live heap bytes after one edit, with the earlier revision held.

| Edit | Untouched entries | Current | Experiment |
| --- | ---: | ---: | ---: |
| Rename one docket | 32,768 dockets | 9,151 | 2,486,590 |
| Add one asset | 32,768 assets | 3,976 | 2,568,672 |

### How to resolve it

1. Measure the page-owner tree separately. Compare successful moves in both early and late
   dockets, refused lookups, opening, title changes and retained revisions. Repeat at group
   sizes 4, 40, 400 and 4,000 with the same inputs and build settings.
2. Trace the full copies made by `Arc::make_mut` on the two ordered maps. Test sharing unchanged
   branches across revisions. Vary the number of untouched dockets and assets independently.
3. Check the [Gen 13 retention rule](briefs/DOCUMENT_BRIEF.md#L1424) and
   [T7 sharing cases](plans/DOCUMENT_TASKS.md). Compare exact refusals, findings, reads,
   writes, identity ceilings, forward and backward replay, failed edits and fresh reopen.
4. Record the measurements and decide which indexes, if any, earn their opening and memory
   cost on real editing workloads. Close this item with the decision and supporting evidence.

## Record fingerprint speed

**Open · Decide when opening a real project is timed (P5).** Recorded on December 12, 2026.
The four-page alpha keeps the current fingerprint. No fast path is in the build.

### What to reproduce

Record's own SHA-256 (`crates/record/src/digest.rs` at `4776dfe`) gives the right answers and is
slow. It was timed on an Intel Core Ultra 7 270K Plus, release build, best of seven runs, beside
a plain hand-written version, a hand-written fast path on the processor's SHA instructions, and
the `sha2` crate at version 0.10.9. All four agreed on every input tried.

| Test | Record | Plain | Fast path | `sha2` crate |
| --- | ---: | ---: | ---: | ---: |
| One 256 MB buffer, in MB/s | 143 | 413 | 3,676 | 4,597 |
| 1,000,000 chained records of 200 bytes, in ns each | 1,729 | 590 | 113 | 86 |
| 1,000,000 chained records of 1,000 bytes, in ns each | 7,211 | 2,484 | 320 | 250 |

Three further facts.

- `asset_fingerprints` works every asset byte twice: once for its 8,192-byte piece and once for
  the whole asset. Changing that would change what is saved, so it is outside this item.
- The fast path is safe code with no pointers and one unsafe call, made after the processor's
  instruction sets are checked. It reaches about three quarters of the crate's speed. That last
  quarter was measured and not chased: a pointer load was no faster, and reading sixteen bytes
  as one 128-bit number was slower.
- Why Record's version runs at a third of the plain one's speed has not been traced. The likely
  cause, untested, is that `compress` moves all sixteen schedule words on each of its 64 rounds.

The timing program is not in this repository, because it uses the `sha2` crate to prove against.
It was written in a Claude session on December 12, 2026, as `sha256-fast-path`, and is the
owner's to keep.

### How to resolve it

No answer here changes a saved file or a seal: SHA-256 gives the same 256 bits however it is
worked. So the alpha can keep the current code.

1. Time the opening of a real project, as P5 asks: the checking of seals on a long journal, and
   the fingerprinting of large assets. Stop here if neither shows.
2. Done on December 12, 2026: `compress` now works the message schedule sixteen words at a
   time, with no index, under the workspace lints. It measured about 340 MB/s on the same
   machine, the plain version's speed. The figures in the table are from before that change.
3. Decide between three ways to the rest of the speed, each of which needs the owner's ruling:
   the `sha2` crate as pinned outside code in Record (H14), with Record's own code kept as the
   check it must agree with; a fast path of Verity's own, in a crate of its own, with its one
   unsafe call (H6); or neither.
4. If a fast path of Verity's own is ruled in: write the path for ARM processors, which could
   not be written or tested on an Intel machine; force the plain path in the gate, so both are
   tested on every machine; plant faults in the fast path; and look again at the last quarter of
   the speed.
5. Check records and assets on spare cores (P1, P4). Each record's seal can be checked alone,
   because the seal before it is already in the file.
6. Close this item with the measurements and the ruling.

## Record writer interface and evidence

**Open. Review before general journal editing.** Owner decision on December 13, 2026.

The alpha requires the expected sealed revision on every title edit. Compare it with the
last applied revision under the same lock as the write. A mismatch gives `changed_elsewhere`.
The unchanged result retains the checked state. An uncertain save needs a typed distinction
between a fresh observation and the last state known before the attempt.

Before lifting the first-save restriction, review these choices with Door. Decide whether
the session should hold the revision instead of each command, which additional file changes
must invalidate an edit even when the applied seal matches, and how to present a failed
reinspection without showing stale evidence as current. Keep the same-size replacement,
unchanged damaged file, competing writer, failed rollback and failed reinspection cases.
Revisit the title-only snapshot size calculation before adding other kinds of writes.

## Record opening limits

**Open. Revisit before sharing documents across versions.** Owner decision on December 13, 2026.

The alpha returns `reader_limit` before reading a metadata body over 64 MiB, decoding more
than 1,000,000 items in one body, or reading candidate metadata beyond eight times the file
length plus 16 MiB across both scans. Asset payloads are outside these limits. The refusal
does not establish damage. Measure large real publications and peak resident memory before
changing these provisional ceilings. Review the limit sentence and detail names with Door.

## Record misfit hidden by a reserved field

**Open. Settle before consent or repair.** Record review 350236a, finding 1, December 13, 2026.

Give a joined title change the wrong earlier title. Alone it gives `does_not_fit` and
`word_needed()` is true. Populate a reserved project field as well and the reader reports
only `field_not_supported`. It still shows record 2 and refuses to append, but no longer
asks for the author's word. In `changes/saved.rs`, decoding stops before Document can
check the earlier value.

Decide which finding takes precedence when the modeled fields already prove a misfit.
Keep the review's X0, X1 and X4 cases together. Check the misfit alone, both conditions
and a fitting change with the reserved field. Verify the finding, the need for the author's
word, the last applied state and unchanged bytes. Unsupported history must stay read-only.

## Record can show an earlier state without a warning

**Open. Address before Door displays a file.** Record review 350236a, finding 2, December 13, 2026.

A sound change with a supplied input or a new actor on the roll can join as record 3
while the displayed document remains at record 2. The findings can be empty and the
warning absent. Neither tells Door that it has reached the last saved state.

Door must check coverage, `Inspection::unsupported` and `Report::first_unapplied` and
show where application stopped. Decide whether Record also supplies a warning. Test
both examples (Y1 and Y2) beside a fully applied change and a file with separate damage.
Show which revision the author is seeing. Unsupported history alone requires no consent.

## Record number and predecessor after the first title save

**Open. Block any second append until resolved.** Record review 350236a, finding 4, December 13, 2026.

The public writer admits only an ordinary first save. Behind that check, `append_wire.rs`
writes number 3 and the starting snapshot's seal. `append_io.rs` also reports number 3.
Bypassing the check in a private test gave `Accepted` for another record 3. Reopening
reported `record_out_of_turn` and ignored the second title.

Derive the next number and predecessor once from the checked revision under lock.
Use that decision for the saved bytes and the returned head. Keep the public refusal
and byte-preservation test until the writer can extend history. Then accept two changes
in sequence and reopen after each. The joined and applied heads must match the returned
head, the intended titles must appear and the clean control must have no findings.

## Record folder flush after Windows publication

**Open. Resolve Wri 3 step 5 before Door writes.** Record review 350236a, finding 5, December 13, 2026.

On Windows, `Cleanup::confirm` checks the temporary name after linking the destination.
It skips the parent folder flush. On the tested Windows 11 NTFS volume an ordinary user
could flush a directory handle opened with write access. The read-only control failed
with access denied. This establishes availability on that volume only. Survival after
power loss remains untested.

Decide whether to attempt the flush or amend Wri 3 for Windows. If attempted, test that
it follows the link and precedes success. Inject failure through the disk interface and
retain the failed step and fresh inspection under Wri 6. A readable target cannot prove
durability. Keep a lingering temporary name separate from a failed folder flush.

## Record temporary name still being deleted

**Open. Reexamine before Door saves on Windows.** Owner decision on December 15, 2026.

Another program holding the temporary file could make a verified save report `write_outcome_unknown`.
"Access denied" on that name now means the name may remain. The target is still verified in full before
success. A missing folder no longer counts as proof that the name is gone, because the save may have moved
with it. Reexamine with the simulated scanner, with the machine's real virus scanner running, and
together with the folder flush (Wri 3 step 5). Expect no uncertain report for a verified save. A second,
rarer race can refuse a save before anything is written. It is true but unhelpful, and is not fixed.

## Record save cost

**Open · Brief before a document is long enough for saving to be felt.** Recorded on December 19, 2026.

Every save that writes re-reads and re-hashes the whole file and its backup, syncs to disk twice
and, on Windows, starts `fsutil.exe` up to three times to count hard links. Read from the code on
December 19, a save costs about 95 ms on a file of a few kilobytes, and the re-reading grows with
the file. The split between starting processes, syncing and virus scanning has not been measured.

The cost showed first in the tests. Several Record tests make many saves and sat near the
three-second limit, so they failed the gate whenever the machine was busy. The owner raised that
limit to six seconds on December 19, 2026. One test was also cut from eight editions to two.
The higher limit hides slowness that is real.

Decide whether the hard-link count can be checked once for each writer, or through a Windows file
call, and whether a save can verify only what changed since the last verified save. Both change
the save-safety design, so both need a brief and a ruling first.
