# Amendments owed to the guide and the roster: a draft

**Draft, 2026-12-19, written on the lead's order, on the owner's word that day ("yes, commit and
push, and start all three").** It is for the owner to rule on. It changes nothing by itself.
`docs/BUILD_GUIDE.md`, `docs/AGENT_ROSTER.md` and `docs/CODE_STANDARD.md` are not edited here;
only his word changes them.

**Why.** On 2026-12-19 the owner made about 25 rulings on the text engine and the distributor.
Several change or outgrow wording in the guide and the roster. Nothing may be built against a
guide that says otherwise.

**How to read it.** One entry per amendment, in the order a reader of the guide meets them, then
the roster, then the code standard. Each entry gives:

- the rule or passage, with its file and line numbers;
- the wording today, quoted exactly;
- what outgrows it: a ruling, with the owner's words and date as the briefs record them, or a
  finding;
- the proposed new wording;
- what else must change with it;
- whether it is **needed before the first build step** or **can wait**, and why.

"Ruled" here means only what `docs/briefs/TEXT_ENGINE_BRIEF.md` (draft 7) or
`docs/briefs/DISTRIBUTOR_BRIEF.md` (draft 5) records with the owner's words. Everything else is
**proposed**. Every proposed new wording below is itself proposed, even where the ruling behind it
is ruled. "The engine brief" and "the distributor brief" are those two files. "The review" is
`docs/reviews/DISTRIBUTOR_TEXT_ENGINE_SECOND_OPINION_2026-12-19.md`. "The seam sheet" and "the
placement sheet" are `docs/briefs/TEXT_SEAM_RULING_SHEET.md` and
`docs/briefs/PLACEMENT_WORK_RULING_SHEET.md`. "The gate's table" is `xtask/src/parts.rs`.

**The first build step,** as the lead names it, is the two Numbers operations: the badness of a
line, with the cause `line_badness`, and sharing a length by weights. Numbers is already one of
roster rule W1's three parts, so they are built twice under W1 as it stands.

Twenty-five entries follow (23 to 25 were added on 2026-12-20, on the owner's word that day). The
two lists at the end sort them.

---

## 1. Guide section 2, Docket and Linked text; and D1: one docket, several stories

**Where.** `docs/BUILD_GUIDE.md` lines 86-89 (Docket), 107 (Linked text), 108 (Distributor),
357-358 (D1). Also S1, line 547, and S5, line 561, which say "the docket's text".

**Today.**

> - **Docket:** a run of pages together with the text that flows through them. A project has

> - **Linked text:** the text a docket owns. It flows through that docket's frames in order.

> - **Distributor:** the part that sends linked text into frames.

> - **D1.** A project holds dockets. A docket owns its pages and its linked text. A page holds
>   frames and other objects. **(ruled)**

**What outgrows it.** The owner's statement, 2026-12-19, as both briefs record it: "A docket may
own the text and group it, but it doesn't necessarily only have one. Multiple articles can appear
in a docket so a few would be chained together but to the other one because they don't belong to
them." And the word, ruled the same day: "story, keep it as the code has it". Line 107 reads as
one text and one run of frames per docket. That no longer holds.

**Proposed new wording.**

- **Story:** one text in a docket, with its own chain of frames. A docket may hold several
  stories. **(ruled 2026-12-19)**
- **Chain:** the frames one story flows through, in order. A chain never joins another story's
  chain. **(ruled 2026-12-19)**
- **Linked text:** a story's text. It flows through that story's chain in order.
- **Distributor:** the part that sends each story's text into its chain of frames. It works one
  story at a time. (*The second sentence is proposed: distributor brief, decision 34.*)
- **D1.** A project holds dockets. A docket owns its pages and its stories. A page holds frames
  and other objects. **(ruled; "stories" ruled 2026-12-19)**
- In S1 and S5, "the docket's text" becomes "the story's text".

D1 is ruled, so its new word needs his word as well as the rest.

**What else must change.** `docs/WORDS.md`, by the word keeper. The two kinds of title (one tied
to a story, one tied to a frame) need words of their own (distributor brief, section 8). The
project map's "text flow" (M1, line 922) can stay.

**When.** Can wait. Not needed for the two Numbers operations. Needed before the landing is
written per story (the consolidated plan's step C3; distributor brief, section 14).

---

## 2. Guide section 2, Typst, Text engine, Placer and Stand-in engine

**Where.** Lines 149-154.

**Today.**

> - **Typst:** the outside typesetting program Verity uses to break text into lines.
> - **Text engine:** the sealed part that turns text and frame shapes into lines.
> - **Seam:** the small fixed question and answer between the text engine and everything else.
> - **Stand-in engine:** a very simple second text engine used to prove the seam and to build
>   against.
> - **Placer:** the last step inside the text engine. It sets every drawn shape in whole units.

**What outgrows it.** Ruled, the owner, 2026-12-19: "Typst is being retired for our own code. we
are working it out of the program." Proposed in the engine brief (decisions 12, 13, 40): the
engine is two parts, a breaker and a measurer; "the placer" leaves the engine, since placing in
frames is the distributor's. The review lists "placer" as a word with two meanings (finding 25).

**Proposed new wording.**

- **Typst:** an outside typesetting program. Verity's own code no longer uses it to break text.
  **(ruled 2026-12-19)** The Windows host still uses it for native inserts until its retirement
  at stage 5 of the build order.
- **Text engine:** Verity's own part that turns a paragraph and a list of line widths into lines.
  It is two crates: the breaker and the measurer.
- **Breaker:** the part of the text engine that chooses where lines break. It sees boxes, glue,
  break points and tabs, never a letter or a font, and works in whole numbers.
- **Measurer:** the part of the text engine that reads fonts, shapes text and makes the pieces
  the breaker works on.
- **Stand-in engine:** a very simple measurer that makes boxes of one width, used to prove the
  seam and to build against.
- **Placer:** struck, or kept only for setting each piece along a line (`line_place`). The word
  keeper rules which.

Only the Typst line is ruled. The rest is proposed.

**What else must change.** Entries 10, 11, 13, 14, 18 and 20, which use these words.

**When.** Can wait. Needed before the breaker's crate is made.

---

## 3. Guide section 2: words the two rulings need

**Where.** Section 2, lines 34-194, and rule H10, line 807: "Names are plain words taken from
section 2. A new term is added there first."

**Today.** None of these words is in section 2: badness, strain, shortfall, give, weight, story,
chain, scheme, line breaking preset, search, rules number, reach, rise, fall, ink, provisional
layout, landing, strip, band, settling need, lap, observation lap, flag.

**What outgrows it.** Ruled, 2026-12-19: "yes, the exact form with line_badness in Numbers"
(engine brief, decisions 51 and 52). Ruled the same day, on sharing ("A", decision 35): Numbers
gains "share a length by weights". Ruled the same day: "yes, rule the three layers and work TeX
on paper now" (decision 63), which brings line breaking preset, scheme and search.
The distributor brief's
section 8 and the review's finding 25 list the rest.

**A clash.** Section 2 already has **Mark** (line 54): "what stands for a loss too fine to state
as a fraction." The "mark" ruled on 2026-12-19 is a different thing: whether a document needs
page numbers, footnotes or neither (entry 17). Two meanings of one word may not conflict (roster,
section 4). **Ruled 2026-12-20:** the new one is the document's **settling need**, with those
three values; something shown to the author about a paragraph or a layout is a **flag**.

**Proposed new wording, first group (for the two Numbers operations).**

- **Shortfall:** how much narrower a line's natural width is than the width it must fill. Below
  nought when the line is too wide.
- **Give:** how far a line's spaces, and any other allowed thing, may stretch or shrink.
- **Strain:** a line's shortfall over its give, as an exact ratio.
- **Badness:** one hundred times the cube of a line's strain, to the nearest hundredth, never
  more than 10,000. **(ruled 2026-12-19)**
- **Weight:** one share's claim when a length is shared out in proportion. Equal shares are the
  case of equal weights. **(ruled 2026-12-19, as to sharing in proportion)**

**Second group (for the breaker and the distributor).** Story and chain (entry 1); preset, scheme
and search (entry 15); rules number (entry 15); reach, rise, fall, ink and landing (distributor
brief, section 8); provisional layout (entry 16); the settling need, lap and observation lap
(entries 17 and 23).

**What else must change.** `docs/WORDS.md`, by the word keeper.

**When.** The first group is **needed before the first build step**: H10 asks for the word before
the name, and the two operations are named by these words. The second group can wait for the step
that first uses each word.

---

## 4. Guide section 2, Unit; and section 1: the window's scale

**Where.** Lines 38-39 (Unit). Section 1, lines 28-30.

**Today.**

> - **Unit:** the grid step. There are 50,800 units in one point (a point is 1/72 inch). The
>   owner also calls it the quarter-EMU or QEMU. It has nothing to do with the machine emulator.

> It stores every position as a whole number on a fixed grid, so nothing can drift. A page

**What outgrows it.** Ruled, 2026-12-19: "B now, A as the stated destination." As both briefs and
`docs/TECH_DEBT.md` ("The window has no stated scale") record it: one window count is exactly one
point, 50,800 units; everything new, the breaker first, works in the guide's unit; counts are
multiplied going in, which is exact, and answers are kept fine and turned into pixels only when
drawn; the window's full move to the guide's unit, with real paper sizes, is the destination. The
guide is silent on the window's own counts today, and the window does not use the unit.

**Proposed new wording,** after the Unit entry:

- **Window count:** the Windows host's own measure today. One window count is exactly one point,
  which is 50,800 units. New work is done in units: a window count is multiplied by 50,800 on the
  way in, which is exact, and an answer is turned into pixels only when it is drawn. The host's
  own move to units, with real paper sizes, is owed before its save is promised to anyone
  outside. **(ruled 2026-12-19)**

Section 1 needs no change: it states the aim, and the debt is recorded.

**What else must change.** Nothing in the gate's table. The roundings in the way back, from units
to window counts or pixels, are entry 7.

**When.** Can wait. Needed before the breaker, which is the first new work in units. The two
Numbers operations take counts of steps and do not depend on a step's size.

---

## 5. Guide section 2, Settle

**Where.** Lines 155-156.

**Today.**

> - **Settle:** to finish working something out exactly. Before that the window may show a
>   **quick answer**.

**What outgrows it.** Ruled, 2026-12-19: a document whose settling need is neither page numbers
nor footnotes is laid out once, "settled by definition" (engine brief, section 2a). Ruled the
same day: "yes, the last layout marked with what keeps moving". So the laps can stop and hand out
a whole, usable layout that is **not** settled. Ruled the same day: "yes, rule it with both
softenings", which brings a provisional layout while typing. The distributor brief (section 8)
asks that "settled" mean a finished, stable answer, apart from a usable answer handed out when
the laps stop.

**Proposed new wording.**

- **Settle:** to finish working something out exactly. A layout is settled when another lap would
  change nothing; a document whose settling need is neither page numbers nor footnotes is settled
  once it is laid out. Before that the window may show a **quick answer** or a **provisional
  layout**. A layout handed out when the laps stop without settling is **not settled**, and is
  flagged so.

**What else must change.** `docs/WORDS.md`.

**When.** Can wait. Needed before the laps are built (entry 17).

---

## 6. G4: the journal decides, and a missing proof

**Where.** Lines 207-209.

**Today.**

> - **G4. The project journal decides.** Everything else, including the page journal, the asset
>   journal and the diary, can be rebuilt from it. Snapshots are part of the journal. The one
>   exception is a plugin's own journal (O3), which the document never depends on. **(ruled)**

**What bears on it.** Proposed in the engine brief: the rules number is the author's, stored in
the project and changed by a record (decision 32); a document names its scheme (decision 66); a
proof of a layout may be saved, but is never loaded or trusted (section 8.3). The review
(finding 25): "The authored rules number cannot be overridden by a missing derived proof."

**Confirmed: G4 already means this.** The rules number and the scheme's name would be authored
facts in the journal. A proof would be "everything else": rebuildable, compared only. So a missing
proof cannot change the rules number under G4 as written. The engine brief (section 8.1) says so
in its own words.

**Proposed new wording.** None. G4 is ruled and needs no change. The rules number and the scheme
are written into a rule of their own (entry 15), which cites G4.

**When.** Nothing to do now.

---

## 7. N3: the named causes the rulings bring

**Where.** Lines 224-234.

**Today.**

> - **N3.** There is no default rounding. Every rounding is a named rounding. **(ruled)**
>   The directions are nearest, down and up. Nearest sends an exact half away from zero. A
>   distance measured from an origin is rounded first, and the origin is added after. A named
>   rounding hands back the result, what was lost as an exact fraction of one step, and its
>   cause, which is one of a fixed list kept in Numbers. **(ruled 2026-12-10)**

N3 does not list the causes. The list is in Numbers (`crates/numbers/src/rounding.rs`), and its
history is in `docs/briefs/ROUNDING_CAUSES.md` and in rulings 11 and 12 of 2026-12-10 ("a new
cause is ruled with the part that first uses it and built then; equal shares of a length come at
step 8", the placement sheet, line 81).

**What outgrows it.**

- **`line_badness`.** Ruled, 2026-12-19: "yes, the exact form with line_badness in Numbers"
  (engine brief, decisions 51 and 52). A new operation in Numbers and a new cause.
- **Sharing by weights.** Ruled, 2026-12-19 ("A", engine brief decision 35): spare room on a line
  is shared among its spaces in proportion to each one's give. The engine brief records that this
  "replaces the ruling of 2026-12-10 (text seam questions 11 and 12) for equal shares. Numbers
  gains 'share a length by weights'; equal sharing is the case of equal weights."
- **Conversions.** Proposed in the engine brief (section 2a): a font's units to whole units, once
  per advance, by a named rounding; a style's fractions to whole steps, by a named rounding; a
  font's rise and fall and each line's ink, likewise. From the window's scale (entry 4): a window
  count to units is exact and needs no rounding; units back to window counts or to pixels for
  drawing is a rounding where it loses a fraction. Today the host divides with no name
  (`desktop/src/font/raster.rs` 93-101; the review, finding 25).

**Proposed new wording,** added after the ruled text, in N3's own style:

  The badness of a line is worked in Numbers by the cause `line_badness`: one hundred times the
  cube of its strain, an exact ratio, rounded once to the nearest hundredth, and never more than
  10,000. **(ruled 2026-12-19)** It works in 128-bit working values and hands back only the
  rounded badness and its loss; a cubed ratio is never held as a ratio (N4).
  A length is shared out by weights in Numbers; equal shares are the case of equal weights. This
  replaces the equal shares ruled for step 8 on 2026-12-10. **(ruled 2026-12-19)** Which share
  takes the units left over, and the cause the sharing rounds by, are ruled with the operation.
  Every conversion from a font's units, from a style's fractions, and from units back to the
  window's counts or to pixels is a named rounding. A window count going into units is
  multiplied, which is exact.

**Two points this cannot settle, needing his word before the operation is built.**

1. **The cause for sharing.** The engine brief says each place is taken "under the existing named
   rounding `line_place`". But the seam sheet, row C, finds `line_place` is in Numbers without a
   ruling: it "conflicts with question 11, ruled: the cause was to be ruled with this brief, which
   is not ruled." Whether the ruling "A" on sharing also rules `line_place` is not recorded.
2. **The units left over.** The placement sheet, row D: "No rule yet says who takes the units left
   over." Today's columns give them to the first columns. Sharing by weights needs that rule.

**What else must change.** The seam sheet, row 23 and its "Ruled already" row for questions 11
and 12: equal shares replaced. The placement sheet, rows 16b and 17b and its line 81: the same.
`docs/briefs/ROUNDING_CAUSES.md`: add `line_badness`, and the sharing cause once ruled. The engine
brief, section 12, already asks that the move to sharing in proportion "be squared with that
history explicitly".

**When.** `line_badness`, sharing by weights, and the two points above are **needed before the
first build step**: they are the step. The conversions can wait for the measurer and the breaker.

---

## 8. N4: a cubed ratio is not a ratio

**Where.** Lines 235-239.

**Today.**

> - **N4.** A scale is an exact ratio of two whole numbers, so 1:50 is exact. The ratio is
>   kept in lowest terms, with a top from -(2^63 - 1) to 2^63 - 1 and a bottom from 1 to
>   2^63 - 1, so changing a ratio's sign always fits and turning it over is refused for zero

**What bears on it.** The review (finding 25): "Do not promise that a cubed ratio can live in the
published Ratio type." The engine brief (section 4): "A cubed ratio cannot be held in Numbers'
published `Ratio` (N4)."

**Proposed new wording.** None in N4. N4 is ruled and stays true. The sentence in entry 7 ("a
cubed ratio is never held as a ratio") carries the point.

**When.** Needed before the first build step only through entry 7.

---

## 9. N6: exact values at 30 and 45 degrees

**Where.** Lines 247-254.

**Today.** The rule already holds the ruling, with its label:

> 30 degrees the sine or the cosine is exactly plus or minus one half, and the tangent of a
> skew of exactly 45 degrees is exactly plus or minus one. A result that is then exactly a
> half rounds by the ruled tie rule and is not refused as uncertain. Apart from the right
> angles above, no other angle in whole billionths of a degree has a sine or cosine of a
> half, and no other skew has a tangent of one. **(ruled 2026-12-19)**

**Confirmed.** The wording needs nothing. Both briefs keep it (engine brief, section 1;
distributor brief, section 7e).

**When.** Nothing to do.

---

## 10. F1, F2 and F3: doubles in line breaking, and Typst's pinned version

**Where.** Lines 293-301.

**Today.**

> - **F1. The core computes only in whole numbers,** except inside shape work and the text
>   engine (F2). That covers the document, the records, placement work and values. **(ruled)**
> - **F2. Strict doubles are used for exactly four jobs:** breaking text into lines; shape work
>   (rule T7 and baking); reading other programs' files in; and writing finished answers out.
>   The first two are inside the core, each in its own part. **(proposed; open 6 for line
>   breaking)**
> - **F3. Strict means:** no fast-math; fused multiply-add never used; Verity's own sine and
>   cosine; sums and collections taken in a fixed order, also in parallel work; and pinned
>   fonts, shaping tables and Typst version. **(proposed)**

**What outgrows it.** Typst's retirement, ruled 2026-12-19 (entry 2). The exact badness in
Numbers, ruled the same day (entry 7). Proposed in the engine brief, decision 2: the breaker
works in whole steps and exact ratios throughout, with no double. The measurer stays in the host
at first (decision 40).

**Proposed new wording.**

- **F1.** The core computes only in whole numbers, except inside shape work (F2). That covers the
  document, the records, placement work, the breaker and values. **(ruled; the breaker added by
  ruling)**
- **F2.** Strict doubles are used for exactly three jobs: shape work (rule T7 and baking); reading
  other programs' files in; and writing finished answers out. The first is inside the core.
  Breaking text into lines is done in whole numbers, by the breaker. **(proposed)**
- **F3.** Strict means: no fast-math; fused multiply-add never used; Verity's own sine and cosine;
  sums and collections taken in a fixed order, also in parallel work; and pinned fonts, shaping
  tables and shaping code version. **(proposed)**

F1 is ruled, so its change needs his word. If the measurer later moves into the core with outside
shaping code, F1 and F2 are visited again (engine brief, decision 40; H14).

**What else must change.** H3 (entry 18). Open ruling 6 (entry 20).

**When.** Can wait. Needed before the breaker is built.

---

## 11. Section 9, the parts table, and the gate's table

**Where.** `docs/BUILD_GUIDE.md` lines 444-445 (text engine and stand-in rows) and 455-457 (the
Windows host). `xtask/src/parts.rs` lines 12 and 90-97 (the text engine and the stand-in), and
196-207 (the host's closed list).

**Today, in the guide.**

| Part | Holds | Numbers | May use |
|---|---|---|---|
| Text engine | Typst, line breaking, the placer | Strict doubles | Numbers, Document, Shape work, Text seam |
| Stand-in engine | A simple line breaker | Whole | Numbers, Document, Text seam |

> It consumes Numbers, Document, Record, Door, Studio, Window and the outside package.

**Today, in the gate.** `TEXT_ENGINE` (`verity-text-engine`) may use Numbers, Document, Shape work
and the text seam. `STAND_IN` may use Numbers, Document and the text seam. The host
(`verity-c11`) may use Numbers, Document, Record, the door, the window, Studio and
`verity-out-package`, and no other part. No crate named `verity-text-engine` exists.

**Status: PROPOSED, NOT RULED.** These need a ruling as well as wording. The engine brief's
decisions 12, 14 and 40 and the consolidated plan's merged decision 12 are all proposed. The
review (finding 17) checked them against the gate: "Breaker uses Numbers alone: Sound. Narrow the
existing engine row when renaming it." "The host uses the breaker: Requires M12 and matching
changes to the guide and gate." "The stand-in uses the breaker: Requires a change to its
permitted list."

**Proposed new wording,** from the engine brief, section 7.

| Part | Holds | Numbers | May use |
|---|---|---|---|
| Text breaker | Boxes, glue, break points, tabs, line breaking settings, schemes, the searches | Whole | Numbers |
| Text measurer | Fonts, shaping, hyphenation, making the pieces | Whole at its edge; whatever the outside code uses inside | Numbers, Document, Text seam, Text breaker |
| Stand-in engine | A measurer that makes boxes of one width | Whole | Numbers, Document, Text seam, Text breaker |

- The text engine row is replaced by the breaker row. The measurer row is added only when the
  measurer leaves the host (engine brief, decision 40); until then the host holds it.
- The host's list gains the breaker: "It consumes Numbers, Document, Record, Door, Studio, Window,
  the text breaker and the outside package." **(the host's list ruled 2026-12-19; the breaker
  proposed)**
- Placement and the door still never name an engine or the breaker. Document owns its own saved
  form of the line breaking settings and never stores a breaker type (review, finding 17).

**Three points for his word.**

1. Breaker alone on Numbers: yes or no.
2. The host on the breaker: yes, or the other choice the review names, which it finds forbidden
   today.
3. The stand-in on the breaker: yes, or the stand-in keeps a breaker of its own.

**What else must change.** In `xtask/src/parts.rs`, together and in one change with the guide:
`TEXT_ENGINE` renamed to the breaker's crate name with `may_use: &[NUMBERS]`; the breaker added to
`STAND_IN`'s list if point 3 is yes; the breaker added to the host's list at lines 199-207 if
point 2 is yes. The crate's name is the planner's. Whether the host's measurer also needs the
seam's types, which it reaches through the door today, the planner confirms. The host's approved
outside code (`typst`, `typst-kit`, `typst-layout`, `typst-render`, lines 46-49) stays until the
native inserts retire Typst; it is not changed by this entry.

**When.** Can wait. Needed before the breaker's crate is made, which is after the two Numbers
operations. Not needed for them.

---

## 12. Section 9, the Studio row: the laps' home

**Where.** Line 449.

**Today.**

| Studio | Pages, docket code, selection, command availability and single-line field rules | Whole | Numbers, Document |

**What bears on it.** Proposed, distributor brief decision 25: "there is one run of laps for the
project, and it lives in Studio." Today Studio's `settle` does the job
(`crates/studio/src/pagination/settle.rs` 180-228; the placement sheet, row 5d).

**Proposed new wording,** if decision 25 is ruled: Studio's "Holds" gains "the laps that settle
shown page numbers and footnotes". Its "May use" does not change.

**What else must change.** Nothing in the gate.

**When.** Can wait. Needed before the laps are brought to the ruled five (entry 17).

---

## 13. Section 10, the build order

**Where.** Lines 477-479 and 526-530.

**Today.**

> Build shared operations in the existing Verity parts. Use Typst and package
> examples for comparison only. Keep the [Docket sequence](plans/DOCKET_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md)
> and the five native insert comparisons through Typst retirement at stage 5.

> 8. The text seam, the stand-in engine, and the real-engine trial (rule S10). The text
>    engine's crate is begun here, holding only the trial. The seam is fixed only after it.

> 11. The text engine. Steps 9 and 10 do not wait for it, so it can be built alongside them.

**What outgrows it.** Typst's retirement, ruled 2026-12-19. Lines 477-479 already agree with it:
Typst for comparison only, and retired from the inserts at stage 5. Step 8's "real-engine trial"
was a trial against Typst (S10). Step 11 is the text engine as one part. Ruled the same day:
"yes, build it twice with the checker, but mark them as tech debt to revisit and possible
consolidate" (decision 15) and "yes, build TeX once before sealing, proved against real TeX"
(decision 69). Proposed: the measurer stays in the host at first (decision 40).

**Proposed new wording.**

- Lines 477-479: unchanged.
- **8.** The text seam and the stand-in engine. The seam is fixed once the distributor's question
  and answer are settled (entry 14, S10).
- **11.** The text engine: the breaker, built twice with a checker (W1), with the Exact scheme;
  then the TeX scheme, built once and proved against real TeX, before rules number 1 is frozen.
  The measurer stays in the Windows host until a ruling moves it. Steps 9 and 10 do not wait for
  it. **(two builds and TeX once ruled 2026-12-19; the rest proposed)**
- A sentence under the list: "Numbers is extended with the badness of a line and sharing by
  weights before the breaker is begun." This follows the guide's own rule that "a part is begun
  at its own step and extended by any later step that names something it holds" (line 505).

**What else must change.** The consolidated plan's steps are the working order; the guide says
only what comes before what.

**When.** The Numbers sentence is **needed before the first build step**, so that the step stands
on the guide. The rest can wait for step 11.

---

## 14. Section 11: S1 to S3, S7, S8 and S10

**Where.** Lines 544-575.

**Today.**

> The old system fought Typst by treating text like every other format and every other
> object. Text is neither. It is one sealed part, and the easiest part to change. **(ruled)**

> - **S1. The seam's question:** the docket's text with its styles, format marks and roles; the
>   inline objects in it, each with its size; the frame shapes in units; the pinned fonts; the
>   text settings (language, hyphenation, justification); and any line breaks that are fixed
>   in advance. **(proposed; open 6)**
> - **S2. The seam's answer:** lines. For each line: which frame it is in; the shapes drawn,

> - **S3. No Typst name appears outside the text engine's crate:** no Typst type, no Typst
>   markup, no version number. This covers code, not documents such as this guide. The pinned
>   version is set inside the engine's crate. A test fails the gate if one does. **(proposed)**

> - **S7. Inside the engine there are two steps.** Typst breaks the lines in strict doubles.
>   The placer then sets every shape in units. The placer is the engine's one named rounding,
>   and it also adds what Typst cannot express. **(ruled in outline; open 6)**

> - **S10. The seam is tried against real Typst before it is fixed.** The trial page holds an
>   inline equation, a caption, a footnote, and text flowing round a turned figure. If the
>   seam cannot express that page, the seam changes. **(proposed)**

**A correction to the briefs.** The engine brief (section 7) and the review (finding 25) say S1
to S3 name Typst. S1 and S2 do not. S1 carries "open 6", whose second half is about Typst. S3,
S7 and S10 name it. S1 and S2 still need changing, for the reasons below.

**What outgrows it.**

- Typst's retirement, ruled 2026-12-19: "Typst is being retired for our own code. we are working
  it out of the program."
- **S2 against a ruling.** Ruled, 2026-12-19, as the distributor brief records it: "it seems like
  seam lands the lines is the answer", and to the brief's layering, "yes that matches". The brief
  reads this as "the distributor lands the lines", and in its design "the seam lands nothing"
  (section 3). S2's answer says "which frame it is in" for each line, which makes the engine
  choose the frame. That cannot stand beside the ruling.
- Proposed, distributor brief decision 3: the question is one paragraph, from a start, against a
  list of line widths, followed by "the last width repeats" or "no more room". The answer carries
  each line's ink, the method used and any fallback with fixed names, and where to resume.
- Proposed, engine brief decision 11: the answer carries each line's glyphs, shaped once.
- S7 is ruled in outline. The engine brief: "the owner's word on Typst is the reason to change
  it."

**Proposed new wording.**

- **Opening lines:** "The old system fought its outside typesetter by treating text like every
  other format and every other object. Text is neither. It is one sealed part, and the easiest
  part to change. **(ruled)**" Only the name goes; the ruled sense stays.
- **S1. The seam's question:** one paragraph of a story, with its formats as Document answers
  them, from a stated start; the inline objects in it, each with its width; a list of line widths
  in order, then either "the last width repeats" or "no more room"; the line
  breaking settings; and any
  line breaks fixed in advance. **(proposed; open 6 for fixed breaks)**
- **S2. The seam's answer:** lines. For each line: the shapes drawn, each with its position along
  the line in units and the range of the text it stands for; where each inline object sits; how
  far its ink reaches above and below its baseline; and any finding. For the paragraph: how the
  breaks were chosen, any fallback by its fixed name, and where to resume. The engine does not
  choose a frame: the distributor lands the lines. **(the last sentence ruled 2026-12-19; the
  rest proposed)**
- **S3. No name of an outside typesetter or shaping library appears outside the crate that uses
  it.** This covers code, not documents such as this guide. A test fails the gate if one does.
  **(proposed)** While the host keeps Typst for native inserts, S3 holds the host to the same.
- **S7. Inside the engine there are two parts.** The measurer makes the pieces. The breaker
  chooses the breaks in whole numbers and sets each piece along its line by the named rounding
  `line_place`. The distributor lands the lines in frames. **(ruled in outline; Typst's
  retirement ruled 2026-12-19; the rest proposed)**
- **S8:** "the real one" becomes "Verity's own engine". Unchanged otherwise.
- **S10. The seam is tried against Verity's own engine before it is fixed.** The trial page holds
  an inline equation, a caption, a footnote, and text flowing round a turned figure. If the seam
  cannot express that page, the seam changes. **(proposed)**

**What else must change.** The seam sheet: its decision 1 recommends that the engine lands the
lines, and its row 24 points at these rules; both are overtaken by the ruling. The placement
sheet, row 2 ("The engine, by one rule for 'fits'"), likewise. The seam sheet's decisions 18, 20
and 21 fall away with Typst (engine brief, section 12).

**When.** Can wait. Needed before the seam's new question is built (the consolidated plan's step
C3). S2's sentence on landing should be written as soon as he rules, since it is ruled and the
guide says otherwise.

---

## 15. Section 11, a new rule: the rules number and the three layers

**Where.** No rule today. Proposed as **S11**, after S10.

**What outgrows the silence.**

- Ruled, 2026-12-19: "yes, rule the three layers and work TeX on paper now" (decision 63). A
  line breaking preset is numbers an author changes. A scheme is a swappable part that answers a
  fixed list of
  questions for the search. The search is fixed. Exact is the first scheme.
- Ruled the same day: "yes, all eight questions with an exact TeX match" (decision 63).
- Proposed, engine brief: one rules number for the project, the author's, changed by a record and
  undone like any change (decision 32); every released set of Verity's own rules kept, so an old
  document keeps its lines (decision 20); a document names its scheme (decision 66); a new scheme
  takes a new rules number (decision 67); a line breaking preset belongs
  to one scheme (decision 65); and "A
  missing proof never changes an authored fact. Above all, it never changes the rules number"
  (section 8.1).

**Proposed new wording.**

- **S11. Line breaking has three layers.** A line breaking preset is a named set of numbers an
  author can change. A scheme answers a fixed list of eight questions for the search, and so decides
  how a
  line is judged. The search is fixed and changes only with a new rules number. Exact is the
  first scheme. **(ruled 2026-12-19)**
  A project carries one rules number, which the author owns. It names everything that can move a
  line when the text, the settings and the fonts are the same, the schemes it lists among them.
  It is changed by a record and undone like any change. A missing or damaged proof never changes
  it (G4). Every released set of Verity's own rules is kept, so a document goes on being set with
  the rules it was made with until the author moves it. **(proposed)**

**What else must change.** Record and Document gain the saved field (engine brief, decision 18;
Record's version handling, decision 37). The save safety watch takes section 8.3 of the engine
brief.

**When.** Can wait. Needed before the rules number is added to the save, and before rules number 1
is frozen.

---

## 16. P3: a quick answer, and the provisional layout while typing

**Where.** Lines 745-747.

**Today.**

> - **P3. The window may show a quick answer before the exact one settles.** A quick answer is
>   worked out by the window alone and never reaches a record. Once the exact answer has
>   settled, the window draws from it. **(proposed)**

**What outgrows it.** Ruled, 2026-12-19: "yes, rule it with both softenings" (engine brief,
decisions 27 and 71; distributor brief, decision 26). Softening two is a provisional layout while
the author types. The engine brief (section 14, item 8): "P3 says a quick answer is worked out by
the window alone; the ruled provisional layout while typing (decision 71) is worked by the engine
and the distributor." The provisional layout is never saved, so "never reaches a record" still
holds. The same ruling makes the three kept answers "the truth for what is saved, printed and
proved", and says they "must equal a layout made with nothing kept".

**Proposed new wording.**

- **P3. The window may show a quick answer or a provisional layout before the exact answer
  settles.** A quick answer, during a drag or a live resize, is worked out by the window alone
  (T4). A provisional layout, while the author types, is worked by the engine and the distributor:
  lines above the caret stay still, a change a line can absorb stays on that line, and a larger
  one reflows the lines below by first fit. It settles to the true breaks at a pause or when the
  author leaves the paragraph. Neither ever reaches a record, and the window shows which layout is
  provisional. A save, a print or a proof waits for the exact answer. **(the provisional layout
  ruled 2026-12-19; the rest proposed)**
- Kept answers, one more sentence: **A kept answer is used again only when everything it was made
  from is unchanged, and must equal the answer made with nothing kept. (ruled 2026-12-19)**

**What else must change.** The guide's word for the provisional layout (entry 3).

**When.** Can wait. Needed before the provisional layout is built.

---

## 17. A new rule: up to five laps and the settling need

**Where.** No rule in the guide today. The ruling (2026-12-10, question 4, "a round of five
passes"; a lap since the owner's ruling of 2026-12-20) is in `docs/briefs/BRIEFS_RULING_SHEET.md`
and on the placement sheet, line 75. Proposed as **P7**, since the
placement work brief already proposes a P6 for scheduling (the placement sheet, row 14).

**Today, on the placement sheet.**

> | 4 | A round ends when it has settled, on the fifth pass too; else before it asks a question already asked; else after five passes | 5d, 5e, Shn 6, 17a |

Row 5e is open, recommending: "Stopped: the last pass worked, whole, marked not settled, with one
finding that names the stop and every pointer and footnote still differing". In the code, Studio
refuses at both stops (`crates/studio/src/pagination/settle.rs` 132-153, 222, 227), and the
desktop allows eight passes (`desktop/src/book/native/combined/settlement.rs` 15).

**What outgrows it.**

- Ruled, 2026-12-19 (then called "the mark"): "Fine, but mark as tech debt because we should
  just be running extra passes for these use cases, I don't want to be doing it every time." A
  document's settling need is page numbers, footnotes, or neither. One whose need is "neither" is
  laid out once, with no settling check. The limit of five laps stays for a document that needs
  them.
- Ruled, 2026-12-19: "yes, the last layout marked with what keeps moving" (engine brief decision
  70; distributor brief decision 25). The author gets the last complete layout, flagged not
  settled, naming the reference or footnote that keeps moving and the pages it moves between. So
  each lap must be a whole usable layout.
- Still proposed: one run of laps for the project, its home in Studio, and how keep-rule retries
  count (distributor brief, decisions 15 and 25); who sets the settling need, whether it is
  stored, and what happens when a document whose need is "neither" gains a page number or a
  footnote (decision 36). Whether "settled" is judged per story, per docket or per project
  (engine brief, section 17, point 13).

**Proposed new wording.**

- **P7. A layout is settled by observation laps only where it needs them.** A document's settling
  need is page numbers, footnotes, or neither. One whose need is neither is laid out once, and
  that layout is settled. **(ruled 2026-12-19; recorded as debt)** For the others, up to five
  laps end when the layout has settled, on the fifth lap too; else before a question already
  asked is asked again; else after five laps. **(ruled 2026-12-10, as "a round of five passes")**
  When they end without settling, the author gets the last complete layout, flagged not settled,
  naming the reference or footnote that keeps moving and the pages it moves between. It is never
  refused. **(ruled 2026-12-19)** There is one run of laps for the project, and Studio holds it.
  **(proposed)**

**What else must change.** The placement sheet: row 5e is settled by the ruling, and its
"Ruled already" table gains the settling need. Row 5d stays against the ruling until the code
changes. The Studio row of section 9 (entry 12). The word "settle" (entry 5) and the clash over
"mark" (entry 3). `docs/TECH_DEBT.md` already holds "Observation laps run for every document".

**When.** Can wait. The distributor brief puts the settling need first (its decision 36), before
anything is laid out once on the strength of it, which is after the Numbers step.

---

## 18. Section 19's opening, and H3

**Where.** Lines 787-790 and 794-795.

**Today.**

> code. Outside code, such as Typst and the WebAssembly runtime, is exempt from H3 to H7 and
> is confined instead: Typst to the text engine, the runtime to the script host.

> - **H3.** Double arithmetic is forbidden by lint in every core part except shape work and the
>   text engine.

**What outgrows it.** Typst's retirement, ruled 2026-12-19. Proposed in the engine brief
(section 7): the breaker "takes the lint against double arithmetic (H3) with the rest of the
core"; the measurer uses outside shaping code by ruling (H14) and stays in the host at first.

**Proposed new wording.**

- Opening: "Outside code, such as a shaping library and the WebAssembly runtime, is exempt from H3
  to H7 and is confined instead: shaping code to the text measurer, the runtime to the script
  host. Typst, while the host keeps it for native inserts, is confined to the host."
- **H3.** Double arithmetic is forbidden by lint in every core part except shape work.
  **(proposed)**

**What else must change.** The workspace lint list, when the breaker's crate is made.

**When.** Can wait. Needed before the breaker's crate is made.

---

## 19. X11: the breaker built a second time with other settings

**Where.** Lines 838-839.

**Today.**

> - **X11. Strict-double code is built a second time with different compiler settings.** Both
>   builds must give the same bits. **(proposed)**

**What bears on it.** The breaker has no doubles under the proposals above, so X11 would not
reach it. The engine brief still owes "the same breaks everywhere ... in a debug build and a
release build" (section 10).

**Proposed new wording.** Add: "The breaker is held to the same: a debug and a release build give
the same breaks on the same cases." **(proposed)**

**When.** Can wait for the breaker.

---

## 20. Section 24, open rulings 6 and 8; and I13

**Where.** Lines 957, 959 and 661-662.

**Today.**

| 6 | Whether the engine's lines are saved as records or only kept as rebuildable answers; and whether Typst is used as it is or changed to work in units. | Steps 3, 8 and 11 |
| 8 | Whether anything besides WebAssembly runs in the app. Typst code written by the user, including Typst equations, would tie documents to Typst and cut across rule S3. | Steps 5, 8 and 12 |

**What outgrows it.** Typst's retirement, ruled 2026-12-19, answers the second half of open
ruling 6. Its first half stays open: the engine brief recommends that no line is saved
(decision 16), and that is proposed. On open ruling 8, the engine brief (section 11): saved files
hold Typst maths source, "so removing that needs its own brief".

**Proposed new wording.**

| 6 | Whether the engine's lines are saved as records or only kept as rebuildable answers. *The second half was answered on 2026-12-19: Typst is retired for Verity's own code.* | Steps 3 and 11 |
| 8 | Whether anything besides WebAssembly runs in the app. Saved files hold Typst maths source today; how that is carried once Typst is retired needs a brief of its own. | Steps 5 and 12 |

I13 (line 661-662) keeps "(open 6)": fixed line breaks rest on the first half, which is open.

**When.** Can wait.

---

## 21. Roster rule W1, and the rows and lines that follow it

**Where.** `docs/AGENT_ROSTER.md` lines 83-89 (W1), 50-51 (builder and twin builder rows), 109-111
(section 6, step 4), 184-185 and 191-192 (section 10, cost).

**Today.**

> - **W1. Twin builds for the parts that decide what is saved.** For Numbers, Record and the
>   text seam, the builder and the twin builder each build the part from the same brief,
>   without seeing each other's work. The same checks are run against both, through the public
>   interface, and what each does is compared with the ruled brief. A difference is one of
>   three things: a fault in one build, a faulty case, or a product question the brief did not
>   answer. Only the last goes to the owner, and his answer is written into the brief. One
>   build is then kept and the other thrown away.

> | **Builder** | Opus 5.5; Fable 5.2 for Numbers, Record and the text seam | High | The guide, the standard, the brief, the plan, the new code | The part's own crate | The part, passing the Quick gate |

> - Fable is used for three things only: the lead, the briefs, and building the three parts
>   that decide what is saved.

> - A second implementation is budgeted for Numbers, Record and the text seam. The cost of

**What outgrows it.** Ruled, 2026-12-19: "yes, build it twice with the checker, but mark them as
tech debt to revisit and possible consolidate" (engine brief, decision 15). The search and the
Exact scheme are built twice, once by each model family, and must agree on every case before
rules number 1 is frozen. A simple checker tries every set of breaks on small paragraphs. Later
schemes are decided each time. Ruled the same day: "yes, build TeX once before sealing, proved
against real TeX" (decision 69). The engine brief (section 14, item 7): the ruling "goes beyond"
W1's three parts, "so the roster is owed an amendment". `docs/TECH_DEBT.md` holds "Two builds of
the breaker".

**A tension.** W1 ends "One build is then kept and the other thrown away." The ruling leaves that
open: `docs/TECH_DEBT.md` says to decide at the revisit "whether one build is kept and the other
retired, whether the second stays only as a check that the gate runs". Both can stand only if W1
says the breaker's two builds are kept until that revisit.

**Proposed new wording.**

- **W1.** Twin builds for the parts that decide what is saved, and for the breaker. For Numbers,
  Record and the text seam, the builder and the twin builder each build the part from the same
  brief, without seeing each other's work. *(unchanged to the end, then:)* **The breaker's search
  and its Exact scheme are also built twice, once by each model family, with a checker that tries
  every set of breaks on small paragraphs. The two builds must agree on every case before rules
  number 1 is frozen. Both are kept until the revisit recorded in `docs/TECH_DEBT.md`, which
  decides whether one is retired. A later scheme is built twice or once as the owner rules for
  it; the TeX scheme is built once and proved against real TeX. (ruled 2026-12-19, as debt to
  revisit)**
- **Builder row:** "Opus 5.5; Fable 5.2 for Numbers, Record, the text seam and the breaker".
  **(proposed: the ruling names the families, not the models)**
- **Section 6, step 4:** "For the three save-defining parts and the breaker the twin builder
  starts too (W1)."
- **Section 10:** "building the three parts that decide what is saved, and the breaker"; and "A
  second implementation is budgeted for Numbers, Record, the text seam and the breaker's search
  and Exact scheme."
- **Who writes the checker** is not said by the ruling. Proposed: the case writer, from the
  brief, since it is a test and must not see either build.

**What else must change.** Nothing in the guide: section 18 says the roster governs. The seam's
own twin is still open: the seam sheet finds none built, and the distributor brief (section 14,
item 5) leaves to the owner "whether the seam is built a second time (W1), once it is down to the
question and the answer".

**When.** Not needed for the two Numbers operations, which W1 already covers as Numbers. Needed
before the breaker is built.

---

## 22. Code standard section 4, and the lock in the kept-answer code

**Not a ruling of 2026-12-19. Listed as a question.**

**Where.** `docs/CODE_STANDARD.md` line 100. `crates/text-seam/src/cache.rs` line 33.

**Today.**

> - No interior mutability (`Cell`, `RefCell`, `Mutex`) in the core without a ruling.

The one exception, ruled 2026-12-15, covers the door's per-member `OnceLock` only: "No other use
of interior mutability is covered by this exception." The code:

```rust
pub struct Cache<'doc>(Mutex<Option<Arc<Snapshot<'doc>>>>);
```

The text seam is a core part (guide, section 9). The placement sheet (row 1b, claim I) and the
review (finding 18) confirm the lock and find no ruling for it.

**The question for him.** Rule the lock in, or have it go. The distributor brief recommends it
goes: "the kept value is handed in and handed back" (decision 33; the placement sheet, row 1b).
The ruled three kept answers (entry 16) do not decide this.

**What else must change.** If it is ruled in, a second exception in section 4 of the code
standard. If it goes, a task for the move of the kept-answer code (distributor brief,
section 10a, step 4).

**When.** Can wait. Needed before the kept-answer code is moved or changed.

---

## 23. Guide section 2, Settle: lap and observation lap, and the words "round" and "pass"

**Added 2026-12-20, on the owner's ruling of the same day** ("LineBreaking, round or rounding may
want to be Lap or ObservationLap or something. The rest look good", then "yes, rule lap and
observation lap").

**Where.** `docs/BUILD_GUIDE.md` lines 163-164 (Settle), as the guide stands on 2026-12-20. The
guide has no entry for "round" in the sense of five passes, and none for "pass"; its one "round"
that is a noun about this is rule A6 (line 797), where "rounds" is Numbers' rounding. The ruled
words "round" and "pass" live in the ruling sheets (`docs/briefs/BRIEFS_RULING_SHEET.md`, the
placement sheet line 75) and, until now, in entries 5, 12 and 17 of this draft.

**Today.**

> - **Settle:** to finish working something out exactly. Before that the window may show a
>   **quick answer**.

**What outgrows it.** The ruling of 2026-12-10 (question 4) was "a round of five passes". By his
ruling of 2026-12-20 a round's pass is a **lap**. Entries 5, 12 and 17 now use it.

**Proposed new wording,** after Settle:

- **Lap:** one whole layout of the project. **(ruled 2026-12-20)**
- **Observation lap:** an extra lap, run only to see whether anything moved, for a document with a
  settling need. At most five laps are run, ending when the layout has settled, on the fifth lap
  too; else before a question already asked is asked again. **(ruled 2026-12-20; the limit of
  five and the order of stopping ruled 2026-12-10)**
- **Settling need:** whether a document needs page numbers, footnotes or neither. A document whose
  need is neither is laid out once. **(ruled 2026-12-19, named 2026-12-20)**

"Round" and "pass" are dropped from this meaning. The breaker's own attempts stay **tries**.
"Rounding" stays Numbers'. Where an old ruling is quoted, the quotation is kept exact.

**What else must change.** Entries 5, 12 and 17 (done in this draft); `docs/WORDS.md` (done).

**When.** Can wait. Needed before the laps are built (entry 17).

---

## 24. Guide section 2, Docket, Linked text, Distributor and Placer: lines as they stand now

**Added 2026-12-20.** Entries 1 and 2 hold the full proposals and give the line numbers the guide
had on 2026-12-19. The guide has since gained other lines; these are the lines today, quoted
exactly, for the two rulings the owner confirmed on 2026-12-20 ("The rest look good"): a docket
holds several stories, and the guide retires "placer".

**Where.** `docs/BUILD_GUIDE.md` lines 94-97 (Docket), 115 (Linked text), 116 (Distributor), 162
(Placer), 581-583 (S7), 459 (the parts table's text engine row).

**Today.**

> - **Docket:** a run of pages together with the text that flows through them. A project has
>   one or more peer dockets. Docket 1 starts the project and can be deleted once another exists.
>   Its number stays spent. Derive the whole-project view from the dockets in project order.
>   **(ruled 2026-12-11, Document 8)**

> - **Linked text:** the text a docket owns. It flows through that docket's frames in order.
> - **Distributor:** the part that sends linked text into frames.

> - **Placer:** the last step inside the text engine. It sets every drawn shape in whole units.

> - **S7. Inside the engine there are two steps.** Typst breaks the lines in strict doubles.
>   The placer then sets every shape in units. The placer is the engine's one named rounding,
>   and it also adds what Typst cannot express. **(ruled in outline; open 6)**

> | Text engine | Typst, line breaking, the placer | Strict doubles | Numbers, Document, Shape work, Text seam |

**What outgrows it.** The owner, 2026-12-19: "story, keep it as the code has it", and that one
docket can hold several stories, each with its own text and its own chain of frames. Placing in
frames is the distributor's; the breaker's setting of each piece along a line is `line_place`.

**Proposed new wording.** As entry 1 for Docket, Story, Chain, Linked text and Distributor, and as
entry 2 for Placer: **retired**. Its job is the distributor's landing and the breaker's setting of
a line. In S7 and the parts table, "the placer" goes (entries 2, 11 and 14).

**What else must change.** `docs/WORDS.md` (done for story and docket). The guide's own text is for
the lead.

**When.** Can wait. Needed before the landing is written per story and before the breaker's crate.

---

## 25. Guide section 2 and the text engine: a rules number is frozen, never "sealed"

**Added 2026-12-20, on the owner's ruling** ("The rest look good", on the word keeper's question 7).

**Where.** `docs/BUILD_GUIDE.md` line 158 (Text engine) and line 562 (the opening of section 11).
The briefs and plans said "before rules number 1 is sealed"; that is now **frozen**.

**Today.**

> - **Text engine:** the sealed part that turns text and frame shapes into lines.

> object. Text is neither. It is one sealed part, and the easiest part to change. **(ruled)**

**What outgrows it.** "Seal" is Record's: "Snapshot: a sealed record of the whole state at one
moment" (line 138), and the chained fingerprint of a record. A thing made unchangeable for a rules
number is **frozen**, so the two cannot be confused. "Sealed block" keeps Record's meaning.

**Proposed new wording.** Line 158: "the **frozen** part that turns text and frame shapes into
lines" is **not** proposed as it stands, because the text engine is no longer one part (entry 2);
the word that goes is "sealed" when it means "not to be changed", wherever it is used that way.
Line 562: "It is one **frozen** part". Rule: **a rules number is frozen when its methods and tables
are copied and no longer edited (engine brief, section 8); it is never "sealed".**
**(the word ruled 2026-12-20; the wording proposed)**

**What else must change.** The briefs and plans (done, 2026-12-20); `docs/TECH_DEBT.md` (done);
`docs/WORDS.md` (done, entries "frozen" and "rules number").

**When.** Can wait. Needed before rules number 1 is frozen.

---

## Where two rulings, or a ruling and the guide, cannot both stand

1. **S2 and "the distributor lands the lines".** S2 (proposed) has the engine say which frame a
   line is in. The ruling of 2026-12-19 has the distributor land the lines. The seam sheet's
   decision 1 and the placement sheet's row 2 recommend the engine as well. Entry 14.
2. **W1's "one build is then kept" and the two builds of the breaker.** The ruling keeps the
   question open until a revisit. Entry 21 makes them agree.
3. **Equal shares (2026-12-10) and sharing by weights (2026-12-19).** The later ruling replaces
   the earlier on its own words. The seam sheet and the placement sheet still record the earlier.
   Entry 7.
4. **An exact TeX match and the window's scale.** Ruled: "yes, all eight questions with an exact
   TeX match" (decision 63). Ruled: "B now, A as the stated destination", so a breaker step is one
   guide unit. The engine brief (section 17, point 22) records that the scoring paper finds the
   TeX scheme matches TeX exactly "only if a step is one scaled point, or while shortfalls stay
   small". Both can stand only within that limit, or if the TeX scheme declares a step of its own
   (section 4a, "its arithmetic"). This needs his word before the TeX scheme is built. It does not
   touch the guide.
5. **`line_place` and ruling 11 of 2026-12-10.** The ruled sharing leans on `line_place`; the seam
   sheet finds that cause unruled. Entry 7, point 1.
6. **"Mark."** The mark of 2026-12-19, now the settling need, and section 2's rounding mark were
   one word with two meanings. Entry 3: ruled apart on 2026-12-20.

## Needed before the first build step (the two Numbers operations, built twice)

- Entry 3: section 2 gains shortfall, give, strain, badness and weight (H10).
- Entry 7: N3 gains `line_badness` and sharing by weights, replacing equal shares of 2026-12-10.
- Entry 7: his word on the cause the sharing rounds by (`line_place` or another).
- Entry 7: his word on which share takes the units left over.
- Entry 7: the seam sheet, the placement sheet and `ROUNDING_CAUSES.md` brought into line.
- Entry 8: none in N4; the point is carried by entry 7's sentence on a cubed ratio.
- Entry 13: the build order says Numbers is extended before the breaker is begun.

## Can wait

- Entry 1: the story and the chain, before the landing is written per story.
- Entry 2: Typst, text engine, breaker, measurer, placer, before the breaker's crate.
- Entry 3, second group: the other new words, each before the step that uses it.
- Entry 4: the window count, before the breaker's first work in units.
- Entry 5: "settle", before the laps are built.
- Entry 6: G4 confirmed; nothing to do.
- Entry 9: N6 confirmed; nothing to do.
- Entry 10: F1 to F3, before the breaker is built.
- Entry 11: the parts table and the gate's table, proposed and needing a ruling, before the
  breaker's crate.
- Entry 12: Studio holds the laps, before the laps are brought to five.
- Entry 13, the rest: steps 8 and 11, before step 11.
- Entry 14: S1 to S3, S7, S8, S10, before the seam's new question; S2's landing sentence soon.
- Entry 15: S11, the rules number and the three layers, before the rules number is saved.
- Entry 16: P3 and kept answers, before the provisional layout is built.
- Entry 17: P7, the laps and the settling need, before anything is laid out on the settling need.
- Entry 18: section 19's opening and H3, before the breaker's crate.
- Entry 19: X11, before the breaker.
- Entry 20: open rulings 6 and 8.
- Entry 21: roster W1 and its rows, before the breaker is built.
- Entry 22: the lock, a question, before the kept-answer code is moved.
- Entry 23: lap, observation lap and settling need, before the laps are built.
- Entry 24: docket, linked text, distributor and placer as the guide stands now, before the
  landing is written per story.
- Entry 25: "frozen" for "sealed", before rules number 1 is frozen.
