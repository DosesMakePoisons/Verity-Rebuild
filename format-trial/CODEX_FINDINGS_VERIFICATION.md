# Verification of the Codex review's sixteen findings

Written 2026-12-26. It records how each finding of `CODEX_REVIEW_FINDINGS.md` was
tested, what held, and where revision 2 of `CONSOLIDATED_PROPOSAL.md` answers it.

## How it was done

- Six fresh Claude agents, one per subject. Each read the original sources and the
  code directly. None was given a defence of the first paper. None saw another's
  notes. Each was told to try to disprove its findings first.
- The saved-form and resolver checks ran on Opus. The other four ran on Sonnet.
- Their working notes are outside the repository, in the shared notes folder, as
  `V_A_order.md`, `V_B_saved_form.md`, `V_C_resolver.md`, `V_D_capabilities.md`,
  `V_E_commitments.md` and `V_F_other_programs.md`.
- **Nothing was built or run**, with two exceptions that changed nothing: the
  saved-form checker wrote a read-only decoder of its own and ran it over 495 saved
  test journals; and one checker's shell command included a repository script's
  help text, which was blocked before it ran.
- Paths below are in the main checkout unless they begin `proposal/`. "P1" is
  revision 1 of the paper (commit `63620a4`). "P2" is revision 2.

## Tally

| Verdict | Count | Findings |
|---|---|---|
| Confirmed | 9 | 2, 6, 7, 8, 11, 12, 13, 14, 16 |
| Partly confirmed | 7 | 1, 3, 4, 5, 9, 10, 15 |
| Disproved | 0 | (five sub-claims were; see the table, rows 1, 4, 5, 10 and 15) |
| Unresolved | 0 | (one sub-question is; see finding 2) |
| Architectural judgement only | 0 | (the remedies of 6, 7, 11, 12 and 13 are owner decisions) |

A correct finding does not make its remedy correct. The last two columns keep the
two apart.

## The findings

