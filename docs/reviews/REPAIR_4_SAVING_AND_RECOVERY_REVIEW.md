# Independent planning review of Repair 4

**Claude Code (`claude-fable-5-2`) approved [Draft 4](../plans/REPAIR_4_SAVING_AND_RECOVERY.md) with no blocking items.**

| Question | Verdict |
|---|---|
| Saving and recovery investigation | Approved |
| Acceptance plan | Approved for all 18 cases and variants |
| Order relative to Repairs 1–3 | Approved. Start 4A first, run 4B alongside the relevant repairs, then 4C and 4D independently. |

Reviewed Draft 4 SHA-256
`cd0671c1d853337aceb1f933d01bd3074560ec7befc44120c2f5e5b9cc9cba1c`.
Codex checked the working file against the hash of the bytes supplied for
review. Claude approved planning only. No implementation, test facilities,
replacement policy, technical debt closure or release was authorised.

## Final review and cautions

Claude closed T4 and S2. John requested tests of **both** replacement options.
The ordinary desktop route remains unchanged. For the conversion control,
record that the free name stayed free until installation. In a separate
trial let another file appear or change after the final check but before
the [desktop rename](../../desktop/src/book/recovery.rs#L46). Claude warned
that the present code may replace it, even if the name was initially free.
Treat this as a priority for the baseline. A reproduced unsafe replacement
blocks acceptance on that route until a verified fix or a recorded restriction
with a safe exit. No loss has been reproduced in this review.

Claude also flagged the historical TD07 text. Keep its original warning as
history. The [register](../TECH_DEBT.md#defects) identifies the verified
grouped route and the separate title-only limit.

## What changed after Claude's first reading

Claude gave Draft 1 conditional approval on all three questions and withheld
R4.13 pending evidence. Its SHA-256 was
`1f797f1d12a6ae3eda94470cbae46a350f0e316592912927f5c6c188ecbda364`.

| Concern | Response in Draft 2 |
|---|---|
| B1 · Faults inside the real writer | Establish unmodified controls, then separately review test-only failure injection before changing behaviour. Compare identical controls and capture failures on the original paths. |
| B2 · Windows file identity | Exercise the desktop cases on Windows, including alternate names and links. Record platform differences separately. |
| B3 · Delayed results | Current saves are synchronous. Distinguish immediate matching from a future delayed-result trial. |
| B4 · Circular dependencies | Separate the common checks from R4.07, .08 and .09 which run with their respective repairs. |
| B5 · Uncommitted references | Identify the exact planning inputs below. Check for drift again before 4A. |
| B6 · Evidence for R4.13 | Supplied the original TD03 and TD07 entries, Record admission and grouped cases, Door repeated confirmation and title-only restriction. Included the original evidence and failure controls in the case. |
| B7 · Replacement policy | John requested tests of both options. R4.11 separates new-name-only installation from deliberate replacement with verified preservation. The decision remains open. General Record and fresh recovery keep the existing new-name rule. |

Claude also recommended distinct controls for templates, legacy files
and journals, a failed Open after the Close decision, and distinguishing
a harmless repeat check from repeating a command. Draft 2 includes these.
The mixed unsupported-field and incomplete-replay questions remain separate
from any authority to change behaviour.

## Second reading

Claude closed B1–B7, lifted the hold on R4.13 and accepted both proposed
R4.11 trials. Approval remained conditional on five further clarifications.
Draft 2 SHA-256 was
`cbeae33847a5da0f75b840c238d46cad440600986fc3e2ffd7832212fbd38735`.

| Concern | Response in Draft 3 |
|---|---|
| D1 · Reaching the writer from desktop tests | Specify a non-default Record test feature and verify absence from release builds. |
| T1 · Revision checks | Distinguish the expected revision on every append from extra project and report checks on a reviewed request with a basis. |
| T2 · After a successful mirror | Fail the single-name check independently and prove how a fresh writer handles two identical generations. |
| T3 · TD07 scope | Use the verified current register row for the tested grouped route. Keep the separate title-only restriction. |
| S1 · Acceptance | Require a pass or a fix and passing rerun. Keeping a route disabled requires John's recorded decision and a demonstrated safe exit. |

The third draft also checks for stale exports, retained previous copies,
whole-file observations after failure and platform limitations.

## Third reading

Claude approved the investigation design and closed D1, T1–T3 and S1.
The 17 cases outside R4.11 stood. Claude asked how to score the linked
legacy conversion case and whether withholding policy acceptance would
disable replacement. Draft 3 SHA-256 was
`0a004b2f7cf5a20ca085c70bd9c8ca277bd5d0f2ec0993b5e84f5c6769ad4969`.

* **T4.** Draft 4 scores legacy conversion by verifying a copy under a
  free name. In-place conversion is recorded separately.
* **S2.** Existing replacement stays live pending a policy decision.
  A reproduced safety failure on that path still stops acceptance.
  This planning choice leaves John's two alternatives open.

Draft 4 also separates R4.13 results, covers a Windows link query that
cannot run and makes explicit how far 4A can go before implementation.
The historical TD07 note is preserved alongside the current register row.

## Evidence and limits

Claude reviewed the complete specification and cases with selected source,
decision, debt and earlier test-plan excerpts. The review used Claude Code
in read-only print mode with tools disabled. Claude did not run tests or
independently reproduce a failure.

As a preliminary check, Codex ran the existing offline, locked Door and
Record library suites (113 and 259 passing) and six targeted desktop tests
covering failed backup, optional parts and recovery. The first desktop link
failed on debug information. A retry with linker debug output disabled
passed with incremental cache warnings. These 378 passing checks do not
establish the new 4A baseline. In particular, failure to create a backup
differs from failure **after** a successful backup. The cached writer risk
is a source finding awaiting reproduction. The new cases, real scanner
timings, power interruptions and interactive recovery were not exercised.

## Planning inputs

Main source `48e827182e92e74628a7e1024b5d2003d90b4eee`. Hashes cover
the working files as read, including local changes.

| Input | SHA-256 |
|---|---|
| [Repair 1](../plans/REPAIR_1_PAGE_COMMANDS.md) | `7e305266739f959a09c2df065153f76118b5642b1efdba42cee56d89fcd0569d` |
| [Repair 2](../plans/REPAIR_2_TECHNICAL_INSERTS.md) | `6833e93b9b7aeb9f40709f7ddb522c95d5d4e78973c05762c3c0d0d8f976a535` |
| [Repair 3](../plans/REPAIR_3_RESIZE_CANCELLATION.md) | `a8a9b449d97429b9a24448801f13a4ffb5879da4978fdaf545704022404f9efe` |
| [Shared contract](../plans/REPAIRS_1_TO_3_SHARED_CONTRACT.md) | `bf9c5f6ef3a785da3dd0c4cd7e25b1533817db09c22cc627ea3684018a9a2577` |
| [Repair groups](../plans/REPAIR_GROUPS.md) | `465724e6142ae8f1898e5855c5d69757671afd4dc27c2bff37bef04a96dffb8e` |
| [Technical debt](../TECH_DEBT.md) | `d53ba86a43ba1cee93899ae8f76e415ab34793ab383612ee7e6b880377756736` |
