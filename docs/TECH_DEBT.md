# Technical debt

## Document structural indexes

**Open · Debug before or during the benchmarking stage.** Recorded on December 12, 2026.
The four-page alpha keeps the current Document lookups. The experimental indexes remain outside the build.

### What to reproduce

The experiment added a page-owner tree and shared ordered maps for docket names and asset
fingerprints to Document at `5ebd904`. A lookup could reject a duplicate name or an invalid move
much sooner, but successful edits still checked the whole revision. With 4,000 extra dockets,
4,000 assets and 4,001 pages, opening the same snapshot went from 6.09 ms to 8.45 ms.

Keeping two revisions exposed a larger problem. Updating a shared map copied untouched keys.
The figures below count extra live heap bytes after one edit, with the earlier revision held.

| Edit | Untouched entries | Current | Experiment |
| --- | ---: | ---: | ---: |
| Rename one docket | 32,768 dockets | 9,151 | 2,486,590 |
| Add one asset | 32,768 assets | 3,976 | 2,568,672 |

### How to resolve it

1. Measure the page-owner tree separately. Compare successful moves in both early and late
   dockets, refused lookups, opening, title changes and retained revisions. Repeat at group
   sizes 4, 40, 400 and 4,000 with the same inputs and build settings.
2. Trace the full copies made by `Arc::make_mut` on the two ordered maps. Test sharing unchanged
   branches across revisions. Vary the number of untouched dockets and assets independently.
