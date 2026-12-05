# Document: the brief for step 2

**Draft 1, 2026-12-05. Proposed; not ruled.** The owner said on 2026-12-04 to keep preparing later
steps while the Numbers brief waits for his ruling, and the seers have now answered every Document
look-back. Document is step 2 of the build order. A planner, a case writer and a builder will build
from this text alone, and nothing is built before he rules, so every decision that is his is in
section 1. The brief waits for a second opinion from the other model family (W4), then for his
ruling. Whatever the guide has not already ruled is **proposed** here.

Rules are cited by their guide names; "standard" is `docs/CODE_STANDARD.md`. L36 to L60 are the
look-backs in `DOCUMENT_LOOKBACKS.md`, answered by cards E to K in `docs/lessons/`. "Gap 1" to "gap
7" are the lead's `DOCUMENT_GUIDE_GAPS.md`. "Numbers decision 7" is decision 7 of
`NUMBERS_BRIEF.md`, which is not ruled either; section 2 says what changes here if he rules it the
other way. "Triage A" to "triage L" are the twelve new gaps in
`docs/reviews/GUIDE_BLIND_READ_TRIAGE_STEPS_2_3.md`; decision 25 answers each.

## 1. Decisions for the owner

Every item is **proposed**. Each gives the recommended answer, the reason, what the cards say about
the lead's recommendation, and the other choice with its cost.

1. **Lasting identity (gap 1).** Every thing gets an identity when it is made: a whole number from
   1 to 9,007,199,254,740,991 (2^53 - 1), from one counter the project keeps. It is never reused and
   never changes. A name and an anchor are labels on top of it, and every stored pointer holds an
   identity. Reason: card F supports the lead's (a). Counted identities kept apart from names held;
   the faults came from finding a thing by its place in a list (P8-241, P8-277, P8-595, P8-596),
   from identities a caller made up (P8-195), and from identities that were unique only inside one
   text (P8-438, P8-341). So the card adds: unique across the whole project. The top is the Numbers
   length's, so a tool that reads numbers as doubles reads every identity exactly (V1). **This
   rewords D2, which is ruled** ("by name"), and D11 ("by their anchors") and D13 ("by name"). Other
   choice: the name is the identity. Cost: a rename must chase every pointer; in the older system a
   style's name was its identity, and it had no rename at all (F, L42).
2. **Identity through a copy, a move and an undo.** A copy gets new identities throughout. A move, a
   rename and a grouping keep them. An undone delete brings back the same identity, in the same
   place in every order it was in. The counter never goes back, so after an undo the document is the
   earlier one in everything but the counter. Reason: the older undo did bring the same identity
   back and its owner ruled the spent counter a property (P8-584), but a deleted frame came back on
   top of its page, not where it was (P8-277). Other choice: rewind the counter. Cost: one identity
   could name two different things in the journal's history (R2, R4).
3. **Own space, and the order of the six (gap 2; T1, I7).** Every object has its own space: first
   axis to the right, second axis down, as both old systems had (G, L44). Its six carry a point of
   that space into its holder's space in this order: scale each coordinate by its ratio; slant, the
   first coordinate gaining the second times the tangent of the skew; turn by the angle about the
   origin, a positive angle taking the first axis toward the second (clockwise as seen, as both old
   stores were); add the offsets. A scale ratio of zero is refused. The skew keeps the range of
   Numbers decision 13 and no tighter one: Document cannot work out a tangent (F1), so shape work
   refuses a slant whose result will not fit (step 7). Reason: with this order and decision 6, every
   matrix that does not flatten a thing has exactly one six, which I7 and I9 need. Card H neither
   supports nor contradicts the lead's order: no old object stored a scale or a skew. The old engine
   did draw a mirror before its turn, which agrees, and the one old skew, never used, slanted this
   same axis first (L49). Other choices: another order, or a skew of the second axis. Cost: none
   known, but it must be one order, ruled, for every importer.
4. **The fixed point of a turn and a scale (gap 2).** The origin of the object's own space, which
   for a thing with a size is its top-left corner, as the lead recommends. **Card H contradicts this
   as a record of the old code:** both old systems turned about the middle of the stored box, worked
   out each time and never stored, so a turn changed one number and could not drift (L49, L51).
   Recommended all the same, because the middle of a 9 by 10 box is not on the grid: turned a
   quarter turn about it, the box's edges land on half units, against N6. Cost, checked: about the
   origin, a turn in place changes three numbers, the angle and both offsets, in one record (T4). If
   the window turns about the grid point nearest the middle, quarter turns stay exact and 400 of
   them end at the start. If it turns about the exact middle and rounds, four quarter turns move a 9
   by 10 box 2 units right and 2 down, and 400 move it 200. Any other angle costs one named rounding
   of at most half a unit each way. The window brief (step 10) must say which. Other choice: store
   the origin's place in the box as two more lengths, so a turn in place changes one number. That
   can be added later without changing what today's numbers mean; the old middle cannot.
5. **What stores a size (gap 2).** A frame, a rectangle, an ellipse, an arc and a child page store a
   size in units, apart from the six, as the lead recommends. A placement stores none: its crop is a
   box in the source's own space, and its drawn size is the crop times its scale ratios. A group and
   a free curve store none: theirs follows from what they hold. Reason: card J weakens "every object
   has a size". The old engine kept a picture's drawn size beside its crop, and a replaced picture
   of another shape was drawn into the old size, with no test (L58). Other choice: a size on every
   object. Cost: that trap, and two homes for one fact (E1).
6. **One spelling of a mirror (gap 3).** The second scale ratio is always above zero, and a mirror
   is a first ratio below zero. Whatever makes a six rewrites a second ratio below zero by changing
   the sign of both ratios and adding a half turn, which is the same placement exactly: scales 1/1
   and -1/1 at 0 degrees are stored as -1/1 and 1/1 at -180 degrees. Reason: card H supports the
   lead's (a). Both old systems could store one look two ways and sealed the two apart (L50); no
   fault was traced to it. Other choices: (b) store both as made; cost: equal placements seal as
   different (G1). (c) The old engine's two mirror marks, beside ratios kept above zero (card C, as
   corrected). Cost: T1 becomes six and two marks; both marks together still equal a half turn, so
   the same rewriting is needed; and Numbers decision 7(b), Ang 7 and N6's wording change.
7. **An object across the fold (gap 4).** It stays with its one holder however far it reaches, and
   dragging it across the fold changes only its offsets. Giving it to another page is a change of
   its own, which keeps its identity. A docket stores whether its pages face and on which side its
   first page falls; the pairs are worked out from the page order and never stored. Reason: card E
   supports the lead's (a) only by absence. Neither old system had a fold or a pair, each object
   named one page for life, and no fault was traced to that (L39). The older system refused
   anything that left its page, which D4 rules out. **This reads D2, which is ruled, as covering
   what flows or is shared,** not a single object. Other choices: (b) the docket owns it; (c) the
   pair owns it. Cost: a second kind of holder, and a drag that changes who owns a thing.
8. **What is the master docket for? A question, not a recommendation.** Section 2 says a project has
   one and gives it no job. Card E shows only what the old engine's was: the docket a project starts
   with, which could not be deleted, and not a repeated page (L36, L38). Until he says, this brief
   builds exactly that and no more. If it is the home of what every docket shares, decision 9(a)
   leans on it. If it is something else, Document needs a rule this brief does not have.
