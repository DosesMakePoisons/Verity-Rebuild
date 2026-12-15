# Record at slice 4F: independent design audit

**2026-12-12. For John.** Written by Fable from the packet `Record-Fable-Audit.zip` alone,
following `Record-Fable-Audit.md`. Nothing was built, run, edited or committed. Every claim
below was checked by reading unless it is marked **not run**. Paths are relative to the
packet. Line numbers are those of the packet's copies.

## 1. Verdict

**Ready to build on after specific small fixes. No structural work is needed in the reader.**

The reader is now one design that a newcomer can follow: find parts, decide the chain,
apply joined records, write the report. Each of the four marks a caller sees
(`verified_end`, `last_joined`, `state_at`, `first_unapplied`) has exactly one place that
moves it. I tried to break that and could not (section 7).

**Finishing private names, tests and explanations alone will not close the gap.** Those
three slices do not touch four things:

1. Nobody owns the rule "a word is owed". `findings.is_empty()` stands in for it in three
   places, and it gives the wrong refusal for a missing picture (finding 1).
2. A refusal's name leaves Record as loose text. The compiler checks the list inside
   Record and not for the door (finding 2).
3. `open_document` now tells a caller that "part of this file is damaged" when there is no
   file (finding 3). This came in with the one error type.
4. Several rules are still written more than once (finding 5).

Items 1 and 2 should be settled before the door binds to them. Each is small.

**Does Record belong beside Document and Numbers?** Beside Document, after those fixes and
the three planned slices: yes. Not beside Numbers, and it should not be held to that.
Numbers can make every wrong value impossible. Record has to describe files that are
partly wrong.

**The strongest evidence against my own verdict:**

- The writing side is a one-record trial. It adds record 3 to an untouched first save and
  nothing else (`current/record/src/append_io.rs:254`, `append_wire.rs:60`,
  `append.rs:34-64`), and its public names are about titles. The door cannot be built on
  it without another round. I count that as approved alpha scope and not as a flaw of
  structure, but a reader could fairly call it "still needs structural work".
- Record did not get smaller. Source outside tests went from 4,495 lines and 195 functions
  to 5,095 and 230. It is twice the size of either peer and still carries 10 lint
  exceptions where both peers carry none.
- 139 of 230 functions still have no comment, and 13 used-by lines name a type that no
  longer exists (finding 9). A newcomer cannot yet read every file once, top to bottom.

## 2. First reading, before any comparison

Kept as the brief asked. I started at `lib.rs` and followed `open_file`.

- **What the names told me correctly:** `open_file`, `Inspection`, `chain`, `parts`,
  `Replay`, `RecordRefusal`, `Disk`, `rollback`, `Temporary`.
- **Where I had to go back:**
  - `scan` returns `Ok(None)` to mean "start again" (`inspect.rs:187-189`). The reason is
    in another file (`inspect/versions.rs:56-61`).
  - `Joined` is built before the chain has decided whether the record joins
    (`inspect.rs:132-140`).
  - `inspect/recovery.rs` builds every report, not only a recovery.
  - `project.rs` means "to project rows", beside `Inspection.project`, which is the
    project's identity. `project::project` is a real path (`project.rs:341`).
  - `Record`, the type for every kind of record, lives in `snapshot.rs`.
  - `Replay::finish` hands back four things by position (`inspect/state.rs:74-76`).
  - `state.rs` sets three fields of `journal::Progress` from outside it
    (`state.rs:52-56`).
- **Who owns what, as I first wrote it down:** framing, `wire` and `parts`; the project
  and the version, `versions::Source`; turn and join, `chain`; applying, `Replay`, then
  `Progress`, then `History`, then Document; the report, `Evidence`. This held up.

## 3. Comparison

"Repairs" marks what the early repairs (`6620ec9`) did, apart from the slices.

