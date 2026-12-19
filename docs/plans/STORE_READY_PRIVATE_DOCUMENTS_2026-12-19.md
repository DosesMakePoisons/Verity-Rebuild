# The smallest private-documents app the app stores will accept

**Proposal for owner review · 19 December 2026 · Baseline 9e51eed, and `verity-app-trial` as it stands (no commits yet)**

John asked for the simplest version of [private documents and personal software](PRIVATE_DOCUMENTS_AND_PERSONAL_SOFTWARE_2026-12-18.md) that can pass the app store standards. This proposal reads that as Apple's App Review Guidelines and Google Play's developer policies, both read on 19 December 2026. The Microsoft Store was not checked.

**Recommendation.** Build one app from `verity-app-trial`. It holds one kind of private document, a budget. It runs one script, compiled into the app. The script asks a public exchange-rate service for one rate and sends nothing but two currency codes. Verity then converts the balances on the device. The app downloads no code, has no accounts or analytics, and runs no server. It adds no encryption of its own and relies on the platform's protection for stored files. Nothing personal leaves the device, so both stores' privacy forms can say that no data is collected.

This is a design proposal. It changes no rule of the build guide, no brief and no code. The trial folder stays outside the workspace, and nothing in it becomes product code without a ruling (H14).

## What a person does

1. They open the app. A sample document, "Trip budget", shows three balances in euros, a total and a reading currency of US dollars. No rate has been read yet, so the dollar total says so.
2. They tap **Update rate**. The first time, the app's own sheet asks for leave. A document cannot draw this sheet.

   > **May Trip budget read an exchange rate?**
   >
   > - **From** — the exchange-rate service named in the privacy policy
   > - **Sends** — EUR and USD
   > - **Does not send** — your balances, names or notes
   >
   > **Choices** — Allow once · Allow for this document · Decline

3. The trial run reads the rate and shows the new dollar total. It changes nothing yet. They accept, and the rate and the total become one record, which one Undo takes back.
4. Offline, the document still opens and edits. The dollar total keeps the last rate and shows the date it was read.
5. **Settings** lists each grant with its document, its service and a **Revoke** button. Revoking stops future reads and leaves earlier records in place.
6. Reopening the document never runs the script (C8).

## What each store rule asks, and the answer

| Rule | What it asks | Answer in this version |
| --- | --- | --- |
| Apple 2.5.2 | An app may not download or run code that adds or changes features. The exception is narrow and for teaching. | The only script is compiled into the app. The app already does this: `include_bytes!` in `app/src-tauri/src/lib.rs`. A document from elsewhere carries values and records, never code that runs. |
| Apple 4.7 | Add-on software is allowed as HTML5 and JavaScript mini apps, games, chatbots and plug-ins, under rules 4.7.1 to 4.7.5. | Not used. This version offers no add-on software. WebAssembly packages are not among the kinds 4.7 names. |
| Apple 2.3.1 | Every feature is described specifically in the notes for review. | The notes name the script, the one service, the grant sheet, Revoke and the sample document. No account is needed to review it. |
| Apple 5.1.1 (i) | A privacy policy, linked in App Store Connect and inside the app. | One short page. The developer collects nothing. One outside service receives two currency codes, the device's network address and the time of the request. Grants stay on the device. Deleting the app deletes them. |
| Apple 5.1.1 (ii) and (iii) | Consent before collection, an easy way to withdraw it, and only the data the core function needs. | The developer collects nothing. The grant sheet comes before the first read, and Revoke withdraws it. Only the two codes are sent. |
| Apple privacy label | Apple's definition leaves out data sent with a request and not kept. | "Data Not Collected", if the chosen service's terms say it keeps no record of requests. Otherwise list what it keeps. |
| Apple privacy manifest | Since 1 May 2024, Apple refuses an upload that uses a required-reason API without stating why. | Write the manifest from what the built app actually calls: Tauri, the web view and the Rust crates. Check the first upload's email from Apple. |
| Apple export compliance | `ITSAppUsesNonExemptEncryption`. Encryption built into the operating system, such as its HTTPS, is exempt. Proprietary encryption is not. | No encryption of Verity's own. The trial reaches HTTPS through rustls and ring, not through the operating system, so answer App Store Connect's questions for that and keep the answer here. Owner's decision 5 offers the other way. |
| Google Play, Device and Network Abuse | No executable code downloaded from outside Google Play. Code run by an interpreter with only indirect access to Android is excepted, and it must not open a way to break Play's policies. | Nothing is downloaded. wasmi would fall under the exception later, and any package it runs would then carry that duty. |
| Google Play, User Data and Data safety | A privacy policy and a Data safety form. A transfer the user starts and expects is not "sharing". Data handled only in memory for one request is not shown on the listing. | The form says the app collects and shares no data. The one transfer is started by the person, holds no personal data and is kept by nobody on the developer's side. |
| Google Play, use of other services | An app may not use a service against that service's terms. | Frankfurter's page says use is free, including in paid products, with no key and no quota, and that the European Central Bank's figures stay under the bank's own terms. Read the bank's reuse terms before submitting. The trial's weather script uses Open-Meteo, so check whether its free use allows a distributed app before the weather script goes into a store build. |
| Google Play, target level | From 31 August 2026, new apps and updates target Android 16 (API level 36). | The Tauri Android build targets API level 36. |
| Google Play, testing | A personal developer account created after 13 November 2023 must run a closed test with at least 12 testers for at least 14 days before going to production. | Plan the closed test, or publish from an organisation account. Owner's decision 4. |

