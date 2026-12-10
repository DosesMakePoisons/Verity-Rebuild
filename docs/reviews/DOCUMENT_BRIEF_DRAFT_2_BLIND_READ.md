# Document brief, draft 2: a blind read

**Written 2026-12-10 for the lead, before the brief goes to the owner.** The reader saw only
`docs/BUILD_GUIDE.md`, `docs/CODE_STANDARD.md`, `docs/briefs/DOCUMENT_BRIEF.md` (draft 2) and
`docs/briefs/DOCUMENT_RULING_SHEET.md`: no other brief, no lesson card, no review, no earlier
draft and no old code. It reports what a builder could not build, would build two ways, or
would build wrongly. Findings are numbered by section, so a redraft can answer each.

Statement names (Gen 4, Txt 6) and decision numbers are the brief's. Rule names (R4, N3) are
the guide's. "Standard" is the code standard.

**In short.** Every worked number agrees (section 5). The body is careful and most of it can be
built as written. What is missing is a handful of rules, not wording: how a whole stored state
comes in, what "wrote" covers, what a reverse change is, how a formula is worked when a value
is named twice, and what decision 36 means for an object in a line. Each would be decided
apart by the builder and the case writer. The brief also still treats the Numbers decisions as
unruled, where the guide says all were ruled on 2026-12-10.

## The ten most harmful, in order

1. **No way in for a whole stored state (3.1).** The check of 4.13 must be shown to catch a
   document "built broken", and Record must open from a snapshot (R8) and name what is broken
   in a damaged file (R9). Every stated way to make a document is a change, and no change may
   leave a broken state. So the check cannot be tested and step 3 cannot open a file.
2. **Gen 4's "wrote" leaves out things made, things removed, sets and the project (1.2, 1.3).**
   By R4 as decision 26 grains it, undoing a paragraph split after text was typed in the second
   half is not refused: the join is done, and wrongly. This is the fault decision 26 exists to
   stop.
3. **What a reverse change is (1.4).** Decision 26 calls it "an ordinary change". Gen 11 says
   only a reverse change may take an identity from its caller. Idn 6 says Record stores it
   whole. A builder cannot tell whether "put back under this identity" is a change any caller
   may ask for, or a sealed value only Document makes, which Record then could not reload.
4. **A formula's working can double at every value (2.1, 1.5).** Val 12 works a named value
   "when it is met", and nothing is kept. One hundred values, each naming the one before twice,
   are 2^100 steps: no loop, no limit passed, and the program does not come back. Whether the
   losses of a named value's formula are handed back, and how often, is also open.
5. **Decision 36 says nothing for an object in a line, or for a number on the wrong grid (2.2,
   2.3).** An inline object has no page or child page above it, so it has no grid, and its
   offsets have no space to be measured in. And making an object, or setting a six, with
   numbers of the other grid has no refusal: `grid_differs` covers only a give and a copy.
6. **A move within an order: is the place counted before or after the thing is taken out
   (1.1)?** Two builds give different orders for the same request, and a replay differs.
7. **The broken states have no names (3.2).** 4.13 promises "a fixed name" for each, and gives
   16 rows that hold about 50 states and no name. This is the fault decision 35 cured for
   refusals, left in place for the check.
8. **The brief and the ruling sheet say the Numbers decisions are not ruled; the guide says
   they are (4.1).** Decision 4's table, the sheet's "needs the most thought" line for it, one
   other choice of decision 6, and most of section 2 ask the owner to weigh what he has ruled.
9. **Two stated operations leave a broken state (3.3, 3.4).** Dissolving a group that sits in
   a line puts two objects on one text pointer. Giving a group to a parent page, a line or
   another docket leaves the reading-order entries and the showing frames of what it holds.
10. **Values at their edges (2.4 to 2.7, 1.6, 1.7).** "To figures" of zero; "to places" of a
    decimal whose power is not 0; a change of a value's type; which name a refused move of
    Document's own carries; and whether places and directions are inputs or fixed fields.

## 1. Statements two builders could read two ways

- **1.1 A move within an order.** Gen 8: "a place to put a thing at runs from 0 to n ... a
  place that names a member runs from 0 to n - 1". Gen 2: "moving a thing to the place it
  stands at" is nothing to do. For a move (Str 7, Txt 1, Txt 7, Obj 2) neither says which
  count is meant. Order A, B, C; move A to place 1. Reading one: the place is where the thing
  ends up, counted with it taken out, so the result is B, A, C and places run 0 to n - 1.
  Reading two: the place is counted in the order as it stands, "before the member now at 1",
  so nothing moves and places run 0 to n. The same holds for a page, an object, a paragraph,
  a frame in a list, a docket and a reading-order entry. Say one, and work A, B, C.