| | Original Record | Current Record | Document | Numbers |
|---|---|---|---|---|
| **One owner per decision** | Poor. Three public readers over one walker of 15 fields, switched by `journal.is_some()` and `changes.is_some()` (`original/…/inspect.rs:65-81`). They disagreed on the same bytes. | Good in the reader: one opening, four stages. Still duplicated: the table of lists (4 places), the limits on what is given (3), the project's own values (2). | Good. One `check`, one `replay`. A second kind table lives in `validation.rs:105-111`. | Excellent. Each rule is one function. |
| **Ease of reading** | Hard. `Walk::apply` decides turn, join, state and report at once. | Mixed. `chain.rs` is a model. `Evidence` and `scan` need three hidden cursors held in the head. | Good. | Excellent. |
| **Economy** | Fault points and probes in the working path; text names. | `Disk`, `Chain`, `RecordRefusal`, `ThingKind` earn their place. `Projection`, `Issue` as a tuple and `CheckedState` beside `Inspection` move cost about. 5,095 lines. | 2,287 lines. | 2,592 lines. |
| **Making valid values** | Numbers for kinds (`1 \| 2`). | Kinds are types. A record's content is checked and then left as raw fields (finding 6). | `Identity::new`, `IdentityCounter::from_saved`, `Document::open`. | `Ratio::new`; private fields. |
| **Words for failure** | Seven types; loose text; a misspelt name became `working_fault`. | One type, one checked list inside. Outside, the name is text again, and the error is a struct of four optional parts. | An enum with data. | An enum, no data. |
| **Reading order and comments** | 15 of 195 functions explained. Used-by lists true. | 91 of 230. 13 used-by lines false. Public items often last in the file. | 25 of 102. Public items explained, private mostly not: no model here. | 120 of 122, with the order of refusals stated. |
| **Tests** | Two programs, a feature flag, per-thread faults. | One program, disk handed in. File names still tell the build's history (`post_coverage`, `review_cases`, `deep_cases`). Atlas is kept three times. | Seven files by subject. | Tables of named cases, each citing its rule. |
| **Cost of the next change** | High. | Reader: moderate. Writer: high (section 5). | Low. | Low. |
| **Lint exceptions in `src`** | 17 by the proposal's count | 10 outside tests | 0 | 0 |

- **Improved by the slices:** one opening; the stages; the checked list of names; kinds as
  types; the disk handed in; no test code in a normal build.
- **Improved by the repairs, not the slices:** a temporary file that cannot be confused
  with another's (`write/staging.rs`), and a marker search that matches all eight bytes.
- **Regressed:** size; the truth of used-by lists; `open_document`'s name and sentence
  (finding 3); `last_change`, which was accurate on the old title reader and is misleading
  on the one reader (finding 10); `leftover_beside`, which is gone (finding 10).
- **Still hard:** placing findings (`inspect/recovery.rs`); telling from an opening
  whether the file may be edited (finding 4).

## 4. Four traces

### 4.1 What survived a damaged file?

*To teach:* the parts stage only finds bytes framed as a part. The chain alone says
whether a record is in turn and joins. Replay sees joined records only. The report stage
alone moves the four marks.

- **The gap.** `parts::next` finds no part and skips to the next marker
  (`inspect/parts.rs:44-57`). `Evidence::run` reports the bytes
  (`inspect/recovery.rs:126-142`). `verified_end` stops there for good, because
  `verified` moves only when a part begins where it ended (`recovery.rs:100-104`).
- **The sound record that cannot join.** `chain::link` returns a break
  (`inspect/chain.rs:25-30`). `Chain::advance` still makes it the predecessor
  (`chain.rs:49`), as Opn 5 says. Replay is not called (`inspect.rs:141-145`). The report
  gets a finding of no bytes and the first stop (`recovery.rs:84-86`, `164-171`).
- **The later valid candidate.** If it joins the broken record it is `BeyondBreak`: it is
  checked, and it moves nothing (`chain.rs:52`; `recovery.rs:87`). If its number is not
  higher it is out of turn and is left out (`chain.rs:22-24`; `recovery.rs:80-83`).
- **What the caller sees:** the document as of `state_at`, `Coverage::Prefix`, and the
  stop.