## What the trial must change first

These come from reading the trial's code on 19 December. The last four come from its README. Changes 1 to 3 were made in the trial the same day.

1. **Done: a script gets only the inputs it declares, and writes only the values it declares.** The run passed every input in the document to the script, so a budget's balances would have reached a rate script that needs only two currency codes. It also accepted a written value of any name, so one script could overwrite another's. Now each module carries a `verity.declaration` section (`crates/sandbox/src/declaration.rs`). The run is given only the declared inputs, its record lists only those, and any other read or write ends the run as `input_not_declared` or `value_not_declared`.
2. **Done: a read is exactly one declared address form.** `Grant::covers` checks only the host and a path prefix, which left everything under the path and the whole query to the script. The grant keeps that ruled form. Every read must now also be exactly one of the script's declared forms (`Form` in `crates/broker/src/request.rs`): the same host and path, and the same query fields in the same order, each fixed text or a declared input's value. Anything else is `address_not_declared`, refused before the broker is asked. The question of leave names what the read would send, so the sheet's "Sends" line is true by construction, not by trust in the script.
3. **Done: the rate script.** `guests/rates` in the trial, 3,169 bytes, written like the weather script: no floating point, decimal text from the answer straight to the document. It declares the inputs `currency` and `reading_currency`, the values `rate` and `rate_date`, and one address form, the European Central Bank's rate through Frankfurter (`https://api.frankfurter.dev/v2/providers/ecb/rates?base={currency}&quotes={reading_currency}`). The budget's balances are inputs it does not declare, so it is never given them. It refuses a currency that is not three capital letters before any read, and an answer for other currencies, with no date, or with a rate in exponent form. A document's value is decimal text, so the date is kept as eight digits, such as `20261218`. It converts nothing: Verity's own working does that, so the rounding is named once. The trial's command-line tool makes the sample with `verity-trial new <file> budget`. The window still runs only the weather script.
4. **Every script the app runs is compiled into it.** The window already does this. Keep a list of the fingerprints of the bundled scripts, and refuse to run any module that is not on it, so a later change cannot quietly load one from a file.
5. **Certificates on phones,** through each platform's own verifier. The README lists this as not done.
6. **The Android build.** It needs the Android SDK, the NDK and JDK 17. None of them is on this machine.
7. **The iOS build.** It needs a Mac with Xcode.
8. **The app's name and identifier.** `dev.verity.trial` must become an identifier under a domain the publisher controls, and the store name must be clear to use. Owner's decision 4.