- **1.2 Gen 4: is a thing that a change made, or removed, one it "wrote"?** Gen 4 lists "what
  it wrote" apart from "each identity it made, and each it removed". Decision 26 gives three
  grains of "wrote" and neither of these. Worked, from A7 step 6 done as single changes:
  paragraph [6] is split at place 5, making [10]; "The rig" is typed in [10]; relation [11]
  is made from [10]. The split wrote [6] and the text's order, and made [10]. The typing wrote
  [10]. Reading one: R4 compares "wrote" lists only, the undo of the split is offered, and the
  join puts "The rig" on the end of "Hello" and removes [11]. Reading two: a made or removed
  thing counts as written, and the undo is refused. Only reading two is safe; the brief does
  not say it.
- **1.3 Gen 4: what does a change to a set write, and how is the project named?** "Each thing
  whose own stored fields it altered, by identity" and "each order it altered". Gen 10 makes
  styles, values, assets, sources, relations, a docket's texts and a page's hidden list sets.
  Reading one: a set is a stored field of its keeper, so making any style writes the keeper,
  and two makings of styles block each other's undo. Reading two: a set is not written at
  all, so hiding object X and then object Y on one page leaves the first hiding free to undo.
  And the keeper
  of the styles, the values, the dockets' order, the title, the author and the language is
  the project, which has no identity (Idn 2), so "by identity" cannot name it.
- **1.4 A reverse change.** Decision 26: "A reverse change is an ordinary change." Gen 11:
  "Only a reverse change puts a thing back under an identity it had. No other change takes an
  identity from its caller." Idn 6: "made only by this part and is stored whole by Record".
  Reading one: the public changes include "put this back under identity k", checked only by
  "at or below the counter and not in use"; then any caller may make up an identity, which is
  the old fault Gen 11 cites (P8-195). Reading two: a reverse change is a value only Document
  can make; then Record cannot rebuild one from a saved file, and an undo after a reopening
  is lost. The brief must pick, and if it picks the first, say what stops a made-up identity.
- **1.5 Val 6: whose losses does an answer hand back?** "The answer hands back every loss in
  the order worked", and Val 12 works a named value's formula "when it is met". Reading one:
  the losses of every formula reached, once for each time it is met. Reading two: only the
  roundings this formula's own instruction orders. They differ for any formula that names a
  value with a rounding formula, and under reading one the list can be huge (2.1).
- **1.6 Val 10: are a count of places, a direction, a test and a power inputs or fixed
  fields?** The table lists them under "Inputs", and Val 3 says a part is "an operation of Val
  10 with its inputs, a value named by identity, or a constant". Reading one: each is a part,
  may be a named value, counts toward the 1,000, and a count of 19 places is a refused answer
  with no name in Val 14. Reading two: each is a field of the operation, fixed when the
  formula is set, checked by Val 4, and not a part. "Multiply to places" is 3 parts or 5.
- **1.7 Val 13: "to places" for a decimal whose power of ten is not 0.** "For a decimal (Dec
  5)". Reading one: the places are those of the stored digits, so 1.5 x 10^3 to 0 places,
  nearest, is 2 x 10^3. Reading two: the places are those of the amount, so it is 1500, as
  Val 10's "decimal to whole number" does by first bringing the power to 0. An author asking
  for "no decimal places" expects the second.
- **1.8 Fmt 4: a run whose style is the base style.** "The style a mark gives the item, then
  that style's bases, stopping short of the base style." Fmt 3 lets a mark name any style.
  Reading one: the marked style is asked whatever it is, the base style states every format,
  and so it hides the paragraph's style for the run. That is draft 1's fault again, by
  another door. Reading two: the base style is skipped here too, and the mark does nothing.
  Say which, or refuse the mark.
- **1.9 Obj 12: "The control characters of Obj 6 are refused in it, except the tab ... and the
  line feed".** Obj 6's sentence is "the control characters U+0000 to U+001F and U+007F to
  U+009F, and U+2028 and U+2029". Reading one: U+2028 and U+2029 are among them and are
  refused in plain text. Reading two: they are named beside the control characters and are
  allowed. Fig 1's "under Obj 6's rule for characters" has the same doubt, and a second one:
  whether the rule for a name's first and last character holds for a label that may be empty.
- **1.10 Txt 7: "by a text pointer in one of the docket's texts".** Reading one: its linked
  texts only. Reading two: a cell's and a footnote's too. Txt 9's own example, "a frame in a
  cell of the table it shows", needs the second.
- **1.11 Decision 18: "Whoever makes a thing says where it goes in the list, or that it is
  left off."** Reading one: every making change takes a reading-order place. Reading two:
  listing is a change of its own, as A7 has it ("lists the text") and as Idn 5 implies ("the
  copy is in no reading order"). The two give different changes and different records.
- **1.12 Str 5: "An entry goes ... when it stops being true: when the page, or a parent page
  on the way, is pointed elsewhere".** Page 3 points to P, P to Q, and page 3 hides an object
  of Q. Page 3 is pointed straight at Q. Reading one: the entry is still true and stays.
  Reading two: the page was "pointed elsewhere", so it goes.
- **1.13 Str 5: a hidden list on a parent page.** "A page stores a hidden list", and Str 4
  speaks of "a page of either sort". If parent page P hides an object of Q, do the pages
  that point to P show it? Document only stores the list, but the meaning is fixed here, and
  step 9 will build one reading or the other.
- **1.14 Gen 10: extension data "kept in the order of its labels, compared as names are (Obj
  6)".** Obj 6 says when two names are the same, not which comes first. The order is sealed
  (G1), so say it: by the package's name and then the data's name, scalar value by scalar
  value, the shorter first when one begins the other.