- **Test:** `cases::chain::an_edit_joined_only_to_a_skipped_seal_is_a_break`
  (`tests/cases/chain.rs:72`) and
  `open_scan::a_gap_before_a_break_does_not_hide_the_break` (`tests/cases/open_scan.rs:326`).
- **Against the original:** there a gap set `chain_broken` and stopped replay
  (`original/…/inspect/recovery.rs:13-30`), and `inspect_first_file` never applied record
  3 while the other two readers did.

### 4.2 Who decides whether a change is legal?

*To teach:* three owners, in this order.

1. **The saved grammar** (`grammar.rs:139-160`) decides only whether bytes are a record.
   A failure is an unsound run.
2. **What Record must remember** (`changes.rs:13-17`): the counter, each identity's kind,
   each asset's fingerprint. Document cannot know these, since they concern things that
   are gone.
3. **What Document can establish** (`Document::replay`): that earlier values fit, and that
   the result is whole.

**Which problem wins.** Take an own-values write whose values suit a page, aimed at the
project. The grammar passes it, because some kind fits both sides
(`project.rs:315-332`). The decoder knows the owner is a project and fails the write
(`changes/saved.rs:33-38`). That failure is set aside and the loop goes on
(`saved.rs:168-171`), so a broken rule in any write can still be named first
(`saved.rs:172-181`). Only then is the misfit reported, as `does_not_fit` on the owner
(`saved.rs:182-184`, `103-111`). So: rules, then misfit of kind, then an unsupported
field, then Document's own fit. This is rulings 3 and 4.

**Repeated checks.**

- `has_row_shape` runs `project::row` when the bytes are judged (`project.rs:263-265`),
  and the decoder runs it again (`saved.rs:80`, `85`). It is one function, so the two
  cannot drift.
- `has_own_pair` and `saved_own` look alike and prove different things: "some kind fits"
  against "the owner's kind fits". Both are needed.
- The limits on what is given, and the table of lists, are true repeats (finding 5).

**Test:** `post_coverage::a_wrong_kind_is_a_joined_misfit_unless_a_rule_already_failed`
(`tests/cases/post_coverage.rs:353`).

### 4.3 What may the author believe after an interrupted save?

*To teach:* Record says "refused" only when it has proved the file is as it was.
Otherwise it reads the file afresh and reports what is there, as `write_outcome_unknown`.

- **First publication, link uncertain** (`write.rs:241-258`). A target proved absent leads
  to confirmed cleanup and `disk_refused`. Anything else leads to a fresh opening through
  the same disk, compared with the intended save (`write.rs:158-164`). The answer is
  always `write_outcome_unknown`, with the report.
- **A locked append whose finish fails** (`append_io.rs:280-292`).
  - *The guard for a tail that is not ours* is in `rollback`: the file must be exactly as
    long as the start plus the bytes the disk acknowledged, and those bytes must be the
    ones written, before anything is cut (`append_io.rs:98-113`).
  - *The fresh read* is `rebuild` (`172-195`). It first proves the path still names the
    same file (`117-158`) and then that the project and starting snapshot are unchanged
    (`188-193`).
  - *If recovery fails too,* the error keeps the earlier checked state, the attempted
    head and extent, and every storage error in order (`197-238`).
- **Tests:** `storage_faults::an_unreadable_target_cannot_prove_rollback`
  (`tests/cases/storage_faults.rs:210`);
  `title_append::failed_finish_preserves_actual_candidate_and_warning_if_truncate_fails`
  (`tests/cases/title_append.rs:219`);
  `append_io::tests::rollback_preserves_an_unowned_tail_even_when_its_length_matches`
  (`src/append_io/tests.rs:147`).
- **Missing case:** the whole part is written, finish fails once, and rollback succeeds.
  Expected `disk_refused`, the earlier bytes, and one error named `finish`. No stand-in
  fails finish only once.