| # | Verdict | Evidence | What held, and what did not | Codex's correction | Where P2 answers it |
|---|---|---|---|---|---|
| 1 | Partly confirmed | AD:485 `"B": all of type first (Milestones 1, 2 and 3), then the saving design`; CP:223-224, 299-300 (the third milestone waits on a saved wrap setting, which waits on S0); AD:384-385 "gets its saved form after it is built" | **Held:** P1's step 4 was the save design itself, and starting it broke the ruling. P1 said the ruling bit at steps 6 and 7. **Did not hold:** that the circle is unresolved. The alpha plan already states the answer, and you were told it at the time. What is missing is the text plan's step table being brought into line, including its list of rulings owed before the third milestone (CP:297). Also found: your word was "B"; P1 quoted the lead's sentence as yours. | Modified. Not a fresh open choice: a confirmation. Gathering cases is allowed; designing waits. | Section 6 Stage C and step A3; decision 2; section 1.2 row on type |
| 2 | Confirmed | MAP:12-13, 25, 58; `maps/programme/baseline.tsv` lists the guide, the debt list, the word list and the tracker; TRK:7, 11, 23, 49; PROJECT_CREATION.md:16; PRG:88-95 | **Held:** editing the guide or trackers breaks the mapping baseline; BM09 sits after BM08; the inventory check is documentation only; new projects need a separately authorised product programme; trials can be disposable and prove nothing about production. **Partly superseded:** "no written stop" is true only of the repository. The stop is written in `verity-rebuild-worktrees/map-07/post-next.md` (11:42, 26 December) and in the rulings memory. **Unresolved:** whether that word lifts the Book and Magazine pause. | Accepted, with one change: do not ask you to decide the stop again; ask what it means for the freeze, the baseline and the pause. The two-reviews reading of roster A3 needs no rule change. | Section 1.3; section 6 (three kinds of work), steps A1, A2, B1, F1; decisions 1 and 3 |
| 3 | Partly confirmed | `desktop/src/editor/publication.rs:77-94, 172-194` (sentinels); `crates/document/src/publication.rs:135-138` (only composer and alignment checked); `desktop/src/book/reading.rs:217-229`, `fields.rs:79-88` (heading levels); `desktop/src/editor/restore.rs:49-58` (laid out again on open) | **Held:** eight of nine numbers can say "inherit"; the composer cannot; the brief is wrong that seven more need it; giving every paragraph "Body" conflicts with saved heading levels; "every value is still stated" is not a guarantee of the same look. **Smaller than implied:** no shipped route was found that writes an inherited value, and none of about 42,000 paragraphs in 495 test journals inherits. The heading levels are in four places, one of them a table compiled into the program. | Accepted, with an addition: if a level moves onto the paragraph, something must say which answer wins, and the old page Undo steps must still read. | Sections 1.1, 4.2, 4.4; decisions 6, 13, 14 |
| 4 | Partly confirmed | `desktop/src/paper.rs:7`; `desktop/src/book/opening/reader.rs:56-58`; `crates/record/src/publication.rs:278-281`; `publication_session.rs:39, 59-64`; `validation.rs:100-102`; `export.rs:93-95`; `project.rs:107-116, 179`; `delta.rs:38-45` | **Held:** there is no single form number; the Issue version, the VPUB byte, the journal's magic and native Record's layout and form are separate; Document refuses a second style; the empty basis slot is not support; detached rows share the grammar. **Did not hold:** "no shipped reader gives a named newer-form refusal". Native Record does: `crates/record/src/refusal.rs:181`, "This project was saved by a newer Verity." It does not cover the journals the desktop saves. The fingerprint example is an in-memory check with a test-only disk form. | Modified. One coordinated design, yes. A version "for each affected surface" is more than is needed: detached rows and in-memory fingerprints need none. | Section 4.1; decision 13; step F2's test |
| 5 | Partly confirmed | `publication_session.rs:74-89, 105-109, 153-168`; `desktop/src/book/saving.rs:60-67`; TD:1585-1590; AD:468-472; guide R8, R11 (both proposed) | **Held:** reading a journal writes nothing; Record has no free-name policy; an existing journal can still be claimed and appended; line ends against relayout is owed; a fresh base does not carry earlier sealed generations. **Did not hold:** that a free name is unsettled. You required it for the alpha, "conversion of older publications" included (TD:1585). What is open is after the alpha. **The real gap:** a journal converted in memory would still be saved into its original path. | Accepted in part. Rulings on fidelity and on history kept are worth making. Copy-only saving needs confirming beyond the alpha, not opening afresh. Keeping the original unclaimed means the command-line caption and length commands must refuse older journals. | Sections 4.3, 4.4; decision 14 |
| 6 | Confirmed | `proposal/MEDIUMS_AND_FORMATS_DOC_COPY.md:451-452`; `proposal/REVIEW.md:43-61`; `proposal/FOUR_BUNDLES.md:1046-1052`; `crates/document/src/pagination.rs:191-216` | **Held:** P1 answered which editions a spot change reaches, not which value wins; it reversed A's project-and-docket order without saying so; it gave no rule for two sources at one level, for removal, or for taking parts from a second format. The reversal is probably right, since today's pagination code does the same, but it must be shown as a choice. | Modified. Codex's precedence order is workable and is recommended in decision 9, but it does not say whether an author's project-wide change is a "default" or a "local edit", which decides its own example. Three alternatives are set beside it. "Do not add unused fields" accepted: room for editions means a decided meaning. | Decisions 8 and 9; step A2; section 8 |
| 7 | Confirmed | guide 474-477 (D10, D11, both proposed); DB decision 14 and Txt 6, 10, 11; DB Rel 1; `desktop/src/book/threads.rs:7-15` | **Held:** D10 and D11 link things, not stretches of text. P1's "It is D10 and D11 built" was wrong. Overlapping stretches, paired passages, side-by-side stretches and edition-specific placement have no representation anywhere. **Narrowed:** the "second echo" case needs only a place, which the Document brief's marker can do. | Accepted, with a change: do not write a second design. The Document brief already drafts places, anchors and relations. Put that before you, and rule its consequence that joining paragraphs removes the second one's relations. | Section 3.5; decision 10; step F7 |
| 8 | Confirmed | AD:60-66, 316, 356, 473; TD:84-86, 220, 223, 949-951, 1018-1025; guide 833-837, open rulings 8 and 16 | **Held:** scripts S1 to S7 and the plot package trip are ruled into the alpha. The deferral sentence is later text, quotes no ruling, and is uncommitted. Today's Duotone package does not discharge the trip. O9 is proposed. Calling a format file a package while postponing what a package declares left no import contract. **Sharper than Codex put it:** P1's step 14 put the package trip, with its upgrade leg, after the alpha. That reversed a ruling without saying so. | Accepted, with a narrowing: "dependency closure" and "identity remapping" as general schemes would design much of open ruling 16 early. They are kept as two plain rules of a small import contract. | Section 1.2; section 6 "what the alpha already owes"; decisions 15 and 16; section 7.6 |
| 9 | Partly confirmed | DOCKET_GRAMMAR:19-21, 197; TST:81, 88; `proposal/SAVED_FORM_BRIEF.md:152, 155, 210-212`; DB decision 39 and Fmt 6 | **Held:** the grammar and the tests separate refusing new input from preserving old; the brief gives two different fallbacks for a removed style. **Narrowed:** P1's "kept and marked idle" was incomplete, not wrong; it already refused undeclared names. A missing required kind did not become Body "silently"; the brief reports it, but never says whether the file may be edited. The change report was not lost from P1, but no step built or tested it. Codex's citation of REVIEW:110-112 is about Undo when lifting, not that report. | Modified. Four cases accepted, with a fifth added: known, but no longer offered, where "idle" is right. A missing package is not a missing requirement (O4). The file must mark what is optional. | Section 3.6; decision 11; step F3 |
| 10 | Partly confirmed | TRK:29-38; TST:94, 114, 121-152; PRG:72, 83; `decisions.tsv` PUB-47, 55, 56 | **Held:** BM20 comes after BM19, against P1's "wherever they fit"; P1's step 8 used the Magazine format before the custom-first proof; BM15 had no test of its own; "two editions" was tested before editions existed. **Disproved:** that the poster needs BM17. BM11's own test moves artwork, and moving works today. **Narrowed:** the handout uses existing inserts; BM19 is not a prerequisite for that. PUB-55 is filed under BM18, which contradicted P1's "no format idea depends on them". | Accepted with those two changes. | Section 3.7; steps F5 to F12 |
| 11 | Confirmed | guide 456-464 (D5); STUDIO_SHARED_TOOLS:378, 409, 528; `proposal/SAVED_FORM_BRIEF.md:72-86, 110, 127-130`; `crates/document/src/model.rs:164-214`; `change.rs:127-133`; `formats.rs:216-231` | **Held throughout.** Four different page things were merged. The brief's "a page keeps its own size" stops a linked page following a later size. Its conversion leaves margins and columns undefined. A page's role is release authority, not a record of placement. P1's claim that the code already records "by rule or by hand" was false: every added page starts Authored. | Accepted as a decision per field. Two consequences added: a linked size makes the page's size optional in the saved form, and changing a page's format link today promotes a generated page, which would stop automatic removal. | Sections 1.1, 3.3; decision 7; step F4 |
| 12 | Confirmed | guide 184-190, 482; `proposal/SAVED_FORM_BRIEF.md:37-43, 52-58, 91-99`; `model.rs:53-96`; DB decision 16, Fmt 7; DOCKET_GRAMMAR:58 | **Held:** "kind maps to role" is a second list to keep, and the brief's kind has no role field, though P1 recommended the brief as written. The brief reaches a style only through a kind, against D13. The style list lacks composer, tracking and colour, and also underline, strike and highlight. Style lacks a source; Piece and Original are inconsistent. | Accepted as separate decisions. Three arrangements are set out; the choice is yours. | Section 3.4; decision 6 |
| 13 | Confirmed | guide 292-293 (G5), 529-567, 683, 699-701; `xtask/src/parts.rs`; BL:5-6, 33-37, 121-124; BRIEFS_RULING_SHEET.md:29; `crates/document/src/story/actions.rs:62-72`; `pagination.rs:191-216` | **Held:** "anything that needs a setting asks one resolver" was too wide. P1 was wrong that the window resolves line breaking today: that is a plan, and no breaker crate exists. Its reason for "no new part" misread the breaker's "two users", which justify a trait. "A collector's result is a value" conflicts with C1. **Strengthened:** Document already resolves in layers twice, and Studio calls it directly, which the rules allow. | Accepted: Document for inherited stored facts only; measured answers stay with layout. One slip in Codex: "changed page side" is not at the line it cites. | Section 3.2; decision 12; step F1 |
| 14 | Confirmed | PRG:91; `decisions.tsv` PUB-11, 27, 62; TST:79-82, 121-131; assembly.md:24; `script_format.js:134` | **Held, row by row.** Real errors in P1: a test of two editions before editions existed; a trial step that would let a format state a fixed fact of the old reader; PUB-11 misquoted without "or no story"; PUB-62 misquoted as all frames; a screenplay test that needed an Order table no step saved; a last step that tested neither house rules nor scripts. **Slightly overstated by Codex** on three rows: "cold paragraph" and "exclusion" are not at the lines cited, and P1 already had one discriminating edition test. | Accepted. Acceptance tests are now kept apart from regression evidence. | Section 6, every step; section 1.1 |
| 15 | Partly confirmed | FT:41, 46, 139, 145; guide 78-79, 102-106, 184, 185, 250, 292, 443, 458-461, 482-483, 647; `proposal/FOUR_BUNDLES.md:375-379` | **Held:** "section" collides with publication content in the formatting tasks; no ruled guide sentence needs the small "format"; D5 and G5 need explicit treatment; writing direction, binding side and authored line ends were dropped. **Disproved:** "six more files without the comic can miss hand placement entirely". The Magazine is placed by hand. The comic-only cases can be missed, and a comic page is now in the trial. **Narrowed:** "Change this section's style" is Codex's own wording, not a quotation. | Accepted: "format section" in full. One more line found that both missed: guide 250, the Package entry. | Sections 2.1 to 2.3; decision 5; step A1; section 8 |
| 16 | Confirmed | See the table of sources below | **Held:** each of Codex's seven vendor claims is supported, three of them from pages read directly. P1's comparisons that were wrong or unsupported: "change file form each major version and convert on open" (wrong for Word); "Final Draft has none" (it has text macros); "ship fixed kinds of project" (both save user templates); the Figma, Pandoc, "three hidden layers" and "little used" claims; "a PDF tag is the standard meaning" (custom tags are allowed if mapped). | Accepted. Every comparison in P2 is marked read or summary. Nothing rests on a forum, a ranking or a complaint count. | Section 7, "Other programs" in each decision; section 9 |

