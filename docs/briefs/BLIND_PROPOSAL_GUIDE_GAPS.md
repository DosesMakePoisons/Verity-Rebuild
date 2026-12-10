# Gaps in the guide found by the owner's blind proposal

**Drafted 2026-12-10 by the lead. Proposed; not ruled. The guide and the briefs are unchanged.**

The owner described Verity from memory, leaving out most specifics, to a fresh Fable session
that had seen none of this repository, and asked it for a proposal with gains and concerns.
He pasted the result to the lead on 2026-12-10 and asked for a comparison. The proposal's
text is not in this repository. Most of it agrees with the guide. It disagrees with one
unruled decision of the Numbers brief, and it names five things the guide says nothing
about. The owner asked on 2026-12-10 for those six to be written down for the brief writers.

Each is set out as the other gaps files do: what the guide says now, what is missing, the
choices, and the lead's recommendation. A recommendation is not a ruling. Figures quoted
from the proposal are marked as its own; the lead has not checked them against a source.

| # | Gap | For the brief of | Holds up |
|---|---|---|---|
| 1 | Where an exact half goes | Numbers (decision 6) | Step 1 |
| 2 | A shown number that moves the lines it sits in | Text seam, placement work | Steps 8 and 9 |
| 3 | When placing again may stop | Placement work | Step 9; open ruling 12 |
| 4 | Three print checks E5 does not list | Exporters | Step 13; open ruling 17 |
| 5 | How an amount of colour is stored | Document (paint), Numbers | Step 10; a look at step 1 |
| 6 | Rounding after combining shapes | Shape work | Step 7 |

## 1. Where an exact half goes (Numbers decision 6)

- **Now.** N3 (ruled): there is no default rounding. Decision 6 of `NUMBERS_BRIEF.md`
  (unruled) gives three directions, and has nearest send an exact half away from zero,
  because the old system did and because "it gives the same answer before and after a
  flip". It lists halves toward plus infinity as the other choice.
- **What the proposal says.** One rounding everywhere, with halves toward plus infinity,
  because that gives the same answer before and after a move by a whole number of units.
  Its "one rounding everywhere" is against N3 and is not taken up. Its reason for the
  direction of a half is new to the brief.
- **The two cannot both hold.** Take four values half a unit apart from whole numbers:
  -1.5, -0.5, 0.5 and 1.5.

  | Halves go | Rounded | Evenly spaced | A mirror of itself |
  |---|---|---|---|
  | Away from zero | -2, -1, 1, 2 | No: the gap across zero is 2 | Yes |
  | Toward plus infinity | -1, 0, 1, 2 | Yes | No |

- **Where it shows in Verity.** A move and a flip never round (N6, T1), so the choice
  matters only where a fresh result is rounded: a length times a ratio (Len 5), and a
  rounding from a double (decision 14), which importing, baking and the placer all use.
  Away from zero means a length times a negative ratio is exactly the negative of the
  length times the positive one, so a flipped object is the exact mirror of the unflipped
  one. That serves 7b and gap 3 of `DOCUMENT_GUIDE_GAPS.md`. Toward plus infinity means a
  row of copies spaced by a ratio keeps even spacing where it crosses an origin, and every
  child page has an origin of its own.
- **Recommended:** keep decision 6 as the brief has it, and add the mirror reason and the
  cost (uneven spacing across an origin, by one unit) to its wording, so the owner rules
  knowing what the other choice would buy. The lead's reason: a flip is saved for every
  flipped object and compared and sealed (G1); spacing that is one unit uneven is about
  7 nanometres and breaks no comparison.
- **Also for the Numbers brief.** The proposal asks that a length shared out among parts
  (column widths, the space added to justify a line) always adds up to the whole, with a
  fixed rule for which parts take the units left over. The lead found no operation in the
  Numbers brief that does this. Placement work will need it at step 9; the brief writer
  should say whether it belongs in Numbers at step 1 or is added then.
- **Waits on:** the owner's ruling on the Numbers brief. A line on
  `NUMBERS_RULING_SHEET.md` points here.

## 2. A shown number that moves the lines it sits in

