# Ordered tasks for the first non-text Document build

The owner requested the foundation for decisions 1, 2, 8 and 9a. Each task below names its source rules and the observation that would falsify the implementation. The later text, geometry, parent-page inheritance, Record file writer and broader Document tasks have their own dependencies. The table is scoped to the foundation slice.

| Task | Foundation clauses | Work and executable acceptance case |
|---|---|---|
| T1 Identity | Decision 1, Decision 2, Idn 1, Idn 2, Idn 3, Idn 4, Idn 6, Idn 7, Idn 8, Gen 11 | Start with 0/1/2. Reject invalid raw counters, reserve a whole request or none, distinguish missing from wrong kind. Reserve the last legal id, refuse the next and reject a two-id request with one available. Replay a lower and then a higher historical creation. Rename, reorder, delete, Undo and copy a definition: same, restored and fresh numbers respectively. |
| T2 Peer dockets and pages | Decision 8, Str 1, Str 2, Str 3, Str 7, Fmt 1, Fmt 2, Obj 5, Obj 6, Obj 12, Gen 8, Gen 9, Gen 10, D1, D12 | Make the worked project with all 13 base formats. Reject duplicate names, invalid dimensions, invalid position, incomplete base, nonempty-docket deletion and deletion of the last docket. Reorder dockets and pages, delete empty docket 1, reopen, and compare exact traversal, ids and counter. |
| T3 Shared working formats | Decision 9a, Decision 38, D5, Fig 1, Gen 4, Idn 4 | Two dockets use one imported format. Change its border width from 2 to 3. Give selected pages width 6 as a variation. Assert effective width for every page, including an excluded page. Hide and reopen the original. Compare the Record-provided bytes exactly, undo the variation once, then redo. Check ordinary working edits never rewrite the original. |
| T4 Checked writes and reopen | Decision 39, Decision 38, Gen 1, Gen 2, Gen 3, Gen 4, Gen 5, Gen 6, Gen 11, Gen 12, Gen 13, R3, R9, E1 | Use the saved-field table for snapshots and four write shapes. Try an earlier-value mismatch after a fitting write, two writes to one field, an ownership inconsistency repaired by the last write, and a final state with several broken links. Check every distinct final finding in brief order and unchanged original after failure. Round-trip edit/Undo/Redo with ceiling retained. Hold the earlier version beside the latest and measure storage shared for unaffected rows. |

T1 starts with the checked identity domain and the spent counter. Its command-level identity cases run with T2–T4. T4's checked publication path must exist before any author operation is offered to clients. The order above is the order of construction, not permission to expose a partially checked edit.

## Tasks for the approved foundation repairs

The eight references Ruling 1–8 refer to the December 11 non-text foundation contract in the brief. Keep the project-wide domain of T1 through the alpha. Each row adds an observable check to the existing foundation tasks.

| Task | Governing rules | Acceptance |
|---|---|---|
| Repair T5 Stored diagnostics | Ruling 1, Brk 1, Brk 2, Brk 3, Brk 5, Brk 7, Brk 11, Decision 35, Decision 39 | Permute duplicate targets in list and format links, including mixed and uniformly wrong kinds. Check exact ordered findings, repeated docket names, reports established independently of duplicates, non-base styles, and the public part on open and broken replay. |
| Repair T6 Reversible publication | Ruling 2, Ruling 5, Gen 4, Gen 5, Gen 11, Fig 1, standard §§4–5 | Named Own and List fields; each mismatched Made, Removed, Own or List names its row or owner in both directions. A fitting prefix and failed suffix leave the input and ceiling intact. Record may inspect fitting asset writes, while Document reports final collisions. |
| Repair T7 Shared page runs | Ruling 3, Gen 13 | Hold two revisions across a rename, one-item insertion and one-item move. Compare rows and live retained bytes at small and large list sizes, with setup, snapshots and output transport accounted separately. Delta attributable to retaining the changed revision must exclude a flat copy of the untouched list. |
| Repair T8 Variation and placement | Ruling 4, Ruling 7, Gen 8, Gen 9, Decision 9a | Missing ID, wrong kind, exhausted capacity, bad width and wrong working basis compete in their ruled order. A valid empty selection spends nothing. Check first and last destinations, bad insertions and moves, naming the destination list owner. |
| Repair T9 Project facts | Ruling 8, Str 1, Obj 12, Fmt 1, Gen 5, Gen 11, D12 | Change title, author and language separately. Compare all old/new project fields, refusal precedence, no-op, tabs/newlines, invalid text/tag, Undo, Redo, and a ceiling spent by a later creation/uncreation. |
| Repair T10 Record fixtures | Ruling 5, Ruling 6, R9, E1, Gen 11, Decision 39 | Cover all 24 fixed-empty slots in the field table. Check fresh-process field refusal, verified recovery after interruption, same/different fingerprint after removal/recreation, and preservation of the last verified document. Track journal-history enforcement into the production Record acceptance suite when it exists. |
| Repair T11 Readability | Standard §§3, 5, 8, guide H11 | Verify changed and existing public types, fields, variants and methods have accurate used-by lists and failure contracts. Check single-letter names against the three-line loop-index exception. Preserve documented failure behavior. |

