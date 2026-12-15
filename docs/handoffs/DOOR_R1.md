# R1 | Try one title edit at the reviewed opening

## R1A and R1B

Record's TitleBasis borrows an opening report and names its project.
TitleEdit still carries the expected sealed record. The read-only trial
opens the file afresh and discards its handle. The separate append
operation claims the existing writer lock, inspects that same handle and
keeps it through commit. Both call admit, then the same judge.

Before trying the command compare the expected sealed record, project
and entire report. Even an unchanged title refuses a stale review. A
new warning can change the answer without changing the applied seal.
The report is evidence about a checked opening, not a byte fingerprint
of an arbitrary file. No path, actor or grant is reserved.

Ready contains only the proposed writes. NothingToAdd and InspectionOnly
remain distinct, including a specific capability limit. A refusal carries
the normal RecordError and available opening evidence. Storage can still
fail after admission. A busy writer, failed flush or uncertain append
cannot be ruled out by a trial.

The original append_title interface keeps its seal-only contract for
existing callers. Use TitleBasis::append for a separately requested
write tied to a reviewed opening. It accepts the request again, never
a trial result. The host must ensure it submits the exact authorized
command, actor and metadata. A different request receives a fresh
judgment. This change adds no new wire encoding or journal operation.

## R1C

Finish a private group, then ask Preview::trial_title for a non-writing
check of one saved title command. Door passes through the reviewed
project, report and seal, the supplied actor and time, and the actual
title. A title answer explicitly consumed by the decision maps to the
project row. Equivalent repeated title sources collapse to one.
An empty decision stays empty. The current reader cannot replay a changed
title with that metadata. An unchanged title can still do nothing.

Other decision inputs cannot be faithfully encoded yet. The bridge
reports the first unsupported input by its one-based number. It never
drops an input, invents a broader dependency or extracts a title from
a larger group. A user may select just the title before finishing.
Door checks the exact writes against the private member and checks
that NothingToAdd agrees with an empty write list. InspectionOnly
makes no promise about the effects.

## R1D evidence

Run the focused tests from the candidate root.

~~~powershell
cargo test --locked --offline -p verity-record --lib title_trial
cargo test --locked --offline -p verity-door -p verity-out-cli
~~~

A 64-case comparison varies the title, actor, time, source, supplied
bytes and seal. It compares trial and original writer outcomes, exact
writes or refusal details and reports. Every trial must leave the file
untouched. A real save must match the frozen bytes. Expected totals are
one append, 16 unchanged, three inspection-only and 44 refusals.

Separate tests cover the other frozen title, a competing writer,
an intervening save, a newly damaged header with the same seal,
the original cause of a refusal and the current second-append limit.
A fresh selection from a larger proposal is also checked through Door.

## Next work

Door still exposes no publication operation. Before a broader save,
define authority and confirmation for the exact selected result. Record
still needs grouped encoding, source treatment for local creations,
repeated appends, size checks, checkpoints and reversal with spent
identities. Multi-member proposals remain private previews.