- **What a stand-in disk cannot do:** a crash between steps; a disk that says it finished
  and did not (Wri 5); and any call that goes round the trait. Those are `metadata`,
  `seek` and `read_exact` in `rollback` (`append_io.rs:98-105`), `seek` in `commit`
  (`276`), `metadata` in `inspect_handle` (`inspect.rs:215`), the asset seek
  (`inspect/assets.rs:64-66`) and the staging lock (`write.rs:225`).

### 4.4 What must an ordinary caller learn?

- **To create:** `create_new` with six plain inputs. It hands back `Created`.
- **To open:** `open_file`. It hands back `Inspection`, which holds the file.
- **To read an original:** `Inspection::asset_bytes`. The whole body is checked first,
  then each 8,192 bytes again as they are handed out (`asset_stream.rs:32-51`).
- **To add a title:** `append_title(path, TitleEdit)`. It takes a path and opens the file
  again under the lock, so an old `Inspection` cannot mislead it. The cost is a whole
  scan for each change.
- **To handle a refusal:** `RecordError`, by comparing `refusal.name` with text.

**Where a caller can go wrong.** An opening answers three separate questions in six
public fields, and no one field says "you may edit".

| The file | `coverage` | `findings` | `warning` | `verified_end` |
|---|---|---|---|---|
| Clean | Current | none | none | the end |
| One bit wrong in the header | Current | 1 | yes | 0 |
| A picture's part missing | Current | 1 | **none** | the end |
| A sound record the reader cannot apply | Prefix | **none** | **none** | the end |
| A gap, then a record that joins | Current | 1 | yes | before the gap |

`verified_end` also covers asset bodies and unknown parts that nobody has checked
(`parts.rs:36-38`). That is right by Fil 4, and the name does not say it.

**What the types allow.** `RecordError` can hold an attempt with no state, or storage
errors beside `file_exists` (`types.rs:268-284`). `coverage` is worked out from
`first_unapplied` and both are public (`inspect.rs:94-98`). Only Record's own makers keep
these in step. Nothing outside needs to build one, so the risk is to the reader's
understanding, not to data.

**Tests:** `cases::create_matches_every_byte_and_preserves_other_names`
(`tests/cases.rs:171`);
`journal_admission::append_diagnostics_preserve_the_requested_actor_and_damage_priority`
(`tests/cases/journal_admission.rs:271`).

### 4.5 The design most worth keeping, and one before and after

`inspect/chain.rs` is 57 lines and reads as Opn 5 does. Before, in
`original/record/src/inspect.rs:131-174`, one method of the walker did four jobs:

```rust
if record.number <= previous_number {
    self.chain_broken = true;
    self.problem(extent, record.number, ("record_out_of_turn", Cause::None));
    return;
}
// ...then join, state, report and last_joined, all through shared flags
```

After, in `current/record/src/inspect/chain.rs:16-32`, the decision is a function of
three plain values, and the report is someone else's job:

```rust
if record.number <= number {
    return None;
}
if record.number != number.saturating_add(1) {
    return Some(Link::Break(RecordRefusal::RecordMissing));
}
if previous.map(|p| p.seal).or(header) != Some(record.previous) {
    return Some(Link::Break(RecordRefusal::DoesNotJoin));
}
Some(Link::Joined)
```

Also worth keeping: the tail check in `rollback`; `append::ordinary`, which proves a first
save by making it again and comparing the seal and the length (`append.rs:56-63`); and
`Disk`, whose default methods let a test fail one step and leave the rest real.

- **Clearest passage:** `chain::link`.
- **Hardest passage:** `Evidence::part` and `Evidence::record`
  (`inspect/recovery.rs:47-99`). Three private cursors (`previous`, `numbered_findings`,
  `tail`) mean different things at different lines, and the order of calls inside `part`
  is the rule.

## 5. Ranked findings

Kinds: **defect** (wrong against a rule), **cost** (design), **taste**.

**1. Nobody owns "a word is owed"; a missing picture is refused as damage.** *Defect,
small today. Not run.*
- *Input:* `tests/native_file/fixtures/copy-missing.bin`, then `append_title` with a new
  title and actor 1.