9. **Parent pages (gap 5; D5).**
   - (a) *Home.* A docket owns its parent pages, apart from its run of pages. A page points to a
     parent page of its own docket or of the master docket; the last five words stand only if
     decision 8 allows them. The lead's choice, that the project owns them, **rewords D1, which is
     ruled:** only a docket owns pages. The cards do not bear on it: the older system had no
     dockets.
   - (b) *A parent of a parent.* Allowed to any length, and a loop is refused, as the lead
     recommends. Card E weakens this: the older system refused a second level, and no fault or wish
     for more was recorded (L38). Cost of one level only: a chapter's first page cannot build on the
     plain page.
   - (c) *What a page may change.* It may hide one repeated object, by its own record, and nothing
     else at step 2. The lead adds replacing a repeated frame's text. **No card gives that any
     footing:** the older system lent shapes only, never text, and had no hiding either. Text that
     differs from page to page comes from a shown value (decision 21). Cost: a one-off running head
     needs its own parent page until a later ruling.
   - (d) Everything on a parent page repeats, text frames too.
10. **Which part stores what, and five new rules (gap 6).** Add to section 9, as the lead
    recommends: "Document stores every object and its parameters. Placement work stores nothing; it
    works out where things go." Cards H and K support it: what the old systems worked out afresh
    was never stale, and the one worked-out answer they saved was (L52, L60). Section 7 would gain:
    - **Group.** "A group holds its members in order and has its own six. A member's numbers are
      measured from the group's origin. A group stores no size, never holds itself, and holds at
      least one member." Card H shows the old way was the opposite of T3: members were measured from
      the page, the group stored nothing, and no command could move a group at all (L51).
    - **Table.** "A table belongs to its docket and is shown through frames in order, as linked text
      is. Its rows and columns have identities. A cell is named by its row and its column and holds
      text and a role." See decision 11.
    - **Footnote.** "A footnote belongs to its docket. One place in the text points to it, and the
      two are made and deleted together. Its number and its page are worked out, never stored."
      Card F: an old note's body stayed on the page first given when its mark moved (P8-559).
    - **Note.** "A note belongs to one placement and names its target in the source's own space, or
      by a name the source gives one of its parts. A note whose target is gone is kept and flagged."
      No card gives this any footing: neither old system had notes (L58).
    - **Asset.** "An asset is one set of bytes, with an identity and a fingerprint. Its name is a
      label only. The same bytes are never two assets." See decision 22.
11. **Tables.** The docket owns a table and frames show it, so a long table can later break across
    pages with nothing new saved (D2). A cell has no identity of its own. Merged cells are stored
    from the start: a cell may cover a block of cells to its right and below. Reason: the old
    engine's rows and columns had identities, and a cell was still found after rows were added and
    removed, with a test (G, L45). Neither old system stored a merged cell (P8-568, open), so that
    half has no footing. Other choice: leave merged cells out. Cost: adding them later changes what
    is saved, which section 7's closing lines warn against.
12. **What a delete does.** Three cases. A thing that is *held* goes with its holder: a page's
    objects, a group's members, a table's rows, a footnote with the place that points to it. A thing
    that is *used* cannot be deleted while it is used, and the refusal names one user: a style, a
    value, a source, an asset, a parent page. A *relation* goes when either end goes. Every delete
    hands back all it removed, so undo puts all of it back. No stored pointer ever names a missing
    thing; a note's target is the one flagged case (D15). Reason: the older system refused every
    delete of a used thing and still left pointers to things that were gone, found later as faults
    (P8-274, P8-432; E, L40). Other choice: refuse them all. Cost: its tables could only be taken
    apart backwards from the last cell (G, L45).
13. **Text outlives its frames.** A docket may own several linked texts. Deleting a frame or a page
    never deletes text: the frame leaves its text's list of frames and the text stays, even with no
    frame left. A frame may also show nothing. Reason: the old engine kept text without a frame but
    refused edits to it, and called an empty one broken (E, L37, L40); neither is needed. This reads
    "the text a docket owns" in section 2 as any number of texts. Other choice: text goes with its
    last frame. Cost: a deleted page takes the author's words with it.
14. **How text is held, and how a place in it is named.** A text is a list of paragraphs. Each
    paragraph has an identity, a role, a style and its content. A place is a paragraph and a count
    of Unicode scalar values from its start. One place may hold, instead of a character, a text
    pointer: to an inline object, a footnote, a value to show or a thing referred to, or to nothing
    (a bare mark that can carry an anchor). Reason: card I. A place counted in bytes was refused
    when it fell inside a character, and the window counted another way (L53). Marks kept beside
    the text had to be moved by every edit, and three faults lost them or left them past the end
    (P8-415 and two with no row). A pointer in the text moves with it by construction (D6). Cost: a
    place can fall inside what a person sees as one letter, such as a letter and its accent; the
    window must not stop a caret there (step 10). Counting seen letters needs Unicode's tables,
    which are outside code (H14).
15. **Typing at the edge of a format mark.** Typed text takes the format marks of the place before
    it, or at the start of a paragraph those of the place after. Pasted text that brings marks keeps
    only its own. Reason: the two old systems disagree and the owner never ruled. The older gave
    text typed at an edge no format; the newer went on in the format before, and its own comment
    says the rule was not yet ruled (I, L54). Other choice: the older rule. Cost: typing at the end
    of a bold word comes out plain.
16. **Roles (D9; the gaps file's smaller point).** Every paragraph has one role from a closed list:
    title, heading (level 1 to 6), body, list item (level 1 to 9, numbered or not), caption,
    quotation, code. A run may have a role of its own from a second closed list: emphasis, strong,
    citation, code. It is stored as a mark on the run, never read from a style or a name. Card I
    supports the first half: the older system kept a paragraph's role beside its style, and the
    newer engine's role on any run of letters was marked as debt (L55). It weakens the second: the
    older system kept a run's role on the style the run wore. Recommended on the run all the same,
    so that restyling cannot change what a thing is (G3).
17. **Styles (D13).** A style states any of a closed list of formats and may be based on one other
    style; a loop is refused. The project has one base style, which states every format, has no
    basis and cannot be deleted. Every chain of bases ends at it, so every format always has an
    answer. For each format the nearest statement wins: a format mark, then the run's own style,
    then what the paragraph itself states, then the paragraph's style, then each basis in turn.
    Reason: the older cascade made a paragraph's own format the whole answer over its style, not a
    blend, and three faults dropped a style's weight, slant or language on the way (P8-614, P8-449,
    P8-464; I, L55). Other choice: no base style. Cost: an unstated format is decided inside the
    text engine, out of sight (S1, S4).
18. **Reading order (D9).** Each docket stores one list: its linked texts, its tables, and the
    objects on its pages that are read. Each is listed at most once. A thing left off is decoration
    and is not read. Whoever makes a thing says where it goes in the list, or that it is left off.
    Reason: neither old system stored a reading order apart from the order of text, and the older
    exporter placed figures by a count it worked out itself (G, L44). Other choice: work it out
    from positions. Cost: G3 and E2 to E4 lose their footing.
19. **Values (gap 7; C1, C2).** (a) C2's "unit" becomes "unit of measure" everywhere, as the lead
    recommends. (b) A value's type is one of six: a whole number, a ratio, a decimal with an
    optional power of ten, text, a date, true or false. (c) The power of ten is a whole number from
    -999 to 999 beside an N8 decimal, so 6.02 x 10^23 is the decimal 6.02 and the power 23. (d) The
    unit of measure, the uncertainty and the count of significant figures are three separate
    fields; no change to one touches another, or the value. Card K neither supports nor contradicts
    the lead's list. No old value had a type, a unit of measure, an uncertainty, significant figures
    or a power of ten; every old value was text, on purpose, and a date was three whole numbers
    (L59).
