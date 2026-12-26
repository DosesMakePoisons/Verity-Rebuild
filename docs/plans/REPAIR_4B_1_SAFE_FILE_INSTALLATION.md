# Repair 4B.1 · Protect both editions when saving a whole file

**Draft 4 · Proposal for review** · Main `48e827182e92e74628a7e1024b5d2003d90b4eee`
· First bounded repair within [4B](REPAIR_4_SAVING_AND_RECOVERY.md).
No implementation, product restriction or replacement policy has been approved by John.

## Publisher contract

Two editors choose Spring.v11. In [4A](../reviews/REPAIR_4A_BASELINE.md)
both got success. Just one new edition survived among the destination
and its archives. A previously free name failed too.

* **Save under a new name.** Only one editor may claim Spring.v11. The
  other keeps the entire live issue and sees “Spring.v11 was taken while
  you were saving. Choose another name.” Offer an editable suggestion
  such as Spring 2.v11. Let the editor cancel. Never switch to Replace.
* **Replace this edition.** Show the verified file, location, revision
  details and where the previous edition will be kept. Approval covers
  just that version. Save its exact bytes separately. If the file changes,
  “Spring.v11 has changed since you reviewed it. Your work is still open.”
  Offer another name or a new review. A stale confirmation cannot transfer
  to a different edition, even if the replacement looks identical.

Both options use the same exclusive installation for a free name. Only
the second permits a separate, conditional operation on an occupied name.
**Recommend the new-name route first.** Both policies are still under
consideration. Where conditional replacement is unproven, offer a fresh
name and explain why replacement is unavailable. This proposed restriction
requires John's recorded decision and demonstrated safe exit before rollout.
The current unsafe route remains blocked for acceptance. Nothing here
turns it off or grants permission to ship it.

## Evidence and boundaries

