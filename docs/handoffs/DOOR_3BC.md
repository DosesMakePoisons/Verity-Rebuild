# Door 3B and 3C | Record private groups and review a selection

## 3B

Choose Draft for a disposable build. Choose Group to retain commands,
ordered writes and explicit Document reads. Both use the same private
Draft and Document operation. Group pays for recording the commands and
keeping the effects. A saved group opens from a Decision at the complete
revision and retains that capture's report. A new one records its defaults.

A member's reads distinguish rows present at opening from local creations.
An opening row may have changed in the group. These are the non-written
source identities returned by Document. Host decisions and external inputs
are separate. Browsing still adds nothing. A host must declare dependencies
from intermediate decisions when offering choices.

Group::finish ends mutation and returns a Preview. Member order includes
no-ops. The state counts only actual changes. Creations, removals and
edits remain in Document write order even if one undoes another. A late
refusal consumes all private work. Record owns the final cancellation
judgment, including an item created and deleted again.

The private vocabulary covers Document's edits except AddAsset. A caller
cannot register a fingerprint as proof that Record verified the payload.
ImportFormat can reference an existing asset. No file is written.

## 3C

Partition a Preview into contiguous whole choices. Through is the inclusive
one-based end. Requires lists earlier choice numbers for decisions that
cannot be inferred from command targets. Labels are display data. The
host owns the association with recognized regions and confidence scores.

Give Proposal::select one yes or no per choice. For saved work, supply
a current capture. All outside inputs must be present in the same order
with matching fingerprints, including inputs for skipped suggestions.
These are group-wide dependencies. The saved revision, complete replay
and opening report must also agree. No path is reopened implicitly.

Selection starts afresh. Rebind every local creation by its producing
member and result position. Skipping a producer cannot silently target
a different row that happens to receive the old number. Check the new
Document result for each selected command. A full selection must reproduce
every member. On failure the original proposal remains available for retry.

Inspect the returned group's effects and working reads before confirming.
A subset may change absolute positions or turn a no-op into an edit. The
host should declare prerequisites for contextual decisions. Selection
alone confers no authority and gives no guarantee of publication.

The menu test uses headings, pages, shared borders and a title to represent
five suggestions. All 32 subsets are checked independently. Sixteen are
valid and sixteen omit a referenced item or required section. Separate
tests cover an identity collision, a two-result import, a changed header
with the same sealed revision, a new photo, and a late position failure.
There is no OCR engine, dish or price schema, or external edit protocol.

## Measurement

Use the same release commands as DOOR_3A.md. The experiment now also
records a group and independently times reconstruction of the single
selected choice. Each route must give the same count and ordered users.
Ten timed runs after two warmups on shared.bin gave these local medians
in microseconds.

| Added pages | Document | Draft | Group | Additional full selection |
| ---: | ---: | ---: | ---: | ---: |
| 64 | 188 | 199 | 214 | 220 |
| 400 | 2,363 | 2,492 | 2,535 | 2,652 |
| 1,600 | 11,230 | 11,827 | 11,455 | 12,082 |
| 3,200 | 24,709 | 25,857 | 26,408 | 26,921 |
| 16,384 | 140,902 | 139,490 | 142,617 | 148,097 |

Reconstruction costs another pass over selected edits. The original
proposal and the fresh group coexist. Measure retained memory and
interactive workloads before choosing a caching strategy. The experiment
excludes disk, OCR, layout, formatting of results and publication.

## Next boundary

R1 needs a shared Record judgment before calling any preview a trial.
Keep checking the current base and all inputs again on acceptance. The host
still owns authority, actor and file handling. No role, grant, undo step,
record or save is implied by these private results.