20. **Open ruling 7, which holds up this step: may formulas use doubles?** Recommended: not at step
    2. A formula works in whole numbers, exact ratios and decimals (C3 as written), and says itself
    where it rounds: each divide of decimals and each rounding names its places and its direction
    (N3). Reason: F1 and H3 forbid double arithmetic in Document; Document may not use shape work,
    where Verity's own sine and cosine live (section 9); and an exact answer is the same on every
    machine and in a reader's browser (E6). Cost: no root, no power with a fraction, no sine, no
    logarithm, so the handout of X13 can add, scale and compare but not take a root; and an author
    must round wherever a result would pass 18 digits. If he rules yes: those functions are worked
    in strict doubles outside Document and come back as a decimal through one named rounding; the
    working out of formulas moves from Document to the door; section 9's Document row changes; and
    Val 4 to Val 8 are redrafted. Card K gives no help: no old system had a formula (L60).
21. **Numbers worked out from order.** A page number is worked out when asked for, from the page's
    place in its docket's run and the docket's first number, and is never stored. A text shows it
    through a text pointer, so a parent page's one pointer answers for each page that wears it. The
    numbers of footnotes and figures follow the same rule at the steps that show them. Reason: the
    old page and note numbers were never saved and never stale. The one saved worked-out answer, a
    contents list written into the text, stayed stale until someone asked again, and nothing did
    (P8-561, P8-310; K, L60). Other choice: store them. Cost: that fault.
22. **Assets, sources and crops (D14, D15).** (a) Document stores an asset's fingerprint as 32 bytes
    it is handed and works none out: hashing is outside code (H14), and the bytes are the save's to
    keep (step 3). (b) A source stores its natural size in units, fixed once on the way in (I5), and
    for a picture its pixel counts. (c) A crop is a box in units in the source's own space. (d)
    Replacing a source keeps the source's identity, so nothing that points at it changes. Each crop
    is kept where it still lies inside, cut to the part inside otherwise, and set to the whole when
    nothing is left; the change lists every placement and which of the three happened. Reason: card
    J. The old engine's crop in pixels was kept as the same numbers on a new picture, with no
    review. The older crop, a share of the picture written to four decimals, could be saved in a
    form its own reader refused (P8-357). An older replacement made a new asset and missed the
    shapes that used the old one. Neither system ever read a picture's resolution (L56 to L58).
    Other choices for the crop: whole pixels, or exact shares. Cost: pixels point at another part
    when the same picture comes back at another resolution, and shares do when its shape changes.
23. **Limits that are choices.** Each can be widened later without stranding a document.

    | Thing | Limit | Where the number comes from |
    |---|---|---|
    | A name, an anchor, a unit of measure | 1 to 200 Unicode scalar values | Old docket name (E) |
    | A description, a note's text, a text value | 0 to 4,000 scalar values | Old field limit (K) |
    | A paragraph | 0 to 1,000,000 places | A choice |
    | A table | 1 to 65,536 cells | Old engine (E, G) |
    | The points of one curve | 2 to 65,536 | Old limit was 4,096 (G) |
    | Extension data on one thing | 64 items of 16,777,216 bytes each | A choice |
    | A formula | 1 to 1,024 operations | A choice |
    | A docket's first page number | 1 to 999,999 | Old limit was 9,999 (K) |
    | A picture's pixel count, each way | 1 to 2,147,483,647 | A choice |
    | A date's year | 1 to 9,999 | Old range was 1900 to 2999 (K) |
    | A page's side | 1 unit to the largest length | Old engine: above nothing (E) |
    | Depth of nesting; length of a chain | No limit of its own (Grp 5) | D3 |

24. **New terms for section 2, and guide wording that would follow.** Terms: *identity* (decision
    1); *holder*, the one thing an object sits in; *own space*; *paragraph*; *text pointer*; *base
    style*; *unit of measure*; *facing pages*, two pages of a docket shown side by side. Wording:
    D2, D11 and D13 (decision 1); the reading of D2 (7); D5 (9); section 9 and five new rules (10);
    D9 (16, 18); C2 and a rule for a value's types (19); T1's order and fixed point (3, 4); section
    2's "linked text" (13). The brief writer may not edit the guide.

25. **The twelve new gaps from the blind read of the guide (triage A to L).** Each is proposed.
    - **A. Which part combines the levels.** Take the triage's wording for section 9: "Document
      stores each level's six and never combines them. Shape work combines levels (step 7);
      placement work asks it to (step 9)." This brief already needs no matrix (Six 1).
    - **B. Text outside the linked text.** Choice (a), with one change: a docket owns one or more
      linked texts; a cell and a footnote each own their text; all text has one stored form (Txt
      1). The change: a caption is not a text of its own but a paragraph, in any text, tied to its
      figure by a relation (Rel 1), because D11 makes a caption a relation. Other choice: (b) one
      linked text to a docket. Cost: a sidebar needs a docket of its own. See decisions 13, 14.
    - **C. Does a placement sit in a frame?** Choice (c), in the words of (a): a placement is an
      object on the page in its own right, with its six, and its crop is its box (decision 5). A
      frame shows text or a table and has its own six, as every object has. Section 2's "or a
      picture" is struck, and T3 lists every kind in the table of 4.4. Reason: the old engine held
      a picture two ways at once, a crop and a fit, and they went out of step (J, L57, L58). Other
      choice: (b) a picture frame holding a placement. Cost: two sixes and two boxes for one
      picture.
    - **D. Open 7 against ruled F1.** Choice (a): close open 7 as answered by F1. Decision 20
      recommends the same answer; this makes it a closing, not a new ruling. If he chooses (b), F1,
      F2 and H3 carry "open 7" until he rules, and a yes adds a fifth job to F2.
    - **E. The equation.** Choice (a), with no new kind of object. An equation is a group of
      ordinary objects, which is its rendition (O5), with a description (D10) and two items of
      extension data: its source, as text the core does not read, and the name of its notation. It
      sits in a line through a text pointer, or on the page. Its size is its rendition's, worked
      out by shape work (T7), never stored. An outside item makes the rendition (step 12). Cost: at
      step 2 an equation can be held, moved, cited and numbered, but not made. Choice (b), a
      structure the core understands, would make open 8 hold up step 2; (a) does not.
    - **F. What a formula is written in.** Choice (a): a fixed form of Verity's own, stored as a
      structure and worked out by Document (Val 3 to Val 6). No new open ruling is then needed.
      Other choices: (b) text in a grammar; cost: Document must read text, and one formula has
      many spellings (G1). (c) The script language; cost: against "kept apart" in section 12.
    - **G. "Typed" extension data.** Take the triage's wording for D8. Obj 5's "type name" is then
      two names, the package's and the one the package gives that kind of data. Document stores
      and compares them and never checks them against the bytes.
    - **H. Numbering, and a rendition's stored form.** Numbers: choice (a), worked out and never
      stored (decision 21). Renditions: take the triage's rule, "A rendition is stored as paths,
      text and pictures that ordinary Verity draws, with its size in units", but without the last
      six words: a stored size would be a worked-out result beside the thing it measures (T2).
    - **I. A synthetic docket's split.** Take the triage's wording for P2: the split is never
      saved. Document then stores nothing for it, at step 2 or at step 16. If he wants the author
      to set a split, open 12 holds up step 2 and this brief gains a field on the docket.
    - **J. "Object", "child", "description".** Take the three lines, with two changes that follow
      decisions 11 and 25C: a table is not an object (a frame shows it), and "an inline object" is
      any object whose holder is a text pointer. The question left open there is answered by Idn
      2: identity goes to every thing listed, not only to objects.
    - **K. One word for one sense.** Take all of it. This brief already writes "placement" only in
      D14's sense and "place" for where a thing sits, "view" only for a source's, "role" only for
      D9's, and "format" only for text.
    - **L. The depth of nesting.** Choice (a), with the triage's placeholder of 64 replaced: no
      limit, a thing that would hold itself is refused at any distance (Grp 5, Obj 4), and the
      tests nest 100,000 deep, because a walk that crashes at depth is the fault to catch (H7).
      Other choice: (b) a fixed limit. Cost: D3's "any depth" is narrowed.