- **Now.** D11: a relation links a reference to the thing it cites. Decision 21 of
  `DOCUMENT_BRIEF.md` (unruled): a page number is worked out when asked for and never
  stored, and a text shows it through a text pointer; footnote and figure numbers follow
  the same rule. S1: the seam's question holds the docket's text. S4: the engine is a pure
  function.
- **Missing.** "See page 9" is part of a line. If the thing it cites moves to page 10, the
  words change, the line may break differently, and that can move the cited thing again.
  The same holds for a contents list, an index, and a reference from one docket into
  another. No rule says which part works this round, when it ends, or what the author sees
  if it never ends. Nor does S1 say that the question carries the words each pointer shows
  at that moment, which it must if the engine is to stay pure.
- **Choices.**
  (a) Placement work repeats. It asks the engine with the numbers as last worked out,
  places, works the numbers out again, and asks again only where a shown number changed.
  It stops when none changes. After a fixed count of rounds it stops anyway, keeps the last
  answer, and reports the references that would not settle, in the form of a refusal (R10).
  (b) Each shown number is given a fixed width, so a change never moves a line. This is
  simple and needs no repeating, but it spaces text badly and does nothing for a contents
  list or an index, whose length changes.
  (c) Shown numbers are brought up to date only when asked. This is the stale contents
  list that decision 21 was written to avoid.
- **Recommended: (a),** with one detail from the proposal. Each docket hands out a short
  list of what landed where, and takes in only the entries its own text points to. A change
  in another docket then causes work only in the dockets that point at what moved. The
  list is a rebuildable answer and is not saved.
- **For the seam.** The words a pointer shows go into S1's question. That must be settled
  before the seam is fixed at step 8, and S10's trial page should hold one reference to a
  page number.
- **Waits on:** nothing asked yet. A look-back the brief writer may propose: "How did the
  old system bring a shown page number up to date, did a change of its width ever move the
  thing it cited, and what stopped the round?"

## 3. When placing again may stop

- **Now.** P2: synthetic dockets keep an edit's cost small (open ruling 12). P4: pages near
  the edit are worked first. A6 asks every brief what its cache depends on.
- **Missing.** After an edit on page 3 of a long docket, nothing says when the pages after
  it need not be placed again.
- **What the proposal says.** Two things.
  - *Stop where the page ends as it did before.* When a page has been placed again, take a
    fingerprint of how it ends: the place in the text it reached, the footnotes carried
    over to the next page, and the running counts. If it equals the fingerprint from
    before the edit, every later page stands and the work stops.
  - *Keep repeated page contents apart from the body.* What a page wears from its parent
    page (D5), such as the page number and the running head, is worked out apart from the
    body's lines, so a change of numbering redoes no body line.
- **Choices.** (a) Take both as P rules for placement work. Synthetic dockets are then
  needed only where an edit truly moves everything after it. (b) Leave all of this to
  synthetic dockets.
- **Recommended: (a).** The fingerprint is taken over whole numbers only, after the placer,
  so it compares exactly (G1). Both are rebuildable answers and neither is saved. It bears
  on open ruling 12: measure how often the early stop is enough (P5) before deciding how
  large a synthetic docket may be, since the answer may be that few documents need a split.
- **Depends on gap 2.** A reference to a page number sits in the body, so it is not
  repeated page contents, and it is why the fingerprint must take in the running counts.
- **Waits on:** nothing asked yet. The placement work look-backs are not yet listed; when
  they are, one should ask what the old system placed again after a small edit and why.

## 4. Three print checks E5 does not list

- **Now.** E5: a print PDF passes a handoff check of bleed, fonts, image resolution, colour
  profiles, spot colours and overprint. Open ruling 17 asks which print standard it targets.
- **Missing.** The proposal names three checks that printers refuse work over, and E5 has
  none of them.
  - *Total ink.* The four ink amounts at any one spot, added up, must not pass the
    printer's limit. The limit differs by press and paper. The proposal's own figures are
    300% for a common coated profile and 240% for one print-on-demand printer.
  - *Black stays black.* Text and bar codes set in black ink alone must still be black ink
    alone after any change of colour profile. The proposal reports an author whose black
    text was rebuilt from four inks when a lower ink limit was forced.
  - *Thinnest line.* A line must not be thinner than the press can print. This matters
    most for a CAD drawing shown at a small scale (I4, I12).