[Book](../../desktop/src/book/saving.rs#L66) selects journal append or
a whole copy largely by path. [Installation](../../desktop/src/book/recovery.rs#L46)
currently checks for a backup, preserves an existing occupant and uses
a replacing rename on ordinary copies. The [preservation check](../../desktop/src/book/recovery.rs#L89)
can finish before another save arrives. Current fresh recovery uses
a hard link, but releases the verified temporary file and uses cleanup
by name. A blind change of the final line would leave other risks.

Rust documents [rename](https://doc.rust-lang.org/std/fs/fn.rename.html)
as replacing an existing file and [hard_link](https://doc.rust-lang.org/std/fs/fn.hard_link.html)
as failing for an occupied new link. Windows [FILE_RENAME_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_rename_info)
supports refusing an existing name. Its replace flag cannot identify
the reviewed destination version. [ReplaceFileW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-replacefilew)
takes names and offers backup, with documented partial failure states.
It has no expected-version argument. [File sharing](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew)
can prevent a competing rename but releasing a protective handle before
a path-based replacement reopens the gap. No qualifying local Windows
replacement primitive has been established in this review.

[Record Wri 3–7](../briefs/RECORD_BRIEF.md#L1500) remain in force on
their governed routes. General Record whole saves, fresh recovery and
forced-fresh output always require a new name. Before any ordinary
desktop replacement, John must settle applicability and explicitly
amend the rule if it governs. Preserve file grammar and existing
journal semantics. Failed append recovery is a separate repair.

## Who decides what

| Owner | Input and obligation |
|---|---|
| [Dialogs](../../desktop/src/book/dialogs.rs#L48) and commands | Request ordinary Save, new copy, reviewed replacement or recovery explicitly. A filename, legacy Save or generic operating-system overwrite prompt cannot authorise replacement. A chooser cancellation has no disk effect. |
| [Book](../../desktop/src/book/saving.rs#L63) | Guard pending work, settle once, freeze the complete revision, session and attempt. Include document, Dockets, links, assets, both history directions, selections where stored, optional bytes, feature requirements and intentional removals. Retain the previous association, writer, digest, dirty flags and recovery status until confirmation. |
| Storage | Own file identity, exclusive staging, validation, preservation, installation, cleanup and inspection. Accept a new-name request or a single-use replacement authorisation. Return typed evidence for this attempt, target, archive, backup, leftovers, finish steps and observed revision. Report which step failed. Keep system errors. |
| Book and presentation | Match evidence to the active attempt before adopting a destination. Report the outcome and surviving work. Suppress stale success text. A failed Save on Close or Open leaves the current issue open. Retry only storage for the same complete revision. A later edit needs a new attempt. |

**Intent at the chooser.** The desktop chooser currently returns only a
path. Treat ordinary Save As as a request for a new copy by default. On
return, classify once. A free name binds this attempt irrevocably to 2A.
An occupied name ends that new-copy attempt. It can only lead to a
separate review with new authorisation under the occupied-name policy.
An unknown result refuses. Never interpret a file arriving while the
chooser is open as a replacement decision. Forced-fresh requests stay
exclusive regardless of the chooser. For the isolated step 2 trial,
exercise the free-name binding and explicit new-copy entry. Existing
occupied dispatch is a known unsafe baseline until step 3. Deploy the
complete chooser behaviour only with steps 3 and 4. Suppress or reword
any native overwrite prompt so it cannot suggest approval of replacement.

**Routing.** Save to the verified current journal continues through
RecordSession. For Save As selecting that same journal, explain and
offer ordinary Save explicitly or choose another name. Never reinterpret
a new-name collision as permission to append. Refuse ambiguous aliases.
A legacy original remains intact on conversion under a new name.
Conversion in place needs the full replacement contract. Revalidate
the source when converting, including its original identity and bytes.
If a source changed or is inaccessible, refuse the ordinary operation.
Keep recovery of synchronised live work to a distinct fresh destination
available without claiming to have verified the damaged original.
A template has no predecessor. Existing backup-opening rules still apply.

## Storage contract

### 1. Prepare once

Bind the intended folder by identity. Use a proven stable folder context
and reject paths where ancestor or junction changes could redirect the
source or install an unintended file. A path-based link alone cannot pin
ancestors. Recheck parent, temporary and target identities through the
operation and at adoption. If stability cannot be established, refuse
before writing. If evidence is lost after installation might have begun,
classify as possibly installed, preserve all candidates and never adopt. Validate destination and reserved sibling names
against the source, its backups and any other protected input. Refuse
unresolved aliases, redirected folders, unsupported storage or a conflicting
.bak. Qualify a local Windows filesystem first. Do not infer support on a
network share, synchronised folder or different volume. Recheck under the
same protected context. Cooperating writers may be serialised for usability.
Safety must also hold for an independent writer outside Verity.

Use a fresh, exclusively owned temporary file beside the destination.
Write the entire inventory, finish the file, verify the complete bytes
and replay the intended publication. Keep ownership through installation.
Prefer a small shared storage operation based on [Record staging](../../crates/record/src/write/staging.rs#L31)
after proving its assumptions for the desktop. Keep platform details out
of Book. No new file format, journal command or unsafe code. No deletion
of a path merely because its spelling still matches the temporary name.

**Candidate NTFS proof for the isolated trial.** Open local directories
from a stable volume root down to the chosen parent, one component at a
time, using safe Windows OpenOptionsExt with FILE_FLAG_BACKUP_SEMANTICS
and FILE_FLAG_OPEN_REPARSE_POINT. Reject reparse points and ambiguous
roots. Hold directory handles without delete sharing through adoption.
Use the safe [winapi-util 0.1.11 file information API](https://docs.rs/winapi-util/0.1.11/winapi_util/file/fn.information.html)
with the open handles. The desktop lockfile already includes it transitively.
Review direct use as a Windows-only dependency before building. Compare
volume and [file index](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/ns-fileapi-by_handle_file_information)
for the original handles and independently reopened names, including
the verified staged file and installed target. Check attributes and
link count too. IDs can be reused. Never infer the same generation from
an ID alone or use a dropped handle as proof. Verify bytes separately.

Treat this as a hypothesis to test, including compatibility of handle
sharing with linking, verification and cleanup. In F05 try concurrent
ancestor moves, junction changes, redirection during linking, name
reuse and changes during the handoff to the verified destination.
Include pre-existing conflicting directory handles. Refuse before writing
and report observed refusal rates. Require documented protection and successful tests. If this mechanism
cannot prevent misdirection, reject that route and review a stronger
handle-relative operation before enabling it. A matching final path
alone could miss a change and reversal. Do not weaken the exit criteria.

### 2A. Install only if free

For the Windows trial use an owned same-folder temporary file, an exclusive
hard link to the destination and handle-owned temporary cleanup. Prove
the source name still identifies that file while linking and the target
survives closing the staging handle. Start with local NTFS. For FAT,
exFAT or any volume without proven [hard-link support](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-createhardlinkw),
require a separately reviewed non-replacing move with the same guarantees
or offer a qualified volume. Record and obtain approval for restrictions. An alternative
needs equivalent verified no-replace semantics. The actual link or move
is the deciding operation. A collision ends this attempt even if the
occupant immediately disappears. Do not archive an unexpected arrival,
copy over it, truncate it, delete it or fall back to replacing rename.
An occupied suggestion is another collision. Only proven temporary-name
collisions can retry automatically with a fresh temporary name.

For failed Windows link attempts reserve “taken” for the observed explicit
collision ([error 183](https://learn.microsoft.com/en-us/windows/win32/debug/system-error-codes--0-499-)).
Preserve the operation and raw code. Access denied and a name pending deletion can both appear as error 5.
Use one ambiguous refusal message for both. Never say “taken” or retry.
When installation itself is uncertain use the inspection route in section 3. Classify errors by operation. Exclusive temporary
creation can independently establish a collision (CREATE_NEW error 80).
Never infer a winner from access denied.

### 2B. Replace only if still the reviewed edition

**Scope now is the refusal and fallback.** The following positive contract
is the test target for a future provider review. It is withheld from
implementation and release. No suitable desktop provider is assumed.

A qualifying storage provider must make this single decision when it
commits the change, **install only if the exact reviewed object and
generation still occupy the protected name**. A provider could offer a
conditional commit against an immutable version identifier, or continuous
enforced exclusion covering the file and directory entry through that
commit. Require evidence for the actual filesystem and operation before
enabling it. Otherwise return “Replacement unavailable here” before
mutating the destination or creating an archive. A second read, a process
lock, timestamp, ordinary rename or post-write comparison cannot supply
that guarantee. Moving the original aside first leaves a crash window
and is outside this proposal.

1. Open and verify a supported regular file. Bind the review to session,
   source and intended revision, parent and leaf, stable occupant identity,
   protected generation, byte length, whole-file digest and archive plan.
   Show enough details to distinguish editions. Require explicit consent.
   Invalidate on any change, cancellation, failure or reuse. Never carry
   this permission through a restart. Refuse unreadable or unrecognised
   originals, shared names and reserved destinations.
2. Re-establish proof of the same generation and bind it through commit.
   Preserve the exact original under a distinct exclusive previous-edition
   name using 2A, including successful finish and independent verification.
   Protect this archive through replacement. Keep it separate from the
   journal's .bak. A taken archive name or failed preservation stops the
   replacement. Keep and report any surviving archive.
3. Submit the prepared file with the expected generation. If the target
   changed, vanished or was recreated with identical bytes, refuse. No
   create-on-missing fallback. The original remains at its name until
   the protected commit or an independent change. On success the new
   revision and its verified predecessor both remain available.

A simulated provider can prove how Book reacts to these outcomes. It
cannot qualify a filesystem. Without a proven provider the replacement
success cases stay blocked, even if every refusal and fallback works.

### 3. Confirm or preserve

* **Refused before installation.** Keep the live work and prior session
  state, including previously clean status when appropriate. Identify any
  verified archive already made. Offer a distinct new name. Never call
  mark_saved for the refused attempt.
* **Installed and verified.** Establish the installed identity, complete
  replay, digest, expected history and required finish evidence. Verify
  the old edition when replacing. Check no conflicting .bak appeared and
  the destination is safe for subsequent append, including single-name
  status. Only then switch the matching session, release the previous
  writer and update its baseline once. Preserve newer work as unsaved.
* **Possibly installed or not ready for use.** A late .bak, lost handle,
  unverified target, uncertain folder finish or unresolved shared name
  stops adoption. Report what is visible separately from what is durable.
  Inspect again using fresh evidence under Wri 6. Warn after a known
  failure even if verified. Never infer durability from a successful read.
  Keep live work, archives, both disk generations where present and
  any unresolved copies. Never restore over another writer or blindly
  repeat the operation. Offer a fresh rescue to a separate name.

Reserve and recheck .bak separately. Exclusive installation of one name
does not atomically reserve its sibling. If both names cannot be protected
together, a detected late conflict must stop adoption and further writes
there. Subsequent appends still validate the primary and backup under
ownership. TD08 remains a prerequisite for any claim about Windows
folder durability. A later external change must be detected before the next
write. A successful save describes the verified revision at confirmation.

## Acceptance tests

Use disposable files only. Preserve [4A](../reviews/REPAIR_4A_BASELINE.md)
as the comparison. Run each listed variant beside a normal control. For
each, capture both callers' results, effective messages, enabled choices,
active associations, writer state, saved hashes, both dirty flags, complete
history and exact bytes of every source, destination, archive, backup and
temporary file. Compare independently after reopening. A passing test must
assert the required outcome. An unobserved race or unsupported facility is
inconclusive and fails the applicable gate. A proven refusal on an
unsupported volume can pass its refusal test only. Keep the existing recovery and history cases.

For F03 and F10 record both preparation completions before either commit
attempt. Use an independent coordinator to release the contenders after
that barrier. When a provider serialises the final protected section,
prepare both snapshots and authorisations first, then race to acquire it.
Record the actual order at the protected operation. A run without proven
overlap is inconclusive and fails its gate. Include an independent process outside the
cooperating writers. For F12 require the provider's documented guarantee
as well as crash and observer trials. Samples alone cannot prove continuity.

| ID | Trial and required result |
|---|---|
| F01 | Template, ordinary Save As, legacy conversion to a distinct unused name and recovery copy. Verify every part, reopened Undo and Redo, edit again, save, exact first .bak generation and unchanged save with no extra record. Compare the legacy original byte for byte. |
| F02 | Start with a free name. Pause immediately before installation and let another writer claim it. Repeat with a pre-existing occupant and with identical bytes. Refuse without archiving the arrival. Assert “taken” for link error 183 and one shared ambiguous refusal for error 5, whether denied or pending deletion. Never retry automatically. Preserve raw codes. Confirm that cancellation or declining the suggested name changes nothing. |
| F03 | Race distinct A and B from the 4A fixtures using two Books and separate processes. Both request new at one free name. In step 2 use explicit new-name requests at the storage boundary for occupied variants. In step 4 also exercise actual occupied dispatch under the ruled policy. On a healthy volume exactly one succeeds, the other stays on its original path with its own work. At an occupied name both refuse. Include a non-Verity writer, winner disappearing and another writer arriving before confirmation. Never report success for displaced or unverified work. |
| F04 | Select the current journal, another name for the same file, an original after opening its backup, backup spellings and aliases, linked files, redirected folders, short names, streams, trailing dots and spaces. Only explicit ordinary Save may append to the verified current journal. Refuse unsafe destinations and preserve both sources. |
| F05 | Change the source, move the parent, introduce .bak before installation, between install and adoption and before the next append. Test conflicting, torn and unrelated siblings. No overwrite or false adoption. A changed folder after possible installation requires inspection and no adoption. A late conflict preserves installed bytes and names and blocks further changes there. |
| F06 | Deny creation, collide on temporary names, fail writing, sync, readback and replay separately. Change or reuse the temporary name. No partial target, cleanup of another owner's file or retry on ambiguous denial. Check CREATE_NEW collisions separately from ambiguous denial. Prove handle-owned cleanup, target survival and refusal on unsupported volumes with a separate qualified-volume exit. Test real FAT and exFAT volumes before claiming coverage. |
| F07 | Interrupt before install, at commit, after install, during cleanup, folder finish, inspection and just before adoption. Restart independently. Inspect both generations and leftovers. No guessed rollback, duplicate install, append via shared names or durability claim from visible bytes. Test an independently replaced target after installation. |
| F08 | Verify visible Save, Save As, Close and Open messages after failure and cancellation. No misleading native overwrite prompt. Start clean and dirty, with available Redo, pending Docket input, drag or unresolved resize. Preserve applicable guards and earlier work. No stale “Saved”, false close, session switch, replay or premature durability claim before TD08. Retry to a fresh destination and verify both history directions. |
| F09 | For explicit replacement cancel, refuse a generic dialog response, replay a used confirmation, change the intended issue and swap the destination with different, same-length and identical bytes. Include change then restore, deletion and recreation. Require a fresh review or safe refusal, preserving the current occupant. |
| F10 | Race two approvals for O against each other. With a qualified provider exactly one succeeds, retains O once as its verified predecessor and installs its own edition. The second cannot replace the winner. Account for any additional archive prepared before refusal. A later separately reviewed replacement of the winner must preserve that winner too. |
| F11 | Fail every archive step including occupied archive name, wrong verification, lost protection and folder finish. Change the target after archival but before commit. Preserve all existing files, identify any created archive and refuse stale replacement. Inject uncertain commit and inspect without repeating. |
| F12 | On a qualified provider exercise deliberate ordinary replacement and conversion in place. Verify O exactly at the archive, complete new revision at destination, subsequent normal journal Save and correct .bak. Crash before and after commit. Confirm no interval with a missing or partial destination caused by Verity. |
| F13 | Without conditional support, without a ruling and on unsupported volumes, refuse replacement without touching the occupant. Show why. Demonstrate the fresh route on a qualified destination. General Record and forced-fresh callers never gain replacement authority. Test the refusal in isolation before any routing decision. |
| F14 | Re-run the losing session's next Save, Undo, Redo and new copy. Check both editions. Inject a late confirmation after another edit or session change. No old result clears newer work or redirects the session. Verify the winner independently after all retries. |

### Caller coverage required with F04 and F13

Map and exercise each route through its actual dispatcher, including
menu, shortcut, native chooser response, Close, Open, backup opening,
legacy Save, caption, detail, package example and verification. Inspect
the call graph and record which storage operation was invoked. Unreachable
variants require source evidence. In the free-name change prove every
new-name request always reaches exclusive installation or refuses, even
if the destination becomes occupied before dispatch. Run the occupied-name
cases separately against the refusal proposal. Before any integrated
release prove that no whole-file caller can reach an unconditional replacing
rename, including via a retry or fallback. A remaining live legacy path
fails that release check. Include existing journal append as a control.

## Delivery and stopping points

1. Convert observations to deterministic tests at the actual installation
   boundary, with an unmodified control and independent real-file races.
   Use separately authorised test facilities as specified in 4A. Preserve
   the existing in-place conversion test as historical evidence and split
   its two policy expectations explicitly before changing behaviour.
2. **Free-name change first.** Review ownership and exclusive installation
   separately. Test with explicit new-name intent fixed before discovery,
   including [caption](../../desktop/src/book/assets/exchange.rs#L59),
   [detail](../../desktop/src/book/detail.rs#L225), [package example](../../desktop/src/book/package/install.rs#L70)
   and [verification](../../desktop/src/book/verification.rs#L31).
   Require F01–08, F14 and relevant R4.01–06 and R4.10–12 evidence for
   the affected free-name paths. Test F13's qualified-volume exit here.
   Evaluate this independently while replacement is undecided. **Step 2
   cannot ship alone.** Its sole claim is that an explicit new-name
   attempt cannot replace an occupant. An existing legacy caller can
   still displace the winner until the integrated release checks pass.
   It cannot declare the entire Save As route safe. An arrival during a
   new-name attempt must never divert to the old replacement path.
3. **Occupied-name change separately.** Design and test F13 refusal in
   isolation. Before changing live occupied-name behaviour obtain John's
   recorded restriction with a demonstrated fresh exit, or his policy
   ruling, John’s explicit Wri 3 applicability ruling or amendment,
   and a separately qualified replacement provider meeting F09–12. No ruling means no deployment of an occupied-name change.
   Leave the reproduced defect open until addressed. No user action is
   inferred from review of the plan.
4. **Integrated release.** Require both scopes resolved, the full caller
   check and applicable tests including F13 on real routes. A recorded
   restriction leaves successful replacement unqualified. Keep F09–12
   success variants blocked until real provider proof and new review.
   Record exact support by route and volume. Keep the independent
   failed-writer issue and all other 4A stops in force.
