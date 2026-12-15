# Document: the ruling sheet

**Candidate ruling sheet for Document draft 5.** The owner ruled the shared questions below
on 2026-12-10. On 2026-12-11 the owner ruled decision 38 together with Record 1, decision 39,
decision 20 on formula arithmetic, decision 28d on direct ratio-to-decimal conversion,
decision 41 on formula and display rounding causes, decision 30 on display precision,
decision 47 on the spelling of shown values, decision 22e on replacing one placement's picture,
decision 22c on fixed source-space crop coordinates, decision 22d on replacement scope,
and decision 10f on shared asset bytes and independent sources.
[The independent opinion](../reviews/DOCUMENT_BRIEF_SECOND_OPINION_REPLY.md)
reviewed draft 4. [The revised brief](DOCUMENT_BRIEF.md) gives the resulting changes and worked
cases, with a finding-by-finding list in section 10. The proposals below can be ruled separately.
For example, 18 and 34 share one question about reading order. A decision on those does not settle
the save format or the other changes.

## Ruled already, on 2026-12-10

By `BRIEFS_RULING_SHEET.md`, whose question numbers are given. What the brief adds to each is
proposed, and has a line below where there is a choice in it.

| Question | Ruled | In the brief |
|---|---|---|
| 1 | Shape work builds the walk through nested levels; Document combines none | 25A |
| 2 | The counter stands beside the project's entry; no undo lowers it | 1, 2, 38, 39a |
| 3 | A fingerprint is Record's, by Verity's own SHA-256; Document is handed it | 22a |
| 5 | A branch no input reaches is `working_fault`, told apart by the part | 35a |
| 6 | A refusal carries the part, the name, what is in the way, and one sentence | 35a |
| 8 | An object in a line is set by its two stored offsets; the drop is the second | 36c |
| 9 | All a child page holds is kept and placed; past its edge it is drawn, unless set | 43 |
| 10 | Document answers a footnote's number, through a docket in reading order | 44 |
| 11, 12 | The first part needing a rounding cause proposes it for ruling and implements it then. Decision 41 settled the two step 2 names on 2026-12-11. | 41 |

## Which ones need the most thought

- **Decision 38 was ruled with Record 1 on 2026-12-11.** Document returns each change's
  earlier and new values and Record saves them. Decision 26 has a ruling on asset and page
  history. Dependency handling for arbitrary older targets remains a separate proposal.
- **Decision 39 was ruled on 2026-12-11.** Each write must fit the preceding working state.
  After the last write, check the whole document. Report every broken relationship found
  and keep the last valid document if the candidate fails.
  **Part (d) was amended on 2026-12-15.** Document may skip the whole check only when it can
  prove that the writes leave every rule true. Otherwise the whole check decides and reports.
  A loaded snapshot is always checked whole.
- **18 and 34.** To read paragraph P, a freestanding picture, then caption Q, keep the picture
  on the page and record its position after P. A split keeps the anchor on the first paragraph.
  A deleted anchor returns the picture to its place in the docket list.
- **14.** Moving a sentence with its footnote and inline equation as one edit remains open.
  **22e was ruled on 2026-12-11.** Only the selected placement is relinked.
- **3, 4, 28 and 30.** The proposed transform sequence is exact only for representable inputs.
  Some centre turns drift. Direct ratio-to-decimal rounding in Numbers avoids refusing a valid
  18-place result. A displayed loss carries the original rounding step even after a carry.
- **26 and 38.** A script storing a count or acting on a missing lookup may need a dependency
  on the whole document. Navigation alone creates no journal entry. A conservative dependency
  can block extra undos. Record and Door must share its meaning.
- **46.** The quotas count payload. Labels or a change carrying both versions of many large
  values can still exceed the encoded limit. Decide whether to accept an atomic refusal or
  give extension pieces separate writes.
- **The words are his.** Section 4.15 of the brief proposes 70 sentences, one for each published
  name, and he rewrites what he likes (35a).
- **Four reword a ruled rule,** so they need his word: 1 and 7 (D2), 13 (D1), and the other
  choice of 9a (D1). The other choice (c) of 6 is against N6, ruled 2026-12-10. Decision 41
  adds two names to the list of causes that N3, ruled, keeps in Numbers.
