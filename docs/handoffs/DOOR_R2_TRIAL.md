# R2F through R2I | Trial of a selected group

## R2F | Memory

A project write contains the title, author and language before and after.
During planning, unchanged strings share storage across project edits.
The preceding project change supplies the next one's earlier values.
Document remains the source of each change. There is no change to the
file format or to the public Document types.

Complete the commands and normalization first. A late refusal must name
its command and a group can still cancel. Count the empty envelope once
and each normalized item once, including the fixed-width list prefix in
the envelope. Stop retaining the expanded forms when a checkpoint is
due. Continue counting to distinguish a record that exceeds its own
limit. A save and a trial test both sides of the 65,536-byte
threshold using a one-byte change to a docket name.

To reproduce the stress case, build the probe against each revision
using the same source. Run each size in a fresh process. The probe
reports elapsed trial time. Measure peak working set for the process.

~~~powershell
cargo build --release --locked --offline -p verity-document -p verity-record
rustc --edition 2024 -Dwarnings -O experiments/record-r2/group.rs --extern verity_document=target/release/libverity_document.rlib --extern verity_record=target/release/libverity_record.rlib -L dependency=target/release/deps -o target/group-probe.exe
target/group-probe.exe 1024
~~~

The probe sets a 4,000-character title and author using four-byte text,
then alternates docket and language changes. Local Windows release
observations for Record alone, in MiB of peak process working set,
rounded to one decimal place, were as follows.

| Pairs | R2E | R2F | Decision |
| ---: | ---: | ---: | --- |
| 256 | 38.2 | 5.7 | Checkpoint due |
| 1,024 | 137.1 | 7.0 | Checkpoint due |
| 2,048 | 269.1 | 8.7 | Checkpoint due |
| 49,999 | Unmeasured | 48.2 | Record too large |

These are individual runs. Command storage and retained steps still grow
with the group. Door's retained preview, including its original writes,
is outside this measurement.

## R2G and R2H | Read-only trial

After selecting a proposal, finish the resulting group and call
Preview::trial_group at the reviewed path with the intended actor and
time. The trusted host retains all opening evidence. Record checks the
project, seal and full report. Its read-only observer lends each
successful command's raw writes and source identities to Door before
normalization. A no-op has two empty slices. A later command can still
fail. Door reports the first mismatching member by one-based position.

A consumed title maps to the project row. An empty decision stays empty.
An unsupported question or outside fingerprint stops the trial at that
input, even for an empty query result. The saved-menu cases exercise all
32 subsets. Sixteen satisfy the prerequisites, including the empty pick.
The selected effects must agree with independent Document execution.

## R2I | Confirmation boundary

The trial changes no file and grants no authority. The saved report can
change while the seal stays fixed. Even a no-op must refuse that opening.
A repeated append stays inspection-only. A host must still bind any
future confirmation to the exact selection, actor, time, sources and
reviewed state. Door exposes no operation to publish a proposal.
