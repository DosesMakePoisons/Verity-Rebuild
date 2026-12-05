# Shape work: look-backs for the seers

**Proposed 2026-12-05 by the brief writer. Approved by the owner on 2026-12-05 ("Yes, approve
the door and shape work lists").**

The owner asked on 2026-12-05 for more preparation to run ahead of the build. Step 7 is shape
work: Verity's own sine and cosine, matrices, curves, outer boxes and baking. The brief writer
asks these questions because the brief must say where the old geometry used doubles and where
that went wrong, and the brief writer may not read old code to find out (A2). No seer starts
until the owner approves this list (A3; guide section 25, item 3). Each answer is then written
into the brief, so it is never asked twice (A5). This is a list of questions, not a brief.

## How every card answers

- It says what the old system did, the numbers, the trap it fell into and the test that caught
  it, in words and with no old code (A4). It gives no advice on the new design and no view on an
  open ruling. Where the old tree holds no answer, it says "not found" and where the seer
  looked. It never guesses. Each fact is marked as read from code, a test or a note.
- The old tree holds a newer engine and an older system, and the older system's window did some
  geometry of its own. Each answer says which of the three it is about. A fault is given with
  its ledger row, if any.
- The seer finds each old thing by what it does. Where the old code used another word than the
  guide's, the card gives it once and says what it meant.
- A method is told in words as numbered steps, with each constant, tolerance and count of steps
  written out in full. An error is given as measured, with its input and what it was measured
  against. A double is named as a double. No timings (B3, P5).

## Earlier answers this list relies on (A5)

The Numbers and Document cards answer these, and they are not asked again.

- **L27 to L30 (card C):** the older matrix type held nine doubles and only its own test used
  it. Its sine and cosine came from a frozen table of 901 doubles, one for each tenth of a
  degree in a quarter turn, within 1.51 times 10^-15 of the machine's own. The newer engine used
  whole numbers scaled by 2^60 and a fixed 59-step shift-and-add method. Quarter turns were
  exact in both. Dividing a matrix through by its last entry was not exact; three combined
  matrices passed the entry bound of 10^6; a skew of a quarter turn was refused.
- **L47 (card G):** an outline held only straight lines and cubic curves, at most 4,096 points,
  as doubles from 0 to 1 across the shape's own box. An ellipse was four cubic curves from the
  first. The window's combining of two shapes flattened each curve to 12 samples.
- **L49 to L52 (card H):** no stored object held a skew or a scale. Importers refused or dropped
  a turned or slanted matrix, judged by exact zero in one place and by 10^-6 in another. One
  read-only tool split a matrix into a turn-or-mirror part and a stretch. The newer engine
  worked a turned picture's outer box afresh in whole numbers, rounded outward, under a version
  number. The older system's box ignored the turn.

## Shape card 1: doubles in geometry, and the rules they ran under

- **L106.** Cards C and H name a note that sets rules for the precision of geometry. What does
  it say of fast-math, fused multiply-add, the order of sums, the machine's own math functions
  and work done in parallel? Which of these did a build setting, a lint or a test hold, and
  which were only written down? Where a sum ran in an order that could vary (an unordered
  collection, threads), which faults followed? *Feeds F2, F3, F7, H3, H4.*
- **L107.** Did two machines, two compilers, two build settings or two runs ever give different
  bits for one geometry answer? How was it found: a test, a comparison on reopening, a ledger
  row? By how much did the answers differ, and what did that change further on: a box, a line
  of text, a seal? If no test built the code two ways, say so. *Feeds F3, X11, F8.*
- **L108.** The newer engine gave its outer-box method a version number. What was the number
  for? Was it ever raised? What happened to an answer saved under an earlier number, and what
  did the author see? Was any other geometry numbered this way? *Feeds T7, F3, R8, X7.*

**Must not hold:** compiler settings copied out whole. **Numbers as:** differences in bits or
units, with the two machines or builds named.

## Shape card 2: sine, cosine and the other functions

- **L109.** How were the 901 doubles of the older table made, and the 59 constants and the
  starting value of the newer method: by which program, to what precision, and is that written
  down? Did a test check each against a value known to more places, not against the machine's
  own? What is the worst error of each method against the true value, and over which angles?
  *Feeds F3, X7, X8.*
- **L110.** Which exact facts did tests hold for sine and cosine besides quarter turns: the sine
  of a negative angle, the two squares summing to one, an angle and its mirror in each quarter?
  Over how many angles? Which did not hold, and by how much? *Feeds F3, N6, X8.*
- **L111.** Which other functions did geometry use where the answer was stored, compared or
  exported: a tangent, an arc tangent, a square root, a power? For each: its own code or the
  machine's, where it was called, and what a test held about it. *Feeds F3, I7, T1.*
- **L112.** In the newer engine, did the drawn picture, the exported picture and the outer box
  take their sine and cosine from one place or from several? Where several, which faults put a
  drawn or exported point outside its outer box, and by how many units? *Feeds T7, F4, F7.*

**Must not hold:** the tables themselves. **Numbers as:** errors as measured; angles in
nanodegrees.

## Shape card 3: matrices built and taken apart

- **L113.** Where two or more levels were combined (a picture in its frame, a group in a group,
  an importer's item inside its holders), in what order were they multiplied and in which number
  type? Was a combined result kept or made afresh? How far did a point sent through the combined
  matrix land from one carried level by level? Why was the entry bound 10^6? *Feeds T2, T3, V2.*
- **L114.** Give the steps, in order, of each method that took a matrix apart into a turn, a
  stretch, a slant or a mirror. What did each give for a mirror, a scale of zero, a matrix
  nearly flat, and a slant near a quarter turn? Did one matrix always give one answer? Was the
  matrix rebuilt and compared with the first, and how far apart did points land? *Feeds I7 to I9.*
- **L115.** List every tolerance by which geometry judged two numbers equal, a number zero or a
  matrix upright: its value, what it judged, and where it was set. Which faults came from a
  value falling just to one side of one, or from two places using different tolerances for one
  question? *Feeds I9, N3, X8.*
- **L116.** Which doubles had two forms or no meaning in geometry (minus zero, not-a-number, an
  infinity, a matrix times a constant)? Was each refused on entry, made into one form, or let
  through? Which tests held this, and which faults got past them? *Feeds G1, I9, H7, R10.*

**Must not hold:** a view on the order of the six parameters. **Numbers as:** entries as doubles
written in full; distances in units.

## Shape card 4: curves

- **L117.** Which workings existed on a curve: its outer box (from its control points or from
  its true extremes), a point along it, a split, its length, the nearest point to a click, where
  two curves cross? For each: where it ran, the number type, the method in words, and every
  tolerance or count of steps. *Feeds D7, T5, T7, section 6 (table, Curves).*
- **L118.** Wherever a circle, an ellipse, an arc or a rounded corner was turned into cubic
  curves or straight lines (by a window, an importer or an exporter): how many pieces to a
  quarter turn, which constant, and the measured widest gap from the true curve? Card G found
  two constants; were there more? Was the gap reported as a loss? *Feeds D7, T5, I2.*

**Must not hold:** a real document's outlines. **Numbers as:** gaps in units; constants in full.

## Shape card 5: outer boxes and their rounding

- **L119.** Besides the newer engine's picture, for which objects was an outer box worked out,
  and from what: four corners, an outline's points, a curve's true extremes? Did it take in the
  stroke's width, a shadow, or the turn of a holder? In which numbers, rounded which way, and
  who used it: text flowing round, the check that a thing is on its page, a click, an export?
  *Feeds T7, D4, S1.*
- **L120.** The older system's box ignored the turn. Which faults came of an unturned box used
  where the turned one was needed? Give each with its numbers and its test. *Feeds T7, X6.*
- **L121.** By how many units could the newer engine's rounded box pass the true box, at worst,
  and did a test prove that every drawn point lay inside it? Card C gives a quarter turn of a
  9 by 10 picture as minus 6, minus 5, 5, 5; what cause do the notes give for the uneven box?
  At what size or angle was a turn refused because its box would not fit? *Feeds T7, N3, N6, N7.*

**Must not hold:** how a box was drawn. **Numbers as:** edges in units; angles in nanodegrees.

## Shape card 6: baking, tests and faults

- **L122.** List every act that replaced an instruction by finished points: outlining a stroke,
  flattening a turn or a scale into points, combining shapes, offsetting a path, turning text
  into outlines, an importer folding a matrix into a box. For each: where it ran, the number
  type, whether the result was stored or only exported, whether the instruction was kept beside
  it, and whether a loss was reported. If an act did not exist, say so. *Feeds T5, T6, D7, I2.*
- **L123.** For each result that was stored: what was lost, how the points were rounded and to
  how many places, the measured gap from the true shape, and whether anything but undo brought
  the first form back. What happened when a result passed the limit of 4,096 points?
  *Feeds T5, T6, N3, R10.*
- **L124.** For combining shapes, offsetting a path and outlining a stroke: which inputs failed
  (edges that touch, points that coincide, a path crossing itself, a sliver, a sharp corner),
  and how: a refusal (give its words), a wrong shape, or no end? *Feeds T5, R10, H7.*
- **L125.** Which tests held geometry bit for bit and which only nearly, with which tolerances
  and seeds? Which checked an answer against a second tool? Which faults on geometry, in the
  ledger or the notes, are not in cards C, G and H? For each: the numbers, the trap, and the
  test that caught it or that none did. *Feeds X6, X7, X11, X12.*

**Must not hold:** advice on a method. **Numbers as:** counts of points; gaps in units; seeds.

## Considered and left out

- **How an angle, a flip and an outline were stored; right angles, half turns and flips.** Cards
  C, G and H (L27 to L30, L47 to L52). N6 is built in Numbers.
- **Free doubles: drawing, dragging, snapping and the graphics card.** Step 10 (F4, T4). L112
  asks only whether drawing and the outer box shared one sine and cosine.
- **Breaking text into lines, and font outlines as the engine holds them.** Steps 8 and 11.
- **What each importer kept or lost of a file.** Step 12. L114 asks only how a matrix was split.
- **Child pages and their grids.** L15 to L26; placing them is step 9.
- **Timings of geometry.** B3 and P5 trust no figure from the old machine.
- **Which method, tolerance or order of the six the new part should use.** A seer reports what
  was, not what should be.

## Open rulings that hold up this step

The guide's table (section 24) sets no open ruling against step 7. Three things still bear on it.

- F2, F3, F7, T1 to T7, D7, I7 to I9 and X11, which this part is built to keep, are all labelled
  proposed, not ruled.
- The guide does not give the order in which the six parameters apply, and I7 takes a matrix
  apart in that order. `DOCUMENT_GUIDE_GAPS.md`, item 2, raises it for the owner.
- T5 lists turning text into outlines, but section 9 does not let shape work use the text
  engine. Which part hands over a letter's outline is not yet asked of the owner.