3. Check the [Gen 13 retention rule](briefs/DOCUMENT_BRIEF.md#L1424) and
   [T7 sharing cases](plans/DOCUMENT_TASKS.md). Compare exact refusals, findings, reads,
   writes, identity ceilings, forward and backward replay, failed edits and fresh reopen.
4. Record the measurements and decide which indexes, if any, earn their opening and memory
   cost on real editing workloads. Close this item with the decision and supporting evidence.

## Record fingerprint speed

**Open · Decide when opening a real project is timed (P5).** Recorded on December 12, 2026.
The four-page alpha keeps the current fingerprint. No fast path is in the build.

### What to reproduce

Record's own SHA-256 (`crates/record/src/digest.rs` at `4776dfe`) gives the right answers and is
slow. It was timed on an Intel Core Ultra 7 270K Plus, release build, best of seven runs, beside
a plain hand-written version, a hand-written fast path on the processor's SHA instructions, and
the `sha2` crate at version 0.10.9. All four agreed on every input tried.

| Test | Record | Plain | Fast path | `sha2` crate |
| --- | ---: | ---: | ---: | ---: |
| One 256 MB buffer, in MB/s | 143 | 413 | 3,676 | 4,597 |
| 1,000,000 chained records of 200 bytes, in ns each | 1,729 | 590 | 113 | 86 |
| 1,000,000 chained records of 1,000 bytes, in ns each | 7,211 | 2,484 | 320 | 250 |

Three further facts.

- `asset_fingerprints` works every asset byte twice: once for its 8,192-byte piece and once for
  the whole asset. Changing that would change what is saved, so it is outside this item.
- The fast path is safe code with no pointers and one unsafe call, made after the processor's
  instruction sets are checked. It reaches about three quarters of the crate's speed. That last
  quarter was measured and not chased: a pointer load was no faster, and reading sixteen bytes
  as one 128-bit number was slower.
- Why Record's version runs at a third of the plain one's speed has not been traced. The likely
  cause, untested, is that `compress` moves all sixteen schedule words on each of its 64 rounds.

The timing program is not in this repository, because it uses the `sha2` crate to prove against.
It was written in a Claude session on December 12, 2026, as `sha256-fast-path`, and is the
owner's to keep.

### How to resolve it

No answer here changes a saved file or a seal: SHA-256 gives the same 256 bits however it is
worked. So the alpha can keep the current code.

1. Time the opening of a real project, as P5 asks: the checking of seals on a long journal, and
   the fingerprinting of large assets. Stop here if neither shows.
2. Done on December 12, 2026: `compress` now works the message schedule sixteen words at a
   time, with no index, under the workspace lints. It measured about 340 MB/s on the same
   machine, the plain version's speed. The figures in the table are from before that change.
3. Decide between three ways to the rest of the speed, each of which needs the owner's ruling:
   the `sha2` crate as pinned outside code in Record (H14), with Record's own code kept as the
   check it must agree with; a fast path of Verity's own, in a crate of its own, with its one
   unsafe call (H6); or neither.
4. If a fast path of Verity's own is ruled in: write the path for ARM processors, which could
   not be written or tested on an Intel machine; force the plain path in the gate, so both are
   tested on every machine; plant faults in the fast path; and look again at the last quarter of
   the speed.
5. Check records and assets on spare cores (P1, P4). Each record's seal can be checked alone,
   because the seal before it is already in the file.
6. Close this item with the measurements and the ruling.

## Record writer interface and evidence

**Open. Review before general journal editing.** Owner decision on December 13, 2026.

The alpha requires the expected sealed revision on every title edit. Compare it with the
last applied revision under the same lock as the write. A mismatch gives `changed_elsewhere`.
The unchanged result retains the checked state. An uncertain save needs a typed distinction
between a fresh observation and the last state known before the attempt.

Before lifting the first-save restriction, review these choices with Door. Decide whether
the session should hold the revision instead of each command, which additional file changes
must invalidate an edit even when the applied seal matches, and how to present a failed
reinspection without showing stale evidence as current. Keep the same-size replacement,
unchanged damaged file, competing writer, failed rollback and failed reinspection cases.
Revisit the title-only snapshot size calculation before adding other kinds of writes.

## Record opening limits

**Open. Revisit before sharing documents across versions.** Owner decision on December 13, 2026.

The alpha returns `reader_limit` before reading a metadata body over 64 MiB, decoding more
than 1,000,000 items in one body, or reading candidate metadata beyond eight times the file
length plus 16 MiB across both scans. Asset payloads are outside these limits. The refusal
does not establish damage. Measure large real publications and peak resident memory before
changing these provisional ceilings. Review the limit sentence and detail names with Door.

## Record misfit hidden by a reserved field

**Open. Settle before consent or repair.** Record review 350236a, finding 1, December 13, 2026.

Give a joined title change the wrong earlier title. Alone it gives `does_not_fit` and
`word_needed()` is true. Populate a reserved project field as well and the reader reports
only `field_not_supported`. It still shows record 2 and refuses to append, but no longer
asks for the author's word. In `changes/saved.rs`, decoding stops before Document can
check the earlier value.

Decide which finding takes precedence when the modeled fields already prove a misfit.
Keep the review's X0, X1 and X4 cases together. Check the misfit alone, both conditions
and a fitting change with the reserved field. Verify the finding, the need for the author's
word, the last applied state and unchanged bytes. Unsupported history must stay read-only.

## Record can show an earlier state without a warning

**Open. Address before Door displays a file.** Record review 350236a, finding 2, December 13, 2026.

A sound change with a supplied input or a new actor on the roll can join as record 3
while the displayed document remains at record 2. The findings can be empty and the
warning absent. Neither tells Door that it has reached the last saved state.

Door must check coverage, `Inspection::unsupported` and `Report::first_unapplied` and
show where application stopped. Decide whether Record also supplies a warning. Test
both examples (Y1 and Y2) beside a fully applied change and a file with separate damage.
Show which revision the author is seeing. Unsupported history alone requires no consent.

## Record number and predecessor after the first title save

**Open. Block any second append until resolved.** Record review 350236a, finding 4, December 13, 2026.

The public writer admits only an ordinary first save. Behind that check, `append_wire.rs`
writes number 3 and the starting snapshot's seal. `append_io.rs` also reports number 3.
Bypassing the check in a private test gave `Accepted` for another record 3. Reopening
reported `record_out_of_turn` and ignored the second title.

Derive the next number and predecessor once from the checked revision under lock.
Use that decision for the saved bytes and the returned head. Keep the public refusal
and byte-preservation test until the writer can extend history. Then accept two changes
in sequence and reopen after each. The joined and applied heads must match the returned
head, the intended titles must appear and the clean control must have no findings.

## Record folder flush after Windows publication

**Open. Resolve Wri 3 step 5 before Door writes.** Record review 350236a, finding 5, December 13, 2026.

On Windows, `Cleanup::confirm` checks the temporary name after linking the destination.
It skips the parent folder flush. On the tested Windows 11 NTFS volume an ordinary user
could flush a directory handle opened with write access. The read-only control failed
with access denied. This establishes availability on that volume only. Survival after
power loss remains untested.

Decide whether to attempt the flush or amend Wri 3 for Windows. If attempted, test that
it follows the link and precedes success. Inject failure through the disk interface and
retain the failed step and fresh inspection under Wri 6. A readable target cannot prove
durability. Keep a lingering temporary name separate from a failed folder flush.

## Record temporary name still being deleted

**Open. Reexamine before Door saves on Windows.** Owner decision on December 15, 2026.

Another program holding the temporary file could make a verified save report `write_outcome_unknown`.
"Access denied" on that name now means the name may remain. The target is still verified in full before
success. A missing folder no longer counts as proof that the name is gone, because the save may have moved
with it. Reexamine with the simulated scanner, with the machine's real virus scanner running, and
together with the folder flush (Wri 3 step 5). Expect no uncertain report for a verified save. A second,
rarer race can refuse a save before anything is written. It is true but unhelpful, and is not fixed.

## Record save cost

**Open · Brief before a document is long enough for saving to be felt.** Recorded on December 19, 2026.

Every save that writes re-reads and re-hashes the whole file and its backup, syncs to disk twice
and, on Windows, starts `fsutil.exe` up to three times to count hard links. Read from the code on
December 19, a save costs about 95 ms on a file of a few kilobytes, and the re-reading grows with
the file. The split between starting processes, syncing and virus scanning has not been measured.

The cost showed first in the tests. Several Record tests make many saves and sat near the
three-second limit, so they failed the gate whenever the machine was busy. The owner raised that
limit to six seconds on December 19, 2026. One test was also cut from eight editions to two.
The higher limit hides slowness that is real.

Decide whether the hard-link count can be checked once for each writer, or through a Windows file
call, and whether a save can verify only what changed since the last verified save. Both change
the save-safety design, so both need a brief and a ruling first.

## Observation laps run for every document

A layout needs an observation lap, an extra lap run only to see whether anything moved, only when
a page shows something the layout itself decides: a page number in a reference or a contents
list, or a footnote's room. A document with none of these is final after one lap.

Today the window does not tell the two apart. It runs its settling loop for every document, with
a limit of eight laps where the ruled limit is five, and it measures before it tests whether
anything moved (`desktop/src/book/native/combined/settlement.rs` and
`crates/studio/src/pagination/settle.rs`, read on December 19, 2026).

The owner ruled on December 19, 2026 that a document's settling need is page numbers, footnotes,
or neither, and that one whose need is "neither" is laid out once with no settling check. The
limit of five laps stays for the documents that need it. His words: "we should just be running
extra passes for these use cases, I don't want to be doing it every time." (He called a lap a
pass and a run of them a round until his ruling of December 20, 2026.)

