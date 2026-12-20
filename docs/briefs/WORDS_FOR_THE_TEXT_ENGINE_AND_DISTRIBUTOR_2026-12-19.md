# Words for the text engine and the distributor: the word keeper's proposals

**Written 2026-12-19 by the word keeper, on the lead's order.** The order came from the owner's
word the same day: "yes, commit and push, and start all three". Everything here is a proposal.
`docs/WORDS.md` is not changed: the owner has not ruled these words. Nothing here edits a brief,
a plan or the guide. The lead and the brief writers do that, after the owner rules.

**What I read.** `docs/WORDS.md` (the Numbers pass only), `docs/AGENT_ROSTER.md`, guide section 2,
`TEXT_ENGINE_BRIEF.md` draft 7 (the first 1,467 lines in full; the rest by search for the words
in question), `DISTRIBUTOR_BRIEF.md` draft 5 (sections 0 to 4, 6, 8 and the words each search
found), `SCORING_SCHEMES_ON_PAPER_2026-12-19.md` (by search), and the review's table of words
(finding 25, lines 1016 to 1039). I checked the code by search in `crates/` and `desktop/src`.
I did not read the plans. I ran nothing. No gate has checked any line number below.

**Short names for files.** TEXT is `docs/briefs/TEXT_ENGINE_BRIEF.md`. DIST is
`docs/briefs/DISTRIBUTOR_BRIEF.md`. GUIDE is `docs/BUILD_GUIDE.md`. SCORING is
`docs/plans/SCORING_SCHEMES_ON_PAPER_2026-12-19.md`. REVIEW is
`docs/reviews/DISTRIBUTOR_TEXT_ENGINE_SECOND_OPINION_2026-12-19.md`. WORDS is `docs/WORDS.md`.
A line number follows a colon: `TEXT:412`. Code paths are under `crates/`.

**Already ruled, recorded, not reopened.** The owner, 2026-12-19: "story, keep it as the code has
it". A story is one piece of text with its own chain of frames inside a docket. A docket can
hold several stories. (`crates/document/src/publication.rs:71`, `Story`; `crates/door/src/story.rs:63`.)

**Count.** 38 clashes in part 1. Three further words need a definition and no ruling (listed
after the table).

---

## 1. Words with two or more meanings

"Fixed by" says where a meaning is already written down: guide section 2 ("s2"), or WORDS.
"None" means no written meaning decides between them.