- *Expected:* no word is owed (Ast 2: "no word is owed and nothing is written"; Opn 8:
  missing assets "are informational"; Dmg 5 row 2). In this alpha that means
  `InspectionOnly { StartingFileRequired }`.
- *Predicted:* `Err`, `word_needed`.
- *Evidence:* the opening adds the finding (`inspect.rs:116-118`; `inspect/assets.rs:80-103`).
  `boundary` steps aside when findings are not empty (`append.rs:75`). `judge` then
  refuses (`append.rs:189-191`). The same test, `findings.is_empty()`, is used a third
  time in `write.rs:160`.
- *Consequence:* the door will copy the same test, and it is wrong for one finding now and
  for every acknowledged finding once marks exist.
- *Other reading:* until marks are built, treating every finding as damage is the careful
  choice.
- *Remedy:* one function on `Report` that says whether a word is owed, used in all three
  places and offered to the door. It changes one answer, so it needs your ruling.
- *Settles it:* one case on `copy-missing.bin`.

**2. A refusal's name is text once it leaves Record.** *Cost; a public interface
decision.*
- *Evidence:* `FileRefusal::record` turns the checked name into two strings
  (`types.rs:256-263`). Every test then compares text
  (`tests/cases/storage_faults.rs:83`, and about 60 more). Document and Numbers hand out
  an enum.
- *Consequence:* the door will branch on `"word_needed"` and `"open_elsewhere"`. A
  misspelling compiles, and the standard's "honest matches" lint cannot help. Ruling 7 is
  met inside Record only.
- *Other reading:* Gen 3 has Record carry Document's refusals under their own part, so
  the public shape must hold names that are not Record's.
- *Remedy:* keep the four fields and add the checked kind beside them: Record's own
  variant, or Document's refusal. No name or sentence changes.
- *Settles it:* the door's first `match` on a refusal.

**3. `open_document` calls a malformed row an unsound run in a file.** *Defect, small; a
regression from the one error type.*
- *Input:* `open_document` with one row that is `List(vec![])`.
- *Expected:* a name and sentence about a malformed field. There is no file.
- *Actual by reading:* name `unsound_run`, sentence "Part of this file is unfinished or
  damaged and was not used." (`project.rs:71-73`, `337-339`).
- *Rule:* Gen 3, "no two causes share a fixed name". The original had its own variant
  (`original/record/src/fields.rs:53-60`).
- *Other reading:* the brief has no name for it; `field_not_supported` is likewise
  outside the table (`refusal.rs:66`).
- *Remedy:* you rule a fixed name. It is a published name, so I would not pick one.
- *Settles it:* `foundation::expect_malformed` checks only the cause
  (`tests/foundation/mod.rs:181-186`). Make it check the name.

**4. An opening's standing is spread over six public fields.** *Cost.* See the table in
4.4. `Coverage` repeats `first_unapplied` (`inspect.rs:94-98`). `CheckedState` repeats
seven fields of `Inspection`, copied by hand (`append.rs:19-32`).
- *Other reading:* the three questions really are separate, and flat fields are easy to
  pass on.
- *Remedy:* finding 1's function, and that table in the explanations. Folding
  `CheckedState` into `Inspection` is a public change for you to weigh, and it can wait.

**5. Rules still written more than once.** *Cost.* I kept only those where the rule is
truly the same.
- *Which lists a kind has:* `project/kind.rs:51-57`, `project.rs:290-303`,
  `journal.rs:107-112`, `append.rs:85-89`. The last two could ask the first.
- *The project's own values as saved:* `export.rs:53-61` and `append_wire.rs:9-16`.
- *The limits on what is given:* `grammar.rs:73-75` with `journal.rs:71-78` for the
  reader, and `append.rs:122-137` for the writer.
- *A time in range:* `snapshot.rs:53`, `append.rs:195-197`, `write.rs:136`.
- *Not a repeat, though it looks like one:* `journal::applied_title` and
  `append_wire::change` match the same write. One checks what was read and the other
  makes what is written.