## 2. Where this brief leans on the unruled Numbers brief

| Numbers decision | What here leans on it | If he rules the other way |
|---|---|---|
| 1: N8 decimals | Value types; the power of ten (19) | Decimal values wait for another rule |
| 2: a length's reach | Offsets, sizes, crops; identity's top copies it | They widen; it stays |
| 3: a ratio's limits | Six 3 changes a ratio's sign; it must fit | One value could be refused |
| 5: a closed list of causes | Needs two causes added: formula, shown value | Nothing to add |
| 7: a flip is a ratio below zero | Decision 6 | Its choice (c): two marks beside the six |
| 8, 10: one child grid, own type | A child page stores one of two grids (Grp 6) | A count instead |
| 12: an angle's range | The half turn Six 3 adds has one spelling | Same rule, other numbers |
| 13: a skew's type and range | Six 2 | Six 2 follows |
| 14: a door from a double | Nothing: Document never takes a double (F1) | Nothing |

## 3. What the part holds, and what it does not

**Holds** (section 9; section 7; C1 to C4): the project and its facts (D12); dockets, pages and
parent pages; objects with their six, order and nesting; texts with paragraphs, styles, format marks
and roles; text pointers; relations, anchors and descriptions; tables; assets, sources, placements,
crops and notes; extension data; values and formulas; the reading order; the counter; the one list
of broken states and the check for them; and the part's one list of refusals (H7). **Uses** Numbers
only, and no outside code (H8, H14). It computes in whole numbers only (F1, H3).

**Each change is Document's own.** A change takes a document and gives back the changed document, or
a refusal. The door (step 4) only carries changes, groups them and runs them in trial (G2, R7).

**What a record will need to name (R2).** Document writes no record; Record is step 3. For every
change it hands back what Gen 4 lists, so Record never has to look inside a change to learn what it
touched. A run of text is named by a paragraph's identity and a range of places.

**Not in this part, and why:**

- Records, the journal, seals, the save file, snapshots, bursts, and the bytes of an asset: Record
  (R1 to R12). Repairing a damaged document is Record's too (R9); Document only names what is
  broken.
- Matrices, combining the levels of nesting, outer boxes, baking, and any turn that is not stored
  as it stands: shape work (T5, T7). Document never knows where a turned thing's edges are.
- Which lines, rows, footnotes and inline objects land in which frame, and where facing pages sit:
  placement work and the text engine (S6, section 9). None of it is stored (decision 10).
- The selection, the camera, snapping, guides, a drag before release, quick answers: the window
  (T4, P3). Fingerprints and hashing: outside code, by ruling (H14).
- Grouped edits and trial runs: the door. Importing and exporting: outside items (section 13).

## 4. The behaviour

Statements are numbered so a case can cite them. Names of types and changes are the planner's; a
new term goes into guide section 2 first (H10).

### 4.1 Every change

- **Gen 1.** A change is checked whole before anything is altered. A refused change leaves the
  document exactly as it was, the counter too (R10; F, L41).
- **Gen 2.** A change has three outcomes. *Done.* *Nothing to do*, when the document would stay as
  it is; this gives nothing to record (H, P8-199). Or a *refusal*: a returned value with a short
  fixed name, which also names the thing in the way (R10, standard section 6).
- **Gen 3.** After a change that is done, none of the broken states of 4.13 holds (R9, X8).
- **Gen 4.** A change that is done hands back: each thing it wrote, and each thing it read to
  decide, by identity, down to the object or to the paragraph and range of places; each identity it
  made and each it removed; and its reverse change (R2, T6).
- **Gen 5.** The reverse change, applied next, gives back the earlier document exactly: every
  number, every order, every identity. Only the counter stays where it was (R3, T6, X10).
- **Gen 6.** Equal documents are stored the same way. Every order is a stored list, format marks are
  in normal form (Fmt 3) and a six has one spelling (Six 3). Two documents are compared by their
  stored whole numbers and text, never by a double (G1, H4).
- **Gen 7.** No change takes or hands back a double, and none rounds, outside Val 6 and Val 8 (F1,
  H3, N3).
- **Gen 8.** A thing is always named by its identity. A place in an order only says where a thing
  goes, and is checked against the count: place 3 in an order of 2 is refused (F, L42).

### 4.2 Identity (decisions 1 and 2)

- **Idn 1.** The counter starts so that the first identity is 1. Each thing made takes the next
  whole number. At 9,007,199,254,740,991 the next making is refused; nothing wraps (H7; E, L36).
- **Idn 2.** Things with an identity: a docket, a page, an object, a linked text, a paragraph, a
  text pointer, a table, a row, a column, a footnote, a note, a style, an asset, a source, a value
  and a relation. One counter serves them all, so no two things of any kind share one (F, P8-438).
- **Idn 3.** An identity is never handed out twice: not after a delete, a reverse change, or a
  reverse of that (R4, X8).
- **Idn 4.** A thing keeps its identity through a move, a change of holder or of page, a change of
  order, a rename, a change of style or role, grouping and dissolving, and a source's replacement.
- **Idn 5.** A copy has a new identity for the thing and for everything it holds. Pointers between
  the copied things point at the copies; pointers out of them are kept. A copy has no name and no
  anchor. Everything else is equal, extension data byte for byte (D8; G, L48).
- **Idn 6.** A reverse change may put a thing back under its old identity. That is taken only for
  an identity at or below the counter and not in use. The thing returns to its old place in every
  order, with its relations and marks (F, P8-277).
- **Idn 7.** Naming an identity that is not in use, or that belongs to another kind of thing, is a
  refusal.

### 4.3 The project, dockets and pages (D1, D2, D4, D5, D12)

- **Str 1.** A new project holds one master docket with no pages, one base style, and its facts: a
  title, an author and a language, each a text that may be empty. The master docket is never
  deleted (decision 8).
- **Str 2.** A docket has a name, unique among dockets; its run of pages, in order; its parent
  pages; its linked texts, tables and footnotes; its reading order; whether its pages face, and
  whether the first falls on the left or the right; and its first page number. A docket is deleted
  only when it holds nothing.
- **Str 3.** A page belongs to exactly one docket: in its run, once, or among its parent pages. It
  has a width and a height, each above zero, and its objects in order (Obj 2).
- **Str 4.** A page may point to one parent page, of its own docket or of the master docket. A
  parent page may point to another. A page that would reach itself by following these pointers is
  refused, for loops of one, two or more pages (D5). A parent page is not deleted while a page
  points to it.
