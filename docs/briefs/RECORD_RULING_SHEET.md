# Record: the ruling sheet

**Candidate for Record draft 4, 2026-12-11.** The independent W4 review examined draft 3.
On 2026-12-11 the owner answered “Yes to both” on 26b (fresh allocations after detected loss)
and 23h (capacity for ordinary Undo). In a separate ruling the same day, the owner approved
Record 1 with Document 38 and directed that the earlier and new values be saved for each change.
Document 39 is also ruled. Record stages writes, validates after the final write and retains
all Document findings when validation fails. Recovery reporting after a failed save (3 and 12b)
was ruled the same day. Separate choices about which damaged history to recover remain open.
The initial figure-witness scope is approved. Keep the last good witness when layout is
incomplete. Trial defaults approved 2026-12-11 are a five-minute interval during active editing,
explicit Save and successful print/export, with three recent captures and one per previous
active day for seven active days. The journal-derived lists
in 19a and 19b are a separate matter.
[Full brief](RECORD_BRIEF.md) · [Independent review](../reviews/RECORD_BRIEF_SECOND_OPINION_REPLY.md)

## Native alpha saves

**Ruled for the four-page alpha, 2026-12-12.** John approved draft 4's native layout 1 and record form 1. A new project file starts with the project header, actor record 1 and the initial Document snapshot at record 2. On open, a verified newer layout or record form gives `newer_layout` or `newer_form` respectively. Record reports the version it found and the version it supports, and leaves the file unchanged (Opn 4).

Before the editor relies on native saves, both independent production Record implementations must write byte-identical files from identical explicit creation inputs. Each must then open the other's closed file in a fresh process and recover the expected project identity, actor roll, Document rows and spent identity ceiling.

**Open technical debt.** Before the first user release, John will decide which alpha saves the released reader must support, whether they need migration, and which compatibility guarantee to publish. Use the retained alpha file and the results from both production readers for that review.

## Choices raised by the review

| Decision | Answer and ruling status | What the author gives up or gains |
|---|---|---|
| Opn 7 / Document 39. Two asset IDs claim one fingerprint | **Ruled 2026-12-11.** Attach `bytes_already_held` and both IDs, lower first, to the rejected snapshot's `snapshot_unreadable` report. | Record keeps the last valid document and its links. |
| 3, 12b. A write may already be on disk | **Recovery ruled 2026-12-11.** Record reopens its journal and applies saved writes once. Warn the author after rebuilding from a known failure or whenever fidelity is uncertain. | The author sees what was recovered, the verified point, and what remains unknown, including any pending edit or unreadable storage. An actor entry can survive alone. |
| 10. Later edits after an author correction | **Ruled 2026-12-11.** Carry verified independent edits forward in order. Pause before the first edit whose basis changed or cannot be verified. The author decides before replay resumes. | Later work is retained when its inputs still hold. |
| 10b, replay rule in 20. An old Undo or Redo cannot be proved | **Ruled 2026-12-11.** Pause. Show what the placement witness confirms, where it disagrees and what is missing. The author may adopt a checked effect as a fresh correction before replay continues. | The author can recover the move while retaining the original journal and its gap. A known contradiction in the record or an invalid change blocks the saved effect. |
| 10c–d. A damaged ending | Show the recovered record and byte range, ask once before editing, and bind the word to this repair. | A crash and damage to accepted work can leave identical bytes. A completely missing clean suffix may leave no warning at all. |
| 10g. Only a doubtful snapshot survives | Inspect a structurally valid candidate, prefer a confirming successor and show the exact replay stop. Require consent before editing. | A value may have changed. The original stays available. |
| 23h. Preserve ordinary Undo within the snapshot size limit | **Ruled 2026-12-11.** Check capacity along the entire ordinary Undo path when admitting changes, roll growth and out-of-turn operations. | An edit or actor rename near the limit can be refused while Undo still fits. |
| 26b. Identity after lost history | **Ruled 2026-12-11.** Reserve every recoverable typed number, including references. When its ceiling cannot be proved after detectable loss, allocate new things or actors only in a fresh project. | This protects outside references against reassignment after a detected loss. Known identities can still be restored in the original. |
| 8d. What a recorded plugin result depended on | **Revised proposal, open.** Use a specific object and input for ordinary transforms. For a built-in query whose answer influenced saved work, identify the query, scope and answer used. During selective Undo or repair, compare only when a candidate change could affect it. | Unrelated edits need no extra query read. The ability to check a query incrementally depends on the affected links being known at that revision. Untracked queries still require conservative handling. Browsing alone records nothing. |

