# An outside proposal for personal-software documents, read against Verity

**Advice for the owner, 2026-12-11. Nothing here is ruled, and no rule, brief or line of code was
changed.** The proposal was pasted in chat with no question attached. It is another assistant's
answer on building "an open document system that acts as safe personal software across desktop,
iOS and Android". It is not a W4 second opinion on any brief. It was read against the build guide
(draft 5), the script host and package briefs (draft 2), Record decisions 6 to 8, the restart
hand-off of 2026-12-11 and the workspace's `Cargo.lock`. Its outside claims were checked against
the sources listed at the end.

## The short answer

Verity already plans the stronger half of the proposal. That half is wasmi, a script sealed off
from the machine, limits counted rather than timed, changes that come back through one door, and
no reach into the platform. In most of these points Verity is stricter.

The other half makes the document itself the program. XHTML and CSS would be the stored form and
the page's layout. The document's own code would run while it is open, and its state would be
rewritten inside the file. That half runs against the ruled rules G1, G4 and C8, and it would
replace Document, Record, placement work and the text engine. Take two details from the proposal,
and leave the architecture.

## Where it agrees, and where Verity goes further

| The proposal | Verity | Reading |
|---|---|---|
| Wasmi: an interpreter, no JIT | Host decision 3: wasmi, pinned, in the host's crate only | Agree. One more reason, if a tablet ever matters |
| No files, network or sockets by default | C7. Host decision 4(a): sealed off by form, four requests. A module that asks for more is refused before it starts | Verity is stricter: it also gives no clock, no random source and no facts about the machine |
| Fuel and a memory cap for each event | Host decisions 8 and 15: counts, never a time. 1,000,000,000 instructions and 64 MiB a run | The same idea, counted per run |
| The code returns a patch, and the host applies it | Section 9: a script's changes come back through the door as one grouped edit. A trial run previews it, one undo takes it back, and its record names what it read | Verity is well ahead |
| Capabilities declared in a manifest | Package decision 3(c): a package states the grants its scripts need, and none are allowed at step 6 | Same place. It still needs a typed form |
| No platform interfaces for document code | Host decision 4(a) | Agree. Apple's guideline 4.7.2 asks the same of add-on software |
| Documents arrive as files, never from a store inside the app | G6. Package brief section 7: a package arrives as a file and is never fetched | Agree. Keep it so |
| ML-DSA-65 signatures in the manifest | V8 (ruled): signing waits for step 18. Package decision 14 leaves room for a signature part without changing the file's form | Nothing to do now |

## Where it conflicts with ruled rules

1. **The document becomes the program.** The proposal runs the document's own `logic.wasm` while
   the document is open. It passes every click to that code and keeps the code's state in the
   archive or beside it. C8 is ruled the other way: a script's inputs and results are recorded, and
   reopening a project never runs the script again. Verity's design avoids four things that follow
   from the proposal:
   - Content that exists only while the code runs is lost without that code. Verity saves every
     result as ordinary objects (O5) and keeps a document whole without its package (O4, G7).
   - The signature has to leave the state out, so the state is neither signed nor sealed. Record
     decision 6 proposes a seal on every record.
   - Sending the file sends the sender's own entries with it. Verity hands out a clean copy (R12).
   - Package decision 6 has already weighed the cost that "a document then brings code with it", and
     it recommends against that. Host decision 14 asks again only whether a project may carry a
     script's text, and that is ruled before step 10. Even then, nothing runs when a project opens
     (Run 1).

   **Recommendation.** No change. A Verity document already works as personal software without
   carrying a program. Its formulas are stored instructions, and Verity works them again whenever
   their inputs change (C4). Where a reader should operate the document, Verity's answer is the
   exported XHTML and EPUB with reader interactions (C6, E2, E3). These run in the reader's own
   program on any platform.

2. **CSS as the page's layout.** Reflowing a document from a monitor to a phone is the opposite of a
   composed page in whole units (section 1, G1). Two layout engines would give one document two
   different pages. CSS-like declarations are already on trial as the docket's spelling (restart
   hand-off, "Docket presentation"), but that is syntax, not CSS layout. Reflow belongs to the
   reflowable EPUB (E3), which the reader's own program lays out.

   **Recommendation.** The proposal closes by asking which subset of CSS layout to render first.
   For the page, the answer is none.

