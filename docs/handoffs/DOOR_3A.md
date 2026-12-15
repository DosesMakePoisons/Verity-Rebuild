# Door 3A | Build and inspect a private draft

A trusted native caller starts an unsaved project with Draft::new or asks
a Capture for a draft at its exact revision with complete replay. Each
successful operation returns the next draft. An invalid change consumes
the draft and reports the member number and cause. The original capture
remains available. Dropping a draft discards it. No operation writes a file.

## What is private

- The working state identifies a draft and how many members changed it.
  Only a real change advances that state. The saved base never advances.
  The capture retains the opening report. A working state alone cannot
  supply that report or establish that a file is writable.
- Bind an existing row with original. Bind result N of earlier member L
  with made(L, N). Both numbers start at one. Count all attempted members
  that succeeded, including no-ops. Count only creations within a member,
  in Document write order. Importing a format creates two results.
- References keep a small shared token alive. Each draft has its own
  token, even on identical openings. An abandoned or sibling reference
  cannot name a row in a new draft. Numbers returned by resolve are local
  to native questions. Only bound items can be used as edit targets.
- Document still validates and allocates. The draft keeps the opening
  document and current document, sharing immutable rows. It queries the
  current document in author order. A saved PageLinks index could be
  stale on the first change, so the draft never consults it.

The native and written tests build Food and Drinks, add four pages,
share one format across three, move a page and check exact page positions,
membership order and count. The file construct.txt uses a test interpreter
with fixed project and size defaults. It defines no external protocol.
New CLI, plugin and AI entry points will need their own host checks.
No restricted docket view can turn itself into a trusted draft.

## Release measurement

The experiment opens shared.bin once per route. From that opening,
add N pages at the end of the first docket and link the new pages to
one existing format in one call. Times include getting the working copy,
creating and resolving the references, and applying the changes. They
exclude file opening, final queries and disposal of the finished document.
The two routes must return identical ordered users on every round. Door
also checks the count. Alternate which route goes first, discard two
warmups and take the median of ten runs. Local Windows sample in microseconds.

| Added pages | Direct Document | Door draft |
| ---: | ---: | ---: |
| 64 | 184 | 191 |
| 400 | 2,448 | 2,501 |
| 1,600 | 13,209 | 13,590 |
| 3,200 | 25,606 | 25,543 |
| 16,384 | 136,744 | 142,765 |

At the largest size the difference was 6.0 ms (4.4%). The small reversal
at 3,200 is within the variation expected between runs. This measures
one construction pattern. It says little about opening a large existing
project, front insertions, repeated relinking, index updates or saving.

From the repository root in PowerShell, run each step after the previous
one succeeds.

~~~powershell
cargo build --release --locked --offline -p verity-door -p verity-document -p verity-record -p verity-numbers
rustc --edition 2024 -Dwarnings -O experiments/door-3a/compare.rs --extern verity_door=target/release/libverity_door.rlib --extern verity_document=target/release/libverity_document.rlib --extern verity_record=target/release/libverity_record.rlib --extern verity_numbers=target/release/libverity_numbers.rlib -L dependency=target/release/deps -o target/draft-probe.exe
& .\target\draft-probe.exe
~~~

## Record R1 investigation

Record already makes a private, non-writing decision in append::judge.
The outer append path checks the expected seal under lock. Calling judge
alone would skip that check. A shared trial and save decision needs both
checks and the correct opening report. A matching applied seal can still
come with different recovery evidence.

The isolated probe enters that private function in a disposable clone of
7d742f0. Append experiments/door-3a/record_probe.rs to the end of the
clone's crates/record/src/append/tests.rs and run
`cargo test --locked --offline -p verity-record --lib draft_r1_probe -- --nocapture`
there. Require one passing test. Keep the production Record tree unchanged.

- A supported first title edit with a real project source reaches Append.
  An unchanged title reaches Nothing. Both omitting the source and adding
  supplied bytes reach MetadataOutsideReader. Never invent a source to fit.
- A second append on applied.bin reaches StartingFileRequired. A prefix
  reaches UnprovedHistory. The damaged fixture requires the owner's word.
- Document accepts a new docket. The current title encoder and snapshot
  size estimator both decline its writes. The writer also assumes the
  initial snapshot as predecessor. Enlarging Door alone cannot save this.
- Reversing that addition restores all prior rows, keeping the highest
  spent identity at 3 instead of 2. A new allocation gets 4. Replaying the
  original addition forward from the reversed state exactly recovers the
  edited document. The title-only whole-document equality check would
  reject this valid reversal. For creation, prove restored rows, the
  precise spent identity ceiling and an exact forward round trip.

## Next work

3B should retain ordered members and their inputs for one complete group,
preserve first-failure reporting and distinguish prior saved dependencies
from intra-group creations. 3A keeps only what is needed for preview.
Add selection and review of proposals separately so accepting a subset
can recheck references and dependencies.

R1 should share a checked, non-writing decision starting with supported
title edits. Keep unsupported groups preview-only. Before publishing,
reopen under the existing lock, recheck the project, revision and opening
conditions, and revalidate the actor, authority and actual inputs. A
trial never reserves a save. Group encoding, repeated saves, checkpoints
and durable undo require separate Record work.
