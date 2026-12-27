# Verity rebuild: build guide

**Draft 5, 2026-12-03, for the owner's ruling.** Five blind reads; the fifth said stop. The owner ruled on open rulings 1, 2 and 13, and on the first gate budgets (Deep included), on 2026-12-03. On 2026-12-10 he ruled on every decision of the Numbers brief (draft 3), and those rulings are written into G1 and N1 to N8. The rest of the guide still waits on his ruling.

## How to read this guide

- Each rule ends with one label.
  - **(ruled)**: the owner has already said it. This guide's wording still needs his approval.
  - **(ruled in outline)**: the owner gave the direction. The detail written here is a
    recommendation.
  - **(proposed)**: a recommendation he has not ruled on.
  - **(open 4)**: part of the rule waits on open ruling 4 in section 24. Until that ruling is
    made, a builder asks before relying on that part.
- A label on a section's opening lines covers every rule in that section that has none of
  its own.
- Every rule has a short name, such as `N3` or `T5`. Briefs, tests and reviews cite rules by
  these names.
- Section 3 gives the principles in summary. The sections after it hold the working rules.
- The old code, the old ledger and the old design notes are a source of lessons only. They
  bind nothing here. **(ruled)**

## 1. What we are building

Verity is a desktop publishing program. A publication made in it has a carefully composed
page, content that knows what it is, and working code, and the author keeps all three
through every revision.

It stores every position as a whole number on a fixed grid, so nothing can drift. A page
placed inside another page may use a finer grid of its own. Verity still uses
double-precision arithmetic wherever that is the right tool. It is built on dockets.
Communities can extend it and share what they build. It is being rebuilt part by part, each
part written clearly and on purpose, using what the old system taught. **(ruled)**

## 2. Words

**Numbers**

- **Unit:** the grid step. There are 50,800 units in one point (a point is 1/72 inch). The
  owner also calls it the quarter-EMU or QEMU. It has nothing to do with the machine emulator.
- **Nanodegree:** a billionth of a degree.
- **Decimal:** a whole number together with a fixed count of decimal places, so 1.20 and 1.2
  are different values.
- **Double:** a 64-bit floating-point number.
- **Strict doubles:** doubles used under fixed rules so every machine gets the same answer
  (rule F3).
- **Free doubles:** doubles used with no such rules, for drawing and live interaction only.
- **Named rounding:** a rounding that states its direction and its cause and hands back what
  was lost, as an exact fraction of one step or, from a double alone, a mark.
- **Direction:** nearest, down or up.
- **Cause:** the caller's reason for a rounding, one of a fixed list.
- **Lost,** or the **loss:** what a named rounding took: the result minus the exact value.
  An **exact loss** is one stated as a fraction of one step.
- **Rounding,** as a thing handed to an operation: a direction together with a cause.
- **Mark:** what stands for a loss too fine to state as a fraction.
- **Step:** one step of whatever a whole number counts: a unit, a child step, a nanodegree,
  or one of a decimal's last place.
- **Child grid:** the one finer grid a child page may use. **Child step:** one step of it,
  1/1,000 of a unit.
- **Unrounded count:** a point's exact place on one grid, held as a fraction of that grid's
  steps until it is rounded. It is a working value and is never stored.
- **Level:** one child page set in its parent, with its scale ratio and its origin.
- **Local distance:** a place measured from its own origin, before the origin is added.
- **Digits, places:** the whole number of a decimal, and its count of decimal places.
- **Amount:** what a decimal is worth, whatever its places: 1.20 and 1.2 are one amount.
- **Measure:** the ratio of steps to one of something typed, such as 144,000 units to the
  millimetre.
- **Turning over:** swapping a ratio's top and bottom.
- **Negate:** change a number's sign.
- **Shortfall:** how much narrower a line's natural width is than the width it must fill.
  Below nought when the line is too wide. **(ruled 2026-12-20)**
- **Give:** how far a line's spaces may stretch or shrink. **(ruled 2026-12-20)**
- **Strain:** a line's shortfall over its give, as an exact ratio. **(ruled 2026-12-20)**
- **Standing give:** the give a line has of its own, whatever is set on it, counted in the
  same units as any other give. Ragged text's give is one. **(ruled 2026-12-20)**
- **Badness:** one hundred times the cube of the size of a line's strain, to the nearest
  hundredth, never more than 10,000. A squeezed line and a stretched one of the same strain
  have the same badness. **(ruled 2026-12-19; "of the size" ruled 2026-12-20)**
- **Piece:** one item in the list a paragraph is turned into for the breaker. There are four
  kinds: box, glue, break point and tab. **(ruled 2026-12-20)**
- **Request:** what the breaker is asked for one paragraph: its pieces, the widths of its
  lines and the settings the search reads. The scheme is handed over beside it. The breaker
  refuses the request by name or gives an answer. **(ruled 2026-12-20)**
- **Answer:** what the breaker gives back for a request: the lines, and a fixed name saying
  how they were reached. A refusal is not an answer. **(ruled 2026-12-20)**
- **Box:** a piece of fixed width that cannot be broken, such as a word or part of one.
  **(ruled 2026-12-20)**
- **Glue:** a piece of space that may stretch or shrink. It has a natural width, a stretch and
  a shrink. The word is TeX's. **(ruled 2026-12-20)**
- **Break point:** a piece that marks where a line may end. It may carry a charge.
  **(ruled 2026-12-20)**
- **Tab:** a piece that moves the line on to the next tab stop. **(ruled 2026-12-20)**
- **Class:** which of four kinds a line's spacing is: tight, normal, loose or very loose.
  **(ruled 2026-12-20)**
- **Score:** how a scheme rates one line on its own scale, before any charges. Badness is one
  particular score, the one the Exact scheme uses. **(ruled 2026-12-20)**
- **Charge:** a number added to the cost for something disliked, such as an uneven neighbour.
  Below nought, it rewards. **(ruled 2026-12-20)**
- **Cost:** what one line adds to a paragraph's total. The search picks the lowest total.
  **(ruled 2026-12-20)**
- **Scheme:** the swappable set of answers to the eight questions, such as Exact or TeX.
  **(ruled 2026-12-20)**
- **Line breaking settings:** the small table of named fields that says how a paragraph is
  broken into lines: the scheme's name, the limits, the charges and the rest.
  **(ruled 2026-12-20)**
- **Line breaking preset:** a named set of numbers an author can change for line breaking,
  belonging to one scheme. "Preset" alone is allowed where it is plain. **(ruled 2026-12-20)**
- **Start:** the break point a line begins after. A paragraph's first line starts at its
  beginning. **(ruled 2026-12-20)**
- **Finding:** something the breaker's answer reports about one line or one paragraph, under
  a fixed name, such as an overrun. The window shows a finding as a flag.
  **(ruled 2026-12-20)**
- **Flag:** something shown to the author about a paragraph or a layout, such as "flagged
  not settled" or a mark in the margin. **(ruled 2026-12-20)**
- **Candidate:** one way of breaking a paragraph as far as a given break point, which the
  search is still keeping. **(ruled 2026-12-20)**
- **Declaration:** what a scheme states about itself before it is used: its name, the size of
  its step and the ranges of its numbers. **(ruled 2026-12-20)**
- **Line facts:** what the search tells a scheme about one line: its width, the natural length
  of what is on it, and how far that may stretch and shrink. **(ruled 2026-12-20)**
- **Search:** the fixed part that tries the ways of breaking a paragraph and keeps the
  cheapest. **(ruled 2026-12-20)**
- **Way of searching:** the choice between first fit and whole paragraph.
  **(ruled 2026-12-20)**
- **Try:** one run of the search over a paragraph, under one set of allowances.
  **(ruled 2026-12-20)**
- **Memory:** what a scheme carries from one line to the next, such as the previous line's
  class. **(ruled 2026-12-20)**
- **Tie order:** the fixed order that settles two answers of equal cost.
  **(ruled 2026-12-20)**
- **Fallback:** setting the lines by first fit, after the whole-paragraph search could not
  finish. **(ruled 2026-12-20)**