- **Decision 8 was ruled 2026-12-11.** All dockets are peers. Decision 9a concerns sharing reusable formats across them.
- **Decision 20 closed guide ruling 7 on 2026-12-11.** Formula types, conversions, display and
  reuse can now be settled on that basis.
- **Decisions 12e and 26 are what an author meets:** a reference left citing nothing, and an
  undo out of turn that is refused.
- **Five store things no card gives footing for:** hiding a repeated object (9c), the rule for
  a note (10e), merged cells (11c), an equation as a kind of object (25E), and the arc piece
  and the spline (32).
- **Decision 25L.** A flat synthetic trial checked 100,000 levels. Public operations, Undo
  and the product gate at 30, 60 and 180 seconds still need measurement.
- **Defaults he can let stand:** 15, 23, 35b, 37 and 42.

## Rule these first

Others hang on them: 1 before 2, 11b and 14. 8 before 9a. 11c before 11d. 19c before 29.
13 before 27. 25E before 33. 18 before 44b.

## The decisions

| # | Question | Recommended | The other choice |
|---|---|---|---|
| 1 | Lasting identities | **Ruled 2026-12-11.** Stored links use stable project-wide numbers. Reserve 0 for the project, 1 for its starting docket and 2 for its base style. | Settled |
| 2 | Identity after a copy, a move, an undo | **Ruled 2026-12-11.** Renaming, moving and regrouping preserve identities. Copies receive fresh numbers. Undo of deletion restores the original number. The counter never rewinds. | Settled |
| 3 | The order and exact reach of the six | Scale, slant, turn, translate. Expose inexact import and offer rounding only if allowed | Change the order or skew axis, or retain another representation for inexact input |
| 4 | The fixed point of a turn | Store the object's own origin. Successive centre turns can drift | Store a fixed point too |
| 5 | What stores a size (with 25C) | Frame, rectangle, ellipse, child page | Every object |
| 6 | One spelling of a mirror | Second ratio always above zero | Both kept; (c) is against N6 |
| 7 | Moving one facing page under a spanning image | **Ruled 2026-12-11.** Ask whether to take all, take the portion on that page, or clone. An even split defaults to the left page in the prompt. Both portions keep crops of one source. Highlight the original owner's portion for existing links by default and let the author switch. The split, link choice and page move take one Undo. | Settled for the split and its incoming placement links. |
| 8 | The first docket and the whole-project view | **Ruled 2026-12-11.** Docket 1 may be deleted once another exists. Its number stays spent. Derive the whole-project view from the peer dockets in order. | Settled |
| 9a | Sharing a page format | **Ruled 2026-12-11.** Pages in any docket may share, exclude, regroup or vary editable project formats. Preserve the untouched import as a hideable, read-only reference. The working definition governs the page. | Settled |
| 9b | A parent of a parent | **Provisionally ruled 2026-12-11.** Allow one optional parent per page and any finite chain. Refuse cycles and preserve the previous links. | Technical debt: revisit after the owner edits and reparents inherited artwork in the working editor. |
| 9c | What a page may change | Hide repeated objects | Also replace a repeated text |
| 9d | What repeats | Everything, text frames too | Shapes and pictures only |
| 10a | A line for guide section 9 | Document stores; placement work places | Leave it unsaid |
| 10b | A rule for the group | Members measured from the group | None offered |
| 10c | A rule for the table | The docket's; shown through frames | See 11a |
| 10d | A rule for the footnote | The docket's; made with its pointer | None offered |
| 10e | A rule for the note | One placement's; its target named | None offered |
| 10f | Shared bytes and independent sources | **Ruled 2026-12-11.** Store identical bytes once per project. Separate sources may share the asset and keep independent placement links. | Settled |
| 11a | Who owns a table | Its docket; frames show it | An object on one page |
| 11b | A cell's identity | It has one; found by row and column | Named by row and column only |
| 11c | Which cells may be merged | Store merges now. Protect both the cell and its paragraph if addressed. While covered, preserve them read-only | Allow addressed content to be hidden under a specified reading policy, or defer merges |
| 11d | Rows and merged blocks | Added inside, it grows; crossed, no delete | A delete shrinks it |
| 12a | A held thing | Goes with its holder | None that keeps it sound |
| 12b | A used thing | Its delete is refused | Refuse every delete of what is used |
| 12c | Citation of a deleted pointer, group or relation | Remove every relation ending at a removed thing, including another removed relation. Preserve links to surviving things | Narrow which things may be cited |
| 12d | An entry in a list | Goes when what it names goes | None that keeps it sound |
| 12e | A reference whose target is deleted | Stays, flagged | The target cannot be deleted |
| 13 | Text and its frames (rewords D1; 25B) | Several texts; text outlives frames | Goes with one |
| 14 | How text moves | Keep paragraphs of items. A move within one docket carries marked items, pointers, inline objects and footnotes under their existing identities | Defer rich moves to the clipboard, or store one string per story |
| 15 | Typing at a mark's edge (default) | Takes the marks before it | Comes out plain |
| 16 | Roles | Closed lists; a run's role is a mark | Read from the style; open lists |
| 17 | Styles | One base style; one order of answers | No base style |
| 18 | Reading order, with 34 | Author may position a listed figure or table after a particular paragraph of a listed story. Use docket order for ties | Keep only whole-story entries, or derive order from page positions |
| 19b | A value's types | Six | Numbers and text only |
| 19c | The power of ten | Always stored, beside the decimal | Widen N8, which is ruled |
| 20 | Arithmetic for step 2 formulas (guide ruling 7, 25D) | **Ruled 2026-12-11.** Use whole numbers, exact ratios and decimals. Round only where the formula asks for it. Defer roots, fractional powers, sine and logarithms. | Settled |
| 21 | Page numbers and the like (25H) | Worked out, never stored | Stored |
| 22c | A crop | **Ruled 2026-12-11.** Store a box in whole Verity units from the natural source's top-left corner. Keep those distances wherever the box fits. | Settled |
| 22d | Which pictures to replace | **Ruled 2026-12-11.** Ask each time by default. The author can remember or change “Just this picture” or “All placements” and return to asking. Either scope uses the same crop rule, flags missing note targets and takes one Undo. | Settled |
| 22e | Replace a picture in one placement | **Ruled 2026-12-11.** Keep the placement, transform, notes and relations. Keep, trim or reset its crop to fit the replacement. Report the crop outcome and missing note targets. Undo restores the exact old source and crop. | Settled |
| 23 | Limits (defaults), and their names | The table's 19 rows | Any row changed |
| 25E | The equation | A kind of object; source unread | A core structure; or wait |
| 25F | What a formula is written in | A structure of Verity's own | A grammar; a script language |
| 25G | Extension data's label | Two names; on any thing (widens D8) | On objects only |
| 25H | A rendition | Paths, text, pictures; no stored size | With a stored size |
| 25I | A synthetic docket's split | Never saved | The author sets it |
| 25L | The depth of nesting | No limit; tests nest 100,000 | A fixed limit |
| 26 | Asset and page Undo | **Scope ruled 2026-12-11.** Walk the selected asset or page history backwards in whole-document journal order. Each view refers to the same underlying commands. | Dependency handling for arbitrary older targets remains a separate proposal. |
| 27a | What can be copied | Objects only | Pages, styles, values too |
| 27b | What a copy gets | All but identity, anchor, lists | A copied frame joins its text |
| 28a | A formula's types | No type changes unsaid | Types that widen |
| 28d | Convert a ratio to a decimal | **Ruled 2026-12-11 for step 2.** Numbers rounds the ratio once at the places and in the direction the formula requests. | Settled |
| 28b | The order a formula is worked in | From the left | From the right |
| 28c | Choose | Works only the side chosen | Works both |
| 29 | The power of ten in arithmetic | Add needs equal powers | Lower power unasked; shown only |
| 30 | Showing and its loss | **Ruled 2026-12-11.** Each pointer chooses as stored, decimal places or significant figures. Decimal places apply to the coefficient. Keep each loss in its original rounding step. | Settled |
| 31 | What a new project starts with | The caller states all of it | Defaults in Document |
| 32 | What a curve stores | Five kinds of piece; no arc object | Spline, or arc too, at step 12 |
| 33 | A frame in a line; loops | May show text; any loop refused | Shows nothing at step 2 |
| 34 | What a reading order may list | Texts, tables and objects on run pages. Position a listed object or table after a paragraph as in 18 | Also list objects on parent pages |
| 35a | What is in the way; the sentences | A thing, a limit or nothing; 4.15 | His own words |
| 35b | Fixed names, three lists (default) | One name a cause; higher row wins | Fewer, wider |
| 36a | Where a number sits | Nearest page above; a line in units | A line takes a page's grid |
| 36b | Moving between grids | Refused at step 2 | Convert on the move |
| 36c | What an object's offsets in a line carry | Its own origin; plus is down | Its bottom edge |
| 37 | Names (default) | Fixed lists; compared exactly | Unicode's normalising |
| 38 | What a change hands back (Record 1) | **Ruled 2026-12-11.** Save the earlier and new values for each change. The dependency policy for stored results remains open under Record 8d. | Settled |
| 39 | When does a loaded or edited state become a document? | **Ruled 2026-12-11.** Check each write against its earlier value. Validate the whole state after the last write. Report every broken relationship and retain the last valid document on failure. **Part (d) amended 2026-12-15.** Document may instead prove that the writes leave every rule true. A loaded snapshot is always checked whole. | Settled |
| 39 / Fig 1 | Duplicate asset fingerprint in a saved state | **Ruled 2026-12-11.** Publish `bytes_already_held`, report both asset identities in ascending order and keep the last valid document. | Settled |
| 40 | A formula's answers while working | Kept for one asking | Kept between askings |
| 41 | Why a value was rounded | **Ruled 2026-12-11.** Use `formula` for a rounding ordered in the formula and `shown` for a display rounding. Report both in order when both occur. | Settled |
| 42 | Four closed lists (defaults) | As the brief lists them | A shorter list at step 2 |
| 43a | Where a child page's edge is | The box of its own size | An edge apart from its size |
| 43c | What the edge setting bears on | Drawing and writing out only | Also what is read |
| 44a | A footnote inside a footnote | Counted after the texts' and tables' | Right after its own |
| 44b | A footnote in a text not listed | No number; refused by name | Counted after the listed |
| 45a | What later briefs ask Document to store | Each at its step, with that brief | Some now |
| 45b | A figure's number, its figure deleted | The pointer stays; no number | No delete |
| 46 | Extension data and encoded size | 16 MiB payload per thing, 512 MiB per project. Record checks both actual encoded sizes | Change the quotas, or give extension data separate writes |
| 47 | Who spells a shown value? | **Ruled 2026-12-11.** From step 2 Document supplies one spelling for the page, scripts and XHTML. It returns scalar spelling and visible text separately. | Settled |

