# Numbers brief: blind read

**2026-12-04.** The owner asked for a blind read of `docs/briefs/NUMBERS_BRIEF.md` (draft 1)
before he rules, because a planner, a case writer and two builders working apart will build
from that text alone. The reader had only `docs/BUILD_GUIDE.md` (draft 5) and the brief. No
lesson card, look-back list, code standard, roster or other brief was read, so anything the
brief leaves to those files is reported here as not stated.

Findings are numbered F1 to F27, most harmful first inside each section. Section 7 gives the
order across sections. Labels such as "Len 5" and "decision 9" are the brief's own.

## 1. Statements that can be read two ways, or cannot be turned into a case

**F1. Dec 7 and Dbl 1: a rounded result that is an angle or a skew.** Both say the result may
be "an angle or a skew". Neither says what happens when the rounded count is outside the range
of decision 12. Ang 2 (the plain maker) refuses; Ang 3 (the second maker) brings it into range
by whole turns. The table in 3.1 lists "an angle, or a skew, out of range" as met in "Making"
only, and lists "a rounded result" for lengths only.

- Reading A: the rounded count goes through Ang 2, so out of range is a refusal.
- Reading B: it goes through Ang 3 and wraps.
- Input: the decimal 180 times 1,000,000,000/1, nearest, to an angle. A refuses; B gives
  -180,000,000,000. The decimal 270 gives a refusal under A and -90,000,000,000 under B. The
  same holds for the double 180.0 through Dbl 1.
- For a skew there is no wrapping maker, so 90 degrees is presumably a refusal, but the table
  does not list a rounded result as a place where the skew refusal is met.

**F2. Decision 5, Gen 5, Rnd 2: the closed list of causes is not in the brief.** Decision 5
says the cause is "one of a closed list in Numbers, each with a short fixed name". No list is
given, and the brief does not say the planner supplies it. Two builders will write two lists.
The case writer cannot write the X6 case "hand back a different cause" without knowing at
least two members. Section 6 says "that the list of causes is the right one" cannot be proved
yet, which suggests a first list exists somewhere; a builder with only the brief has none.

**F3. Dec 4: a product that does not fit, when the caller asks for fewer places.** The second
sentence says "more than 18 places or 18 digits is a refusal". The third says the caller may
ask for fewer places and "the exact product is then rounded once". Gen 7 says a refusal always
means the result itself does not fit, never a working value.

- Reading A: the exact product must itself be a decimal (at most 18 digits and 18 places)
  before it can be rounded; otherwise refusal.
- Reading B: only the rounded result must fit.
- Input 1: 123456789.123456789 times 2.000000001, to 9 places, nearest. The exact product is
  246913578.370370367123456789: 18 places, 27 digits. A refuses. B gives 246913578.370370367
  (18 digits, fits) with a loss.
- Input 2: 0.0000000001 times 0.0000000001 (10 places each), to 18 places, nearest. The exact
  product has 20 places. A refuses. B gives 0.000000000000000000, lost -1/100.
- Also not stated: whether "fewer" means fewer than the sum of the two counts, and what asking
  for the sum itself, or for more, does.

**F4. Gen 4 and the table in 3.1: how many refusal names, and which wins.** Section 5 says
"every refusal case checks the fixed name", and X6 plants "refuse under the wrong fixed name".
The table has seven rows, but:

- "A length or child-step count out of range" may be one name or two. So may "an angle, or a
  skew, out of range". Input: 2^53 made as a child-step count: same name as for a length, or
  its own?
- No order is given when two causes hold at once. Input: 1 divided by 0 to 19 places: "dividing
  by zero" or "a decimal that will not fit"? Input: a length divided by the ratio 0/1: the
  table gives "dividing by zero" under "turning over a zero ratio", but Len 5 does not say so.
- Asking for a count of places outside 0 to 18 in Dec 4, Dec 5 or Dec 6 has no stated name.
  Input: 1.2 taken to 19 places.
- If the names are the planner's to choose, the brief does not say that the table's rows are
  the complete list of names.

**F5. Ang 7: what a flip is as an operation.** "A flip changes the sign of one length of a
pair." Which one is not stated, and it is not clear whether a flip is an operation of its own
or only Len 4's change of sign used by a later part (decision 7(b) says there is "no flip
mark"). Input: flip (9, 10). One reading gives (-9, 10), another (9, -10), a third says there
is no such operation and the caller changes a sign. Section 6 needs "1,000 flips" and section
5 says "Ang 7, repeated", so a case must be written.