- **Last-resort break:** a break inside a word, taken only when nothing else fits.
  **(ruled 2026-12-20)**
- **Overrun:** a line that runs past its edge because nothing in it could be broken.
  **(ruled 2026-12-20)**
- **Weight:** one share's claim when a length is shared out in proportion. Equal shares are
  the case of equal weights. **(ruled 2026-12-19)**
- **Share:** the part of a length that one weight receives when the length is shared out.
  **(ruled 2026-12-20)**
- **Place,** along a line: a position along a line, measured from the line's start. A
  decimal's places are a different thing (rule N8). **(ruled 2026-12-20)**
- **Ceiling:** the most a badness can be, which is 10,000. **(ruled 2026-12-20)**
- **Size:** a number without its sign. **(ruled 2026-12-20)**
- **Quarter turn:** a right angle, as a count: none, one, two or three.
- **Bits:** a double's raw 64 bits, read as a whole number.
- **Origin:** the place a level's or an object's own distances are measured from.
- **Flip:** a mirror in one axis. **First axis, second axis:** the two a page is measured
  along; a positive angle turns the first toward the second.
- **Transform:** how an object is moved, scaled, turned and slanted. Verity stores it as
  **six parameters** (rule T1). A **matrix** is the same thing written as six finished
  numbers, which is how most other programs store it. A **skew** is the slant.
- **Baking:** replacing an instruction by finished points, such as outlining a stroke.
- **Outer box:** the smallest upright rectangle that holds an object.

**The document**

- **Project:** the whole document. It holds dockets. Stored links use stable project-wide
  numbers. Reserve 0 for the project, 1 for its starting docket and 2 for its base style.
  Renaming, moving and regrouping keep the number. Copies receive fresh numbers and Undo of
  deletion restores the original. **(ruled 2026-12-11, Document 1 and 2)**
- **Docket:** a run of pages together with the text that flows through them. A project has
  one or more peer dockets. Docket 1 starts the project and can be deleted once another exists.
  Its number stays spent. Derive the whole-project view from the dockets in project order.
  **(ruled 2026-12-11, Document 8)**
- **Page:** one sheet in a docket.
- **Parent page:** a page whose contents repeat on every page that points to it, such as
  running heads and page numbers.
- **Frame:** a box on a page that holds text or a picture.
- **Group:** several objects handled as one.
- **Table:** an object made of rows and columns of cells.
- **Inline object:** an object that sits in a line of text and moves with it, such as an
  equation.
- **Asset:** a file the project uses, such as a picture or a font.
- **Figure:** a picture, drawing or plot shown in the publication. A **caption** is the text
  that belongs to it. A **crop** is the part of it that shows.
- **Note:** a mark or comment an editor adds on top of a figure.
- **Footnote:** a note at the foot of a page that a place in the text points to.
- **Source:** the asset behind a figure, together with the chosen view of it.
- **Placement:** one appearance of a source on a page. One source may have many placements.
- **Rendition:** a finished, print-quality form of something, which ordinary Verity can show
  and print without the tool that made it.
- **Linked text:** the text a docket owns. It flows through that docket's frames in order.
- **Distributor:** the part that sends linked text into frames.
- **Style:** a named set of formats. Text points to a style by its stable identity.
- **Format mark:** a format applied directly to a run of text, over its style.
- **Role:** what a piece of text is, such as heading or body.
- **Reading order:** the order in which a reader, or a program reading aloud, meets the
  document's contents.
- **Anchor:** a lasting name for a place or thing, so other things can point at it.
- **Relation:** a stored link between two things, such as "this caption belongs to that
  figure".
- **Child page:** a page placed inside another page, with its own origin and transform.
- **Synthetic docket:** a smaller working piece that a long docket is split into, so one edit
  recomputes only its own piece.
- **Value:** a named, typed piece of data in the document. A **formula** works one value out
  from others. A **live value** is one fed from outside the document by a plugin.

**The record**

- **Record:** one saved change.
- **Project journal:** the single ordered list of every record. It is the truth.
- **Actor:** who made a record: a person, a script, a plugin, an AI or another program.
- **Seal:** a fingerprint of a record, chained to the record before it, so any later
  alteration shows.
- **Snapshot:** a sealed record of the whole state at one moment.
- **Burst:** one run of typing saved as a single record.
- **Grouped edit:** several changes that count as one for the user and for undo.
- **Page journal, asset journal, diary:** lists worked out from the project journal for
  speed and for reading.
- **Clean copy:** a save that holds the present state and none of the history.
- **Refusal:** the program declining to do something, with the reason given.
- **Master copy and slave copy:** in shared work, the master copy orders the changes and the
  slave copy follows it.

**The parts**

- **The core:** the parts from Numbers to the door in the table in section 9.
- **The door:** the one way to read or change a document.
- **Trial run:** asking the door what a change would do without making it.
- **Shape work:** the part that does strict-double geometry: matrices, curves, outer boxes
  and baking.
- **Placement work:** the part that decides where frames, child pages and text lines sit. It
  holds the distributor.
- **Typst:** an outside typesetting program. Verity's own code no longer uses it to break
  text. The window still uses it to draw technical inserts until it is retired.
  **(ruled 2026-12-19; entry ruled 2026-12-20)**
- **Text engine:** Verity's own part that turns a paragraph and a list of line widths into
  lines. It is two crates: the breaker and the measurer. **(ruled 2026-12-20)**
- **Breaker:** the part of the text engine that chooses where lines break. It sees boxes,
  glue, break points and tabs, never a letter or a font, and works in whole numbers.
  **(ruled 2026-12-20)**
- **Measurer:** the part of the text engine that reads fonts, shapes text and makes the
  pieces the breaker works on. **(ruled 2026-12-20)**
- **Seam:** the small fixed question and answer between the text engine and everything else.
- **Stand-in engine:** a very simple measurer that makes boxes of one width, used to prove
  the seam and to build against. **(ruled 2026-12-20)**
- **Settle:** to finish working something out exactly. Before that the window may show a
  **quick answer**.
- **Snapping:** pulling a dragged thing onto a nearby guide or edge.
- **Selection:** the things the author has picked in the window. It is not part of the
  document.
- **Camera:** where the window is looking and at what zoom.
- **Cache:** a kept answer that saves working it out again.
- **Reader's view:** finished answers saved beside the records for other programs to read.
- **Script:** a small program a project carries or a package supplies. The **script host**
  is the part that runs scripts.
- **Reader interaction:** something a reader of an exported publication can operate, such as
  a slider.
- **Plugin:** an add-on outside the core.
- **Package:** a file a community shares that adds formats, templates, styles, scripts,
  importers and exporters. A package is how plugins are handed round.
- **Extension data:** the typed extra data (rule D8) a package keeps on an object.
- **Outside items:** the importers, exporters and tools that come with Verity, such as the
  reader's view, the command-line tool, the package installer and the AI connector. Each is its own crate outside
  the core. A package's plugins are not crates in the workspace at all.
- **Background work:** work done on spare processor cores while the user carries on.
- **ODF:** the OpenDocument format used by office programs.
- **XHTML:** the strict form of the web's page language. **EPUB:** the open e-book format,
  which is built from XHTML.
- **WebAssembly:** a portable form of compiled code that runs sealed off from the machine.

**The work**

- **Brief:** the short written order for building one part.
- **Seer:** an agent allowed to read the old code. A **lesson card** is a seer's written
  answer. A **look-back** is a question put to a seer.
- **Nesting prototype:** an earlier trial of child pages. It counts as old code.
- **Gate:** the set of checks a change must pass.
- **Lint:** an automatic check on how code is written.
- **Fixture:** prepared data a test runs against.
- **Watchdog:** a second process that watches a gate.
- **Used-by list:** a note on a public item saying what calls it.
- **Crate, workspace:** one unit of the program's code, and the set of all of them.
- **Worktree:** a separate working copy of the repository.
- **Commit, merge:** a commit saves a change on a working branch. A merge brings a branch
  into the main line.

## 3. Seven principles

