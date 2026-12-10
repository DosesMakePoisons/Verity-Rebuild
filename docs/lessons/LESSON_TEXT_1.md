# Lesson card, text 1: what was asked of the engine, and what came back

Date: 2026-12-10

Repository: `C:\Users\John\Desktop\Projects\verity-design`, branch `main`, commit
`a934f718ad29f70b4cc8f31f03a986fcaa3c2ea9`. Nothing was changed there. No other worktree or branch
was read, except the nesting prototype's copy named below. Nothing was built or run.

## What I read

- Newer engine: `verity-layout/Cargo.toml` and `src` (`lib.rs`, `derive.rs`, `pour.rs`,
  `recorded.rs`, `preview.rs`, `wrapped.rs`, `source_text.rs` whole; `incremental.rs` in part) and
  its test names; `verity-placer/src/lib.rs`; `verity-engine/src/distributor.rs` (header, types,
  `place_text`); `verity-view/src` (`placed.rs` in part, `layout_record.rs`, `words.rs`);
  `verity-witness/src` (`checked_frame.rs`, `page_diary.rs` in part); `verity-shell/src/native`
  (`poured.rs`, `tables.rs`, `route.rs`, `saved_pour.rs`, the placing part of `new_engine.rs`).
- Older system: `pubapp-vocabulary/src` (`request.rs`, `layout.rs`, `content.rs`, `seam.rs`,
  `thread.rs`, `fonts.rs`, `typography.rs`, each in part); `pubapp-validation/src` (`lib.rs`,
  `composer.rs`, `result.rs`, `emit.rs`, `typst_adapter.rs`, `thread.rs`, the last three in part),
  `build.rs` and test names; `pubapp-doc/src` (`project.rs`, `apparatus/notes.rs`,
  `apparatus/separator.rs`); `pubapp-harness/src/routes` (`compose.rs`, `export.rs`, in part).
- Nesting prototype: `proof.rs`, `scene.rs` and `main.rs` of the spike `typst-child-r10`.
- `PUBAPP_OPEN_FINDINGS.md` and the saved ledger sweep. Earlier cards: E, G, I, K, O, P, shape 1,
  door 4.

This card holds no old code.

Sources legend: [code] read from source at the commit; [test] read from a test's name or body;
[note] read from a comment, a document, a ledger row or a commit message. "Older system" means the
`pubapp-*` crates. "Newer engine" means the `verity-*` crates. "Prototype" means `typst-child-r10`.
A double is a 64-bit binary fraction. "Unit" is the newer engine's whole-number grid, 50,800 to
the point; its notes call it qEMU.

Old words used below, each given once:
- "emitter" (older): the one file that wrote Typst source. "Adapter": the one file that called
  Typst. "Request": the older system's typed question. "Thread": a story run through two or more
  placed frames. "Pass": one composition for one frame of a thread.
- "distributor" (newer): the newer engine's own line breaker, which does not use Typst.
- "pour" (newer): Typst's lines for each paragraph, put into the frames by the newer engine's code.

## L126. What was handed over to have one text set in lines

Short answer. The older system took typed values at its edge, then wrote them all out as Typst
source, and put one whole story and its chain of frames as one question; a chain of placed frames
was one question for each frame. The newer engine never wrote the author's words as Typst source:
it built Typst's own typed objects in memory, and its question to Typst was one paragraph at one
width. The prototype wrote source text, for one page. None asked about a docket or a whole
document in one question.

### Older system

What its caller handed over, all typed values [code: `CompositionRequest`]:
- **The story:** an id, a revision number, and an ordered list of blocks. Each block had an id, one
  of 10 kinds (title, section, subsection, paragraph, pull quote, aside, figure, typed grid, list
  item, table cell), a style id, and its text as UTF-8.
