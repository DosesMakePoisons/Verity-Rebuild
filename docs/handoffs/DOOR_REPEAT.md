# Door | Repeated grouped saves

## S1 | Reopen in a fresh process

The menu test writes record 3 using the real locked writer. A child
process opens a complete, clean chain through 3 with ceiling 9.
Before S2, the next grouped trial returned StartingFileRequired.
The first-save test rebuilt a new project from the current rows, then
required both the last seal and the entire file length to match record
2. A successful edit necessarily changes that evidence.

A physically joined unsupported operation still stops replay. Damage
can leave a usable prefix but requires the author's decision. A complete
opening alone cannot prove an ordinary starting file or rule out extra
parts between changes.

## S2 | Repeat through the existing grouped operation

On the first successfully replayed change, reconstruct the initial
seal and length while the original rows are available. Each applied
change must start at the previous end. Retain two counts, the end and
the bytes left until a checkpoint. A final gap, an unsupported record,
an incomplete replay, any finding or any asset history rules out this
route. The ordinary initial check remains in force for new files.
The narrower title-only operation still requires the starting file.

Both the read-only trial and the locked writer derive their evidence
from a fresh opening. The next change names the actual predecessor.
Each reachable boundary is checked for a timed snapshot. The on-disk
form and public interface are unchanged. Reading a changed file pays
one additional reconstruction of its original three rows. Admission
also sizes the current snapshot. No earlier document copies are kept.

## S3 | Reconcile an interrupted second save

Six short-write positions now run on each of two successive saves.
After a failed rollback the prior state must match the entire original
report. Reopen before considering another action. The tests retry only
after observing the original clean history, stop at a partial tail,
and reject a stale duplicate when the intended change is visible.
Visibility does not prove durability. No automatic retry was added.

## S4 | Checkpoint boundary only

Check 65,535, 65,536 and 65,537 cumulative bytes with one and two
changes. The first fits. The other two leave the file untouched.
Reopening with one byte left still refuses a small rename. Snp 4 uses
the larger of 65,536 and twice the framed snapshot size. Rec 8 still
checks the independent hard record limit. A valid extra asset part
between changes keeps the file readable but outside this writer.

Checkpoint publication, checkpoint replay and persistent Undo and Redo
remain open. The first two must preserve journal continuity before
any save at the threshold can be offered.

## S5 | Avoid work on declined groups

Defer sizing the current document on the repeated route until the
proposed change fits and passes replay. Cancellation, invalid commands
and checkpoint refusals skip that serialization. Verify the exact
ordered sources of the second change, including a page created by
the first group.

## S6 | Recheck the prior report

A failed rollback restores the original length but damages the header
in this test. The applied seal still agrees. Recovery must report an
unverified tail and preserve the new warning. Matching a length and
a seal alone cannot establish a clean prior opening.