| # | Word | Meanings, each with one example | Fixed by |
|---|---|---|---|
| 1 | band, opening | (a) A strip of the frame at one line's height: "the band above the baseline" (DIST:669; DIST:243). (b) A free interval inside that strip: DIST:298 "when a band has more than one opening". (c) Code: `Band` is a usable interval in a supplied strip (`text-seam/src/lib.rs:48`; `shapes/src/interval.rs:22`; `studio/.../regions/geometry.rs:53`), so code's band is the brief's opening. (d) `Opening` is the side the first page falls on (`document/src/pagination.rs:46`); a private `Opening` in `door/src/group.rs:75`. | None |
| 2 | style | (a) A named set of formats that text points to (GUIDE:109; `document/src/model.rs:128`, `BaseStyle`). (b) "Breaking style": a table of 31 named fields (TEXT:958). (c) A page-number format: `NumberStyle` (`document/src/pagination.rs:21`). (d) REVIEW:1030: also a copied preset. | s2 for (a) only |
| 3 | mark | (a) What stands for a loss too fine to state (GUIDE:54; `numbers/src/rounding.rs:86`). (b) A format applied to a run: "format mark" (GUIDE:110). (c) An editor's note on a figure: "a mark or comment" (GUIDE:101). (d) "The mark" ruled 2026-12-19: a document marked as needing page numbers, footnotes or neither (TEXT:156). (e) A hanging punctuation mark (TEXT:696). (f) A point on a scale: "a mark on the scale" (TEXT:475). (g) A decorative repeat (`studio/.../border/repeat.rs:29`, `Mark`; another `Mark` enum in `regions/build_outline.rs:11`). (h) The verb: "marked as provisional" (TEXT:1567). | s2 for (a) |
| 4 | settled, settle | (a) Worked out exactly, as against a quick answer (GUIDE:155). (b) A layout that does not change between two passes: "ends when it has settled" (TEXT:152). (c) "Settled by definition" for a document that needs neither page numbers nor footnotes (TEXT:157). (d) Decided: tech-debt titles "settled without having been tried" (TEXT:193 to 195; DIST:212, 218, 220; `docs/TECH_DEBT.md:275, 289, 302`). (e) A provisional layout "settles" to the true best breaks at a pause (TEXT:1289). (f) Ties "settled" (TEXT:933). | s2 for (a) |
| 5 | place | (a) A position on a grid: "a point's exact place" (WORDS:434; guide s2). (b) One decimal place (WORDS:434). (c) One slot where a line may stand (DIST:838). (d) Where a piece stands along a line: cause `LinePlace`, "placing a glyph or a caret on the line grid" (`numbers/src/rounding.rs:43`; TEXT:364). (e) A place in the text, which draft 7 already renamed "position" (TEXT:47). (f) A page's position in a list: `PagePlace` (`document/src/change.rs:89`). | WORDS proposes "position" for (a) |
| 6 | run | (a) A stretch of text with one format: "a run of text" (GUIDE:110; TEXT:1233 "each run's font"). (b) What a line holds: `Run` of stops (`text-seam/src/flow.rs:83`). (c) A positive interval: `Run` (`shapes/src/strip.rs:54`). (d) What the distributor plan calls an opening (DIST:1177). (e) "A run of pages" (GUIDE:86). (f) Other `Run`, `LinkedRun`, `EdgeRun` types (`cli/src/lib.rs:30`; `studio/src/pagination/allocation/linked.rs:11`). (g) The verb: "the round runs" (TEXT:386). | None |
| 7 | stretch | (a) The give of glue: "how far it may stretch" (TEXT:415). (b) A list of places for one leading, going down a frame (DIST:839). (c) A picture resize option, `Resize::Stretch` (`studio/.../picture_trial/geometry.rs:53`). (d) A span of damaged bytes: "a damaged stretch" (`record/tests/cases/open_scan.rs:355`). | None |
| 8 | box | (a) The smallest upright rectangle round an object: "outer box" (GUIDE:78). (b) A frame: "a box on a page" (GUIDE:93). (c) A piece that cannot be split: a word or part of one (TEXT:412). (d) A title tied to a frame "is its own box" (TEXT:425; DIST:551). (e) A rectangle in the window's drawing: `Box2` (`window/src/raster.rs:15`). | s2 for (a) |
| 9 | measure | (a) The ratio of steps to one of something typed (GUIDE:65; the `measure` module of Numbers). (b) A paragraph's length at a size, an estimate: "the measure belongs here" (TEXT:310; TEXT:1542 to 1544). (c) The verb, plain English. (d) "Measurer": the part that makes pieces (TEXT:271). | s2 for (a) |
| 10 | placer | (a) "The last step inside the text engine. It sets every drawn shape in whole units" (GUIDE:154). (b) The distributor's landing of lines (REVIEW:1025). TEXT:1326 says "the placer leaves the row: placing is the distributor's". | s2 for (a) |
| 11 | placement | (a) One appearance of a source on a page (GUIDE:104). (b) The act of landing text (REVIEW:1026). (c) The part "Placement work" and the crate `placement` (GUIDE:147). (d) A point with rounding evidence: `Placement` (`shapes/src/transform.rs:71`). (e) A text hit: `Placement` (`door/src/story/selection.rs:29`). (f) Measured first occurrences: `Placements` (`studio/src/pagination/destinations.rs:10`). | s2 for (a) |
| 12 | direction | (a) Nearest, down or up (GUIDE:49; `numbers/src/rounding.rs:19`). (b) Reading direction: `Direction::LeftToRight` (`text-seam/src/lib.rs:38`; DIST:845). (c) Order of replay: `Direction` (`document/src/replay.rs:12`). | s2 for (a) |
| 13 | step | (a) One step of whatever a whole number counts (GUIDE:55; TEXT:437 "a step is one guide unit"). (b) The window's old sub-step of 1/10,240 of a count (TEXT:442). (c) TeX's own whole-number step: "a step is one scaled point" (TEXT:893; SCORING). (d) The letters' increment: field 6 "Letters, the step" (TEXT:979). (e) A build step: "the guide's step 11" (TEXT:1358). (f) One calculation in Numbers' code (WORDS:571). | s2 for (a) |
| 14 | note | (a) A mark or comment an editor adds on a figure (GUIDE:101). (b) The layout comparison information kept beside a document: "no note, or no rules number" (TEXT:1386); "a note inside a block" (TEXT:1434). | s2 for (a) |
| 15 | piece | (a) One of four kinds a paragraph is made of: box, glue, break point, tab (TEXT:242). (b) "Working piece": a smaller part a long docket is split into (DIST:1191; GUIDE:118, "synthetic docket"). (c) "One piece of text", in the story ruling (DIST:1173). (d) "A piece of" a word (TEXT:412). | None |
| 16 | pass | (a) One whole layout inside the round (`studio/src/pagination.rs:92`, `Pass`; TEXT:105). (b) TeX's word for a try (SCORING:41). (c) The verb: "a band too narrow is passed over" (DIST:55); "a check passes". | None |
| 17 | round | (a) The round of five passes (DIST:155; TEXT:150). (b) The verb "round", for Numbers: "halves round away from zero" (DIST:153). (c) "Rounds round it": a preposition (DIST:75). | WORDS: "rounding" only |
| 18 | try, retry | (a) One run of the search over a paragraph, with a threshold (TEXT:733 to 765; SCORING:41). (b) "A number to try" and "an extra try" for a line more or fewer (TEXT:762). (c) A keep-rule retry: a repeat of a landing with places taken away (DIST:378). (d) "Trial run": the door's question of what a change would do (GUIDE:144); the Studio "picture trial" code. | s2 for the trial run only |
| 19 | reach | (a) A line's rise above its baseline and fall below it (DIST:678). (b) `Reach`, the extent of a proposed gap change (`text-seam/src/breaks.rs:29`). (c) The verb: "when the letters reach it" (TEXT:493). | None |
| 20 | ink | (a) The marks actually drawn on a line (DIST:694; `text-seam/src/spacing.rs:74`, `Ink`: a vertical extent). (b) Character attributes: `Ink` with a typeface index (`document/src/story.rs:100`). | None |
| 21 | clearance | (a) Space kept between a picture and text (DIST:670). (b) A source of geometry for one layout: trait `Clearance` (`text-seam/src/flow.rs:223`). (c) The gap between the nearest two filled cells (`studio/.../regions/measure.rs:142`). | None |
| 22 | candidate | (a) One way, found so far, of reaching a break point (TEXT:519). (b) A containing frame and its nearest stop: `Candidate` (`placement/src/placed.rs:160`). (c) The proposed state a pagination pass measures (`studio/src/pagination.rs:88`). | None |
| 23 | chain | (a) The frames one story is linked through (DIST:1174). (b) A chain of levels: `Chain::place` (`shapes/src/transform.rs:69`). (c) Seals chained to the record before (GUIDE:128; TEXT:1446). (d) A keep chain of headings (TEXT:1298). | s2 for (c) |
| 24 | finding | (a) A report the program shows about a paragraph (TEXT:393; `document/src/replay.rs:6`, `Finding`; DIST:1171). (b) A reviewer's written claim (roster section 3, "Finding checker"; TEXT:5). | None |
| 25 | seal, sealed | (a) A fingerprint of a record, chained to the one before (GUIDE:128). (b) A block that carries a seal: "a sealed block" (TEXT:1405). (c) Frozen: "the sealed part" (GUIDE:150); "rules number 1 is sealed" (TEXT:335); "a sealed copy" (TEXT:1328). | s2 for (a) |
| 26 | shaping, shape | (a) Choosing glyphs and their positions from a font: "outside shaping code" (TEXT:1312). (b) The geometry part: "shape work" (GUIDE:145). (c) A frame that is not a plain rectangle: "shaped frames" (TEXT:320); "frame shapes" (GUIDE:150). | s2 for (b) |
| 27 | hanging | (a) Punctuation drawn past the edge of a line: decision 26 (TEXT:822). (b) A letter that hangs below its baseline (DIST:669). | None |
| 28 | stop | (a) A place the caret may stand: `Stop`, "stops" (`text-seam/src/flow.rs:84`; TEXT:681). (b) A tab stop (TEXT:370). (c) Why a search or answer ended: "why I stopped" (DIST:614); "stops the search" (TEXT:690). (d) "A true stop" for the greatest width (TEXT:977, field 4). | None |
| 29 | hold | (a) The setting for when frames run out: "hold by default" (DIST:341). (b) "A frame holds N lines"; "the document holds" (plain English, throughout). (c) Keeping a dimension fixed: "holding a dimension" (`studio/.../picture_trial/dimensions.rs:3`). | None |
| 30 | grow | (a) The setting that adds frames to a story's chain (DIST:341; DIST:544). (b) An obstacle made larger by its clearance: "its grown top" (DIST:672). | None |
| 31 | story, docket, linked text | (a) Story: one text with its own chain, ruled; the guide has no entry. (b) Docket: "a run of pages together with the text that flows through them" (GUIDE:86). (c) Linked text: "the text a docket owns. It flows through that docket's frames in order" (GUIDE:107). | s2 for (b), (c), which read as one text per docket |
| 32 | preset, profile | (a) A named set of breaking fields (TEXT:1024). (b) A paper-size preset (`studio/src/code/paper.rs:34`; `parse.rs:253`). (c) Profile: a whole other program's way of setting, an aim (TEXT:951). (d) "Profile traces", a timing record (`shapes/src/strict_bits.rs:150`). | None |
| 33 | point | (a) 1/72 inch, 50,800 units (GUIDE:38). (b) A position (WORDS:453). (c) The decimal point. (d) "Break point" (TEXT:417). (e) TeX's "scaled point", a tiny step, and TeX's own point (about 1/72.27 inch) (TEXT:893). | s2 for (a) |
| 34 | count | WORDS has five. New: (a) The window's plain whole-number length, where "one window count is exactly one point" (TEXT:20; TEXT:446). (b) A count of lines (TEXT:1154). (c) A count of work (TEXT:1161). (d) A count of hyphens in a row (TEXT:528). | WORDS:148 (five) |
| 35 | forced | (a) A forced break, always taken, at a paragraph's end (TEXT:418; TEXT:683). (b) A forced start of a frame or page: "forced starts" (TEXT:1258). (c) A forcing try, strength "must" for a line count (TEXT:755 to 765). | None |
| 36 | tolerance, threshold | (a) The largest strain a try allows, an exact fraction (TEXT:496; field 22, TEXT:995). (b) TeX's `tolerance`, a limit on badness, one of its thresholds (SCORING:58 to 59). The scoring paper says "threshold"; the brief says "tolerance". | None |
| 37 | search | (a) The fixed layer of the breaker (TEXT:849). (b) An author's "way of searching": first fit, whole paragraph, balanced (TEXT:247; `document/src/story.rs`, `Composition`). (c) Placement work's search for a size that fits (TEXT:1543). (d) The bounded search down a frame for a band (DIST:57). | None |
| 38 | position | (a) A place in the text (TEXT:47). (b) A place on a grid or a page: WORDS proposes "position" for Numbers' "place" and "point" (WORDS:434, 453). (c) Where a caret may stand (TEXT:681). | None |