- **1.15 Val 14: which name a refused move of Document's own carries.** "To a power of ten" is
  refused "when the places or the digits would pass 18"; "whole number to decimal" above 18
  digits; "ratio to decimal" when the top or bottom passes 18 digits. `decimal_range` is
  called Numbers' own, `power_range` is the power's range, and `value_range` is a whole
  number's. Two builders will pick two names for each of the three.
- **1.16 A caption and a header are each said twice.** A paragraph has the role caption and
  may be one end of a *caption of* relation; a cell has the role row header or column header
  and may be one end of *heads*. Nothing says whether one may stand without the other, or
  which one an exporter believes. Rel 4's "an end of the wrong kind" does not say whether
  kind means paragraph or paragraph with the role caption. E1 asks that each fact have one
  home.
- **1.17 Whether "shows" is stored once.** The table of 4.4 says a frame "shows one linked
  text or one table", and Txt 7 says the text lists its frames. Reading one: the list is the
  one home and "shows" is read from it. Reading two: both are stored, and then a frame that
  shows A while B lists it is a broken state 4.13 does not name.
- **1.18 Val 13's carry rule.** "Where there are fewer places than digits to drop, the decimal
  is first brought to a higher power of ten." For 99.6 to two figures there is one digit to
  drop and one place, so the rule does not fire; the carry then needs a zero dropped with no
  place left. The worked answer, 10 x 10^1, is clear. The rule as worded does not reach it.

## 2. A result not stated at a limit, when something is empty, or on a loop

- **2.1 A value named twice.** Val 12: "A named value that has a formula is worked when it is
  met." Val 5 and decision 21 keep no answer. Values V1 to V100, each "the one before plus
  the one before", pass Val 4 (no loop, 3 parts each) and take 2^100 additions to answer. A
  builder will keep answers inside one asking, which is sound, but the brief should say so,
  say what that does to "every loss in the order worked" (1.5), and add this case to section
  7's worst-case inputs beside the chain of 100,000.
- **2.2 An object in a line has no grid and no space.** Six 6 puts an object's numbers "on the
  grid of the nearest page or child page above it". An inline object's holder is a text
  pointer, and above that are a paragraph, a text and a docket. Decision 33 lets frames,
  groups and equations sit in a line, and the same text may show in a unit-grid page and in a
  child-grid child page at once. Not stated: which grid its size and points are on; whether
  giving it from a child-grid child page into a line is `grid_differs`; what its two offsets
  are measured from (Obj 4 takes "the offsets the caller states", and decision 3 carries a
  point "into its holder's space"); and the same for an object in a cell's or a footnote's
  text. Fmt 1 answers this for formats ("in units wherever the text is shown") and nothing
  answers it for objects.
- **2.3 Numbers on the wrong grid, on a making or a setting.** Six 5 keeps lengths and counts
  of child steps apart, and which one a holder takes is known only when the change is
  checked. Making a frame in a child-grid child page with a size in units, setting a six
  there with offsets in units, and setting a curve whose points are on the other grid have no
  refusal: 4.14 gives `grid_differs` the cause "a holder on the other grid" and meets it only
  in Obj 4 and Idn 5. Grp 1's "the caller states the group's offsets" has the same gap.
- **2.4 "To figures" of zero.** Val 13 offers it "for a decimal that is not zero". A decimal
  value may be zero, or become zero, or be a formula's answer of zero, after the pointer is
  made. What the pointer then shows is not stated, and no name in Val 14 fits a refusal.
- **2.5 A change of a value's type.** Val 7 only says when it is refused. Not stated: what
  becomes of the data (is 12 kept when a whole number becomes a decimal, or must the caller
  give new data?); of a formula whose answer is of the old type; and of a unit of measure, an
  uncertainty and a count of figures when the new type is text, a date or true or false. Left
  to the builder, the last two leave Brk 12 and Brk 16 behind.
- **2.6 "This page's number".** Val 9 answers it "for a page of a run that the asker names".
  Not stated: the answer when the asker names a parent page, or a page of another docket than
  the text's; and which ways of showing (Val 13) such a pointer may store.
- **2.7 Whole numbers at -2^63.** Section 2 says a whole-number value's adding and multiplying
  "are the language's own checked whole-number steps". Those steps take -(2^63 - 1) minus 1,
  which is in the machine's range and outside Val 2's. The range needs its own check, and
  `value_range` its case at -(2^63 - 1) and one past.
- **2.8 Comparing decimals of unlike powers.** Val 11 tells two amounts apart by where their
  "first digits stand". Zero has no first digit, and the rule does not speak of signs: -5 x
  10^2 against 1 x 10^-3, and 0 x 10^999 against 0 x 10^-999, should be worked in the brief.