Build the settling need and skip the loop when it says "neither". Bring the loop to the ruled
five laps and the ruled order of its stops at the same time. Until then, every document pays for
a check that only a few need.

## Two builds of the breaker

The owner ruled on December 19, 2026 that the breaker's search and its Exact scheme are each
built twice, once by each model family, and that a simple checker tries every possible set of
breaks on small paragraphs. The two builds must agree before the first rules number is frozen.
He asked for this to be marked as debt "to revisit and possibly consolidate".

Two builds are a cost that lasts. Every change to the search is made twice, and every scheme
added later raises the question again. The second build exists to test the brief and to check
the first build's answers. Once that is done, keeping both may not be worth what it costs.

Revisit when the two builds first agree on every case, and again when the first rules number is
frozen. Decide then whether one build is kept and the other retired, whether the second stays
only as a check that the gate runs, and whether a later scheme needs a second build at all when
an outside program can check it, as real TeX can check a TeX scheme. Nothing is built yet.

## Ink past a frame's edge has one rule where it needs several

The owner ruled on December 19, 2026 that printed letters may pass a frame's outer edge by
default, that a frame has a switch to keep them inside at its top and bottom, and that the
author is told when ink crosses the edge of a frame with a border or a background.

He asked for more than that one rule. His words: "we can also just make rules and error/warning
states for this too. If there is a linked next frame then it overflows obviously, if its inside
what can be absorbed. Mark as tech debt and see what we can make it do for the best user
experience."

Design the states before the switch is built. The ones he named: where a linked next frame
exists, a line whose ink will not fit goes on to it; where the excess is small enough to be
absorbed, it is absorbed and nothing is said. Still to work out: what "can be absorbed" means
for ink, as a stated amount; which cases are a warning and which an error; what happens in the
last frame of a story, where there is no next frame; and how each state is shown. Nothing is
built yet.