- **Str 5.** A page may list objects of the parent pages it reaches as hidden on it. Changing its
  parent removes the entries that no longer apply, and lists them (Gen 4).
- **Str 6.** Deleting a page deletes its objects and lists them. Each of its frames first leaves
  the list of the text or table it showed; no text, table or footnote is deleted (decision 13).
- **Str 7.** Moving a page within its run changes that order and nothing else: no list of frames,
  no reading order (E, L37).

### 4.4 Objects (D1, D4, D6, D7, D8, D10)

| Kind | Stores, beside its six | May hold |
|---|---|---|
| Frame | A size | Shows part of one linked text or one table, or nothing |
| Placement | Its source and a crop | Notes |
| Rectangle, ellipse, arc | A size; a corner radius; start and sweep angles | Nothing |
| Line, free curve | Its points, in order, each with its kind | Nothing |
| Group | Nothing | One or more objects, in order |
| Child page | A size and its grid | Objects, in order |

- **Obj 1.** An object has exactly one holder: a page, a group, a child page, or a text pointer (an
  inline object, D6).
- **Obj 2.** A page, a group and a child page each keep one list of the objects they hold, from back
  to front. Each object is in its holder's list exactly once (G, L44).
- **Obj 3.** No change is refused because an object lies off its page, across the fold, or is larger
  than the page. No change moves, cuts or shrinks one for that reason, and shrinking a page under an
  object changes only the page (D4; E, L39).
- **Obj 4.** Giving an object to another holder keeps its identity, takes the place in the new
  order and the offsets the caller states, and changes nothing else. It is refused when the object
  would hold itself, or when a frame would leave the docket of the text or table it shows.
- **Obj 5.** Extension data is a list of items on any thing with an identity. Each item has a type
  name (two names, decision 25G), unique on that thing, and bytes. No change reads or alters the
  bytes (D8, F6, O4).
- **Obj 6.** Any thing with an identity may carry one anchor, a name unique among anchors, and one
  description (D10). A name has no control character and no space at either end; one that has is
  refused, never trimmed.
- **Obj 7.** A curve's kinds are a closed list: straight line, quadratic curve, cubic curve, arc of
  an ellipse, and spline with its degree, weights and knots as given. Points are in units in the
  object's own space. No change of Document turns one kind into another or moves a point it was not
  asked to move (D7; G, L47). Baking arrives as a change that carries the earlier shape (T5, T6).
- **Obj 8.** A corner radius is stored as asked, from zero up, even when larger than the box allows;
  what is drawn is shape work's (G, P8-89).

### 4.5 The six (T1 to T3, N4 to N6; decisions 3 to 6)

- **Six 1.** An object stores two offsets, two scale ratios, an angle and a skew, with the meaning
  of decision 3, and nothing worked out from them: no matrix, no outer box, no place on the page
  (T1, T2, T7; H, L52).
- **Six 2.** Offsets are any lengths, below zero too. A scale ratio of zero is refused. The angle
  and the skew keep the ranges Numbers gives them.
- **Six 3.** The second ratio is stored above zero. A six made with it below zero is stored with
  both ratios' signs changed and a half turn added, the angle coming back into range (Ang 4): scales
  -2/1 and -3/1 at 90 degrees are stored as 2/1 and 3/1 at -90 degrees. Mirroring top to bottom
  twice gives the first six again (G1, X10).
- **Six 4.** A change sets the six whole. Setting them changes no other stored number of the object,
  of what it holds, or of its holder (T2, T3).
- **Six 5.** Inside a child page on the child grid, offsets, sizes and points are counts of child
  steps; elsewhere they are lengths. Nothing mixes the two (N7; Numbers decision 10).

### 4.6 Groups and child pages (T3, D3, N7)

- **Grp 1.** A group is made from objects that share a holder. Members keep their identities and
  their order among themselves; the group takes the place of its front member. The caller states
  the group's offsets; each member's offsets are reduced by exactly those; the group's ratios are
  1/1 and its angle and skew zero. A result out of range is a refusal (Gen 1).
- **Grp 2.** Dissolving a group whose ratios are 1/1 and whose angle and skew are zero adds its
  offsets back and puts the members in its place in the order. Grouping then dissolving gives each
  member its first numbers and place exactly (X10; H, L51).
- **Grp 3.** Dissolving any other group is baking (T5): the change carries each member's new six,
  which shape work supplies from step 7. Document stores them and does not work them out.
- **Grp 4.** A group holds at least one member. Deleting or removing its last member is refused.
- **Grp 5.** Groups and child pages nest to any depth (D3). No thing holds itself, at any distance.
  No walk through nesting, parents, bases or formulas uses the machine's own stack, so depth alone
  cannot crash the program (H7).
- **Grp 6.** A child page has a size and one of two grids, the unit grid or the child grid, and
  holds objects as a page does. Its own six are on its holder's grid.

### 4.7 Text (D1, D6, D9, S1, S5; decisions 13 to 15)

- **Txt 1.** There are three kinds of text: a docket's linked text, a table cell's and a footnote's.
  Each holds one or more paragraphs in order. Deleting the last paragraph is refused.
- **Txt 2.** A paragraph's content is 0 to 1,000,000 places. A place holds one Unicode scalar value
  or one text pointer. Refused as characters: U+0000 to U+001F except the tab, U+007F to U+009F, and
  U+2029. A line feed is never stored; the caller splits the paragraph (I, P8-190).
- **Txt 3.** A place in a paragraph of n places is a count from 0 to n. A letter followed by a
  combining accent is two places. A range runs from one place up to a later one.
- **Txt 4.** Inserting moves every later place up by the count inserted. Plain text takes the marks
  of decision 15: after "ab" in bold, a "c" inserted at place 2 is bold; at place 0 it is bold; in
  an empty paragraph it has none. Text inserted with its own marks keeps exactly those.
- **Txt 5.** Deleting a range removes its places. A mark inside it goes; a mark reaching in is cut
  back; a mark after it moves down; equal marks that now touch become one. Each text pointer in the
  range goes as Txt 8 says. All of it is listed, and the reverse change restores it (I, P8-269).
- **Txt 6.** Splitting a paragraph at a place gives two. The first keeps the identity. The second
  gets a new one and the same role, style and stated formats. A mark across the cut becomes two; a
  text pointer stays with its place. Joining is the reverse and removes the second identity (I,
  P8-272).
- **Txt 7.** A linked text lists its frames in order. A frame is in at most one such list, once.
  Every frame in it sits on a page or parent page of the text's docket, at any depth of nesting.
  Deleting a frame closes the list round it (E, L37).

| Txt 8: a text pointer to | Holds | When its place is deleted |
|---|---|---|
| An inline object | The object (it is its holder) | The object is deleted with it |
| A footnote | The footnote | The footnote is deleted with it |
| A value to show | The value or the page's number (Val 9); how to show it | Only the pointer goes |
| A thing referred to | Nothing; a relation names the thing | The relation goes with it |
| Nothing (a bare mark) | Nothing | Only the pointer goes |

- **Txt 9.** A footnote's own text holds no pointer to a footnote, and a frame is never an inline
  object in a text it shows: both would be loops, and are refused.

### 4.8 Styles, format marks and roles (D9, D13; decisions 16 and 17)

- **Fmt 1.** Formats are a closed list. For a run: font family (a name), size (a length above
  zero), weight (1 to 1,000), slant (upright or slanted), language (a tag of 0 to 35 characters).
  For a paragraph: alignment (start, end, centre, justified); leading (a length above zero); start,
  end and first-line indent (lengths; only the first-line indent may be below zero); space before
  and after (lengths, not below zero); hyphenation (on or off). Step 8 may add to the list (S1).