- **2.9 A corner radius below zero.** Obj 8 stores one "from zero up". The only refusal near it
  is `size_not_positive`, "a size, a width or a radius not above zero", which by its words
  also refuses zero. Say which name refuses a radius below zero, and reword the cause.
- **2.10 Identities for things in no order.** Idn 8 fixes "a holder before what it holds, and
  each order from its first place". A placement's notes are a set (Gen 10), so the copies of
  three notes have no stated order of identities, and two builds differ. Making a project
  makes a docket and a style, neither holding the other; A7 gives docket [1] and style [2],
  and Idn 8 should.
- **2.11 A paragraph put in, a column added.** Txt 1 says a paragraph "may be put in at a
  place" and not with what role, style or content. Tbl 3 adds a column and does not say its
  width comes from the caller. Tbl 1 to Tbl 8 do not say whether a row or column can be
  moved.
- **2.12 Pointing at a page that is not a parent page.** Str 4 lets a page point to "one
  parent page". Naming a page of a run is not `no_such_thing`, and `wrong_kind` speaks of
  kinds, where Idn 2 has one kind, page, for both sorts. Say the name.
- **2.13 One object named twice.** Grp 1 groups "one or more objects that share a holder". A
  list that names one object twice is not covered by any row of 4.14.
- **2.14 An arc of a whole turn.** Obj 9: "A sweep of a whole turn, either way, is the full
  ellipse." So one look has an ellipse, an arc of +360 degrees and an arc of -360 degrees,
  each with any start, as spellings. Decision 6 removed a like case for mirrors (G1). Either
  say these are different things on purpose, or refuse a whole turn.

## 3. A broken state that a stated operation can leave behind

- **3.1 There is no stated way to make a document that is broken, or one from a stored
  state.** Section 6 (L40) asks that "for every kind of thing and every row of 4.13, a
  document built broken is caught by name", and X6 plants "skip one kind of thing in the
  check". Section 3 gives Record the repair of a damaged document, with Document naming what
  is broken (R9). R8 opens a project from its latest snapshot, which is a whole state with its
  identities and its counter, not a list of changes. But the only ways to make a document in
  the brief are changes, Gen 3 forbids any of them to leave a broken state, and Gen 11 lets no
  change but a reverse change take an identity. The standard pulls the other way too: section
  4 wants types that cannot hold a wrong value, and section 9 forbids "a defensive check for
  something the type already rules out". A builder who follows it makes the check of 4.13
  dead code, and a case writer cannot build its fixtures. The brief must state a second way
  in: a whole stored state, taken unchecked and then walked by the check, public because the
  crate's one test program and Record both use it. This is a rule, and probably a decision.
- **3.2 The broken states have no names.** 4.13: "hands back every broken state it finds, each
  with a fixed name and the identity involved". Brk 1 to Brk 16 are rows of several states
  each (Brk 11 holds five, Brk 9 six) with no name given, so a case cannot say which name to
  expect, and the planner must invent about 50 published names. "The identity involved" is
  not enough either: two things with one identity, a frame in two lists and a loop involve
  more than one, and "a project without its master docket" involves none. Give each state a
  row, a name and what it names, as 4.14 does.
- **3.3 Dissolving a group in a line.** Grp 2 "puts the members, in their order, where the
  group stood". A group held by a text pointer may have two members, and Obj 2 says "a text
  pointer holds exactly one object". The result is one pointer with two objects. No refusal
  covers it, and 4.13 has no row for it (Brk 2 names a pointer "without the thing it holds").
  Say whether it is refused or each member gets a pointer, and add the row.
- **3.4 A change of holder made to a thing that holds others.** Str 8: an entry goes "when a
  change of holder puts the thing where it could not have been listed". Obj 4 refuses "a
  frame that would leave the docket of what it shows". Both speak of the thing given. Group G
  holds placement X, which is listed, and frame F, which shows a text. G is given to a parent
  page, into a line, or to a page of another docket. X did not change holder, so by the words
  its entry stays, which is Brk 14; F did not either, which is Brk 6 unless "a frame" is read
  as "any frame it holds". Say "the thing or anything it holds, at any depth" in both, and in
  Obj 11's list for a delete, and plant the fault (X6 has "list a member of a listed group"
  but not this).
- **3.5 A late reverse change that is done and wrong.** See 1.2. The state left is sound by
  4.13, and it is the wrong document, with a relation gone that the author never deleted.
- **3.6 A change of type.** See 2.5: Brk 12 and Brk 16, unless the brief says what the change
  does.
- **3.7 Rows 4.13 lacks.** A parent-page pointer to a page of a run, or to a parent page of
  another docket that is not the master docket (Str 4; Brk 3 covers only a page that is not
  there). A text pointer that holds two objects (3.3). A frame whose "shows" and whose list
  disagree, if both are stored (1.17). A footnote that belongs to another docket than the
  text its pointer is in. A value whose data is not of its type.
- **3.8 A hiding that is lost unasked.** Not a broken state, but an author will meet it. Page
  3 hides a logo of parent page P. On P the logo is grouped with a rule. Str 5 removes the
  entry, because the logo is no longer "held directly by a parent page", and the logo shows
  again on page 3. The change lists the entry it removed, so it can be undone, but nothing
  asked for it. Either let an entry follow the object into a group, or say this is meant.

