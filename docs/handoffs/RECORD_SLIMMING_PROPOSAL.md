# Proposal: making Record plain and small

**Draft 1, 2026-12-12. All thirteen decisions ruled, 2026-12-12. Ruled later the same day
("Yes, accept both"): at most about 130 planted faults a piece, and the slices of section
3 in this order: 0; the type names of 3; 1; the name list of 2; 5; the one type of 2; 4;
the private names of 3; 6; 7.** Written by a Claude session on the owner's word.

## Who is asking, and why

The owner is rebuilding Verity part by part. Record, step 3, was merged as a first slice at
`4776dfe`. Its review (`docs/reviews/RECORD_REVIEW_4776dfe.md`) found it careful and well
tested: no planted fault of 776 was missed, and no path was found that loses saved bytes.
It also found it hard to read and uneven: three readers that disagree on the same bytes,
refusal names kept as loose text, rules written out more than once, test levers in the
working path, and 15 of 195 functions with a comment. The door is built next and sits
directly on Record, and the rest of Record (undo, bursts, later snapshots, marks) is still
to come and will all be read by the same code. So the owner wants Record made plain before
either is added.

The aim is what Numbers has and Record lacks: one place where each rule is enforced, with
everything passing through it.

## 1. Decisions for the owner

Items 1 to 13 are **ruled** as recommended ("1-5, I agree"; "I agree with 6-9"; "Yes, agree
10-13"). Each gives the answer, the reason, the cost and the other choice.

**What a damaged file opens to**

1. **An unsound run after place 0** (finding C1b). Recommended: it is reported and ends the
   verified stretch, and a later record that still joins is applied. Reason: Opn 6 lists the
   stops as a break, `not_by_the_rules` and `does_not_fit`; an unsound run is not among
   them. Cost: the state shown can lie past a damaged stretch, so the report must say so.
   Other choice: every unsound run stops replay, as now. Cost: one damaged picture strands
   every later edit.
2. **A record out of turn** (C2). Recommended: it is left out, "as if its bytes were no
   record" (Opn 5), and later records that join are applied. Other choice: it stops replay,
   as now.
3. **A sound record whose write does not suit the thing, or names a thing that never
   existed** (C3, C8). Recommended: the record joins and the finding is `does_not_fit`
   (Rec 4, Opn 7). Other choice: `unsound_run` or "unsupported", as now.
4. **Two faults in one record** (C7). Recommended: every reader names `not_by_the_rules`
   before `does_not_fit`, the order of Opn 6. Other choice: none worth his time; the two
   readers must agree.
5. **A file cut inside record 1** (C6). Recommended: `not_a_save`, as Dmg 5 says. Other
   choice: `no_snapshot_readable`, as now.

**What other parts will see**

6. **One opening.** Recommended: one public operation opens a file and hands back one
   report; `inspect_first_file`, `inspect_journal` and `inspect_changes` go. Reason: the
   door should meet one answer, and three is why the readers disagree. Cost: the tests name
   all three and are changed. Other choice: keep three names over one reader.
7. **One error type.** Recommended: one list of refusals and findings that the compiler
   checks, as Numbers and Document have. The fixed names and sentences do not change.
   Cost: about 60 places are touched. Other choice: loose text, as now; a misspelt name
   then goes out as `working_fault`.
8. **Public names** (H10; the words are his). `Cause` is also Numbers' word for the reason
   of a rounding. `Head` is also the brief's word for the first 21 bytes of a part.
   "Pilot" and "probe" are words of the build, not of the product. Suggested: `Cause`
   becomes `InTheWay` (Gen 3, "what is in the way"); `Head` becomes `SealedRecord`;
   `PilotBoundary` becomes `NotYetBuilt`. Ruled: these names stand.
9. **How a test makes the disk fail.** Recommended: the disk is handed in. The working path
   takes the real files or a stand-in that fails on purpose, and holds no probe, no
   per-thread state and no feature. Reason: the standard bars global state in the core
   without a ruling, and allows a trait where there is a seam; this is one. Cost: one
   trait in Record. Other choice: keep the feature and the probes.

**How the work is done**

10. **Slices, not a larger budget.** Each slice changes at most about 400 lines (standard
    10) and plants at most about 130 faults: 190 did not fit Deep's 180 s, by a fresh
    reader's count (ruled 2026-12-12, "Yes, accept both"). Other choice: a ruled budget.
11. **No target in lines.** Recommended: the measures of section 4. Smaller is expected,
    not required. Other choice: a line count. Cost: code cut to a number.
12. **Before the rest of Record and before the door.** Recommended. Other choice: after
    the door. Cost: the door is built on three readers and loose names.
13. **Who.** A ChatGPT model builds in Codex; a blinded Claude reviewer reads each slice
    (A3); no second build. Other choice: a twin, as for the first build.

## 2. What may not change

- **No saved byte.** Every frozen file opens as before, and a created Atlas is the same
  1,337 bytes. A slice that changes a fixture, other than to move it, is refused.
- **No fixed name or sentence** of a refusal or finding.
- **No behaviour,** except where a ruling of section 1 names the change. A slice that
  changes what a test expects cites the ruling in that test.
- **No outside code, no unsafe code** (H14, H6).
- **Numbers, Document and the gate program** are not touched.

## 3. The slices, in order

Each slice passes Full and Deep, brings its list of planted faults (X6), and is read by a
blinded reviewer before the lead commits it (A7, B10). The builder commits nothing.

0. **First, the repairs already waiting** are reviewed and committed
   (`docs/handoffs/RECORD_REPAIRS_REVIEW.md`). This work starts from that commit.
1. **Each number named once.** The kinds of thing (1 to 7), of record (1 to 5) and of part;
   the item tags; the sizes 17, 21, 32 and 53; the limits 64, 65,536, 16,777,216,
   1,073,741,824 and 2^53 - 1. Each gets one name beside the part that owns it, and the
   three copies of the kind table and of the "given" limits become one. No test changes.
2. **One error type** (ruling 7). No test changes but in type names.
3. **Public names** (ruling 8).
4. **The disk handed in** (ruling 9). The probes leave the working path; `journal_full`
   is worked from the real next number.
5. **One reader, in stages** (rulings 1 to 6). Each stage is a function from plain data to
   plain data, with no shared set of flags:
   - *the parts:* walk the file into sound parts and unsound runs (Opn 2);
   - *the chain:* which records are in turn, which join, where the breaks are (Opn 5);
   - *the state:* the snapshot, then each record in one stated order of checks (Opn 6, 7);
   - *the report:* findings, places and what was reached (Opn 8).
   The appending of a change asks the same reader. This is the largest slice and is cut in
   three or four.
6. **The tests made one.** One test program (the cases in `src/append_io/tests.rs` move);
   one helper for temporary folders; each fixture kept once, with one manifest that a case
   checks; each case names its rule (X4); a table of cases names every failing row (X2).
7. **Every function explained.** The builder drafts; the owner writes or rewrites (H11).

## 4. How it is judged

The builder reports each measure before and after, by slice.

| Measure | At `4776dfe` | Aim |
|---|---:|---|
| Public ways to open a file | 3 | 1 |
| Error and error-like types | 7 | 1 |
| Lint exceptions in `src` | 17 | Only "long but flat" and "large error", each with a true reason |
| Copies of the table of kinds | 3 | 1 |
| Fields of the walker | 15 | None shared between stages |
| Functions with a comment | 15 of 195 | All |
| Test programs | 2 | 1 |
| Copies of each fixture | Up to 3 | 1 |
| Code built only for tests, in a normal build | Probes and one refusal | None |
| Lines of `src` | 4,627 | Reported, not aimed at |

And these stay true: no planted fault missed; the readers cannot disagree, because there
is one; every case that passed still passes, or cites the ruling that changed it.

## 5. Left out on purpose

- **Speed:** the fast fingerprint path and checking on spare cores (`docs/TECH_DEBT.md`).
- **A move that does not replace,** for disks with no hard links; the flush after naming on
  Windows; the Unix rename case. Each needs a ruling or another machine.
- **A cap on memory when a record is read** (finding C4). It wants its own ruling on limits.
- **Anything new:** undo, bursts, later snapshots, marks, the clean copy.

## 6. What this draft has not verified

- It rests on the review's four reports and on the code as read at `4776dfe` with the
  waiting repairs. No slice has been tried, so the count of slices is an estimate.
- The other build of Record, made apart from this one, was not read. It may already hold a
  plainer reader.
- The frozen suites that the two "disputed expectations" came from were not found in the
  repository. Rulings 1 to 5 were drawn from the brief, not from those cases.

## 7. Ruled after draft 1

A fresh reader went over this proposal and the first five hand-offs. The owner then ruled,
on 2026-12-12 ("Yes, accept both"; "Yes to all five"):

- **The order of the slices** is as the head of this file gives it.
- **A piece plants at most about 130 faults.**
- **This proposal, draft 4 of the Record brief, its ruling sheet and the guide are
  committed,** so a builder reads the right drafts in his own worktree.
- **A piece proved to be a rename and nothing else is not held to fault planting.** It
  passes Full. This changes what Deep asks of such a piece (B2); the guide's own words are
  the owner's to change.
- **Record's list of refusals is named `RecordRefusal`,** since Document's `Refusal` is
  already in Record's public interface.
- **`journal_full` is left unbuilt** until a file can begin at a later snapshot. In this
  slice of Record the next record is always number 3, so the check can never be true. Its
  fixed name and sentence stay.
- **The other build of Record may be read** as a model for the reader's plan.