- **The formats:** for each block, a departure from the story's type (family, size, weight, slant,
  leading, indent, tracking, justify, hyphenate, language), space and keep rules, alignment, and
  inner stretches with their own departures, each a range of bytes. Sizes are doubles in points;
  leading, indent and tracking are doubles in ems; weight is a whole number, 100 to 900.
- **The frames:** a chain of "slots" in order: width, height, four margins and the column gap as
  doubles in points, a count of columns and a count of pages. A placed frame also had its corner,
  and the request then carried the page's size.
- **The settings:** the story's type (family, size, leading, first-line indent, tracking, justify,
  hyphenate) and a language.
- **Extras:** the finished digits of note markers, each with its block and byte; a set of style ids
  that have a colour (never the colour itself); which pages to read back; for a thread, where to
  start and where to stop; and the widths a table's columns had in an earlier frame.
- **The fonts** were not in the question. The composer was built once with a set of font files
  (bytes, place in the file, family) and the question named families by name [code]. A family the
  set did not hold was refused before Typst was called: "font family "X" is not in the loaded font
  set (...)", with the loaded names in the brackets [code]. Held by
  `an_unknown_font_family_is_refused_rather_than_substituted` [test].

Its form at Typst: **source text, always.** The emitter wrote one Typst document: page rules, text
and paragraph rules, heading rules, then each block wrapped in calls. Every number was printed as
decimal text; type sizes, leading and spacing with six decimals; page sizes first went through the
older system's exact grid [code]. Every character of the author's that Typst could read as a
command was escaped. Pairs of asterisks and of backquotes in the author's text were read as strong,
emphasis and code, and became calls [code: `convert`].

What one question was:
- A chain of whole-page frames: the whole story and the whole chain, always, even for one page.
  Only reading back was limited to the pages asked for [code, note].
- A chain with more than one page shape: the whole story was set **twice**. The first run, under
  the first shape, found which block began on which page; the second wrote the shape changes in
  [code: `lay_out`].
- A thread of placed frames: one question a frame, each starting at the byte where the last frame
  ran out. A frame with a frame after it was given a window of the story, not all of it: the first
  window is 1.5 times what the frame was estimated to hold, doubled if it did not hold, at most 6
  tries, then the whole rest of the story [code: `compose_pass`]. The window came with P8-558: every
  pass had laid the whole rest of the story, and a 411-page book with 399 threaded frames timed
  out; the row says the process had grown to 11.0 GB [note]. The sweep lists P8-558 as open.
- A document was never one question. The screen asked for one chain; the export asked once for each
  chain that held a story [code: `routes/compose.rs`, `export_chain_jobs`].

Steps between the stored text and Typst's lines: **five of its own, or six for a thread**.
This is my count from the code; Typst's own work comes after them:
1. copy the story's blocks, with each block's style settled into its departure;
2. build and check the request; line endings are made one kind here;
3. for a thread only, cut the question to one frame and its window;
4. write the Typst source, with a map from each source byte to the author's byte;
5. give the source to Typst's parser, which redid only the changed part;
6. index every node of the parsed source, so a drawn shape can be traced back later.
Then Typst ran the source as a program and laid out the pages, inside one call.

### Newer engine

It had three ways to set one text; the window used the first two [code: `place_by_route`].

