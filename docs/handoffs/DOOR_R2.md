# R2 | One group on an ordinary first save

## R2A and R2B

Record takes Document commands in caller order. Each sees the private
result of the preceding command. A refusal names its one-based command,
counting unchanged commands too. Nothing is published on a refusal.

Join consecutive replacements of the same row and touching splices of
the same list. Retry the preceding run after a join. If every touched
row finishes as it started, the group spends no numbers. In a surviving
group a row made and removed still consumes its identity.

Check explicit source names against the opening or closing document.
Keep sources that can be named across both boundaries. A local creation
can supply a later command without becoming an external input.

## R2C and R2D

EditBasis::trial_group and EditBasis::append_group take GroupEdit.
The trial reserves nothing. The append obtains the writer lock and checks
the opening again, including project, report and expected seal. The host
owns authorization of the precise commands, actor, time and sources.
A trial result is never an instruction to write.

Use the existing journal and row grammar. Before writing, read the
candidate change back through History and compare the ordered writes
and resulting Document. Reverse to the original rows with the highest
allocated identity retained, then replay forward. Check the change and
snapshot sizes. The title entry points remain available.

This covers the first append to the ordinary starting file. Further
appends, asset registration and changes requiring a checkpoint stay
inspection-only. GroupEdit has no field for arbitrary supplied bytes.
No persistent undo or redo operation is added.

## R2E and evidence

Run cargo test --locked --offline -p verity-record --lib grouped.
Cases include small splice pairs in both directions, the existing title
encoding, a twelve-command menu saved in one change, stale admission,
cancellation, late refusal and six interrupted writes. Each interrupted
append must leave the opening bytes and report intact. The successful
retry must match the uninterrupted file.

## Next work

Bridge a selected Door proposal to a read-only grouped trial. Compare
its precise effects with the reviewed result, preserve command identity
and reject any decision input that cannot yet be represented. Resolve
authorization and confirmation before adding a publication operation
to Door. Exercise repeated appends and checkpoint boundaries separately.