## Line spacing has a refusal where it should have states

The owner ruled on December 19, 2026 that a leading or a set gap which would put a line on or
above the line before it is refused when it is entered; that lines merely close enough for
their letters to overlap are drawn as set, with a quiet mark; and that an old file holding a
refused value is placed and reported. His condition: "don't allow us to lose any functionality
like the stacked headline, write states and keep it as tech debt to revisit later."

So no effect a designer can get today may be lost. Tight leading with overlapping letters, as
in a stacked headline, must keep working. Write the states out before this is built: ordinary;
close; on top or backwards; and found in an old file. Say for each what the author sees.

Revisit the refusal itself. A pitch of nought, or a negative one, is refused under this ruling.
If a wanted effect turns out to need one, such as one line printed over another on purpose, the
refusal should become a state with a warning. Decide that when display type is first tried on
real pages. Nothing is built yet.

## Indents beside a picture are ruled without having been tried

The owner ruled on December 19, 2026 that when a paragraph's indents leave too little room in
a strip, only the widest band is considered; the strip is passed over; the text goes on to
the next linked frame when no strip fits; and a line that can never fit is drawn with its
indent cut down, and flagged. He added: "revisit once we get the rest of the program going to
test use cases."

The ruling was made on paper. The other choice was to try the strip's next-widest band
before passing the strip over, which uses more of the room but can put neighbouring lines on
different sides of a picture. Try both on real pages with pictures of several widths once
text wraps round pictures in the window. Decide then whether the choice of band becomes a
line breaking preset field. Nothing is built yet.

## A frame's title is ruled only as far as its tie to the frame

The owner ruled on December 19, 2026 that a title belonging to a frame is its own box, tied
to that frame, and not part of the story's text. On whether the story's text wraps round the
title where the two overlap, he said: "B/C, I think this will be easier to play with when the
pages are more editable."

So the tie is ruled and the wrapping is not. The proposal is that an overlapping title is an
obstacle like a picture, under the same wrapping rule and the same states, which needs no new
machinery. Try it once frames and their titles can be moved about in the window. Also open
until then: whether a frame may have more than one title, and what moving, copying and
deleting a frame does to its title. Nothing is built yet.

## Running out of frames is ruled without having been tried on headlines

The owner ruled on December 19, 2026 that a paragraph which can only be partly placed is
broken as a whole, and the lines that fit are placed, so that adding a frame never moves the
lines already there. He added: "mark as tech debt to revisit on headlines."

The cost shows in short display text. With room for one line 10 wide and words of 6, 3 and 3,
the best whole paragraph puts the first word alone, so one word is placed where two would
fit. A check on December 19 found this under the headline preset and not under the body
preset. Try headlines on real pages. Decide then whether "fill the room" becomes a choice in
a line breaking preset. Nothing is built yet.

## "Balanced" does not yet balance

Every paragraph saves one of three values for how it is broken. One is called balanced and is
meant for headings. Today's code breaks the paragraph as a whole under that name and lets the
last line be a quarter empty. It does not even the lines.

The owner ruled on December 19, 2026 that from the first rules number the value means a
whole-paragraph break with the paragraph's own numbers for unjustified text, and that a
heading's lines are evened by the Headline preset's charges. He added: "mark as tech debt to
try balancing on headlines."

Charges alone do not promise even lines, so a heading may still come out uneven under a
setting called balanced. Try headings on real pages, in the same trial as the entry above.
If the preset does not even them, build a true balancing search, as InDesign's Balance Ragged
Lines does. Nothing is built yet.

## Profiles for other programs are an aim, not yet a design

The owner's aim, in his words of December 19, 2026: "It's not just tex, we want to be able to
make profiles for any typesetting language, so we can import and exactly copy them too.
indesign, typst, all of them." He asked for it to be kept as an aspiration and not ruled.

What is ruled that day: the search asks a scheme eight questions, so a scheme can match its
original exactly; the TeX scheme matches real TeX on a stated subset, is built once before the
first rules number is frozen, and is proved against real TeX.

What is proposed and not ruled:

- A profile names its target program and version, and states its level: exact and proved;
  imitation by presets; or "as set", where import carries the original's line endings in as
  fixed lines until the author edits the paragraph.