1. **The pour (the main way).** Handed over by the window: the chain's words and their marks, its
   frames in order (id and rectangle in whole units), a default look (font name, size in units,
   bold, italic) and the font files, as bytes with a place in the file, each under the family name
   the author used. All typed. The engine's own code cut the text at each Enter, and then asked
   Typst for **one paragraph at one width, with no limit on height**. The lines that came back were
   put into the frames by the newer engine's own code, not by Typst [code: `pour.rs`].
   - Told to Typst for each stretch of one look: font family, size, bold, italic, letter spacing,
     word spacing, and whether letters may join [code: `paragraph_content`].
   - Settings told to Typst for each paragraph: justify, hyphenate, language, alignment, the start,
     end and first-line indents, the first-fit or the whole-paragraph line breaker, no stand-in
     fonts, and no marks hanging past the edge [code]. The window always sent English; justify and
     hyphenate came on together with the justified mark [code: `ParagraphFormat`, `poured.rs`].
   - Form: Typst's own typed text, space and break objects, built in memory. No text of the
     author's was ever read as Typst source. One piece of source was written: a fixed dummy text of
     single letters, one for each piece of text, parsed only to get source marks that tie a drawn
     shape to its piece [code: `recorded.rs`]. A piece over 65,535 bytes could not be traced, so
     long stretches were cut after a space [code: `text_children`].
   - If the next frame had another width, the rest of the paragraph was asked again at the new
     width, from the start of the first line that had not landed. If that line began after a hyphen
     Typst had added, the last lines were first set again to end at a space (text card 3, L134;
     corrected 2026-12-10 by cross-check). If the cut was still not safe for the letters' shapes,
     the text stopped there with a reason [code]. Tests:
     `equal_width_page_turn_retains_breaks_and_changed_width_resumes_at_the_proved_suffix`,
     `a_width_change_at_a_literal_hyphen_keeps_the_prefix_and_reports_the_cut`.
   - A justified paragraph over 4,096 characters (Unicode scalar values) was broken first-fit, as
     was any rest of a paragraph after a change of width [code].
2. **The distributor.** It took the whole chain in one question: words with marks, all the frames,
   a start place and start frame, the default look, and an object it could ask "how wide is this
   letter in this look?" [code: `place_text`]. Typst was not called. At this commit the window used
   it only for text with a widening, adjustment or line-start mark, for a joined shape that two
   colours cut, and for an imported text with a tab after an edit [code: `engine_mark_reason`].
3. **One frame-chain question to Typst.** An earlier form gave Typst all of a chain's text and up
   to every frame, and Typst filled the frames itself. The frames had to be of one width; else the
   answer was the refusal named MixedWidths, which the window worded "the frames it was given
   differ in width." [code: `SettledComposer::compose`, `route.rs`]. The window had limited it to
   one frame and 128 characters. At this commit the running window always has the pour's composer
   set, so only tests reach this way for flowing text; table cells still use its sibling (L129)
   [code].

The separate crate `verity-placer`, which sets already broken lines in exact fractions, was in the
repository, but no crate depended on it at this commit [code; searched every `Cargo.toml` and Rust
file]. The rules number that rose to 8 (shape card 1) is the distributor's.

Text brought in from a PDF and not changed since was replayed from the places kept in the save. No
line breaker was asked for it [code: `place_pdf_source`].

Steps for the pour: **four of the engine's own** before Typst (my count): cut into paragraphs with
their marks; gather stretches of one look; build Typst's objects; add the dummy source marks. Then
Typst set the paragraph. After it, the engine proved that the lines cover every byte in order.

### Nesting prototype

One question was one page with one fixed sentence of 68 characters. Handed over: Typst source text
naming the page size, margin, font and size, with the sentence after it, and one font file as bytes.
Any other sentence was refused: "unexpected test paragraph". A second page was refused: "paragraph
did not fit its single slot" [code: `proof.rs`]. The words were not escaped, since only the one
sentence was allowed in. Steps before Typst: one, joining the sentence to the settings.

## L127. What came back for a line and for a drawn shape

Short answer. The older system got back "runs" (stretches of shapes of one font and size on one
line) with doubles in points, and worked the lines out from them. The newer engine got Typst's
doubles, turned each place into whole units, and kept for each shape its number in the font, its
place, the pen before and after it, and the letters it stands for. In both, the height of a line
was worked out afterwards by the old systems' own code. Only the newer engine made caret stops
inside a joined shape; the older system kept it as one box.

### Older system (the run, the shape, the line)

