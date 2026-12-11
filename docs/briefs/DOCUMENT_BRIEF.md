# Document: the brief for step 2

**Draft 3, 2026-12-10. Proposed; not ruled.** The owner asked the lead on 2026-12-10 to start the
briefs ahead ("Yes, commit and start tracks B, C and D"), so that step 2, the Document part, is
ready for his ruling the moment Numbers is built. The planner for Numbers has started, so this
part is next. Draft 2 was read blind, and the reader asked for a short draft 3: a handful of
missing rules, and the Numbers decisions stated as ruled, which they all were on 2026-12-10. A
planner, a case writer and a builder will build from this text alone. Nothing in this brief is
ruled. It still waits for a second opinion from the other model family (W4), then for his
ruling. Section 9 lists the changes and answers each finding of the blind read.

**Who reads what.** Sections 1, 2 and 9 and `DOCUMENT_RULING_SHEET.md` are for the owner, and
he can rule from section 1 and the sheet without the rest: where a decision cites a statement
of section 4, the statement adds detail for the builder and no new choice. Sections 3 to 8 are
for the planner, the case writer and the builder.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`. L36 to L60 are the
look-backs in `DOCUMENT_LOOKBACKS.md`, answered by cards E to K in `docs/lessons/`, read as the
seer corrected them on 2026-12-10. "Gap 1" to "gap 7" are the lead's `DOCUMENT_GUIDE_GAPS.md`.
"Triage A" to "triage L" are the twelve new gaps in
`docs/reviews/GUIDE_BLIND_READ_TRIAGE_STEPS_2_3.md`; decision 25 answers each and quotes the
wording it takes, so it can be ruled without that file. "Numbers decision 7" is decision 7 of
`NUMBERS_BRIEF.md`, ruled 2026-12-10, and its rulings are in the guide's G1, N1 to N8 and
section 2. "The Record brief" and "the door brief" are `RECORD_BRIEF.md` and `DOOR_BRIEF.md`,
each a first draft and not ruled; section 2 says where the three meet. "The blind read" is
`docs/reviews/DOCUMENT_BRIEF_DRAFT_2_BLIND_READ.md`.

**Words.** These are not in guide section 2 and would go there first (H10). Three words carry
more than one sense here, and each use says which. *Role* is a paragraph's or a run's (D9); a
cell's is always written "a cell's role". *Part* is one of Verity's parts, a part of a formula,
or a part of a source that the source names. *Place* is a place in an order or a place in a
paragraph; "places" beside a decimal are its count of decimal places.

- **Thing:** anything the document stores that has an identity. **Identity:** a thing's lasting
  number (decision 1). **Kind:** which sort of thing it is: a page, a frame, a style.
- **Change:** one request to alter a document, which is done whole or refused whole. **Write:**
  one thing a change did to what is stored, with the earlier values and the new (decision 38).
  **Stored state:** a whole document written out as its things, not yet checked (decision 39).
- **Holder:** the one thing an object sits in. **Own space:** the space an object's own numbers
  are measured in (decision 3). **The six:** an object's six parameters (T1).
- **Order:** a stored list whose sequence a caller sets. **Place:** where a thing stands in an
  order, or a point between two items of a paragraph; both are counted from 0 (Gen 8, Txt 3).
- **Paragraph:** one block of text with one role. **Item:** one character or one text pointer in
  a paragraph. **Text pointer:** an item that stands for something other than a character.
- **Base style:** the one style every other style leads back to. **Basis:** the style another
  style is based on.
- **Shows:** a frame shows a text or a table; a text pointer shows a value. **Listed:** in a
  docket's reading order.
- **Block:** the cells one merged cell covers. **Covered cell:** a cell in a block other than
  the one that covers it.
- **Piece:** one part of a curve, or one part of a thing's extension data. **Label:** the two
  names on a piece of extension data.
- **Unit of measure:** what a value is counted in, such as metres. **Part** (of a formula): one
  operation, one named value or one constant.
- **Facing pages:** two pages of a docket shown side by side.

## 1. Decisions for the owner

Every item is **proposed**. Each gives the recommended answer, the reason, what the cards say,
and the other choice with its cost.

- Earlier numbers are kept, so reviews can still cite them. Decisions 38 to 42 are new in this
  draft: each holds a rule the blind read of draft 2 showed was missing.
- **Four reword a ruled rule, so they need his word:** 1 and 7 (D2), 13 (D1), and the other
  choice of 9(a) (D1). **Two more touch a ruled rule:** the other choice (c) of 6 is against
  N6, and 41 adds two names to the list of causes that N3 keeps in Numbers.
- **Three are ruled with another brief.** Decision 38, what a change hands back, is one
  question with the Record brief's decision 1. Section 2 sets out two more that are the
  Record and door briefs' to ask, and says what Document does under each answer.
- **Rule these first,** because others hang on them: 38 before 26 and 39; 1 before 2, 11b and
  14; 8 before 9a; 20 before 19b, 28, 29, 30 and 40; 11c before 11d; 19c before 29; 13 before
  25B and 27; 25E before 33.
- **Some are one question asked twice,** and are answered once: 20 with 25D; 21 with the first
  half of 25H; 13 and 14 with 25B; 5 with 25C; the last row of 23 with 25L.
- **Some are not choices:** 24 and 25K are pointers; 19a, 19d, 22b and 25J offer no other
  choice and are wording or consequences. `DOCUMENT_RULING_SHEET.md` gives every part of every
  decision a line, and marks those that are defaults he can let stand.

1. **Lasting identity (gap 1).** Every thing gets an identity when it is made: a whole number
   from 1 to 9,007,199,254,740,991 (2^53 - 1), from one counter the project keeps. It is never
   reused and never changes. A name and an anchor are labels on top of it. Every stored pointer
   holds identities, never a name and never a place in an order. The project itself is named by
   0, so that a record can name it and a package can keep data on it (Idn 2). One thing is
   named by more than one number: a place in text, by a paragraph's identity and a count
   (decision 14); it is used to ask for a change and is never stored as a pointer. Reason: card
   F supports the lead's (a).
   Counted identities kept apart from names held; the faults came from finding a thing by its
   place in a list (P8-241, P8-277, P8-595, P8-596), from identities a caller made up (P8-195),
   and from identities that were unique only inside one text (P8-438, P8-341). So the card adds:
   unique across the whole project. The top is the Numbers length's, so a tool that reads
   numbers as doubles reads every identity exactly (V1). **This rewords D2, which is ruled** ("by
   name"), and D11 ("by their anchors") and D13 ("by name"). Other choice: the name is the
   identity. Cost: a rename must chase every pointer; in the older system a style's name was its
   identity, and it had no rename at all (F, L42).
2. **Identity through a copy, a move and an undo.** A copy gets new identities throughout
   (decision 27). A move, a rename and a grouping keep them. An undone delete brings back the
   same identity, in the same place in every order it was in. The counter never goes back, so
   after an undo the document is the earlier one in everything but the counter. Reason: the
   older undo did bring the same identity back and its owner ruled the spent counter a property
   (P8-584), but a deleted frame came back on top of its page, not where it was (P8-277). Other
   choice: rewind the counter. Cost: one identity could name two different things in the
   journal's history (R2, R4). How an undo puts a thing back is decision 38, and what happens
   when it comes late is decision 26.
3. **Own space, and the order of the six (gap 2; T1, I7).** Every object has its own space:
   first axis to the right, second axis down, as both old systems had (G, L44). Its six carry a
   point of that space into its holder's space in this order: scale each coordinate by its
   ratio; slant, the first coordinate gaining the second times the tangent of the skew; turn by
   the angle about the origin, a positive angle taking the first axis toward the second
   (clockwise as seen, as both old stores were); add the offsets. A scale ratio of zero is
   refused. The skew keeps the range N5 rules, strictly between -90 and +90 degrees, and no
   tighter one: Document cannot
   work out a tangent (F1), so shape work refuses a slant whose result will not fit (step 7).
   Reason: with this order and decision 6, every matrix that does not flatten a thing has
   exactly one six, which I7 and I9 need. Card H neither supports nor contradicts the lead's
   order: no old object stored a scale or a skew. The old engine did draw a mirror before its
   turn, which agrees, and the one old skew, never used, slanted this same axis first (L49).
   Other choices: another order, or a skew of the second axis. Cost: none known, but it must be
   one order, ruled, for every importer.
4. **The fixed point of a turn and a scale (gap 2).** The origin of the object's own space, as
   the lead recommends. For a thing with a size that is its top-left corner. For a placement it
   is the top-left corner of the source's natural size, which a crop may hide (Fig 3). For a
   group it is the point the caller gave when the group was made (Grp 1). **Card H contradicts
   this as a record of the old code:** both old systems turned about the middle of the stored
   box, worked out each time and never stored, so a turn changed one number and could not drift
   (L49, L51). Recommended all the same, because the middle of a 9 by 10 box is not on the grid:
   turned a quarter turn about it, the box's edges land on half units, against N6. Cost, worked:
   about the origin, a turn in place changes three numbers, the angle and both offsets, in one
   record (T4), and the offsets are rounded by the window. The origin moves by the half-size
   turned by the old angle, less the half-size turned by the new one. For a 9 by 10 box the
   first quarter turn moves it 9.5 and 0.5 units, which no rounding can store, so after one turn
   the box sits half a unit from where an exact turn would put it. The error does not build
   up. N3 now rules that nearest sends an exact half away from zero and that a distance is
   rounded before its whole-number origin is added. Under that rule the origin is back where it
   began after 4 quarter turns, and after 400, whether the window turns about the exact middle
   or about the grid point nearest it, found afresh at each turn since Document stores no such
   point (T2). (Draft 2 also worked the two rules he did not take; a half sent toward plus
   infinity would have moved the box 200 units in 400 turns.) A box with two even sides, or two
   odd ones, turns exactly: the two halves cancel. Any other angle costs one named rounding of
   at most half a unit each way. So one choice is left for him here: the origin, or the other
   choice, which is to store the place of the fixed point in the box as two more lengths, so
   that a turn in place changes one number. That can be added later without changing what
   today's numbers mean; the old middle cannot. The window brief (step 10) says which point it
   turns about.
5. **What stores a size (gap 2; with 25C).** A frame, a rectangle, an ellipse and a child page
   store a size, apart from the six, as the lead recommends. A placement stores none:
   its crop is a box in the source's own space, and its drawn size is the crop times its scale
   ratios. A group, an equation and a curve store none: theirs follows from what they hold.
   Reason: card J weakens "every object has a size". The old engine kept a picture's drawn size
   beside its crop, and a replaced picture of another shape was drawn into the old size, with no
   test (L58). Other choice: a size on every object. Cost: that trap, and two homes for one fact
   (E1).
6. **One spelling of a mirror (gap 3).** The second scale ratio is always above zero, and a
   mirror is a first ratio below zero. Whatever makes a six rewrites a second ratio below zero
   by changing the sign of both ratios and adding a half turn, which is the same placement
   exactly, whatever the skew: scales 1/1 and -1/1 at 0 degrees are stored as -1/1 and 1/1 at
   -180 degrees. Reason: card H supports the lead's (a). Both old systems could store one look
   two ways and sealed the two apart (L50); no fault was traced to it. Other choices: (b) store
   both as made; cost: equal placements seal as different (G1). (c) The old engine's two mirror
   marks, beside ratios kept above zero (card C, as corrected). **Choice (c) is now against N6,
   ruled 2026-12-10:** "a flip is a scale ratio with a negative top". It is kept here only so
   he can see what was weighed. The cost Numbers decision 7 names, a flip made at zero size
   that is not remembered, cannot arise here: a ratio of zero is refused.
7. **An object across the fold (gap 4).** It stays with its one holder however far it reaches,
   and dragging it across the fold changes only its offsets. Giving it to another page is a
   change of its own, which keeps its identity (Obj 4). A docket stores whether its pages face
   and on which side its first page falls; the pairs are worked out from the page order and
   never stored. Reason: card E supports the lead's (a) only by absence. Neither old system had
   a fold or a pair, each object named one page for life, and no fault was traced to that (L39).
   The older system refused anything that left its page, which D4 rules out. **This reads D2,
   which is ruled, as covering what flows or is shared,** not a single object. Other choices:
   (b) the docket owns it; (c) the pair owns it. Cost: a second kind of holder, and a drag that
   changes who owns a thing.
8. **What is the master docket for?** Only he can say what he meant by it. The choices are set
   out so he can rule in a word.
   - (a) It is only the docket a project starts with, which cannot be deleted. That is what the
     old engine's was, and it was not a repeated page (E, L36, L38).
   - (b) It is also the home of what dockets share: a page of any docket may point to a parent
     page of the master docket.
   - (c) The words are struck from section 2. A project has one or more dockets, and the last
     one cannot be deleted.

   Recommended: (b). It gives the name a job, lets the chapters of a book share one running
   head, and keeps D1 as ruled, where the lead's own answer to gap 5 (the project owns parent
   pages) rewords it. **This is a guess at his meaning and is marked as one.** Cost of (b): one
   docket is unlike the others, and a parent page there can be in use by pages its own docket
   does not hold. Under (a) or (c), the words "or of the master docket" fall from 9(a) and Str
   4, and sharing a parent page between dockets waits for a later rule. Under (c), Str 1 reads
   "the last docket is never deleted".
9. **Parent pages (gap 5; D5).**
   - (a) *Home.* A docket owns its parent pages, apart from its run of pages. A page points to
     a parent page of its own docket or, if decision 8 is ruled (b), of the master docket. The
     lead's choice, that the project owns them, **rewords D1, which is ruled:** only a docket
     owns pages. For the author the lead's choice buys one shelf of parent pages that every
     docket may use, with no docket set apart; it costs a kind of page that belongs to no
     docket, so its frames could show no docket's text. The cards do not bear on it: the older
     system had no dockets.
   - (b) *A parent of a parent.* Allowed to any length, and a loop is refused, as the lead
     recommends. Card E weakens this: the older system refused a second level, and no fault or
     wish for more was recorded (L38). Cost of one level only: a chapter's first page cannot
     build on the plain page.
   - (c) *What a page may change.* A page may hide any number of the repeated objects it
     reaches, and nothing else at step 2. What is hidden is a list stored on the page that
     hides, and each hiding is a change like any other (Str 5). A hiding follows its object
     into a group, and a parent page's own hidings hold for every page that points to it. The
     lead adds replacing a
     repeated frame's text. **No card gives that any footing:** the older system lent shapes
     only, never text, and had no hiding either. Text that differs from page to page comes from
     a shown value (decision 21). Cost: a one-off running head needs its own parent page until
     a later ruling.
   - (d) Everything on a parent page repeats, text frames too. Other choice: shapes and
     pictures only, as the older system had. Cost: a running head is text in a frame, so it
     could not repeat. A frame on a parent page is stored once, and is in its text's list once
     (Txt 7); what each page that points there then draws is placement work's (step 9).
10. **Which part stores what, and five new rules (gap 6).** Add to section 9, as the lead
    recommends: "Document stores every object and its parameters. Placement work stores nothing;
    it works out where things go." Cards H and K support it: what the old systems worked out
    afresh was never stale, and the one worked-out answer they saved was (L52, L60). Section 7
    would gain these five, each of which he may rule apart:
    - **Group.** "A group holds its members in order and has its own six. A member's numbers
      are measured from the group's origin. A group stores no size, never holds itself, and
      holds at least one member." Card H shows the old way was the opposite of T3: members were
      measured from the page, the group stored nothing, and no command could move a group at
      all (L51).
    - **Table.** "A table belongs to its docket and is shown through frames in order, as linked
      text is. Its rows, its columns and its cells have identities. A cell is found by its row
      and its column and holds text and a role." See decision 11.
    - **Footnote.** "A footnote belongs to its docket. One place in the text points to it, and
      the two are made and deleted together. Its number and its page are worked out, never
      stored." Card F: an old note's body stayed on the page first given when its mark moved
      (P8-559).
    - **Note.** "A note belongs to one placement and names its target in the source's own
      space, or by a name the source gives one of its parts. A note whose target is gone is
      kept and flagged." No card gives this any footing: neither old system had notes (L58).
    - **Asset.** "An asset is one set of bytes, with an identity and a fingerprint. Its name is
      a label only. The same bytes are never two assets." See decision 22.
11. **Tables.** Four parts.
    - (a) The docket owns a table and frames show it, so a long table can later break across
      pages with nothing new saved (D2).
    - (b) A row, a column and a cell each have an identity. A cell is made with its row or its
      column and goes with either, and it is still found by its row and its column, so a cell
      found that way before rows are added or removed is the same cell after. **This is changed
      from draft 2,** which gave a cell no identity. Reason for the change: under decision 38 a
      record names what it wrote by identity, and a cell's role, its cover and its text need a
      thing to sit on; a package's data on a cell needs one too (I11). The old engine's rows
      and columns had identities and its cells had none, with a test that a cell was still
      found after rows came and went (G, L45); that promise is kept. Other choice: no identity,
      and a cell named by its row's and its column's. Cost: a second way of naming, in every
      record, refusal and relation that touches a cell. Cost of the recommended: a table of
      256 by 256 takes 131,585 identities.
    - (c) Merged cells are stored from the start: a cell may cover a block of cells to its
      right and below. Neither old system stored a merged cell (P8-568, open), so this has no
      footing. Cost: three statements, three refusal names and a broken state at step 2, for a
      thing no later step yet asks for by name. Other choice: leave merged cells out. Cost:
      adding them later changes what is saved, which section 7's closing lines warn against.
    - (d) A row or column added strictly inside a block makes the block one larger, and the new
      cells there are covered. A row or column that a block crosses cannot be deleted until the
      block is taken apart (Tbl 4, Tbl 8). Other choice for the delete: the block shrinks by
      one. Cost: deleting the block's first row would have to move its text to another cell,
      unasked.
12. **What a delete does.** Five cases.
    - (a) A thing that is *held* goes with its holder: a page's objects, a group's members, a
      table's rows, a text's paragraphs, a footnote and an inline object with the item that
      points to them.
    - (b) A thing that is *used* cannot be deleted while it is used, and the refusal names the
      user with the lowest identity: a style, a value, a source, an asset, a parent page, and a
      linked text or a table that a frame shows.
    - (c) A *relation* goes when either end goes.
    - (d) An *entry in a list* goes when what it names goes: a frame in a text's list, a thing
      in a reading order, an object in a page's hidden list.
    - (e) A *reference* whose cited thing is deleted loses its relation by (c) and stays in the
      text, citing nothing. That is not a broken state: it is flagged, as a note with no target
      is (D15), and one question lists every such reference (Rel 5). Other choice: a cited
      thing cannot be deleted, as the older system had it (F, L43). Cost: a page cannot be
      deleted while any reference anywhere cites something on it. The older system's one other
      case of this kind also refused: a merge run stopped whole when a name in the text had no
      match (K, L60, as corrected).

    He may rule the five apart. The other choice set out below answers (b) only; (a), (c) and
    (d) have no other choice that keeps the document sound. Every delete hands back all it
    removed, as writes, so an undo puts all of it back (decision 38). No stored pointer ever
    names a missing thing. Reason: the older system refused every delete of
    a used thing and still left pointers to things that were gone, found later as faults
    (P8-274, P8-432; E, L40). Other choice: refuse them all. Cost: its tables could only be
    taken apart backwards from the last cell (G, L45).
13. **Text outlives its frames (with 25B).** A docket may own several linked texts. Deleting a
    frame or a page never deletes text: the frame leaves its text's list of frames and the text
    stays, even with no frame left. A frame may also show nothing. Reason: the old engine kept
    text without a frame but refused edits to it, and called an empty one broken (E, L37, L40);
    neither is needed. This reads "the text a docket owns" in section 2 as any number of texts,
    and so **rewords D1, which is ruled** ("its linked text"). Other choice: text goes with its
    last frame. Cost: a deleted page takes the author's words with it.
14. **How text is held, and how a place in it is named.** A text is a list of paragraphs. Each
    paragraph has an identity, a role, a style and its content. The content is a row of items,
    and an item is one Unicode scalar value or one text pointer. A place is a paragraph and a
    count of items from its start, so a paragraph of n items has n + 1 places. A text pointer
    stands for an inline object, a footnote, a value to show, a reference, or nothing (a bare
    mark that can carry an anchor). Reason: card I. A place counted in bytes was refused when it
    fell inside a character, and the window counted another way (L53). Marks kept beside the
    text had to be moved by every edit, and three faults lost them or left them past the end
    (P8-415 and two with no row). A pointer in the text moves with it by construction (D6).
    Cost: a place can fall inside what a person sees as one letter, such as a letter and its
    accent; the window must not stop a caret there (step 10). Counting seen letters needs
    Unicode's tables, which are outside code (H14). Other choice: one string for a whole text,
    with the breaks between paragraphs inside it, as the old engine held it. Cost: an edit
    moves every later place in the whole text, and a paragraph has no identity to carry a role
    or to end a relation.
15. **Typing at the edge of a mark.** Typed text takes every mark of the item before it: its
    formats, a run's style and a run's role alike. At the start of a paragraph it takes those
    of the item after. Text put in with marks of its own, as a paste is, keeps exactly those
    and no others, also when it has none. Which of the two a caller asks for is the caller's
    choice (Txt 4). Reason: the two old systems disagree and the owner never ruled. The older
    gave text typed at an edge no format; the newer went on in the format before, and its own
    comment says the rule was not yet ruled (I, L54). Other choice: the older rule. Cost: typing
    at the end of a bold word comes out plain. This is a default he can let stand.
16. **Roles (D9; the gaps file's smaller point).** Every paragraph has one role from a closed
    list: title, heading (level 1 to 6), body, list item (level 1 to 9, numbered or not),
    caption, quotation, code. A run may have a role of its own from a second closed list:
    emphasis, strong, citation, code. It is stored as a mark on the run, never read from a style
    or a name. Card I supports the first half: the older system kept a paragraph's role beside
    its style, and the newer engine's role on any run of letters was marked as debt (L55). It
    weakens the second: the older system kept a run's role on the style the run wore.
    Recommended on the run all the same, so that restyling cannot change what a thing is (G3).
    Other choices: a role read from the style; cost: that. Or lists a package can add to; cost:
    an exporter meets roles it cannot write (E2 to E4). A closed list can be widened by a later
    ruling without stranding a document.
17. **Styles (D13).** A style states any of a closed list of formats. Every style but one is
    based on exactly one other style, and a loop is refused. The one is the project's base
    style: it states every format, has no basis and cannot be deleted. So every chain of bases
    ends at it, and every format always has an answer. For each format the nearest statement
    wins, in this order: a format mark; the run's style and its bases, stopping short of the
    base style; what the paragraph itself states; the paragraph's style and its bases, through
    the base style. The base style is asked last, and once. Draft 1 gave this order two ways,
    and one of them let a run's style hide every format of its paragraph; Fmt 4 now works the
    blind read's case. Reason: the older cascade made a paragraph's own format the whole answer
    over its style, not a blend, and three faults dropped a style's weight, slant or language on
    the way (P8-614, P8-449, P8-464; I, L55). Other choices: no base style; cost: an unstated
    format is decided inside the text engine, out of sight (S1, S4). Or a style that may have
    no basis; cost: one look with two spellings, no basis and the base style (G1).
18. **Reading order (D9).** Each docket stores one list: its linked texts, its tables, and the
    objects on its pages that are read. Each is listed at most once. A thing left off is
    decoration and is not read. Listing is a change of its own: a thing that is made, or
    copied, is left off until a caller lists it at a stated place. Reason: neither old system
    stored a reading order apart from the order of
    text, and the older exporter placed figures by a count it worked out itself (G, L44). Other
    choice: work it out from positions. Cost: G3 and E2 to E4 lose their footing. What may be
    listed is decision 34.
19. **Values (gap 7; C1, C2).** Four parts.
    - (a) C2's "unit" becomes "unit of measure" everywhere, as the lead recommends. No other
      choice is offered: section 2 already gives "unit" to the grid step.
    - (b) A value's type is one of six: a whole number, a ratio, a decimal, text, a date, true
      or false. Other choice: numbers and text only at step 2. Cost: the handout of X13 holds
      its day of measurement as text, which nothing can compare. A closed list can be widened
      later without stranding a document.
    - (c) Every decimal value carries a power of ten, a whole number from -999 to 999 beside an
      N8 decimal, so 6.02 x 10^23 is the decimal 6.02 and the power 23. It is always stored,
      and 0 means none, so there is one spelling (G1). Other choice: widen the N8 decimal
      itself. Cost: N8, ruled 2026-12-10, is reopened, and its 128-bit bounds with it. How the
      power takes part in arithmetic is decision 29.
    - (d) The unit of measure, the uncertainty and the count of significant figures are three
      separate fields on a whole number, a ratio or a decimal; no change to one touches
      another, or the value. The uncertainty is a decimal with its power of ten, not below
      zero. No other choice is offered: C2 asks for exactly this.

    Card K neither supports nor contradicts the lead's list. No old value had a type, a unit of
    measure, an uncertainty, significant figures or a power of ten; every old value was text,
    on purpose, and a date was three whole numbers (L59).
20. **Open ruling 7, which holds up this step: may formulas use doubles? (with 25D)**
    Recommended: no, and open 7 is closed as already answered by F1, which is ruled and says
    whole numbers cover "values". This is a reading of a ruled rule more than a choice, and it
    still needs his word, because it closes an open ruling. A formula works in whole numbers,
    exact ratios and decimals (C3 as written), and says itself where it rounds: each divide of decimals and each rounding
    names its places and its direction (N3). Reason: F1 and H3 forbid double arithmetic in
    Document; Document may not use shape work, where Verity's own sine and cosine live (section
    9); and an exact answer is the same on every machine and in a reader's browser (E6). Cost:
    no root, no power with a fraction, no sine, no logarithm, so the handout of X13 can add,
    scale and compare but not take a root; and an author must round wherever a result would
    pass 18 digits. Other choice: yes. Then F1, F2 and H3 carry "open 7" until he rules how; a
    fifth job joins F2's four; those functions are worked in strict doubles outside Document
    and come back as a decimal through one named rounding; the working out of formulas moves
    from Document to the door; section 9's Document row changes; and Val 3 to Val 14 are
    redrafted. A later wish for roots is then a new ruling that reopens F1, not a loose end
    here. Card K gives no help: no old system had a formula (L60).
21. **Numbers worked out from order (with 25H).** A page number is worked out when asked for,
    from the page's place in its docket's run and the docket's first number, and is never
    stored. A text shows it through a text pointer, so a parent page's one pointer answers for
    each page that points there. The numbers of footnotes and figures follow the same rule at
    the steps that show them. The first of those is step 5: its script adds "a numbered
    caption" (C5), and a number typed as digits would be the stale saved answer this decision
    exists to prevent. So step 5's brief adds a text pointer that shows a figure's number, and
    says what order it counts in; that adds one row to a closed list (Txt 8) and strands no
    document. Other choice for that: store such a pointer from step 2. Cost: an order of
    counting decided before any caller exists. Document keeps no last answer and no width for
    a shown number.
    When a shown number changes the lines it sits in, and so perhaps the number, the round that
    follows is placement work's, and the words each pointer shows go into the seam's question
    (S1; gap 2 of `BLIND_PROPOSAL_GUIDE_GAPS.md`; steps 8 and 9). Reason: the old page and note
    numbers were never saved and never stale. The one saved worked-out answer, a contents list
    written into the text, stayed stale until someone asked again, and nothing did (P8-561,
    P8-310; K, L60). Other choice: store them. Cost: that fault.
22. **Assets, sources and crops (D14, D15).** Four parts.
    - (a) Document stores an asset's fingerprint as 32 bytes it is handed and works none out:
      hashing is outside code (H14), and the bytes are the save's to keep (step 3). Other
      choice: Document hashes. Cost: outside code in Document, by ruling.
    - (b) A source stores its natural size in units, fixed once on the way in (I5), and for a
      picture its pixel counts.
    - (c) A crop is a box in units in the source's own space. Other choices: whole pixels, or
      exact shares of the picture. No form survives every replacement. Pixels point at another
      part when the same picture comes back at another resolution. Units do too, when it comes
      back with another natural size. Shares do when its shape changes. Units are recommended
      because a drawing has no pixels and a crop is then a box like any other; (d) shows the
      author what became of each crop.
    - (d) Replacing a source keeps the source's identity, so nothing that points at it changes.
      Each crop is kept where it still lies inside, cut to the part inside otherwise, and set
      to the whole when nothing is left; the change lists every placement and which of the
      three happened. Other choice: every crop is reset to the whole. Cost: the editor's crops
      are lost at each refresh, against D15.

    Reason: card J. The old engine's crop in pixels was kept as the same numbers on a new
    picture, with no review. The older crop, a share of the picture written to four decimals,
    could be saved in a form its own reader refused (P8-357). An older replacement made a new
    asset and missed the shapes that used the old one. Neither system ever read a picture's
    resolution (L56 to L58).
23. **Limits that are choices.** Each is a default he can let stand, and each can be widened
    later without stranding a document. None can be narrowed. One refusal covers them all
    (`limit_passed`), and it names the limit.

    | Thing | Limit | Where the number comes from |
    |---|---|---|
    | A name of any sort (Obj 6) | 1 to 200 scalar values | Old docket name (E) |
    | An asset's name, a source's view | 0 to 200 scalar values | A choice |
    | Plain text (Obj 12) | 0 to 4,000 scalar values | Old field limit (K) |
    | An equation's source | 0 to 65,536 scalar values | A choice |
    | A paragraph | 0 to 1,000,000 items | A choice |
    | A table | 1 to 65,536 cells | Old engine (E, G) |
    | The points of one curve | 2 to 65,536 | Old limit was 4,096 (G) |
    | A spline's degree | 1 to 9 | A choice |
    | A source's part names | 0 to 65,536 | A choice |
    | Extension data on one thing | 0 to 64 pieces of 0 to 16,777,216 bytes | A choice |
    | A formula | 1 to 1,000 parts | A choice |
    | A power of ten | -999 to 999 | A choice |
    | A docket's first page number | 1 to 999,999 | Old limit was 9,999 (K) |
    | A picture's pixel count, each way | 1 to 2,147,483,647 | A choice |
    | A date's year | 1 to 9,999 | Old range was 1900 to 2999 (K) |
    | A page's side | 1 unit to the largest length | Old engine: above nothing (E) |
    | Depth of nesting; length of a chain | No limit of its own (Grp 5; 25L) | D3 |

    The formula's limit was 1,024 in draft 1. It never rested on the child grid, and is now
    1,000 so that no second 1,024 is left to be mistaken for it.
24. **A pointer, not a decision: new terms and guide wording.** The terms are under "Words"
    above. The wording that would follow: D2, D11 and D13 (decision 1); the reading of D2 (7);
    section 2's "master docket" (8); D1 and D5 (9, 13); section 9 and five new rules (10); D9
    (16, 18, 34); C2 and a rule for a value's types (19); open 7, F1 and F2 (20); T1's order
    and fixed point (3, 4), and its "two offsets in units", which are counts of child steps
    inside a page on the child grid (36; N7); section 2's "linked text", "frame", "table" and
    "extension data" (13, 25C, 25G, 25J); D8 (25G); P2 (25I); a rule for the equation and one
    for a rendition (25E, 25H); T6 and R4 (26, 38); N3's list of causes (41). The brief writer
    may not edit the guide, so the lead drafts these when he rules.
25. **The twelve new gaps from the blind read of the guide (triage A to L).** Each is proposed,
    and each quotes the wording it takes.
    - **A. Which part combines the levels.** Take this for section 9: "Document stores each
      level's six and never combines them. Shape work combines levels (step 7); placement work
      asks it to (step 9)." This brief already needs no matrix (Six 1). Other choice: Document
      combines. Cost: a matrix in a part that may hold no double (F1).
    - **B. Text outside the linked text (with 13 and 14).** A docket owns one or more linked
      texts; a cell and a footnote each own their text; all text has one stored form (Txt 1).
      A caption is not a text of its own but a paragraph, in any text, tied to its figure by a
      relation (Rel 1), because D11 makes a caption a relation. Other choice: one linked text
      to a docket. Cost: a sidebar needs a docket of its own.
    - **C. Does a placement sit in a frame? (with 5)** A placement is an object in its own
      right, with its six, and its crop is its box. A frame shows text or a table and has its
      own six, as every object has. Section 2's "or a picture" is struck, and T3 lists every
      kind in the table of 4.4. Reason: the old engine held a picture two ways at once, a crop
      and a fit, and they went out of step (J, L57, L58). Other choice: a picture frame holding
      a placement. Cost: two sixes and two boxes for one picture.
    - **D. Open 7 against ruled F1.** Answered once, in decision 20.
    - **E. The equation.** An equation is a kind of object of its own. It stores two things the
      core keeps and does not read: its source, as text, and the name of its notation. It
      holds, as a group does, the ordinary objects that are its rendition (O5), and it has its
      own six. It sits in a line through a text pointer, or on the page; it can be described,
      anchored, cited and listed in a reading order as one thing. Its size is its rendition's,
      worked out by shape work (T7), never stored. An outside item makes the rendition (step
      12), so at step 2 an equation can be held, moved and cited, but not made from its source.
      Draft 1 made it a plain group known only by two pieces of extension data, which the core
      never reads; the core could then not tell an equation from any other group, against I3
      and E2. Other choice: a structure the core understands. Cost: open 8 would hold up step
      2. Or no equation until step 12. Cost: what is saved changes then.
    - **F. What a formula is written in.** A fixed form of Verity's own, stored as a structure
      and worked out by Document (Val 3 to Val 14; decision 28). No new open ruling is then
      needed. Other choices: text in a grammar; cost: Document must read text, and one formula
      has many spellings (G1). Or the script language; cost: against "kept apart" in section
      12.
    - **G. "Typed" extension data.** Take this for D8, with its first three words changed to
      "Any thing with an identity", which is wider than D8 has it now: "An object may carry
      extra data from a package. Each piece has a label the core stores and compares but never
      checks against the bytes: the package's name and the name the package gives that kind of
      data. The bytes themselves the core keeps safe and does not read (F6)." Reason for the
      widening: a style, a value and a docket come from packages too (O4, O5). The project,
      named by 0, may carry pieces as well, so a package's settings for a whole project have a
      home. Other choice: objects only, as D8 says. Cost: a package's settings for a style
      have no home.
    - **H. Numbering, and a rendition's stored form.** Numbers: worked out and never stored
      (decision 21). Renditions: take this rule, "A rendition is stored as paths, text and
      pictures that ordinary Verity draws", without the triage's last six words, "with its
      size in units": a stored size would be a worked-out result beside the thing it measures
      (T2).
    - **I. A synthetic docket's split.** Take this for P2: "A synthetic docket is a rebuildable
      answer. Its split is never saved and never changes a record." Document then stores
      nothing for it, at step 2 or at step 16. Other choice: the author sets a split. Cost:
      open 12 holds up step 2, and this brief gains a field on the docket.
    - **J. "Object", "child", "description".** Take these three lines for section 2, the first
      two changed to follow decisions 11, 25C and 25E. "Object: a thing with a place of its own
      on a page, in a group, in an equation, in a child page or in a line of text: a frame, a
      placement, a shape, a group, an equation, a child page." "Child: an object held by a
      group, an equation or a child page." "Description: words that stand for a thing for a
      reader who cannot see it." A table is not an object: a frame shows it, so section 2's
      "Table: an object made of rows" would read "a thing made of rows". An inline object is
      any object whose holder is a text pointer. E1's "description" of the save then needs
      another word. Identity goes to every thing in Idn 2, not only to objects. No other choice
      is offered: this is wording.
    - **K. One word for one sense. A pointer, not a decision.** "Placement" keeps D14's sense,
      and V2, O6 and X14 say "place"; "format" is for text; "view" alone is a source's; "role"
      is D9's; "author" is the one word for the person at the window. This brief already writes
      so.
    - **L. The depth of nesting (with the last row of 23).** No limit: "A child page nests to
      any depth. A child page that would hold itself, directly or through others, is refused."
      The tests nest 100,000 deep, in place of the triage's placeholder of 64, because a walk
      that uses the machine's own stack is the fault to catch (H7) and a shallow nest cannot
      catch it. Cost: no timing of such a case exists, and B3's budgets are 30, 60 and 180
      seconds; section 7 says what gives way if it does not fit. Two costs can be named now,
      and the plan must meet both. Finding "the nearest page or child page above" (Six 6), and
      checking for a loop, each walk up the nest, so a nest of 100,000 built one level at a
      time is about 5,000,000,000 steps unless the part keeps something beside each object.
      And a nest held as things inside things is freed by a walk on the machine's own stack,
      which Grp 5 forbids; that settles how the part holds objects. Other choice: a fixed
      limit. Cost: D3's "any depth" is narrowed.
26. **An undo that comes late (R3, R4; Gen 5).** Under decision 38 an undo is the writes of
    the change, read backwards and put in by Record. Put in next, they give back the earlier
    document exactly. Put in later, Document promises only two things: each write is put in
    only where it fits, and the check of 4.13 says whether the result is sound. Whether a late
    undo is offered at all is Record's, by R4, and it judges from the writes: two writes are
    to the same thing when both are to one thing's own values, or both to one list of one
    thing, or either makes or removes the thing the other touches (the Record brief's Und 5).
    Worked: a page's order is A, B, C; B is deleted; C is deleted; the first delete is undone.
    Both deletes wrote the page's list of objects, so the undo is refused and names the second
    delete. Worked again, from A7's step 6 taken as single changes: paragraph [6] is split,
    making [10]; "The rig" is typed in [10]. The split made [10] and the typing wrote it, so
    the undo of the split is refused. Without such refusals a late undo can fit and be wrong.
    From A, B, C: B is deleted, E is added at the back, and B is put back at its old place 1.
    The order is then E, B, A, C, with B behind A, where it began in front of A. Reason: an
    undo that lands a thing somewhere new is not an undo (T6), and Document keeps no history to
    tell (G4). Cost: an undo out of turn is refused whenever anything else was added to, taken
    from or moved in the same list since, or typed in the same paragraph; and since a copy
    reads the object it copies, an earlier change to that object cannot be undone while the
    copy stands. Other choice: an undo names the neighbour its thing stood in front of, not a
    place, so it can still return when the list has changed. Cost: "the same place" has no
    single meaning, the neighbour may be gone, and R4 grows a case. R4 itself is proposed, and
    is Record's (step 3).
27. **What can be copied, and what a copy gets (Idn 5).** Two parts.
    - (a) *What.* At step 2 only an object can be copied, with all it holds. Text is copied by
      reading a range and putting it in elsewhere with its marks (Txt 4); the text pointers in
      the range are not carried at step 2. Other choice: copies of pages, dockets, styles and
      values at step 2. Cost: a rule for the copy's name, which is a silent decision.
    - (b) *What a copy gets.* The caller names the object, the holder and the place in its
      order. The copy has every stored field of the first, byte for byte, but four things: it
      gets new identities throughout; it has no anchor; a copied frame shows nothing; and it
      is in no reading order and no hidden list. A copied placement shows the same source.
      Other choice: a copied frame joins its text's list after the first. Cost: a copy that
      changes how the text flows, unasked.

    No relation is copied at step 2: every kind of relation has an end in text (Rel 1), and
    text pointers are not copied yet, so draft 2's rule for copied relations could never act
    and is struck. Reason for the whole: draft 1's one sentence could not be built: a copied
    docket, style or value would have no name, and a copied asset would be bytes already held.
    Card F: the older copy went by places in a list and stopped at the third member of a group
    (P8-596). Card G: it rebuilt a shape from a list of fields and left two behind (L48),
    which is why (b) names what is left out and not what is taken.
28. **A formula's types, and the order it is worked in (C3, C4).** Three parts.
    - (a) *No type is changed unsaid (H5).* The two inputs of an operation have one type, and
      each move between types is an operation of its own (Val 10). A whole number divided by a
      whole number is a ratio, exactly. A formula's answer has the type of the value it
      belongs to. Other choice: types that widen by themselves. Cost: a rounding or a change
      of type nobody asked for (N3).
    - (b) *It is worked from the left.* Each input is finished before the next is begun, then
      the operation, and the first refusal met in that order is the answer (Val 12). Other
      choice: from the right. Cost: none; but it must be one order, or "first cause" cannot
      be tested.
    - (c) *Choose works its test and then only the side chosen,* so "choose (true, 1 divided
      by 2, 1 divided by 0)" is the ratio 1/2; *and* and *or* work both sides. Other choice:
      *choose* works both sides. Cost: no formula can guard a divide against zero.

    Reason for the whole: with no table of types, "wrong types" could not be tested.
29. **The power of ten in arithmetic.** Multiplying adds the powers and dividing subtracts
    them, while Numbers works the digits. Adding and subtracting need equal powers and are
    refused otherwise (`powers_differ`): the formula first brings one input to the other's
    power by a move of its own, which is exact or refused. Comparing is by amount, exact, for
    any powers. Reason: every step is exact or refused, by Numbers' own operations, and the
    formula says where digits shift. Cost: an author who adds 1.5 x 10^3 to 2.5 x 10^2 must say
    which power the sum is written in. Other choices: the sum takes the lower power unasked;
    cost: a silent choice of form, 17.5 x 10^2 and not 1.75 x 10^3. Or at step 2 the power is
    only carried and shown, and a formula refuses a decimal whose power is not 0; cost: 6.02 x
    10^23 can be shown but not used.
30. **How a value is shown (C2; Val 8, Val 13).** A text pointer that shows a value stores
    one of three ways: as stored; to a count of places, with a direction; or to a count of
    significant figures, with a direction. The pointer alone decides. The value's own count of
    significant figures is a fact about the value, carried for the author and for export, and
    showing never reads it. Document hands back the rounded decimal and what was lost; turning
    that into characters is the window's and the exporters' (steps 10 and 13). Reason: draft 1
    left two counts and no rule between them: 20.695475, carrying 3 significant figures and
    shown to two places, is 20.70. Other choice: a fourth way, "to the value's own figures".
    Cost: what a line shows then hangs on two stored things, and changing a value's count
    moves lines in every text that shows it. One point follows from decision 19(c): "to
    places" counts the places of the stored digits and keeps the power of ten, so 6.0221 x
    10^23 to two places is 6.02 x 10^23, and 1.5 x 10^3 to no places is 2 x 10^3, not 1500.
    Other choice for that: the places of the amount, so the second is 1500. Cost: 6.0221 x
    10^23 to two places would need 26 digits and be refused. An author who wants 1500 stores
    the value with the power 0, or brings it there in a formula.
31. **What a new project starts with.** Document holds no starting values of its own.
    Making a project takes from its caller the three facts, the master docket's name, facing
    and first page number, and the base style's name and every one of its formats. Reason: the
    standard allows no default where a default would be a silent decision (its section 4), and
    a case can then state the formats it expects. The window's brief (step 10) owes the values
    an author starts with. Cost: every caller that makes a project, and every case, states all
    13 formats of the base style. Other choice: defaults in Document. Cost: a font family, a
    size and a language chosen in the core, out of his sight.
32. **What a curve stores (D7).** A curve is a start point and one or more pieces, each
    ending at a point, and a mark saying whether it is closed. The pieces are a closed list:
    straight; quadratic, with one control point; cubic, with two; an arc of an ellipse, with
    two radii, a turn, which of the two arcs and which way round; and a spline, with its
    degree, its control points each with a weight, and its knots. Weights and knots are ratios
    (N4), which is how a drawing's plain numbers come in (I6). A rectangle and an ellipse are
    also kinds of object of their own, stored by a size (Obj 9); a circle is an ellipse of
    equal sides. An arc is a curve of one arc piece and has no kind of its own: draft 2's arc
    object, stored by a box, a start and a sweep, is struck, because it gave one arc two
    stored forms and a whole turn three. Document stores what it is given and draws nothing:
    whether an arc's radii reach, or a spline passes through its ends, is shape work's (step
    7). One object is one unbroken curve; a shape with a hole waits for paint (section 8).
    **No card gives the arc or the spline any footing:** neither old system stored one (G,
    L47). Reason: D7, and an importer that must not approximate on the way in (I10, I11); the
    old engine's importer kept a drawn form only as a picture and dropped every other painted
    path that was not one plain rectangle (G, L47, as corrected). Other choices, two: leave
    the spline until the CAD importer at step 12; or leave the spline and the arc piece. Cost
    of either: D7 is half met at step 2 and the closed list is widened then; no document is
    stranded by that. A third, the arc object again: its cost is given above.
33. **A frame in a line of text, and loops through showing.** A frame held by a text
    pointer, at any depth, may show a text or a table of the same docket, as a frame on a page
    may. Nothing may contain itself, where a text contains its inline objects and its
    footnotes, a table contains its cells' texts, an object contains what it holds, and a
    frame contains what it shows. A change that would close such a loop, at any distance, is
    refused (Txt 9). Reason: an equation's rendition and a boxed aside in a line are text
    inside a line (O5, D6), and draft 1 refused only the loop of one step. Other choice: at
    step 2 a frame held by a text pointer shows nothing. Cost: no text inside an inline
    object, so an equation's rendition must be outlines alone.
34. **What a reading order may list (D9; with 18).** A docket's linked texts and tables,
    and any object held, at any depth, by a page of its run. Not listed: a frame, since its
    text or table is listed; an inline object or a footnote, since each is read where its
    pointer stands; an object on a parent page, since it repeats on every page; and an object
    when something that holds it is listed, since a listed group, equation or child page is
    read as one thing. Reason: each thing is then read exactly once (E2 to E4). Cost: nothing
    on a parent page is read by its place on the page. The words of a running head are a
    linked text like any other: the author lists that text, and it is read once where the
    list puts it, or leaves it off as decoration. A page number shown there is read only as
    part of such a text. Other choice: an object on a parent page may be listed. Cost: one
    entry that must be read once for every page.
35. **One fixed name for one cause, in three lists (R10, H7).** Each cause of a refused change
    has one short fixed name (4.14). Where a change is wrong in two ways, the cause higher in
    the table is the one named. A refusal also names one thing: the thing asked for that
    failed, or the thing in the way, and where several are in the way, the one with the lowest
    identity. Each broken state has one fixed name too, and says which things it names (4.13);
    so has each refused answer (Val 14). Every name is proposed. The three lists are kept
    apart. The refusals of changes are the part's one error type (H7; standard section 6),
    with Numbers' own refusals carried inside it under their own names. A broken state and a
    refused answer are not errors: each is what a question hands back. Reason: draft 1 put up
    to three causes on a row and gave no order, and draft 2 promised a name for each broken
    state and gave none, so no case could say which name to expect. Cost: 37 published names
    for refused changes, 38 for broken states and 4 of Document's own for refused answers,
    and a later change to any of them needs a ruling on compatibility (standard section 9).
    Other choice: fewer, wider names with the detail in a second field. Cost: two things
    published for each. This is a default he can let stand.
36. **Which grid a number is on (N7, ruled).** N7 rules the grids themselves: a child page
    may use the child grid of 1,000 child steps to the unit, there is no other, and a count
    of child steps is never mixed with a length. What Document adds is proposed, in two parts.
    - (a) *Where each number sits.* A child page is made on the unit grid or on the child grid,
      and its grid never changes after. Every stored number of an object is on the grid of
      the nearest page or child page above it: its offsets, its size, its points and its
      radius. A child page's own size is on its own grid, and its six are on its holder's. A
      crop and a note's target are in the source's own space, in units, wherever the placement
      sits. An object in a line of text has no page above it, and the same line may be shown
      on pages of either grid, so its numbers are in units, as a text's formats are; its
      offsets are measured from the point where its pointer falls in the line. A number given
      on the wrong grid is refused wherever it is given: in making an object, in setting a six,
      a size or a curve, and in the offsets of a new group. No other choice is offered for
      (a) but an object in a line that takes the grid of whatever shows it; cost: one stored
      number with two meanings.
    - (b) *Moving between grids.* Giving or copying an object to a holder on the other grid
      is refused: 14,400,000 units is 100 mm, and the same count read as child steps is a
      tenth of a millimetre. That holds for a line too: an object on a child-grid page is not
      given into a line. Other choice: convert as it moves, exactly going down and rounded
      going up. Cost: a change of holder that loses value, in a part that otherwise never
      rounds what it stores.

    Reason: N7 keeps the two counts apart by type, and the prototype's one measured trap was a
    child's number brought to its parent's grid too soon (Numbers cards B and B2). Cost of
    (b): at step 2 an object cannot be moved into or out of a page on the child grid; that
    needs a named rounding on the way up, which comes with placement work (step 9). **This
    rewords T1 (proposed),** whose "two offsets in units" are counts of child steps there.
37. **Which names are allowed, and how two are compared.** A name is 1 to 200 Unicode
    scalar values. A control character is refused anywhere in it, and a white-space character
    at either end; Obj 6 lists both sets in full. A name is never trimmed or altered: one that
    is not allowed is refused. Two names are the same only when their scalar values are the
    same, one for one. Reason: both tests need only a fixed list in this brief and no outside
    tables (H14). Cost: a letter typed with its accent as one character, and the same typed as
    two, are different names, and so are "Body" and "body". The window may bring what is typed
    to one form before it asks (step 10). Other choice: compare after Unicode's normalising
    and case folding. Cost: Unicode's tables in the core, pinned, by ruling (H14), and names
    whose sameness can change when the tables do. This is a default he can let stand.
38. **New, and ruled with the Record brief's decision 1: what a change hands back (T6, R2,
    R3).** The two briefs disagreed. Draft 2 here handed back a *reverse change*: an
    instruction that undoes the change when it is worked. The Record brief wants *writes*:
    the values a change wrote, earlier and new, and never an instruction to be worked again.
    He rules once, for both.
    - (a) *Writes.* For each change done, Document hands back its writes, in the order made. A
      write is one of four: a thing made, given whole; a thing removed, given whole as it was;
      a thing's own values changed, with the earlier and the new; or a run of one of a thing's
      lists changed, with the place, the earlier items and the new. It also hands back what
      the change read. Document offers one more operation: to put a write into a stored state,
      forwards or backwards, checking only that it fits, which means that what the write says
      was there is there. An undo is then Record's: it puts the same writes in backwards. What
      this costs Document: every thing needs one spelling as own values and lists (Gen 12),
      which E1 needs in any case; a write is a second way to alter what is stored, beside a
      change, and it skips the rules of a change, so the check for broken states must run on
      what it leaves (decision 39); and a write that makes a thing brings its identity with
      it, so only Record, which holds the journal, can prove that no identity is ever used for
      two things.
    - (b) *A reverse change.* For each change done, Document hands back a second change that
      undoes it, and a list of what the first wrote. Record stores the changes and works one
      again to undo, or all of them to open a file. What this costs Document: a reverse change
      must be something any program can save and load, so "put this back under identity 12"
      becomes a request any caller may make, which is the old fault of made-up identities
      (P8-195); a late one can be done and be wrong unless the list of what was written is
      exactly right, which the blind read showed draft 2's was not; and opening a file works
      every change again by whatever rules the program then has, which R8 exists to avoid.

    Recommended: (a). T6 says it already: a change "stores the earlier values in its own
    record. Undo puts them back. It never multiplies back." Three findings of the blind read,
    what "wrote" covers, how the project is named, and what a reverse change is, are answered
    by (a) and stay open under (b). **This changes draft 2:** Gen 4, Gen 5, Gen 11, Idn 6 and
    decision 26 are rewritten for (a), and Gen 12 is new. If he rules (b), those return to
    draft 2's words, and the three findings need rules of their own before a build.
39. **New: a whole stored state, in and out (R8, R9).** Draft 2 gave no way to make a document
    but by changes, and no change may leave a broken state. So the check for broken states
    could not be tested, and Record could not open from a snapshot or say what is wrong in a
    damaged file. Recommended, in four parts that stand or fall together.
    - (a) *Out.* A document can be written out whole as a **stored state**: the project's own
      entry, named 0, which holds its facts and the counter, and then every thing in order of
      identity, each with its kind, its own values and its lists (Gen 12). Equal documents
      give equal stored states.
    - (b) *In.* A stored state is taken as given, with no check but that each thing is spelled
      as its kind is. It is a type of its own and is not a document: no change can be asked
      of it.
    - (c) *The check.* One check walks a stored state and hands back either a document or every
      broken state in it, each by its fixed name with the things it names (4.13). Only a
      stored state that passes becomes a document.
    - (d) *A write* (decision 38) is put into a stored state, and the check is run before the
      result is used as a document.

    What Record may rely on: out and then in gives the same state exactly; the check names
    every broken state and misses none; every change asked of a document leaves none (Gen 3);
    and the writes a change handed back, put into the state the change began from, give
    exactly the state it ended in, and put in backwards give the first again. Document repairs
    nothing: which snapshot to try, and where to stop, are Record's (R9). Reason: the standard
    asks that a checked value have its own type (its section 4), and a stored state is that
    type's unchecked twin, so the check is not a check "for something the type already rules
    out". The case writer builds its broken fixtures this way. Cost: the check walks the whole
    document, so an undo put in as writes costs one walk; a check of only what the writes
    touched can be added later with nothing saved changed. Other choice: Record builds a
    document only by working changes again. Cost: no snapshot can be opened (R8), and nothing
    can be said about a damaged file but that it would not open.
40. **New: a formula's answers are kept while one is being worked (C4).** When an answer is
    asked for, each value the working meets is worked once, and its answer or its refusal is
    kept until that one asking ends. Nothing is kept after it. An answer hands back the losses
    of its own formula's roundings only; the losses of a value it names belong to that value's
    answer. Reason: without this, 100 values that each add the one before to itself take 2^99
    - 1 additions, and the program does not come back; with it they take 99. Cost: none known;
    what is kept is never stored, so C4 holds. Other choice: answers kept between askings.
    Cost: a cache in Document, with a rule for when each answer is stale, which decision 10
    keeps out of the part.
41. **New: two causes of rounding for Numbers' list (N3, ruled).** N3 rules that a rounding's
    cause is one of a fixed list kept in Numbers, and Numbers decision 5, ruled, that a later
    part adds its own in its brief. Document adds two: `formula`, a rounding that a formula's
    own instruction orders, and `shown`, a rounding made to show a value, whose result is
    never stored. Neither overlaps `typed`, `scale`, `parent_grid` or `working_limit`: none of
    those four arises in Document. Cost: Numbers, built at step 1, is changed at step 2, and
    two names are published. Other choice: one cause, `value`, for both. Cost: a list of
    losses cannot tell a loss that changed an answer from one made only to show it.
42. **New: four closed lists that are saved, each a default he can let stand.** Each can be
    widened by a later ruling without stranding a document. (a) The formats and their ranges:
    5 for a run and 8 for a paragraph (Fmt 1). (b) The kinds of relation: caption of, heads,
    cites (Rel 1). (c) A cell's roles: data, row header, column header (Tbl 2). (d) The
    operations of a formula: the 18 rows of Val 10. Other choice for each: a shorter list at
    step 2. Cost: the first part that needs a missing member widens it. With decision 16's
    two lists of roles, the kinds of object (4.4), the kinds of piece (32) and the kinds of
    text pointer (Txt 8), these are all the closed lists the part saves.

## 2. Where this brief leans on other briefs

**Every decision of the Numbers brief was ruled on 2026-12-10,** and the rulings are in the
guide's G1 and N1 to N8. So nothing in this table can still go the other way; it says only
what here rests on which ruled rule.

| Ruled rule | What here rests on it |
|---|---|
| N1: a length runs from -(2^53 - 1) to 2^53 - 1 | Offsets, sizes, crops; an identity's top |
| N3: nearest sends a half away from zero | Decision 4: quarter turns in place do not drift |
| N3: a fixed list of causes, kept in Numbers | Decision 41 adds `formula` and `shown` |
| N4: a ratio's sign always changes | Six 3 changes the sign of both ratios |
| N5: an angle runs from -180 to below +180 | The half turn Six 3 adds has one spelling |
| N5: a skew lies strictly between -90 and +90 | Six 2 |
| N6: a flip is a scale ratio with a negative top | Decision 6 |
| N7: one child grid of 1,000; its own type | Decision 36; Six 5, Six 6 |
| N8: a decimal of 18 digits and 0 to 18 places | A decimal value; the power of ten beside it |

Nothing here rests on N7's rules for a walk through levels, or on G1's rounding from a
double: Document walks no levels and takes no double.

**Numbers' statements cited here, each in a line,** so that this text can be built from alone.

- *Len 8:* a distance measured from an origin is rounded first, and the origin added after.
- *Ang 4:* adding two angles is exact and comes back into range by whole turns.
- *Ang 7:* a flip is a change of a scale ratio's sign; zero has no sign.
- *Rat 7:* a decimal becomes a ratio exactly: 1.20 is 6/5.
- *Dec 1:* a decimal's digits run to 18 nines either side of zero and its places from 0 to 18;
  outside either is `decimal_range`.
- *Dec 3:* adding and subtracting decimals is exact and carries the larger count of places.
- *Dec 4:* multiplying is exact and carries the sum of the places, or takes a count of places
  and a direction and is a named rounding of the exact product.
- *Dec 5:* to more places is exact; to fewer is a named rounding.
- *Dec 6:* dividing takes a count of places and a direction and is a named rounding; a zero
  divisor is `divide_by_zero`.
- Numbers' refusal names used here: `length_range`, `child_step_range`, `ratio_range`,
  `decimal_range`, `divide_by_zero`.

**Two things Numbers leaves to Document.**

- *A ratio into a decimal.* Nothing in Numbers does it. Val 10 builds that move from Dec 1 and
  Dec 6, so no rounding is written in Document. If the plan for Numbers adds the operation,
  Val 10 uses it.
- *Whole-number values.* A value that is a whole number runs from -(2^63 - 1) to 2^63 - 1,
  wider than a length. Its adding and multiplying round nothing, and each result is checked
  against that range itself, not against the machine's: -(2^63 - 1) minus 1 fits the
  machine's 64 bits and is refused (`value_range`; H5, H7).

**Where this brief meets the Record brief and the door brief.** Each is a first draft, written
beside this one, and none is ruled. The three differ in three places, and he rules them
together. Only the first is Document's to recommend.

1. *What a change hands back.* Decision 38 here, with the Record brief's decision 1. This
   draft now recommends what Record recommends: writes, not a reverse change. The door brief
   leans on draft 2's reverse change (its Chg 2 and Und 1) and would follow.
2. *Whether a grouped edit is one record, or several under a mark.* The Record brief's
   decision 2 against the lead's gap 4. Document is the same under either. A grouped edit is
   several changes, each asked of the document the one before left, and Document hands back
   the writes of each. If one is refused, the caller goes back to the document as it was
   before the first, so Document must let a caller keep an earlier document cheaply (Gen 13).
   Under "one record" the caller joins the lists of writes; under "several", it keeps them
   apart. Nothing in this brief changes.
3. *Whether another program may add records directly.* The Record brief's decision 20 says
   yes; the door brief's decision 13 says the command-line tool is the one way in. For
   Document the difference is who may hand it a write. Under "yes", a write may come from a
   program that never asked Document for a change, so putting a write in must check that it
   fits, and the check of decision 39 is the only guard against a broken result; both are
   built at step 2 either way, because a damaged file needs them too (R9). Under "the tool
   only", every write Record holds came from a change Document did, and the check is run on
   opening to catch damage and nothing else. Document's operations are the same; what
   changes is how much rests on them.

The Record brief lists six needs of Document. This draft meets them: one spelling of a stored
document as things, with the project as entry 0 (Gen 12); the writes of each change and what
it read (Gen 4); a way to put a write in or take it out again that checks only fit (Gen 5);
one check that names every broken state (4.13); a counter that is not a written value (Idn
1); and the grounds for the table of every kind of thing that the planner writes for E1 (Gen
12).

## 3. What the part holds, and what it does not

**Holds** (section 9; section 7; C1 to C4): the project and its facts (D12); dockets, pages and
parent pages; objects with their six, order and nesting; texts with paragraphs, styles, format
marks and roles; text pointers; relations, anchors and descriptions; tables; assets, sources,
placements, crops and notes; extension data; values and formulas; the reading order; the
counter; the stored state and the check that turns one into a document; and three lists of
fixed names: refusals of changes, which are the part's one error type (H7), broken states, and
refused answers (decision 35). **Uses** Numbers only, and no outside code (H8, H14). It
computes in whole numbers only (F1, H3).

**Each change is Document's own.** A change takes a document and gives back the changed
document with its writes, or a refusal. The door (step 4) only carries changes, groups them
and runs them in trial (G2, R7).

**There is a second way in, for Record.** A stored state is taken whole, writes are put into
it, and one check turns it into a document or names what is broken (decisions 38 and 39).

**Questions are Document's too.** Some answers are worked out when asked and never stored: a
formula's answer (Val 5), what a pointer shows (Val 13), a format's answer at a place (Fmt 4), a
page's number (Val 9), the notes whose target is gone (Fig 7), the references that cite nothing
(Rel 5), and the broken states (4.13). A question changes nothing and hands back no record.

**What a record will need to name (R2).** Document writes no record; Record is step 3. For
every change it hands back its writes and what it read (Gen 4), so Record never has to look
inside a change, or work one again, to learn what it did.

**Not in this part, and why:**

- Records, the journal, seals, the save file, snapshots, bursts, and the bytes of an asset:
  Record (R1 to R12). Whether a late undo is offered is Record's (R4; decision 26). Repairing a
  damaged document is Record's too (R9); Document only names what is broken.
- Matrices, combining the levels of nesting, outer boxes, baking, and any turn that is not
  stored as it stands: shape work (T5, T7). Document never knows where a turned thing's edges
  are, nor what an arc piece or a spline looks like.
- Which lines, rows, footnotes and inline objects land in which frame, where facing pages sit,
  and the round that follows a shown number: placement work and the text engine (S6, section
  9). None of it is stored (decision 10).
- The selection, the camera, snapping, guides, a drag before release, quick answers, and how a
  number is written out in characters: the window (T4, P3). Fingerprints and hashing: outside
  code, by ruling (H14).
- Grouped edits and trial runs: the door. Importing and exporting: outside items (section 13).
- Moving an object between the two grids: placement work, with a named rounding (decision 36).

## 4. The behaviour

Statements are numbered so a case can cite them, and draft 1's numbers are kept. Names of types
and changes are the planner's; a new term goes into guide section 2 first (H10).

### 4.1 Every change

- **Gen 1.** A change is checked whole before anything is altered. A refused change leaves the
  document exactly as it was, the counter too (R10; F, L41).
- **Gen 2.** A change has three outcomes. *Done.* *Nothing to do*, when every stored value
  would stay as it is: setting a six to the six it has, moving a thing to the place it stands
  at, deleting or marking an empty range. That hands back nothing to record and moves no
  counter (H, P8-199). Or a *refusal*: a returned value with a short fixed name, which also
  names one thing (decision 35; R10, standard section 6). The checks that refuse come first: a
  change that would do nothing but names a missing thing is refused.
- **Gen 3.** After a change that is done, none of the broken states of 4.13 holds (R9, X8).
- **Gen 4.** A change that is done hands back two things (R2, T6; decision 38).
  - *Its writes,* in the order made. A write has one of four shapes:
    1. a thing made: the thing whole, with its identity, kind, own values and lists (Gen 12);
    2. a thing removed: the thing whole, as it was;
    3. own values changed: the thing's identity, its earlier own values and its new ones;
    4. a run of a list changed: the thing's identity, which of its lists, the place, the
       earlier items there and the new ones; either may be none.

    A change that does several things hands back a write for each. Deleting an object on a
    page is a run of the page's list with one item out, the object removed, and a write for
    each thing that went with it. Typing "c" at place 2 is a run of the paragraph's items: at
    place 2, earlier none, new "c" with its marks. The identities a change made and removed
    are those of its writes of the first two shapes.
  - *What it read.* Each thing, other than those it wrote, whose stored values went into a
    value the change stored. A copy reads the object copied and all it holds. A check that a
    thing exists, that a name is free or that a thing is in use reads nothing: giving a frame
    the anchor "fig1" is one write of the frame's own values and read nothing.
- **Gen 5.** A write is put into a stored state forwards or backwards (decision 38).
  Backwards, a thing made is removed, a thing removed is made, and the earlier and the new
  change places. A write **fits** when what it says was there is there: for a thing made, no
  thing has that identity; for a thing removed, the thing is there and equal to the write in
  every value and list; for own values, the thing has exactly the earlier ones; for a run,
  the list holds exactly the earlier items at that place. A write that does not fit is refused
  (`does_not_fit`). Nothing else is checked when a write is put in: not a name, not a loop,
  not a limit; the check of 4.13 does that after. The writes a change handed back, put in
  forwards and in order to the state the change began from, give exactly the state it ended
  in. Put in backwards and in reverse order to that state, they give the first again: every
  number, every list, every identity. Only the counter stays where it was (R3, T6, X10).
- **Gen 6.** Equal documents are stored the same way (G1, H4). Every order is a stored list and
  every other collection is kept in order of identity (Gen 10). Marks are spelled item by
  item, which has one form only (Gen 12, Fmt 3), and a six has one spelling (Six 3). Absence
  has one spelling too: a description, a title, an author or a view never given is the empty
  text; a decimal with no power of ten has the power
  0; a docket whose pages do not face stores no side (Str 2); an anchor, a unit of measure, an
  uncertainty and a count of significant figures are each there or not there. Two documents
  are compared by their stored whole numbers and text, never by a double.
- **Gen 7.** No change takes or hands back a double, and no change rounds. Two questions round,
  each by a named rounding of Numbers: a formula's answer (Val 6) and what a pointer shows (Val
  13) (F1, H3, N3).
- **Gen 8.** A thing is always named by its identity. A place in an order only says where a
  thing goes. Places are counted from 0. In an order of n, a place to put a thing at runs from
  0 to n, and n puts it last; a place that names a member runs from 0 to n - 1. So a new page
  may go at place 0, 1 or 2 of a run of 2, and place 3 is refused (F, L42). A move within an
  order names the place the thing ends at, counted with the thing taken out, so it runs from
  0 to n - 1: in A, B, C, moving A to place 1 gives B, A, C, to place 2 gives B, C, A, and to
  place 0 is nothing to do. That holds for a docket, a page, an object, a paragraph, a frame
  in a list and an entry in a reading order.
- **Gen 9.** Where a change is wrong in more than one way, the refusal named is the one highest
  in the table of 4.14 (decision 35). Giving an object to a holder that does not exist, at
  place 9, is `no_such_thing`, not `place_out_of_range`.
- **Gen 10.** These are orders, each set by a caller: a project's dockets; a docket's run of
  pages; a docket's reading order; the objects a page, a group, an equation or a child page
  holds, from back to front; a text's paragraphs; the frames in the list of a text or a table;
  a table's rows, and its columns. Every other collection is a set, kept in order of identity:
  a docket's parent pages, texts, tables and footnotes; a table's cells; styles; values;
  assets; sources; relations; a placement's notes; a page's hidden list. A curve's pieces and
  a source's part names are each one value, set whole, in the order given. A thing's
  extension data is kept in the order of its labels: by the package's name and then by the
  data's name, each compared scalar value by scalar value, the shorter first when one name
  begins the other.
- **Gen 11.** No change takes an identity from its caller (F, P8-195). A write that makes a
  thing carries one, and putting it in raises the counter to that identity if the counter is
  lower. Nothing lowers the counter, and it is in no write. Document keeps no history, so it
  cannot tell whether an identity that a write brings once named another thing; that no
  identity names two things over a project's life is Record's to prove, from the journal
  (step 3).
- **Gen 12.** The one spelling of a stored state (decision 39; E1). The project's own entry is
  named 0. It holds the three facts, the counter and the project's extension data as its own
  values, and one list, the order of its dockets. Every other thing is spelled as its
  identity, its kind, its own values and its lists, and the things follow entry 0 in order of
  identity.
  - *Lists* are the orders of Gen 10, each on the thing that keeps it, and a paragraph's
    items. A list holds identities, but for a paragraph's: there an item is a character, or
    a text pointer's identity, written together with the marks that lie on it (Fmt 3).
  - *Own values* are everything else a thing stores: its fields; what it belongs to, where
    no list holds it (a parent page, a text, a table and a footnote name their docket, a cell
    its row and its column, a note its placement); and a hidden list, a curve, part names and
    extension data, each as one value.
  - *One fact has one home* (E1). Where a list holds a thing, the thing does not also name its
    holder. A frame does not store what it shows: the list it is in says so. A text pointer's
    own values say what it holds or shows.

  The planner writes, from the statements of this section, the full table of every kind with
  its own values and its lists in order; Record's published description of the save is made
  from it (E1), and the owner sees it before the build.
- **Gen 13.** A caller may keep the document from before a change beside the changed one, and
  the cost of keeping it may not grow with what the change left alone. A trial run and a
  grouped edit each keep one (the door, step 4), and a paragraph may hold 1,000,000 items. How
  that is done is the planner's.

### 4.2 Identity (decisions 1, 2, 26 and 27)

- **Idn 1.** The counter starts so that the first identity is 1. Each thing made takes the next
  whole number. At 9,007,199,254,740,991 the next making is refused; nothing wraps (H7; E,
  L36). The counter is kept in the project's own entry and is in no write (Gen 11).
- **Idn 2.** Things with an identity: a docket, a page, an object of any kind, a linked text, a
  paragraph, a text pointer, a table, a row, a column, a cell, a footnote, a note, a style, an
  asset, a source, a value and a relation. One counter serves them all, so no two things of
  any kind share one (F, P8-438). The project is named by 0, which the counter never hands
  out; it may be named in a write and may carry extension data, and nothing else may be
  asked of 0 as a thing. Without an identity: a cell's text and a footnote's text, which are
  the cell's and the footnote's own lists of paragraphs; a format mark; a piece of a curve;
  a piece of extension data, named by its label.
- **Idn 3.** An identity is never handed out twice by the counter: not after a delete, an undo
  or a redo (R4, X8).
- **Idn 4.** A thing keeps its identity through a move, a change of holder or of page, a change
  of order, a rename, a change of style or role, grouping and dissolving, and a source's
  replacement.
- **Idn 5.** A copy is of one object and all it holds, at any depth (decision 27). The caller
  names the object, the new holder, which is a page, a group, an equation or a child page, and
  the place in its order. Each copied thing has every stored field of the thing it was copied
  from, byte for byte, but these (D8; G, L48): it has a new identity; it has no anchor; a
  copied frame shows nothing and is in no list; and the copy is in no reading order and no
  hidden list. So a copied placement shows the same source and has copies of its notes, and
  extension data is carried untouched. No relation is copied (decision 27). A holder on the
  other grid is refused (Six 6). To copy an object into a line, it is copied and then given
  to the place (Obj 4).
- **Idn 6.** An undo puts a thing back under the identity it had, as a write of a thing made
  (Gen 5), and it fits only when that identity is not in use. The thing returns to its old
  place in every list it was in, with what it held, its relations and its entries, because
  each of those was a write of the delete and each is put back (F, P8-277).
- **Idn 7.** Naming an identity that is not in use is one refusal, and naming one that belongs
  to another kind of thing is another.
- **Idn 8.** A change that makes several things takes their identities in a fixed order, so two
  builds agree: a holder before what it holds, each order from its first place, and the
  members of a set in the order of the identities of the things they are made from. Making a
  project: the master docket, then the base style. A new text, then its paragraph. A new
  table, then its columns, then its rows, then cell by cell along each row in turn, each cell
  before its paragraph: a table of 2 by 2 made when the counter stands at 20 is [21], its
  columns [22] and [23], its rows [24] and [25], and its first cell [26] with paragraph [27].
  A new row or column, then its cells in order, each before its paragraph. A footnote's
  pointer, then the footnote, then its paragraph. A reference's pointer, then its relation.
  A copy: the object, then what it holds in that same fixed order, a placement's notes in the
  order of the identities of the notes they copy.

### 4.3 The project, dockets and pages (D1, D2, D4, D5, D12)

- **Str 1.** Making a project takes from its caller a title, an author and a language; the
  master docket's name, facing and first page number; and the base style's name and every one
  of its formats (decision 31). A title and an author are plain text (Obj 12); the language is
  a tag as in Fmt 1. The new project holds one docket, the master docket, with no pages, and
  one style, the base style. The master docket is never deleted (decision 8).
- **Str 2.** A docket has a name, unique among dockets; its run of pages, in order; its parent
  pages; its linked texts, tables and footnotes; its reading order; its facing, one of three:
  single pages, facing pages with the first on the right, or facing pages with the first on
  the left; and its first page number, from 1 to 999,999. A new docket goes at a stated place
  among the project's dockets. A docket is deleted only when it holds no page, parent page,
  text or table.
- **Str 3.** A page belongs to exactly one docket: in its run, once, or among its parent pages.
  It has a width and a height, each a length above zero, and its objects in order (Obj 2). No
  change moves a page to another docket, or between the run and the parent pages (section 8).
- **Str 4.** A page of either sort may point to one parent page, of its own docket or of the
  master docket; the last five words stand only under decision 8(b). A page that would reach
  itself by following these pointers is refused, for loops of one, two or more pages (D5). A
  pointer to a page of a run is refused as a thing of the wrong sort. A parent page is not
  deleted while a page points to it.
- **Str 5.** A page of either sort stores a hidden list: objects it does not show, each held,
  at any depth, by a parent page that the page reaches by these pointers (decision 9c). An
  entry for any other object is refused. An entry goes, as a write of the page's own values,
  only when a change leaves it untrue: the object is deleted, or after the change no parent
  page the page reaches holds it. Worked: page 3 points to P, P points to Q, and page 3 hides
  a logo of Q. Pointing P away from Q removes the entry, and an undo restores it. Pointing
  page 3 straight at Q leaves the entry, since page 3 still reaches Q. Grouping the logo with
  a rule on Q leaves it too. A parent page's own hidden list holds for every page that reaches
  that object through it: if P hides the logo, no page that points to P shows it.
- **Str 6.** Deleting a page deletes its objects (Obj 11), with a write for each thing removed.
  Each of its frames first leaves the list of the text or table it showed; no text, table or
  footnote is deleted (decision 13).
- **Str 7.** Moving a page within its run changes that order and nothing else: no list of
  frames, no reading order (E, L37).
- **Str 8.** A docket's reading order lists each thing at most once (decisions 18 and 34). It
  may list a linked text or a table of the docket, and an object held, at any depth, by a page
  of the docket's run. Refused: a thing of another docket; a frame; an inline object, or an
  object held by one; an object on a parent page; a thing that is listed already; an object
  when a thing that holds it, or a thing it holds, is listed. Listing, moving an entry and
  taking one off are changes of their own; a thing just made is not listed (decision 18). An
  entry goes, as a write of the list, when its thing is deleted, and when a change of holder
  puts the thing where it could not have been listed. That is judged for the thing given and
  for everything it holds, at any depth: a group given to a parent page takes the entries of
  its members with it. A linked text may be listed whatever frames show it, a running head's
  among them (decision 34).
- **Str 9.** A linked text or a table is deleted only when no frame shows it. Deleting it
  removes its paragraphs with all that their items hold (Txt 8), its rows and columns, the
  relations that end in it and its entry in the reading order, each as a write.

### 4.4 Objects (D1, D4, D6, D7, D8, D10)

| Kind | Stores, beside its six | Holds or shows |
|---|---|---|
| Frame | A size | Shows one linked text or one table, or nothing |
| Placement | Its source and a crop | Holds its notes |
| Rectangle | A size and a corner radius | Nothing |
| Ellipse | A size | Nothing |
| Curve | A start point, its pieces, and open or closed | Nothing |
| Group | Nothing | Holds one or more objects, in order |
| Equation | Its source and the name of its notation | Holds its rendition: objects, in order |
| Child page | A size and its grid | Holds objects, in order |

- **Obj 1.** An object has exactly one holder: a page of a run, a parent page, a group, an
  equation, a child page, or a text pointer (an inline object, D6).
- **Obj 2.** A page, a group, an equation and a child page each keep one order of the objects
  they hold, from back to front. Each object is in its holder's order exactly once (G, L44). A
  text pointer holds exactly one object.
- **Obj 3.** No change is refused because an object lies off its page, across the fold, or is
  larger than the page. No change moves, cuts or shrinks one for that reason, and shrinking a
  page under an object changes only the page (D4; E, L39).
- **Obj 4.** Giving an object to another holder keeps its identity and all it holds, takes the
  place in the new order and the offsets the caller states, and changes no other number of it.
  Given to a place in a text, a text pointer is made there to hold it. Given away from a line,
  its pointer is removed in the same change. Its entries in lists follow Str 5 and Str 8, and
  no relation changes (Rel 2). Refused: a holder that the object itself holds, at any depth,
  or any other loop of Txt 9; a holder on the other grid (Six 6); and the object, or anything
  it holds at any depth, being a frame that would leave the docket of what it shows (Txt 7).
- **Obj 5.** Extension data is 0 to 64 pieces on the project or on any thing with an identity,
  a cell among them. Each piece has a
  label and bytes. The label is two names, the package's and the one the package gives that
  kind of data (25G); no two pieces on one thing have the same label. The bytes number 0 to
  16,777,216. No change reads the bytes, alters them unasked, or checks them against the label
  (D8, F6, O4).
- **Obj 6.** Any thing with an identity may carry one anchor, a name unique among the
  project's anchors, and has a description, which is plain text and is empty until given
  (D10). A name is 1 to 200 Unicode scalar values (decision 37). Refused anywhere in a name:
  the control characters U+0000 to U+001F and U+007F to U+009F, and U+2028 and U+2029. Refused
  as its first or its last character: U+0020, U+00A0, U+1680, U+2000 to U+200A, U+202F, U+205F
  and U+3000. Those 17, with the 8 refused anywhere that Unicode also counts as white space,
  are its 25 white-space characters. A name is never trimmed or altered. Two names are the
  same when their scalar values are the same, one for one.
- **Obj 7.** A curve stores a start point, one or more pieces in order, and whether it is
  closed (decision 32). Each piece runs from the end of the piece before, or from the start
  point, to its own end point, and stores, by its kind:
  - *straight:* its end point;
  - *quadratic:* one control point and its end point;
  - *cubic:* two control points and its end point;
  - *arc of an ellipse:* two radii, each a length above zero; a turn, which is an angle; which
    of the two arcs, the smaller or the larger; which way round, the way a positive angle
    turns or against it; and its end point;
  - *spline:* a degree from 1 to 9; its control points after the start, the last being its end
    point; a weight for its start and for each control point; and its knots.

  A spline has at least as many control points, the start among them, as its degree plus 1. A
  weight is a ratio above zero. Knots are ratios that never go down, and there are as many as
  the control points, the start among them, plus the degree plus 1. A point is two lengths in
  the object's own space, and either may be below zero. A curve's points, the start and every
  control and end point, number 2 to 65,536. A change sets a curve whole. No change of
  Document turns one kind of piece into another, moves a point it was not asked to move, or
  works out where the curve runs (D7; G, L47). Baking arrives as a change that carries the
  earlier curve (T5, T6).
- **Obj 8.** A corner radius is a length, stored as asked from zero up, even when larger than
  the box allows; what is drawn is shape work's (G, P8-89). One below zero is refused.
- **Obj 9.** A size is two lengths, each above zero. An ellipse is the one that touches all
  four sides of its size's box, and a circle is an ellipse whose two lengths are equal. An arc
  is a curve of one arc piece (Obj 7), and has no kind of its own (decision 32).
- **Obj 10.** An equation stores its source, a text of 0 to 65,536 Unicode scalar values of any
  sort, and the name of its notation, a name by Obj 6. No change reads either, or alters one
  unasked (25E, F6). It holds zero or more objects in order, which are its rendition; with
  none, it has not been rendered yet. It stores no size.
- **Obj 11.** Deleting an object deletes all it holds, at any depth, with a write for each.
  With the object, and with each thing it holds, go: its text pointer, if it sat in a line;
  a frame's place in the list of what it showed; a placement's notes; every relation that
  ends at a thing removed; and every entry that names a thing removed, in a reading order or
  a hidden list. No text, table, source or asset is deleted with an object (decision 12).
- **Obj 12.** Plain text is text that is not in a paragraph: a description, a note's text, a
  text value, a title, an author. It is 0 to 4,000 Unicode scalar values. Refused in it:
  U+0000 to U+001F except the tab U+0009 and the line feed U+000A, and U+007F to U+009F.
  U+2028 and U+2029 are allowed in it. A label that may be empty, an asset's name or a
  source's view, is 0 to 200 scalar values, none of them one a name refuses anywhere (Obj 6);
  when it is not empty, its first and last characters follow a name's rule too.

### 4.5 The six (T1 to T3, N4 to N6; decisions 3 to 6 and 36)

- **Six 1.** An object stores two offsets, two scale ratios, an angle and a skew, with the
  meaning of decision 3, and nothing worked out from them: no matrix, no outer box, no place
  on the page (T1, T2, T7; H, L52).
- **Six 2.** Offsets may be below zero. A scale ratio of zero is refused. The angle and the
  skew keep the ranges Numbers gives them.
- **Six 3.** The second ratio is stored above zero. A six made with it below zero is stored
  with both ratios' signs changed and a half turn added, the angle coming back into range
  (Numbers Ang 4); the offsets and the skew stay. Scales -2/1 and -3/1 at 90 degrees are
  stored as 2/1 and 3/1 at -90 degrees. Document has no mirror change: a caller mirrors an
  object in its own space by setting its six with the sign of one ratio changed. Scales 3/2
  and 2/1 at 30 degrees, mirrored top to bottom, are stored as -3/2 and 2/1 at -150 degrees;
  mirrored again, as 3/2 and 2/1 at 30 degrees, the first six (G1, X10). A mirror in the
  holder's space also changes the offsets, the angle and the skew, and is the window's to work
  out.
- **Six 4.** A change sets the six whole. Setting them changes no other stored number of the
  object, of what it holds, or of its holder (T2, T3).
- **Six 5.** Inside a child page on the child grid, offsets, sizes, points and radii are counts
  of child steps; elsewhere they are lengths. Nothing mixes the two (N7, ruled).
- **Six 6.** Which grid (decision 36). An object's offsets, size, points and radius are on the
  grid of the nearest page or child page above it; a group and an equation have no grid of
  their own. A child page's size is on its own grid and its six are on its holder's. A crop
  and a note's target are in units always. So a child page of 112 by 52 points on the child
  grid stores a size of 5,689,600,000 by 2,641,600,000 child steps, and a frame 100 mm wide
  inside it stores a width of 14,400,000,000 child steps. An object held by a text pointer,
  in a linked text, a cell or a footnote, has no page above it: its numbers, and those of
  what it holds down to the next child page, are lengths in units, and its two offsets are
  measured from the point where its pointer falls in the line, the first axis along the line
  and the second down. Refused, all under one name: a number given on the wrong grid, when an
  object is made, when a six, a size or a curve is set, or as a new group's offsets; and a
  give or a copy to a holder on the other grid, a line counting as the unit grid. Document
  never works out a number on one grid from a number on the other.

### 4.6 Groups and child pages (T3, D3, N7)

- **Grp 1.** A group is made from one or more objects that share a holder, none named twice.
  Members keep their
  identities and their order among themselves. The group stands where its front member stood
  among the objects that are not members: A, B, C, D with A and C grouped is B, G, D. The
  caller states the group's offsets; each member's offsets are reduced by exactly those; the
  group's ratios are 1/1 and its angle and skew zero. A result out of range is a Numbers
  refusal, passed on (Gen 1). No relation of a member changes; its entries in lists follow Str
  5 and Str 8.
- **Grp 2.** Dissolving a group whose ratios are 1/1 and whose angle and skew are zero adds its
  offsets back to each member and puts the members, in their order, where the group stood. The
  group's identity is removed, with its anchor, description, extension data, relations and
  entries, each as a write. Each member then has its first six exactly. It has its first place
  too only if the members stood together before: B, G, D dissolved is B, A, C, D, where A
  began behind B. Undoing the grouping is another matter: its writes put in backwards give A,
  B, C, D (Gen 5, X10; H, L51). A group held by a text pointer is dissolved only when it has
  one member, since a text pointer holds exactly one object; with more it is refused, and the
  author gives the group to a page first.
- **Grp 3.** Dissolving any other group is baking (T5): the change carries each member's new
  six, which shape work supplies from step 7. Document stores them and does not work them
  out. An equation is not dissolved at step 2.
- **Grp 4.** A group holds at least one member. Deleting its last member, or giving it away, is
  refused.
- **Grp 5.** Groups, equations and child pages nest to any depth (D3). No thing holds itself,
  at any distance. No walk through nesting, parents, bases, formulas or what a thing contains
  (Txt 9) uses the machine's own stack, so depth alone cannot crash the program (H7).
- **Grp 6.** A child page has a size and one of two grids, the unit grid or the child grid,
  fixed when it is made. It holds zero or more objects as a page does (Six 6).

### 4.7 Text (D1, D6, D9, S1, S5; decisions 13 to 15 and 33)

- **Txt 1.** There are three kinds of text: a docket's linked text, a table cell's and a
  footnote's. All have one stored form: one or more paragraphs in order. A text is made with
  one empty paragraph, in the style its maker states; a linked text's maker states its role
  too, and a cell's and a footnote's start as body. A paragraph may be put in at a place,
  empty, with the role and the style its caller states; moved within its text, which keeps
  its identity; and deleted. Deleting a text's last paragraph is refused.
- **Txt 2.** A paragraph's content is 0 to 1,000,000 items. An item is one Unicode scalar value
  or one text pointer. Refused as characters: U+0000 to U+001F except the tab, U+007F to
  U+009F, and U+2029. A line feed is never stored; the caller splits the paragraph (I,
  P8-190). U+2028 is taken, as a break inside a paragraph.
- **Txt 3.** A place in a paragraph of n items is a count from 0 to n. It is the point just
  before the item of that number, items being numbered from 0, and place n is the end. "The
  item before place p" is item p - 1. A letter followed by a combining accent is two items. A
  range is two places of one paragraph, the second not below the first, and holds the items
  between them. A range from 2 to 2 is empty, and a change to an empty range is nothing to do
  (Gen 2).
- **Txt 4.** Two changes put characters in, and the caller picks one (decision 15). *Typing*
  takes plain characters and a place. Each new item takes every mark of the item before the
  place; at place 0, of the item after; in an empty paragraph, none. With "ab" in bold, a "c"
  typed at place 0, 1 or 2 is bold. With "a" plain and "b" bold, a "c" typed at place 1 is
  plain. *Putting in marked text* takes characters with marks of their own, and the new items
  have exactly those: an unmarked "c" put in at place 1 of bold "ab" is not bold, and the bold
  mark becomes two. Either way every later place moves up by the count put in. Neither change
  carries a text pointer, and the question that reads a range as marked text leaves its
  pointers out (decision 27).
- **Txt 5.** Deleting a range removes its items. A mark inside it goes; a mark reaching in from
  one side is cut back; a mark reaching past both ends stays one mark, shorter by the count
  removed; a mark after it moves down; two marks of one kind and one value that now touch
  become one. Each text pointer in the range goes as Txt 8 says. All of it is in the change's
  writes, and an undo restores it (I, P8-269).
- **Txt 6.** *Splitting* a paragraph at a place gives two. The first keeps the identity, the
  items before the place and every relation that ends at the paragraph. The second gets a new
  identity, the items after, and the same role, style and stated formats. A mark across the
  cut becomes two; a text pointer stays with its item (I, P8-272). *Joining* a paragraph to
  the one before it in its text is a change of its own. The first keeps its identity, role,
  style and stated formats, and gains the second's items and marks, moved up. The second's
  identity is removed, with its anchor, description, extension data and every relation that
  ends at it, each as a write: a caption joined onto a heading leaves a heading, and its
  *caption of* relation is removed. An undo of a split or of a join puts back what was there.
- **Txt 7.** A linked text lists its frames in order. A frame is in at most one such list, a
  text's or a table's, once. Every frame in a list belongs to that text's docket: it is held,
  at any depth, by a page or a parent page of the docket, or by a text pointer in one of the
  docket's texts, whether a linked text, a cell's or a footnote's (decision 33). A frame joins
  a list at a stated place, may be moved within it, and leaves it; deleting a frame closes the
  list round it (E, L37). A text may have no frame (decision 13). A frame on a parent page is
  in its list once (decision 9d). The list is the one home of what a frame shows: a frame
  stores nothing for it (Gen 12).

| Txt 8: a text pointer for | Holds, and is made with | When its item is deleted |
|---|---|---|
| An inline object | The object; it is its holder (Obj 4) | The object is deleted with it |
| A footnote | The footnote, made with it and one empty paragraph | The footnote goes with it |
| A value to show | A value, or "this page's number"; a way to show | Only the pointer goes |
| A reference | Nothing; its *cites* relation names the thing | The relation goes with it |
| Nothing (a bare mark) | Nothing | Only the pointer goes |

- **Txt 9.** Nothing contains itself (decision 33). A text contains the objects its pointers
  hold and the texts of its footnotes. A table contains its cells' texts. An object contains
  the objects it holds. A frame contains the text or table it shows. A change after which a
  thing could reach itself by those steps, at any distance, is refused. So are refused: a
  frame in a line of the text it shows; a frame in a cell of the table it shows; a group in a
  line that holds a frame showing that line's text; and frame F2 put in a line of text B to
  show text A, when frame F1 in a line of A already shows B. A footnote inside a footnote is
  no loop and is not refused; whether it can be placed is placement work's (step 9).
- **Txt 10.** A text pointer is an item, has an identity, and may carry an anchor as any thing
  may. A change makes one at a place, with what its row of Txt 8 says, or removes one. A
  reference is made citing one thing. Edits before a pointer move it as they move any item,
  and a mark covers it as it covers a character.

### 4.8 Styles, format marks and roles (D9, D13; decisions 16 and 17)

- **Fmt 1.** Formats are a closed list, in this order. For a run: font family (a name by Obj
  6); size (a length above zero); weight (1 to 1,000); slant (upright or slanted); language (a
  tag of 0 to 35 characters, each an ASCII letter, a digit or a hyphen, checked against no
  list of languages). For a paragraph: alignment (start, end, centre, justified); leading (a
  length above zero); start, end and first-line indent (lengths; only the first-line indent
  may be below zero); space before and after (lengths, not below zero); hyphenation (on or
  off). A value outside these is refused. These lengths are in units wherever the text is
  shown. Step 8 may add to the list (S1); a text's colour waits for paint (section 8).
- **Fmt 2.** A style has a name, unique among styles, the formats it states, of either sort,
  and its basis. Every style but the base style has exactly one basis, stated when it is made.
  The base style has none and states every format. A basis that would lead back to the style
  is refused, for loops of one, two or more styles (I, L55).
- **Fmt 3.** A format mark is one statement on a range of one paragraph: a run format of Fmt 1
  with its value, or a run's style, or a run's role. That makes seven kinds of mark: the five
  run formats, the style and the role. A mark never states a paragraph format. Marks are kept
  in one normal form: no empty range, none past the paragraph's end, no two marks of one kind
  overlapping, two marks of one kind and one value that touch joined into one, and all in a
  fixed order, by kind in the order just given and then by start. So one look has one form
  wherever marks are handed out by range (G1; I, L54). In a stored state and in a write the
  same marks are spelled item by item, each item with the statements that lie on it, at most
  one of each kind (Gen 12); that spelling has no second form to fall into. A mark for a run's
  style may not name the base style, and one that does is refused: the base style is asked
  last for every item in any case, and asked here it would hide the paragraph's own style.
- **Fmt 4.** The answer for a run format at an item is the first statement found in this order
  (decision 17): a mark of that format on the item; the style a mark gives the item, then
  that style's bases, stopping short of the base style; the paragraph's own statement; the
  paragraph's style, then its bases, through the base style. The answer for a paragraph format
  is the first found in the last two of those. In a paragraph with no item, a run format's
  answer also comes from the last two. Every format has an answer everywhere (X8). Worked: the
  base style states a size of 508,000 units, which is 10 points; the paragraph's style,
  Heading, states 1,219,200, which is 24 points; a run's style, Emph, states slanted and
  nothing else, and its basis is the base style. An item in that run has the size 1,219,200
  and is slanted.
- **Fmt 5.** Changing what a style states writes the style and nothing else. Text that points
  to it is not rewritten; its answers change (D13).
- **Fmt 6.** A style is not deleted while a paragraph points to it, while a run's mark points
  to it, or while it is a basis; the base style never. The older check looked at paragraphs
  and bases and missed runs (I, L55).
- **Fmt 7.** Every paragraph has exactly one role from the list of decision 16. A run's role is
  a mark. Changing a style or a format never changes a role, and the other way round (G3).
- **Fmt 8.** Setting a mark over a range gives every item in it that statement. Where a mark of
  the same kind already lies, the new one wins over its range and the old is cut back, or cut
  in two: weight 700 set over the middle of a run of weight 300 leaves 300, 700, 300. Clearing
  a kind over a range removes it there in the same way. The marks are then brought to normal
  form. A paragraph's own statement is set and cleared one format at a time.

### 4.9 Relations (D11, D15)

- **Rel 1.** A relation has an identity, a kind and two ends, each a thing named by its
  identity. The kinds are a closed list: *caption of*, from a paragraph to an object or a
  table; *heads*, from a cell to a row or a column of its own table; *cites*, from a
  reference (Txt 8) to any thing with an identity. A role and a relation say two different
  things and each has one home (E1): the role says what a text is, and the relation says
  what it belongs to. A paragraph with the role caption may have no *caption of* relation,
  and a paragraph of any role may have one; a writer of XHTML takes "this is a caption" from
  the role and "of that figure" from the relation, and a figure is whatever such a relation
  points to. A cell with a header role heads its own row or column, with nothing stored;
  *heads* is for a header that stands elsewhere.
- **Rel 2.** No change to either end alters a relation, short of deleting the end: not a move,
  a change of page or holder, a change of order, text typed in the paragraph, or a source's
  replacement (D11, D15).
- **Rel 3.** Deleting either end removes the relation, as a write; an undo restores it. A row
  or a column that is deleted takes the relations of its cells with it.
- **Rel 4.** Refused: an end that is not the kind of thing Rel 1 names for that relation,
  whatever its role; an end related to itself; a second relation of the same kind between the
  same two ends; a second *cites* from one reference.
- **Rel 5.** A reference whose relation has gone cites nothing (decision 12e). That is not a
  broken state. Which references cite nothing is worked out when asked and never stored, and
  a new *cites* relation may be made for such a reference.

### 4.10 Tables (decisions 10 and 11)

- **Tbl 1.** A table has its columns in order, each with an identity and a width, a length
  above zero, and its rows in order, each with an identity. Rows times columns is from 1 to
  65,536: 256 by 256 is taken and 257 by 256 is refused. A table is made from a count of rows,
  the width of each column, and the style of its cells' paragraphs.
- **Tbl 2.** For each row and column there is exactly one cell. It has an identity, names its
  row and its column, and holds a text (Txt 1), a cell's role (data, row header or column
  header), and how many cells it covers across and down, each at least 1. A cell that covers 1
  and 1 covers only itself and has no block. A question finds the cell of a row and a column.
- **Tbl 3.** A row or column is added at a stated place and gets a new identity, and so does
  each of its cells; a new column takes its width from the caller. No row or column is moved
  at step 2 (section 8). Each new
  cell holds one empty paragraph in the style the caller states, and has the role data. No
  other identity changes, so a cell named by its row and column before is the same cell after
  (G, L45).
- **Tbl 4.** Deleting a row or column removes its cells, their text and the relations that end
  there, each as a write. Refused: the last row or the last column; and a row or column that a block
  crosses. A block crosses a row when it holds cells of that row and of another row, and a
  column likewise. A block that lies wholly in the row goes with it: a cell covering 2 across
  and 1 down does not stop the delete of its row, and stops the delete of either column.
- **Tbl 5.** A cell may be set to cover a block only when the block lies inside the table,
  overlaps no other block, and every other cell in it holds one empty paragraph, has the role
  data and ends no relation. Setting its cover back to 1 and 1 takes the block apart.
- **Tbl 6.** A table lists its frames as a linked text does (Txt 7). Row heights, and which rows
  show in which frame, are never stored (G, L44).
- **Tbl 7.** A covered cell is not changed while it is covered. Refused: putting an item into
  its paragraph; splitting, restyling or marking that paragraph, or giving it a statement or a
  role; changing the cell's role; making a relation that ends at it.
- **Tbl 8.** A row added strictly inside a block makes the block one deeper, and the new cells
  inside it are covered; a column likewise makes it one wider (decision 11d). For a block that
  starts in the first row and covers 3 down: a row added at place 1 or 2 makes it 4 down; a
  row added at place 3 leaves it 3 down; a row added at place 0 leaves it 3 down, starting
  one row lower, with its cell.

### 4.11 Assets, sources, placements and notes (D14, D15, O6; decision 22)

- **Fig 1.** An asset has an identity, a fingerprint of 32 bytes, and a name, which is a label
  that may be empty (Obj 12). A second asset with a fingerprint already held is refused, and
  the refusal names the one held (J, P8-54). Two assets may share a name. Document is handed
  the fingerprint and checks it against no bytes (decision 22a); the bytes and their count
  are Record's (step 3). A font file is an asset too, and at step 2 nothing uses one: which
  asset serves a font family's name is settled with the pinned fonts at step 8 (section 8).
- **Fig 2.** A source has an identity; one asset; a view, a label that may be empty; a
  natural width and height in units, each above zero; pixel counts, both or neither, each from
  1 to 2,147,483,647; and its part names, 0 to 65,536 names in the order given, unique within
  the source. An asset is not deleted while a source uses it, nor a source while a placement
  shows it.
- **Fig 3.** A placement shows one source. Its own space is the source's: the origin is the
  top-left corner of the natural size, whatever the crop. Its crop is a left, a top, a width
  and a height in units. The width and height are above zero, the left and top are not below
  zero, and the far edges, left plus width and top plus height, are not past the natural size.
- **Fig 4.** Changing a crop changes the crop and nothing else, so what still shows stays where
  it was on the page. One source may have many placements; a change to one never alters
  another (D14).
- **Fig 5.** Replacing a source's asset, natural size, pixel counts and part names keeps the
  source's identity and every placement's six, relations and notes (D15). A crop that still
  lies inside the new size is kept; one that lies partly inside is cut to that part; one with
  nothing inside becomes the whole new size. For a source 21,945,600 by 14,630,400 units and a
  crop of left 7,315,200, top 0, 14,630,400 by 14,630,400: a new size of 14,630,400 by
  14,630,400 cuts the crop to 7,315,200 wide; a new width of 7,315,200 leaves nothing, so the
  crop becomes the whole new size; a size twice as large each way keeps it. The change lists
  every placement as kept, cut or reset.
- **Fig 6.** A note has an identity, a text, which is plain text, and a target: a point, or a
  box with a width and a height above zero, in the source's own space, in units; or one of the
  source's part names. It is held by its placement and deleted with it. A note is refused when
  it is made with a part name the source does not list, or with a point or a box that is not
  inside the natural size.
- **Fig 7.** After a source is replaced a note's target may be gone: a part name the source no
  longer lists, or a point or box no longer inside its natural size. The note is kept, and
  which notes are so is worked out when asked and never stored (D15). Inside counts the edges:
  a point is inside when each coordinate runs from 0 to the natural size's, both ends taken,
  and a box when its far edges are not past it.

### 4.12 Values and formulas (C1 to C4; decisions 19 to 21 and 28 to 30)

- **Val 1.** A value has an identity, a name unique among values, a type, and either data of
  that type or a formula whose answer has that type. A whole number, a ratio or a decimal may
  also carry a unit of measure, which is a name by Obj 6 and by which nothing is converted; an
  uncertainty, a decimal with its power of ten, not below zero; and a count of significant
  figures from 1 to 18 (C2). On text, a date or true or false those three are refused. Each is
  set and cleared alone, and no change to one touches another or the data (decision 19d).
- **Val 2.** The types (decision 19). A whole number is from -(2^63 - 1) to 2^63 - 1. A ratio
  is Numbers' ratio. A decimal is an N8 decimal with a power of ten from -999 to 999. Text is
  plain text. A date is a year from 1 to 9,999, a month and a day, and must be a day of the
  Gregorian calendar with its rule applied to every year: a year has a 29 February when it
  divides by 4, but a year that divides by 100 has one only when it divides by 400. So 29
  February of 1600 and of 2000 are taken, and of 1500 and of 1900 are refused. A date has no
  time of day and no zone. The sixth type is true or false. As stored, 1.20 x 10^3, 1.2 x 10^3
  and 1200 are three different values; comparing by amount is a separate, exact question (N8).
- **Val 3.** A formula is stored as an instruction: a tree of 1 to 1,000 parts. A part is an
  operation of Val 10 with its inputs, a value named by identity, or a constant of one of the
  six types. An operation's inputs are parts. Its count of places, its direction, its test
  and its power are not: each is a fixed field of the operation, set with the formula, and
  none is a part or counts toward the 1,000. So "multiply to places" over two named values is
  3 parts. A formula that only names one value has one part. Its answer is never stored and
  is never in a write (C4).
- **Val 4.** A formula is checked when it is set, by types alone. Refused: an operation whose
  inputs are not as Val 10 lists them; an answer whose type is not the value's; a fixed field
  outside its range, such as 19 places; a formula that would read its own value at any
  distance, for loops of one, two or more values; more than 1,000 parts.
- **Val 5.** An answer is worked from the stored document alone, so the same document gives the
  same answer everywhere. It is data of the value's type together with the losses of its
  roundings (Val 6), or a refused answer, which names its first cause and the value in whose
  formula it arose (Val 12, Val 14). A refused answer is not a refused change: the document is
  sound and nothing is recorded (C9).
- **Val 6.** A formula rounds only where it says. Each operation of Val 10 that takes a
  direction is a named rounding of Numbers with the cause `formula`, and the answer hands back
  the loss of each rounding its own formula orders, in the order worked (N3, C3). The losses
  of a value it names belong to that value's answer and are not handed back again (decision
  40). Every other operation is exact or refused: 1.20 times 1.2 is 1.440, and 1.20 plus 1.2
  is 2.40.
- **Val 7.** A value is not deleted, and its type is not changed, while a formula names it or a
  text pointer shows it. A change of type sets the type and the new data or formula together,
  in one change; nothing is converted. It is refused while the value carries a unit of
  measure, an uncertainty or a count of figures that the new type may not carry; the caller
  clears those first.
- **Val 8.** A text pointer that shows a value stores a way to show it (Val 13). Showing is a
  named rounding and never alters the value: 20.695475 shown to two places, nearest, is 20.70,
  and the value is still 20.695475 (Numbers card D, L32).
- **Val 9.** A page's number is its docket's first number plus its place in the run, places
  being counted from 0: with a first number of 5, the third page, at place 2, is 7. It is
  worked out when asked and never stored. A parent page has no number. A pointer for "this
  page's number" is answered for a page of a run that the asker names, since Document does not
  know where a line lands; on a parent page it is answered for each page that points there.
  The page may be of any docket, and its number is counted in its own docket's run. If the
  asker names a parent page, the answer is refused (`no_page_number`). Such a pointer shows
  a whole number, and its one way of showing is "as stored".

| Val 10: operation | Inputs | Answer |
|---|---|---|
| Add, subtract | Two whole numbers, two ratios or two decimals | The same type |
| Multiply | Two whole numbers, two ratios or two decimals | The same type |
| Multiply to places | Two decimals; a count of places; a direction | A decimal |
| Divide | Two whole numbers, or two ratios | A ratio |
| Divide to places | Two decimals; a count of places; a direction | A decimal |
| Change sign | A whole number, a ratio or a decimal | The same type |
| To places | A decimal; a count of places; a direction | A decimal |
| To a power of ten | A decimal; a power | A decimal |
| Compare in order | Two whole numbers, ratios, decimals or dates; a test | True or false |
| Compare for sameness | Two texts, or two of true or false; a test | True or false |
| Choose | A true or false, then two inputs of any one type | That type |
| And, or | Two of true or false | True or false |
| Not | A true or false | True or false |
| Whole number to ratio | A whole number | A ratio |
| Whole number to decimal | A whole number | A decimal |
| Decimal to ratio | A decimal | A ratio |
| Ratio to decimal | A ratio; a count of places; a direction | A decimal |
| Decimal to whole number | A decimal; a direction | A whole number |

  Notes to the table, each part of Val 10:

  - A count of places, a direction, a test and a power are fixed fields, not inputs that are
    worked (Val 3). A count of places is 0 to 18. A direction is nearest, down or up, as N3
    has them. The tests in order are equal, not equal, below, at most, above and at least;
    the tests for sameness are the first two. Decimals are compared by amount, so 1.20 equals
    1.2. Two texts are the same when their scalar values are the same.
  - Add, subtract and multiply are exact or refused. On decimals they are Numbers' Dec 3 and
    its exact multiply (Dec 4), with the powers of ten as Val 11 says. On whole numbers a
    result outside -(2^63 - 1) to 2^63 - 1 is `value_range`.
  - A whole number divided by a whole number is the exact ratio: 7 by 2 is 7/2, and 6 by 4 is
    3/2. Dividing by zero is `divide_by_zero`.
  - To places is Numbers' Dec 5: to more places is exact, to fewer is a named rounding. It
    counts the places of the stored digits and keeps the power of ten (decision 30).
  - Whole number to ratio is exact and always fits. Whole number to decimal is exact, and is
    `decimal_range` above 18 digits: 2^63 - 1 has 19.
  - Decimal to ratio is exact (Numbers Rat 7), times its power of ten; a result outside a
    ratio's limits is `ratio_range`.
  - Ratio to decimal: the top and the bottom are each made a decimal with no places, which is
    `decimal_range` above 18 digits, and divided to the places given (Dec 6). The answer's
    power is 0. 1/3 to four places, nearest, is 0.3333, lost -1/3 of a step of the last
    place; 2/3 to two places is 0.67 nearest and 0.66 down.
  - Decimal to whole number: the decimal is brought to the power 0 (Val 11), then to no places
    in the direction given (Dec 5). 1.5 is 2 nearest or up and 1 down; -1.5 is -2 nearest or
    down and -1 up. Its only refusal is the first step's, `decimal_range`: 18 digits always
    fit a whole number.

- **Val 11.** The power of ten (decision 29). The exact multiply and multiply to places add the
  two powers, and divide to places subtracts them; a result outside -999 to 999 is refused.
  Add and subtract need equal powers, and are refused otherwise. *To a power of ten* writes the
  same amount with another power: the digits stay and the count of places moves by the
  difference, and where that count would fall below 0 the digits gain the zeros instead. It is
  exact, or `decimal_range` when the places or the digits would pass 18. 1.5 x 10^3 brought to the
  power 2 is 15 x 10^2, and 2.5 x 10^2 brought to the power 3 is 0.25 x 10^3. So 1.5 x 10^3
  plus 2.5 x 10^2 is refused as it stands, and with the first brought to the power 2 it is
  17.5 x 10^2. 6.02 x 10^23 times 2.0 is 12.040 x 10^23. Comparing is by amount, for any
  powers, and is never refused: 1 x 10^3 is above 5 x 10^2. The signs are looked at first: an
  amount below zero is below zero and below any amount above it, and zero is zero whatever
  its places and power. So -5 x 10^2 is below 1 x 10^-3, 0 x 10^999 equals 0 x 10^-999, and 0
  is below 1 x 10^-999. For two amounts of one sign that are not zero the working stays
  inside 128 bits, since two whose first digits stand at different powers of ten are told
  apart by that alone, and otherwise the shorter row of digits is lengthened to match, to 18
  at most.
- **Val 12.** A formula is worked from the left (decision 28). Each input of an operation is
  finished before the next is begun, and then the operation is done. A named value that has a
  formula is worked when it is first met in one asking, and its answer or its refusal is kept
  until that asking ends, so no value is worked twice (decision 40). Nothing is kept after.
  One hundred values, each the one before added to itself, take 99 additions; worked afresh
  each time they would take 2^99 - 1. *Choose* works its first input and then only the input
  chosen: "choose (true, 1 divided by 2, 1 divided by 0)" is the ratio 1/2. *And* and *or*
  work both inputs. The first refusal met in that order is the answer.
- **Val 13.** The ways to show a value (decision 30). *As stored*, for any type: nothing is
  rounded. *To places*, with a count from 0 to 18 and a direction, for a decimal (Dec 5) or a
  ratio (as Val 10's ratio to decimal); for a decimal it counts the places of the stored
  digits and keeps the power, so 1.5 x 10^3 to no places, nearest, is 2 x 10^3, lost +1/2,
  and 6.0221 x 10^23 to two places is 6.02 x 10^23. *To figures*, with a count from 1 to 18
  and a direction, for a decimal: where it has more digits than the count, the digits past
  the count are dropped by one named rounding. Where there are fewer places than digits to
  drop, the decimal is first brought to a higher power of ten (Val 11). If the rounding
  carries into one digit more, a last zero is dropped as well: from the places if one is
  left, and otherwise by raising the power of ten by one. A decimal that is zero, or has no
  more digits than the count, is shown as stored. Each rounding has the cause `shown`, hands
  back the decimal and its loss, and stores nothing. A way that does not suit the value's
  type is refused when the pointer is made. The value's own count of significant figures is
  not read. Worked: 20.695475 to two places is 20.70 nearest or up, lost +181/400, and 20.69
  down, lost -219/400. To three figures, nearest, it is 20.7, lost +181/4,000. 123456 to two
  figures, nearest, is 12 x 10^4, lost -216/625. 9.96 to two figures, nearest, is 10, by a
  zero dropped from the places; 99.6 is 10 x 10^1, by the power raised. Each loss is in steps
  of the last place kept.
- **Val 14.** A refused answer has one of seven fixed names. Three are Numbers' own, passed
  on: `divide_by_zero`, `ratio_range` and `decimal_range`, the last also for a move of Val 10
  or Val 11 that Document works itself and whose digits or places will not fit. Four are
  Document's: `value_range`, a whole number outside its range; `power_range`, a power of ten
  outside -999 to 999; `powers_differ`, an add or a subtract of decimals with unlike powers;
  and `no_page_number`, a page's number asked for a parent page (Val 9). 1 x 10^600 times 1 x
  10^400 is `power_range`, and -(2^63 - 1) minus 1 is `value_range`.

### 4.13 The states that count as broken (R9, X8)

No change may leave one behind (Gen 3). One check walks a stored state, every kind of thing
in it, and hands back either a document or every broken state it finds (decision 39; X2; E,
L40). Each row below is one state with one fixed name, proposed and to be published (decision
35). A finding carries its name and the things the last column says; where a state touches
several things of one sort, each is a finding of its own. The states are those a stored state
can hold as Gen 12 spells one: a thing that is in a list has no second note of its holder to
disagree with, and marks spelled item by item have no normal form to fall out of.

| Row | Name | The state | A finding names |
|---|---|---|---|
| Brk 1 | `identity_twice` | Two things with one identity | The identity |
| Brk 1 | `identity_out_of_range` | A thing named 0, or above the counter | The thing |
| Brk 2 | `in_no_list` | A thing that must be in a list of its holder, in none | The thing |
| Brk 2 | `pointer_without_thing` | An inline or footnote pointer that names none | The pointer |
| Brk 2 | `thing_without_pointer` | An inline object or a footnote no pointer names | The thing |
| Brk 3 | `points_to_nothing` | A stored identity that names no thing | The thing storing it |
| Brk 3 | `points_to_wrong_kind` | A stored identity naming the wrong kind or sort | Both things |
| Brk 4 | `reaches_itself` | A loop of holding, parents, bases, formulas or containing | One on it |
| Brk 5 | `in_two_lists` | A thing in two lists, or twice in one | The thing |
| Brk 6 | `other_docket` | Two things tied across dockets where Str 4 or Txt 7 forbids | Both |
| Brk 7 | `name_twice` | Two names that must differ and do not | Both things |
| Brk 7 | `name_not_allowed` | A name or a label that Obj 6 or Obj 12 refuses | The thing |
| Brk 7 | `label_twice` | Two pieces of extension data with one label on one thing | The thing |
| Brk 8 | `no_paragraph` | A text with no paragraph | Its keeper |
| Brk 8 | `character_not_allowed` | A character that text may not hold | The thing |
| Brk 8 | `mark_not_allowed` | Two marks of one kind on an item; a mark Fmt 3 refuses | The paragraph |
| Brk 9 | `second_ratio_not_positive` | A six whose second ratio is not above zero | The object |
| Brk 9 | `scale_zero` | A six whose first ratio is zero | The object |
| Brk 9 | `size_not_positive` | A size, a width or a crop's side not above zero | The thing |
| Brk 9 | `outside_source` | A crop not inside its source's natural size | The placement |
| Brk 10 | `cells_not_one_each` | A row and a column with no cell, or with two | The table |
| Brk 10 | `block_not_allowed` | A block that overlaps another or leaves the table | Its cell |
| Brk 10 | `covered_cell_not_empty` | A covered cell that Tbl 5 would not have covered | The cell |
| Brk 11 | `group_empty` | A group with no member | The group |
| Brk 11 | `no_master_docket` | A project with no master docket | The project, 0 |
| Brk 11 | `no_base_style` | A project with no base style | The project, 0 |
| Brk 11 | `basis_not_allowed` | A style with no basis, or a base style with one | The style |
| Brk 11 | `base_style_incomplete` | A base style that leaves a format unstated | The style |
| Brk 12 | `formula_not_allowed` | A formula that Val 4 would refuse | The value |
| Brk 12 | `out_of_range` | A number outside a limit of decision 23 or a stated range | The thing |
| Brk 12 | `data_not_of_type` | A value whose data is not of its type | The value |
| Brk 13 | `hidden_not_reached` | A hidden entry Str 5 would refuse | The page, the object |
| Brk 14 | `listed_not_allowed` | A reading-order entry Str 8 would refuse | The docket, the thing |
| Brk 15 | `curve_not_allowed` | A curve that Obj 7 would refuse | The curve |
| Brk 16 | `relation_not_allowed` | A relation that Rel 4 would refuse | The relation |
| Brk 16 | `way_not_allowed` | A way of showing that does not suit what is shown | The pointer |
| Brk 16 | `field_not_allowed` | A unit, uncertainty or figures on a type that takes none | The value |
| Brk 17 | `wrong_grid` | A number on the other grid than its place takes (Six 6) | The object |

- **What the rows cover.** `points_to_wrong_kind` covers a parent-page pointer to a page of a
  run, a list of frames that holds a thing that is no frame, and a relation's end of a kind
  Rel 1 does not allow there. `other_docket` covers a page that points to a parent page of
  another docket that is not the master docket, a frame outside the docket of what it shows,
  and a footnote whose pointer is in another docket's text. `out_of_range` covers every limit
  of decision 23 and every range of Fmt 1, Obj 8, Val 1 and Val 2, a date that is no day
  among them. `reaches_itself` names the thing on the loop with the lowest identity.
- **What cannot be stored, and so has no row.** A text pointer that holds two objects: a
  pointer names one. A frame whose own note of what it shows disagrees with a list: it keeps
  no such note (Txt 7). Marks out of normal form: there is none (Gen 12).

**Not broken, on purpose:** a text with no frame; a frame that shows nothing; an asset no
source uses, and a source no placement shows; a reference that cites nothing (Rel 5); a note
whose target is gone (Fig 7); an equation with no rendition; an object off its page (D4).

### 4.14 Refusals

Each row is one cause with one fixed name, and each name is proposed and would be published
(decision 35; standard section 9). The rows are in the order of Gen 9: where two causes hold,
the higher is named. A refused answer has its own names (Val 14).

| Name | Cause of refusal | Met in |
|---|---|---|
| `no_such_thing` | An identity not in use | Idn 7 |
| `wrong_kind` | A thing of another kind, or a page of another sort, than is needed | Idn 7, Str 4 |
| `identities_used_up` | The counter is at its top | Idn 1 |
| `limit_passed` | Too many or too long, by a limit of decision 23 | Each limit |
| `character_not_allowed` | A character that text may not hold | Txt 2, Obj 12 |
| `name_not_allowed` | A name or a label that Obj 6 or Obj 12 refuses | Obj 6, Obj 12 |
| `size_not_positive` | A size or a width not above zero; a corner radius below zero | Each size |
| `scale_zero` | A scale ratio of zero | Six 2 |
| `format_out_of_range` | A format's value outside Fmt 1; a mark Fmt 3 refuses | Fmt 1, Fmt 3 |
| `value_not_allowed` | Data, a field or a way to show that its type may not have | Val 1 to 13 |
| `curve_not_allowed` | A curve or a piece that Obj 7 refuses | Obj 7 |
| A Numbers refusal, under its own name | A number that Numbers refuses | Grp 1, Grp 2 |
| `place_out_of_range` | A place in an order outside the ranges of Gen 8 | Every order |
| `text_place_out_of_range` | A place or a range that is not in its paragraph | Txt 3 to Txt 6 |
| `name_taken` | A name or a label already in use where it must be the only one | Names, Obj 5 |
| `bytes_already_held` | A fingerprint that an asset already has | Fig 1 |
| `no_such_part` | A part name the source does not list | Fig 6 |
| `outside_source` | A crop or a note's target not inside the natural size | Fig 3, Fig 6 |
| `grid_differs` | A number, or a holder, on the other grid | Six 6, Obj 4, Idn 5, Grp 1 |
| `other_docket` | A thing of another docket than the change allows | Str 4, Str 8, Txt 7, Obj 4 |
| `frame_taken` | A frame that already shows something | Txt 7, Tbl 6 |
| `not_together` | Objects to group that do not share a holder, or one named twice | Grp 1 |
| `line_holds_one` | A group in a line, of more than one member, to dissolve | Grp 2 |
| `not_listable` | A thing the reading order may not list, or lists already | Str 8 |
| `not_repeated_here` | A hidden entry for an object the page does not reach | Str 5 |
| `relation_not_allowed` | A relation that Rel 4 refuses | Rel 4 |
| `covered_cell` | A change to a covered cell | Tbl 7 |
| `merge_not_allowed` | A block that Tbl 5 refuses | Tbl 5 |
| `merged_block_in_way` | A row or a column that a block crosses | Tbl 4 |
| `formula_wrong_types` | An operation's inputs, or the answer's type, not as Val 10 lists | Val 4 |
| `reaches_itself` | A loop of any of the five sorts in Brk 4 | Obj 4, Str 4, Fmt 2, Val 4, Txt 9 |
| `in_use` | A delete, or a change of type, of a thing that something still uses | Decision 12b |
| `always_kept` | A delete of the master docket or of the base style | Str 1, Fmt 6 |
| `docket_not_empty` | A delete of a docket that still holds something | Str 2 |
| `would_leave_none` | A group, a text or a table left with nothing in it | Grp 1, 4, Txt 1, Tbl 4 |
| `does_not_fit` | A write put in where what it says was there is not | Gen 5 |

- **The one error type (H7).** These 35 names are the variants of the part's one error type,
  and a Numbers refusal is carried in one of them under its own name. The last, `does_not_fit`,
  is the refusal of a write and not of a change; it is listed last and has no place in the
  order of naming. A broken state (4.13) and a refused answer (Val 14) are not errors but
  what a question hands back, and each has a closed list of its own (decision 35).
- **What a refusal names.** Its fixed name, and one thing: the thing the change asked for that
  failed the check. Five name the thing in the way instead: `name_taken` and
  `bytes_already_held`, the thing that has the name or the bytes; `frame_taken`, what the
  frame shows; `in_use`, the user; `merged_block_in_way`, the cell that covers the block.
  Where several things are in the way, the one with the lowest identity is named.
  `limit_passed` also says which limit.
- **Which is named.** The order puts first what must hold before anything else can be judged:
  that the things named exist and are of the right kind; then the counter; then each value the
  caller gave, taken alone; then how the change fits the document; then loops; and last what
  stops a delete.

## 5. The four questions (A6), and one editing session (A7)

1. **What goes in the journal?** Document writes no record. Every change hands back what a
   record holds (Gen 4; decision 38): its writes, each with the earlier values and the new,
   and what it read. Never in a record: a formula's answer
   (C4), what a pointer shows, a page number, a format's answer, an outer box or a combined
   matrix (T7), a note's "target gone", a reference's "cites nothing", or anything else worked
   out.
2. **Where does it round?** Nowhere in what it stores: every change is exact or refused. Two
   questions round, each by a named rounding of Numbers: a formula's answer, where its
   instruction says so (Val 6, cause `formula`), and what a pointer shows (Val 13, cause
   `shown`). A turn in place rounds at the window, on release (T4; decision 4). Moving an
   object between grids would round, and is not in this part (decision 36).
3. **What shows before it settles?** Nothing. A change finishes at once or is refused, and an
   answer is exact whenever it is asked for. A drag stores nothing until release (T4); a quick
   answer is the window's own (P3). A shown page number can move the lines it sits in; that
   round settles in placement work, not here (decision 21).
4. **What does its cache depend on?** There is none, and no stored result (Six 1, Val 3, Val 9,
   Fig 7, Rel 5). A later part's cache of anything read from a document depends on exactly the
   things read, by identity; Gen 4 gives what each change wrote. The answers a formula's
   working keeps last for one asking only and are no cache (decision 40). A formula's answer
   depends on the values its formula names, and on theirs. A format's answer depends on the
   item's marks, its paragraph, and every style on the two chains of Fmt 4. Two old faults were a cache
   whose key left out a format that the page used (I, P8-228, P8-233).

**A7.** The author touches this part's things all day. The window is step 10, so "sees" below
is what it will draw from this state. Identities are in brackets. The project was made (Str 1)
with the title "Rig notes", no author and the language "en"; a master docket [1] named "Main",
of single pages, with the first number 1; and a base style [2] named "Base" that states the
family "Text Serif", size 508,000 units (10 points), weight 400, upright, language "en",
alignment start, leading 609,600 units (12 points), every indent and space 0, and hyphenation
off. Each step gives what the author does, what he sees, and what the document then holds.

1. **Makes an A4 page.** Sees one sheet. Holds: page [3], 30,240,000 by 42,768,000 units, at
   place 0 of the run of docket [1].
2. **Draws a frame 100 by 50 mm, 20 mm in from the left and the top.** Sees an empty box. Holds:
   frame [4] on [3], offsets 2,880,000 and 2,880,000, size 14,400,000 by 7,200,000, ratios 1/1,
   angle and skew 0. It shows nothing.
3. **Types "Hello".** Sees the word in the box. Holds: linked text [5] with paragraph [6], of 5
   items, role body, style [2]; [5] lists frame [4] and is at place 0 of the reading order.
4. **Places a picture of 1,800 by 1,200 pixels at 300 to the inch, at half size, 80 mm down.**
   Sees the picture, 3 by 2 inches. Holds: asset [7]; source [8], 21,945,600 by 14,630,400
   units; placement [9] on [3] with offsets 2,880,000 and 11,520,000, ratios 1/2 and 1/2, crop
   the whole; [9] is at place 1 of the reading order.
5. **Crops off the left third.** Sees the right two thirds, not moved. Holds: the crop of [9]
   is left 7,315,200, top 0, 14,630,400 by 14,630,400. Nothing else changes; the left edge of
   what shows is 6,537,600 units in.
6. **Presses Enter after "Hello", types "The rig", and marks it as the picture's caption.** Sees
   two lines. Holds: paragraph [10], split from [6] at place 5, of 7 items, role caption;
   relation [11], *caption of*, from [10] to [9].
7. **Groups the frame and the picture.** Sees one selection box. Holds: group [12] on [3],
   offsets 2,880,000 and 2,880,000; [4] is now at 0 and 0, and [9] at 0 and 8,640,000. Relation
   [11] is as it was; [9] is still listed in the reading order and [12] is not.
8. **Types 15 degrees for the group.** Sees both turn about the group's corner. Holds: the angle
   of [12] is 15,000,000,000 nanodegrees. No member changes.
9. **Undoes.** Sees both upright again. Holds: the angle of [12] is 0, by the one write of
   step 8 put in backwards. The counter stays at 12.
10. **Replaces the picture's file by a square one, 14,630,400 units each way.** Sees a narrower
    picture with its caption still tied to it. Holds: asset [13]; source [8] keeps its identity
    and now uses [13]; the crop of [9] is cut to 7,315,200 wide, and the change lists [9] as
    cut. Its six, relation [11] and its place in the reading order are as before. What shows
    is 3,657,600 units wide, one inch. Asset [7] stays until it is deleted.

Each step is one change, or one grouped edit made by the door (R7): step 3 makes a text, adds a
frame to its list, lists the text and types; step 4 makes three things and lists one; step 6 is
a split, a typing, a change of role and a relation. Step 8's one write is of the own values of
[12], with the angle 0 earlier and 15,000,000,000 new. Turning the group by its handle, about its
middle, would also change its two offsets, with one named rounding at the window (decision 4).

## 6. The look-backs, written in (A5)

Each line gives the old facts used, the trap, and the test that should catch it here.

- **E: L36.** The old engine's docket was a label each page pointed to; a docket's pages need
  not stand together in the one page order; no page listed its objects. Older identities were
  32-bit counts added with no check: a wrap in one build, a panic in the other. The old engine
  refused at 2^53. Here: Str 2, Str 3, Idn 1. Test: making a thing at the top is refused and
  the counter stays.
- **E: L37.** Text was kept above the pages and the order of frames was its own list. The older
  system refused to delete a frame in a list; the newer closed the list up and kept the text.
  One older text could be put in two lists unrefused, and readers took the first found. Tests:
  Txt 7; delete a page and find its text whole (Str 6).
- **E: L38.** Parent pages: one level, shapes only, no hiding, a parent in use not deleted; none
  in the old engine. Tests: Str 4 for loops of 1, 2 and 3; the delete of a parent in use names
  the page with the lowest identity that points to it; Str 5's worked case.
- **E: L39.** The older system refused a frame that left its page, and its importer cut objects
  to the page; the newer kept them and called that debt. Test: Obj 3.
- **E: L40.** The old whole-document check was not run on opening, and never looked at shapes
  though it had a name for a broken one. Tests: for every kind of thing and every row of 4.13,
  a document built broken is caught by name (X8); a planted fault that skips one kind is
  caught (X6).
- **F: L41, L42.** One block identity in two texts became one element on export (P8-438).
  Sixteen places found a page by its place in a list, and one wrote to the wrong page
  (P8-241). Ungroup sent place -1 (P8-595). A copy of a group of three stopped at the third
  (P8-596). A picture's bytes changed under one identity, because nothing named the
  fingerprint (P8-770). Tests: Idn 2, Idn 3, Gen 8; delete the middle of three stacked objects
  and undo (Idn 6); copy groups of 3 and 300 members (Idn 5); Fig 1.
- **F: L43.** The older system stored a caption on its figure and a reference as a mark; it
  worked out a header's rows, a footnote's number and its page. It refused the delete of a
  cited block, which is the other choice of decision 12(e). Tests: Rel 2 and Rel 3, for every
  kind; Rel 5.
- **G: L44.** The old engine stored no order from back to front; its painter put shapes under
  pictures under text. A saved slot naming two kinds was read as the first (P8-641). It
  checked a shape's far edge but forgot a frame's. Tests: Obj 2; Gen 5 for a change of order;
  Str 8.
- **G: L45.** Tests: Tbl 3 after adding and deleting rows and columns; Tbl 4; Tbl 5; Tbl 7; Tbl
  8's four cases.
- **G: L46.** Neither old system had an object in a line of text. Tests: a text pointer moves
  with typing before it; Txt 5 and its undo for each row of Txt 8; Obj 4 into a line and out
  of one.
- **G: L47, as corrected.** The older system stored an ellipse as four curves from the start,
  and a combining of shapes cut every curve into 12 straight pieces. The old engine's importer
  kept a drawn form, which may hold circles and curves, only as a picture made by rendering
  it; and it dropped any other painted path that was not one plain rectangle, as no graphic
  at all, with a report that the source's vector paint was left out. So the old loss was
  larger than a change of kind. Test: for every change and every kind of piece, kind and
  points are unchanged (Obj 7, X8). The importer brief (step 12) is where the dropped paths
  matter most.
- **G: L48.** No old object carried extra data. The older copy rebuilt a shape from a list of
  fields and left two behind. Tests: Idn 5 for every kind; Obj 5 after every kind of change.
- **H: L49, L50; Numbers card C as corrected.** Decisions 3, 4 and 6. Tests: Six 2, Six 3. The
  move from 0 to minus zero that cost a record (P8-199): Gen 2.
- **H: L51.** Tests: Grp 1, Grp 2, Six 4 for every member. An importer that walked groups twice
  brought 30 picture frames in as 38, and adding a group's offsets a second time put a child
  708 points off the page: the importer brief (step 12) needs Grp 1's rule.
- **H: L52.** No old fault came from a stored matrix, because none was used. A stale cache did
  once show a table's second column at 52.3825 points instead of 157.6175 (P8-487). Test: Six
  1.
- **I: L53, L54.** Tests: Txt 3 to Txt 6, Fmt 3, Fmt 8. In the old engine pasted plain letters
  inside bold stayed plain, with a test: Txt 4's second change. Undo of a deleted paragraph
  dropped its marks because its reverse named six fields by hand (P8-269); a split dropped
  them too (P8-272). Test: Gen 5 for every kind of change, each on a thing that carries every
  field (X8); a write holds the thing whole, so no field can be named by hand and missed.
- **I: L55.** Tests: Fmt 2 for loops of 1, 2, 3 and 1,000 styles (the older suite tried only a
  loop of one); Fmt 4's worked case; Fmt 6, Fmt 7.
- **J: L56 to L58.** Decision 22. Tests: Fig 1 to Fig 7. A picture file that asks for a turn
  was drawn unturned into a place made for it turned (P8-746): a source's size is as shown,
  after any such turn, which the importer brief owes.
- **K: L59, L60, as corrected.** Old values to merge in were plain characters in the text, a
  name between braces, found by that name. Trap: the link was a name in the text, so a
  rename broke it. The older system's answer was to refuse: before any row of a merge it
  gathered every name with no match and refused the whole run, naming them; nothing went to
  print unflagged. Here a pointer holds an identity (decision 1). Test: a shown value follows
  its value's rename. The old loop that worked a list out in passes had a limit of 5, and it
  was never run on placed pages, so nothing is known of how many rounds a real page needs
  (decision 21 hands that round to placement work). Tests: Val 3 to Val 14.

**Answered "not found", so not asked again:** a parent page, a fold or a pair of facing pages
in the old engine; hiding or changing one repeated thing (L38, L39). A group in the old engine;
cut or paste of objects; a caption, a reference or a footnote in the old engine (L42, L43). An
object in a line of text; a merged cell; a command to add a row in the older system; extra data
on an object; an arc, a circle or a spline as a kind (L45 to L48). A stored scale or skew; a
flip on an older shape; a rule joining two spellings; a command that moves, scales or turns a
group; a limit on depth; a measured drift (L49 to L52). A lasting place in the old engine's
text; a style in it; a format stored twice (L53 to L55). Reading a picture's resolution; a view
of a replacement before and after; a mark drawn over a picture (L57, L58). A typed value, a
unit of measure, an uncertainty, significant figures, a power of ten, a formula, a figure
number (L59, L60).

## 7. Proofs this part owes

**Rules that apply at step 2:** X1 to X10 and X12; each case cites its rule and its statement
here. X11 does not apply: the part does no double arithmetic.

**The budgets of B3 are not shown to be met.** They are 30 seconds for Quick, 60 for Full and
180 for Deep. Nothing is built, so nothing is timed, and no timing from the old machine is
trusted. The case writer marks each case whose size is a choice: the nest of 100,000, the
paragraph of 1,000,000 items, the table of 65,536 cells and the repetitions. The measurer times
them at the first build. A case that does not fit Full moves to Deep; one that does not fit
Deep goes to the owner, who rules on a smaller count or a larger budget (B3). The nest has a
floor: it must stay deep enough that a walk using the machine's own stack fails, and the fault
planter shows that by planting exactly that walk (X6).

**X7.** The worked numbers here are expected results. The brief writer worked each one in a
script of exact whole-number and fraction arithmetic, kept outside the repository. The blind
read of draft 2 worked every number it could again, in a script of its own, made 105 checks
and found none that differs. Those new in draft 3 have had the one check only: Gen 8's move,
Idn 8's table, Val 11's signs and zeros, Val 12's counts, and Val 13's "to places" with a
power. The agreement check (W2) or the case writer works them again before they are trusted.

**X8.** "Never" is checked against every item that can be listed: every kind of thing, every
kind of change, every row of 4.13 and 4.14, every row of Val 10 and of Txt 8, every kind of
piece, format, mark, relation and way of showing.

**Fixtures (decision 39).** A broken document cannot be made by changes. The case writer makes
each broken fixture as a stored state, and for every row of 4.13 a stored state built broken
in that one way must be caught under that row's name and name the things its last column
says. A stored state written out from a document, and taken in again, must pass the check
and equal the first.

**X6: faults the tests must catch.** At step 2 the whole part is changed code (B3). The list is
a minimum: the case writer adds one for any other rule a case cites.

- D1, D2: let a frame join two lists; drop a text with its last frame. D4: refuse a frame off
  its page. D5: let a parent page reach itself through two others; leave a hidden entry behind
  when a parent page is pointed elsewhere.
- D6: leave a pointer behind when its inline object is given to a page. D7: take a spline whose
  knots go down; change a piece's kind in a copy.
- D8: drop extension data in a copy. D9: change a role with a style; keep a reading-order entry
  for a deleted object; list a member of a listed group; keep the entry of a listed member
  when its group is given to a parent page; let a frame inside a group leave the docket of
  what it shows with the group. D10: let two things take one anchor.
  D11: keep a relation whose end was deleted; lose one in a move to another page; let a
  relation end at a covered cell.
- D13: ask a run's style's base style before the paragraph, which was draft 1's fault; let a
  style's statement beat a format mark. D14: let one placement's crop change another's. D15:
  give a replaced source a new identity; keep a crop outside the new size.
- T1, G1: store a second ratio below zero; add the half turn and leave the angle out of range.
  T2: store a worked-out box. T3: rewrite a member when its group is turned. T6: leave one
  field out of a write of a thing removed; hand back a write whose earlier values are not
  what was there.
- N7: let an object pass to a holder on the other grid with its numbers as they were; take a
  size in units for a frame made on a child-grid page.
- R2: leave a write out of what a change hands back; hand back a write for a change that did
  nothing. R4: put a write in where it does not fit. R9: skip one row of 4.13 in the check;
  let a stored state that fails the check become a document. R10: refuse under the wrong
  name; name the lower of two causes; alter the document, or move the counter, in a refused
  change.
- C1 to C4: store a formula's answer; accept a loop of two formulas; round a product; work both
  sides of a *choose*; work a named value twice in one asking; keep an answer after the
  asking; add decimals of unlike powers; accept a formula whose answer is not of its value's
  type. C2: let a change to the count of figures alter the data; read the value's own count
  when showing.
- Gen 8: take place n + 1 of an order of n; refuse place n; count a move's place with the
  thing still in.
- X8: skip one kind of thing in the check for broken states. H7: wrap the counter; walk a nest
  by the machine's own stack; check a whole-number sum against the machine's range.

**Worst-case inputs:** the counter at its top; a group nested 100,000 deep; a chain of 100,000
bases, of parent pages, and of values each reading the next; 100 values each the one before
added to itself (Val 12); a loop of containing through 1,000 frames and texts (Txt 9); a
paragraph of 1,000,000 items with a mark on every other item; a table of 65,536 cells; offsets
at both ends of a length, so that Grp 1 and Grp 2 refuse; a whole number at -(2^63 - 1) and
one past; a formula of 1,000 parts and one of 1,001; powers of ten at -999 and 999 and one
past; 29 February of 1500, 1600, 1900 and 2000; every limit of decision 23 and every range of
Fmt 1, Obj 8, Val 1 and Val 2 at its edge and one past it.

**X10, by repetition.** A repetition that ends at its start would also pass if nothing were
done, so each has a single step checked beside it.

- 1,000 moves there and back.
- 400 groupings of neighbours, each dissolved again: ends at the start.
- 400 groupings of objects that are not neighbours, each followed by its writes put in
  backwards: ends at the start. The control: the same, each dissolved instead, must not end
  at the start.
- 1,000 mirrors top to bottom by Six 3: ends at the start; the first gives -3/2 and 2/1 at
  -150 degrees from 3/2 and 2/1 at 30.
- 10,000 insertions and deletions of text with marks.
- 1,000 changes of every kind, each followed by its writes put in backwards, in reverse
  order: ends at the start, the counter apart (Gen 5).

**Not provable until a later part exists:** that the writes are what a record holds, that a
late undo is refused as decision 26 says, that an identity never names two things over a
project's life, and that a save and a reopening keep every number (step 3); that the six mean
what decision 3 says, that Six 3's two spellings land every point alike, and what an arc
piece or a spline looks like (step 7); that a turned thing's outer box fits (T7, step 7); a
move between grids (step 9); the cost of a turn in place (decision 4, step 10); that nothing outside
Document stores a worked-out result (steps 4 to 10); the XHTML writer's proof that roles,
relations and reading order are enough (step 4); X13 and X14.

## 8. Left out on purpose

- **Paint: fill, stroke, colour, opacity, overprint, and a text's colour.** No rule in section 7
  covers them, and E5 names spot colours and overprint. A shape at step 2 is geometry only, and
  Fmt 1 has no colour. This needs a ruling before step 10. Gap 5 of
  `BLIND_PROPOSAL_GUIDE_GAPS.md` asks that an amount of ink be whole numbers and that a colour
  mixed for the press and a named spot colour be two kinds; section 7 of the Numbers brief
  holds the contract for the number type. Nothing here stores a colour, so nothing here has to
  change when he rules. One part of it is needed sooner than step 10: T5 bakes "outlining a
  stroke" in shape work, so a stroke's width, joins and ends need their ruling before step 7.
- **A curve with a hole, or in several parts.** A hole means something only with a fill. It
  comes with paint (decision 32).
- **Text wrap round an object, columns in a frame, margins and guides.** No rule asks for them;
  S10's trial page (step 8) will name what is needed. Wrap is a field on an object, so step 8
  widens what is saved; no document is stranded by a field that an older one lacks.
- **Which asset serves a font family's name.** A font file is an asset (guide section 2), and
  Fmt 1 stores a family as a name. The tie between the two comes with the pinned fonts of
  the seam's question (S1, step 8). Until then a font file is an asset that nothing uses.
- **A line break fixed in advance by an importer** (S1, I13). At step 2 the one break inside a
  paragraph is U+2028, whoever put it there, so an imported break cannot be told from a typed
  one. Telling them apart needs a mark or an item of its own, and waits on open 6 (step 8).
- **Moving a row or a column within its table.** A move across a merged block needs a rule of
  its own (decision 11d).
- **Moving a page to another docket, or between the run and the parent pages.** Its frames show
  that docket's texts (Txt 7); it needs its own rule. The old engine had no such change either
  (E, L36).
- **Parent pages with a left and a right side.** Each facing page points to its own parent,
  which serves. The older system's open fault P8-563 asked for more.
- **Replacing a repeated frame's text on one page** (decision 9c); **roots and other functions
  that need doubles** (decision 20); **the numbers of figures, tables and footnotes, and styles
  of numeral** (decision 21); **working an uncertainty through a formula** (C2 asks only to
  carry it); **arithmetic on dates.**
- **What a reference shows,** such as a page number or a figure's number, and **a link over a
  run of words, or to an address outside the project.** At step 2 a reference is stored with
  its place and what it cites, and no more. It is stored now, ahead of its use, so that the
  save does not change when a later step gives it words; the XHTML writer of step 4 writes
  it as a link to what it cites (E2). A figure's number comes at step 5 (decision 21), a
  page number with the round of gap 2 of `BLIND_PROPOSAL_GUIDE_GAPS.md` (steps 8 and 9), and
  a link over words or to an outside address with the exporters (step 13), as a new kind of
  mark.
- **Copies of pages, dockets, styles and values** (decision 27). **Moving an object between
  the two grids** (decision 36).
- **Moving or copying text together with the pointers in it.** No change at step 2 carries a
  text pointer, so a sentence with a footnote, a reference, a shown value or an inline
  equation cannot be moved; deleted and made again it gets new identities and loses its
  relations, against D11's "survives a move". The window cannot offer cut and paste without
  it, so it is added to this part at step 10, with the clipboard.
- **Extension data on a format mark or on a piece of a curve.** Neither is a thing; a package
  keeps such data on the paragraph or on the curve.
- **Making an equation's rendition, and dissolving an equation.** An outside item makes one
  (step 12).
- **A value fed from outside, and whether its change is a record.** Open 11, step 18.
- **Binding an object's size or place to a value.** C1 asks for linked values, not linked
  objects.
- **A project's own identity, and the clipboard between projects.** Record and the door.
- **Timings.** No timing from the old machine is trusted (B3, P5).

## 9. Changes from draft 2

Drafts 1 and 2 are in the repository's history, and draft 2's section 9 answers the blind read
of draft 1. Decision numbers and statement names are kept; new ones are added at the end of
each list. Draft 3 is the short one the blind read of draft 2 asked for: the missing rules,
and the Numbers decisions as ruled. It is not a rewrite.

**By section.**

- **Section 1.** Five new decisions, 38 to 42. Decision 38 is ruled with the Record brief's
  decision 1, and it turns this brief from a reverse change to writes; decision 26 is redrawn
  to match. 11(b) gives a cell an identity. 27 and 28 are set out in parts, and 27's rule for
  copied relations is struck. 32 strikes the arc as a kind of object. 35 covers three lists
  of names. 36 says what N7 rules and what Document adds, with a rule for an object in a line.
  4 and 6 say what is now ruled. 23 loses the row for an asset's count of bytes. The opening
  says who reads what, what to rule first, and what is not a choice.
- **Section 2.** Now "other briefs". The Numbers table has no "other way" column, since all is
  ruled. Each Numbers statement cited is given in a line. A new part says where this brief
  meets the Record and door briefs.
- **Section 4.** Rewritten: Gen 4, Gen 5, Gen 11, Idn 5, Idn 6 and all of 4.13, which is now
  a table of 38 named states. New: Gen 12, Gen 13 and row Brk 17. 4.14 has 35 names: it loses
  `identity_not_free` and gains `line_holds_one` and `does_not_fit`. Val 14 has 7 names. Obj 9
  loses the arc. Smaller changes are in the list of findings below.
- **Sections 5 to 8.** A7's undo is one write put in backwards. Section 6 takes the card
  corrections. Section 7 gains the fixtures of decision 39 and faults for the new rules.
  Section 8 names the step that closes each gap a later part will meet.

**The Numbers rulings of 2026-12-10.** Every decision of the Numbers brief is ruled. So:
decision 4's table of six rows is gone, since N3 rules where a half goes, and one choice is
left in it; decision 6's choice (c) is marked as against N6; decision 36 parts what N7 rules
from what Document adds; section 2 states what rests on which ruled rule; and the two causes
Document adds to Numbers' ruled list are decision 41.

**The card corrections of 2026-12-10** (`CARD_CORRECTIONS_AGAINST_BRIEFS_2026-12-10.md`).

- K, L59 and L60: draft 2 said an old merge name with no match "went to print unflagged".
  That was wrong: the whole run was refused. Section 6 now says so, and decision 12(e) notes
  that the one old case of its kind refused.
- G, L47: draft 2 said the old engine's importer "turned drawings into pictures". It kept a
  drawn form as a picture and dropped every other painted path. Section 6 and decision 32's
  reason now say so; the reason is stronger for it.
- K, L60: the settle "stopped after 5" takes the offered wording: a limit of 5 passes, never
  run on placed pages.
- No recommended answer in section 1 rested on a corrected fact.

**The blind read of draft 2, finding by finding.** "Taken" means the rule is now decided and
stated at the place named.

- *1, two readings.* 1.1, a move's place: taken; Gen 8. 1.2 to 1.4, what "wrote" covers, sets
  and the project, and what a reverse change is: taken; decision 38, Gen 4, Gen 5, Gen 11,
  and the project named 0. 1.5, whose losses: taken; decision 40, Val 6. 1.6, fixed fields:
  taken; Val 3, Val 4. 1.7, "to places" with a power: taken; decision 30, Val 13, with the
  other choice set out. 1.8, a run's style that is the base style: taken; refused, Fmt 3.
  1.9, plain text and labels: taken; Obj 12. 1.10, a docket's texts: taken; Txt 7. 1.11,
  listing: taken; decision 18, Str 8. 1.12 and 1.13, hidden lists: taken; Str 5. 1.14, the
  order of labels: taken; Gen 10. 1.15, names of refused moves: taken; Val 10, Val 14. 1.16, a
  role and a relation: taken; Rel 1, Rel 4. 1.17, "shows" stored once: taken; Txt 7, Gen 12.
  1.18, the carry: taken; Val 13.
- *2, limits, empties and loops.* 2.1, a value named twice: taken; decision 40, Val 12. 2.2
  and 2.3, an object in a line and numbers on the wrong grid: taken; decision 36, Six 6. 2.4,
  figures of zero: taken; Val 13. 2.5, a change of type: taken; Val 7. 2.6, a page's number:
  taken; Val 9, Val 14. 2.7, whole numbers at their edge: taken; section 2, Val 10. 2.8,
  signs and zero: taken; Val 11. 2.9, a radius below zero: taken; Obj 8. 2.10, identities
  with no order: taken; Idn 8. 2.11, a paragraph put in, a column added: taken; Txt 1, Tbl 3;
  moving a row is left out by name. 2.12, a page of the wrong sort: taken; Str 4. 2.13, one
  object named twice: taken; Grp 1. 2.14, an arc of a whole turn: taken; the arc object is
  struck (decision 32).
- *3, broken states.* 3.1, a whole state in: taken; decision 39. 3.2, names: taken; 4.13. 3.3,
  a group dissolved in a line: taken; refused, Grp 2. 3.4, a holder of other things given
  away: taken; Str 8, Obj 4, Obj 11. 3.5, a late undo done wrongly: taken; decisions 26 and
  38. 3.6, a change of type: taken; Val 7. 3.7, missing rows: taken; 4.13, which also says
  which two states cannot be stored at all. 3.8, a hiding lost by grouping: taken; an entry
  now follows its object, Str 5.
- *4, contradictions.* 4.1, Numbers is ruled: taken, as above. 4.2, T1's offsets: taken;
  decisions 24 and 36. 4.3, one error type: taken; decision 35, 4.14. 4.4, the sheet: taken.
  4.5, a running head's text: taken; the cost in decision 34 was wrong and is corrected, and
  no refusal is added. 4.6, copied relations: taken; struck. 4.7, a copy's fields: taken;
  decision 27(b), Idn 5. 4.8, a mirror and the angle: taken; Six 3. 4.9, words in more than
  one sense: taken in part; "role", "part" and "place" keep their senses, and the opening now
  says which each use means. 4.10, built from this text alone: taken; section 2. 4.11, "met
  in": taken; 4.14.
- *5, numbers.* None differed, so nothing changed; X7 records the check.
- *6, the list.* 6.1, 58 rulings: taken; the sheet counts its own lines. 6.2, not really
  decisions: taken; the opening of section 1, and decisions 4, 20 and 36. 6.3, not rulable in
  a line: taken; 12, 27 and 28 are in parts here, and 10, 25E and 32 on the sheet. 6.4, the
  order of ruling: taken. 6.5, pairs: taken, each one. 6.6, costs: taken; 25L, 26, 11(c), 31
  and 9(a). 6.7, closed lists: taken; decision 42. 6.8: taken; decisions 38, 39 and 40.
- *7, size.* Taken in part. The file is not split in this draft, as the lead ordered. Section
  1 is made to stand alone, and the opening says who reads what. Both cuts the reader names
  stay open for the draft that follows his ruling: by reader, and values and formulas apart.
- *8, what a later part needs.* 8.1 to 8.3, for Record: taken; decisions 38 and 39, Gen 10,
  Gen 12. 8.4, a figure's number: taken; decision 21 names step 5. 8.5, a stroke: taken;
  section 8 asks for its ruling before step 7. 8.6, fonts: taken in part; Fig 1 and section 8
  name step 8, and nothing is stored for it now. 8.7, links and figures: taken; Rel 1 says
  what a figure is, and section 8 names step 13 for links. 8.8, moving text with its
  pointers: taken; section 8 names step 10. 8.9, wrap: taken; section 8. 8.10, extension data
  with no home: taken; the project and a cell can carry it. 8.11, fixed line breaks: taken in
  part; section 8 says the gap and that it waits on open 6. 8.12, a trial run: taken; Gen 13.
  8.13, an asset's count of bytes: taken; struck. 8.14, the arc object: taken; struck. 8.15, a
  reference with no words: taken; section 8 says why it is stored now.

**Changed because another change needed it, with no finding of its own.** A cell has an
identity (decision 11b), because a write must name what it changed. A page's hidden entry may
name an object at any depth on a parent page. `outside_source` and the other names shared by
a refusal and a broken state mean the same in both lists.

**Not acted on, and why.**

- The terms under "Words" are still not in guide section 2, which the brief writer may not
  edit.
- The Record brief and the door brief are not changed; the brief writer may change neither.
  The door brief still leans on draft 2's reverse change.
- No second opinion has been taken on this brief (W4), and draft 3 has had no blind read.