### Recovery acceptance under the owner's rulings

T5 checks that only project entry 0 can own a docket. Exercise a second project row, a docket listed only on that row, genuine link errors and row permutations on open and final replay. T5 and Gen 14 also require that internal validator faults cannot masquerade as malformed stored data. T11 checks the saved-counter method comment against both endpoints and the adjacent invalid values.

| Existing task | Governing rules | Acceptance |
|---|---|---|
| Stored diagnostics (T5) | Ruling 1, Str 2, Fmt 2, Brk 1, Brk 7, Decision 39 | Compare equal names among all docket rows and among all style rows, including repeated identities. A shared name across kinds is valid. Verify the complete distinct tuples and their ordering for row permutations on open, and on final replay for states reachable by fitting writes. |
| Stored diagnostics (T5) | Obj 6, Obj 12, Fmt 1, Brk 7, Brk 12 | Exercise a pure scalar-count violation and an independent forbidden character in a name or label. Compare the complete report on open and final replay. |
| Stored diagnostics (T5) | Ruling 6, Gen 12, Brk 3, Brk 12, Decision 39 | Exercise an unsupported nonempty order on each of the five typed kinds. Verify its owner finding, absence of findings or memberships inferred from its entries and independent own-field findings on open and final replay. |
| Reversible publication (T6) | Ruling 2, Gen 4, Gen 5, Gen 11, Decision 38, Decision 39 | In both directions check current vacancy after removal and earlier values after prior writes. A working definition can lose and regain its original within the group. Compare the complete published state and counter, the first actual mismatch, and atomic failure on broken final state. |
| Reversible publication (T6) | Decision 9a, Ruling 2, Gen 5, Gen 12 | Protect the read-only reference's asset under its identity for an Own and a removal followed by a creation in one group. Verify the refusal names the reference. Changing visibility and restoring the same binding follow ordinary replay rules. |
| Record fixtures (T10) | Decision 9a, Decision 39, R9, Record Opn 11 | `TRIAL-WORKING-ORIGINAL` begins with a verified imported working definition. A group that leaves it detached gives `not_by_the_rules` and preserves the verified revision and counter. A group that restores it before publication passes the association check. Run the journal recovery trial in a fresh process. Carry this check to the production acceptance below. |

## Agreement procedure

Compare the scoped clauses above to the ruled brief, verify both directions of coverage and verify each public operation against its saved fields. Read Gen 4/5/11/12 alongside Str 1–4 and the later rulings. In particular, a project list has one home, the counter has none of the four write shapes, deletion of starting docket 1 is permitted, and the working page format may cross dockets. The docket-local parent pointer and the project-wide working format pointer are distinct. Record alone stores the blob. Full E1 publication, independent implementation cases and release gates are separate milestones.

**Run on 2026-12-11, before the first Rust source was written.** The scoped coverage check found all 41 expected clauses in the source and in the four task rows. Each row names an acceptance case. All seven kinds had sequential kind numbers, sequential own-field and list slots, and the expected list shapes. The source comparison confirmed that removing docket 1 preserves its spent identity, that sharing a working format across dockets leaves page ownership intact, and that whole-state validation follows the last earlier-value check. The scoped plan can start. This result covers the foundation table and contract only.

## Production Record acceptance at step 3

- `REC-WORKING-ORIGINAL` verifies the same association with production Record groups. Save and reopen a verified import, then recover a group that leaves its working definition detached. Require `not_by_the_rules` and the exact previous state and ceiling, including when an earlier write in that group fits. Recover a group that restores the same original before publication and verify the accepted state. The foundation prototype supplies separate evidence for `TRIAL-WORKING-ORIGINAL`.

- `REC-ASSET-HISTORY` saves an asset, removes it, passes a checkpoint, then attempts to recreate the same identity with different bytes. Record must refuse the offending group, including an otherwise fitting prefix, and keep the verified document and spent ceiling. A legitimate Undo with the original fingerprint restores that identity.
- `REC-FIELD-OPEN` opens checkpoints and journal writes with populated fixed-empty fields. Each of the 24 field and kind combinations gives `field_not_supported`. A valid preceding state stays available. A first invalid checkpoint yields no editable document.
- `REC-INTERRUPTED-SAVE` opens from a fresh process after a cut in the header, body or seal. Check the last complete revision, any independent receipt and the bytes of the input file after recovery inspection.