- **G1. Whole numbers are the truth.** What is authored, saved in records, compared, sealed
  and sent to another copy is whole numbers. A double reaches a record only through one
  named rounding. Extension data is the one thing carried without being read (F6). **(ruled)**
  That rounding lives in Numbers. A double reaches it as its raw 64 bits, a whole number, so
  no double enters the part. **(ruled 2026-12-10)**
- **G2. One door.** The window, the command-line tool, a script, a plugin and an AI all read
  and change a document the same way. **(proposed)**
- **G3. Meaning as well as appearance.** What a thing is, what it belongs to and where it
  comes in the reading order are stored, not only how it looks. **(proposed)**
- **G4. The project journal decides.** Everything else, including the page journal, the asset
  journal and the diary, can be rebuilt from it. Snapshots are part of the journal. The one
  exception is a plugin's own journal (O3), which the document never depends on. **(ruled)**
- **G5. The core stays small and closed.** Formats, live data, CAD import, image editing and
  AI generation live outside it. **(ruled)**
- **G6. Verity needs no server.** Everything works on one machine. **(ruled)**
- **G7. Communities can extend Verity and share what they build,** and a document made with a
  community's package stays whole without it. **(ruled in outline, from the owner's own
  statement)**

## 4. Numbers

- **N1.** A length is a whole number of units from -(2^53 - 1) to 2^53 - 1, held in 64 bits.
  Every length, and the unit on either side of it, is then a double of its own as a count
  of units. A length outside that range is a refusal. **(ruled; the range ruled 2026-12-10)**
- **N2.** Multiplying and dividing use 128-bit working values, so nothing overflows.
  **(ruled)**
- **N3.** There is no default rounding. Every rounding is a named rounding. **(ruled)**
  The directions are nearest, down and up. Nearest sends an exact half away from zero. A
  distance measured from an origin is rounded first, and the origin is added after. A named
  rounding hands back the result, what was lost as an exact fraction of one step, and its
  cause, which is one of a fixed list kept in Numbers. **(ruled 2026-12-10)**
  At step 2, rounding requested by a formula carries `formula`. Rounding its answer
  for display carries `shown`. Return the losses in that order, each in its own step.
  Later calculations use the formula’s answer. **(ruled 2026-12-11, Document 41)**
  A loss from a double that is too fine to state as a fraction is handed back as a mark,
  which says which side of the exact value the result lies on, and whether the loss is
  almost nothing or almost a whole step. **(ruled 2026-12-10)**
  The badness of a line is worked in Numbers by the cause `line_badness`: one hundred times
  the cube of the size of its strain, rounded once to the nearest hundredth, and never more
  than 10,000.
  A cubed ratio is never held as a ratio (N4). **(ruled 2026-12-19; "of the size" ruled
  2026-12-20)**
  A length is shared out by weights in Numbers. Equal shares are the case of equal weights.
  This replaces the equal shares ruled for step 8 on 2026-12-10. Each place is taken once
  from the running total, to nearest, by the cause `line_place`, so the units left over fall
  where that rounding puts them and the whole length is used exactly. **(ruled 2026-12-19)**
- **N4.** A scale is an exact ratio of two whole numbers, so 1:50 is exact. The ratio is
  kept in lowest terms, with a top from -(2^63 - 1) to 2^63 - 1 and a bottom from 1 to
  2^63 - 1, so changing a ratio's sign always fits and turning it over is refused for zero
  alone, and zero is always 0/1. Common factors are cancelled before multiplying, and a result that will not
  fit is a refusal. **(ruled 2026-12-03; the limits narrowed by ruling on 2026-12-10)**
- **N5.** An angle or a skew is a whole number of nanodegrees, on every object that can be
  transformed. **(ruled 2026-12-03)**
  An angle runs from -180 degrees inclusive to +180 degrees exclusive. A sum, or a rounded
  angle, comes back into that range by whole turns and is never refused; a rounded angle's
  loss is counted before it does. A skew lies strictly between -90 and +90 degrees, and a
  rounded skew outside that is a refusal. An angle and a skew are different types.
  **(ruled 2026-12-10)**
- **N6.** Right angles, half turns and flips are worked in whole numbers and are exact. A
  flip is a scale ratio with a negative top, and a pure flip is exact. A positive angle turns
  the first axis toward the second. **(ruled 2026-12-10)** At an odd multiple of exactly
  30 degrees the sine or the cosine is exactly plus or minus one half, and the tangent of a
  skew of exactly 45 degrees is exactly plus or minus one. A result that is then exactly a
  half rounds by the ruled tie rule and is not refused as uncertain. Apart from the right
  angles above, no other angle in whole billionths of a degree has a sine or cosine of a
  half, and no other skew has a tangent of one. **(ruled 2026-12-19)**
- **N7.** A child page may use the child grid, which has 1,000 child steps to the unit; there
  is no other finer grid, at any depth. A count of child steps is its own type and is never
  mixed with a length. Each level keeps its numbers on its own grid, so depth never makes a
  stored number larger. A scale and a change of grid at one level are one named rounding,
  never two. A number that will not fit is a refusal, never a wrap-around. Step 1 proves the
  operations, on fixed cases and one long chain. Shape work builds the exact walk through
  nested levels and first proves it at step 7; placement work calls that same walk at step 9.
  The walk keeps the ruled working: the fallback, the losses handed on, and the origin added
  after rounding. **(ruled 2026-12-10; the walk's home ruled the same day, in place of
  "placement work's own walk ... first proved at step 9")**
  - The count of 1,000 was ruled in place of the prototype's 1,024.
  - Through several levels, the scales are combined first and the point is rounded once, at
    the top, wherever the working fits; it is rounded level by level only where it does not.
    The scales are combined through the point itself: its exact place is carried up one level
    at a time as a fraction.
  - The working fits while the point's exact place, as a fraction in lowest terms, has a top
    and a bottom of at most 2^127 - 1. That is tested after each origin is added and again
    after each scale.
  - Where the working does not fit, the point is rounded at that level, by a named rounding
    whose cause says so, and is carried on exactly from there. A point asked for down or up
    is then rounded so that the result stays on the side asked for; it is a bound, and need
    not be the closest whole number on that side.
  - A rounded distance need not itself be a count; the place, once its origin is added,
    must be.
  - *Flagged as debt by the owner, 2026-12-10:* at 1,000 a unit halves exactly three times,
    where 1,024 gave ten. Look at this again when nested images and hand-offs at higher
    resolutions, such as deep zooms, are built (steps 9 and 12).
- **N8.** A decimal is a whole number of at most 18 digits with a count of decimal places
  from 0 to 18, so 1.20 and 1.2 are different values. Adding and subtracting are exact and
  carry the larger count of places. Multiplying is exact and carries the sum of the two
  counts, or it takes a count of places from the caller and is a named rounding of the exact
  product. Dividing, or going to fewer places, takes the count from the caller and is a
  named rounding. A result that will not fit is a refusal. **(ruled 2026-12-10)**

## 5. Where doubles are allowed

This one section decides the question for the whole guide.

- **F1. The core computes only in whole numbers,** except inside shape work (F2). That
  covers the document, the records, placement work, the breaker and values.
  **(ruled; the breaker added 2026-12-20)**
- **F2. Strict doubles are used for exactly three jobs:** shape work (rule T7 and baking);
  reading other programs' files in; and writing finished answers out. The first is inside
  the core. Breaking text into lines is done in whole numbers, by the breaker.
  **(ruled 2026-12-20)**
- **F3. Strict means:** no fast-math; fused multiply-add never used; Verity's own sine and
  cosine; sums and collections taken in a fixed order, also in parallel work; and pinned
  fonts, shaping tables and shaping code version. **(ruled 2026-12-20)**
- **F4. Free doubles are used only for drawing and live interaction.** The graphics card may
  be used freely there. Nothing drawn is ever read back into the document. **(proposed)**
- **F5. Written-out answers may hold doubles.** The reader's view and exports are not
  records. **(proposed)**
- **F6. Extension data is carried, not computed.** It is saved and sealed as bytes the core
  never reads, so it may hold anything, including another program's own numbers.
  **(proposed)**