**Words with two faces that are not clashes, only undefined.** *Title* has two kinds, tied to a
story or to a frame (DIST:551; TEXT:425); both briefs keep the two names apart already. *Pitch* is
only the leading again (DIST:651); one word is enough. *Frame* has one meaning with three types
(`document/src/publication.rs:99`, `placement/src/lib.rs:18`, a private one in Studio).

---

## 2. One proposed resolution for each clash

Order of preference: the word the code already uses, then the guide's, then the briefs'. "Width"
says how far the rename reaches. A "handful" is under about 12 lines. "Code" goes to the builder;
I do not change it. Guide changes go to the lead.

| # | Word | Which meaning keeps the word, and what the others are called | Where renamed | Width |
|---|---|---|---|---|
| 1 | band, opening | **Follow the code.** Strip: the slice of a frame at one line's height (today DIST's "band"). Band: a free interval inside a strip (today DIST's "opening"). Document's `Opening` stays: it is the side the first page falls on, and DIST no longer uses the word. | DIST: every "band" becomes "strip", then every "opening" becomes "band" (do the first before the second). TEXT:996, 997, 1051 ("beside a picture", "Least width of an opening"). Code: nothing | DIST about 40 lines; TEXT a handful. A swap is easy to botch: do it in two passes and read the result |
| 2 | style | **Style** keeps the guide's: a named set of formats. "Breaking style" becomes **breaking settings**. A named, shared copy is a **preset** (already so). `NumberStyle` becomes `NumberFormat` | TEXT sections 2, 4, 5, 5a, 6, 8 (about 90 lines, a search and replace); both plans; `document/src/pagination.rs:21` and its users | Briefs wide, mechanical; code one crate plus users |
| 3 | mark | **Mark** keeps Numbers' meaning (`Mark`). "Format mark" stays, always two words. (d) "The mark" becomes **the declared need**: page numbers, footnotes or neither. (e) "Hanging marks" becomes **hanging punctuation**. (f) "A mark on the scale" is cut: say "a strain of one means the spaces stretch by the whole of their stated give". (g) Studio `Mark` becomes `Ornament`, the other `Mark` stays private. The verb "marked" is plain English and stays | TEXT:5, 156, 475, 696, 1567; DIST:81, 160 to 162; GUIDE:101 "a mark or comment" becomes "a comment or drawing". `studio/.../border/repeat.rs:29` | Handful in briefs; code one file and its users |
| 4 | settled | **Settled** keeps the guide's: worked out exactly and stable. (c) a document that needs neither is **laid out once**, and treated as settled. (d) the tech-debt titles say **ruled** not "settled": "Indents beside a picture are ruled without having been tried". (e) a provisional layout is **replaced** by the true answer. (f) ties are **broken** | TEXT:157, 193 to 195, 933, 1289; DIST:212, 218, 220, 357; `docs/TECH_DEBT.md:275, 289, 302` | Handful of lines, plus three titles |
| 5 | place | **Place** keeps meaning (c): one slot where a line may stand. Numbers' (a) becomes **position** (already in WORDS). Decimal (b) stays "decimal place" in two words. (d) `LinePlace` stays as a cause name: ruled, in Numbers, and it reads "position along the line". (e) is "position" (done). (f) `PagePlace` is a page's slot in the list: leave | WORDS entries `place`, `point`; GUIDE s2 Numbers block | Word list and guide; code none |
| 6 | run | **Run** keeps (a): a stretch of text with one format. The seam's `Run` becomes `LineSource` (it records where a line's text came from). Shapes' `Run` becomes `Interval` (its own comment says so). "A run of pages" becomes "a series of pages". The distributor plan's use for an opening is dropped. Studio `LinkedRun` and `EdgeRun`: the builder reads and decides | `text-seam/src/flow.rs:83`; `shapes/src/strip.rs:54`; GUIDE:86 | Code in two crates plus users; guide one line |
| 7 | stretch | **Stretch** keeps (a): glue's give, as TeX and the briefs say. A list of places becomes a **place list** (not "run"). The picture option `Stretch` keeps its name: it is the author's choice and is defined in its own tool. The Record comment says "damaged span" | DIST:304, 306, 431, 839 and each "kept stretch" (about 10 lines); `record/tests/cases/open_scan.rs:355` | Handful; one comment |
| 8 | box | **Box** keeps (c): an unsplittable piece, a word or a part of one. "Outer box" stays two words. A frame is a frame, not "a box". A title tied to a frame "stands apart from the story's text". `Box2` becomes `Rect` | GUIDE:93; TEXT:425; DIST:551; `window/src/raster.rs:15` | Handful; one private type |
| 9 | measure | **Measure** keeps the guide's (a). The paragraph's length at a size becomes the **length estimate**. "Measurer" stays as the part's name, and is defined in the list below | TEXT:310, 1542 to 1556 (about 8 lines); DIST only where it says "measure" | Handful |
| 10 | placer | **Retire the word.** What the guide gave it is the breaker's **setting of a line** (TEXT:363) plus the distributor's **landing** | GUIDE:154 (lead); TEXT:1316, 1326, 1716 | Handful; no code uses it |
| 11 | placement | **Placement** keeps (a), the guide's, and the part's and crate's name "Placement work". The act of landing text is **landing**. Shapes' `Placement` becomes `PlacedPoint`. The door's `Placement` becomes `TextHit` | DIST, TEXT where "placement" means landing; `shapes/src/transform.rs:71`; `door/src/story/selection.rs:29` | Briefs a handful; code two crates plus users |
| 12 | direction | **Direction** keeps rounding. Reading direction is **text direction**: `Direction` in the seam becomes `TextDirection`. Replay's becomes `ReplayOrder` | `text-seam/src/lib.rs:38`; `document/src/replay.rs:12` and users; DIST:845 already says "direction of the text" | Code in two crates plus users |
| 13 | step | **Step** keeps the guide's, which already covers (a) to (c) and (f). Qualify the others: "build step" always with "build"; letters' step becomes **letter increment** | TEXT:979, 1358 and "step L1" | Handful |
| 14 | note | **Note** keeps the guide's. The layout comparison information is the **proof**, as the briefs mostly say already. "A stale note" becomes "a stale proof" | TEXT:1386, 1405, 1434, 1461 | Handful |
| 15 | piece | **Piece** keeps TEXT's: one of the four kinds. A working piece is the guide's **synthetic docket**. "One piece of text" in the story ruling becomes "one text" (TEXT:1719 already says so) | DIST:546, 1173, 1191 | Handful |
| 16 | pass | **Pass** keeps (a): one whole layout inside the round. TeX's pass is a **try**. The verb is plain English, but "passed over" becomes "skipped" | DIST:55; SCORING:41 already explains | Two lines |
| 17 | round | **Round** keeps the owner's ruled "round of five passes", used only in that phrase. Numbers' act is always "rounding", or the verb "to round" with a number as object | DIST:153 to 155 (the two sit in one paragraph) | No rename; one rule in the list |
| 18 | try, retry | **Try** keeps (a). "An extra try" for a line more or fewer is a try, and stays. A keep-rule retry becomes a **keep-rule redo**. The trial run stays the guide's two words | DIST:378, 382, 443 and each "retry" (about 6 lines); TEXT:1207 | Handful |
| 19 | reach | **Reach** keeps the distributor's (a), ruled. The seam's `Reach` becomes `Scope`. The verb "reach" is plain English; avoid it near a noun use ("when the letters reach it" becomes "when the letters hit it") | `text-seam/src/breaks.rs:29` and users; TEXT:493 | Code one crate; handful |
| 20 | ink | **Ink** keeps the marks actually drawn (a): the seam's `Ink` already agrees. Document's `Ink` becomes `CharFormat` | `document/src/story.rs:100` and every user in door, studio and the window | Code several crates (to be counted by the builder) |
| 21 | clearance | **Clearance** keeps the distance kept between things (a, c). The seam's trait `Clearance` becomes `RoomSource` | `text-seam/src/flow.rs:223` and users in placement and the window | Code, one trait, a few crates |
| 22 | candidate | **Candidate** keeps TEXT's. Placement's `Candidate` becomes `Hit`. Studio's "candidate" state becomes **proposal** | `placement/src/placed.rs:160`; `studio/src/pagination.rs:88` comment | Code one type; one comment |
| 23 | chain | **Chain** keeps (a) frames of a story; (c) "chain of seals" stays as a phrase of the guide. Shapes' `Chain` becomes `LevelPath`. A "keep chain" becomes **keep group** | `shapes/src/transform.rs:69`; TEXT:1298; DIST where it says "keep chain" | Code one crate; handful |
| 24 | finding | **Finding** keeps the program's report. A reviewer's claim is a **claim**, or "a reviewer's finding" in full | roster section 3 wording only if the owner agrees; the briefs already use (a) | None in the briefs |
| 25 | seal | **Seal** keeps the fingerprint. "Sealed part" becomes **frozen part**; "rules number 1 is sealed" becomes "frozen"; "a sealed copy" becomes "a frozen copy". "A sealed block" stays (it carries a seal) | GUIDE:150; TEXT:8, 335, 1328 | Handful |
| 26 | shaping, shape | **Shaping** keeps (a): fonts to glyphs. "Shape work" stays the guide's part. A non-rectangular frame is an **odd-shaped frame** | TEXT:320, 546; GUIDE:150 "frame shapes" becomes "frames and their outlines" | Handful |
| 27 | hanging | **Hanging** keeps punctuation past the edge. A letter below the baseline **descends** | DIST:669 and nearby | Two lines |
| 28 | stop | **Caret stop** for the seam's `Stop`. **Tab stop** always two words. "A true stop" becomes "a hard limit on greatest width". "Why I stopped" becomes **why it ended** | TEXT:690, 977; DIST:614 | Handful |
| 29 | hold | **Hold** keeps the setting of DIST:341. The plain verb is fine in running prose. Studio's "holding a dimension" becomes "keeping a dimension" | `studio/.../picture_trial/dimensions.rs:3`; DIST:341 | One comment |
| 30 | grow | **Grow** keeps the setting that adds frames. An obstacle made larger is **enlarged by its clearance** | DIST:672 and where "grown" appears | Handful |
| 31 | story, docket, linked text | **Story** is ruled. Add **story** to guide s2. Change **Docket** to "a run of pages with the stories that flow through them" and **Linked text** to "the text of one story: it flows through that story's frames in order". The guide's Distributor and "run of pages" follow | GUIDE:86, 107, 108 (lead) | Three guide lines; WORDS entry |
| 32 | preset, profile | **Preset** keeps the breaking presets. Studio's paper-size preset becomes **paper size**. **Profile** keeps TEXT's aim, defined as "a scheme and its presets that copy another program". The shapes comment says "trace" | `studio/src/code/paper.rs:34`, `parse.rs:253` (comments, names); `shapes/src/strict_bits.rs:150` | Code two or three comments |
| 33 | point | **Point** keeps 1/72 inch. A position is a **position**. "Break point" is always two words. TeX's points are **TeX point**, **scaled point** | TEXT:893; WORDS entry | Handful |
| 34 | count | Add the new meanings to the entry. Rename (a) in prose to **window count** (the ruled phrase, kept). Keep (b), (c), (d) as "a count of ..." with the thing named | TEXT:20, 446, 1154, 1161 | None; one WORDS entry |
| 35 | forced | Always a compound: **forced break**, **forced start**, **forcing try** (not "forced try") | TEXT:755 to 765 | Handful |
| 36 | tolerance | Use **threshold** for the generic idea (as SCORING does) and the unit the scheme states. **Tolerance** stays only for TeX's and for field 22 in its own words: "first-try threshold (Exact: a strain)" | TEXT:257, 496, 905, 995 | Handful |
| 37 | search | **The search** keeps the fixed layer. The author's choice is **way of searching** (kept). Placement's is **size fitting**. The one down a frame is a **scan down the frame** | TEXT:1543; DIST:57 | Handful |
| 38 | position | **Position** always names what it is in: "position in the text", "position on a grid", "caret stop". Not a rename | TEXT, WORDS | None |

