# Document: gaps in the guide to settle before its brief

**Drafted 2026-12-04 by the lead. Proposed; not ruled. The guide itself is unchanged.**

The owner asked on 2026-12-04 for step 2, the Document part, to be made ready ahead of
time. While listing the seers' questions, the brief writer found seven places where the
guide's rules for the document contradict each other or say nothing. The Document brief
cannot be written past them. Each is set out here as a question for the owner: what the
guide says now, what is missing, the choices, and the lead's recommendation. A
recommendation is not a ruling. Where the old code may bear on the answer, the look-back
that asks about it is named, and the choice is better made once that card is back.

## 1. What lasting identity does every object carry?

- **Now.** D2 and D13 point to things "by name". D11 links two things "by their anchors".
  D10 makes an anchor something that "can be given", so it is optional. R2 needs every
  record to name "the single object" it writes.
- **Missing.** No rule says what every object carries from the moment it is made, or
  whether renaming a thing changes what it is.
- **Choices.** (a) Every object gets a lasting identity when it is made, which is never
  reused and never changes; a name and an anchor are labels on top of it. (b) The name is
  the identity, so a rename is a change of identity that every pointer must follow.
- **Recommended: (a).** Records (R2), undo (R4), relations (D11) and shared work (R6) all
  need to name a thing that has since been renamed or moved. A relation would then link by
  identity, and D11's "by their anchors" would be reworded.
- **Waits on:** L41, L42 (how the old system told things apart, and which faults followed).

## 2. What does an object store for its place, and in what order do the six apply?

- **Now.** T1 stores six parameters: two offsets, two scale ratios, an angle and a skew.
  The table in section 6 also stores "Size in units" for "Set a size". I7 says a matrix is
  taken apart "always in the same fixed order of steps" and does not give the order.
- **Missing.** Whether an object carries a size as well as the six. The order in which the
  six are applied. The point a turn or a scale acts about. Which axis a skew slants.
- **Choices.** These are four small rulings, and they decide what is saved, so they cannot
  be left to a builder. The lead proposes: an object has its own size in units, apart from
  the six; the order is scale, then skew, then turn, then offset; a turn and a scale act
  about the object's own origin, which is its top-left corner before any of the six; a skew
  slants the first axis.
- **Recommended:** rule the four together, after card H shows what order and origin the old
  code and the importers' sources used, since an importer must take a matrix apart into the
  same order (I7).
- **Waits on:** L49, L50, L51.

## 3. Two spellings of one mirror

- **Now.** A flip can only be a scale ratio with a negative top (see change 6 of
  `NUMBERS_GUIDE_CHANGES.md`). A mirror in one axis with a half turn looks the same as a
  mirror in the other axis with no turn. I9 gives importers one fixed result and says
  nothing for an edit made in the window.
- **Missing.** Which of the two spellings is stored, so that equal placements compare and
  seal as equal (G1).
- **Choices.** (a) One spelling is the stored one, and any change that would give the other
  is rewritten to it at the door. (b) Both are stored as made, and compare treats them as
  different.
- **Recommended: (a),** with the rule: only the first scale ratio may be negative.
- **Waits on:** L50.

## 4. Which page owns an object across the fold?

- **Now.** D1: a page holds its objects. D2: anything that spans more than one page belongs
  to the docket. D4: an object across the fold between facing pages is kept. "Facing pages"
  is not defined in section 2.
- **Missing.** An object across the fold spans two pages. By D2 it is the docket's; by D1
  and D4 it is a page's.
- **Choices.** (a) It stays with the page it was made on, and D2 is read as covering only
  things that flow, such as linked text. (b) It moves to the docket, and both pages point
  to it. (c) It belongs to the pair of facing pages, which becomes a thing of its own.
- **Recommended: (a).** It keeps "a page holds frames and other objects" true without
  exception, and dragging an object across the fold changes nothing but its offsets.
  Section 2 would gain a line for "facing pages".
- **Waits on:** L39.

## 5. Parent pages and the master docket

- **Now.** D5: a page may point to a parent page and shows its contents beneath its own.
  Section 2: a project has one master docket.
- **Missing.** Whether a parent page belongs to a docket or to the project. Whether a
  parent page may have a parent. Whether a page may change or hide one repeated thing.
  What the master docket is for.
- **Choices.** The lead proposes: a parent page belongs to the project, so any docket may
  use it; a parent may have one parent, and a loop is refused; a page may hide a repeated
  thing or replace its text, by its own record, and nothing else. The master docket's
  purpose is the owner's to state; the lead does not guess it.
- **Waits on:** L38.

## 6. Which part stores what, and the things with no rule

- **Now.** Section 9 gives Document "Section 7, plus values and formulas". Frames and child
  pages appear both there (D1, D3) and under "Holds" for placement work.
- **Missing.** A line saying that Document stores a thing and placement work only works
  out where it goes. Section 2 defines groups, tables, footnotes, captions, notes, assets
  and renditions, but section 7 has no rule for any of them; a group appears only in T3.
- **Recommended.** Add to section 9: "Document stores every object and its parameters.
  Placement work stores nothing; it works out where things go." Then section 7 needs one
  short rule each for a group, a table, a footnote, a note and an asset. The Document brief
  can propose their wording once cards F, G and J are back.
- **Waits on:** L43, L44, L45, L56.

## 7. Values

- **Now.** C2: a value may carry "a unit". Section 2 defines "Unit" as the grid step. C3,
  value arithmetic, waits on open ruling 7.
- **Missing.** The word "unit" has two senses. No rule lists the types a value may have.
  The proposed decimal (N8) holds 18 digits and leaves a power of ten to Document, with no
  rule behind it.
- **Recommended.** Call C2's a "unit of measure" everywhere, and add it to section 2. List
  the types of a value in a new rule: a whole number, a ratio, a decimal with an optional
  power of ten, text, a date, and true or false. Open ruling 7 must be answered before the
  Document brief: it is the one ruling that holds up step 2.
- **Waits on:** L59, L60, and the owner's ruling on N8.

## Smaller points

- **D9** says "every piece of text has a role" and does not say whether a piece is a
  paragraph or a run. Recommended: a paragraph has a role; a run may have one of its own.
- **D11** links by anchors while D10 leaves anchors optional. Settled by gap 1 if (a) is
  ruled.