## 4. Contradictions

**Between the brief, its ruling sheet and the guide**

- **4.1 The Numbers decisions are ruled.** The guide's opening lines: "On 2026-12-10 he ruled
  on every decision of the Numbers brief (draft 3), and those rulings are written into G1 and
  N1 to N8." The brief's opening and its section 2 say "decisions 9, 14 and 17 are ruled and
  the rest are not", and the sheet says the brief "leans on Numbers decisions 1, 2, 3, 5, 6,
  7, 8, 10, 12 and 13, which are not". What follows from the guide as it stands:
  - N3 rules that nearest "sends an exact half away from zero". Decision 4's table then has
    two live rows, both "0 and 0"; its other four are history. The sheet's line under "needs
    the most thought", and the 200 units in it, ask him to weigh a choice he has made.
  - N6 rules that "a flip is a scale ratio with a negative top". Decision 6's choice (c), two
    mirror marks, is now against a ruled rule and should say so, as 1, 7 and 13 do.
  - N4 rules that "changing a ratio's sign always fits". Section 2's row 3, "one value could
    be refused", is moot.
  - N3 rules that the list of causes is "kept in Numbers". Adding `formula` and `shown` is a
    change to a ruled list in a part built at step 1, and belongs in section 1 as a decision,
    not only in section 2.
  - N5, N7 and N8 are ruled, so section 2's column "if he rules the other way" is empty for
    every row. The reader could not see how each was ruled, only that the guide's wording
    agrees with what the brief assumes.
- **4.2 T1 against Six 5.** T1 stores "two offsets in units". Six 5 stores them as counts of
  child steps inside a child-grid child page, as N7 asks. Decision 24 lists T1's "order and
  fixed point" for rewording and not this.
- **4.3 "One error type" (H7; standard section 6).** The brief has four families: 34 refusals
  of changes, 6 refused answers, about 50 broken states, and Numbers' refusals "under its own
  name". Section 3 speaks of "the part's one list of refusals". Say whether all are variants
  of the one enum, and whether a refused answer and a broken state are errors at all.
- **4.4 The sheet against the brief.** The sheet says "37 decisions on one page"; its table
  has 58 lines to rule. For decision 5 it says "frames, shapes, child pages", where the brief
  gives a curve no size. Its list of things "no card gives footing for" has 25E and 32 and
  leaves out three the brief marks the same way: merged cells (11c), the note rule (10) and
  hiding (9c). For 27 and 28 it gives one other choice where the brief gives two.

**Within the brief**

- **4.5 Decision 34 against Str 8.** Decision 34's cost: "a running head and a page number are
  never in the reading order." Str 8 lets a docket list "a linked text ... of the docket", and
  a running head is a linked text shown by a frame on a parent page (decision 9d, Txt 7).
  Nothing refuses listing it, so it can be read, once, wherever the list puts it. Either the
  cost is wrong or Str 8 lacks a refusal; if a refusal, it must also say what happens when a
  listed text's last frame on a run page is removed.
- **4.6 Decision 27 and Idn 5 against Rel 1.** "A relation is copied only when both its ends
  are in the copy." Only objects and a placement's notes are copied. Rel 1's three kinds run
  from a paragraph, from a cell and from a reference, and none of those can be in a copy. So
  the rule, and Idn 8's "then the copied relations", can never act at step 2: no case can
  reach it, and no fault can be planted for it (X6). The standard's section 9 forbids code
  for later. Strike it until text can be copied with its pointers.
- **4.7 Idn 5's list of fields.** "Each has the six, size, crop, curve, source text,
  description and extension data of the thing it was copied from." Left out: a rectangle's
  corner radius, an arc's start and sweep, an equation's notation name, a child page's grid,
  a placement's source (said two sentences on) and a note's text and target. Decision 27's
  own list differs again. Section 6 records this very trap: "the older copy rebuilt a shape
  from a list of fields and left two behind" (L48). Say "every stored field but these", and
  list what is not copied: the identity, the anchor, what a frame shows, and entries in
  lists.
- **4.8 Six 3.** "A mirror in the holder's space also changes the offsets and the skew." It
  changes the angle too: a mirror taken through a turn of 30 degrees leaves a turn of -30.
  This is the window's to work out, but the brief should not state it wrongly.
- **4.9 "Each is used here in one sense only."** "Role" names three closed lists: a
  paragraph's, a run's and a cell's (data, row header, column header), and 25K says "role is
  D9's". "Part" is the crate, a part of a formula, and a source's "part names". "Place" is a
  place in an order, a place in text, and a decimal's places. The cell's list is also in no
  decision.
- **4.10 "From this text alone."** The opening says the three will build "from this text
  alone". The body cites Numbers' statements by name without their words (Len 8, Ang 4, Ang
  7, Rat 7, Dec 1 to Dec 6) and three of Numbers' refusal names (Val 14). Most are glossed in
  place; Dec 1, Dec 6 and Ang 7 are not.