---

## 3. Words the briefs use that the word list does not define

WORDS has no entry for these, nor for most of its own undefined words. Each sentence is a
proposal. A word marked * is new to the briefs' vocabulary and goes to guide s2 if the owner
agrees. "Used" gives one line where it is leaned on.

- **baseline** (TEXT:1, DIST:654): the line a row of letters stands on.
- **leading** (DIST:651): the distance from one baseline to the next. "Pitch" is dropped.
- **rise*** (DIST:678): how far a font's stated height reaches above the baseline.
- **fall*** (DIST:678): how far a font's stated depth reaches below the baseline. In prose, "fall
  short" and "fall back" avoid the word: say "come up short" and "use the fallback".
- **reach*** (DIST:678): a line's rise above its baseline and fall below it, taken from the font
  and not from the letters.
- **ink*** (DIST:694): the marks actually drawn on a line, as against its reach.
- **glyph** (TEXT:287): the shape a font draws for one character or joined group.
- **joined group*** (TEXT:264): letters that must stay together on one line, as a ligature does.
- **caret stop** (TEXT:681): a position where the text cursor may stand.
- **shaping** (TEXT:1312): choosing glyphs and where each stands from text and a font.
- **tracking** (TEXT:1234): a steady extra space the author sets between every pair of letters.
- **indent** (DIST:645): room taken off the start of a paragraph's first line.
- **hanging** (TEXT:822): punctuation or a letter drawn partly past a line's edge.
- **tolerance** (TEXT:496): the loosest strain a try allows. See **threshold** below.
- **threshold*** (SCORING:58): the limit a line must meet to be set on one try, in the scheme's
  own unit.