## Where I disagree with Codex

**Finding 1, the circle.** The strongest case for Codex: the text plan really does
make the third milestone depend on a saved setting, and the alpha plan itself says
how that fits your ruling "is not established". On those two lines alone it is an
open circle. The evidence points elsewhere because the same paragraph of the alpha
plan goes on to say that what type must save "gets its saved form after it is built",
and the rulings record shows that consequence was put to you with wrap settings
named. So the substance was answered on the day. What remains is a confirmation and
an edit to a step table.

**Finding 4, a version per surface.** The strongest case for Codex: each surface has
its own reader, and an old reader that meets new rows should refuse by name, which
needs something to check. But two of the surfaces it lists carry nothing on disk
that a version could guard: detached rows follow the journal's grammar and its
check, and the row fingerprints exist only in memory outside tests. A version for
each would be machinery with no reader to use it.

**Finding 5, the free name.** The strongest case for Codex: Record's code gives no
such policy, and nothing in Record stops a converted journal being appended to. That
is true of the code. But the policy is yours, not Record's, and it is written down
for the alpha with conversion named. The paper should say what is settled and ask
only about what follows the alpha.

**Finding 10, the poster.** The strongest case for Codex: the tracker puts object
changes at BM17, after the page slices, and a poster is nothing but an object on a
page. But BM17 moves existing code to a new home; it adds no ability. BM11's own
test already selects and moves artwork, six rows earlier.