- **4.11 4.14's "Met in" column.** `would_leave_none` is met in Tbl 4 too (the last row or
  column), and its cause names only "a group, a text or a table". `grid_differs` is met
  wherever 2.3 is settled. The column guides the case writer and should be complete.

## 5. Worked numbers

The reader worked every number it could in a script of whole numbers and exact fractions, run
with `python -I`. The script is at
`C:\Users\John\AppData\Local\Temp\claude\s\890688619113\scratchpad\blind_document\check.py`.
It ran, made 105 checks, and **none differs**.

- **5.1 Decision 4.** The first quarter turn of a 9 by 10 box moves its origin 9.5 and 0.5.
  All six rows of the table, at 4 turns and at 400, agree: (0, 0) four times, (2, 2) and
  (200, 200), (2, 0) and (200, 0). The reader took "the grid point nearest the middle" to be
  found with the same rule for a half as the row names, and the distance to be rounded before
  the origin is added; the table's numbers follow only on that reading, which the brief
  states. Boxes with two even or two odd sides came back to (0, 0) under all three rules.
- **5.2 Decision 6 and Six 3.** 0 plus a half turn is -180; 90 is -90; 30 is -150 and back to
  30. Scales -2 and -3 at 90 degrees and 2 and 3 at -90 give the same matrix for three
  different slants, worked exactly at quarter turns.
- **5.3 Grids and sizes.** 144,000 units to the millimetre; 14,400,000 units is 100 mm and
  the same count of child steps is a tenth of a millimetre; 5,689,600,000 by 2,641,600,000
  and 14,400,000,000 child steps (Six 6); 508,000, 609,600 and 1,219,200 units (10, 12 and 24
  points).
- **5.4 A7.** A4 is 30,240,000 by 42,768,000; 2,880,000, 7,200,000, 11,520,000, 14,400,000;
  the picture is 21,945,600 by 14,630,400; the crop's left is 7,315,200; what shows starts
  6,537,600 units in; the member's offset is 8,640,000; after the cut 3,657,600 units show,
  which is one inch. The identities [1] to [13] follow Idn 8, and the counter stands at 12
  after step 9.
- **5.5 Fig 5.** Cut to 7,315,200 wide; reset at a new width of 7,315,200; kept at twice the
  size.
- **5.6 Tables, dates, page numbers.** 256 by 256 is 65,536; the four leap years; 5 plus 2 is
  7. Tbl 8's four places and Grp 1 and Grp 2's orders were followed by hand, and agree.
- **5.7 Val 6, Val 10, Val 11.** 1.440 and 2.40; 7/2 and 3/2; 0.3333 with -1/3 lost; 0.67 and
  0.66; 2, 2, 1 and -2, -2, -1; 15 x 10^2, 0.25 x 10^3 and 17.5 x 10^2; 12.040 x 10^23; 2^63
  - 1 has 19 digits.
- **5.8 Val 13 and decision 30.** 20.70 with +181/400 and 20.69 with -219/400; 20.7 with
  +181/4,000; 12 x 10^4 with -216/625; 10 and 10 x 10^1.
- **5.9 Counts.** 4.14 has 34 names, all different; decision 23 has 18 rows; Obj 6's 17 and 8
  make Unicode's 25 white-space characters; 2^53 - 1, 2^24 and 2^31 - 1 are as written.
- **5.10 Not checked, because the reader may not see their source:** the old systems' numbers
  in sections 1 and 6 (52.3825 and 157.6175 points, 708 points, 30 frames as 38, the fault
  numbers), and whether Numbers' statements and names are as cited.

## 6. The decisions list

- **6.1 It is 58 rulings, not 37.** The sheet's table has 58 lines. That is honest, and the
  sheet is the right tool, but its first paragraph should say 58.
- **6.2 Not really decisions.** Beside 24, 25D and 25K, which are marked:
  - 19a, 19d, 22b and 25J offer no other choice. They are wording or consequences.
  - 25B is 13 and 14 again; 25H's first half is 21; 5 and 25C are one question; 25L is the
    last row of 23. The brief says so, and each could be one line on the sheet.
  - Decision 4's question of where a half goes is ruled (4.1). What is left of 4 is one real
    choice: the origin, or a stored fixed point.
  - Decision 36's first half restates N7 as ruled. Its real choice is the second half: refuse
    a move between grids at step 2, or convert.
  - Decision 20 is a reading of a ruled rule (F1 says "values") more than a choice. It still
    needs his word, because it closes open 7.
- **6.3 Not rulable in a line as they stand.**
  - 10: one sentence for section 9 and five rules, in one line of the sheet. The note rule
    and the footnote rule have nothing in common with the group rule.
  - 12a to 12d: four cases in one line, and the other choice answers only 12b.
  - 25E and 32: two other choices each, one of them partial.
  - 27: what can be copied, what a copied frame shows, and the relation rule (4.6) are three
    questions.
  - 28: no silent change of type, the order of working, and whether *choose* works one side
    are three questions with three other choices.