**F6. Ang 6: what the turn takes.** Ang 5 answers 0 to 3 or "not a quarter turn". Ang 6 turns
a pair "by quarter turns". It does not say whether the operation takes a count from 0 to 3, any
whole number, or an angle. Input: a count of 4, 5 or -1; or the angle 90,000,000,001. Each
could be the start again, a refusal, or impossible by type. "Four give back the start" reads
equally as one turn applied four times.

**F7. Rat 7 and the table in 3.1: a refusal that cannot happen.** Rat 7 says a decimal becomes
a ratio "exactly, or is refused", and the table lists "from a decimal" under "a ratio that will
not fit". By Dec 1 the digits are at most 10^18 - 1 and the bottom at most 10^18; both are
below 2^63 - 1. So no decimal can fail. Section 5 says every cause of refusal in 3.1 "is caused
by a case"; if that is read per entry of "met in", this entry has no possible case. The same
doubt touches "a decimal that will not fit: making, and every decimal operation": comparing by
amount (Dec 2) and Dec 7 cannot give that refusal.

**F8. Section 6, X6: is the fault list complete?** Guide X6 (proposed) wants a planted fault
"for each rule a part's tests cite". The brief's statements cite many rules its fault list does
not cover: G1 (Gen 1), H7 (Gen 3), C3 (Rat 5), I4 and T6 (Len 6), I6 (Rat 7), X9 and X10 (Chi
3, Chi 5), D3, and G1, T4 and I5 for the door of decision 14. Reading A: the list is the whole
duty. Reading B: it is a minimum and the case writer must add a fault for every cited rule.
The door of decision 14 has no fault listed at all.

**F9. Section 6, the fixed-seed samples.** "4,000 fixed-seed moves in five orders give one
total": no bound is put on the size of a move. With moves drawn from the whole range a partial
sum leaves the range in one order and not in another, and Len 3 then refuses. The expected
result is only definite if the moves are sized so no partial sum can leave the range. The same
is true of the 65 positions and the 200 origins of the 13,000 check (origin plus scaled
position must fit). The generator and seeds are also not named; with no outside code (H14) the
case writer must invent one.

**F10. Section 6, the 13,000 check: the order of steps for a placement.** Each position is
"brought to units by Chi 6, nearest", with an origin in units and, for one kind, a quarter
turn. Section 2 says Numbers joins nothing, so the order (turn, then scale and change grid,
then add the origin) is the case writer's guess. For these three kinds the orders agree, since
halves go away from zero, but the brief should say so. For the two-level run, "the count that
differs ... is reported" is not a pass or fail; only "each difference must be exactly one
unit" is. Whether a count of 0 fails there (as it does for the control) is not stated.

**F11. Dec 2: order between decimals of one amount.** "The same value only with the same
digits and the same places" fixes equality. No ordering is given. Guide H4 forbids unordered
collections in the core, so a later part will sort decimals. Input: sort 1.20 and 1.2. One
reading: they tie (order by amount). Another: a total order by amount and then places. A third:
no ordering on the type at all.

**F12. Dbl 3: "whether that is exact".** It can mean "the double times the ratio was a whole
number, so nothing was lost" or "the double held the typed value exactly". Dbl 4's example fits
only the first, so one clause would settle it.

**F13. Len 1: "the part names three measures".** It is not said whether a measure is a ratio
(50,800/1), a plain whole number, or a typed constant, nor whether the same three exist for
child steps (52,019,200, 3,745,382,400 and 147,456,000) and one for degrees (Ang 1). Dec 7
needs "the steps in one of what was typed" for each target.

**F14. Dec 5: a direction is missing.** "20.695475 to two places is 20.70, lost +181/400" names
no direction. Nearest and up give it; down gives 20.69, lost -219/400.

## 2. Results at a limit, at zero or for a negative that are not stated

Besides F1, F3, F4 and F6 above:

- **F15. Ang 3, negative end.** Only positive inputs are worked. The negative end is where a
  truncating remainder goes wrong. By my working -9,223,372,036,854,775,808 gives
  43,145,224,192, and -180,000,000,001 gives 179,999,999,999. Neither is in the brief.