Files stay in the app's private storage. On iOS the platform's default file protection applies, and on Android its file-based encryption does. Both protect a device that is locked or switched off. Neither protects an open document from the operating system, as the [earlier proposal's limits table](PRIVATE_DOCUMENTS_AND_PERSONAL_SOFTWARE_2026-12-18.md#what-verity-can-promise) says. Backups follow the platform's settings, and the privacy policy says so.

## Evidence before submitting

| Check | What passes |
| --- | --- |
| A declined grant | Nothing is sent, and the document's fingerprint is unchanged. The trial already has this case. |
| A script reading an input it did not declare | The run is refused before anything is sent. The trial has this case. |
| A script writing a value it did not declare | The run is refused, and the document is unchanged. The trial has this case. |
| An address with an extra query field or a longer path | It is refused before the broker is asked. The trial has this case. |
| Traffic captured on a real phone during **Update rate** | Only the granted host and path, with the two codes. Nothing else leaves the app. |
| The privacy label and the Data safety form | Each matches the traffic capture line for line. |
| Reopening the document | No script runs. The trial already has this case. |
| Offline | The document opens and edits, and the total shows the last rate and its date. |
| Revoke, then **Update rate** | The sheet asks again, and nothing is sent before an answer. |
| A reviewer's first ten minutes | Every feature in the review notes can be reached with no account and no setup. |

## Left out of this version, and what brings each back

| Left out | Why | What brings it back |
| --- | --- | --- |
| Scripts that arrive with a document or as a file | Apple 2.5.2 forbids downloaded code that adds features. A script that only calculates and fetches for its document is a case to put to Apple, not one to assume. | [Route 2](#route-2-document-scripts-that-calculate-and-fetch), once Apple answers in writing. |
| Packages that add tools or features to Verity | They change what the app does, which is 2.5.2's concern. | Desktop only. On iPhone, only through [the fallback](#fallback-scripts-in-the-systems-web-engine-under-guideline-47). |
| Scripts written by the person in the app | 2.5.2 is about downloaded code, but a shared script is downloaded code for whoever receives it. | Route 3, under route 2's interface. |
| Verity's own encryption, locking and hardware keys | They change the export answer, and the earlier proposal wants an independent review first. | The earlier proposal's "Before offering private saves" stage. |
| Services granted by the author | Ruled on 2026-12-11. One service is enough to pass review, and every new one adds a privacy-policy entry. | The grant sheet and broker already allow it. Add services one at a time, each with its terms checked. |
| Blocking screenshots | Neither store requires it. | Android's `FLAG_SECURE` for private documents, as a small next step. iOS has no equivalent setting. |
| Calendars and appointments | Reading the device's calendar needs permissions and purpose strings. | The earlier proposal's first experiment, done on the desktop first. |
| AI | Step 18 (the AI connector). | The earlier proposal's AI section. |

## Running community code on iPhone later

Two of Apple's documents speak to this, and they do not say the same thing.

- **App Review guideline 2.5.2.** An app may not download, install or run code that "introduces or changes features or functionality of the app".
- **Apple Developer Program License Agreement, section 3.3.1(B).** Downloaded interpreted code is allowed if it stays consistent with the app's intended and advertised purpose, does not get around signing, the sandbox or the system's other security features, and on the App Store does not make a storefront for other apps.

wasmi is an interpreter. A Verity script is sealed off, reaches nothing on the platform and changes the project only through the door. That fits the agreement's words well. Whether it also passes 2.5.2 is App Review's judgement, and no design can settle that in advance.

**Apps that run code on iPhone today.** These come from public knowledge and were not checked on 19 December. Check each one before citing it to Apple.

| App | What runs on the phone |
| --- | --- |
| Obsidian | Community plugins in JavaScript, fetched from its own directory. This is the closest match to a Verity package. |
| Scriptable, Pythonista, a-Shell | Scripts that the person writes or imports. a-Shell also runs WebAssembly commands. |
| Roblox, Minecraft | Downloaded games and add-ons with their own scripting. |
| Google Docs and Sheets, Excel | Formulas only. Apps Script runs on Google's servers, and Excel's macros do not run on iOS. |

So a formula in a document is plainly allowed: Verity's formulas (C4) stand where a spreadsheet's do. Community code running on the phone is allowed in practice, as interpreted code or web code.

**Three routes and a fallback, in order**

1. **First version: only the scripts compiled into the app.** Packages run on the desktop, and the phone opens what they made. A document stays whole without its package (O4), and every result is saved in a form ordinary Verity understands (O5). The phone app opens, edits and exports such documents, and runs only the scripts built into it. It needs nothing from Apple beyond ordinary review. It is this proposal's version.
2. **Next: document scripts that calculate and fetch.** A script that arrives with a document, or as a file, may run on the phone if it does only what a document's own code does: it works out the document's values and fetches data for the document. It does not make an app of its own. This is the route to aim for, and the next part sets it out.
3. **Scripts the person writes in the app.** Pythonista and Scriptable do this. They run under route 2's interface, and once one is shared it is simply a route 2 script for whoever receives it.

The fallback, a web engine under guideline 4.7, is kept only in case Apple refuses route 2.

### Route 2: document scripts that calculate and fetch

**The whole interface is five requests.** These are the trial's, in `crates/sandbox/src/lib.rs` of `verity-app-trial` (lines 16 to 20 and 249 to 253). A module that imports anything else is refused before it starts.

| Request | What a script may do with it |
| --- | --- |
| `input` | Read one value the document holds |
| `fetch` | Read one public address, and only under a grant |
| `set_value` | Write one value into the document |
| `say` | Report one line of text to the person |
| `stop` | End the run, with its reason |

**What a script cannot do, because nothing in the interface allows it.** It has no screen, buttons or drawing of its own. It takes no touches or keys. It has no files, clock, random source or platform interfaces. Whatever it writes appears on Verity's own page, in Verity's own layout. So a script cannot become a game or an app of its own. The limit is built into the interface, not left to a policy that could be broken. That is the argument to put to Apple.

**What a script declares.** It names the inputs it reads, the values it writes and the exact address forms it fetches. The grant sheet is drawn from that declaration, so the person sees the real extent of the script before it runs. A script that arrives with a document carries no grant. The person grants it on the phone, the first time it asks (script host decision 4c).

**What keeps data from leaking.**

- **Inside the app:** each run has its own memory, counted limits and no reach outside the five requests. The trial already proves this, with five cases in `crates/sandbox`.
- **Out through `fetch`:** this is the one way out, so the declaration must bind it. Changes 1 and 2 in [What the trial must change first](#what-the-trial-must-change-first) make it so: a script reads only the inputs it declares, and the broker sends only the exact address the grant names, filled from those inputs.
- **Across scripts:** a script writes only the values it declares, so it cannot overwrite a value another script set.
- **Afterwards:** each run's readings are saved as a record, with the whole answer and the fingerprints of the answer and of the script. The trial already does this. Opening the document never runs the script again (C8).

**What stays on the desktop.** Packages and authoring scripts that add tools, menus, kinds of object or editing features to Verity, and authoring scripts that change layout through the door (C5). These change what the app does, which is 2.5.2's concern.

**How to put it to Apple.**

- The app's description says what it is: documents that calculate and fetch live data.
- The notes for review list the five requests, the declaration, the grant sheet and Revoke, and include a sample document that carries a script.
- The app holds no catalogue or store of scripts. That keeps clear of the agreement's storefront condition and of guideline 4.7.4's index.
- Before shipping route 2, describe it to Apple through App Review's contact form, and keep the written answer here.

**Google Play.** wasmi falls under the exception for code run by an interpreter. The five requests reach nothing on Android, so a script cannot open a way to break Play's policies.

**The engine stays wasmi.** Script host decision 3 is unchanged on this route.

### Fallback: scripts in the system's web engine, under guideline 4.7

Only if Apple refuses route 2. Rule 4.7 names HTML5 and JavaScript mini apps and plug-ins as software an app may offer. WebKit runs WebAssembly as part of the web platform, so one `.wasm` file could run there on iPhone and in wasmi on the desktop. Before loading a module, Verity would check it itself:

- It refuses floating point. wasmi has a setting for this, and WebKit has none, so Verity would write the check.
- It adds counting to the module, so a run still stops by count and every machine gets the same answer.

Rule 4.7 brings duties with it:

| Duty | Where Verity stands |
| --- | --- |
| The person consents, each time, before a package receives data or a permission (4.7.3) | Met by the grant for each script (script host decision 4c) |
| No platform interfaces reach a package without Apple's permission (4.7.2) | Met by script host decision 4(a) |
| Paid packages are sold through Apple's in-app purchase (4.7.1) | New work |
| A way to filter, report and block packages and their authors (4.7.1) | New work |
| Packages above the app's age rating are found and restricted by age (4.7.5) | New work |
| A published index of every package, with universal links to each (4.7.4) | Conflicts with G6 and with the package brief's section 7, where a package arrives as a file and is never fetched. Needs a ruling. |

This fallback also reopens script host decision 3, which chose wasmi as the one engine. That WebAssembly in WebKit counts as "HTML5" under 4.7 is this proposal's reading, not Apple's.

### Recommendation

Ship route 1 first. Make changes 1 and 2 to the trial now, together with declared values, because route 1 needs them too. Then write to Apple about route 2, and build it once the answer is yes. Use the fallback only if the answer is no.

## Decisions for the owner

1. **Is "app store standards" Apple's App Store and Google Play?** This proposal assumes so. Recommended: yes, and the Microsoft Store when the desktop app is offered there.
2. **The first document: the budget with an exchange rate.** Recommended, because it sends no personal data. The other choice is the trial's weather card, which sends a place, and a place is location data in both stores' forms.
3. **The rate service.** Recommended: Frankfurter's European Central Bank route, which the trial's script uses. Its page, read on 19 December 2026, says it needs no key, allows commercial use, sets no quota, and does not collect or log personal data, network addresses or request addresses, and it says such requests count as Data Not Collected in both stores. The bank's rate is one official figure with its publication date. Frankfurter's default blend of many banks was dated 20 December when read on the 19th, which a budget would show as a date still to come. Still to check: the bank's own reuse terms, and whether Cloudflare, which Frankfurter runs behind, keeps more than the aggregate counts the page names.
4. **The publisher.** The app's name, its identifier, and whether Apple's and Google's developer accounts belong to a person or an organisation. An organisation account skips Google's 14-day closed test.
5. **HTTPS on phones.** Recommended: keep rustls with each platform's certificate verifier, and answer Apple's export questions once. The other choice is the platform's own HTTPS on each phone. It makes the export answer simpler, but the broker's address checks would then have to be written twice.
6. **Community code on iPhone.** Recommended: route 1 now; then route 2, document scripts limited to the five requests that calculate and fetch for their document, once Apple has answered in writing. Packages that add features stay on the desktop. The fallback is used only if Apple refuses route 2, and it would need rulings on script host decision 3 and on a package index (4.7.4 against G6).

## Sources, read on 19 December 2026

- Apple, App Review Guidelines, last updated 16 October 2026: 2.3.1, 2.5.2, 4.7 to 4.7.5 and 5.1.1. https://developer.apple.com/app-store/review/guidelines/
- Apple Developer Program License Agreement, section 3.3.1(B), executable and interpreted code: https://developer.apple.com/support/terms/apple-developer-program-license-agreement/
- Apple, App privacy details: https://developer.apple.com/app-store/app-privacy-details/
- Apple, Describing use of required reason API: https://developer.apple.com/documentation/bundleresources/describing-use-of-required-reason-api
- Apple, Complying with encryption export regulations: https://developer.apple.com/documentation/security/complying-with-encryption-export-regulations
- Google Play, Device and Network Abuse: https://support.google.com/googleplay/android-developer/answer/9888379
- Google Play, Data safety section: https://support.google.com/googleplay/android-developer/answer/10787469
- Google Play, Target API level requirements: https://support.google.com/googleplay/android-developer/answer/11926878
- Google Play, App testing requirements for new personal developer accounts: https://support.google.com/googleplay/android-developer/answer/14151465
- Frankfurter, the exchange-rate service, its interface and its answers on privacy and use: https://frankfurter.dev/