- *Acceptable:* the last record's number is held by `Chain`, `Evidence` and `Neighbors`
  (`chain.rs:37`, `recovery.rs:16`, `assets.rs:19`). That is the price of stages that
  share no flags.
- *Other reading:* reader and writer take different inputs, so some repeating is honest.
- *Remedy:* four small private helpers. No test changes.

**6. A record's content is checked and then left raw.** *Cost; the main coupling in the
next change.* `Record.content` is a slice of fields (`snapshot.rs:19`). The grammar
answers yes or no (`grammar.rs:139-160`). Five later places take the slice apart again,
each with a branch that should never run: `state.rs:55`, `snapshot.rs:89-91` and
`114-117`, `journal.rs:135` and `141`, `saved.rs:148-150`. The standard's section 4 asks
that a checked value get its own type.
- *Other reading:* raw slices copy nothing, and each fallback is a safe `working_fault`.
- *Remedy:* the grammar hands back a typed content, one variant for each kind. Do it as
  the first step of the next kind of record, not before.

**7. `RecordError` is one struct of four optional parts, and the two write paths fill it
differently.** *Cost; public.* An uncertain append carries its state, the attempt and the
errors in order (`append_io.rs:230-237`). An uncertain creation carries a report alone,
and whether the intended save verified is said only in the warning's words
(`write.rs:166-178`). Tests match that sentence (`storage_faults.rs:232-235`). One branch
puts a `Debug` print into words the author sees (`write.rs:184-187`).
- *Other reading:* Wri 6 asks for a warning the author can read, and the door relays it.
- *Remedy:* your decision, and not urgent. At least state in the explanations which parts
  come with which name.

**8. Gaps in the tests.** *For slice 6.*
- No test reads `RecordError.attempted`. A search of the tests for the word finds no use.
- The case missing from trace 4.3.
- Findings 1 and 3 have no case.
- From `evidence/`: in the last Deep run 17 of 73 faults reached a test, and the compiler
  stopped the other 56, 30 of them by lint alone. The repeat without lints left three
  real survivors (`Disk::link`, `Temporary::link`, the collision warning) and two
  timeouts. The three cases that catch them are in a disposable copy, not in this tree.
  Deep plants faults only in code changed since `main`, and its log says the long proofs
  are not built.

**9. Used-by lists that are no longer true.** *Regression; slice 7.* Thirteen lines name
`Walk`, which is gone: `types.rs:77`, `80`, `102`, `105`, `109`, `124`, `143`, `146`,
`149`, `216`, `222`, `228`, and `digest.rs:214`. H11 is ruled and says a tool checks
these, yet `evidence/full.log` passed and shows no such step. File comments still use
words of the build: "the disposable journal proof" (`journal.rs:2`), "physical journal
walker" (`changes.rs:2`), "this proof's admitted domain" (`append_types.rs:43`).

**10. Public names and a missing finding, for you to rule.**
- `NotYetBuilt::CheckpointOutsidePilot` (`append_types.rs:59`) keeps "pilot", which
  ruling 8 retired as a word of the build.
- `Inspection.last_change` is the last *title* change (`journal.rs:184-193`). After a
  change of another kind it still shows the older title.
- `MetadataOutsideReader` speaks of "the title reader", which no longer exists. The
  writer's gate (`append.rs:206`, `225-227`) is now stricter than the one reader, which
  does apply those names (`changes.rs:114-146`). Tests pin the gate
  (`tests/cases/append_limits.rs:75-90`), so I would not change it without your word.