**Finding 15, hand placement.** The strongest case for Codex: the comic is the
hardest hand-placed work, and a trial without it would miss tidying, attached
balloons and reading order. That part is right, and a comic page is now in the
trial. But the sentence as written said hand placement could be missed "entirely",
and the Magazine format is placed by hand throughout.

**Findings 6 and 9, remedies.** Not disagreements with the findings. Codex's
precedence order and its four cases are both adopted with changes, set out in the
table.

## Found by the checkers, and missed by both the first paper and Codex

Ordered by consequence.

1. **The Document brief already designs much of this.** `docs/briefs/DOCUMENT_BRIEF.md`,
   draft 5, proposes roles from a closed list (decision 16), styles with one basis
   and a stated order of answers (decision 17, Fmt 1 to 8), places in text and
   markers that carry anchors (decision 14, Txt 10), and three kinds of relation
   (Rel 1). Fmt 6 refuses deleting a style in use, against A's brief. Decision 39,
   ruled, lets only a sound state become an editable document, which blocks A's
   test of opening a file with a missing kind. P2: section 1.2, 3.4 to 3.6;
   decisions 6, 10, 11.
2. **The base style in saved issues is test data in another unit.** Every readable
   journal found carries a slanted, centred French Garamond named "Légende", sized
   in guide units, beside paragraph sizes in window counts. It comes from
   `crates/door/tests/fixtures/shared.bin`. "The base style is kept as it is" plus
   "reset" would apply it. P2: sections 1.1, 4.2; decision 14.