For each **run** [code: `AttributedTextRun`]:
- the block and the style it came from, and its page;
- its place: left end and baseline, two doubles in points from the page's top left corner;
- its width: a double in points, the sum of its shapes' advances;
- its font, as the 8-byte fingerprint id of card F (L41), and its size, a double in points;
- two ranges of bytes: one in the Typst source, one in the author's block. Each is absent when it
  could not be proved. The author's range is the smallest start to the largest end, not a proof
  that every byte between made a shape;
- who wrote it: the author, or the old system (a note marker's digits);
- how far the font reaches above and below the baseline at that size, doubles in points.

For each **shape** in a run, three facts only: its number in the font (16-bit), its advance and its
sideways shift, both doubles in ems. Its own place and its own letters were not given. **Typst's
up-and-down shift and up-and-down advance were not carried at all**: no crate of the older system
names them [code]. Searched: every tracked file for both names, leaving out the audit's copies
under `docs/audit/_w5ent`. No ledger row about it was found.

For each **letter cluster** (shapes that came from one same range of the author's bytes): offset
from the run's left end and width, doubles in points, and the range. A shape with no proved range,
such as a hyphen the line breaker added, gave no cluster [code].

For each **line**, worked out by the old system from the runs, not handed back by Typst: baseline,
left end, width, reach above and below, block, and a range of bytes or none [code:
`page_text_geometry`]. Note markers were left out of lines and clusters, since a raised marker
would count as a line of its own [note]; held by `the_text_geometry_holds_no_generated_run` [test].

With them came: each block's first place; each figure's rectangle; which frame the page belonged
to and whether the page was laid out in that frame's shape; whether a placed frame held its text;
the count of pages; which fonts were used and how often; and, for a thread, the place in the text
where each frame began and ended [code]. Every answer was stamped with the story, its revision and a
fingerprint of the question. The frame's id came only from a thread; otherwise a caller went from
the page's number to the frame.

### Newer engine, the pour

For each **line**: its range in the paragraph, its range in the whole text (Unicode scalar values),
its paragraph's number, its baseline from the frame's top in whole units, its largest size, which
line breaker made it, and whether a new width could safely start at it [code: `ParagraphLine`,
`LandedLine`]. Its frame is the list it stands in.

For each **run**: its font, as a place in the list of fonts handed in; its size in whole units; the
settings of a variable font as 32-bit fractions; its text; and where it starts in the line.

For each **shape**: its number in the font (16-bit); its place across and down; the pen before and
after it (so the advance is the difference); and its range of UTF-8 bytes in the run's text. All
four distances are whole units, each rounded to the nearest from Typst's double in points. The
double was kept on the first answer only, and dropped when the line was made ready for a frame
[code: `Coordinate`, `typst_line`]. Number 0 meant the font had no such shape.

An added hyphen came back as a run with no text, one shape, and an empty range at the break. The
engine checked it against its own hyphenation table before letting the line through [code:
`allowed_hyphen`]; held by `a_terminal_item_at_an_unproved_break_is_refused` and
`a_proved_terminal_hyphen_consumes_no_extra_source_bytes` [test].

The whole answer also said where text stopped fitting, and, if a paragraph was refused, where and
why. Typst's warnings were not part of it: this way throws them away [code: `derive_geometry`].

### Newer engine, the distributor

It gave a line its range, top, height, baseline, and how many fifths of a unit the height was
rounded up by. It gave a letter its left edge and width in whole units, its look and marks, and
which letters are drawn as one joined shape [code: `Line`, `Stretch`]. It gave **no shape number**:
whoever drew the letter asked the fonts part again, by font name and character [code:
`letter_outline`]. Its baseline was the line's top plus the largest size on the line; its header
calls that "a simple choice for simple-1; a real baseline comes with real fonts" [note].

### What a caller had to work out, or ask again

Older system:
- A shape's own place: add the advances before it and multiply by the size. The PDF text layer did
  this [code: `pdf_text.rs`]. Its check that "every glyph rides the pen" reads only the sideways
  shift [code: `glyphs_ride_the_pen`].
- Which runs make a line. They were first grouped by baseline alone, so two columns side by side
  made one line, and the same text was drawn in two frames (P8-451, MUST FIX, closed 2026-09-18).
  They are now grouped by block and baseline, cut where a gap is over one em. Test:
  `a_columned_frame_shares_no_bytes_with_the_frame_after_it`; with the old grouping put back it
  fails at 8 of the heights it tries [note: the row].
- Where the next frame starts in the text: from the lines, the pictures and the story's order
  [code: `continuation_of`].
- The widths of a table's columns: a probe was written into the source to read them back [code].
- The height of a body line: a question of its own, answered without setting any text [code:
  `body_line_pt`].
- The drawing: asked for again. A second question ran the same request and returned each page as
  Typst's SVG picture [code: `render_svg_pages`].
- The characters themselves, cut from the stored block by the range; the colour, from the style.

Newer engine:
- A line's top and height: the engine's own rule, not Typst's. The baseline is four fifths of the
  largest size below the line's top, and the next line starts seven fifths of it below that top
  [code: `line_box`]. Both are rounded to the nearest unit; the distributor's line height is
  rounded up (card A, L9). Typst's own baseline was used only to find a shape's small shift up or
  down.
- The stops inside a joined shape: its advance was shared out evenly among its letters. Only plain
  Latin letters were allowed this; for any other cluster the text stopped there with "the glyph
  cluster at letter N has no proved internal caret stops." [code: `NativePour::project`].
- The colour: from the letter's marks. The outline: from the font file, by shape number.
- The place on the page: add the frame's corner.

### Nesting prototype

For each shape: its number in the font, the letters it stands for as text, and its place across and
down as a whole step and an exact leftover fraction. Beside them: the raw doubles, the bits of each
baseline, and the page as Typst's SVG. It gave no range, no advance, no font and no line for a
shape. The lines were only counted [code: `proof.rs`, `main.rs`].

## L128. Where a Typst thing appeared outside the code that called Typst

### The count

How I counted. A "part" is a crate of the repository's one workspace: 20 at this commit, counting
the small tool `tools/declaration-census`. I searched every tracked Rust file for the word "typst",
any case, with a script that split comments, strings and the rest of the code. Then I searched for
paths that begin with a Typst crate's name. `docs/audit` was left out: it holds copies and probes.

- Parts that depend directly on a Typst crate: **2**. `pubapp-validation` on four of them (typst,
  typst-layout, typst-svg, typst-kit), `verity-layout` on two (typst, typst-layout) [code].
- Parts that use a Typst type in product code: the same **2**. In the older system it is one file,
  the adapter. In `verity-layout` it is four: `lib.rs`, `derive.rs`, `recorded.rs`, `wrapped.rs`.
- Parts whose product code has the word in a name of its own: **5**. The two above,
  `pubapp-harness`, `verity-shell` and `verity-witness` [code].
- Parts that have the word anywhere, comments and tests too: **10**. The five above and
  `pubapp-vocabulary`, `pubapp-doc`, `pubapp-import`, `pubapp-wrap`, `verity-engine`.
- Rust files with the word: **166** (164 in those ten parts and 2 in `spikes`). By part: validation
  56, doc 42, harness 19, shell 17, layout 14, vocabulary 10, import 2, witness 2, wrap 1, engine 1.
- The prototype used Typst types in one file, `proof.rs` [code].

### A Typst type in another part's interface

- Older system: **none.** Held by `only_the_adapter_names_a_typst_type`, which reads every source
  file of the crate, and by `the_engine_world_is_implemented_on_a_private_type` [test]. The word
  itself got out in two names that callers used: the composer's type name, and the adapter's module
  name in the harness, for a plain pair of counters and for reading a font file's family [code].
- Newer engine: **one.** A public record of a paragraph's indents has an open field holding Typst's
  own alignment type [code: `ParagraphGeometry`]. The window's code builds that record to check the
  indents an author asks for, and does not touch the field [code: `model.rs`]. No test forbids a
  Typst type in this crate's interface. I found no fault traced to it: no ledger row names
  `verity-layout`.

### Typst source outside the emitter

- In a stored document, a style or a template: **none found.** I searched the tracked files, saved
  fixtures included, for the openings of 16 common Typst commands, leaving out notes (`.md`),
  `archive`, `docs/audit`, style sheets and the tools' own data files. There was no hit in a saved
  document, a style or a template. No tracked file has Typst's own file ending.
- An importer: none. The import crate has the word in one comment and one test.
- What was stored was the older system's own small convention: pairs of asterisks and backquotes in
  a block's text, turned into Typst calls when the source was written [code: `convert`]. So the
  stored text was not Typst source, but some of its characters had a meaning beyond themselves.
- Tests: Typst source written by hand stands in the tests inside `typst_adapter.rs`, and expected
  source in those inside `emit.rs`. `tests/source_safety.rs` types Typst commands as an author's
  words and checks that they are set as plain letters [test]. The prototype wrote source.
- Faults. The emitter and Typst's parser disagreed about where a line starts: a bold stretch that
  began with an equals sign vanished, the same bytes in other kinds of block became a heading, and
  a number and a full stop refused the whole document (P8-444, MUST FIX, closed 2026-09-16). Test:
  `a_marker_just_inside_a_wrapper_does_not_cost_the_author_the_words`. Code written as a quoted
  string could not be traced to the author's letters, 1,302 runs on one fixture (P8-171, closed;
  the count is in `result.rs`) [note]. A page break written inside a placed frame made Typst refuse
  the whole document (P8-443, MUST FIX, closed for good
  2026-09-23; closed and reopened 2026-09-16; corrected 2026-12-10 by cross-check).

### Typst's drawing, read by other parts

Two other parts of the older system read the SVG that Typst wrote, and so leaned on its shape. The
document crate swapped reserved marker colours in it for the author's colours
[code: `render/text_markers.rs`]. The harness cut Typst's letter outlines out of it by their tag
names, and read the ink of each letter from it [code: `routes/export/text_ink.rs`]. Shape card 6
(L122) gives what came of that.

### Typst's own words in a message the author saw

- Older system: **kept back on purpose.** The author saw "composition engine failed with N
  diagnostic(s)" or "internal emitter fault" [code]. The reason given: engine text can name details
  of the written source, and could help someone search for a way past the checks [note]. Held by
  `public_engine_errors_expose_no_engine_owned_message` [test].
  - Faults. At first the words were thrown away, so nothing on the machine said why (P8-264, MUST
    FIX). Typst's warnings were thrown away too, so a page that had lost words was reported as
    good (P8-450). Both now go to the error stream and a short list in memory. Then a warning that
    came back on every composition pushed the real faults off that list (P8-457, closed
    2026-09-18). Tests: `a_warning_the_engine_raises_reaches_the_log`,
    `a_recurring_warning_does_not_evict_the_faults_the_reader_came_for`.
- Newer engine: **yes.** A refusal was shown as "in Typst's own words: "..."", with "and N more"
  after it when there were several [code: `route.rs`]. A table cell's panel showed Typst's warnings
  as they came, and a cell's refusal as "Cell text could not be composed: " and then the error
  printed in its raw programmer's form [code: `table_panel.rs`, `tables.rs`]. The name itself was
  shown to the author: "Placed by Typst.", "Typst was not asked: ..." [code]. No ledger row about
  these was found.

### Typst's version in a save or a fingerprint

- Older system, in the save: in **three** places, each the record of a measured line height: a
  figure's sizing, a template's, and the template a story had taken [code; checked in the saved
  fixtures]. 22 saved checkpoints among the test fixtures hold it. It went into the document's
  fingerprint only through those records. A document with none held no Typst version [code:
  `state_hash.rs`].
- Older system, elsewhere: in the key of every kept page; in the identity beside every layout
  fingerprint, though not inside it; and in each approval. After a change of engine an approval was
  refused: "the approval "X" speaks for the engine that composed it, and the engine composing now
  is another, so nothing was made from it; approve this engine's composition" [code: `save.rs`].
  The browser window showed it under "Engine identity" [code: `chrome.js`].
- Newer engine: in the record of placed pages kept beside the save, for each chain and frame, and
  in the fingerprint of an imported line's placing [code: `page_diaries`, `source_import.rs`]. The
  words and frames themselves held no Typst version.
- The prototype wrote "0.15.1" by hand in its result file, not in the saved page [code].
- Faults:
  - The version was read from one crate's own lock file, while four lock files existed and another
    one could have decided the build. Two documents set by different engines could then have had
    one fingerprint (P8-138, P8-150). The rows call it possible, not seen. It was closed by one
    lock file for the whole repository (2026-08-09). The build now also stops if typst and
    typst-layout differ in version [code: `build.rs`].
  - A written contract kept a page fingerprint under an identity the program could no longer
    produce (P8-320: its severity cell says CLOSED, and the sweep still lists it). Another such
    fingerprint stood under the wrong identity for three weeks, since the check read its label
    and never its value (P8-460, closed 2026-09-18).
  - A measured line height was called out of date after any edit, though the engine was the same
    (P8-643, closed 2026-10-04).
- Changes blocked: none was found that a Typst name alone stopped. Card 3 of this round has what
  Typst could not express. L141 has what a change of version did.

## L129. Text that was not the flowing text of a chain

Short answer. In both systems a caption was ordinary text with no question of its own kind. A table
cell went in the same run as the page's text in the older system, and by its own question in the
newer engine. A footnote's own text was a separate story with its own frame in the older system,
and does not exist in the newer engine. A running head did not exist as a kind in either.

### Older system

| Text | Question | In one run with the flowing text? |
|---|---|---|
| Caption | the same; it was an ordinary block of the story | yes |
| Pull quote, aside, list item | the same; each a kind of block | yes |
| Table cell, typed grid | the same; all cells of a table went as one Typst table call | yes |
| Note marker (the digits) | the same; sent as finished digits with their place | yes |
| A note's own text | the same form, but as another story with its own chain and frame | no |
| The rule above notes | not at all; drawn by the document's own shapes | no |
| Running head, page number | not at all | - |

Detail:
- **Caption.** A link from the figure to a block names the caption. The link changed nothing in how
  the block was set [code: `link_figure_caption.rs`, `project.rs`].
- **A note's own text.** The function `add_note` made a story, a chain and one placed frame, on a
  page that its caller named [code]. Typst's own footnotes were never used: no emitted source has
  one [code]. A test did show that Typst would have placed one at the page's foot, at 360 pt on a
  400 pt page with 40 pt margins, in all 5 arrangements tried:
  `a_container_does_not_disable_footnotes` [test]. The reason written down for the
  rule above the notes: Typst's own rule paints, and the adapter refuses any paint from Typst
  [note: `separator.rs`].
  - A note was one frame with no next one, so it could not run on to another page; text left over
    was to be reported [note: `notes.rs`].
  - The screen asked for one chain at a time, so a note's text was not in the question that set the
    page it stood on. The export asked for every chain that held a story [code].
  - Fault: no door of the program adds a note, and its text stays on its page when the marker moves
    to another (P8-559, open). The export refuses such a page unless it is told to go on (P8-329:
    its row says closed 2026-09-11, and the sweep still lists it; corrected 2026-12-10 by
    cross-check). Test: `paginated_export_blocks_a_note_body_on_the_wrong_composed_page`.
- **Running head and page number.** No kind, field or command for a running head exists; searched
  `pubapp-*` sources for running head, header, footer, folio and master. The Word importer reports
  "headers and footers: their parts are not read"; the InDesign one "master spreads (running heads,
  folios, background furniture): not read" [code: `loss.rs`]. No page number reaches any output
  (P8-562, open).

