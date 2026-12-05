# Document: look-backs for the seers

**Proposed 2026-12-04 by the brief writer. The lead asked the owner whether to start the
seers on this list as written; he answered "Lets keep going" on 2026-12-04.**

The owner asked on 2026-12-04 ("Yes, start them") for step 2, the Document part, to be made
ready ahead of time, so that it is not waiting when Numbers is built (guide section 25, item 3).
The brief writer asks these questions because the Document brief must say how the old document
was stored and where that went wrong, and the brief writer may not read old code to find out
(A2). No seer starts until the owner approves this list (A3). Each answer is then written into
the brief, so it is never asked twice (A5). This is the list of questions only, not the brief.

## How every card answers

- It says what the old system did, the numbers, the trap it fell into and the test that caught
  it, in words and with no old code (A4). It gives no advice on the new design; the guide decides.
- Where the old code, tests and notes hold no answer, it says "not found" and where the seer
  looked. It never guesses. Each fact is marked as read from code, a test or a note.
- A question about a limit has four possible answers, and the card says which: the number
  wrapped round, stopped at the limit, caused a panic, or came back as an error.
- The old tree holds a newer engine and an older system. Each answer says which it is about, and
  answers for both where both have the thing. A fault is given with its ledger row, if any.
- The questions use the guide's words. Where the old code used another word for the same thing,
  the card gives the old word once and says what it meant.

## Earlier answers this list relies on (A5)

These are in the Numbers cards and are not asked again. The cards here are lettered from E.

- **L27 to L30:** how an angle was stored, and its range. The newer engine had no stored skew,
  no flip, and never combined two turns. The older system's transform type kept nine doubles and
  no code but its own test used it. So card H asks what objects stored instead. (Corrected on
  2026-12-04 by card C and card H, L50: the newer engine did store a flip, as two mirror marks
  on a fitted picture.)
- **L15 to L26, L33 to L35:** the nesting prototype's child page and its map to its direct
  parent, run at one level only. Card H leaves child pages out.
- **L8, L31, L32:** the one decimal type and its power of ten; the note of a length as typed.

## Card E: the structure, and what counted as broken

- **L36.** What levels did the old document have, from the whole document down to one object on
  a page, and did anything like a docket (a run of pages with the text that flows through them)
  stand between the document and the page? For each level: what it held, what it only pointed
  to, the type and width of its count, and what happened at the limit. *Feeds D1, D2, D3, H7.*
- **L37.** Where was text that runs through more than one page kept: with a page, with its
  frames, or above the pages? How was the order of its frames stored, and what became of that
  order and that text when a frame or page in the run was deleted or moved? *Feeds D1, D2.*
- **L38.** Was there a page whose contents repeat on other pages? How did a page point to it,
  could such a page point to another, could one page change or hide one repeated thing, and what
  became of pages that pointed to one that was deleted? *Feeds D5.*
- **L39.** An object larger than its page, off it, or across the fold between facing pages: was
  it kept, cut, moved or refused? Which page owned an object across the fold, and what changed
  in what was stored when it was dragged from one page to the next? *Feeds D1, D2, D4.*
- **L40.** Which stored states did the old system treat as broken: an object on no page, a
  pointer to a thing that is gone, two things with one name, text with no frame? Was each
  stopped when the change was made, found by a check on opening, or found later as a fault, and
  which test or ledger row shows it? *Feeds D1, D11, R9, X8.*

**Must not hold:** the old save file's layout. **Numbers as:** exact counts, with bit widths.

## Card F: identity, names and links

- **L41.** How was each kind of thing told from others of its kind: a page, a frame, a group, a
  table cell, an asset, a style? For each: a counter, a random number, a fingerprint of its
  contents, a name the author typed, or its place in a list; its type and width; what handed it
  out; and across what it was unique. *Feeds D2, D10, R2.*
- **L42.** Which kept its identity through a move to another page, a cut and paste, a rename,
  grouping and ungrouping, an undone delete, and a save and reopen? What did a copy get? Was one
  identity ever handed out twice? Where a thing was found by its place in a list, which faults
  followed when the list changed? *Feeds D10, D11, R2, R3, R4.*
- **L43.** Which links between two things were stored as links, and which were worked out from
  position or a naming habit: a caption and its figure, a reference and what it cites, a header
  cell and its rows, a footnote and its place in the text? What did each end of a stored link
  hold, and what happened when one end was deleted, moved or replaced? *Feeds D11, D15, G3.*

**Must not hold:** an identity copied from a real document. **Numbers as:** widths in bits.

## Card G: frames, groups, tables, inline objects and shapes

- **L44.** List every kind of object a page could hold. For each: what was stored for its place
  and size, in which number types, measured from which origin (the page, the facing pages, its
  holder), and which way each axis ran. How was front-to-back order stored, and was reading
  order stored apart from it? *Feeds D1, D9, T1, N1.*
- **L45.** Tables: were cells found by row and column or by an identity of their own? How were
  merged cells stored, where did a cell's text live, what did adding or deleting a row do to
  anything that pointed at a cell, and what limits did rows and columns have? *Feeds D11, R2.*
- **L46.** An object that sits in a line of text: was it a mark in the text pointing to an
  object, or an object pointing to a place in the text? What size did it give the line, and what
  became of it when its text was deleted, copied or moved to another frame? *Feeds D6, S1.*
- **L47.** Which shapes were stored as what they are (a circle, an arc, a spline) and which as
  an approximation, such as a circle made of curves, and in which number types? Did any save,
  edit or copy replace a shape by its approximation, so the first form was lost? *Feeds D7, T5.*
- **L48.** Did an object carry extra data the program kept without reading, from an importer or
  an add-on? How was it typed and stored, did it survive an edit, a copy, a save and an export,
  and which faults dropped it? *Feeds D8, F6, I11, O4.*