- **Fmt 2.** A style has a name, unique among styles, the formats it states, and at most one basis.
  The base style states every format and has no basis. A basis that would lead back to the style is
  refused, for loops of one, two or more styles (I, L55).
- **Fmt 3.** A format mark is one format, a run's style or a run's role, on a range of one
  paragraph. Marks are kept in one normal form: no empty range, none past the paragraph's end, no
  two marks of one kind overlapping, equal marks that touch joined into one, and all in a fixed
  order. So one look has one stored form (G1; I, L54).
- **Fmt 4.** The answer for a format at a place is the first statement found in this order: a
  format mark; the run's style and its bases; the paragraph's own statement; the paragraph's style
  and its bases, ending at the base style. Every format has an answer at every place (X8).
- **Fmt 5.** Changing what a style states writes the style and nothing else. Text that points to it
  is not rewritten; its answers change (D13).
- **Fmt 6.** A style is not deleted while a paragraph points to it, while a run's mark points to
  it, or while it is a basis; the base style never. The older check looked at paragraphs and bases
  and missed runs (I, L55).
- **Fmt 7.** Every paragraph has exactly one role from the list of decision 16. A run's role is a
  mark. Changing a style or a format never changes a role, and the other way round (G3).

### 4.9 Relations (D11, D15)

- **Rel 1.** A relation has an identity, a kind and two ends, each named by identity. The kinds are
  a closed list: *caption of*, from a paragraph to an object or a table; *heads*, from a cell to a
  row or a column of its table; *cites*, from a text pointer to any thing with an identity.
- **Rel 2.** No change to either end alters a relation, short of deleting the end: not a move, a
  change of page or holder, a change of order, text typed in the paragraph, or a source's
  replacement (D11, D15).
- **Rel 3.** Deleting either end removes the relation and lists it; the reverse change restores it.
- **Rel 4.** Refused: an end that is not in use or is of the wrong kind; an end related to itself;
  a second relation of the same kind between the same two ends.

### 4.10 Tables (decisions 10 and 11)

- **Tbl 1.** A table has its columns in order, each with an identity and a width above zero, and
  its rows in order, each with an identity. Rows times columns is from 1 to 65,536: 256 by 256 is
  taken and 257 by 256 is refused.
- **Tbl 2.** For each row and column there is exactly one cell. It holds a text (Txt 1), a role
  (data, row header or column header), and how many cells it covers across and down, each at least
  1.
- **Tbl 3.** A row or column is added at a stated place and gets a new identity. No other identity
  changes, so a cell named by its row and column before is the same cell after (G, L45).
- **Tbl 4.** Deleting a row or column removes its cells' text and the relations that end there, and
  lists them. Refused: the last row or the last column; a row or column that a merged block
  crosses.
- **Tbl 5.** A cell may cover a block only when the block lies inside the table, overlaps no other
  block, and every other cell in it holds one empty paragraph.
- **Tbl 6.** A table lists its frames as a linked text does (Txt 7). Row heights, and which rows
  show in which frame, are never stored (G, L44).

### 4.11 Assets, sources, placements and notes (D14, D15, O6; decision 22)

- **Fig 1.** An asset has an identity, a fingerprint of 32 bytes, a count of its bytes and a name.
  A second asset with a fingerprint already held is refused, and the refusal names the one held (J,
  P8-54). Two assets may share a name.
- **Fig 2.** A source has an identity, one asset, a view (a name, which may be empty), a natural
  width and height in units, each above zero, optional pixel counts, and a list of names for its
  parts, unique within the source. An asset is not deleted while a source uses it, nor a source
  while a placement shows it.
- **Fig 3.** A placement shows one source. Its own space is the source's: the origin is the top-left
  corner of the natural size. Its crop is a left, a top, a width and a height in units, the last
  two above zero, lying inside the natural size.
- **Fig 4.** Changing a crop changes the crop and nothing else, so what still shows stays where it
  was on the page. One source may have many placements; a change to one never alters another (D14).
- **Fig 5.** Replacing a source's asset, natural size, pixel counts and part names keeps the
  source's identity and every placement's six, relations and notes (D15). For a source 21,945,600
  by 14,630,400 units and a crop of left 7,315,200, top 0, 14,630,400 by 14,630,400: a new size of
  14,630,400 by 14,630,400 cuts the crop to 7,315,200 wide; a new width of 7,315,200 leaves
  nothing, so the crop becomes the whole new size. The change lists every placement as kept, cut or
  reset.
- **Fig 6.** A note has an identity, a text, and a target: a point or a box in the source's own
  space, or one of the source's part names. It is held by its placement and deleted with it.
- **Fig 7.** Whether a note's target is gone is worked out when asked and never stored: a part name
  the source no longer lists, or a point or box no longer inside its natural size (D15).

### 4.12 Values and formulas (C1 to C4; decisions 19 to 21)

- **Val 1.** A value has an identity, a name unique among values, a type, and either data or a
  formula. It may carry a unit of measure, an uncertainty not below zero, and a count of
  significant figures from 1 to 18 (C2).
- **Val 2.** The types are those of decision 19. A whole number is from -(2^63 - 1) to 2^63 - 1. A
  date is a real day of the calendar. As stored, 1.20 x 10^3, 1.2 x 10^3 and 1200 are three
  different values; comparing by amount is a separate, exact question (N8).
- **Val 3.** A formula is stored as an instruction: a tree of operations from a closed list, over
  values named by identity and constants. The list: add, subtract, multiply, divide, change sign,
  round, compare, choose one of two, and, or, not, and the named moves between whole number, ratio
  and decimal. Its answer is never stored and is never in what a change wrote (C4).
- **Val 4.** A formula is checked when it is set. Refused: an operation whose inputs have the wrong
  types, since no type is changed unsaid (H5); a formula that would read its own value at any
  distance (loops of one, two or more); more than 1,024 operations.
- **Val 5.** An answer is worked from the stored document alone, so the same document gives the same
  answer everywhere. It is a value, or a refusal that names its first cause: a divide by zero, or a
  result that will not fit. A refused answer leaves the document sound (C9).
- **Val 6.** A formula rounds only where it says: a divide of decimals, a move from ratio to
  decimal and a rounding each carry their places and direction, and are named roundings (N3, C3).
  Add, subtract and multiply are exact or refused: 1.20 times 1.2 is 1.440.
- **Val 7.** A value is not deleted, and its type not changed, while a formula reads it or a text
  pointer shows it, when that would leave either without a sound input.
- **Val 8.** A text pointer to a value stores how to show it: a count of places or of significant
  figures, and a direction. Showing is a named rounding and never alters the value: 20.695475 shown
  to two places is 20.70, and the value is still 20.695475 (Numbers card D, L32).
- **Val 9.** A page's number is its place in its docket's run, counted from the docket's first
  number: with a first number of 5, the third page is 7. It is worked out when asked.

### 4.13 The states that count as broken (R9, X8)

No change may leave one behind (Gen 3). One check walks every kind of thing and hands back every
broken state it finds, each with a fixed name and the identity involved (X2; E, L40).

- **Brk 1.** Two things with one identity; an identity of zero, or above the counter.
- **Brk 2.** A thing with no holder or owner, or with two.
- **Brk 3.** A pointer to a thing that is not there: a style, a basis, a parent page, a source, an
  asset, a value, a frame in a list, a hidden object, either end of a relation.