- **F7. Strict code and free code live in separate crates,** so compiler settings cannot leak
  between them. **(proposed)**
- **F8. A processor-only drawing path exists for proofs and tests,** because two graphics
  cards give close but not identical pictures. **(proposed)**

## 6. Transforms

The idea in one line: store the instruction, never the result of applying it.

- **T1. A transform is stored as six parameters:** two offsets in units, two scale ratios, an
  angle and a skew. It is never stored as a finished matrix. **(proposed)**
- **T2. Results are worked out fresh each time,** from the stored parameters, so no error can
  build up. **(proposed)**
- **T3. Nesting keeps each level's own parameters.** A group, a placement and a child page
  each store only their own six. **(proposed)**
- **T4. Live work runs in free doubles and commits in whole numbers.** A drag, a live resize
  or an animation stores nothing until release. On release there is one named rounding and
  one record. Snapping picks the whole number that the release commits. **(proposed)**
- **T5. Baking is the only way a transform's result enters a record.** Flattening a
  transform, outlining a stroke, combining shapes, offsetting a path and turning text into
  outlines are worked in strict doubles, rounded once by a named rounding, and the loss is
  reported. **(proposed)**
- **T6. A change that loses information stores the earlier values in its own record.** Undo
  puts them back. It never multiplies back. **(proposed)**
- **T7. The outer box of a turned or slanted object is worked out by shape work,** in strict
  doubles, and rounded outward by a named rounding. Placement work and the text seam use
  that box. It is a rebuildable answer, not a record. **(proposed)**

The table sums up the rules above and the number rules of section 4.

| Case | Stored in the record | Worked out in |
|---|---|---|
| Move | Offsets | Whole numbers; exact |
| Set a size | Size in units | Whole numbers; exact |
| Scale | Scale ratios | 128-bit whole numbers |
| Right angle, half turn | Angle | Whole numbers; exact |
| Flip | A scale ratio with a negative top | Whole numbers; exact |
| Any other angle, or a skew | Angle or skew | Free doubles to show; strict doubles for its outer box and to bake |
| Group, placement, child page | Each level's own six | Combined fresh each time |
| Drag, live resize, animation | Nothing until release | Free doubles, then T4 |
| Pan and zoom | Nothing; the camera is not part of the document | Camera subtracted in whole numbers first, then free doubles |
| Curves | Control points in units, and the curve's kind | Free doubles to show; strict doubles to bake |
| Text | The text, its styles and format marks, and the frame shapes | The text engine (section 11) |

## 7. The document

**Structure**

- **D1.** A project holds dockets. A docket owns its pages and its linked text. A page holds
  frames and other objects. **(ruled)**
- **D2.** Anything that spans more than one page belongs to the docket, and pages point to
  it by its stable identity. **(ruled)**
- **D3.** A child page nests to any depth. **(proposed)**
- **D4.** An object larger than its page is kept, across the fold between facing pages or off
  the page. It is never dropped or shrunk. **(ruled)**
- **D5.** A page may point to a parent page and shows that page's contents beneath its own.
  **(proposed)**
  **Page formats (Document 9a, ruled 2026-12-11).** The project owns reusable working
  formats. Pages across peer dockets may share a format, be excluded from an edit, or
  join a different variation. An imported original stays untouched as a read-only
  reference that can be hidden. The working format determines the page's appearance.
  **Artwork inheritance (Document 9b, provisional).** A page may have one parent, which
  may itself inherit artwork. Allow any finite chain. Refuse a link that closes a cycle
  and retain the previous links. Revisit the rule after the owner's hands-on editor trial.
- **D6.** An inline object sits in a line of text and moves with it. **(proposed)**
- **D7.** A circle, an arc and a spline are stored as what they are, not as approximations.
  **(proposed)**
- **D8.** An object may carry typed extra data that the core keeps safe and does not read.
  **(proposed)**

**Meaning**

- **D9.** Every piece of text has a role, and the document has a reading order. **(proposed)**
- **D10.** Anything can be given an anchor and a description. **(proposed)**
- **D11.** A relation links two things by their stable identities and says what the link is: a caption
  to its figure, a header cell to its rows, a reference to the equation it cites. A relation
  survives a move, a page break, a refresh and a change of output. **(proposed)**
- **D12.** A project carries its own facts: title, author, language. **(proposed)**

**Styles**

- **D13.** Text points to a style by its stable identity. Changing the style changes all text that points to
  it. A format mark overrides the style for one run. **(proposed)**

**Figures that can be refreshed**

- **D14.** A figure has one source and any number of placements. Each placement has its own
  six parameters and its own crop. **(proposed)**
- **D15.** Replacing a source keeps every placement, caption, relation and note. Verity shows
  what changed, and flags any note whose target is gone. **(proposed)**

These rules are settled early because EPUB, XHTML, import and packages all need them, and
adding them later would change what is saved.

## 8. The record and undo

- **R1.** One project journal holds every record in one order. **(ruled)**
- **R2.** Each record names its actor, and names what it reads and writes, down to the single
  object or the run of text. **(proposed)**
- **R3.** Undo is a new record added at the end. Redo is another. History is never rewound.
  **(proposed)**
- **R4.** An undo is refused only when a later record wrote the same thing, or stored a
  result that was worked out from it. A later record that merely looked at the thing does
  not block. The refusal names the later change in the way. **(proposed)**
- **R5.** Typing is saved as bursts, with snapshots between. **(ruled)**
  A burst closes on a pause in typing, a move of the caret, a change in the kind of edit, a
  new paragraph, any change that is not text, a save, or a limit on its size. One Undo takes
  back one burst, in one order with every other kind of change. A key press is never saved on
  its own. The burst still open is kept from a crash by a recovery note outside the journal.
  The length of the pause and the size limit are set by trial. **(ruled 2026-12-20)**
- **R6.** Shared work is one master copy and one slave copy. **(ruled; open 4 for two people
  on one page)**
- **R7.** A grouped edit is one step to the user and to undo. **(proposed)**
- **R8.** A snapshot is taken at each upgrade of the program. A project saved by an earlier
  version of the rebuilt program opens from its latest snapshot, so new code never has to
  replay old records. **(proposed; open 5)**
- **R9.** A document is never stranded. A damaged one is opened as far as it can be,
  repaired, and reported, and the user is asked at most one question. **(ruled)**
  When Record rebuilds after a known failure, tell the author even if every recovered
  change verifies. Say what was recovered, what the journal verifies and what remains
  uncertain. Surface any unresolved fidelity issue on opening. **(ruled 2026-12-11)**
- **R10.** A refusal is shown plainly and names its cause. **(ruled)**
- **R11.** The rebuild does not have to open files saved by the old system.
  **(proposed; open 14)**
- **R12.** The author can save a clean copy. It can be edited on its own, and it carries no
  deleted text or earlier values. It is what is handed to a client, a reviewer or a
  publisher. **(proposed)**

## 9. The parts and what each may use

Each row is one crate, except the outside items, which have one crate each. A part may use
only the parts named in its last column. A test checks this (H8). **(proposed)**

| Part | Holds | Numbers | May use |
|---|---|---|---|
| Numbers | Lengths, ratios, decimals, angles, named rounding | Whole | Nothing, and no outside code |
| Document | Section 7, plus values and formulas | Whole | Numbers |
| Record | Records, journal, undo, snapshots, the save file, shared work between the master and slave copies | Whole | Numbers, Document |
| Shape work | Verity's own sine and cosine, matrices, curves, outer boxes, baking | Strict doubles | Numbers, Document |
| Text seam | The seam's question and answer, and the seam's test cases | Whole | Numbers, Document |
| Breaker | Boxes, glue, break points, tabs, line breaking settings, schemes, the searches | Whole | Numbers |
| Stand-in engine | A simple line breaker | Whole | Numbers, Document, Text seam |
| Placement work | Distributor, frames, child pages, synthetic dockets, the scheduling of background work | Whole | Numbers, Document, Shape work, Text seam |
| The door | Reading, changing, grouped edits, trial runs | None of its own | All the parts above except the breaker and the stand-in engine |
| Script host | Running scripts | Sealed off | The door |
| Studio | Pages, docket code, selection, command availability and single-line field rules | Whole | Numbers, Document |
| Drawing and window | Drawing, quick answers, snapping, panels | Free doubles | The door |
| Outside items | The importers, exporters, reader's view, command-line tool, package installer and AI connector that come with Verity | Strict doubles | The door, Shape work |
| The program | Starting everything; no logic of its own | None | Everything |

