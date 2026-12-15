# The briefs' ruling sheet: the second opinion

**ChatGPT's reply on `docs/briefs/BRIEFS_RULING_SHEET.md`, pasted by the owner on 2026-12-10.
Saved by the lead as pasted, with symbols in plain characters and lines wrapped. It is advice;
nothing here is ruled.**

I would approve **1, 2, 5, 6, 8, 10 and 12**. I would narrow **3, 4, 7, 9 and 11** before the
eight briefs are revised. This is my second opinion for the owner.

- **1. Yes.** Move the exact nested-coordinate walk and its tests to Shape work at step 7. Amend
  both N7 and Numbers decision 11 explicitly. Keep the ruled arithmetic, fallback, loss
  reporting and order of origin addition. At step 9, Placement should call the same walk. One
  case should follow a point through both callers and get the same coordinate and losses.
- **2. Yes.** Record owns the identity counter beside the project entry. Replacing or undoing
  the entry's values must never rewind the counter. Give Record the missing proof: allocate an
  identity, undo the creation, reopen, allocate again, and verify that the first identity is
  never reused.
- **3. Split ownership from implementation.** Record should own the fingerprint operation and
  the exact bytes it fingerprints. I favour a vetted SHA-256 implementation behind that
  operation, subject to the owner's outside-code ruling. If the owner chooses in-house code,
  add cases at 55, 56, 63, 64 and 65 input bytes, plus one complete record with independently
  fixed bytes and digest. A correct SHA-256 implementation can still fingerprint the wrong
  fields.
- **4. Yes to both stopping conditions, with an order.** A settled answer wins, including on
  pass five. If another pass is needed, stop before submitting a question already seen in this
  round. Otherwise stop after five completed passes. Specify what the caller receives on each
  stop. Test a repeat, five distinct unsettled passes, and success on the fifth.
- **5. Yes.** Use `working_fault` in every part and carry the originating part's name through
  the door. A caller should be able to distinguish a Numbers fault from a Record fault without
  parsing a sentence.
- **6. Yes.** Each part produces its refusal from one owner-approved sentence template per
  fixed name. Keep the part, name and relevant object or limit available as fields so scripts
  can act on them.
- **7. Approve one shared written protocol, with a boundary.** The door owns request syntax and
  the answer lines that scripts and the command-line tool rely on. The tool owns shell quoting,
  help, colour and terminal layout. G2 supports common document semantics; the concrete reason
  to share this syntax is that the two callers need to exchange the same requests and answers.
- **8. Yes.** Store the two Document offsets once. Define the reference point, axis direction
  and sign before equating the second offset with "drop". Add one inline object whose reference
  point lies above the baseline and give its expected final coordinates. That catches both a
  reversed sign and an offset applied twice.
- **9. Make two explicit choices.** Preserve and place the whole child object. For appearance,
  my recommendation is **visible overflow by default**, with clipping available as an explicit
  setting. D4 settles preservation. It does not tell a renderer whether to paint beyond the
  child edge. Use one object crossing that edge to check placement, drawing and export under
  the chosen setting.
- **10. Yes.** Document computes the footnote number from docket reading order at step 2. Give
  the page and XHTML writers the same query. Move a footnote reference across another one and
  check that both outputs renumber identically while the footnotes retain their identities.
- **11. Yes to one authority.** Have the brief writers draft the precedence list together, then
  rule each new cause and its overlaps with its first caller. Drafting the list now gives the
  authors a chance to disagree before coding. It does not put seven unused causes into the twin
  build.
- **12. Yes.** Freeze the ruled step-1 interface for the twin comparison. Add each later
  operation when its first caller is built. At step 7, prefer additive origin-taking operations
  and require a worked case for each target type. For lengths, the decisive case is a rounded
  local distance outside the length range whose translated endpoint fits: it must succeed if
  the endpoint is what the operation returns.

One correction before the sheet becomes the revision order: **Q12 says "nine additions", but
its inventory names seven causes plus three requests** for origin-aware conversion, equal
sharing and double-to-ratio rounding. That is ten if each request counts once. An explicit
inventory with the first caller and build step beside each item would remove the ambiguity and
give the twin builder a precise scope.