- **Brk 4.** A thing that reaches itself: by holding, by parent pages, by bases, by formulas.
- **Brk 5.** An order that does not hold each of its members exactly once.
- **Brk 6.** A frame in two lists or twice in one, or on a page of another docket than its text's.
- **Brk 7.** Two names that must differ and do not; a name that is not allowed.
- **Brk 8.** Format marks out of normal form. A text with no paragraph.
- **Brk 9.** A six with its second ratio at or below zero, or a ratio of zero. A size, a width or a
  crop not above zero. A crop outside its source.
- **Brk 10.** A table without exactly one cell for each row and column; merged blocks that overlap.
- **Brk 11.** A group with no member. A project without its master docket or its base style.
- **Brk 12.** A formula that Val 4 would refuse. A number outside a limit of decision 23.

### 4.14 Refusals

Each row is one fixed name. The names are published (standard section 9).

| Cause of refusal | Met in |
|---|---|
| No such thing, or a thing of another kind | Every change that names a thing (Idn 7) |
| The identities are used up | Making anything (Idn 1) |
| An identity that cannot be put back | A reverse change (Idn 6) |
| A place in an order that is out of range | Every order (Gen 8) |
| A name that is not allowed; a name already taken | Dockets, styles, values, anchors, part names |
| A size not above zero | Pages, sizes, crops, column widths |
| A scale of zero | Six 2 |
| A Numbers refusal, passed on under its own name | Grp 1, Grp 2, formats, values |
| A thing would hold or reach itself | Obj 4, Grp 5, Str 4, Fmt 2, Val 4, Txt 9 |
| Still in use, naming one user | Styles, values, sources, assets, parent pages |
| The master docket; the base style | Str 1, Fmt 6 |
| A docket that still holds something | Str 2 |
| The last member, paragraph, row or column | Grp 4, Txt 1, Tbl 4 |
| Another docket's | Obj 4, Str 4, Txt 7 |
| A frame that already shows something | Txt 7, Tbl 6 |
| A place in text out of range; a character not allowed | Txt 2 to Txt 6 |
| A table too large; a merge not allowed; a merged block in the way | Tbl 1, Tbl 4, Tbl 5 |
| A crop outside its source | Fig 3 |
| Bytes already held as an asset | Fig 1 |
| A relation not allowed | Rel 4 |
| A formula of the wrong types, in a loop, or too long | Val 4 |
| Too many or too long | Each limit of decision 23 |

## 5. The four questions (A6), and one editing session (A7)

1. **What goes in the journal?** Document writes no record. Every change hands back what a record
   must name (Gen 4): what it wrote and read, the identities it made and removed, and the earlier
   values, as its reverse change. Never in a record: a formula's answer (C4), a page number, an
   outer box or a combined matrix (T7), a note's "target gone", or anything else worked out.
2. **Where does it round?** Nowhere in what it stores: every change to structure, place, text or
   crop is exact or refused. It rounds only where a formula says so (Val 6) and where a value is
   shown (Val 8), each a named rounding. A turn in place rounds at the window, on release (T4).
3. **What shows before it settles?** Nothing. A change finishes at once or is refused, and an
   answer is exact whenever it is asked for. A drag stores nothing until release (T4); a quick
   answer is the window's own (P3).
4. **What does its cache depend on?** There is none, and no stored result (Six 1, Val 3, Val 9,
   Fig 7). A later part's cache of anything read from a document depends on exactly the things read,
   by identity; Gen 4 gives what each change wrote. Two old faults were a cache whose key left out
   a format that the page used (I, P8-228, P8-233).

**A7.** The author touches this part's things all day. The window is step 10, so "sees" below is
what it will draw from this state. Identities are in brackets. A new project holds the master
docket [1] and the base style [2].
Each step gives what the author does, what he sees, and what the document then holds.

1. **Makes an A4 page.** Sees one sheet. Holds: page [3], 30,240,000 by 42,768,000 units, first in
   the run of docket [1].
2. **Draws a frame 100 by 50 mm, 20 mm in from the left and the top.** Sees an empty box. Holds:
   frame [4] on [3], offsets 2,880,000 and 2,880,000, size 14,400,000 by 7,200,000, ratios 1/1,
   angle and skew 0.
3. **Types "Hello".** Sees the word in the box. Holds: linked text [5] with paragraph [6] of 5
   places, role body, the base style; [5] lists frame [4] and joins the reading order.
4. **Places a picture of 1,800 by 1,200 pixels at 300 to the inch, at half size, 80 mm down.** Sees
   the picture, 3 by 2 inches. Holds: asset [7]; source [8], 21,945,600 by 14,630,400 units;
   placement [9] with offsets 2,880,000 and 11,520,000, ratios 1/2 and 1/2, crop the whole.
5. **Crops off the left third.** Sees the right two thirds, not moved. Holds: the crop of [9] is
   left 7,315,200, top 0, 14,630,400 by 14,630,400. Nothing else changes; the left edge of what
   shows is 6,537,600 units in.
6. **Groups the frame and the picture.** Sees one selection box. Holds: group [10] on [3], offsets
   2,880,000 and 2,880,000; [4] is now at 0 and 0, and [9] at 0 and 8,640,000.
7. **Types 15 degrees for the group.** Sees both turn about the group's corner. Holds: the angle of
   [10] is 15,000,000,000 nanodegrees. No member changes.
8. **Undoes.** Sees both upright again. Holds: the angle of [10] is 0, by the reverse change. The
   counter stays at 10.

Each step is one change, or one grouped edit made by the door (R7); steps 3 and 4 make several
things. Turning the group by its handle, about its middle, would also change its two offsets, with
one named rounding at the window (decision 4).

## 6. The look-backs, written in (A5)

Each line gives the old facts used, the trap, and the test that should catch it here.

- **E: L36.** The old engine's docket was a label each page pointed to; a docket's pages need not
  stand together in the one page order; no page listed its objects. Older identities were 32-bit
  counts added with no check: a wrap in one build, a panic in the other. The old engine refused at
  2^53. Here: Str 2, Str 3, Idn 1. Test: making a thing at the top is refused and the counter stays.
- **E: L37.** Text was kept above the pages and the order of frames was its own list. The older
  system refused to delete a frame in a list; the newer closed the list up and kept the text. One
  older text could be put in two lists unrefused, and readers took the first found. Tests: Txt 7;
  delete a page and find its text whole (Str 6).
- **E: L38.** Parent pages: one level, shapes only, no hiding, a worn parent not deleted; none in
  the old engine. Tests: Str 4 for loops of 1, 2 and 3; a worn parent's delete names a wearer.
- **E: L39.** The older system refused a frame that left its page, and its importer cut objects to
  the page; the newer kept them and called that debt. Test: Obj 3.
- **E: L40.** The old whole-document check was not run on opening, and never looked at shapes
  though it had a name for a broken one. Tests: for every kind of thing and every row of 4.13, a
  document built broken is caught by name (X8); a planted fault that skips one kind is caught (X6).
- **F: L41, L42.** One block identity in two texts became one element on export (P8-438). Sixteen
  places found a page by its place in a list, and one wrote to the wrong page (P8-241). Ungroup sent
  place -1 (P8-595). A copy of a group of three stopped at the third (P8-596). A picture's bytes
  changed under one identity, because nothing named the fingerprint (P8-770). Tests: Idn 2, Idn 3,
  Gen 8; delete the middle of three stacked objects and reverse (Idn 6); copy groups of 3 and 300
  members (Idn 5); Fig 1.