- TeX can reach exact. Typst can reach exact one version at a time, but it appears to score in
  floating-point numbers, which the core forbids, so matching it needs a ruling of its own.
  InDesign and Quark do not publish their methods, so they can reach imitation and "as set"
  only.
- The TeX target is Knuth's original, as its source file defines it.
- An exact profile is proved against the real program, run as a developer's tool, with its
  answers saved in the repository so the gate never needs the tool. Whether such a tool may be
  installed is not ruled, and any download is asked for at the time.
- Each new profile starts with a paper like `docs/plans/SCORING_SCHEMES_ON_PAPER_2026-12-19.md`,
  since the eight questions were found from TeX alone. Typst's paper has not been written.
- Matching a page needs the same pieces as well as the same breaks, which is separate work on
  the measurer for each program.

Revisit when the TeX scheme is about to be built.

## The window has no stated scale

The guide's unit is the grid step, 50,800 to the point (`crates/numbers/src/length.rs`). The
window does not use it. It stores plain counts in the same `Length` type and treats one count
as about one screen pixel at full size: its page is 640 by 840, a 14-point font is stored as
14, and a frame 240 wide is stored as 240. No code says what size one count is. Read by the
guide's rule that frame is about five thousandths of a point across. Read on December 19, 2026
from `desktop/src/paper.rs`, `desktop/src/display.rs` and `desktop/src/font/composition.rs`.

The window's text engine works in steps of 1/10,240 of a count and brings line stops back to
whole counts by a named rounding, `line_place`. Other conversions there divide with no name:
a glyph's advance (`desktop/src/font/raster.rs` 93), tab stops, and a title's width. The old
breaker in the window scores lines in floating-point numbers.

The owner ruled on December 19, 2026, in the words "B now, A as the stated destination":
one window count is exactly one point, which is 50,800 guide units; everything new, the
breaker first, works in the guide's unit, with counts multiplied going in and answers kept
fine and turned into pixels only when drawn; and the window's full move to the guide's unit,
with real paper sizes, is the destination.

That move is the debt. Do it before the save is promised to anyone outside. It touches page
sizes, every frame and picture rectangle, font sizes and the test documents. Not yet read:
whether saved documents hold counts in places the guide says are guide units. If they do, the
move converts saved files, which costs little while there are no outside documents. The
unnamed divisions above need names under N3 at the same time, and the old breaker's
floating-point scoring goes when the new breaker replaces it.

Two more findings of the same day, both for the step where text wraps round pictures. No font
rise or fall is read anywhere: the window reads only a font's whole height, and Document's
only rise-like figure is eight tenths of the size for every font. And no live code hands a
picture to a frame: every frame is built with an empty list of obstacles, the window may not
use shape work, the door offers no way to describe a picture, and a picture has no saved
setting that says text avoids it.

## The full check runs on every layout

The owner ruled on December 19, 2026 that the full check of a landed result runs in every
build and on every path, including the one that hands back a whole kept answer at once. His
words: "A for now, possible run at snapshots and saves later."

The check proves a layout is sound in structure. It does not prove the breaks are the best.
Its cost while typing has not been measured. Measure it once the new breaker is in the window.
If it is too slow to run on every layout, run it at snapshots and at saves, as he suggested,
and keep a shorter check between them. Until then it runs always.

## The pieces of a paragraph are ruled on paper

The owner ruled on December 19, 2026 that a paragraph reaches the breaker as a row of four
kinds of piece: a box, glue, a break point and a tab; that a line may end only at a break
point the measurer supplied, so glue alone never grants a break; and that the give letters
have is carried on the boxes. His words: "A, but we will revisit later, tech debt it."

The four kinds are fixed into the first rules number, since they are what the search reads.
Revisit them before that number is frozen, once the measurer has made pieces from real text.
Look at whether four kinds are enough for tabs, inline pictures, hanging punctuation and
letter spacing; whether the TeX scheme's paragraphs can all be expressed in them; and whether
anything had to be bent to fit. Nothing is built yet.

## The measurer is still in the window

The owner ruled on December 19, 2026 that the breaker is a new part which may use Numbers
alone, and that the measurer stays in the window for now. His words: "A, but revisit later,
tech debt it."

