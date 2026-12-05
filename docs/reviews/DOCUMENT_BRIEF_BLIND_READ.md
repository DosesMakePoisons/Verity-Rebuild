# Document brief, draft 1: blind read

Reader: a fresh agent holding only `docs/BUILD_GUIDE.md` and `docs/briefs/DOCUMENT_BRIEF.md`.
Written 2026-12-05. Findings are ordered by harm if built as written. Nothing here proposes a
design; each item says what is unclear or wrong and gives an input that shows it.

## 0. The ten most harmful, in order

1. **Fmt 4 against decision 17 (contradiction; kills paragraph formats).** Decision 17: mark, the
   run's own style, the paragraph's statement, the paragraph's style, "then each basis in turn".
   Fmt 4: mark, "the run's style and its bases", then the paragraph. Every chain of bases ends at
   the base style, which states every format, so under Fmt 4 the search always ends inside the
   run style's chain. Input: paragraph style Heading states size 24 pt; run style Emph states
   slant only, basis the base style (size 10 pt). Fmt 4 answers 10 pt; decision 17 answers 24 pt.
2. **Grp 2 is false for members that are not neighbours.** Grp 1: the group takes the place of
   its front member. Grp 2: dissolving puts the members in the group's place, and "gives each
   member its first numbers and place exactly". Input: order A, B, C, D; group A and C. Result
   B, G, D; dissolved B, A, C, D. A began below B. The X10 case "400 groupings and dissolvings"
   cannot end at the start unless it uses the reverse change, which is a different change.
3. **A reverse change applied later, not next (Gen 5, Idn 6, R4).** Gen 5 covers only "applied
   next". R4 (proposed) lets an undo follow later records unless one "wrote the same thing".
   Gen 4 does not say whether deleting an object writes its holder's order. Input: page order
   A, B, C; delete B; delete C; undo the delete of B. Reading 1: the page was written by the
   second delete, so the undo is refused. Reading 2: B returns at "its old place", place 2 of an
   order of 1: refused by Gen 8, or put last, or put at 1. No reading is stated.