3. **Saving a converted file in place can leave it half converted.** The journal
   re-encodes the old document with the new encoder before comparing
   (`crates/record/src/publication_session/delta.rs:25-32`). P2: section 4.3.
4. **The code already extends rows without converting,** by optional tails and
   tagged groups (`crates/record/src/publication.rs:142-153`, `export.rs:152-171`),
   and the text plan expects it (CP:235). P2: section 4.3; decision 13.
5. **Record's brief proposes upgrading in the same file, with Undo stopping there**
   (RECORD_BRIEF.md, Upg 3 and 4). It conflicts with a free name and with keeping
   Undo. No ruling found. P2: section 4.3; decision 14.
6. **"An alpha file" is undefined.** Native Record is ruled for the alpha; the
   desktop saves journals. P2: section 4.1; decision 14.
7. **Every span states family, flags and colour,** so a style could not change them
   in old text; and no command changes the base style at all. P2: section 1.1.
8. **Each text Undo step is a whole VPUB file.** P2: sections 4.1, 4.2.
9. **Changing a page's format link promotes a generated page to Authored**
   (`crates/document/src/formats.rs:216-231`). P2: section 1.1; decision 7.
10. **Project-wide settings have no saved home.** P2: section 1.1; decision 12.
11. **Some collectors make content, not answers,** and a result called a "value"
    could feed formulas, which the grammar forbids. P2: sections 2.1, 3.2.
12. **The window already saves inline links** by origin and offset. P2: sections
    1.1, 4.2; decision 10.
13. **Paragraph rows and style rows number alignments differently,** from different
    starts, so a value copied across unchanged changes meaning. P2: section 4.2.
14. **More fixed geometry than P1 listed:** contents continuation pages, the
    imported-picture rectangle, the CAD detail size. P2: section 1.1; step F6.
15. **Package discovery depends on the embedded Tideline sample**
    (`desktop/src/book/package.rs:77-103`). P2: step F11; decision 17.
16. **The Duotone guard, a ruled alpha blocker, is still missing by code reading;**
    the Save As race is built and tested but not recorded against its alpha test.
    P2: step F8; section 9.