- **Recommended:** add the three to E5. The ink limit and the thinnest line are settings of
  the check, chosen with the printer's profile, and not fixed numbers in Verity. Ask them
  together with open ruling 17, since a print standard fixes some of this and leaves the
  rest to the printer.
- **Waits on:** open ruling 17. No look-back; the old system's print checks, if any, are
  not yet asked about.

## 5. How an amount of colour is stored

- **Now.** G1: what is saved, compared and sealed is whole numbers. Section 8 of
  `DOCUMENT_BRIEF.md` leaves paint out on purpose (fill, stroke, colour, opacity,
  overprint) and says it needs a ruling before step 10. Section 4 of the guide has no rule
  for an amount of colour, and neither has the Numbers brief.
- **Missing.** The number type of an ink amount or an opacity. Whether a colour mixed for
  the press and a named spot colour are two kinds of thing. Where a change from one colour
  profile to another is worked, and whether its result is ever stored.
- **What the proposal says.** Ink amounts are stored as whole numbers, so a colour
  compares and seals as reliably as a position. A process colour and a spot colour are
  separate kinds. An author names a spot colour and gives its values himself, because the
  well-known spot colour libraries are licensed and cannot be shipped.
- **Recommended, for the ruling on paint:**
  - an amount of ink or opacity is a decimal (N8) or a whole number of fixed parts, never
    a double;
  - a process colour and a spot colour are two kinds, and a spot colour carries the
    author's name for it;
  - a change of colour profile is worked in doubles only when drawing (F4) or writing an
    answer out (F2's fourth job), and its result is never stored, so F2 gains no fifth job.
- **A look at step 1.** If an amount of colour is a decimal, Numbers needs nothing new. If
  it is to be its own type, as child steps are (decision 10), that is cheaper to say before
  the planner fixes the interface of Numbers than after.
- **Waits on:** the ruling on paint that the Document brief asks for. No look-back asks how
  the old system stored a colour.

## 6. Rounding after combining shapes

- **Now.** T5: combining shapes, offsetting a path and outlining a stroke are worked in
  strict doubles, rounded once by a named rounding, and the loss is reported. Look-backs
  L115, L123 and L124 in `SHAPE_WORK_LOOKBACKS.md` ask what the old system did, including
  its tolerances and the inputs that failed.
- **Missing.** T5 says each point is rounded once. It does not say what the rounded shape
  as a whole must still be. Two faults are possible even when every point is rounded
  correctly: two edges that did not cross may cross once their ends are moved to whole
  units; and a point shared by two pieces may be rounded once for each piece and land in
  two places, leaving a crack.
- **What the proposal says.** Three things.
  - Use the known method called snap rounding for the crossing points, which is built so
    that rounding makes no new crossing.
  - Decide whether two edges cross, and on which side of an edge a point lies, exactly in
    whole numbers with 128-bit working, not in doubles with a tolerance.
  - Round a shared point once and give the same whole numbers to every piece that uses it.
- **Recommended:** the shape work brief proposes two promises as rule wording under T5:
  "rounding never makes a crossing that was not there" and "a point two pieces share is
  rounded once". It then chooses the method after the cards are back. Decision 2 of the
  Numbers brief already leaves room for the exact tests: with lengths inside plus or minus
  2^53, the difference of two is under 2^54 and a product of two differences is under
  2^108, well inside 128 bits. Section 9 calls shape work "Strict doubles"; a whole-number
  test there breaks no rule, since shape work may use Numbers, but the brief should say so.
- **Waits on:** L115, L123, L124.

## Not taken up

The proposal also differs from the guide where the owner has already ruled or the guide
already warns, and nothing is asked here:

- **Typst source as the document's stored content.** Against S3; open ruling 8 already
  names the tie this would make.
- **Plain text files as the truth, with a store of fingerprints over them.** Against G4 and
  R1. The guide meets the same wish for an open file through E1 and the reader's view.
- **Who Verity is for.** The proposal says it does not compete with Canva or Figma, and
  that its peers are source-driven publishing tools. Section 23 says otherwise. That is the
  owner's to weigh, not a gap in a rule.