- **class** (TEXT:527): which of four kinds a line is by its strain: tight, normal, loose or
  very loose.
- **candidate** (TEXT:519): one way found so far of reaching a break point.
- **last-resort break** (TEXT:507): a break inside a word that the measurer did not offer, used
  only when nothing else fits.
- **shortfall** (TEXT:467): the line's width less its usual width.
- **give** (TEXT:468): how far a line can stretch or shrink by the glue and letters in it.
- **strain** (TEXT:468): the shortfall divided by the give, as an exact ratio.
- **badness** (TEXT:606): one hundred times the cube of the strain, to the nearest hundredth,
  never above 10,000.
- **overrun** (TEXT:507): a line that one letter or joined group is too wide for.
- **hold** (DIST:341): the setting that leaves text unplaced when frames run out.
- **grow** (DIST:341): the setting that adds frames to a story's chain when text does not fit.
- **spill** (DIST:341): lines running on below the last frame; waiting, not ruled.
- **clearance** (DIST:670): space kept between a picture and the text beside it.
- **survey*** (DIST:833): a frame with its obstacles made ready, once: the free intervals at any
  height and the edges of blocked regions, before any author rule.
- **grade*** (DIST:843): a frame's survey and the place lists read from it so far.
- **working piece**: not a word of its own; use "synthetic docket" (GUIDE:118).
- **rules number*** (TEXT:284): the one number saved in the project that says which version of
  Verity's text-setting rules laid the document out. Not a guide rule number such as N3.
