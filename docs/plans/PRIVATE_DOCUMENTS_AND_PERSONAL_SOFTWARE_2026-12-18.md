# Private documents and personal software in Verity

**Proposal for owner review · 18 December 2026 · Baseline [9e51eed](https://github.com/DosesMakePoisons/Verity-Rebuild/commit/9e51eed6937ab3601c89874c878a3f7c3f45f7ab)**

John asked whether a person could build a useful application inside a document, connect it to outside services and still keep their personal information out of an AI agent's hands. The first design decision is who gets to see the inputs when someone asks for an answer.

**Recommendation.** Let Verity run the calculation locally. Give each caller permission to request a particular operation and receive a particular result. Require separate authority to change the document or send anything elsewhere. Keep editing, calculation and local automation usable offline with AI disabled.

This is a design proposal. Today's native saves have no project encryption. This document changes no file format, language rule, dependency or release requirement.

## A calendar a person can trust

Imagine downloading an appointment planner from a community library. Its author supplies the page design, forms and readable Docket source. You supply the appointments. You can inspect the logic, change it and continue using your copy offline. Installing the planner gives its publisher no access to your records.

| Request | Work inside Verity | What leaves |
| --- | --- | --- |
| “Am I free Tuesday at three?” | Check one approved half-hour slot in the selected calendar. | The authorized caller gets “Busy”. The title, attendees, notes and location stay private. |
| “Find a time next month.” | Check whether the approved time range and number of queries cover the request. | Decline a broader search unless the owner approves it. An entire availability pattern can be sensitive. |
| “Book Tuesday at four.” | Prepare a proposed appointment on a private revision. Show the owner the time and recipients. | The caller can receive a pending status. Saving and sending invitations are separate choices. |
| “Upload my calendar.” | Check the requested fields, recipient and purpose against the owner's permission. | Nothing by default. Prior permission to check a slot confers no right to export. |

The same idea works in reverse. A budget can request a public exchange rate using just two currency codes. Verity converts the balance locally. The provider sees the request, its timing and connection metadata. If even the currency pair is sensitive, offer a locally imported rate table.

## What Verity can promise

Assume the agent cannot capture the screen. A copied file, a background index, an accessibility service, an export or an overbroad API can still disclose information. [Meredith Whittaker describes Signal's experience](https://signal.org/blog/protecting-your-privacy/). [Android's accessibility documentation](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService) explains how an authorized service can obtain structured window content. Preserve assistive access and tell owners which system services sit outside Verity's control.

| Situation | Proposed protection and limit |
| --- | --- |
| Someone copies a locked project or backup | Encrypt and authenticate private contents. Keep usable keys separate. Document any exposed size, filename and timestamps. |
| A script, plugin or agent runs with restricted privileges | The host isolates execution and Door limits operations. A caller able to open plaintext files directly can bypass this arrangement. |
| A user unlocks a project | The trusted editor can process its contents. Existing restrictions on other callers remain in force. |
| An operating system or privileged agent can inspect the editor's memory or impersonate its user | Decrypted information and actions may be exposed. An ordinary application cannot independently guarantee secrecy in this situation. For stronger separation, evaluate keeping sensitive work on a separate trusted device. |
| A recipient already has an approved copy | Revocation stops future access through Verity. It cannot recall earlier disclosures. |

For mobile hosts, verify each platform's actual isolation and key controls against [Apple's sandbox](https://support.apple.com/guide/security/security-of-runtime-process-sec15bfe098e/web), [Keychain](https://support.apple.com/guide/security/keychain-data-protection-secb0694df1a/web), [Android's sandbox](https://source.android.com/docs/security/app-sandbox) and [Keystore](https://developer.android.com/privacy-and-security/keystore). Hardware protection can keep a key from being extracted while an authorized process still uses it.

For the current Windows app, test an ordinary second process running as the same user. [Windows AppContainer](https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation) is one possible way to restrict a helper. [User-scoped Windows data protection](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata) alone does not distinguish every application running under that account.

## One Door, different permissions

The [build guide](../BUILD_GUIDE.md) already puts reads and changes through one Door, keeps external services outside the core and supports offline use. Extend the existing parts in that direction.

| Part | Responsibility |
| --- | --- |
| Trusted native host | Establish the caller's identity, isolate untrusted code, control file and key access, display independent consent and handle locking. A caller-supplied actor name is insufficient. |
| [Door](../../crates/door/src/lib.rs) | Check every operation and its return value. Hand out the smallest useful view. Recheck permission and revision before releasing a result or accepting a change. |
| Document and Numbers | Keep stable identities, dependencies and exact local calculations. Reuse those dependencies when deciding what an answer reveals. Keep operating-system policy outside arithmetic. |
| Studio and the Docket | Explain requests in ordinary language. Preview edits and the exact information an outside recipient would see. Keep layout locks separate from access permissions. |
| Record and the storage host | Preserve grouped edits, replay and recovery. Protect private history and all durable copies. Keep active permissions and credentials outside the shared document. |
| Script host and external connectors | Isolate each run. Give it typed inputs and a limited set of operations. Keep credentials and network connections in trusted adapters outside the script. |

There is already a small example in [DocketGrant and DocketView](../../crates/door/src/scope.rs). A restricted caller can count format users in one Docket without receiving the page list or full capture. [Native caption exchange](../../desktop/src/book/assets/exchange.rs) demonstrates a narrow edit proposal. Neither establishes an operating-system security boundary.

## What a person approves

The document declares what it would like to do. Only the trusted host can grant the request. Keep the first choice short enough to read.

> **May Appointment Planner answer this scheduling request?**
>
> - **Who receives the answer** — Your scheduling assistant
> - **When** — Tuesday, 3 to 3:30 pm, local time
> - **Answer** — Busy
> - **Kept private** — Event name, people, location and notes
>
> **Choices** — Allow once · Decline

Offer a separate settings view for recurring access, with the recipient, permitted activity, time limit, recent use and a visible **Revoke** action. An accessible confirmation must work with keyboard and assistive technology. A document cannot draw its own trusted approval control.

Possible Docket wording for a future trial follows. This example requests access and cannot authorize itself. It adds no syntax to the [current grammar](DOCKET_GRAMMAR_2026-12-18.md).

```text
application: Appointment Planner

request: check availability
    calendar: selected calendar
    time: selected time
    share: free or busy
    with: scheduling assistant
    duration: once

request: propose appointment
    before saving: ask me
    before sending invitations: ask me
```

Bind each approval to a verified caller, script version, project, stable object identities, allowed operation, input bounds, output fields, recipient and expiry. One-use approvals also bind the exact request and revision. A recurring grant defines a narrow rule, checked again on each fresh revision. Reject stale, revoked, ambiguous or expanded requests. Copies, imports and package updates carry no active grant. Undo never restores a revoked permission.

## Protect the answer as well as the inputs

- **Derived information.** A chart based on private salary data inherits the restriction. So do totals, linked captions, accessible descriptions, search results, previews and exported formulas. Follow dependencies across Dockets and through conditions that change visible output. If the sources cannot be established, keep the result private.
- **Approved summaries.** Let the host implement a small set of reviewed summaries with fixed output forms. A script cannot label arbitrary text “safe”. Limit repeated and overlapping requests. A succession of narrow answers can reconstruct a private schedule.
- **External calls.** Approve the destination, operation, fields and frequency together. Fix where the request may go, including redirects. Check returned data before it reaches a script. Keep credentials, arbitrary URLs and raw network access out of document code. Receiving data never grants permission to transmit personal information.
- **AI.** Offer separate choices for local processing and sending selected material to a named provider. Show the actual outgoing selection. Treat model replies and instructions embedded in imported content as untrusted input. Enforce permissions outside the model, as recommended by [OWASP on excessive agency](https://genai.owasp.org/llmrisk/llm062025-excessive-agency/).
- **Actions.** Keep a draft private until accepted. Recheck the exact recipient and contents before dispatch. Undo can revert a local edit. An invitation already delivered remains delivered. After an uncertain send, show status and prevent silent duplicate delivery on retry, reopen or replay.

## Keep the file open and the content private

Publish a versioned description of the encrypted container and retain a documented way for an authorized owner to export a portable copy. Keep the existing open-file and reader-view tests for deliberately shared outputs. In private mode, encrypt or omit the plain reader view and companion files. A public export should contain only its approved content, without hidden inputs, embedded originals or deleted history.

Use an established, independently reviewed authenticated encryption implementation behind a narrow storage interface. Evaluate a separate key for each project, protected by user authentication and platform key storage. Keep recovery under the owner's control. Test moving to another device and loss of the original device before relying on device-bound keys. Make the consequence of losing every recovery method explicit. No algorithm, dependency or recovery scheme is selected here.

Protect the project journal, snapshots, script inputs and results, plugin working data, autosaves, backups, assets, thumbnails, indexes and recovery files. Review clipboard, printing, temporary files, crash reports, logs and system previews separately. Keep private values out of diagnostics and permission history. The [existing record fingerprints](../../crates/record/src/digest.rs) serve integrity checks. They do not conceal content.

On lock, stop new reads, cancel pending disclosures, invalidate temporary access, clear application-owned previews and release decrypted working data as far as the platform permits. Never silently fall back to a plain save. During a damaged-file recovery, verify each recovered portion before exposing it and report uncertainty to the owner.

## Proposed build order

| Existing milestone | Work and evidence |
| --- | --- |
| Alongside [D13](D13_CONTRACTION_AND_MEASUREMENT_2026-12-18.md) | Trace one linked story, its photo, preview and detached frame through history and recovery. Identify which copies contain private information. Continue C8b and shared measurements in their existing order. |
| Before wider live references | Exercise a private table feeding a graph, caption and reading output. Confirm that hidden inputs cannot escape through derived output, errors or stale previews. |
| Before the four-page alpha | Inventory saved, temporary and externally readable copies on Windows. Check the clipboard, indexes and crash recovery. Publish current limitations. Retain the existing Save As and scaled CAD checks. |
| Step 5 | Keep the [caption pilot](../briefs/SCRIPT_HOST_BRIEF.md) limited to selected inputs and one reviewed action, with no external grants. Prove a refused run changes nothing and reopening never reruns it. |
| Before the first outside service | Test a mock exchange-rate provider. Inspect exactly what it receives. Refuse extra fields, changed recipients, revoked requests and unexpected redirects. |
| Before offering private saves | Test lock, Save As, clean copy, reopen, wrong credentials, damaged data, failed writes, backup restoration and device loss. Obtain independent security review before making privacy claims. |
| Before personal apps and collaboration | Prove that two installed apps cannot read each other's records. Transfer a template without grants. Separately design and review end-to-end encrypted sharing, device enrollment, revocation and recovery. |

## First experiment and open decisions

Use fictional appointments in two Dockets. Start with the existing restricted count operation as a control. Give one test caller permission to ask about one slot and another caller no access. Observe the complete response, diagnostics, outgoing traffic and files created. Repeat after editing the appointment, locking, revoking, copying and reopening. The authorized answer should expose only availability. Every denied request should leave the document unchanged and reveal no appointment details. This experiment needs no cloud service or production encryption.

Before implementation, decide which projects should default to private storage, how owners recover keys, which recurring operations can run unattended and which Windows isolation guarantees can be demonstrated. Resolve these independently of the ongoing [Docket and publishing work](DOCKET_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md).