**Wording, with no other choice offered:** 19a ("unit of measure" for C2's "unit"); 19d (unit,
uncertainty and figures are three separate fields); 22b (a source's natural size is in units,
fixed on the way in); 25J (lines for "object", "child" and "description" in section 2).

**Pointers, not decisions:** 24 lists the guide wording that would follow; 25D is answered in
20; 25K is wording this brief already keeps. 25B is answered in 13 and 14, and 25C in 5.

## Where it meets other briefs

- **Numbers.** Decisions 28d and 41 settle direct ratio conversion and the two rounding
  causes, `formula` and `shown`, for step 2.
- **Record.** Decision 38 is settled with Record 1. E1 must spell both identities of a positioned entry,
  and Record must distinguish a whole-document dependency from a write to entry 0. Owner choices
  on recovery and the capacity of a snapshot belong in Record's ruling sheet.
- **Door and the script host.** Expose the added public operations and positioned reading order.
  For a script that writes, carry dependencies that could have influenced the result, including
  control flow. Read-only browsing creates no record.
- **Placement, the exporters and the seam.** Use Document's one reading-order walk, footnote
  count and shared value spelling (decision 47). The folded paragraph boundary and ties
  need the same results on the page and in XHTML. An inexact dissolve or import needs an
  explicit answer from the owning part.

## What follows a ruling

1. The lead writes each ruling into the brief and the guide, with the date. Decision 24 lists
   the guide wording that would follow; the brief writer may not edit the guide.
2. Section 1 of the brief shrinks to the rulings, and the reasons move to a file beside it,
   so the builders' sections stand on their own.
3. The planner fixes the part's public interface, the task list, and the table of every kind
   of thing with its own values and lists. The agreement check runs (W2).
4. The case writer and the builder start, each apart from the other.
5. The measurer times the large cases at the first build. A case that does not fit a gate's
   budget comes back to the owner (B3).