- **scheme*** (TEXT:848): a swappable part that answers a fixed list of questions for the search.
- **preset*** (TEXT:1024): a named set of breaking settings an author can change, belonging to
  one scheme.
- **search*** (TEXT:849): the fixed part of line breaking: it walks the break points, keeps
  candidates apart and counts work.
- **pass*** (`studio/src/pagination.rs:92`): one whole layout made inside a round.
- **round*** (DIST:155): up to five passes, ending when settled, before a repeat, or after five.
- **retry*** (DIST:378): see keep-rule redo; defined as "a repeat of a landing with places
  taken away at a frame's foot".
- **try*** (TEXT:733): one run of the search over a paragraph, with its own threshold.
- **provisional layout*** (TEXT:1280): an answer shown while the author types; never saved.
- **settled** (GUIDE:155): worked out exactly and stable. A document needing neither page
  numbers nor footnotes is laid out once and treated as settled.
- **forced*** (TEXT:418): taken always, whatever it costs: a forced break, or a forced start.
- **story** (ruled): one piece of text with its own chain of frames inside a docket.
- **docket**: see item 31 of part 2.
- **title*** (DIST:551): text tied to a story, which is part of its text, or tied to a frame,
  which stands apart from it.
- **box*** (TEXT:412): an unsplittable piece of a paragraph, a word or part of one.
- **glue*** (TEXT:414): a space with three numbers: usual width, stretch, shrink.
- **break point*** (TEXT:417): a position where a line may end, with a cost.
- **tab*** (TEXT:434): a piece whose width depends on where it falls on the line.
- **stage*** (TEXT:555): a width in the list of widths that differs from the next.
- **place list*** (DIST:839): a list of places read off a survey for one leading, from one top
  to the frame's bottom.