The breaker gives the same answer for the same pieces on every machine. The measurer does not
yet carry that promise. It reads font files and uses outside shaping code, and it sits in the
one part still outside the gate's stricter rules, so the pieces it makes can change when a
library changes. Revisit when the breaker is working in the window. Decide then whether the
measurer moves into the core, which is a ruling on outside code under H14, and whether the
breaker's row in the parts table needs anything beyond Numbers. Nothing is built yet.

## The comparison of the old breaker with the new rests on a list made on paper

The owner ruled on December 19, 2026 that the old and new breakers are compared on the same
paragraphs; that every difference is assigned to one cause on a list fixed beforehand; that a
difference which fits none is a fault; and that the dated results are kept. His words: "yes,
the list fixed beforehand, but tech debt it."

The list has fourteen causes, each from a ruling or from what the readers found in the
window's code. It was written before either breaker had been run against the other, so it may
be wrong in both directions: a real cause may be missing, and a listed one may never occur.
Revisit it after the first run. Strike causes that never appear, add any that the owner then
rules, and say for each how many paragraphs it moved. When the old breaker is removed, the
list and its results stay as the record of what changed. Nothing is built yet.

## A failed search starts again where it might have kept its work

The owner ruled on December 19, 2026 that when the whole-paragraph search runs out of budget
or finds no legal answer, the paragraph is set afresh by first fit, with six states deciding
what is relaxed and what the author is shown: found; found on the second try; out of budget;
no legal answer; a word broken by last resort; a single letter running past the edge. His
words: "yes, first fit with the six states, but tech debt it."

Starting again throws away whatever the search had worked out. The other choice was to keep
that work and finish the rest by first fit, which gives better lines at the top but is hard
to state exactly, so two builds might differ. Revisit once the breaker is built and timed.
Count how often a real paragraph falls back, and decide then whether keeping the search's work
is worth stating. The budget's number, and how much of it is held back so the fallback can
always run, are both provisional until then.

## The search contract is ruled before the search has run

The owner ruled on December 19, 2026 that ways of reaching a break are kept apart by every
difference that can change what follows: the place in the text; which line it is, until all
remaining lines are one width; how tight the previous line was; how many lines in a row have
ended in a hyphen; anything the break carries onto the next line; and any request for a line
more or fewer. Two ways may be merged only when everything open to one is open to the other at
the same cost. The Exact scheme never stops early without proof. A line squeezed past its full
allowance cannot be set. His words: "yes, rule the search contract, but tech debt it."

The contract makes the search correct at the price of work. With a hyphen limit of nine and
four classes, up to forty ways may be kept at one break. Nothing has been timed. Revisit when
the breaker is built: measure the work on ordinary paragraphs and on hard ones, and see
whether a proved early stop, or a tighter rule for merging, can be added without changing any
answer. The try-everything checker and the second build are what would show a change of
answer.

## The search's limits are guesses

The owner ruled on December 19, 2026 that the search has three separate limits: on the pieces
in one paragraph, on the ways of reaching a break kept at once, and on the work done. Work is
one unit for each line judged, counting those rejected, each extra try, and each comparison
between two ways. The search stops at a fixed point in a fixed order, so the same paragraph
falls back at the same moment on every machine. His words: "yes, rule the three limits, but
tech debt it."

The starting numbers are provisional: work 2,000,000; pieces 100,000; ways kept 50,000; and
enough held back for one first-fit pass. None has been measured. They rest on arithmetic, and
the plan's earlier worst case was four times too low. A limit decides which paragraphs fall
back, so it changes lines and belongs to the rules number. Measure all three on real and on
deliberately hard paragraphs once the breaker is built, and settle the numbers before the
first rules number is frozen.

## Letters give nothing, and the firm limits are untried

The owner ruled on December 19, 2026 that the line breaking settings have two kinds of limit.
Firm ones
are never crossed in any state: how far spaces and letters may shrink, how far letters may be
stretched, and the line's edge. Soft ones are crossed only in the ruled states, when no legal
answer exists or the author asks "must": a space's stretch, and the loosest line the settings
allow. When one source of give reaches a firm limit, what is left is shared among the
sources that still have room, and the line is scored by what can be drawn. He also ruled that
in the first build letters give nothing, so only spaces stretch and shrink. His words: "yes,
rule both, but tech debt it."