## Where it is wrong or out of date

3. **ZIP.** Package decision 1 has already weighed an archive and recommends against it. An archive
   needs outside code or an unpacker of Verity's own, a check on every name inside it, and a second
   spelling. The proposal uses strict XML so that two programs cannot read one file differently.
   It then wraps the XML in ZIP, a format where they often do read it differently. A ZIP file's
   central list and its entries' own headers can disagree, and two entries can share one name.
   Android's 2013 master-key flaw was exactly that: two entries with one name. Verity's row of
   parts has no names, no compression and a fingerprint for each part, so it has neither problem.
   Record decision 7 proposes a binary save in one spelling, which reads no XML at all. If an XHTML
   importer ever reads XML (step 18), it should refuse entity declarations, the usual way to attack
   an XML reader.

4. **Signatures and "harvest now, decrypt later".** That threat applies to encrypted data, which can
   be recorded today and broken later. A signature only has to hold when it is checked, so step 18
   can choose the algorithm when it comes. The hard part is open ruling 10: whose key it is, where
   it is kept and what happens when it is lost. The proposal says nothing about any of that. The
   crate it names, RustCrypto's `ml-dsa`, warns in its own README that it has not been
   independently audited.

5. **A password and ML-KEM.** The proposal derives a key from a password with Argon2id, then wraps
   the content key with ML-KEM-768. A KEM wraps a key for whoever holds a public key, and a
   password involves no public key. Argon2id and AES-256 already stand up to a quantum computer,
   for the same reason the proposal gives for BLAKE3. ML-KEM is needed only to encrypt a document
   for someone else's key. Verity plans no encryption of saved files, so nothing follows from this.

6. **Blocking private addresses: right, but with holes.**
   - Check the address the host actually connects to, after the name is looked up, and check again
     on every redirect. A check on the name alone lets through a name whose address changes after
     the check.
   - Cover IPv6 too (`::1`, `fc00::/7`, `fe80::/10` and IPv4 addresses written inside IPv6). Also
     cover `0.0.0.0/8`, `127.0.0.0/8`, `169.254.0.0/16` and `100.64.0.0/10`, not only the three
     private ranges and "localhost".
   - The larger hole is that leave to reach any address is a way out for whatever the script can
     read. A pattern such as `/points/*` can carry a document's text inside the address. The
     question put to the author must say so.

7. **Wasmtime and iOS.** Wasmtime no longer needs a JIT. Its Pulley interpreter runs without making
   machine code, at roughly a tenth of the speed, though its makers do not list iOS among the
   platforms they fully support. So iOS alone does not rule Wasmtime out. Host decision 3's own
   reasons for wasmi still hold: far less outside code, and a count of work that is the same on
   every machine.

8. **TLS, and the December guidance.** rustls already offers the hybrid X25519MLKEM768 key exchange
   through its aws-lc-rs provider, and it can put that exchange first. This is a library setting,
   not a design choice. aws-lc-rs builds C code, so it would need its own H14 ruling, in an outside
   item at step 18 rather than in the core (G5, G6).

   The guidance the proposal cites is real. NIST updated IR 8547 on 27 October 2026, and the NSA
   issued an advisory in early December 2026. Both are aimed at federal and national-security
   systems. The federal deadlines for high-value systems are 2030 for key exchange and 2031 for
   signatures. The proposal cites blogs and forum threads for this, not NIST or the NSA. None of it
   affects Verity before step 18.

## What to take, and where it would go

- **For host decision 4(c), when grants are built.** A grant to the network should be typed and
  narrow: one kind of request, one exact host and one path pattern. The host checks every request
  against the grant and applies the address rules of item 6. Package decision 3(c) would list "the
  grants its scripts need" in that form.

  Keep the other choices in 4(c): the author grants leave when a run first asks for it, the grant
  stays on the machine, and a document arrives with no grants. The proposal asks for leave when the
  document opens, from a list the document carries. That asks before the author can judge the
  request, and it lets the document carry leave with it.