- **fallback*** (TEXT:1124): the stated first-fit finish used when the search cannot answer.
- **hard limit, soft limit*** (TEXT:485): a hard limit is never passed; a soft one marks a
  point on the scale of cost and may be passed at a rising cost.
- **charge*** (TEXT:500): a number added to a line's cost: for a hyphen, for unlike neighbours.
  TeX calls it a penalty.
- **measurer*** (TEXT:271): the part that reads fonts and makes pieces. **Breaker***: the part
  that chooses breaks from pieces. **Landing***: the distributor's placing of lines in frames.
- **kept answer*** (TEXT:1226): a worked-out result reused only when every input is the same.
- **unverified*** (TEXT:1448): the author is told no proof backs this layout; never "a fault".

---

## 4. Questions for the owner, most disruptive first

1. **In the distributor brief, may "band" become "strip" and "opening" become "band", so the
   words match the code?** Recommended: yes. The code's `Band` is what the brief calls an
   opening. About 40 lines of the brief change, in two passes.
   **Answered 2026-12-20: yes.** The owner: "The rest look good." Done in the briefs and the
   consolidated plan: every old "band" became **strip**, then every old "opening" became
   **band**. Document's `Opening` (the side the first page falls on) is untouched.
2. **May "breaking style" become "breaking settings", leaving "style" for the guide's named
   formats?** Recommended: yes. It is about 90 lines of the text brief and the plans, by search
   and replace, and the guide's own meaning of "style" stays.
   **Answered 2026-12-20: yes, with a longer name.** The owner: "LineBreaking, round or
   rounding may want to be Lap or ObservationLap or something. The rest look good." So the
   words are **line breaking settings**, with **line breaking preset** where the preset is
   said in full; in code it is `LineBreaking`. Done in the briefs and the plans.