- The core is the rows from Numbers to the door.
- The current [Windows host](../desktop/README.md) is a separate Cargo workspace.
  It consumes Numbers, Document, Record, Door, Studio, Window and the outside package.
  Its tests also use the breaker, to compare its lines with today's.
  Only this host uses its existing pinned UI, file and rendering dependencies.
  See [the manifest](../desktop/Cargo.toml) and [parts check](../xtask/src/parts.rs).
  The Full gate runs its Clippy and the Deep gate also runs its tests. **(ruled
  2026-12-19)** Its release build and reopen check still run separately with
  `desktop/Recheck.ps1`.
- Any part may also use the plain types of Numbers and Document.
- Placement work asks its question through the text seam and never names an engine. The
  program hands the door one engine when it starts: the real one or the stand-in.
- A part's own tests may use the stand-in engine. The tests of Numbers may not: they use
  nothing but Numbers (H14; ruled with the Numbers brief, 2026-12-10).
- A request to run a script goes to the door. The door passes it to the script host, which
  the program also hands it at the start. The script's changes come back through the door.
- A package's plugins are not rows here. A data file is read by an importer, a script runs
  in the script host, and a separate program talks to the door from outside.

## 10. Build order

**Current integration plan · 18 December 2026 · Revision 5.** Follow
[Native formatting and first publication](plans/NATIVE_FORMATTING_AND_FIRST_PUBLICATION_2026-12-18.md)
and its [164 formatting tasks](plans/FORMATTING_TASKS_2026-12-18.md).
Build shared operations in the existing Verity parts. Use Typst and package
examples for comparison only. Keep the [Docket sequence](plans/DOCKET_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md)
and the five native insert comparisons through Typst retirement at stage 5.
Start the [authoring trials](plans/DOCKET_AUTHORING_2026-12-18.md) and
[grammar](plans/DOCKET_GRAMMAR_2026-12-18.md) alongside Studio C7f and stage 0.
Steps 1–4 supply shared readers, stable references, exact calculations and series
before native inserts. Keep the numbered steps and their existing exit tests.
[D11](plans/D11_NATIVE_DOCKET_2026-12-18.md) combines the reader, references and
exact calculations in the native editor. Apply selected artwork edits through the
existing artwork history and magazine journal. When the Docket is visible, tint
the active block and show the changing variable in gray during creation and editing.
[D12](plans/D12_NATIVE_LAYOUT_AND_SERIES_2026-12-18.md) pairs C7f in the native editor
with the first in-memory series for tables, graphs and reading output.
Its [shared chart scale](plans/D12_NATIVE_LAYOUT_AND_SERIES_2026-12-18.md#shared-graph-scale)
serves both page and reading output.
[D13](plans/D13_CONTRACTION_AND_MEASUREMENT_2026-12-18.md) pairs C8 with shared
physical measurements. Start with read-only surplus decisions and exact Docket
lengths. Make frame detachment reversible before removing any pages. Finish
C8b–e before C9 destinations. Before the four-page
editing alpha, close the concurrent Save As and scaled CAD export checks
in [the pre-alpha build order](plans/DOCKET_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md#before-the-four-page-editing-alpha).

**Proposal for review.** [Private documents and personal software](plans/PRIVATE_DOCUMENTS_AND_PERSONAL_SOFTWARE_2026-12-18.md#proposed-build-order)
maps privacy checks to D13, live references, the first script, external services and
private saves. The existing build order and release requirements remain in force.

Two proofs are built as early as their pieces exist, because they test the whole idea: the
package return trip (X14) and the acceptance document (X13). A part is begun at its own
step and extended by any later step that names something it holds. **(proposed)**

0. The new repository with its gate, hygiene checks, map tool and section 2 as its glossary,
   green on an empty workspace.
1. Numbers.
2. Document.
3. Record, with the save file and the clean copy.
   For native four-page alpha saves, both Record builds must write identical bytes from the same
   inputs and each reopen the other's closed file in a fresh process before editor integration.
   Review public file compatibility before the first user release. [Alpha ruling and technical debt](briefs/RECORD_RULING_SHEET.md#native-alpha-saves)
4. The door, the command-line tool, and a very small XHTML writer. The writer is a running
   proof that the document holds enough meaning. The door is begun here and takes in each
   later core part as that part is built. The program is begun here too, and the project map
   (M7) joins the map tool.
5. Run Verity's own authoring language through the script host. Prove the numbered
   captions script (C5) from the command line. Check a failed run, limits, Undo and
   reopen. Writing and previewing scripts in the window follow at step 10.
6. The package return trip (X14), with one small package, using the command-line tool and
   the XHTML writer. The trip is run again in full at step 14, once the window and print
   exist.
7. Shape work.
8. The text seam, the stand-in engine, and the real-engine trial (rule S10). The text
   engine's crate is begun here, holding only the trial. The seam is fixed only after it.
9. Placement work and nesting, against the stand-in.
10. Drawing and the window, against the stand-in, with the processor-only drawing path.
11. The text engine. Steps 9 and 10 do not wait for it, so it can be built alongside them.
    Numbers is extended with the badness of a line and sharing by weights before the breaker
    is begun. **(ruled 2026-12-20)**
12. The three importers the acceptance document needs: an equation, a plot from a notebook
    and a CAD detail. Refreshable figures.
13. The exporters: XHTML with reader interactions, EPUB, print PDF and accessible PDF.
14. The acceptance document (X13), built and then revised, and the full package return
    trip.
15. The reader's view and outside changes, proved by the open-file test (X15).
16. Synthetic dockets and background work.
17. Shared work: the master copy and the slave copy.
18. Further importers and exporters, the AI connector, live values, signing, and more
    packages.

## 11. The text engine

The old system fought its outside typesetter by treating text like every other format and
every other object. Text is neither. It is one sealed part, and the easiest part to change.
**(ruled)**

- **S1. The seam's question:** the docket's text with its styles, format marks and roles; the
  inline objects in it, each with its size; the frame shapes in units; the pinned fonts; the
  text settings (language, hyphenation, justification); and any line breaks that are fixed
  in advance. **(proposed; open 6)**
- **S2. The seam's answer:** lines. For each line: which frame it is in; the shapes drawn,
  each with its position in units and the range of the text it stands for; where each inline
  object sits; and any refusal. One shape may stand for several letters and one letter may
  need several shapes, so selecting, copying and reading aloud work from the ranges, not
  from the shapes. **(proposed)**
- **S3. No name of an outside typesetter or shaping library appears outside the crate that
  uses it.** This covers code, not documents such as this guide. A test fails the gate if
  one does. While the window keeps Typst for technical inserts, S3 holds the window to the
  same. **(ruled 2026-12-20)**
- **S4. The engine is a pure function.** The same question always gives the same answer. It
  holds no document state and writes no records. **(proposed)**
- **S5. Typing changes the docket's text through the door.** The engine is asked afterwards.
  It never receives a keystroke. **(proposed)**
- **S6. To every other part a text frame is a box with settled lines in units.** **(proposed)**
- **S7. Inside the engine there are two parts.** The measurer makes the pieces. The breaker
  chooses the breaks in whole numbers and sets each piece along its line by the named
  rounding `line_place`. The distributor lands the lines in frames. **(ruled 2026-12-20)**
- **S8. The stand-in engine must pass the same seam test cases as the real one.** If it
  cannot be swapped in, the seam is not real. Each engine's own test program runs the cases.
  The trial page of S10 is for the real engine only.
  **(proposed)**
- **S9. The Quick gate for an engine change runs only the engine's own tests and the seam
  test cases.** **(proposed)**
- **S10. The seam is tried against real Typst before it is fixed.** The trial page holds an
  inline equation, a caption, a footnote, and text flowing round a turned figure. If the
  seam cannot express that page, the seam changes. **(proposed)**

## 12. Values and code

Code is in early, so a project can work as personal software in the app and in what it
exports. **(ruled)** There are three kinds of code, and they are kept apart.

- **C1. A value is part of the document** and changes only through records. Linking values is
  a core ability. **(ruled)**
- **C2. A value may carry a unit, an uncertainty and a count of significant figures,** and
  keeps them distinct. **(proposed)**
  Each occurrence of a value in text chooses its display precision. It can show the stored
  value, request decimal places in the coefficient, or request significant figures. The
  value's own significant-figure count is metadata. A display rounding reports its loss
  in the original step, including its power of ten. **(ruled 2026-12-11, Document 30)**
  From step 2, Document spells shown values for the page, script reads and XHTML export.
  It supplies the scalar spelling before display rounding and the visible text, including
  any unit, alongside the typed result and rounding loss. **(ruled 2026-12-11, Document 47)**
- **C3. Step 2 formula arithmetic uses whole numbers, exact ratios and decimals.** Round only
  where the formula asks for it. Roots, fractional powers, sine and logarithms are deferred.
  **(ruled 2026-12-11, Document 20)**
  When a formula asks for a decimal from a ratio, Numbers rounds the ratio once at the
  requested places in the requested direction. **(ruled for step 2, Document 28d)**
- **C4. A formula is the first kind of code.** It is stored as an instruction and worked
  again whenever its inputs change. Its answer can be thrown away and is not a record.
  **(proposed)**
- **C5. An authoring script is the second kind.** It changes the project through the door.
  The author writes it in the app, previews what it would change by a trial run, runs it as
  one grouped edit that can be undone, sees its errors, and can share its readable source in
  a package. The first one built is: "for every figure in a given list, add a numbered
  caption in the caption style". In the app the list is the selection. **(proposed)**
  **Owner ruling 15, 2026-12-18.** Use Verity's own authoring language. Prioritize
  readability, accessibility and simplicity for people without programming experience.
  Test the wording on publishing tasks. The runtime and outside dependencies remain open.
- **C6. A reader interaction is the third kind.** It runs in an exported publication. It
  changes only that reader's copy and never the published result. **(proposed)**
- **C7. There is one script host, for authoring scripts.** A reader interaction runs in the
  reader's own program, not in the script host. Authoring scripts run as WebAssembly, with no files, network or
  clock unless granted. **(proposed; open 8)**
- **C8. A script is a plugin,** so rules O1 to O3 apply. Its inputs and results are recorded,
  and reopening a project never runs it again. **(ruled)**
- **C9. A failed or missing script changes nothing.** The last recorded results stand and
  the fault is reported. **(proposed)**

## 13. Taking in other programs' files

InDesign, Figma, Canva, SVG, PDF and CAD files hold doubles and store matrices. An importer
is an outside item. It turns a file into whole numbers and parameters, then passes them
through the door. **(ruled that import must be seamless; the rules are proposed)**

**What each importer promises**

- **I1. Every importer states its promise:** the exact kind of file it takes, what stays
  editable, what stays linked to its source, and what survives only as a rendition.
- **I2. Every import reports its losses in the author's terms,** such as "the drawing looks
  right, but these dimensions can no longer update". Sizes of rounding are listed after.
- **I3. An equation remains an equation.** Its source is kept, and it has an anchor, a place
  in the line or on the page, a number if asked, and can be referred to. The importer says
  which equations Verity can edit and how it shows one it cannot. **(open 8)**
- **I4. A CAD importer says which of three things it does:** places a finished sheet, brings
  in editable flat geometry, or shows a view of a solid model. A feature 1,000 mm long at
  1:50 must measure 20 mm on the exported sheet.

**Numbers and matrices**

- **I5. Each position and size is rounded once by the importer,** to the nearest unit, by a
  named rounding. That loses at most half a unit per number, about 3.5 nanometres.
- **I6. A scale written as a plain number comes in exactly,** as a ratio, when it fits the
  ratio's limits (N4). Otherwise it is rounded by name and reported. The importer's brief
  says when a simple ratio such as 1/10 is preferred to the exact fraction of a stored 0.1.
- **I7. A matrix is taken apart into the six parameters of T1,** always in the same fixed
  order of steps, using shape work. Scales and angles found this way are rounded by name.
- **I8. The importer then rebuilds the matrix from the six and compares where points land.**
  The final position has its own check, apart from I5's bound on single numbers. Any
  difference is reported.
- **I9. Mirrors, zero scales and extreme skews each have one fixed result,** set out in the
  importer's brief, so one matrix always gives the same six.

**Structure**

- **I10. The source's nesting stays nesting.** A CAD block, an InDesign group and a Figma
  frame each become a child with its own six. Nothing is flattened.
- **I11. The source's own number is kept as extension data** (F6). If the value is untouched,
  export to the same format writes it back exactly.
- **I12. A drawing comes in as a child page** when it reaches beyond the page or holds detail
  finer than one unit. It gets its own origin, an exact scale and the finer grid (N7).
- **I13. Imported text carries the source's line breaks** as fixed breaks in the seam's
  question, so pages do not reflow merely because the engine differs. **(open 6)**

## 14. Publishing

Each kind of output makes its own promise. **(proposed)**

- **E1. The native save has a published, versioned description,** with a small example that
  another program can read, change and write. Each fact that can be edited is held in one
  place. The writable fields of the reader's view (V2) are a second way in, which Verity
  turns into ordinary changes to that one place.
- **E2. XHTML for a browser** carries headings, figures, tables, equations, links and reading
  order. It says which reader interactions work, and it includes what it needs to work
  offline.
- **E3. EPUB** is offered as reflowable or fixed-layout. It gives a complete reading with
  scripts turned off, because reading programs need not run them. A reader interaction is an
  improvement on top.
- **E4. PDF** freezes the chosen values and layout. A print PDF and an accessible reading PDF
  are checked separately. Either one can be traced to the revision and values that made it.
- **E5. A print PDF passes a handoff check:** bleed, fonts, image resolution, colour
  profiles, spot colours and overprint. **(open 17)**
- **E6. Formulas go out as script in XHTML and EPUB, and as settled answers in PDF.**
  **(open 9 for ODF)**

## 15. The reader's view and outside changes

- **V1. A save may carry a reader's view:** a separate, labelled part in a plain open form,
  written in strict doubles. **(proposed)**
- **V2. The view has two kinds of field, and labels each.** *Writable fields* are an object's
  own placement, its caption text and named values. *Computed fields* are for looking only:
  matrices combined up to the page, outer boxes and settled lines of text. **(proposed)**
- **V3. It carries the seal of the records it was made from, and a seal of itself.** A reader
  can tell whether it is current, and Verity can tell whether it was altered. **(proposed)**
- **V4. The reader's view is never loaded.** Opening builds the document from the records
  alone. The view is only compared. **(proposed)**
- **V5. If the view was altered, another program edited the file.** Verity compares the
  writable fields with a freshly built view. **(ruled in outline)**
- **V6. Each changed writable field is offered as an ordinary change** through the door, with
  the outside program as the actor, all in one grouped edit that the user previews and
  accepts or refuses. Once accepted, the changes are records like any others. **(proposed)**
- **V7. A changed computed field is never applied.** Verity names the object and says which
  writable field controls it. This stops a moved group from moving its children twice.
  **(proposed)**
- **V8. Signing a save, to show who saved it, is put off until step 18.**
  **(ruled; open 10)**

## 16. Packages and plugins

A community can hand someone a package that makes Verity feel built for its work. Someone
else can receive only the resulting document and work with it in ordinary Verity.

- **O1. A plugin never changes the core.** **(ruled)**
- **O2. A plugin's inputs and results are recorded in the project journal; its steps are
  not.** **(ruled)**
- **O3. A plugin's own working history is kept in the plugin's journal,** apart from the
  project journal. **(ruled)**
- **O4. Without the package, ordinary Verity can still open, show, edit, print, copy, export
  and save the document with its content intact,** offline. It keeps extension data it does not
  understand. Installing the package later brings the specialised editing back.
  **(ruled in outline)**
- **O5. Every result is saved in a form ordinary Verity understands.** Ordinary paths, text,
  styles and tables are saved as native objects. A specialised object is saved as a
  rendition, with its description, beside its extension data. A thumbnail is not a
  rendition. **(proposed)**
- **O6. Each side owns its own part.** Verity owns an object's placement, crop, caption and
  relations. The package owns its own settings. A change on either side keeps the other.
  **(proposed)**
- **O7. Artwork an editor has changed by hand is never silently replaced.** If the package
  later regenerates it, the replacement is offered, not done. **(proposed)**
- **O8. Verity never silently regenerates a result with a different package version,**
  swaps it for a poorer preview, or drops its source when saving. **(proposed)**
- **O9. A package is one file.** It declares its version and what it needs, includes an
  example document, can be inspected before it is installed, and installs on the machine
  with no server. **(proposed; open 16)**
- **O10. Live data belongs to plugins.** The core only holds and links the values.
  **(ruled; open 11)**
- **O11. A plugin is one of three kinds:** a data file, a script for the script host, or a
  separate program that talks through the door. **(proposed)**

## 17. Speed

- **P1. Background work runs on spare cores,** sized from a reading of the machine's hardware
  when the program starts. **(ruled in outline)**
- **P2. Synthetic dockets keep an edit's cost small.** **(ruled in outline; open 12)**
- **P3. The window may show a quick answer before the exact one settles.** A quick answer is
  worked out by the window alone and never reaches a record. Once the exact answer has
  settled, the window draws from it. **(proposed)**
- **P4. Pages near the edit are worked first; distant pages later.** **(proposed)**
- **P5. Speed and memory budgets are set from measurements on the new machine,** then held by
  the gate. **(proposed)**

## 18. Who does what

New code is written from this guide and a brief, not from old habits. **(ruled in outline)** The
full roster, with models, working methods and guards, is in `docs/AGENT_ROSTER.md`,
ruled on 2026-12-03. Where the two differ, the roster governs.

| Role | May read | Does |
|---|---|---|
| Owner | Everything | Rules on briefs, look-backs and disputes. Writes or rewrites the code comments. |
| Brief writer | This guide and lesson cards | Writes one brief per part. |
| Builder | This guide, the brief, the new code | Writes the part and its tests. |
| Clarity reader | This guide and the new code | Reads for names, order and flow, before the blinded review. Proposes changes; the builder makes them. |
| Blinded reviewer | This guide, the brief, the new code | Tries to break the part. Is not shown the builder's reasoning. |
| Seer | The old code, tests and notes | Answers look-backs with lesson cards. |
| Measurer | Gate logs | Times builds and tests and says where the time goes. |
| Supervisor | Everything | Settles disagreements between agents. Writes no code. |

- **A1. The new code has its own repository with no old code in it.** The old repository is
  kept for look-backs. Its name is `verity-rebuild`. **(ruled 2026-12-03)**
- **A2. Only seers, the supervisor and the owner read old code.**
- **A3. A look-back is asked for, not taken.** The brief writer before a part is built, or
  the builder while building it, writes down the exact question. The owner, the asker and a
  seer decide together whether it is answered.
- **A4. A lesson card says** what the old system did, the numbers, the trap it fell into, and
  the test that caught it. It holds no old code.
- **A5. Every answered look-back is written into the brief or this guide,** so it is never
  asked twice.
- **A6. A brief answers four questions for its part:** what goes in the journal, where it
  rounds, what shows before it settles, and what its cache depends on.
- **A7. A brief for anything the author touches also walks through one ordinary editing
  session,** step by step, saying what the author sees at each step.
- **A8. Every agent's order opens with a paragraph saying who asked for the work and why.**

## 19. Code hygiene

A rule a tool can check is checked by a tool, in the gate. These rules cover Verity's own
code. Outside code, such as Typst and the WebAssembly runtime, is exempt from H3 to H7 and
is confined instead: Typst to the text engine, the runtime to the script host.
**(proposed, except where labelled)**

- **H1.** One formatter setting, kept in the repository. Unformatted code fails.
- **H2.** One lint list for the workspace. A warning fails.
- **H3.** Double arithmetic is forbidden by lint in every core part except shape work and the
  text engine.
- **H4.** Unordered collections are forbidden in the core.
- **H5.** Every conversion between number types is named and checked. None is silent.
- **H6.** No unsafe code outside drawing and the window, and none there without a ruling.
- **H7.** No panics in the core. Errors are values, and each crate has one error type.
- **H8.** A test reads the workspace and fails on any use the table in section 9 does not allow.
- **H9. One subject per file.** Aim for 400 lines of Rust code. Quick, Full and Deep
  warn at 400, require a written reason above 500 and require an independent exception
  as well above 700. Skip blank lines and comment-only lines. Keep plain test tables
  separate from executable test code. A function is at most 60 lines unless long and
  flat with a written reason. See [the code standard](CODE_STANDARD.md#7-files-and-modules)
  and [exception record](H9_REVIEWS.md). **(ruled 2026-12-18)**
- **H10.** Names are plain words taken from section 2. A new term is added there first.
- **H11.** Every public item has a comment and a used-by list. The owner writes or rewrites
  the comments. A tool checks the used-by lists are true. **(ruled)** See B10a for the
  targeted review of changed promises and callers.
- **H12.** No leftover to-do notes, debug prints or dead code in a commit.
- **H13.** One line-ending rule, kept in the repository.
- **H14.** Numbers uses no outside code. Any other part adds outside code only by ruling,
  with its version pinned.

## 20. Tests

- **X1. Fewer tests doing more.** One test walks a named list of cases against a fixture
  built once. **(ruled)**
- **X2. Every failing case is named,** not just the first. **(proposed)**
- **X3. One test program per crate.** **(proposed)**
- **X4. Every case names the rule it proves.** **(proposed)**
- **X5. Every test can run beside every other.** No shared files, no fixed temporary names,
  nothing written to the machine's real settings. **(ruled)**
- **X6. Tests are proved by breaking the code on purpose.** For each rule a part's tests
  cite, at least one fault is planted, and the tests must catch it. A test that cannot fail
  is removed. The evidence is a list for each part: the rule, the fault planted, and the
  test that caught it. **(proposed)**
- **X7. A saved expected result is looked at by a person before it is trusted.** **(proposed)**
  An expected result computed in the test, apart from the part, is allowed; its method and
  representative worked examples are reviewed before it is trusted. **(this reading ruled
  2026-12-14)**
- **X8. A claim of "never" is checked against every item,** not a sample. **(proposed)**
- **X9. A round trip does not prove the outward step.** Each direction has its own check.
  **(proposed)**
- **X10. Drift is tested by repetition:** hundreds of moves, zooms, nestings, undos and redos
  that must end exactly where they began. **(ruled)**
- **X11. Strict-double code is built a second time with different compiler settings.** Both
  builds must give the same bits. **(proposed)**
- **X12. Tests with random input use fixed seeds.** **(proposed)**
- **X13. The acceptance document is a lab handout,** holding a referenced equation, a plot
  from a notebook, a CAD detail at 1:50, and a value the reader can change. It is built, and
  then revised: the measured value changes, the plot is replaced, and the CAD source is
  updated after the editor has captioned and placed everything. After the revision the print
  sheet must measure correctly, the EPUB must read in order with scripts off, the browser
  control must work, and an outside tool, going through the command-line tool, must be able
  to change one named value in the native save and reopen it. **(proposed)**
- **X15. The open-file test.** An independent tool, using only the published description of
  the save (E1) and the reader's view (V2), changes one documented writable field. Verity
  then opens the file, and the change must have been applied exactly once. This is separate
  from X13, which proves only that an outside program can drive Verity. It runs from step 15.
  **(proposed)**
- **X14. The package return trip uses two separate installations.** A document is made with a
  package on the first. On the second, without the package, it is opened, shown, edited,
  copied, printed, saved and exported. Back on the first, the package recognises its object, changes its
  settings, and keeps the editor's placement and caption. The trip is repeated after the
  package is upgraded. **(proposed)**

## 21. Build and gate

- **B1. One gate program in one language.** **(proposed)**
- **B2. Three gates.** *Quick* checks the changed crate and what uses it. *Full* checks
  everything and is needed for a commit. *Deep* adds X6, X10, X11, X13, X14, X15 and F8, each
  from the step that builds it, and is needed for a merge. **(proposed)** Full also lints
  the Windows host in `desktop/`, and Deep also runs its tests. **(ruled 2026-12-19)**
  Full also lints the host with its fault points on, so its failed-save tests always
  compile. **(ruled 2026-12-26)**
- **B3. Each gate has a time budget.** It is first set by timing the gate at step 0 on the
  new machine, and is raised only by ruling as parts are added. Going over it fails. No
  timing from the old machine is trusted. The first budgets, in `gate-budget.txt`, are 30
  seconds for Quick and 60 for Full; the Deep budget is 180 seconds. **(ruled 2026-12-03)**
  Deep plants faults only in the code a change touches, compared with `main`. **(ruled
  2026-12-04)**
- **B4. Build settings are chosen by measurement on the new machine,** and measured again as
  the workspace grows. **(proposed)**
- **B5. Each worktree has its own build folder.** **(ruled)**
- **B6. A watchdog runs beside every Full and Deep gate** and reports if the gate goes silent
  for three minutes. **(ruled)**
- **B7. No file changes while a gate runs,** and a running gate is never killed. A gate that
  runs over its budget is marked failed when it ends. A gate that hangs is ended only on the
  owner's or the supervisor's word, never by the agent that started it. The watchdog only
  reports. **(ruled)** While a gate runs, every shell command whose working folder is in the
  worktree under test is blocked too, since a command's text cannot show which files it
  changes. **(ruled 2026-12-03)**
- **B8. New files are added to git before the gate.** **(proposed)**
- **B9. A failing gate is run again on the untouched tree before the change is blamed.**
  **(proposed)**
- **B10. A blinded review follows every green Full gate, before the commit.** A fix made
  after the review passes the Full gate again. A second review happens only if the owner or
  the supervisor asks. **(ruled in outline)**
- **B10a. Review affected comments blind as part of B10.** **(ruled 2026-12-16)**
  Compare with the last reviewed revision. Check functions whose code changed while
  their comments stayed the same, items that gained or lost callers, and changes to
  public contracts. At an architectural milestone, also sample the affected
  boundaries between parts. Give priority to rounding, document invariants, recovery
  and promises one part relies on another to keep.

  1. Give the B10 reviewer a numbered reading copy with comments and explanations
     hidden. Include relevant types, callers and callees. Keep the checkout and the
     sources used for builds and tests intact. The reviewer first records what the
     code does, including failures, side effects, limits and any missing context.
  2. Reveal the original comments and used-by lists. Compare each claim with the
     recorded reading, the brief, actual callers and tests. Mark items without a
     matching comment or enough evidence. A discrepancy may be a code defect.
     Resolve the intended promise before the owner corrects the wording under H11.
  3. Keep a dated review record outside the source, linked to the base and reviewed
     revisions. Record the items checked or skipped, the first reading, original and
     revised wording, evidence, decisions and open questions. Add later findings as
     new records, retaining earlier versions even when a finding is withdrawn.

  If nothing qualifies, record that in the B10 review. B10 governs fixes and repeat reviews.
- **B11. Build folders are deleted once a piece of work is merged,** to keep the disk free.
  **(ruled)**

## 22. Living maps

The owner can see the shape of the code and of any project at any time, and what each change
did to it. **(ruled in outline)**

- **M1. Four maps, each made by a tool and none by hand:**
  - the *architecture map:* the parts and which may use which;
  - the *file map:* every file, its part, its size and what it names;
  - the *function map:* every public item, its used-by list and the rules its tests cite;
  - the *project map:* a project's dockets, pages, frames, text flow and nesting.
- **M2. The map tool runs before the gate, and the gate fails if a saved map is out of date.**
- **M3. Every change reports its map difference:** files and items added, removed or moved.
- **M4. A new use between parts, or a new public item, is pointed out to the owner.**
- **M5. The owner's notes on a map are kept by name,** so they survive each rebuild.
- **M6. A map is never the authority.** The code and the records are.
- **M7. The project map is read through the door.**
- **M8. The map page made in November 2026 may be reused.** It is a tool, not part of the old
  program, so rule A1 does not bar it.

## 23. Where Verity is meant to win

This section sets no rules. It says what the rules above are for, so a brief can be judged
against it.

- **Against Canva:** a person with no code can take a finished report template, replace the
  data, see which figures and paragraphs changed, and publish.
- **Against Figma:** design work can be brought into a publication and its source updated
  later, keeping the caption, crop, references and placement made in Verity.
- **Against InDesign:** a recurring technical publication whose figures, calculations, prose
  and outputs must stay in agreement from one edition to the next.
- **Against writing tools for academics:** hands-on control of the page, while references to
  numbered figures, tables and equations survive the next revision.
- **For engineers:** a drawing shown at a declared scale that still measures true, at any
  depth of nesting.

## 24. Open rulings

| # | Question | Holds up |
|---|---|---|
| 1 | *Ruled 2026-12-03:* a ratio's limits are as written in N4. N4's limits were narrowed by ruling on 2026-12-10. | Nothing now |
| 2 | *Ruled 2026-12-03:* nanodegree angles and skews apply to every object. | Nothing now |
| 3 | *Ruled 2026-12-20:* what closes a burst, what protects typing from a crash, and how much one undo takes back are as written in R5. | Nothing now |
| 4 | How the master copy settles two people editing one page. | Step 17 |
| 5 | Whether a snapshot at every upgrade (R8) is accepted. | Step 3 |
| 6 | Whether the engine's lines are saved as records or only kept as rebuildable answers; and whether Typst is used as it is or changed to work in units. | Steps 3, 8 and 11 |
| 7 | *Ruled 2026-12-11, Document 20.* Step 2 formulas use whole numbers, exact ratios and decimals. Rounding must be explicit in the formula (C3). | Nothing now |
| 8 | Whether anything besides WebAssembly runs in the app. Typst code written by the user, including Typst equations, would tie documents to Typst and cut across rule S3. | Steps 5, 8 and 12 |
| 9 | Whether "ODF" was meant as the OpenDocument format, with formulas carried across. | Step 18 |
| 10 | Whose key signs a save, where it is kept, and what happens when it is lost. | Step 18 |
| 11 | Whether a live value changing counts as an edit, and so makes a record. | Steps 3 and 18 |
| 12 | For synthetic dockets: how large is too large, whether the user sees them, and where the split falls. | Step 16 |
| 13 | *Ruled 2026-12-03:* the new repository is accepted, and its name is `verity-rebuild`. | Nothing now |
| 14 | Whether rule R11 is accepted. No files saved by the old system exist outside tests. | Step 3 |
| 15 | *Ruled 2026-12-18.* Verity owns the authoring language. Test its readability with non-programmers using C5. | Language chosen. Ruling 8 and H14 still govern execution. |
| 16 | The form of a package file, and how its versions and needs are declared. | Step 6 |
| 17 | *Ruled 2026-12-20:* the handoff check of rule E5 targets PDF/X-4 for the alpha. PDF/X-1a, PDF/X-3 and all else come later. | Nothing now |

## 25. Before step 1

1. The owner rules on this guide. (He named the new repository on 2026-12-03.)
2. Step 0 of the build order is done. (The first Quick, Full and Deep budgets were ruled on 2026-12-03.)
3. For the Numbers part, the brief writer lists the questions for the seers, the owner
   approves the list, and the seers answer with lesson cards. The same is done before each
   later part. The nesting prototype's lesson card is among the first, because rule N7 is
   built at step 1.
