# CL23 · Save confirmation and final assembly

23 December 2026 · Second follow-up to the [assembly review](CL23_ASSEMBLY.md). John requested numbering first. Claude approved the [numbering correction](CL23_NUMBERING.md) before work began here. The approved tree matched all 1,457 files at b40f24e64379ce4871b0fcd5fc091fe7dce5ab8adaf73d7845ba24694ae28d4d. The archived comparison preceded edits.

## What happens when a copy is saved

A reader can keep the temporary name visible after Windows has linked the new copy, even when the link count already reports one. The old immediate inspection refused a sound copy. That failure mode is reproducible. What caused the two earlier intermittent delays remains unknown. No antivirus setting changed and no live scanner is assumed.

[Installation](../../desktop/src/book/recovery/installation.rs) remains the sole owner. PUB-35 creates the file once at a free name and retains the witness. PUB-136 checks temporary cleanup in `released` and confirms the destination. The first check is immediate. If the entry could still be pending, the six requested pauses are 1, 2, 4, 8, 16 and 32 milliseconds. The 63 ms total bounds requested sleep. Scheduling and file operations can add time.

- The temporary name is never removed by a retry. Only a missing name permits the next step. A same-size file at that name alone cannot establish identity. An entry still present at the limit means refusal. Inaccessible names fail closed.
- Creation, writing, linking, error injection and adoption are never retried by this change. The witness keeps the file identity alive. The final restrictive handle must identify the staged file with exactly one link. Contents must match the verified journal. Directory and backup checks still apply before Book can change association.
- A refusal can leave a copy on disk. The old publication stays associated and edits remain available. Later cleanup does not silently adopt the refused copy. Use a fresh name. See the [caller and recovery routes](../plans/book-magazine/audit/routes.md).

## Evidence

Claude Opus authored the [five tests](../../desktop/src/book/recovery/failures/delayed.rs) and implementation in separate sessions. Codex applied and checked both. The sibling folder verity-rebuild-worktrees/cl-23-save contains casesS, buildS, before.zip, archive.log, tests-first.zip, red.log, moved.log, commands.txt, focused.diff, actual.diff and verify.log.

- The original selection passed 74. Codex replaced two explicit test panics with assertions after lint. Before the production change the short delay and altered-target cases failed, and 77 passed. The controlled reader holds the real temporary file across the first inspection. The final selection passed all 79. Cleanup at inspection two allows Save As. Persistent delay refuses at seven. An occupant survives unchanged. In-place modification and replacement both refuse. An injected inspection error returns before observing the name.
- Six loaded runs each passed the two historically intermittent cases and all five new ones. The same ordinary release executable passed 963 cases at eight workers and two more runs at default concurrency. Five timing checks ran alone. All 963 earlier names remain, giving 968 with the additions. Development passed 651, journal-enabled release 714, and standalone 23. Studio passed 292 and Record, Door and CLI passed 384 per profile. Counts overlap.
- The compatibility runner initially found two executables. The older one matched the previous evidence byte for byte and was set aside. The current executable passed all ten exercises. All 18 publishing comparisons including five refusals passed. Five historical publications and the reopened sheets and preview variants matched. CLI journal and backup bytes matched. All 16 numbering pairs still agree.
- Strict lint, touched formatting, maps, manifest boundaries, launch, binary and source checks passed. All 431 recorded writes matched the preceding build. Of 176 compiled desktop decision comparisons, 172 matched exactly with the same four documented exceptions. The inventory covers 468 publishing paths. The broader index covers 890 sources, 7,831 definitions, 185 decisions and 46 Book fields.
- The [assembly audit](../plans/book-magazine/audit/assembly.md) still records dependencies on the sample and legacy format. This closes the two technical findings only if independently approved. Book and Magazine product work and project creation remain paused. No dependency changed.

## Independent review

Claude Opus approved the reviewed inputs in reviewS.json. Codex recalculated the manifest before recording the verdict.

> **APPROVE SAVE AND CL23 DONE.**

The test count for numbering is nine named cases. The separate comparison checks 16 label pairs. The review combined those counts in one sentence. The delayed cleanup ran on the S drive. The Windows delete-pending error 303 branch was not exercised. Access denied still refuses immediately. The repeated runs support the controlled result but cannot establish a rate of intermittent failures. This verdict covers CL23 alone.

~~~text
Slice: CL23
Final inputs SHA-256: a62524a98b418cbfecbae7b068942b4ce579226d312002ea71939bdaac5fc8a6
Claude decision: Approved
~~~