Faults of text set in one run with the page's flow. All but the last two of these are about tables:
- A table that crossed from one placed frame to the next came out wrong and was reported as whole:
  a cell drawn on both pages, columns lost, and in the typed grid words on no page (P8-445, MUST
  FIX, closed 2026-09-18). The cause: a row is several blocks on one baseline, and the code that
  found where to go on took it for one line. A table now goes on only at the start of a row. Test:
  `a_cell_table_threaded_across_a_boundary_lays_each_cell_on_one_page_only`. A row too tall for its
  frame is refused: "row N of the table beginning at cell X does not fit the frame this pass begins
  at; a table resumes only at a row boundary, so the row can neither be placed here nor moved on".
- The second part of a split table measured its columns again from its own rows, so its widths
  differed. The first part's widths are now carried over [note: the emitter, decision DC-173].
- A table across a change of page shape was refused with no reason given (P8-446, closed
  2026-11-12). It is still refused, now by name: "the table beginning at block "X" runs across page
  N, where the chain changes page geometry; a table is laid as one engine call and cannot change
  page geometry part way through". Test:
  `a_table_across_a_change_of_page_shape_composes_or_is_refused_by_name`.
- A cell's size, alignment and space were stored and fingerprinted, and never set: a cell that asked
  for 24 pt was set at 9.5 (P8-447, MUST FIX, closed 2026-09-18). Test:
  `a_cell_composes_at_the_size_its_override_asks_for`. The typed grid had the same fault (P8-616,
  closed 2026-10-03). Mending that let a story's first-line indent into cells, 56.00 pt to 67.40 pt,
  caught in review. Test: `a_grids_leading_moves_no_cells_first_line`.