The pieces keep a place for letter give, set to nought. The proposed limit on stretching
letters, two in a hundred, comes from one study of readers and has not been tried on a page
here. Without letter give, justified text in narrow columns shows wider gaps and more
paragraphs reach the state of no legal answer. Try letter give on real pages, in narrow
columns especially, before the first rules number is frozen, since switching it on changes
lines. Decide then its limit and whether tightening letters is firm at the same figure.

## The names an author is told are fixed before any state has been seen

The owner ruled on December 19, 2026 that the engine's answer carries the method used and, if
it fell back, the reason, each under a name fixed before any code uses it; that an overrun
line is placed and reported, not refused; and that `line_place` is the ruled name for rounding
a position along a line, to the nearest, taken once from the running total, with sharing by
weights rounding under it. His words: "yes, rule both, but tech debt it."

The names are for states that have only been described: the search found its answer; found
on the second try; first fit by choice; out of budget; no legal answer; a word broken by last
resort; an overrun; forced. Their spellings are the lead's to settle with the word keeper. A
published name is hard to change once it is in a saved proof. Revisit after the comparison of
the old breaker with the new: check that every state met has a name, that no name went
unused, and that an author understands each one. Settle them before the first rules number
is frozen. Today Placement refuses an overrun and the answer has no field for a method.

## The guide carries three of twenty-five owed amendments

The owner ruled on December 20, 2026 that three amendments go into the guide for the first
build step: five words in section 2 (shortfall, give, strain, badness, weight); two additions
to N3 (`line_badness`, and sharing a length by weights under `line_place`); and one sentence in
the build order, that Numbers is extended before the breaker is begun. His words: "yes, rule
the three, but tech debt it."

The other entries of `docs/briefs/GUIDE_AND_ROSTER_AMENDMENTS_DRAFT_2026-12-19.md` are owed
and not ruled. Until each is, the guide says things his rulings have outgrown: that the engine
chooses a line's frame; that a docket has one text; the retired typesetter's name in S3, S7
and S10; "round" and "pass" where he ruled lap and observation lap; and the roster's "one
build is then kept" for twin builds. Bring each group to him before the step that first leans
on it, as the draft's "When" lines say. Nothing may be built against a passage that a ruling
has outgrown.

One reading is the lead's own. The ruling of December 10, 2026 said a new rounding cause is
ruled with the part that first uses it and built then. The lead reads the two Numbers
operations as the first piece of the breaker's own work, so that ruling is kept. The owner
was told this reading when he ruled the three.

## The two line operations in Numbers are ruled before either is built

The owner ruled on December 20, 2026 the eight points the planner raised for the first build
step, as recommended. His words: "yes, rule the eight, commit and push, but tech debt it."

The operations are `line::badness` and `line::share_by_weights`. Badness takes the strain as
an exact ratio, so a give of nought never reaches Numbers. A strain below nought is scored by
its size. At the ceiling of 10,000 the true loss is handed back. The strain's top and bottom
may reach 2^37 steps, refused past that as `strain_range`. Sharing hands back each place with
its own loss. Weights that cannot share are refused as `no_weight` or `weight_range`. And the
running total governs: ten among three equal weights is 3, 4, 3, where the Numbers brief's
section 7, ruled on December 10, 2026, gave 4, 3, 3 by largest leftover fractions. That
earlier contract is withdrawn and the brief is owed the amendment, which is the task list's
task T2.

He also accepted that the pieces carry TeX's kinds of stretch from the first build, since
adding them later would reopen both builds of the search. That is built ahead of need.

Revisit when both builds of the two operations agree. Check that the names read well in the
breaker's code, that `strain_range` has never refused in practice, and that nothing in Numbers
or the seam still relies on the withdrawn 4, 3, 3. Revisit the kinds of stretch when the TeX
scheme is built: if it does not use them as built, take them out before the first rules
number is frozen. The plans are `docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md` and
`docs/plans/BREAKER_LAYERING_2026-12-20.md`.

## Section 3.9 of the Numbers brief carries workings the owner did not word

The owner said yes on December 20, 2026 to section 3.9 of `docs/briefs/NUMBERS_BRIEF.md`,
which holds the two line operations as statements Lin 1 to Lin 8. His words: "yes, commit and
push, but tech debt it." Both builders of the first build step work from it.