- **F: L43.** The older system stored a caption on its figure and a reference as a mark; it worked
  out a header's rows, a footnote's number and its page. Test: Rel 2 and Rel 3, for every kind.
- **G: L44.** The old engine stored no order from back to front; its painter put shapes under
  pictures under text. A saved slot naming two kinds was read as the first (P8-641). It checked a
  shape's far edge but forgot a frame's. Tests: Obj 2; Gen 5 for a change of order.
- **G: L45.** Tests: Tbl 3 after adding and deleting rows and columns; Tbl 4; Tbl 5.
- **G: L46.** Neither old system had an object in a line of text. Tests: a text pointer moves with
  typing before it; Txt 5 and its reverse for each row of Txt 8.
- **G: L47.** The older system stored an ellipse as four curves from the start, and a combining of
  shapes cut every curve into 12 straight pieces. The old engine's importer turned drawings into
  pictures. Test: for every change and every kind of curve, kind and points are unchanged (Obj 7,
  X8).
- **G: L48.** No old object carried extra data. The older copy rebuilt a shape from a list of
  fields and left two behind. Tests: Idn 5 for every kind; Obj 5 after every kind of change.
- **H: L49, L50; Numbers card C as corrected.** Decisions 3, 4 and 6. Tests: Six 2, Six 3. The move
  from 0 to minus zero that cost a record (P8-199): Gen 2.
- **H: L51.** Tests: Grp 1, Grp 2, Six 4 for every member. An importer that walked groups twice
  brought 30 picture frames in as 38, and adding a group's offsets a second time put a child 708
  points off the page: the importer brief (step 12) needs Grp 1's rule.
- **H: L52.** No old fault came from a stored matrix, because none was used. A stale cache did once
  show a table's second column at 52.3825 points instead of 157.6175 (P8-487). Test: Six 1.
- **I: L53, L54.** Tests: Txt 3 to Txt 6, Fmt 3. Undo of a deleted paragraph dropped its marks
  because its reverse named six fields by hand (P8-269); a split dropped them too (P8-272). Test:
  Gen 5 for every kind of change, each on a thing that carries every field (X8).
- **I: L55.** Tests: Fmt 2 for loops of 1, 2, 3 and 1,000 styles (the older suite tried only a loop
  of one); Fmt 4, Fmt 6, Fmt 7.
- **J: L56 to L58.** Decision 22. Tests: Fig 1 to Fig 7. A picture file that asks for a turn was
  drawn unturned into a place made for it turned (P8-746): a source's size is as shown, after any
  such turn, which the importer brief owes.
- **K: L59, L60.** Old values to merge in were plain characters in the text, a name between braces,
  and one with no match went to print unflagged. A list worked out in passes stopped after 5
  without settling. Tests: Val 3 to Val 9; a shown value follows its value's rename.

**Answered "not found", so not asked again:** a parent page, a fold or a pair of facing pages in the
old engine; hiding or changing one repeated thing (L38, L39). A group in the old engine; cut or
paste of objects; a caption, a reference or a footnote in the old engine (L42, L43). An object in a
line of text; a merged cell; a command to add a row in the older system; extra data on an object;
an arc, a circle or a spline as a kind (L45 to L48). A stored scale or skew; a flip on an older
shape; a rule joining two spellings; a command that moves, scales or turns a group; a limit on
depth; a measured drift (L49 to L52). A lasting place in the old engine's text; a style in it; a
format stored twice (L53 to L55). Reading a picture's resolution; a view of a replacement before
and after; a mark drawn over a picture (L57, L58). A typed value, a unit of measure, an
uncertainty, significant figures, a power of ten, a formula, a figure number (L59, L60).

## 7. Proofs this part owes

**Rules that apply at step 2:** X1 to X10 and X12; each case cites its rule and its statement here.
X11 does not apply: the part does no double arithmetic. The cases must fit the budgets of B3.

**X7.** The worked numbers here are expected results. The brief writer checked each by a separate
calculation on 2026-12-05; the second opinion should check them again.

**X8.** "Never" is checked against every item that can be listed: every kind of thing, every kind
of change, every row of 4.13 and 4.14, every kind of curve, format, relation and text pointer.

**X6: faults the tests must catch.** At step 2 the whole part is changed code (B3).

- D1, D2: let a frame join two lists; drop a text with its last frame. D4: refuse a frame off its
  page. D5: let a parent page reach itself through two others.
- D8: drop extension data in a copy. D9: change a role with a style. D10: let two things take one
  anchor. D11: keep a relation whose end was deleted; lose one in a move to another page.
- D13: let a style's statement beat a format mark. D14: let one placement's crop change another's.
  D15: give a replaced source a new identity; keep a crop outside the new size.
- T1, G1: store a second ratio below zero. T2: store a worked-out box. T3: rewrite a member when
  its group is turned. T6: build a reverse change that leaves out one field.
- R2: leave a removed identity out of what a change hands back. R10: refuse under the wrong name;
  alter the document, or move the counter, in a refused change.
- C1 to C4: store a formula's answer; accept a loop of two formulas; round a product.
- X8: skip one kind of thing in the check for broken states. H7: wrap the counter.

**Worst-case inputs:** the counter at its top; a group nested 100,000 deep; a chain of 100,000
bases, of parent pages and of formulas; a paragraph of 1,000,000 places with a mark on every other
place; a table of 65,536 cells; offsets at both ends of a length, so that Grp 1 and Grp 2 refuse;
every limit of decision 23 at its edge and one past it.

**X10, by repetition:** 1,000 moves there and back; 400 groupings and dissolvings; 1,000 mirrors
top to bottom, in pairs (Six 3); 10,000 insertions and deletions of text with marks; 1,000 changes
of every kind, each followed by its reverse. Each ends at the start, the counter apart (Gen 5).

**Not provable until a later part exists:** that the reverse change is what undo records, and that
a save and a reopening keep every number (step 3); that the six mean what decision 3 says, and that
Six 3's two spellings land every point alike (step 7); that a turned thing's outer box fits (T7,
step 7); the cost of a turn in place (decision 4, step 10); that nothing outside Document stores a
worked-out result (steps 4 to 10); the XHTML writer's proof that roles, relations and reading order
are enough (step 4); X13 and X14.

## 8. Left out on purpose

- **Paint: fill, stroke, colour, opacity, overprint.** No rule in section 7 covers them, and E5
  names spot colours and overprint. A shape at step 2 is geometry only. This needs a ruling before
  step 10.
- **Text wrap round an object, columns in a frame, margins and guides.** No rule asks for them;
  S10's trial page (step 8) will name what is needed.
- **Moving a page to another docket.** Its frames show that docket's texts (Txt 7); it needs its own
  rule. The old engine had no such change either (E, L36).
- **Parent pages with a left and a right side.** Each facing page points to its own parent, which
  serves. The older system's open fault P8-563 asked for more.
- **Replacing a repeated frame's text on one page** (decision 9c); **roots and other functions that
  need doubles** (decision 20); **the numbers of figures, tables and footnotes, and styles of
  numeral** (decision 21); **working an uncertainty through a formula** (C2 asks only to carry it).
- **A value fed from outside, and whether its change is a record.** Open 11, step 18.
- **Binding an object's size or place to a value.** C1 asks for linked values, not linked objects.
- **A project's own identity, and the clipboard between projects.** Record and the door.
- **Timings.** No timing from the old machine is trusted (B3, P5).