**Must not hold:** what the old window offered where nothing was stored. **Numbers as:** places
and sizes in the old grid step, and in units (50,800 to the point) if the two differ.

## Card H: transforms as stored and combined

- **L49.** For each kind of object that could be moved, sized, scaled, turned, flipped or
  slanted: which of these were stored, each as its own number or folded together, and in what
  order were they applied? About which point did a turn or a scale act, and was that point
  stored? Wherever a skew appeared (a stored object, an importer, an exporter), which axis did
  it slant and what range did it keep? *Feeds T1, T2, N5, I7.*
- **L50.** How was a flip stored: a mark, a negative size, a negative scale or a turn? Could one
  appearance be stored in two ways, such as a mirror with a half turn against a mirror on the
  other axis, and did compare, undo or save treat the two as different? Was a size or scale of
  zero or below allowed, refused or repaired? *Feeds T1, N6, I9, G1, R10.*
- **L51.** An object in a group, or a picture in its frame: were its numbers measured from its
  holder's origin or the page's? Could a group hold a group, and how deep? When the holder was
  moved, scaled or turned, were its members' numbers rewritten? Did grouping then ungrouping, or
  scaling then scaling back, give each member its first numbers again? *Feeds T2, T3, T6, X10.*
- **L52.** Was any finished result stored and later read back as the truth: a combined matrix,
  an outer box, a position on the page? Which faults do the old tests, notes and ledger trace to
  that, or to stored transforms, groups or nesting: the numbers, the trap, and the test that
  caught each, or that none did? *Feeds T2, T3, T7, G1, V7, X6.*

**Must not hold:** a view on the order the new six should take. **Numbers as:** lengths in
units; angles in the old unit and in nanodegrees; drift in units after a stated count of repeats.

## Card I: text, styles and roles as stored

- **L53.** How was the text that flows through frames held: one string, one for each paragraph,
  or a list of runs? How was a place in it named so that it lasted while text before it was
  typed or deleted (counted in bytes, characters or something else), and what became of a named
  place when its text was deleted or pasted elsewhere? *Feeds D1, D10, R2, S1, S2.*
- **L54.** How was a format applied straight to a run stored: as a range over the text, or as
  runs each carrying its formats? What became of it when text was typed at its edge, deleted
  across it or pasted? Which faults lost a format, doubled it or left it on no text? *Feeds D13.*
- **L55.** What could a style hold; could a style be based on another, how deep, and was a loop
  refused? When a style and a direct format disagreed, which won? What became of text pointing
  to a style that was renamed or deleted? Did text carry what it is (heading, body, caption)
  apart from its style, or was that read from the style's name? *Feeds D2, D9, D13, G3.*

**Must not hold:** more of a document's text than a fault needs. **Numbers as:** places in text
as whole counts, saying what is counted.

## Card J: assets, figures and placements

- **L56.** How was an asset held: inside the save, beside it, or by a path? How was it told from
  others, and what happened with two assets of the same contents, two of the same name, or a
  missing file? When one picture appeared in several places, was it one asset or a copy for
  each, and what did each appearance store of its own? *Feeds D14, R9, section 2 (Asset).*
- **L57.** How was a crop stored: a box in the picture's own measure, a share of the picture, or
  an offset and scale inside a frame, and in which number types? How was a picture's natural
  size found from its pixels and resolution, and where did that round? *Feeds D14, N3, N4, I5.*
- **L58.** When a picture's file was replaced, which of its place, size, crop, caption, links
  and marks drawn on top were kept, and which were lost or went wrong, above all when the new
  picture had another size or shape? Did the system show what changed? *Feeds D15, O6.*

**Must not hold:** any picture. **Numbers as:** pixel counts as whole numbers; sizes in units;
a crop in the form it was stored, with its type.

## Card K: values and formulas

- **L59.** Did the old document hold named pieces of data that text or objects could show or
  use: a variable, a field, a page or figure number, a number fed from outside? For each kind:
  the types it could hold, where it was stored, what could point to it, and whether it carried
  a unit of measure, an uncertainty, significant figures or a power of ten. *Feeds C1, C2.*
- **L60.** Was anything worked out from other stored things by a stored instruction: a formula,
  a numbering, a worked-out field? How was the instruction stored, in what arithmetic was it
  worked (doubles or whole numbers), when was it worked again, was its answer saved, and what
  happened with a loop or a missing input? Which faults gave a stale answer, or one that
  differed after reopening? *Feeds C3, C4, open 7.*

**Must not hold:** a view on open ruling 7. **Numbers as:** values written out with their
places, such as 1.20; a double named as a double.

## Considered and left out

- **How a change was saved, undone or redone; the save file; snapshots; bursts; shared work.**
  Record look-backs, at step 3 (R1 to R12). These cards ask only what the document held.
- **How text was broken into lines and sent into frames.** Steps 8, 9 and 11. L37 asks only for
  the stored order of frames.
- **Child pages, their grids and the walk through levels.** L15 to L26 and L33 to L35 answer for
  the numbers; placing and drawing a child page is step 9.
- **Outer boxes, sine and cosine, baking, and taking a matrix apart.** Shape work (step 7) and
  the importers (step 12). L49 asks only what was stored of a skew.
- **How a drag, a resize or snapping committed.** The window, step 10 (T4).
- **Importers, exporters, packages, scripts and live values.** Steps 5, 6, 12, 13 and 18. L48
  asks only what the document kept for them.
- **Timings and memory of the old model.** B3 and P5 trust no figure from the old machine.
- **What the new part's types, names or tests should be.** The guide, the brief and the case
  writer decide. A seer reports what was, not what should be.
