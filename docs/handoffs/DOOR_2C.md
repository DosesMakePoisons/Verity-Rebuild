# Door 2C | When to return a summary

Keep the direct read, the batch and the cheap native questions. An outside
caller can already combine the questions. Keep that ability outside Door.
There is no evidence here for putting a language engine in the core.

## One task, five callers

Which candidate format is linked to the most pages? Return the format,
its count and its first page in author order. Prefer the first candidate
on ties, count repetitions once and return no winner if all are unused.
Even an empty selection checks the revision and replay. A refusal discards
the whole selection, including any earlier successful answers.

- Separate runs one CLI read per candidate, then the driver counts rows.
- Batch puts those same reads in one CLI invocation.
- Combined asks for all candidate formats in one CLI query. Each row
  identifies the format, so the driver can group them itself.
- Counts asks for all counts in one batch, then opens again to read just
  the winning format. A changed seal or different opening evidence
  invalidates the result. The comparison uses fixed files throughout.
- Local runs a small trusted Rust example. It pins one capture and asks
  for counts through borrowed questions. Only after those succeed does it
  ask for the winning format's rows. It keeps the first page and returns
  the answer with state, scope, replay and findings. No intermediate rows
  leave the process. It still builds the winner's full row list locally.

### Which error comes first?

Separate, batch, counts and local process candidates in request order.
They agree on the first refusal. Combined is a timing control for successful
inputs. It submits a single set, so Door checks missing identities before
wrong kinds and picks the lowest identity within each category.

On the shared book, [4, 99] gives wrong_kind for page 4 in the ordered
calls and no_such_thing for 99 in the set. With [99, 98], the ordered calls
report 99 and the set reports 98. All refuse without a winner. Keep requests
separate within a batch when the first failing input matters. A caller
that merges those requests would change the diagnostic.

The submitted groups and successful native calls determine the question
counts below. Trips are actual child processes, one file open each.
No network, model, plugin or language runtime ran inside Door. The example
is a trusted project reader. It is unsuitable for running untrusted code.

## Measured on Windows

Local release builds, warm files, one warm-up then 15 measured rounds per
size with rotating order. The largest book had 32,768 pages, two dockets
and eight candidates. All routes selected format 8, 4,098 pages, first
page 18. The small and middle books also chose 8, with 3 and 130 pages.

| Route | Trips | Questions | Stdout bytes | Wall ms | Middle 50% ms | Child CPU ms | Driver CPU ms | Child peak MiB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Separate | 8 | 8 | 479,532 | 570.25 | 565.85 to 576.57 | 510.42 | 48.96 | 44.55 |
| Batch | 1 | 8 | 477,810 | 92.03 | 90.64 to 95.41 | 78.12 | 15.62 | 44.52 |
| Combined | 1 | 1 | 476,788 | 80.93 | 79.96 to 81.35 | 67.71 | 10.42 | 44.50 |
| Counts | 2 | 9 | 57,888 | 150.78 | 149.35 to 152.88 | 130.21 | 12.50 | 44.53 |
| Local | 1 | 9 | 390 | 81.64 | 80.74 to 82.78 | 75.00 | 4.17 | 44.49 |

Wall time includes startup, open, replay, capture of stdout and driver
reduction. Wall time and peak working sets are medians. The middle half
runs from the fourth to the twelfth sorted time. CPU times are means
because Windows CPU accounting has coarse ticks. CPU is summed over
sequential children. Memory is the largest child peak per trial. It excludes
driver buffers and does not measure allocations. Stdout includes diagnostics.
Separate returns earlier rows to the driver even if a later read refuses.
Only successful workloads are timed.

| Pages | Candidates | Separate ms | Batch ms | Combined ms | Counts ms | Local ms | Combined / local bytes |
|---|---:|---:|---:|---:|---:|---:|---:|
| 5 | 3 | 34.80 | 11.58 | 11.52 | 23.05 | 11.86 | 442 / 381 |
| 1,024 | 8 | 106.06 | 13.84 | 13.31 | 26.63 | 13.81 | 13,545 / 387 |

The combined and local timings overlap on the largest book. Peak memory
barely moved. Use combined when the caller needs the rows. If it only needs
the winner, the local route avoids sending more than 99.9% of the bytes.
Counting locally still visits pages repeatedly. A future comparison should
test one native walk with per-format counters and the first page retained.
These results do not establish interactive latency, network savings in
milliseconds or a need for an index.

## Reproduction

From the workspace root on Windows with CPython 3.11 and the pinned Rust
toolchain, build both callers and check the small cases.

~~~powershell
cargo build --release --locked --offline -p verity-out-cli
cargo build --release --locked --offline -p verity-door --example most_used
python experiments/door-2c/compare.py
~~~

The driver checks 14 shared cases across all five routes, including a late invalid
identity, wrong kind, prefix, missing file, a recovered header and empty
answers. Six additional cases with multiple bad IDs check both refusal
rules. The driver refuses to mix openings when only the order changed or
when the state agrees but recovery evidence differs. CLI seals alone are
insufficient for general cross-file or cross-session identity.

To reproduce the large fixtures use a disposable clone of base eb13d95.
The fixture patch accesses Record's private clean-copy writer only in that
copy. It creates no new production saving operation. The following commands
use new paths. Run from the candidate root. Stop on any command failure.

~~~powershell
$lab = Join-Path $env:TEMP ([guid]::NewGuid().ToString('N'))
$env:DOOR_CASES = (New-Item -ItemType Directory -Path $lab).FullName
git clone --no-local . "$lab/source"
git -C "$lab/source" switch --detach eb13d95
git -C "$lab/source" apply (Resolve-Path experiments/door-2c/generate.patch).Path
cargo test --manifest-path "$lab/source/Cargo.toml" --release --locked --offline -p verity-record --lib door_program_files
python experiments/door-2c/compare.py $lab "$lab/results.csv" 15
~~~

The two larger cases verify both tie orders and the full eight-format
selection against fixed answers. Every timed route must agree with the
reference including the opening evidence, and input hashes must stay
unchanged. The CSV records one row per timed route and round.