- **F16. Decimal, change of sign.** Lengths, ratios, angles, skews and child-step counts all
  state a change of sign. Decimals do not. It is not said whether the operation exists.
- **F17. Angle, compare.** Len 4 and Skw 1 say the type compares. Ang 1 to Ang 7 do not say
  whether angles have an order (is -180,000,000,000 less than 179,999,999,999?) or only equal.
- **F18. The door of decision 14, far ends.** Not stated: the smallest double (about 4.9 x
  10^-324) times a large ratio, up (presumably 1, "not exact"); a huge finite double such as
  10^308 (presumably the target's out-of-range refusal, not "not finite"); a zero ratio with an
  infinite double (presumably "not finite"). Gen 7 says every working value fits 128 bits; a
  double's exact value can need about 1,074 bits below the point or 1,024 above, and the brief
  does not show how the door stays inside 128 bits. "The builder shows this" (Gen 7) leaves it
  to the builder.
- **F19. Smaller unstated cases, each derivable but worth one worked line.**
  - Rat 2: 1/-2^63 (refusal, bottom too large) and -2^63/-2^63 (1/1): the sign moves before
    the cancelling, so the working must be wider than 64 bits.
  - Chi 3: the negative limit, -8,796,093,022,208 units (refusal).
  - Dec 4: zero with 18 places times zero with 1 place: 19 places, so a refusal though the
    amount is zero.
  - Dec 5: to more places than 18, and to the same count of places.
  - Dec 6: a zero dividend; the divisors 0, 0.0 and 0.00 all refused.
  - Len 5 and Chi 6: times the ratio 0/1 (zero, lost 0/1).
  - Chi 6: the range check on the rounded result is stated in Len 5 but not repeated.
  - Table in 3.4: the row -1,587.5 gives no "lost" figures (they are -1/2, -1/2, +1/2).

## 3. Terms used but not defined in the brief or in guide section 2

- **F20. "Door".** Guide section 2 defines the door as "the one way to read or change a
  document". Decision 14 and section 3.8 use "a door from a double" for something else. Guide
  H10 wants names taken from section 2, and the brief says only one term is new.
- **F21. Terms the statements rest on, none in section 2:** "lost", "cause", "direction",
  "nearest / down / up", "quarter turn" (the guide says "right angle"), "flip" (used in N6, not
  defined), "the child grid", "places", "digits", "amount", "step" as a general word (Dec 7
  defines it in brackets only), "measure", "turning over" a ratio, "first axis" and "second
  axis". Decision 15 lists only "child step", "skews" and "the child grid" for the guide.
- **Roles and files:** "planner", "case writer", "second opinion", "the other model family" and
  "W4" are not in the guide (section 18 has no such roles and no W rules). Many statements rest
  on "standard section 4, 5, 6, 9" (Gen 2, Gen 4, Rnd 1), which this reader was told not to
  open; Rnd 1's "cannot drop what a rounding hands back without the build failing" has no
  meaning from the brief alone.
- **History words in section 5 only:** "share", "wash", "glyph" (the guide says "shape"), "the
  old newer engine" (decision 7), "three-four-five turn". They do no harm to a builder but a
  case writer cannot tell what L30's "wash" test was.
- **"Plain types"** is the guide's phrase (section 9) and is not defined there either; decision
  14 leans on it (see F23).

## 4. Contradictions

**Inside the brief**

- **F22. Gen 6 and section 2 against Dbl 3.** Gen 6: "Nothing in the part hands out a double."
  Section 2: "Nothing here hands a double out." Dbl 3: the door "hands back ... the double
  given bit for bit". Either the double comes back as a double, which breaks Gen 6, or as a
  64-bit whole number of its bits, which the brief does not say.
- **F22 (second half). Rnd 2 against Dbl 1 and Dbl 3.** Dbl 1 calls the door "a named
  rounding". Rnd 2 says a named rounding hands back three things, one being what was lost in
  the form of decision 4. Dbl 3 hands back four things and no loss in that form. A case writer
  following "every rounding case checks lost as two whole numbers" (section 5, L8) cannot do so
  for Dbl 4.
- **F7** above: Rat 7's refusal against Dec 1's limits.
- **F24. Decision 8 cites L12** for the old main grid leaving 65,536 for 50,800. Everywhere
  else L12 is the overflow when nearest doubled the remainder (Rnd 4, section 5), and the grid
  facts are under L1 and L14. This looks like a wrong look-back number; I could not check it.

**Against the guide**

- **F23. Decision 14 against section 9 (proposed) and the Numbers row.** The brief says the
  window, the importers and shape work "may use the plain types of Numbers (section 9)". The
  table lets drawing and the window use only the door, plus "the plain types of Numbers and
  Document". Calling a Numbers operation that rounds is more than using a type, on a plain
  reading; and the Numbers row says "Whole". F1 (ruled) is not broken if reading bits is not
  computing, as the brief argues. Decision 15 does not list this wording among what would
  follow.
- **Guide section 2, "named rounding ... hands back what was lost"** (N3 is ruled; the wording
  in section 2 is not labelled). Dbl 3 hands back the means to work the loss out, not the loss.
  See F22.
- **N1 (ruled)** "held in 64 bits" against decision 2's 2^53 - 1. The brief says so itself.
- **N4 (ruled)** "positive 64-bit bottom" against decision 3's 2^63 - 1. The brief says so.
- **N7 (proposed)** "each level keeps its numbers on its own grid". Decision 8 gives every
  child, at any depth, the same one child grid. That fits the words but is a choice the guide
  does not make; see F26.
- **Section 6 table (proposed), flip stored in "Angle"** against T1. The brief says so
  (decision 7).
- **X3 (proposed), one test program per crate,** against decision 10's proof by "a program
  that mixes the two and fails to build". The brief leaves the how to the planner but does not
  name the clash.
- **X6 (proposed):** see F8.
- **H10 (proposed):** see F20 and F21.

## 5. Worked numbers

I recomputed every worked number I could reach with exact whole-number and fraction
arithmetic in Python. **None is wrong.** The ones most worth a second look, with working:

- Decision 2: (2^53 - 1) / 144,000 units per mm = 62,549.99 km. Chi 2: divided by 1,024 is
  61.08 km. Len 1: 50,800 x 72 = 3,657,600; / 25.4 = 144,000.
- Decision 8: 0.1 micrometre = 144 x 0.1 = 14.4 units; x 1,024 = 14,745.6; x 1,000 = 14,400.
- Len 7: exact value is L + L/(2^63 - 2) with L = 2^53 - 1; the fraction is about 0.00098, so
  down and nearest give L and lost is -L/(2^63 - 2). The two numbers share no factor, so it is
  in lowest terms. Up gives L + 1, out of range.
- Rat 2: -2^63 / 2 = -4,611,686,018,427,387,904. Rat 6: with a = 2^63 - 2, the cross products
  are a^2 - 1 and a^2.
- Rnd 4: 10^18 x (2^63 - 1) has 123 bits. The lost figure is 1 - (2^63 - 1)/(2(2^63 - 2)) =
  (2^63 - 3)/(2^64 - 4) = 9,223,372,036,854,775,805/18,446,744,073,709,551,612, lowest terms.
- Table in 3.4: all seven rows agree with "result minus exact".
- Dec 5: (20.70 - 20.695475) / 0.01 = 0.4525 = 181/400. Dec 7: 12.5 x 144,000 = 1,800,000;
  1.2 x 50,800 = 60,960; 0.00001 x 50,800 = 0.508, and 1 - 0.508 = 123/250.
- Ang 3: (2^63 - 1 + 180,000,000,000) mod 360,000,000,000, less 180,000,000,000, is
  -43,145,224,193.
- Chi 3: (2^43 - 1) x 1,024 = 2^53 - 1,024 = 9,007,199,254,739,968; 2^43 x 1,024 = 2^53, one
  past the limit. Chi 7: 1,331 x 5 / (4 x 1,024) = 6,655/4,096 = 1.6248. Chi 8: 1,535/3 =
  511.67, to 512 (lost +1/3); 512/1,024 = 0.5, to 1; 1,535/3,072 = 0.49967, to 0. The bound
  1/2 + r/2,048 follows from half a child step (1/2,048 unit) times r, plus half a unit.
- Dbl 4: the double 0.1 is 0.1000000000000000055...; times 50,800 it is 5,080 plus about
  2.8 x 10^-13, so 5,080 and not exact.
- Section 6: 112 x 52,019,200 = 5,826,150,400; 52 x 52,019,200 = 2,704,998,400; 65 x 200 =
  13,000; 5,080 x 10,000 = 50,800,000; 4,000 x 90 degrees = 1,000 whole turns. "Each
  difference exactly one unit" holds for ratios up to one: the two answers lie within
  1/2 + 1/2,048 and within 1/2 of the same exact value.
- Section 5, L12 cases: 2^126/(2^127 - 1) is just over a half and (2^126 - 1)/(2^127 - 1) just
  under. L13: 12,703 units is 0.25006 point, shown as 0.25, read back as 12,700.
- Gen 7, checked for the brief's limits: length times top is 116 bits; Chi 6's count times top
  times 1,024 is 126 bits; the sum in Rat 5 reaches 127 bits; Dec 7's top side is 123 bits.
  All fit. Dec 6 needs care: 10^18 x 10^36 does not fit, so the builder must refuse on the
  size of the result before forming it (possible, since a result that fits keeps the working
  value under 10^36).

One number I could not confirm from the brief alone: L30's "18 and 35 units". Half of
4,000,000,000,000 units times the sine of one nanodegree is 34.9, which matches 35; 18 would
need the other half-side to be about 1,000,000,000,000, which the brief does not give.

## 6. The decisions for the owner

Decisions 1, 3, 4, 6, 9, 10, 11, 12 and 13 read clearly: the choice, the reason and the other
choice or the cost are each in plain sight. The rest:

- **F25. Decision 2: the cost of the other choice is not stated.** The whole brief is worked on
  2^53 - 1. With the full 2^63 - 1, Chi 6's working value (count times top times 1,024) is 136
  bits, so Gen 7 fails; Rnd 4's "123-bit" largest divisor, Chi 3's limit, Len 7 and Dbl 4 all
  change. The owner should see that choosing the wider range reopens section 3, not one line.
- **F26. Decision 8 asks one question and argues a second.** The question is "fixed, or chosen
  per child", and the answer "fixed". The reason then argues that 1,024 holds halvings, not
  tenths, and shows 1,000 doing better, without saying whether the owner is asked to choose
  between 1,024 and 1,000. It also does not say plainly that a child of a child gets no finer
  grid than its parent, which is what "one child grid" means for D3 and I12.
- **Decision 5** asks him to approve a closed list he is not shown (F2). The cost, that every
  later part must change Numbers to add a cause, is stated.
- **Decision 7** bundles three rulings (what Numbers does, how a flip is stored, which way is
  positive) and a guide contradiction under one "accept". He may want to rule (b) apart.
  Whether the second axis points down the page, which is what makes (c) clockwise or not, is
  not said.
- **Decision 14** states the choice and the other choice. It does not state that "yes" puts a
  double into the one part whose row says "Whole", that the window would call a Numbers
  operation directly (F23), or that the door breaks the brief's own Gen 6 as written (F22).
- **F27. Decision 15 is not a decision.** It is a list of guide edits that would follow, and it
  is short: missing are the wording for N4 (decision 3), N3 (decisions 4 to 6), N5 (decisions
  12 and 13), section 9 for the door from a double, and the section 2 terms of F21. It is not
  clear what he is asked to say yes to.

## 7. Order of harm, and the verdict

By harm if built as written:

1. F1: typing or dragging an angle past a half turn refuses in one build and wraps in another.
2. F2: no list of causes; every rounding call in both builds depends on it.
3. F22 and F23: the door from a double contradicts Gen 6, Rnd 2 and section 9 as written.
4. F3: decimal multiply to fewer places refuses or rounds, depending on the reader.
5. F4: refusal names, their number and their order when two apply.
6. F5 and F6: the flip and the quarter-turn operations have no definite inputs.
7. F25 and F26: two decisions whose real cost or real question is not in plain sight.
8. F7, F8, F9, F10: cases that cannot be written, or whose pass mark is not definite.
9. F11 to F21, F24, F27: missing end cases, terms and a doubtful citation.

Sections with nothing harmful to report: section 5 (no wrong number found), the brief's
section 4 (the four questions and A7), and the ratio statements Rat 1 to Rat 6.

**Verdict: only sentence-level fixes found.** No worked number is wrong and no statement needs
a new design; each finding closes with a sentence, a table row or a short list (F2's list of
causes and the door's hand-back in F22 are the largest, and both are a few lines once the
owner has ruled on decisions 5 and 14).