- **6.4 Decisions that hang on another, so the order of ruling matters.** 8 before 9a and Str
  4. 20 before 19b, 28, 29 and 30. 1 before 2, 11b and 14. 11c before 11d. 19c before 29. 25E
  before 33. 13 before 25B and 27. The sheet could show these with a word.
- **6.5 Pairs that cannot both be ruled as recommended, as written.**
  - 36 with 33 and with 25E: an object in a line has no grid (2.2).
  - 34 with 9d: the running head's text can be listed (4.5).
  - 26 with 14 and Txt 6: the grains of "wrote" let a late join through (1.2).
  - 27 with the closed list of relations in Rel 1: the copied relation cannot exist (4.6).
  - 30 with 19c: "to places" has two meanings once a power is always stored (1.7).
  None is a clash of intent. Each needs one more sentence before both can stand.
- **6.6 Costs that are not plain.**
  - 25L: "cost: not known" is honest. Two costs can be named now. Finding "the nearest page or
    child page above" (Six 6) and checking for a loop walk up the nest, so building a nest of
    100,000 one level at a time is about 5,000,000,000 steps unless the builder keeps
    something beside each object. And a nest held as things inside things is freed by a walk
    on the machine's own stack, which Grp 5 forbids; that settles how the part stores
    objects, and the plan should know it.
  - 26: the cost is stated for orders and paragraphs. Not stated: by "what it read", a copy
    of an object blocks the undo of every earlier change to the object copied.
  - 11c: storing merged cells from the start costs Tbl 5, Tbl 7, Tbl 8, three refusal names
    and a row of 4.13 at step 2. The decision gives only the cost of leaving them out.
  - 31: every caller and every case must state all 13 formats of the base style.
  - 9a: the other choice's only stated cost is that it rewords D1. What it would buy or lose
    for the author is not said.
- **6.7 Closed lists that are saved and have no decision.** The formats and their ranges (Fmt
  1), the kinds of relation (Rel 1), a cell's roles (Tbl 2) and the operations of a formula
  (Val 10) are each a closed list in the save. Decision 16 puts the roles before him; these
  four go to the builder unruled. One line each, marked as defaults, would do.
- **6.8 Rules this read says are missing would be new decisions:** a whole state in (3.1), what
  a reverse change is (1.4), and whether answers are kept inside one asking (2.1).

## 7. Size

The brief is 1,760 lines and about 25,600 words, with 120 numbered statements, 58 rulings, 34
refusal names and 16 rows of broken states. The guide calls a brief "the short written order
for building one part".

- **7.1 Can a builder hold it?** It fits in one reading, but not safely. The same rule is
  often stated two or three times: in a decision, in a statement, and in section 5 or 7. This
  read found the copies apart in five places (4.5, 4.6, 4.7, 1.11, and decision 5 against the
  sheet). A builder works one task at a time and needs the statements; a case writer needs
  the statements and section 7; neither needs the case for each decision.
- **7.2 The cleanest cut is by reader, not by subject.** Sections 1, 2 and 9 and the sheet are
  for the owner: about 700 lines of reasons, cards, other choices and history. Sections 3 to
  8 are for the planner, the case writer and the builder: about 1,000 lines. Once he rules,
  section 1 should shrink to the rulings, one line each, and the reasons should move to a
  file beside the brief. Then a rule has one home, in section 4, and a decision points to it.