4. **Refusal names cannot be tested (4.14, R10, X6).** "Each row is one fixed name", yet rows
   hold two or three causes ("A table too large; a merge not allowed; a merged block in the
   way"). Reading 1: one name per row. Reading 2: one per cause. No order of checks is given.
   Input: give an object to a holder that does not exist, at place 9: "no such thing" or "place
   out of range"? Also no row for: a weight of 0, 19 significant figures, an uncertainty below
   zero, a duplicate extension type name, a hidden entry for an object not on a reached parent.
5. **Rel 1 against decision 11.** A relation's ends are "each named by identity"; *heads* runs
   "from a cell"; "a cell has no identity of its own". Idn 7 would refuse the end.
6. **A copy is not defined (Idn 5).** "A copy has no name", but a docket, a style and a value
   must have a unique name (Str 2, Fmt 2, Val 1), and a copied asset is the same bytes (Fig 1).
   Input: copy frame [4] that shows text [5]. Reading 1: the copy shows nothing. Reading 2: it
   joins the text's list after [4]. Also unstated: the copy's holder and place, its reading
   order entry, relations that end at the original, hidden entries, a copied footnote pointer.
7. **Formulas have no table of types (Val 3 to Val 6).** "Wrong types" is refused, but no right
   types are listed. Unstated: whole divided by whole; adding decimals of unlike places (1.20 +
   1.2); a decimal with a power of ten added to one without; compare across types; text, date
   and true/false as inputs; whether the result type must equal the value's type; a move from
   decimal 1.5 to whole number. Input: choose(true, 1, 1 divided by 0). Reading 1: answer 1.
   Reading 2: refused, divide by zero. "First cause" needs an order of working that is not given.
8. **States no statement removes and 4.13 does not list** (section 3 below): stale hidden
   entries, reading-order entries for deleted or moved things, text in a covered cell, an inline
   pointer whose object was given away, a reference pointer whose relation is gone.
9. **Gen 8: is a place counted from 0 or from 1, and may it equal the count?** "Place 3 in an
   order of 2 is refused." Input: insert a page at place 2 in a run of 2. Counted from 0 it goes
   last; counted from 1 it goes second, and place 3 (last) should then be taken, not refused.
10. **Decision 4's checked costs hold only for one unstated rounding** (section 5 below).

## 1. Statements two builders could read two ways

Beyond items 1 to 9 above:

- **Gen 4, "each thing it read to decide".** Input: give an anchor "fig1". Reading 1: every
  anchor was read (to prove the name free). Reading 2: nothing was read. Same for a style's
  delete (every paragraph?). "Each thing it wrote" has the same gap: is a holder written when its
  order changes; which range is written by an insert?
- **Txt 2 against Txt 3: "place" has two senses.** In Txt 2 a place holds a character (n of
  them); in Txt 3 a place is a count from 0 to n (n + 1 of them). Decision 15's "the place before
  it" needs the first sense. "A range runs from one place up to a later one": is a range from 2
  to 2 a range? Deleting it: nothing to do, or refused?
- **Txt 4, plain text against text "with its own marks".** Input: paste "c" carrying no marks
  into the middle of bold "ab". Reading 1: plain text, so bold. Reading 2: its own marks are
  none, so not bold and the bold mark becomes two.
- **Decision 15, "format marks".** Fmt 3 makes a run's style and a run's role marks too. Input:
  type after a run with role citation. Reading 1: the new text is part of the citation. Reading
  2: only formats carry over.
- **Fmt 3.** "One kind": the format (weight) or the class (format, style, role)? "A fixed order"
  is not given, yet Gen 6 depends on it. Setting a mark over part of another of the same kind
  (weight 700 over weight 300): the new one wins, or refused? A mark set on an empty range:
  nothing to do, or refused? May a mark carry a paragraph format such as alignment?
- **Fmt 2, "at most one basis".** Decision 17 says every chain ends at the base style. Input:
  style S with no basis, stating weight only; ask a paragraph in S for its size. Reading 1: no
  basis means the base style. Reading 2: such a style is refused. Reading 3: no answer.
- **Txt 6, joining.** Stated only as the reverse of a split. Input: join a heading to a body
  paragraph that is a caption of a figure. The first's role wins and the relation is removed
  and listed, or the join is refused?
- **Tbl 3, a row added inside a merged block.** Input: cell covers 1 across, 3 down; add a row
  after the first. Reading 1: the count stays 3, so the old third row is uncovered. Reading 2:
  the count becomes 4. Reading 3: refused, as Tbl 4 refuses.
- **Tbl 4, "crosses".** Input: a row whose cell covers 2 across, 1 down; delete the row.
  Reading 1: the block lies in the row and goes with it. Reading 2: refused.
- **Tbl 5.** Is a covering of 1 by 1 a "block"? If so every covered cell overlaps its coverer.
- **Six 5 and Obj 4.** "Changes nothing else", but inside a child-grid child page sizes are
  child steps. Input: give a rectangle 14,400,000 wide to a child page on the child grid.
  Reading 1: kept, now 1,024 times smaller. Reading 2: refused. Is a child page's own size on
  its holder's grid or its own? Is a child grid inside a child grid 1,024 steps to the holder's
  step or to the unit? May a child page's grid change while it holds objects?
- **Six 3 and the X10 mirror case.** No mirror change exists (Six 4 sets the six whole), so the
  case writer must invent one. For a turned or slanted object a mirror in its own space and a
  mirror in its holder's space give different sixes; the brief does not say which is meant.
- **Str 5 and deleting a hidden object.** Brk 3 lists the pointer, but which of decision 12's
  three cases is it? Input: object O on parent P, hidden on page 3; delete O. Refused naming
  page 3, or the entry goes and is listed?
- **Deleting a linked text or a table that frames show.** Not stated: refused as in use, or the
  frames are left showing nothing. Decision 12 lists neither as "used".
- **Decision 9(c), "hide one repeated object".** One per page, or one per change? Str 5 says
  "list objects".
- **Val 7, "when that would leave either without a sound input".** A sound input for a text
  pointer is not defined. Input: a value shown to 2 places; change its type to text.
- **Val 8.** A value has its own count of significant figures (Val 1) and the pointer has a
  count too. Input: 20.695475 with 3 significant figures, shown to 2 places: 20.70 or 20.7?
  The example gives no direction; toward zero it is 20.69. Showing a date, a text, a ratio, or a
  decimal with a power of ten is not stated, nor the range of the count of places.
- **Decision 23, "a formula 1 to 1,024 operations".** Input: a formula that only names value
  [12]. Zero operations and refused, or does naming count?
- **Obj 6 names.** "Control character" and "space" are not listed. Input: a name ending in
  U+00A0. Names are compared how: by scalar values, so composed and decomposed forms differ?
- **Fig 7, "inside".** Is a point on the far edge (x equal to the natural width) inside?
- **Fig 6.** A note made with a part name the source does not list: refused, or kept and flagged?
- **Val 2, "a real day of the calendar".** Which calendar? Input: 29 February 1500.
- **One spelling (Gen 6).** No description against an empty one; no power of ten against a
  power of 0; first side left or right on a docket whose pages do not face.
- **Which collections are orders.** Gen 6 says every order is a stored list, but not whether a
  project's dockets, a docket's parent pages, texts and tables, styles, values, assets, sources
  and relations each have a caller's order or none. Idn 6 ("every order") depends on it.

## 2. Results not stated at a limit, when empty, or on a loop

- **Loops through showing.** Txt 9 refuses only distance one, and only for a text. Not covered:
  a frame inline in a cell's text that shows that table; a group or child page inline in a text,
  holding a frame that shows that text; frame F1 inline in text A showing text B while F2 inline
  in B shows A; a footnote whose text holds an inline frame showing a table whose cell holds
  that footnote's pointer. Brk 4 lists holding, parents, bases, formulas, not showing.
- **An inline frame and Txt 7.** Txt 9 implies an inline frame may show another text; Txt 7 and
  Brk 6 need every listed frame on a page of the text's docket. An inline frame is on no page.
- **A new project.** The base style "states every format" but no starting values are given; nor
  the master docket's name, facing, first side and first number. No expected result for Fmt 4
  on a new project can be written.
- **Obj 7.** Not stated: how many points each kind takes; what an elliptical arc stores; the
  type and range of degree, weights and knots; open or closed; what is refused (a knot count that
  does not fit, a weight of zero); how a line differs from a free curve; whether points may be
  below zero. 4.13 has no row for a broken curve.
- **Arc.** Start and sweep ranges, a sweep of zero, and a full turn are not stated. The examples
  of decision 6 and Six 3 imply an angle runs from -180 up to but not including 180, in which
  a sweep of 270 degrees has no spelling.
- **Val 9 for a parent page,** which has no place in the run.
- **Val 1.** The uncertainty's type, and whether text, date and true/false may carry one.
- **Fig 1.** The range of the count of bytes (zero?). **Str 1:** the length limits of the facts.
- **Fig 2.** A view "may be empty", against "a name: 1 to 200". The asset's name: may it be empty?
- **Grp 1 on no objects;** a group and its member both in the reading order; a parent page's
  object, or an inline object, in the reading order.
- **Txt 5.** A mark that reaches past both ends of the deleted range.
- **Obj 4 into or out of a text pointer.** Is the pointer made or removed with the move?
- **Txt 7 with decision 9(d).** A frame on a parent page may be in a text's list once but shows
  on many pages. Nothing here is stored wrongly, but no statement says so on purpose.

## 3. Broken states that a stated operation can leave behind

- **A stale hidden entry.** Str 5 removes entries only when the page's own parent changes.
  Input: page 3 wears P, P wears Q, page 3 hides an object of Q; point P away from Q (Str 4).
  Or give the hidden object to an ordinary page (Obj 4, "changes nothing else"). The entry now
  names an object on no reached parent. Brk 3 lists only a hidden object "that is not there".
- **A reading-order entry.** No statement removes an entry when its object is deleted (Str 6
  lists objects and frames only) or given to another docket's page (decision 7, Obj 4). 4.13
  has no row for it: Brk 3 does not name the reading order and Brk 5 does not fit.
- **Text in a covered cell.** Tbl 5 needs covered cells empty when the block is made. Txt 4, a
  role change, a *heads* relation or a footnote pointer in a covered cell is refused nowhere.
- **An inline pointer with no object.** Obj 4 gives an inline object to a page and "changes
  nothing else". Brk 2 covers an object with no holder, not a holder kind left empty.
- **A reference to nothing.** Rel 3 removes *cites* when the cited thing is deleted; Txt 8's
  pointer stays and "holds nothing". Decision 12 says no pointer names a missing thing; this one
  names nothing at all, the old fault of L59, and 4.13 does not list it.
- **One identity, two things.** Idn 6 takes any identity "at or below the counter and not in
  use". Document keeps no history, so a caller may put back identity 4, once a frame, as a
  placement. Decision 2 gives exactly this as the cost of the choice it rejects.
- **A named thing with no name:** a copy of a docket, style or value (Idn 5; item 6 above).

## 4. Contradictions

Inside the brief: items 1, 2, 5 and 6 above, and:

- **Decision 20 against 25D.** One says "not at step 2"; the other closes open 7 for good.
- **Decision 9(a) against Str 4 and 4.14.** "Of the master docket" stands "only if decision 8
  allows"; Str 4 and the "another docket's" row state it without the condition.
- **Decision 1 against 11 and 14.** "Every stored pointer holds an identity"; a cell and a place
  are named by a pair.
- **25E against 25G.** An equation is known only by two extension items, whose type name is "the
  package's" and which the core never reads; yet at step 2 it "can be cited and numbered".

Against the guide:

- **D1 (ruled), "a docket owns its pages and its linked text".** Decision 13 and 25B make it
  several texts and flag only section 2's wording, not D1.
- **D2, D1 (ruled) and D11, D13, D5, D9, C2, T1, section 2 (proposed):** flagged by the brief
  itself in decisions 1, 7, 9 and 24. Nothing to add.
- **D8 (proposed), "an object may carry".** Obj 5 widens it to any thing with an identity.
- **R4 (proposed).** See item 3: the brief adds a refusal ("an identity that cannot be put
  back") and leaves the later-undo case open.
- **B3 (ruled), 30 and 60 seconds.** Section 7 says the cases must fit, with a nest of 100,000,
  a paragraph of 1,000,000 places, and 1,000 changes of every kind. Not shown to fit.

## 5. Worked numbers

Recomputed in Python with exact fractions. **Correct:** 2^53 - 1 = 9,007,199,254,740,991;
144,000 units to the mm; A4 30,240,000 by 42,768,000; frame 14,400,000 by 7,200,000 at
2,880,000; source 21,945,600 by 14,630,400; crop left 7,315,200; shown edge 2,880,000 +
7,315,200 / 2 = 6,537,600; member [9] at 11,520,000 - 2,880,000 = 8,640,000; 15,000,000,000
nanodegrees; 256 x 256 = 65,536 and 257 x 256 = 65,792; 1.20 x 1.2 = 1.440; page 5 + 3 - 1 = 7;
Fig 5's cut to 7,315,200 wide and its reset; Six 3's -2/1, -3/1 at 90 to 2/1, 3/1 at -90.

**In doubt: decision 4, the 9 by 10 box turned by quarter turns.** Working: origin O, middle
m = O + R(4.5, 5), new O = c + R90(O - c), R90(x, y) = (-y, x).

| Turn about | Halves round | After 4 turns | After 400 |
|---|---|---|---|
| Exact middle | Up (toward more) | (2, 2) | (200, 200) |
| Exact middle | To even | (0, 0) | (0, 0) |
| Nearest grid point, found afresh each turn | Up | (2, 0) | (200, 0) |
| Nearest grid point, found afresh each turn | To even | (-1, 1) | (-1, 1) |

So "2 right and 2 down, and 400 move it 200" is true only for halves rounded up, and rounded
to even there is no drift at all. "About the grid point nearest the middle ... 400 of them end at
the start" is true only if one point is chosen once and held, and Document stores no such
point (T2: results are worked out fresh). Found afresh each turn, it drifts 200 or ends 1 off. The
brief names no rounding for either case. The owner is asked to weigh a cost that depends on it.

**Val 8** gives no direction; 20.70 holds for any nearest rounding, not for toward zero.

## 6. The decisions list, for a quick ruling

- **It is about 60 rulings, not 25.** Decision 9 has 4 parts, 10 has 6, 19 has 4, 22 has 4, 23
  has 12 rows, 25 has 12.
- **Choice or cost not plain.** 4: see section 5; it also does not say that a cropped placement
  turns about the hidden corner of its natural size (Fig 3) and a group about whatever point
  the caller gave (Grp 1). 8: a question with no choices set out and no recommendation. 9(c):
  "by its own record" is unclear. 9(d), 14, 16, 19 and 23: no other choice or no cost. 22:
  units carry the same cost given for pixels when a picture returns at another natural size;
  not said. 25A, G, I, J, K: "take the triage's wording" cannot be ruled without another file.
  25L: the cost of 100,000-deep tests against B3 is not given.
- **Cannot both be ruled as recommended, as worded.** 1 with 11 (the cell end of *heads*); 17
  with Fmt 4, which the decision governs; 20 with 25D(a) (for now, against for good); 9(a) with
  8 unless 8 is answered first; 25E with 25G.
- **Could be merged.** 20 with 25D. 21 with 25H. 13, 14 with 25B. 5 with 25C. 11 and 10's table
  rule with 25J. 22 with 10's asset rule. 23's last row with 25L. 1 with 2. 3, 4 and 6.
- **Could be moved out.** 24 is an index of wording, not a decision; the three rewordings of
  ruled rules (D2 twice, D1) deserve to stand first instead. 25K is wording. 15 and 23 could be
  defaults that stand unless he objects.

## 7. Sections that gave nothing to report

Section 2 (the table of leanings), section 3, the four questions of section 5, section 6 and
section 8 gave no finding of their own. The A7 walk-through's numbers are all correct.

more than sentence-level fixes found: Fmt 4, Grp 2, copying, a later undo, the refusal names,
the formula types and five unlisted broken states each need a rule decided, not a word changed.