- A German grid made a debug build panic inside Typst (P8-618, in the sweep's open list).
- A note marker of the body's size was joined by Typst into the author's run. The old system splits
  the run by who wrote it. Test: `a_marker_at_the_body_size_is_still_its_own_run` [note, test].
- The paragraph after a heading, figure, quote or aside had no indent and no space, since Typst by
  default holds the indent back there (ST-31, closed 2026-08-05). No suite had measured it.

### Newer engine

- **Caption, pull quote, running foot:** each was a text of its own, with its own chain and frame,
  and was set by the same question as any flowing text. The test magazine has two captions and four
  running feet made so, with the page numbers typed in as words [code: `verity-corpus`].
- **Table cell:** a question of its own, `compose_cell`: the whole cell's words with their marks,
  one width, and no limit on height. The width was the column less 3 points at each side [code:
  `tables.rs`]. Cells were never set in a run with a page's text, and each cell was its own run.
  It differed from flowing text in these ways [code]:
  - All the cell's paragraphs went in one question, not one each.
  - The height came from Typst, with no line spacing stated. Flowing text took its line heights from
    the engine's own rule (L127). So the same words could stand at different heights in a cell and
    in a frame.
  - Letter spacing and word spacing were not applied; the panel said "Some text marks are saved
    without a table preview." Alignment, justifying and indent marks were not applied either, and
    are not in the list that this sentence is made from.
  - A fault stopped the one cell, and the rest of the table was shown.
  - A row that did not fit the page ended the table there: "Rows from X do not fit on this page."
- **Footnote, endnote, running head as a kind:** none. Searched every `verity-*` crate for caption,
  footnote, endnote, running head, folio and page number; the only hits are words in the test
  magazine and one test's comment.
- **Faults:** none found in the ledger for cells or captions of the newer engine. The test that
  holds cells is `native_table_edits_reflow_one_grid_and_reopen_at_the_same_pixels` [test].

### Nesting prototype

None of these. It set one paragraph and refused any other text [code: `proof.rs`].
