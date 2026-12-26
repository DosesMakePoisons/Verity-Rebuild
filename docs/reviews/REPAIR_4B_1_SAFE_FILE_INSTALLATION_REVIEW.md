# Independent planning review of Repair 4B.1

**Claude approved the [Draft 4 proposal](../plans/REPAIR_4B_1_SAFE_FILE_INSTALLATION.md),
acceptance plan and order of work.** Both third-reading conditions are closed.
Main source `48e827182e92e74628a7e1024b5d2003d90b4eee`.

Reviewed Draft 4 SHA-256
`26746e82bffb1a05cc3f4e60b007ed2abb2d2438f64d61f2a6a28cdfe3462608`.

| Question | Final verdict |
|---|---|
| Exclusive installation and occupied-name fallback | Approved for planning. Trial exclusive publication on a qualified location. Refuse unsupported replacement and offer another name. |
| F01–14 acceptance plan | Approved. Successful replacement scenarios in F09–12 are future requirements only. |
| Order and release limits | Approved. The free-name change cannot ship by itself. |

**No Windows replacement implementation is qualified.** Claude's final
clarification of step 3 gives two ways to resolve the occupied-name route.

1. John records a restriction after seeing a demonstrated safe exit to a
   fresh name. This option needs no replacement provider.
2. John chooses explicit replacement, settles whether Wri 3 applies and
   amends it if required. A separately reviewed provider must then prove
   a protected conditional commit and pass the relevant tests.

Neither decision has been made. General Record and fresh recovery retain
their new-name rules. TD08 still limits durability claims. This record
does not close the 4A finding or the independent journal retry issue.

## Scope of the review

Claude Code (`claude-fable-5-2`) reviewed the full proposal and test
specifications in read-only print mode with tools disabled. The review
included excerpts from the 4A baseline, Repair 4, Record decisions,
desktop saving, recovery and dialogs, Record staging and journal code.
Claude did not execute tests, verify platform guarantees or approve
implementation. Codex checked the reviewed file hashes and the source
revision. The earlier reproduced failures remain open.

| Input | SHA-256 |
|---|---|
| [4A baseline](REPAIR_4A_BASELINE.md) | `c9740a3a71532862cb56c8a40260c4aafde316d101dae2daf7c9850abb346608` |
| [Repair 4 Draft 4](../plans/REPAIR_4_SAVING_AND_RECOVERY.md) | `cd0671c1d853337aceb1f933d01bd3074560ec7befc44120c2f5e5b9cc9cba1c` |

## First reading

Draft 1 SHA-256 was `c2e2564631fcb5d58376603de23f82b9742ddbfafa168bed9aa1a6716a5e65bd`.
Claude gave conditional approval for exclusive installation and testing,
accepted refusal of unsupported replacement and withheld approval of the
order and of any positive replacement operation.

| Concern | Revision in Draft 2 |
|---|---|
| B1 · Folder changes | Require a stable folder context and check identities again. A possible installation with lost evidence cannot be adopted. |
| B2 · Unsupported volumes | Qualify local NTFS first. Offer a qualified folder or separately prove a move that cannot replace. |
| B3 · Race evidence | Coordinate contenders after preparation and record overlap. Treat a missed race as inconclusive. |
| B4 · Whole-file callers | Test every dispatcher and trace the call graph for any remaining unconditional replacement. |
| B5 · File errors | Distinguish a confirmed link collision from access denial and uncertain cleanup. Preserve actual system errors by operation. |
| B6 · Order | Assess free-name installation separately. Resolve occupied names before integrated release. Require an explicit decision for a restriction and prove the exit first. |

Claude identified moving the original to an archive and then claiming the
vacant name as a possible separate design. It leaves an interval in which
a crash could leave the publication missing from its original location.
It fails the continuity requirement for replacement and remains outside
this proposal. A filesystem's positive replacement capability needs its
own evidence and independent review.

## Second reading

Draft 2 SHA-256 was `689f6aea2dd4dda2605fcf83a0019648d1b1a31cdb7341bdcbb986250a5960a9`.
Claude closed B1–B6, approved the refusal and fallback boundary, and
accepted F09–12 as requirements for a future provider. Five conditions
remained on the new-name change, test plan and ordering.

| Concern | Revision in Draft 3 |
|---|---|
| C1 · Intent | Classify at chooser return. A new-copy request can never become replacement by discovering an occupant. |
| C2 · Folder identity | Name the local NTFS experiment, held directory handles, safe file identity API and the circumstances that disqualify it. |
| C3 · Inconclusive tests | Missing proof fails the applicable gate. |
| C4 · Occupied variants | Test explicit new-name intent at the storage boundary first and real occupied-name dispatch during integration. |
| C5 · Release | The exclusive change can be tested independently but cannot ship alone. |

Codex checked the existing desktop lockfile and installed source of
winapi-util 0.1.11 for the proposed handle information calls. Adding
direct use would need dependency review. The presence of the API alone
cannot prove stable folder identity or safe installation.

## Third reading

Draft 3 SHA-256 was `9ccb9a31ac241a8986ce23255e59eb5c10a7ac99b102d4e5874b8641673034d6`.
Claude closed C1–C5 and approved the trial design and fallback. Draft 4
addresses the remaining test and ordering conditions.

* F02 treats Windows error 5 as one ambiguous refusal. Access denial
  and a name awaiting deletion can look alike. Neither proves the name
  was taken or permits an automatic retry.
* Step 3 requires John's applicability ruling or an amendment where
  Wri 3 governs. There is no implied exception for the desktop.
* Verify prompts, measure directory-sharing conflicts and use real
  volumes for support claims. Held handles, folder identity, link
  creation and survival after temporary cleanup remain trial questions.