- **7.3 The second cut, by subject: values and formulas, as the brief writer suggests.** It is
  clean. The guide's own row for the part reads "section 7, plus values and formulas", so the
  seam is already there. It would take decisions 19 to 21 and 28 to 30, Val 1 to Val 14, the
  two causes, section 2's notes on Numbers, and their share of sections 5 to 8: about 250
  lines. It is the only place the part rounds, and the only place open 7 touches. What
  crosses the cut is short: an identity and a name for a value; plain text; Val 7's two
  users; one row of Txt 8 (a pointer that shows a value, or a page's number); four refusal
  names; Brk 12 and Brk 16; and three rows of decision 23. The first brief must still store
  the pointer's row, so that what is saved does not change between the two halves.
- **7.4 A third cut is not clean.** Text, styles, relations and tables hold each other: a
  cell holds a text, a relation ends at a paragraph or a cell, a frame shows either. Figures
  (4.11) could stand alone but are only 60 lines.

## 8. What a later part will need, and what is here with no rule asking

**Needed and missing**

- **8.1 Step 3: a whole state in, and out.** See 3.1. Record also needs the counter and every
  set in a fixed order to seal a snapshot; Gen 6 and Gen 10 give the order for orders and say
  sets are "kept by identity", which serves if it means in order of identity. Say so.
- **8.2 Step 3: a reverse change it can save and load.** See 1.4.
- **8.3 Step 3: a name for the project in "what it wrote".** See 1.3.
- **8.4 Step 5: a figure's number.** The first script (C5) adds "a numbered caption". Decision
  21 puts figure numbers "at the steps that show them", and section 8 leaves them out. At
  step 5 the script can only type the digits as characters, which is the stale saved answer
  that decision 21 was written to prevent (P8-561). Either a pointer that shows "this
  figure's number" is stored from step 2, with the order it counts in, or the brief says
  which step adds it and that the save changes then.
- **8.5 Step 7: a stroke.** T5 bakes "outlining a stroke", and shape work is step 7. Section 8
  says paint "needs a ruling before step 10". A stroke's width, joins and ends are needed
  three steps sooner.
- **8.6 Step 8: fonts.** S1's question carries "the pinned fonts", and section 2 of the guide
  calls a font an asset. Here a font family is only a name (Fmt 1), an asset is used only by
  a source, and a source is a figure's. Nothing ties a family name to an asset, so a font
  file is "an asset no source uses" with no way to be found.
- **8.7 Step 4: links and figures for the XHTML writer.** E2 lists links. Section 8 leaves "a
  link over a run of words" out, and a reference cites only a thing in the project. No kind
  is a figure: the writer must take "whatever a *caption of* relation points to", and should
  be told so here.
- **8.8 Steps 4 and 10: moving text with what it holds.** No change moves a paragraph to
  another text, and no change carries a text pointer (Txt 4, decision 27). So a sentence with
  a footnote, a reference, a shown value or an inline equation cannot be moved; it can only
  be deleted and made again, which gives new identities and drops the relations. D11 says a
  relation "survives a move". Section 8 names the gap; it should name the step that closes
  it, because the window cannot offer cut and paste without it.
- **8.9 Step 8: text that flows round an object.** S10's trial page has "text flowing round a
  turned figure". Section 8 leaves wrap out until then. Agreed, but it is a field on an
  object and changes what is saved, which the closing lines of guide section 7 warn against.
- **8.10 Steps 6 and 12: extension data with no thing to sit on.** 25G widens D8 to "any thing
  with an identity". The project has none, so a package's settings for the whole project have
  no home; nor has a cell (decision 11b), so an importer cannot keep a cell's own numbers
  (I11) except on its paragraph.
- **8.11 Step 12: line breaks fixed in advance.** S1 and I13 carry "line breaks that are fixed
  in advance" as their own item. Here an imported break can only be U+2028 (Txt 2), the same
  character as a break the author typed, so the two cannot be told apart once stored.
- **8.12 Step 4: a trial run.** "A change takes a document and gives back the changed
  document." A trial run must keep the first document too. The brief need not say how, but
  should say whether a change may alter the document it is given, since the door's brief
  will lean on it and a paragraph may hold 1,000,000 items.

**Here with no rule asking**

- **8.13 An asset's count of bytes (Fig 1).** Document "checks neither" it nor the
  fingerprint, and nothing in the brief reads it.
- **8.14 An arc as a kind of object, beside the arc piece of a curve and the ellipse.** D7 asks
  that an arc be stored as what it is; one of the two would meet it (see 2.14).
- **8.15 A reference with no words.** "At step 2 a reference is stored with its place and what
  it cites, and no more." It can be made and can show nothing until steps 8 and 9. That is
  stated, and is storage ahead of use; the standard's section 9 would ask why now. The answer
  (the save must not change later) is fair and should be written beside it.
- **8.16 Already marked by the brief as having no footing,** and so not counted here: merged
  cells, hiding, notes, the equation as a kind, the arc piece and the spline.

## Sections that gave nothing to report

- **Words.** Apart from 4.9.
- **Decisions 3, 7, 8, 9, 11, 12, 13, 15, 16, 17 (but see 1.8), 19, 22, 23, 25A, 25C, 25F,
  25G, 25I, 29, 31, 32, 35 and 37.** Each is clear, and its statements agree with it.
- **4.1 Gen 1, Gen 3, Gen 5 to Gen 7, Gen 9.**
- **4.2 Idn 1 to Idn 4, Idn 7.**
- **4.3 Str 1 to Str 3, Str 6, Str 7, Str 9.**
- **4.4 Obj 1, Obj 3, Obj 5, Obj 7, Obj 10.** The spline's counts are the usual ones.
- **4.5 Six 1, Six 2, Six 4.**
- **4.6 Grp 1 and Grp 2's worked orders, Grp 3 to Grp 6.**
- **4.7 Txt 2 to Txt 6, Txt 8 to Txt 10.** The worked cases of typing and of marks hold.
- **4.8 Fmt 2 to Fmt 8,** apart from 1.8. Fmt 4's worked case gives 1,219,200 and slanted.
- **4.9 Rel 2, Rel 3, Rel 5.**
- **4.10 Tbl 1 to Tbl 8,** apart from 2.11. The rules for blocks are complete and agree.
- **4.11 Fig 1 to Fig 7,** apart from 8.13.
- **4.14.** One cause a row, 34 names, an order that Gen 9's example follows.
- **Section 5.** The four questions are answered, and A7's ten steps follow the statements.
- **Section 6.** The reader may not see the cards, so it could check only that each line
  points at a statement that exists; each does.
- **Section 7.** The controls beside each repetition of X10 are a good guard.
- **Section 8.** Apart from the steps named in 8.4 to 8.9.
- **Section 9.** The reader did not see draft 1 or its blind read, so it did not check the
  claims of "taken".