- `FileRefusal` is also the refusal for things that involve no file.
- `SourceName` uses "source", which the guide gives to the asset behind a figure.
- `leftover_beside` (Wri 4 and the brief's table) had a sentence in the original
  (`original/record/src/types.rs:319`). The early repair put other words in its place
  (`write.rs:279-281`), and the name list then lost the row. Restore it or strike it
  from the brief.

**11. Private names, found before seeing 3B.**
- `Joined` is not yet joined when it is made (`journal.rs:65`).
- `versions::Source`, and its method `record`, which also sets the project
  (`inspect/versions.rs:31-43`).
- The module `project` and `project::project`.
- `recovery.rs` and `Evidence`, whose methods `part`, `record`, `run`, `asset`,
  `outcome`, `problem` and `stop` are nouns that change state.
- Yes-or-no functions without `is_` or `has_`: `metadata`, `content`, `write`, `writes`,
  `roll`, `identity`, `given_item`, `actor_fields` (`grammar.rs`); `normal`, `joinable`
  (`saved.rs`); `ordinary`, `valid_source` (`append.rs`); `valid_given`,
  `normalized_names`, `name_exists`, `actor_allowed` (`journal.rs`).
- Things known by position: `Issue` as a pair read with `.0` and `.1`; extents and
  neighbours as pairs, so that `finding(name, (0, 0), (None, None), cause)` must be
  decoded by the reader (`inspect.rs:70-75`).
- Single letters: `p`, `d`, `s` (`append.rs:36`); `f` (`recovery.rs:173`).
- "Item" in `wire.rs` and "field value" in `fields.rs` are one thing under two words.

**12. Order within files, and lint exceptions.** *Taste, backed by the standard's section
7.* Public functions come last in `inspect.rs` (line 200), `append.rs` (235) and
`write.rs`. `lib.rs` mixes `mod` and `pub use` (`lib.rs:5-28`). Two private functions
keep `too_many_arguments` where the standard asks for a struct (`append_io.rs:240`,
`append_wire.rs:27`).

**13. Limits on a hostile file.** *Cost; a guess, not run.* A record's body is read whole
with no cap (`wire.rs:270-278`; the proposal's C4, left out on purpose). Many sound heads
that each claim a long body would each be read and fingerprinted (`parts.rs:24-28`), so
the scan could cost the square of the file's size. Checking an asset keeps 32 bytes for
every 8,192 (`digest.rs:225-252`), about 4 GiB of memory at the 1 TiB limit of 23c. Each
needs a ruling on limits.

**Two notes that are not findings.** A mark's part is treated as an unsound run
(`parts.rs:37`). That is alpha scope, and it deserves one line of comment. And
`snapshot_time` is in fact record 1's time, which record 2 must equal
(`state.rs:43`, `snapshot.rs:120`).

### The cost of the next change

**A second kind of change that can be added.**
- *The reader:* little. `History::apply` already replays any change.
- *Unavoidable:* spelling the other three shapes of write.
- *Accidental:* record number 3 in two places (`append_io.rs:254`, `append_wire.rs:60`);
  the seal before taken from the starting snapshot (`append_wire.rs:61`); `ordinary` as
  the only way in; the second copy of the project's own values; `append_title`,
  `TitleEdit`, `AppliedTitle` and `last_change` as public names.

**A later starting snapshot.**
- *Unavoidable:* Opn 6, 7, 12 and 13.
- *Accidental:* the literal `2` in `state.rs:46` and `snapshot.rs:118`; the roll held as
  one `first` actor (`state.rs:20`, `inspect.rs:110`); `Evidence::stop` keeping only the
  first stop (`recovery.rs:120-124`), where a later snapshot should be able to start
  again; `can_replay` tied to reason 1 (`state.rs:54-56`).

**Would the door lean on an inner detail?** Yes, on three today: names as text,
`findings.is_empty()`, and the title-only write.

### Against the family

- **Worth borrowing from Numbers:** its `# Errors` sections, which give the order of
  refusals and say why `working_fault` cannot happen (`peers/numbers/src/ratio.rs:41-48`).
  Record's refusal orders live only in the code.
- **Worth borrowing from Document:** an error whose variants are situations
  (`peers/document/src/replay.rs:66-74`), in place of optional parts.
- **A poor fit:** Numbers' private fields and checked makers for `Report`. A report must
  be able to state half-truths about a damaged file, and nothing takes one back in.
- **Where a peer sets a poor example:** Document explains 25 of its 102 functions.
  `Finding.part` is always the same text. Its `splice` holds one more copy of the table
  of lists (`peers/document/src/replay.rs:170`).

## 6. Recommended order

**Before the door. Three small pieces, none of them structural.**
1. One owner for "a word is owed" (finding 1). *Changes one answer: needs your ruling,
   citing Ast 2.*
2. The checked kind carried on a refusal (finding 2). *Public interface decision.*
3. The table of lists and the project's own values each written once (finding 5).
   Private; no test changes.

Optional at the same time: a fixed name for a malformed field (finding 3). *A published
name: your ruling.*

**3B, private names.** Finding 11. If 3B is still to be proved a rename and nothing else,
keep it to names: the pairs-by-position need new types, so they belong elsewhere.

**6, tests and fixtures.**
- The attempted head and extent; the finish-then-rollback case; a case each for findings
  1 and 3.
- The three cases now in a disposable copy.
- Atlas kept once.
- Files named for their subject.
- A list of every read that goes round the disk, so each is either brought under it or
  accepted in writing.

**7, explanations.**
- The used-by lists made true, and H11's check shown in the gate.
- The build's words out of file comments.
- Numbers' way of stating refusal order on `judge` and `History::apply`.
- The table of 4.4.
- Which parts of `RecordError` come with which name.
- What `verified_end` does and does not cover.

**Later, each needing a decision.**
- Typed content, with the next kind of record (finding 6).
- Opening the writer beyond record 3.
- A later starting snapshot.
- Limits on a hostile file (finding 13).
- The shape of `RecordError`, and `CheckedState` beside `Inspection`.
- `leftover_beside`, and the writer's metadata gate.

**Flagged apart.**
- *Public interface:* findings 2, 3, 4, 7 and 10.
- *Saved format:* nothing here changes a saved byte, a fixed name or a sentence.
  Finding 3 would add a name.
- *Test expectations:* only finding 1 changes one, and only on your ruling.

**Work I would decline.**
- Folding chain, state and report back together to save lines.
- Replacing `Disk`.
- Private fields and makers on `Report`.
- Renaming any public name on my own judgment.
- Cutting to a line count.
- Rewriting `digest.rs`.
- Widening the writer before the door says what it needs.
- Merging the grammar and the projection: they are already one function in two modes.

## 7. Limits

- **Nothing was run.** Findings 1 and 13 are predictions. Finding 3 was read off the
  code, and no test checks it.
- **This was not a wholly fresh session.** It carried a summary of today's earlier
  reviews of slice 1B and the rename. I used the packet only.
- **Read in full:** all of `current/record/src`; the code standard; the ruling sheet; the
  slimming proposal; the brief's 4.1, 4.3 to 4.5 and 4.10 to 4.13 and 4.16; the guide's
  words and sections 8, 9, 19 and 20; `evidence/`.
- **Read in part:** about half of Record's test code; the original's `inspect`,
  `journal`, `changes`, `faults`, `fields`, `write` and part of `wire`; Document's `lib`,
  `document`, `replay`, `identity`, `refusal` and `validation`; Numbers' `ratio`,
  `rounding` and `refusal`.
- **Not read:** `repaired/` beyond what dates the staging and marker repairs; the door
  brief; the fixtures' bytes; the Windows and Linux branches for anything but their
  logic.
- **The counts** of lines, functions and comments came from one read-only script over
  `src`, leaving out `tests.rs`. A comment counts if a `///` line stands above the
  function. They are close, not exact.

**What I tried to disprove, and could not.**
- That one mark has two movers.
- That replay can advance on a record the chain did not join.
- That two paths can read the same bytes differently.
- That `rollback` can cut bytes it did not write.
- That the search can miss a part beginning one byte after a rejected one
  (`parts.rs:49-55`).
- That the second pass in `inspect_handle` can loop (`versions.rs:56-61` clears its own
  flag).

**What would change the verdict.**
- A run that shows any of those six.
- The door needing to add records before the writer is opened up. That would make the
  writer structural work first.
- Finding 13 proving real on a file an author could plausibly be sent.