## The decisions

| # | Question | Recommended | The other choice |
|---|---|---|---|
| 1 | What a change record holds | **Ruled with Document 38 on 2026-12-11.** The values written, earlier and new | Settled |
| 2 | A grouped edit; a burst | One record each, whole or absent | Several, one mark (the lead's) |
| 3 | When a record reaches the disk | At once. If finishing and rollback both fail, use the ordinary journal opening to recover the saved state. | At Save, the file afresh |
| 4a | What closes a burst | Caller's word; 100 changes; another record or actor | Another count |
| 4b | What a crash loses | The open burst if the storage has retained all earlier finished bytes | Also save the burst as it grows |
| 4c | How much one undo takes back | One change record | Less than a burst |
| 5a | What a snapshot is | Always the whole state | A checkpoint too (the lead's) |
| 5b | When one is taken | Record 2; due; upgrade; repair; clean copy | At upgrades only |
| 5c | Due by size | Twice the last one, and 65,536 bytes | 1,048,576 (draft 1); none |
| 6 | Whose code makes a fingerprint | **Ruled:** Record's; Verity's own SHA-256 | None left |
| 6, R13 | Seals (new R13) | Every record, chained; a bad seal never refuses | The lead's gap 1 |
| 7 | The written form | Draft-4 layout 1 and record form 1 are [ruled for native alpha saves](#native-alpha-saves). | A text form, sealed apart |
| 8a | What undo and redo name | **Asset and page Undo scope ruled 2026-12-11.** Take the latest change in force affecting the selected asset or page. Record the inverse against the original command. | Arbitrary target selection is a separate proposal. |
| 8b | When an undo is refused | R4's two causes; a misfit; left broken | R4's two causes alone |
| 8c | "The same thing" for text | The whole paragraph, at step 3 | Judge by runs now |
| 8d | "Worked from" | Inputs to stored work, including aggregate and absence decisions | None at step 3 |
| 8e | The plain Undo is never stuck | Verify both structural validity and snapshot capacity across the reachable Undo path | Latest only; no check |
| 8f | A redo out of turn | Both directions of dependency and the other record’s standing at the undo | Later records only (draft 1) |
| 9a | Form numbers | Every record carries its form number. [Native alpha saves use form 1.](#native-alpha-saves) | No form number |
| 9b | What a later program reads | Old snapshots; old records forward, once | All, for ever |
| 9c | The upgrade snapshot | At a newer program's first write; undo stops there | R8 as it stands |
| 9d | Old records | Kept, and checked as bytes | Dropped at the upgrade |
| 9e | A newer form or layout | The [alpha reader](#native-alpha-saves) refuses a verified newer version by name, reports both versions and preserves the file. | Open what can be read |
| 10a | Opening | Writes nothing | Repairs unasked |
| 10b | What is opened | Latest valid state, verified writes forward, report precise stop and reachable Undo | Last good record (the lead's) |
| 10c | Damaged bytes | Preserve bytes. Bind the mark to its neighbours and exact planned repair | Cut the file back |
| 10d | Consent after detected damage | **Provisionally ruled 2026-12-11.** Flag on open, allow inspection and early review, and ask at the first edit if still unresolved. Bind the choice to this repair. | **Technical debt.** Revisit timing and wording after the owner moves an unrelated circle while the scale bar awaits review. |
| 10e | Findings | Each has its own fixed name | One name for all |
| 10f | A damaged due snapshot | Made again and proved; nothing lost | No passing |
| 10g | No sound snapshot | Inspect the valid candidate, test successor evidence and report actual stop | Refuse the file |
| 10h | What R9 cannot promise | Three refusals, stated | None known |
| 11 | The clean copy | New identity; one snapshot; names no origin | Carry the origin; renumber |
| 12a | Actors | A roll; six kinds on it; Verity itself is actor 0 | The name in every record |
| 12b | A maker not on the roll yet | Entered with its first kept change | Before its first run |
| 13 | The time | In each record, from the caller, or none | No time |
| 14a | What a maker was given | Up to 64 labelled items of bytes | No such field |
| 14b | May it be read | Handed back to be shown; never used to decide | Never handed back |
| 14c | What a baking lost | Not kept; the answer lists it | A field, with its cause |
| 15 | Live values (open 11) | (b) a record only when a reading is taken in | (a) each one; (c) C1 |
| 16a | The engine's lines (open 6) | Not records | Saved as records |
| 16b | A kept placing | Compared only, never loaded | Loaded when it differs |
| 16c | Keeping a placing | Fixed breaks; they keep where lines end | No way to keep one |
| 17 | Old-system files (open 14) | Accept R11: no reader | Build a reader |
| 18a | When the save's form is published | Review the public compatibility guarantee before the first user release. [Open technical debt](#native-alpha-saves) | At step 3 |
| 18b | Fields and parts for later steps | None now | The copy and its place (lead's) |
| 19a | Lists worked out from the journal | **Asset and page history source ruled 2026-12-11.** Derive both scoped histories from the same linear whole-document journal. Hash the affected asset or page with the command using BLAKE3. | Journal position supplies the order in each view. |
| 19b | Whether they are saved | No; rebuilt at opening | Save them |
| 20 | Records from another program | (a) read, if made by the rules | (b) previewed; (c) barred |
| 21a | A rule for the save file (new R14) | One file of parts, only added to | A folder of files |
| 21b | Who owns E1 | Step 3 | Step 4 |
| 21c | A plugin's journal | Not in the save; a later brief may bring it | Settle it now |
| 22 | One file opened twice | The system's lock; a check of length | A claim file; no guard |
| 23 | Limits | The eight lines below | Other numbers |
| 24 | Guide wording that would follow | Each line ruled with its decision | Strike any line |
| 25 | The form of a refusal | **Ruled:** part, name, what is in the way, sentence | None left |
| 25 | A branch no input reaches | **Ruled:** `working_fault`, told apart by the part | None left |
| 25, names | Fixed names and sentences (4.16) | As proposed; the words are his | Others |
| 26 | The counter of identities | **Ruled:** Record's; never wound back | None left |
| 26a | An old identity on a new thing | The record is not applied | No check |
| 26b | The counter after damage | **Ruled 2026-12-11.** Reserve all typed references. Require a fresh project for unproved new allocations | Settled |

Decision 23's limits, each a number he may change, and one rule:

| # | Thing | Limit |
|---|---|---|
| 23a | A record's number | 1 to 9,007,199,254,740,991 |
| 23b | A record's seal form | 1,073,741,824 bytes |
| 23c | An asset's bytes | 0 to 1,099,511,627,776 |
| 23d | A burst | 100 typing changes |
| 23e | The items given in one record | 64, of 16,777,216 bytes each |
| 23f | A label; an actor's name | 1 to 200 Unicode scalar values |
| 23g | A time | 0 to 9,007,199,254,740,991 |
| 23h | A change that no snapshot could then hold | **Ruled 2026-12-11.** Check the proposed state and plain Undo path with the proposed roll |

## Which ones need the most thought

- **Decision 1 is settled.** Reopening applies saved values. Undo applies the writes in reverse
  order and restores their earlier values. Record 8 covers when an Undo is allowed.
- **Decisions 2, 5, 10 and 18b differ from the lead's recommendations** in `RECORD_GUIDE_GAPS.md`.
  Each says why.
- **Decision 3 is a product choice:** there is no "unsaved" state but the open burst, and no closing
  without saving. Taking work back is undo. With the disk full, Undo is refused too.
- **Decision 4's numbers are his:** 100 typing changes, and a pause of 1 second timed by the window.
  A larger burst means a larger loss in a crash and a coarser undo.
- **Decision 5c is changed from draft 1.** The second number is 65,536 where draft 1 had 1,048,576,
  so that an ordinary document has more than one snapshot to start again from.
- **Decision 8e is new and has a cost in time.** An undo out of turn is tried against every later
  change before it is accepted, so that the plain Undo key can never be left stuck. The other honest
  choice is 8a's: only the latest change may be undone.
- **Decision 8c has a real cost.** Until runs are judged, an earlier run of typing cannot be taken
  back alone once a later one in the same paragraph stands, nor an object's adding once another was
  added to the same page.
- **Decision 9 changes R8,** which says a snapshot is taken at each upgrade and that new code never
  replays old records. Here the snapshot is taken at a newer program's first write, and old records
  after the old snapshot are read forward once. A form may change at any release that changes what
  is saved, and undo does not reach across.
- **Decision 10g opens a document that may be wrong in one value,** rather than refuse it. Decision
  10h lists the three files that are still refused, which R9's "never stranded" does not now allow
  for.
- **Decision 11 keeps the counter.** A clean copy shows how many things were ever made, and nothing
  else of the history. It also drops what a script was given, so C8's "inputs are recorded" holds
  for the original only.
- **Decisions 6 and 20 say what a seal cannot do.** Without a key, a careful alteration that is
  sealed again cannot be seen. Only signing (step 18) closes that.
- **Decision 16 rests on corrected cards.** The old engine kept a placing beside its save as no
  authority, then showed it first, put it in its journal when the author kept it, and printed from
  it unasked. The brief keeps the author's choice, as breaks fixed in the document, and never loads
  a saved answer.
- **Decision 20 and the door brief's decision 13 now stand together:** the tool is the one way in
  that Verity offers, and a record another program adds is still read if it passes every check. The
  guide's V6 previews every outside change, so it would be narrowed to the reader's view.
- **Decision 24 touches rules that are already ruled.** G1, G4, R5 and R9 would each gain or change
  a few words. Each line of it can be struck alone.
- **Recovery and caller dependencies.** Door relays Record's recovery warning, journal state,
  findings and continuing storage errors. Its other responsibilities are to
  stop silent consent at EOF, and preserve aggregate dependencies. The script host must carry the
  dependencies of decisions that write. Reader navigation needs none. These are follow-on changes
  to the other candidate briefs.
- **Decision 14c is new.** The save never says how much a baking lost. The answer to the request
  says it once, and the earlier values stay in the record.
- **Decision 23h can refuse a rename.** With a 1,000-byte limit, delete 200 bytes from a state
  of 995, then add 20 to the roll. Undo would leave 1,015. Refuse the roll increase while the
  original Undo still fits. An oversized existing state can be inspected and copied to a fresh
  project after agreed reductions.
- **Decision 26b concerns detectable damage.** The source alone cannot expose a missing clean
  suffix, so even the fresh-project policy cannot guarantee detection of every lost allocation.

## Which open rulings these answer

| Open ruling | Decision | Holds up |
|---|---|---|
| 3: bursts, crashes, undo | 3, 4, 5, 8 | Step 3 |
| 5: a snapshot at each upgrade | 9 | Step 3 |
| 6: are lines saved | 16 | Steps 3, 8 and 11 |
| 11: live values | 15 | Steps 3 and 18 |
| 14: old-system files | 17 | Step 3 |
| 4 and 10: shared work; signing | 18b only asks whether step 3 leaves room | Steps 17 and 18 |

## What cannot be fixed until the Document brief is ruled

The table of every kind of thing and its fields (the brief's section 2, need 6). Until it exists,
the seal of a snapshot cannot be worked, and no case can name a kind of thing. The brief's worked
seals are a header, two roll records, one change record and its undo, for that reason. Where the
counter of identities is spelled, left open in draft 2, is now ruled and the two briefs agree. The
Numbers decisions the brief leans on are ruled (2026-12-10).

## Review status

The independent second opinion on draft 3 is filed. Draft 4 answers its eleven findings, including
changes to the public outcomes, mark bytes and Undo rules. The owner still chooses among these
proposals. The word keeper's ordinary reading follows the roster.

## What follows a ruling

1. The lead writes each ruling into the brief and the guide, with the date.
2. The planner writes need 6's table from the ruled Document brief; the owner sees it.
3. The planner fixes the public interface and the task list. The agreement check runs.
4. The case writer, the builder and the twin builder start, each apart from the others.