Most of 3.9 is what he had ruled. Eleven points in its closing list are workings of the
planner and the brief writer that he was shown and accepted without wording them: the limit
is on the ratio in lowest terms; `strain_range` is checked first; the bounds and the form of
the ceiling test; that badness never lands on an exact half; that the loss at the ceiling is
always below nought; that a total may be of either sign; that weights in one proportion give
the same places; that no place is refused; that a weight below nought is `weight_range` even
where the others are nought; and two worked rows added after a check. A checker confirmed
each by exact fractions, but nothing has been compiled or run.

Still his to do: the one-line sentences of the three new refusals are proposed wording, and
the guide has him word what an author reads. Revisit when both builds of the operations
agree: if either builder had to decide something 3.9 does not say, 3.9 was loose there, and
the point comes back to him. The exact types are written into 3.9 once the interface has
been compiled, which is task T5 of `docs/plans/NUMBERS_LINE_OPERATIONS_TASKS_2026-12-20.md`.

## Three meanings of "place", and words ruled into the guide in passing

The owner ruled on December 20, 2026 that a place where a line may stand is a **slot** in the
briefs, as the code's `Slot` already has it; that "size" stays in the meaning of badness and
is defined as a number without its sign; and that the guide's word list gains share, place
along a line, ceiling and size. "Line" and "range" are left as ordinary words, though the
word keeper found that six proposed names lean on them. His words: "yes, rule slot, size and
the four words, but tech debt it."

"Place" still has two meanings in Numbers: a decimal's places, and a place along a line. They
are told apart only by their setting. H10 says a name is a plain word from section 2, and
"line" and "range" are in ruled names without an entry there, so the rule is applied more
loosely than it reads. Revisit when the word keeper reads the kept build of the two
operations: if a reader of the code mistakes one "place" for the other, rename one; and
decide then whether H10 means every word of a name or only its terms of art.

## One build of the line operations is kept on a close call

The owner chose on December 20, 2026 to keep the Claude builder's build of `line::badness` and
`line::share_by_weights`, and to throw the other family's twin away once the kept build is
committed. His words: "yes, keep the Claude build, but tech debt it." He also ruled that no
special handling is added for a list of places that cannot be given memory, and that no case
pins the wording of the three new refusals' sentences until he has worded them.

The two builds gave the same answer or refusal on 608,534 seeded inputs and passed the same
cases, so the choice rests on how the code reads. A Claude reader preferred the Claude build
at about 60 per cent and called the two close. The reader knew which build was which, and is
of the builder's own family, so the preference is weak evidence. Four things are carried
across from the twin: accurate used-by lines in `rounding.rs`; bound comments written beside
the steps; constants kept local, with the limit written as two to the power 37; and the
used-by lines both builds left stale in other files.

Revisit at the review by the other model family (task T21): if it finds the kept build
harder to follow or less safe than the twin was, say so to the owner before the step closes.
The twin's worktree is kept until the kept build is committed.

Two smaller debts from the same step. The planner's task list named three existing test
files that needed lines where five did, and both builders worked round it the same way: a
task list for a part with tables of its public names should be checked against those tables
before the builders start. And the twin's checked-in hook points at the main checkout's guard
launcher, not its own worktree's, so the twin's guard runs from `main`'s copy: mend the hook's
path before the next twin build.

## The proofs of the line operations have three soft spots

The owner said on December 20, 2026 to put the record of the first build step on `main`
before the review: the comparison of the two builds, the list of planted faults and the
hand-off for the review. His words: "yes, commit and push, but tech debt it."

Three things in that record are weaker than they read.

- **Three sentences are unguarded.** The one-line sentences of `strain_range`, `no_weight` and
  `weight_range` are proposed wording. No case reads them, so three planted faults that
  changed them were caught by nothing. Pin them with a case once the owner has worded them.
- **The comparison of the two builds lives outside the repository.** Each build wrote its
  answers for 608,534 seeded inputs through a scratch program of the lead's, and the two files
  were compared. The case writer's scans check answers against its own reckoning and write no
  file. So the comparison cannot be run again from the repository. If a twin build is made
  again, the program that writes the answers belongs with the cases.
- **One gap was first reported closed when it was not.** A planted fault in the order of
  sharing's checks was caught only by the seeded scan. The lead described the missing case
  wrongly, and the first five rows added did not catch the fault. Four more did, and the lead
  planted the fault again to prove it. A row added for a planted fault should be shown to
  catch that fault before the list says so.

Revisit when the review by the other model family is in, and before the step is closed.
