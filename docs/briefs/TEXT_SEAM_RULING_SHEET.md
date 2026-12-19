# The text seam: the ruling sheet

**Draft, written 2026-12-19 by the brief writer; checked against the code the same day. A
checklist only; the brief governs. Every row is checked but one: decision 2 could not be
determined from the code (see its row).**

The owner asked for this sheet on 2026-12-19 ("yes, start on the checked rules and the three
ruling sheets"). `TEXT_SEAM_BRIEF.md` (draft 2, 2026-12-10) is still proposed, yet
`crates/text-seam` and `crates/stand-in` have been built, so choices nobody ruled on are in
code. This sheet puts the brief's 24 items, and 20 choices found in the code, on one page, so he
can rule in a line such as "Yes to all but 9 and E". The reasons and the costs are in the brief's
section 1, under the same numbers. Of the guide's rules for the seam, only the opening lines of
section 11 are ruled, and S7 in outline; S1 to S6 and S8 to S10 are proposed.

## In three lines

- **The brief:** 24 numbered items (27 rows with 4c, 6a and 15c; 24 is a pointer and is not
  counted). Eight cross-brief questions ruled on 2026-12-10 land in it. Three wait on open
  rulings 6 and 8, and section 10 of the guide has since overtaken 18, 20 and 21 (Typst).
- **Counted over all 46 rows (26 decisions, 20 lettered):** (1) built as the brief proposes, 5
  (19, D, N, O, P); (2) built differently, 22; (3) in code with no decision in the brief, 5 (A,
  L, M, Q, R); (4) not built, 10; (5) conflicts with a rule already ruled, 3 (B, C, S).
- **Not counted:** decision 2, which could not be determined. No second build of the seam
  exists (W1), so no difference between two builds has been looked for.

## How this was checked

The rows were read against the code of `main` at c3cf41d, in the worktree `ruling-sheets`:
`crates/text-seam/src/` and its tests, `crates/stand-in/src/lib.rs` and its tests,
`crates/placement/src/lib.rs` and `placed.rs`, `crates/door/src/story.rs`, the parts of
`crates/document` and `crates/numbers` they call, the Windows host's engine in
`desktop/src/font.rs` and `desktop/src/font/composition.rs`, every `Cargo.toml`, and
`xtask/src/gate.rs`. Nothing was run; the two worked examples below are worked by hand through
the code. Line numbers are of that commit. The fault audit of 2026-12-18
(`docs/reviews/ai-fault-audit/SEAMS_FABLE.md`) was a source of claims, not of answers.

**Three things hold across the rows.** The seam in the code is not the brief's seam. Its
question is a borrowed Document draft, a list of rooms with only a width and a height, a
direction and a callback for kept-clear space (`flow.rs` 10-26, 161-180, 223-240). The seam's
own code puts lines into rooms; an engine is only asked for one line at a time, from a byte and
at a width (`flow.rs` 126-141; `cursor.rs` 115-146). Its answer is rows of caret stops, with no
glyph, face or warning list (`flow.rs` 72-155).

## Choices in the code

Each row says what was said of the code, who said it, what the code does today, and what the
brief says of the same thing. Rows Q to T were found in the code and were in no draft.

**(1) Built as the brief proposes. Let each stand.**

| # | Said to be in the code | Who says so | In the code today | Matches the brief | The brief says | Recommended | The other choice | Changing it touches |
|---|---|---|---|---|---|---|---|---|
| D | A centred line starts at half its spare width, rounded down. The spare width is held at 0 when the line overruns | The order (`cursor.rs`, about lines 280 to 291) | **Confirmed.** Spare is the band's width less the last stop, held at 0 when below (`cursor.rs` 273-278). Centre takes 1/2 of it by Numbers' named rounding, direction down, cause `line_place` (280, 288-294), and the answer keeps the loss (`flow.rs` 118-119). Worked: band 0 to 30, line 25 wide: spare 5, half 2.5, start 2, loss -1/2. An overrun line: spare 0, start 0. Following N3's nearest would give 3; even spares and line ends would not move | Yes. N3 allows down as a named direction, and this one is named with its cause and loss, so it does not conflict with N3. Its tie rule governs nearest only | The same: Roo 8 and decision 10(b), both proposed | Let down stand, as a named rounding with the cause `line_place` | Nearest, by N3's rule for a half: away from zero | With nearest, a centred line whose spare width is odd starts 1 unit further toward the end: spare 5 gives 3, not 2. Even widths and line ends do not move. Roo 8, 10(b), the case "centre, rounded down", the planted fault "round a centred line up", and each pinned centred answer with an odd spare width. No saved file, if 17(a) stands |
| N | The first baseline in a room is one leading below its top. A baseline exactly on the room's bottom fits | The order (`flow.rs`, about line 378; `cursor.rs`, about line 240) | **Confirmed.** A baseline is the last one, or 0 at a room's start, plus the leading (`cursor.rs` 19-26); it fits while not below the room's height (57). A room's top is 0 in its own space (`flow.rs` 10-15). Space before is left out at a room's top (`cursor.rs` 58-61). A line's own advance and height change the leading (A, B) | Yes, but for A and B | The same: decision 9, Roo 2, Roo 3. See A and B for a line's own advance | Let it stand | Each line's rise and fall from its fonts | Every baseline, and so which room a line lands in. Sta 8 at heights 45, 40 and 39 |
| O | In the stand-in every letter is half an em wide | The order | **Confirmed.** Each group is 1 unit, and a place is size times units over 2, to nearest, cause `line_place` (`stand-in/src/lib.rs` 94, 99-107). Sta 8's answer is pinned (`stand-in/tests/cases.rs` 70-103) | Yes | The same: Sta 2. See I for whose size | Let it stand | Widths read from the font | Every pinned stand-in answer |
| P | The stand-in hyphenates only the first word of a line | The order (`stand-in/src/lib.rs`, about lines 172 to 190) | **Confirmed.** A hyphen place is remembered only while the line holds no space (`lib.rs` 172-174), after at least 2 letters, with 2 left in the word, and only if the hyphen fits (178-195). A soft hyphen is refused, not used (62-69) | Yes, but no soft hyphen | The same in effect. Sta 5 tries a hyphen only when no earlier line end fits, which is only in a word that begins the line. It is unlike a real engine on purpose (13c) | Let it stand | Hyphenate the last word that does not fit, as a real engine does | Line ends in every hyphenated stand-in paragraph, and so pages built at steps 9 and 10 |

**(2) Built differently from the brief.**

| # | Said to be in the code | Who says so | In the code today | Matches the brief | The brief says | Recommended | The other choice | Changing it touches |
|---|---|---|---|---|---|---|---|---|
| E | Justified text is set like text set to the start | The order. Audit finding 11 (low) says the stand-in refuses justified text | **Both true, of different crates.** The seam sets a justified line at its band's start (`cursor.rs` 284-286). The stand-in refuses a justified paragraph (`stand-in/src/lib.rs` 24-26). The Windows host's engine stretches the spaces and letters itself, inside its own stops (`desktop/src/font/composition.rs` 261-269). Equal shares are not built | Differs | Roo 8: a justified line ends exactly on its band's end, bar a last line and a line of one word. Sta 6 shares the spare width among the spaces | Build Roo 8 and Sta 6; equal shares are ruled to come with step 8 (question 12). Until then refuse by name, never set to the start unsaid | Leave justified text start-set at step 8, and say so in the brief | Every glyph's place across in a justified line. No line end in the stand-in. The justified cases of Cas 5, and trial item 6 |
| F | The seam takes a row that overruns. Placement work refuses the whole placement for one | The order | **Confirmed.** The seam keeps a row with `overrun` when one group alone is wider than the band (`cursor.rs` 179-188). Placement refuses the whole placement as `Overrun(i)`, fresh or cached (`placement/src/placed.rs` 40-42, 285-287) | Seam side yes; placement side differs from its own brief | The seam's side is the same: `overrun` is a warning and the line is still set (Roo 7, Ans 9). Placement's side differs from its own brief (its Ans 2; its decision 4: by findings, never refusals). Neither brief is ruled | Placement work keeps the line and hands the warning on | The seam refuses as well | What the author sees when a word or a picture is wider than its frame (A7, step 5): the text goes on, or the frame shows nothing. Placement's tests. It belongs on the placement sheet too |
| G | The seam's crate keeps a cache of answers, keyed in part by a token an engine gives. Only the Windows host's engine gives one. So no test in the workspace reaches the reuse paths, and a release build checks only the changed part | Audit finding 10, confirmed on 2026-12-18 | **Partly wrong today.** The cache is in the seam (`cache.rs`); placement re-exports it and the door keeps one per story (`placement/src/lib.rs` 184; `door/src/story.rs` 68, 266, 280). It keeps one answer, stored only when both a geometry token and an engine token are given (`cache.rs` 69, 108-121). It reuses the whole answer, with no check, when paragraphs (by memory identity) and rooms are unchanged (72-80); otherwise the rows before the first change and a rejoined tail (`composition.rs` 39-98; `cursor.rs` 304-332), or the rows of unchanged rooms on a resize (`composition.rs` 118-156). A reuse is guarded by tokens compared by memory identity, the engine name, direction, the first-room setting and equal styles (`cache.rs` 149-168). Then only the changed rows and the two joins are checked (`composition.rs` 168-198) where there is no kept-clear box and no keep rule; the full `Flow::check` runs too only in test and debug builds (`cache.rs` 96-102). **Tests do reach reuse:** a test engine gives a token (`tests/flow/reuse.rs` 21-23, 41-43; `mixed.rs` 12), and the cases at `reuse.rs` 101-132 (with a whole reuse at 128-130), 135-151, 154-186, 189-212, 215-235, 238-277 and 298-351, and in `continuation.rs`, run in the gate's workspace tests. Those run in a debug build (`xtask/src/gate.rs` 144-150), so the release path, the delta check alone, is reached by no workspace test. The stand-in gives no token (`flow.rs` 128-130), so no door or placement test stores an answer | Differs | Decision 11(c) and A6 answer 4: the seam and the stand-in keep no cache; a kept answer is placement work's (step 9). 11(c) also keys a cache by values, never by place in memory | First run the reuse cases in a release build as well, or run the full check in every build. Then choose where it lives, and write what it depends on into the brief (A6). *(Changed: the order said to give it a gate test by a token; such tests exist)* | Move kept answers to placement work now, as the brief has it | Nothing saved. What the gate proves of the code the window runs. Gen 3 must hold warm or cold |
| H | An engine in the Windows host, outside the workspace, sets the text the window shows. It reads fonts from the machine's font folder and chooses line ends in doubles | The font folder: audit finding 10. Doubles: an audit note | **Confirmed.** The host is its own workspace (root `Cargo.toml` line 3; guide line 455). Its engine `latin_toolbar` 2 (`desktop/src/font/composition.rs` 176-178) reads the folder under `WINDIR` (`desktop/src/font.rs` 30) and scores line ends in doubles (`composition.rs` 30-44, 106, 125, 157). It gives a cache token (168-175) | Differs | No engine reads a font from the machine (6b, Gen 2). The real engine is Typst, tried before the seam is fixed (18, 20; S10). Doubles in line breaking are strict (F2, F3) | His to rule, together with 18 and 20 below | None offered | Whether a page set on one machine can be shown on another (L140). What is saved for a font (6d) |
| I | The stand-in reads the paragraph's size only. It has no refusal for a run's size or a tracking it cannot honour | The order (`stand-in/src/lib.rs`, about lines 23 to 36); audit finding 11 (low) | **Confirmed.** It sets every letter by the paragraph's size (`lib.rs` 49-50). Document stores a size and a tracking for each byte (`document/src/story.rs` 100-111); the stand-in never reads them, and `supports` does not refuse them (23-36) | Differs | On size: Sta 2 takes each run's size, and Cas 5 has a case of two sizes. Tracking is not in the brief; section 8 leaves letter spacing out | Honour each run's size. Refuse tracking by name until it is briefed | Leave it, and label the stand-in's limits | Stand-in line ends and places wherever a run has a size of its own. Tests of the door, placement work and the window that lean on the stand-in |
| J | The stand-in refuses text that runs right to left, attachments, and a character outside its set | Audit finding 11 (low) | **Confirmed, and wider.** It refuses right to left and justified text (`lib.rs` 24-26); any paragraph with an attachment, which is a note or a placed asset (28-30; `story.rs` 91-95); and every character but a space, printable ASCII, or an accent after a letter (62-69), so a tab, U+2028, U+00AD and U+FFFD too (`stand-in/tests/cases.rs` 184-217) | Differs | Mixed. Right to left is left out by section 8, with no refusal named. An object in a line is set by its width (Sta 2, Sta 9). A character the face lacks is an empty box with `no_glyph`, and the text goes on (6c) | As the brief: set the object and the box, and name one refusal for right to left | Keep the refusals | Whether a story vanishes for one letter (6c's stated cost). Sta 9 and the box cases |
| K | The stand-in counts "fi" as one letter that is never split | The order (`stand-in/src/lib.rs`, about lines 81 and 94) | **Corrected.** "fi" is one group two half-ems wide, so as wide as two letters (`lib.rs` 81-84, 94). It has no caret stop between "f" and "i" (`cases.rs` 110: stops 0 and 11), and no line ends between them | Differs: no stop inside | Joined: the same (Sta 2). Never split: different for the caret. Ans 7 puts a caret stop inside a joined glyph: 5 units over 2 letters are 3 and 2. The brief does not say whether a line may be cut between the two | A caret may stand between "f" and "i" (Ans 7). For a cut between them, keep what the code does and write it into Sta 5 | No caret inside a joined glyph | Caret stops and selection boxes at every "fi". The case "a joined glyph", and the planted fault on its spare unit |
| T | *(Found in the code.)* An indent that would start a line before its room, or leave it no room, is refused | This check | `Question::band` refuses a start below 0 (`Outside`) and a band with nothing left (`NoRoom`) (`text-seam/src/lib.rs` 87-108); either fails the whole question | Differs | Roo 6: the indents are left out for that line, which carries `indents_dropped`, and the text goes on | Build Roo 6 | Keep the refusal, and brief it | Every paragraph with a hanging or wide indent in a narrow frame |

**(3) In the code, with no decision in the brief.**

| # | Said to be in the code | Who says so | In the code today | Matches the brief | The brief says | Recommended | The other choice | Changing it touches |
|---|---|---|---|---|---|---|---|---|
| A | A line's advance is never less than 1 unit. A paragraph of size 19, with a line advance of 8 and a line height of 25 percent, works out to 8 - 11 = -3. That is made 1, and the lines print over each other. Nothing is refused or reported | Audit finding SEAMS_FABLE_NUMBERS_TEXT-07, confirmed: `cursor.rs` line 51 on 2026-12-18 | **Confirmed, at `cursor.rs` 47-56.** Worked: the height helper gives (19 x 25 x 4 + 250) / 500 = 4 and (19 x 100 x 4 + 250) / 500 = 15 (`document/src/story.rs` 168-172), so the extra is -11; 8 - 11 = -3; `.max(1)` makes it 1. Each next baseline is then 1 unit below the last (`cursor.rs` 21), and 19-unit letters print over each other. Document allows each value alone (`publication.rs` 127-132). Nothing is refused or reported. The floor is not a rounding, so it breaks no ruled rule itself; it breaks Gen 5, proposed. *Could not determine:* the advance is used as raw units, while the seam's own test fixtures use a leading of 609,600 (`tests/cases.rs` 32, 37) | Not in the brief | Nothing: the brief has no advance or height for a single line (see B). Gen 5 lets nothing stop at a limit unsaid, and Ref 4 allows no made-up value | Refuse earlier: Document refuses the second of the two settings, or the seam refuses by a new fixed name | Keep the floor of 1, and put a warning on the line | Nothing saved is wrong today, the audit says. If Document refuses the pair, a saved row that already holds one needs a rule. One new published name either way |
| L | Room 0 is kept for paragraph 0, "in this prototype" | The order (`flow.rs`, about lines 556 to 561) | **Confirmed, as a setting that is off by default.** `Flow::dedicated_first` (`flow.rs` 176, 187-192) keeps room 0 for paragraph 0 and sends later paragraphs to room 1 (`cursor.rs` 38-46). Placement passes it on (`placement/src/lib.rs` 89-94); the window turns it on for its sample and resize pages (`desktop/src/editor/sample.rs` 25; `resize.rs` 33) | Not in the brief | Nothing. Roo 1 and Roo 4 give the rooms to the text in order. Qst 6 lets nothing into a question that is not listed | Take it out, or brief it as a named setting of the question | Keep it as it is | Which room every later line lands in, and line ends where rooms differ in width. Each pinned answer with more than one room |
| M | A question may hold up to 65,536 rooms. Apart from that, the search down a room for a free strip stops after 65,536 tries | The order (`flow.rs`, about line 535; `cursor.rs`, about line 215) | **Confirmed, with two corrections.** Rooms: `flow.rs` 166-171 and `placement/src/lib.rs` 72-74, refused as `Rooms`, not `limit_passed`. Strips: `cursor.rs` 213-222, refused as `SearchLimit` (`flow.rs` 36-37; test `tests/flow/check.rs` 310). The count runs over the whole text, not one room (`flow.rs` 112-113) | The first is decision 22; the second is not in the brief | The first is decision 22's default. The second is not in the brief: Roo 5 moves the baseline down by one leading until it passes the room's bottom. Gen 5: nothing stops at a limit unsaid | Keep both. Add the second to decision 22's table, with `limit_passed` as its refusal | No second limit: the room's bottom ends the search | Nothing saved. Only a text with more than 65,536 blocked strips in all. One more published limit |
| Q | *(Found in the code.)* Paragraph rules: a start on a new frame or page, keep with the next, keep together, and widows and orphans, with a bounded repair that asks the engine again | This check | `cursor/rules.rs` (forced starts 7-21, repairs 54-106, balance 190-219), run after every layout (`composition.rs` 12-16) and in the cache (`cache.rs` 88-95, 171-183) | Not in the brief | Section 8 leaves out a rule for a lone first or last line and keeping a heading with what follows | Brief them, or take them out of the seam | Keep them as they are | Which room every line after a rule lands in. The cache's reuse paths |
| R | *(Found in the code.)* Right-to-left text in the seam | This check | The seam takes a direction (`text-seam/src/lib.rs` 34-42), mirrors indents for it (87-108), and placement breaks a tie of free stretches toward the right (`placement/src/lib.rs` 171-182). Both engines refuse it (J; `desktop/src/font/composition.rs` 181) | Not in the brief | Section 8 leaves right to left out at step 8 | Keep the field, refuse it by one name until step 11 | Take it out | The question's form |

**(5) Conflicts with a rule already ruled.**

| # | Said to be in the code | Who says so | In the code today | Matches the brief | The brief says | Recommended | The other choice | Changing it touches |
|---|---|---|---|---|---|---|---|---|
| B | A single line may have an advance of its own (8 to 96) and a height in percent (25 to 250). The height is worked by a helper that rounds a half up, with no named rounding | Audit findings 03 and 04 (low) | **Confirmed.** Document stores both, one per byte (`story.rs` 122-123, 164-176; ranges `publication.rs` 127-132). The seam uses both in every line's leading (`cursor.rs` 47-56). The helper adds 250 and divides by 500 in plain arithmetic (`story.rs` 168-172): a half rounds up, unnamed, with no cause or loss | Differs from 9; conflicts with N3, ruled: "There is no default rounding. Every rounding is a named rounding" | Nothing. Decision 9: every line is one leading below the last, and nothing up or down is rounded. Document stores both, so both are saved | His to choose; the audit says the window's gap tool offers both. If kept: brief them, and make the rounding a named one | Take them out: one leading for every line | Saved rows (the audit marks 04 "needs compatibility ruling"). Every baseline below such a line |
| C | The cause `line_place` is already in Numbers, and the Windows host's engine rounds with it | Audit finding 05 (low) | **Confirmed.** It is in Numbers' list (`numbers/src/rounding.rs` 44, 57). The stand-in (`lib.rs` 99-107), the seam's centring (`cursor.rs` 288-294) and the host's engine (`composition.rs` 272-280) use it, and the seam refuses a stop of any other cause (`cursor.rs` 162-168). Numbers holds 5 causes; Cau 2 meets 10 others, 6 of which do not exist | Conflicts with question 11, ruled: the cause was to be ruled with this brief, which is not ruled | Decision 23 and questions 11 and 12, ruled: the cause is ruled with this brief and built with step 8, "and nothing is added to Numbers before". `ROUNDING_CAUSES.md` lists it as proposed | Rule Cau 1 and Cau 2 now, so the cause in use is a ruled one | Take it out until it is ruled | The fixed list of causes in Numbers, which is published |
| S | *(Found in the code.)* A refusal is a variant with free text, not a fixed name with its part, what is in the way and a sentence | This check | `Failure` (`flow.rs` 30-48) and `Error` (`text-seam/src/lib.rs` 17-32) carry words such as `Unsupported("attachments")` or `Invalid("overrun")`. There is no part, no published name, no sentence, and no `working_fault`; a branch no input reaches returns `Invalid` | Differs from 4.6; conflicts with questions 5 and 6, ruled (Ref 3, Ref 4) | Ref 3: a refusal carries the part, the fixed name, what is in the way and one sentence. Ref 4: `working_fault` for a branch no input reaches | Build 4.6's table | None, while questions 5 and 6 stand | Every caller that matches a refusal. The door's published line `part` |

## The brief's decisions

"Recommended" is the brief's own proposal. "In the code today" is checked against the code for
this sheet. A group number is that of the summary.

| # | Question | Recommended | The other choice | In the code today | Matches the brief | Changing it touches |
|---|---|---|---|---|---|---|
| 1 | Who puts lines into frames | The engine, by one whole-number rule that every engine keeps | Placement work lands them | The seam's own code lands lines in rooms, the same for every engine (`cursor.rs` 28-83). An engine is asked one line at a time, from a byte, at a width, and never sees a room (`flow.rs` 137-140), which section 8 leaves out ("asking from the middle of a paragraph"). See L | Differs (2) | Which room each line is in. With the other choice, line heights cross the seam |
| 2 | One question for every text | Yes: a linked text, a cell's text and a footnote's are asked alike | A second question for cells | **Could not determine.** One `Flow` takes any draft and rooms (`flow.rs` 161-180), but no table cell or footnote caller was found in placement or the door to show they ask alike | Not counted | The height the same words stand at in a cell and in a frame |
| 3 | Styles in the question | No: formats as Document answers them. S1's words change | Styles, marks and roles, as S1 has it | The question holds the paragraph's answered formats (`text-seam/src/lib.rs` 66-73), but also the authored paragraph with its role, rules and local settings, and the whole draft (74-77; `flow.rs` 21). The host's engine reads a local setting (`composition.rs` 204). No format is answered per run | Differs (2) | Which part holds the cascade. S1 |
| 4 | What the question holds: parts (a), (b), (d), (e) | The list of 4.2: the text, rooms, shown words and faces, and nothing else | The engine asks back for shown words | A borrowed draft, rooms of a width and a height, a direction, the first-room setting and a callback for kept-clear space (`flow.rs` 10-26, 223-240). No faces, no shown words, no frame identity or room top | Differs (2) | What can change an answer, and so the key of any kept answer (see G) |
| 4c | An inline object in the question | **Ruled 2026-12-10** (question 8): its width along the line and no more; no stored drop | Settled | Not built: no width crosses, and both engines refuse a paragraph with an attachment (J) | Not built (4) | |
| 5 | What text keeps clear of | Outer boxes with a clearance; text on one side, in the widest free stretch | The object's outline; or text on both sides | One side, the widest stretch, a tie toward the start (`placement/src/lib.rs` 146-182), but asked through a callback, not boxes in the question. A stretch narrower than one leading is still used (`cursor.rs` 243-247). No clearance field in Document | Differs (2) | Line ends beside a figure. Two saved fields in Document (23a) |
| 6 | Fonts: parts (b) to (d) | No font is read from the machine. A missing face or letter is an empty box with a warning. Document gains the project's font list | Refuse; or a substitute font | Not built in the seam: no face, box, `no_glyph` or font list. The stand-in refuses a letter outside its set (J). The host's engine reads the machine's fonts (H) | Not built (4) | What is saved for a font. What a missing font shows |
| 6a | Who works a face's fingerprint | **Ruled 2026-12-10** (question 3): Record; the seam takes its 32 bytes as given | Settled | Not built: no fingerprint in the seam | Not built (4) | |
| 7 | What the answer holds | The list of 4.4: lines, glyphs, a caret stop for every place, warnings, the engine name | Advances, and callers divide | Rows with a start, room, strip top, baseline, band, start offset, and stops of byte and rounded advance; four ends (`Paragraph`, `Space`, `Cut`, `Hyphen`); `overrun` only; the engine name (`flow.rs` 56-155). No glyph, face, size or warning list. A stop stands only at a group's edge, not at every place (K). Losses are carried (10) | Differs (2) | What the window, a selection and an export can draw from. Six published names for how a line ended |
| 8 | A glyph's outline | A second question; no answer carries an outline | In every answer; or the engine bakes text | Not built | Not built (4) | The size of every answer. Real letters in a PDF |
| 9 | Where lines stand, up and down | Whole numbers from the leading alone; nothing rounded | Each line's rise and fall from its fonts | From the leading, but a line's own advance and height change it, through an unnamed rounding and a floor of 1 (A, B, N) | Differs (2) | Every baseline, which frame a line lands in, and how a page looks |
| 10 | The placer's one rounding | Each place once from the running sum, to nearest; a centred line's half goes down; the loss is not in the answer | All down; or carry the loss | Stand-in: each place once from the running sum, to nearest, `line_place` (`stand-in/src/lib.rs` 99-107). Centring down (D). But the loss is in the answer: every stop and offset is a `Rounded` that keeps it (`flow.rs` 77, 119; `rounding.rs` 175-179) | Differs (2) on part (d) | A glyph's place by up to 1 unit. Sta 3's pinned places (0, 6, 11) |
| 11 | What "the same question, the same answer" binds | One engine name gives equal answers everywhere. An engine may keep a bounded, unseen cache | No cache in an engine | Engine name and rules number (`flow.rs` 132). A one-answer cache lives in the seam's crate, handed to callers, and keyed by memory identity, which 11(c) forbids (G) | Differs (2) | When a rules number must rise. What a kept answer is keyed by |
| 12 | Proof on more than one machine | A saved table of whole answers, run on each machine he names | X11 alone | Not built. Sta 8's answer is pinned in a test (`stand-in/tests/cases.rs` 70-103) and the stand-in has an X10 repetition proof (220-249; `xtask/src/proofs.rs` 48), but no saved table | Not built (4) | Which machines must run the table |
| 13 | The stand-in | Whole numbers; every letter half its size; unlike the real engine on purpose; not shipped from step 11 | Widths read from the font | Whole numbers, half an em, "fi" joined (O, K). An accent gets no glyph of its own; it is folded into its letter's group (`lib.rs` 85-87). Paragraph size only (I); many refusals (J) | Differs (2) | Every pinned stand-in answer. Pages of steps 9 and 10 change their lines at step 11 |
| 14 | What a seam case asserts | Laws run by a checker, worked answers for the stand-in, and named outcomes | Form only | `Flow::check` replays the seam's own placing code over an answer and stops at the first fault, by free text (`composition.rs` 158-257). It does not name each broken statement, and shares its code with what it checks. No list of named cases or outcomes. Worked answers for the stand-in are in its tests | Differs (2) | What the seam's tests prove of either engine |
| 15 | A layout that will not settle: parts (a), (b) | One pass. Outside code that did not settle is a refusal, never a dropped report | Keep the last layout and warn | No engine is given a page count. The seam itself asks some lines again in a bounded repair (Q). No `not_settled` or `engine_fault` exists (S) | Differs (2) | What the author sees: a refusal, or a stale page unsaid |
| 15c | How the round across the seam ends | **Ruled 2026-12-10** (question 4): a settled answer wins; stop before a repeat; five passes at most | Settled | Not built: no footnote or shown number reaches the seam | Not built (4) | |
| 16 | Footnotes | An engine has none. Placement work makes the room and asks again. The number is Document's (**ruled 2026-12-10**, question 10) | The engine places them | Not built in the seam, the stand-in or placement | Not built (4) | Where a footnote's room comes from |
| 17 | Open ruling 6, first half: are the engine's lines saved? | (a) No: lines are rebuildable answers, never records. (b) A paragraph may fix its line ends. (c) A fixed line too wide overruns, with a warning | (a) Lines as records. (c) Squeeze | (a) Answers are kept in memory only (`cache.rs`). (b) Not built: no fixed line ends. (c) The seam keeps an overrun row; placement refuses it (F) | Differs (2) | The save's form. One ruling with Record's decision 16. Saved fields in Document (23c) |
| 18 | Open ruling 6, second half: is Typst used as it is? | Yes: as released, pinned, by its public way in | A changed copy | Not built. No text engine crate (root `Cargo.toml` line 3). Typst is only in the Windows host, pinned at 0.15.1 (`desktop/Cargo.toml` 29-32), for native inserts (`desktop/src/book/insert/typeset.rs`) | Not built (4); overtaken by section 10 | See "Which ones need the most thought" |
| 19 | Open ruling 8, at step 8 | Nothing written in any language crosses the seam; an equation is an inline object | An item that carries source | The question carries the paragraph's plain text, read as itself (`stand-in/src/lib.rs` 43-60). Inline objects are not built (4c) | Yes (1) | Whether any saved document holds source (S3) |
| 20 | The trial | The page of 20(a); the checker, a reviewer and he judge it; he alone rules the seam fixed | The trial before either build | Not built: no text engine crate and no `docs/proofs/TEXT_SEAM_TRIAL.md` | Not built (4); overtaken by section 10 | When the seam is fixed (S10) |
| 21 | Outside code and the gates | Typst ruled under H14, in the one lock file; budgets timed again and ruled | A workspace apart for the trial | Not built in the core. Typst is in the host's own lock file (`desktop/Cargo.lock`), so in effect the other choice, a workspace apart | Not built (4); overtaken by section 10 | The lock file and the three gate budgets |
| 22 | Small defaults | The table of seven: 4,096 faces; 65,536 rooms; 256 boxes; 4,000 shown characters; a tab of 1,828,800 units; the narrowest band one leading; glyph numbers to 65,535 | Other numbers | 65,536 rooms, refused as `Rooms` (M). No faces, shown words or glyph numbers. No limit on boxes. No tab: the stand-in refuses one. No narrowest band (5). A limit not in the table: 65,536 blocked strips (M) | Differs (2) | Published limits. Each can be widened later without stranding a document |
| 23 | What step 8 adds to Numbers and Document | Numbers: `line_place` and equal shares, to be ruled with this brief (questions 11 and 12, **ruled 2026-12-10**). Document: keeping clear and a clearance, the font list, fixed line ends, and rise | A brief of their own | Numbers has `line_place` (C), not equal shares. Document has none of the four, but has a line's own advance and height (B), paragraph rules (Q), and a size and tracking per byte (I) | Differs (2) | Four things newly saved in Document. The list of causes |
| 24 | Guide wording that would follow | A pointer, not a decision | None | | Not counted | S1, S2, S4, S7, S8, S10, F2, F3, B2, and sections 2, 9 and 24 |

## Ruled already, on 2026-12-10

By `BRIEFS_RULING_SHEET.md`, whose question numbers are given. None is asked again. Questions 1,
2, 7 and 9 change nothing in this brief.

| Question | Ruled | In the brief |
|---|---|---|
| 3 | A fingerprint is Record's, by Verity's own SHA-256. The seam and every engine take it as given | 6(a), Qst 7 |
| 4 | A settled answer wins, on the fifth pass too. Else the round stops before a repeat. Else after five passes | 15(c), Qst 7, Ans 9 |
| 5 | A branch no input reaches is `working_fault`, told apart by the part | Ref 4 |
| 6 | A refusal carries the part, the fixed name, what is in the way, and one sentence | Ref 3, Ref 6 |
| 8 | An object in a line is set by its two stored offsets; there is no stored drop | 4(c), Roo 9, Sta 9 |
| 10 | Document answers a footnote's number, through a docket in reading order | 4(d), 16 |
| 11, 12 | `line_place` and the equal sharing of a length are ruled with this brief and built with step 8; nothing is added to Numbers before | 23, Cau 1, Cau 2 |

## Was a twin built?

No. The seam is one of the three parts that decide what is saved, so the roster asks for it to
be built twice (W1), and the brief says it is. The repository shows one build only:

- **Branches** (`git branch -a`, 2026-12-19): Numbers has `numbers-twin`, and Record has
  `record-alpha-astra` and `record-alpha-fable`. No branch names the seam, the stand-in or text.
- **History:** 11 commits on all branches touch the seam's crate, the earliest "C4A-V". They
  are one line of work on one copy.
- **Folders:** one `crates/text-seam` and one `crates/stand-in`. Of the folders beside the
  repository, none names the seam.
- **Papers:** Numbers has a twin hand-off, notes and a comparison
  (`docs/handoffs/NUMBERS_TWIN_BUILDER.md`, `docs/plans/NUMBERS_TWIN_NOTES.md`,
  `docs/proofs/NUMBERS_TWIN_COMPARISON.md`). `docs/handoffs/` and `docs/reviews/` hold nothing
  for a second build of the seam; its only reviews are the fault audit's sweeps. By file names,
  the seam also has no plan or task list (W2), no second opinion (W4), no list of planted faults
  (X6) and no trial report (S10).

## Which ones need the most thought

- **18, 20, 21 and H: Typst is no longer the real engine.** These decisions take Typst as the
  real engine and try the seam against it first (S10). Guide section 10, revision 5 of
  2026-12-18, line 477: "Use Typst and package examples for comparison only." Line 479 keeps the
  native insert comparisons "through Typst retirement at stage 5." The code agrees: no text
  engine crate exists, and Typst is only in the Windows host, for inserts. The engine the window
  uses is the host's own (H). So 18 falls away, 20 needs another engine named for the trial, 21
  has nothing to pin in the core, and section 9's row (line 444), S3, S7 (line 564), S10 (line
  573) and F3 still name Typst. The second half of open ruling 6 may be answerable in a line.
- **The seam in the code is a different design** (1, 3, 4, 7). It lands lines itself and asks an
  engine for one line at a time. Before the brief is ruled, he may first want to rule which of
  the two designs the brief describes.
- **A and B: a fault an author can reach.** Worked through the code, the size-19 example is as
  the audit states. Two settings, each allowed alone, give lines 1 unit apart, with no refusal.
  B's helper also rounds with no name, against N3.
- **S: refusals break two rulings.** The code has none of 4.6's names, parts or sentences.
- **G: the cache is reached by tests, but not as the window runs it.** The reuse cases run in a
  debug build, where the full check runs too. The release path, which checks only the changed
  rows, and a whole reuse, which checks nothing, are reached by no workspace test.
- **17(a) is one ruling with Record's decision 16** (open ruling 6, first half). If lines are
  not saved, then the lettered rows change no saved file except where B and 23 add fields to
  Document.
- **9 is his alone:** how a page should look when lines stand by the leading and nothing else.
- **D is not a conflict.** N3 allows a named rounding down, and the code names it, with its
  cause and its loss.
- **E, I and J decide what the stand-in is trusted for.** Tests of the door, placement work and
  the window lean on it (S8). Where it refuses or ignores what the brief asks it to set, those
  tests cannot see a fault there.
- **1, 3, 7 and 10 change words of the guide that are his** (S1, S2, S7).
- **Defaults he can let stand:** D, N, O, P and 19.

## What follows

1. A lookup finds whether a table cell or a footnote asks the seam alike (decision 2).
2. The brief gets its second opinion from the other model family (W4).
3. The owner rules. The lead writes each ruling into the brief and the guide, with the date.
   Decision 24 lists the guide wording that would follow; the brief writer may not edit the guide.
4. The planner fixes the public interface and the task list, and the agreement check runs (W2).
5. The owner says whether the seam is now built a second time (W1), or stands as one build.