17. **Relayering and the third text milestone edit the same window files.** P2:
    Stage C.
18. **The Docket language already separates a role word from a per-paragraph style,
    and already uses `format` for the page link** (built in
    `crates/studio/src/code/parse.rs`). P2: sections 2.1, 2.3, 3.4.
19. **The deferral sentence P1 relied on is uncommitted text.** P2: section 1.2.
20. **New kinds and styles could collide with the last story's next frame number**
    unless numbered as page growth is (`desktop/src/book/native/ownership.rs:123-132`).
    P2: section 4.2.

## Sources for the "other programs" comparisons

"Read" means the page was fetched and read through the fetch tool. "Summary" means a
search result's summary of a vendor page; the page itself was not opened. Adobe's
help site and Final Draft's knowledge base refused the fetch tool.

| Fact used in P2 | Source | Mark |
|---|---|---|
| Word: compatibility mode; converts on request; layout may change | support.microsoft.com, "Converting documents to a newer format" | Read |
| Word: auto macros run by special name; macros in internet files blocked by default | learn.microsoft.com, "Auto Macros"; "Macros from the internet are blocked by default" | Read |
| Word: a bookmark stays with remaining text when part is deleted | support.microsoft.com, "Troubleshoot bookmarks" | Read |
| Word: sections carry orientation, headers, columns | support.microsoft.com, "Use section breaks" | Read |
| Word: `.dotx` cannot hold macros | support.microsoft.com, Open XML formats and extensions | Summary |
| Typst: template packages; exact version on import; set and show rules; heading element; labels on elements; sandboxed plugins | typst.app docs and changelog 0.11.0; github.com/typst/packages README | Read |
| HTML: elements carry meaning; class is the author's own tokens | html.spec.whatwg.org | Read |
| CSS: cascade order | w3.org, CSS Cascading and Inheritance Level 4 | Read |
| LaTeX: classes and packages | CTAN, `clsguide` | Read |
| QuarkXPress: Keep Changes or Delete Changes when a master is applied | quark.com, A Guide to QuarkXPress 2025 | Read |
| Vellum: one file for e-book and print | vellum.pub | Read |
| Atticus: a page included in e-book only or print only | atticus.io tutorial | Read |
| InDesign: export tagging per style; overrides and the plus sign; parent-item overrides and detach; delete-style replacement; alternate layouts; conditional text; text anchors as points; templates open untitled; document presets | helpx.adobe.com pages on each | Summary |
| Tagged PDF: custom structure types mapped to standard ones | pdfa.org, Tagged PDF Best Practice Guide | Summary |
| Scrivener: section types and section layouts; exported templates and compile formats; backup before a project upgrade | literatureandlatte.com blog and manual | Summary |
| FrameMaker: conditional text for several outputs | help.adobe.com | Summary |

Not established, and not used: what Word does to text when its style is deleted;
whether InDesign or Word keep an override equal to the style's value; that InDesign
opens an older file as an untitled copy; anything about Affinity Publisher, Figma
or Pandoc.

## What this record cannot vouch for

- No test passes or fails on this record's word. Nothing was run.
- The 495 journals are test output from build and worktree folders. John's own
  saved issues were not examined.
- The Document brief and Record's brief were read only where cited.
- The checkers used the plain-text copy of the Claude Doc.
- Each finding was checked by one agent, and its notes were read by the lead. The
  agents' quotations were not re-checked line by line before this record was
  written.

## The final check

A fresh agent, with no part in the above, then compared revision 2 against this
record and the order. It confirmed the sixteen verdicts against the checkers'
notes and found 37 problems in the paper: six rulings misstated or stretched, five
accepted corrections that had not reached the paper, thirteen build steps or tests
that did not work as written, and the rest wording and format. All were corrected
in the paper. Its notable catches: decision 7 offered as open something the
Document brief's ruled 9a already settles; no step built the format file; two
"acceptance tests" that pass today; and "nothing runs on import" given as ruled
when only reopening is. The corrections were not themselves re-checked by a
further agent.