- **For host decision 3, only if question 1 says a tablet matters.** An interpreter makes no
  machine code while it runs, and Apple does not let an ordinary app do that. So wasmi keeps an
  iPad build possible.
- **Nothing else.** The workspace has no outside code today. `Cargo.lock` holds only
  `verity-numbers` and `xtask`, the Document checkout adds only `verity-document`, and `deny.toml`
  allows no licence. Each crate the proposal names would need its own H14 ruling: wasmi, Stylo,
  rustls, aws-lc-rs, blake3, ml-dsa, ml-kem and a ZIP reader.

  The proposal also offers to draft the manifest's schema and the host's Rust interface. Verity
  already has both in draft: the package declaration (Dcl 1) and the host's four requests (Ask 1).
  They wait on open rulings 8, 15 and 16, and on the H14 ruling for wasmi.

## Two questions for the owner

1. **Is a phone or a tablet ever in scope, and as what?** Nothing in the repository names iOS,
   Android, a phone or a tablet.

   **Recommended:** exports only, for now. The XHTML and EPUB of steps 4 and 13 already reach both
   kinds of device, with no Verity code installed on them. If an iPad Verity is wanted later, say
   so before the language trial (host decision 1) and the runtime (decision 3) are ruled.

   Apple's guideline 2.5.2 bars an app from running code that "introduces or changes features or
   functionality of the app". Guideline 4.7 admits some add-on software, such as mini apps and
   plug-ins, under further rules. Apple's mini-app program names HTML5, JavaScript and other
   languages Apple approves. Community packages that add features are exactly what App Review
   would judge, and no design can settle its answer in advance.
2. **One fingerprint, or two?** On 2026-12-10 a fingerprint was ruled to be Verity's own SHA-256,
   with no outside code (Record decision 6). On 2026-12-11, Record decision 8, row 19a of its
   ruling sheet and Document decision 26 said to hash the affected asset or page with the command
   using BLAKE3. BLAKE3 has no H14 ruling, and Verity has no BLAKE3 code of its own. No code uses
   BLAKE3 yet: in the Document checkout, an asset's fingerprint is a SHA-256 that Record checks.

   Record decision 6 gave the reason for SHA-256: another program can check a seal with its own
   library (E1, X15). Browsers' built-in WebCrypto and most languages' standard libraries offer
   SHA-256 but not BLAKE3. The proposal argues for BLAKE3 because a 256-bit hash already resists a
   quantum computer, and that is just as true of SHA-256. Speed is no reason either. Record decision
   6 would give every record a SHA-256 seal, and the association can be hashed over the identity
   and that seal: a few dozen bytes.

   **Recommended:** SHA-256 for both, through Record's one fingerprint operation, with decision 8
   and row 19a reworded. **Other choice:** keep BLAKE3 for the association. Cost: a second hash
   function, which needs an H14 ruling or a second hash of Verity's own to write and prove. Another
   program also could not check the association with its own library. A guess at how BLAKE3 came
   back: the old system and both browser proofs use it.

## Sources, read on 2026-12-11

- Apple, App Review Guidelines, 2.5.2 and 4.7. Guideline 4.7 was read from a summary of the page,
  not word for word: https://developer.apple.com/app-store/review/guidelines/
- Apple, Mini Apps Partner Program: https://developer.apple.com/programs/mini-apps-partner/
- NIST, IR 8547 release, 27 October 2026:
  https://www.nist.gov/news-events/news/2026/10/nist-report-provides-guidelines-transition-post-quantum-cryptography
- NSA, press release for the December 2026 advisory. The page refused an automated read, so its
  title, date and audience come from search results:
  https://www.nsa.gov/Press-Room/Press-Releases-Statements/Press-Release-View/Article/4662430/nsa-advises-immediate-transition-to-post-quantum-cryptography-to-protect-nation/
- Wasmtime, Using Pulley: https://docs.wasmtime.dev/examples-pulley.html
- Wasmtime, platform support: https://docs.wasmtime.dev/stability-platform-support.html
- rustls defaults: https://docs.rs/crate/rustls/latest/source/src/manual/defaults.rs
- RustCrypto `ml-dsa`: https://docs.rs/crate/ml-dsa/latest
- wasmi: https://github.com/wasmi-labs/wasmi
