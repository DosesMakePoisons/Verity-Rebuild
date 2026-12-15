# Door M1 through M4 | Retained preview memory

M1 keeps the unchanged strings of a single project replacement in shared
storage. The next replacement can share the previous result when the
values agree. A different starting value always uses the supplied
earlier facts. Other shapes retain the original ordered Document writes.
Member commands and source identities remain intact.

M2 compares all three fields on both sides directly during a trial.
Selection still replays every chosen member against its own prefix.
Project replacements create no identities, so rebuilding the creation
map can skip them. Reading an expanded member cannot change equality.

M3 adds Member::visit_writes and Preview::visit_writes for one-pass
inspection in command order. Each project write can be released before
the next visitor call. Member::writes and Preview::writes still lend
stable references. Borrowing all project writes this way keeps their
expanded text for the lifetime of the preview. Retaining copies in a
visitor also consumes memory.

M4 checks all 32 subsets of five project edits against Document and
exercises a repeated title which can change meaning after selection.
The release probe holds the original and selected group during trial.

## Windows measurements

The wide case uses two 4,000-character fields with four-byte characters.
Each pair renames a docket and changes the language. At 2,048 pairs
there are 4,098 commands. The large trial requires a checkpoint and
does not publish. The preview-only run does no disk admission.
Medians of five fresh processes per mode on this machine, with the two
builds alternating, give the following peak working sets in MiB.

| 2,048 pairs | Reviewed R2I | M4 |
| --- | ---: | ---: |
| Preview | 137.7 | 7.2 |
| Preview plus trial | 141.1 | 10.3 |
| Offer, full selection and trial | 272.9 | 12.0 |
| New visitor reading every write | n/a | 7.2 |
| Borrowing every write | n/a | 137.6 |

The wide selection took 455 ms before and 275 ms after in this sample.
With short text, timings varied in both directions. In 15 paired runs
at 2,048 pairs the short selection took 25.0 ms before and 26.6 ms
after. At 4,096 pairs it took 48.2 ms before and 48.1 ms after. These
observations are local. The optimization targets repeated project text.
Commands, distinct strings and other writes still grow with group size.

## Reproduction

From the checkout root build the probe with the workspace toolchain.

~~~powershell
cargo build --release --locked --offline -p verity-door -p verity-document -p verity-record
rustc --edition 2024 -O experiments/door-memory/preview.rs --extern verity_document=target/release/libverity_document.rlib --extern verity_record=target/release/libverity_record.rlib --extern verity_door=target/release/libverity_door.rlib -L dependency=target/release/deps -o target/preview.exe
$env:PROBE='select'
target/preview.exe 2048
~~~

Use preview, trial, select, visit or borrow as PROBE. Leave TEXT unset
for the wide case or set it to Monday lunch menu for the short case.
Measure peak working set of each process externally. Elapsed time
starts after opening the fixture. For a prior build without visitors
omit the visit branch before compiling the probe against that build.