3. **May the owner's "the mark" (page numbers, footnotes or neither) be called "the declared
   need"?** Recommended: yes. "Mark" already has seven other meanings, one of them Numbers'.
   **Answered 2026-12-20: yes, under another name.** It is the document's **settling need**,
   with the three values page numbers, footnotes and neither. Something shown to the author
   about a paragraph or a layout is a **flag**. Numbers' `Mark` is unchanged.
4. **May the three tech-debt titles and the briefs say "ruled without having been tried" rather
   than "settled"?** Recommended: yes. "Settled" is the guide's word for a finished answer.
   **Answered 2026-12-20: yes.** Four titles in `docs/TECH_DEBT.md` now say "ruled", and every
   citation of them in the briefs and the plan matches.
5. **May the builder rename the code types that collide with the briefs' words** (Document's
   `Ink`; the seam's `Run`, `Reach`, `Clearance`, `Direction`; shapes' `Run` and `Placement`)?
   Recommended: yes, in one pass when the distributor leaves the seam crate, since the move
   renames types anyway.
   **Answered 2026-12-20: yes** ("The rest look good"). Not done here: the code is the
   builder's, and no word list entry may claim a rename that has not been made.
6. **May the guide retire "placer", and change "docket" and "linked text" to say a docket holds
   several stories?** Recommended: yes. The old words describe the retired design and the
   one-text docket that the ruling of 2026-12-19 replaced.
   **Answered 2026-12-20: yes.** Owed to the guide: see the amendments draft.
7. **May "sealed part" and "rules number 1 is sealed" become "frozen"?** Recommended: yes.
   "Seal" is the record's fingerprint, and "sealed block" keeps that meaning.
   **Answered 2026-12-20: yes.** A rules number is **frozen**. "Sealed block" and "seal" keep
   Record's meaning. The guide's "sealed part" is owed to the guide.
8. **Keep "round" (of five passes) and "rounding" (Numbers) as two words that are never used
   for each other?** Recommended: yes. They are the owner's own words, and the rule costs
   nothing to keep.
   **Answered 2026-12-20: changed.** The owner asked for a different word. A **lap** is one
   whole layout of the project; **observation laps** are the extra ones, run only to see
   whether anything moved, for a document with a settling need. "Round" and "pass" are dropped
   from that meaning; "up to five laps". The breaker's own attempts stay **tries**.
   **Rounding** stays Numbers'. His 2026-12-10 words "a round of five passes" are kept exact
   where quoted.
9. **Keep "rules number" for the saved version of the text-setting rules?** Recommended: yes,
   and always say "rules number", never "rule", so it is not mistaken for a guide rule like N3.
   **Answered 2026-12-20: yes.** Always in full.

---

## 5. Not done

When I wrote this I did not change `docs/WORDS.md`, since the owner had not ruled. He has now
(2026-12-20, answers above), and the ruled words are in WORDS, each with one meaning. Nothing
is built for the words of the two briefs, so their used-by lines say so. Parts 1 to 3 above are
kept as written: they are the record of what was proposed, and where an answer differs from a
proposal the answer in part 4 governs.
Ten of the 38 clashes (1, 6, 11, 12, 19, 20, 21, 22, 23, 28) name code types. The builder's
change to them is owed only after the owner rules. No check has run on any line number here.
