# D14 · A plain HTML copy of a page

**Proposal for author review · 18 December 2026.** The first D14 implementation works on Docket properties and commands. This proposal describes a later consumer of their results. It adds no requirement for C8b, the native editor or the four-page alpha.

## What an author could do

Place two pictures. Give the second a 5 mm gap from the first and lock the link. Open **Page HTML** beside the Docket. Resize the first picture from 90 × 60 mm to 60 × 40 mm, keeping its left edge at 10 mm. The second picture moves from 105 mm to 75 mm. The Docket still shows the relationship. The HTML shows where the two pictures ended up.

| Docket draft | Page HTML at this revision |
|---|---|
| A has `left: 10mm` and `width: 60mm` with proportions kept | `left:10mm; top:20mm; width:60mm; height:40mm` |
| B has `left: 5mm right of @a locked` | `left:75mm; top:20mm; width:30mm; height:40mm` |

**Copy HTML** copies the selected permitted content. **Export page** writes a detached copy. Editing that file elsewhere cannot change the original. Offer **Keep a copy updated** separately for a chosen destination. Show the last published revision and whether the copy is current. A document can always work without an HTML file.

## One accepted change, several views

1. A button, gesture, Docket edit or reviewed command produces one checked change. Studio previews the effects and the existing history path accepts or refuses it.
2. Resolve placement and layout once. Give each output the same revision, page order, visible frame bounds, source crop, transforms, stacking order, measured text ranges, captions, styles and allowed assets. Preserve logical reading order separately. Never recover authored measurements from screen pixels. Old page counts need an explicit scale before producing physical dimensions.
3. While a preview is open, refresh affected pages in memory when their layout settles. Coalesce successive drags. Include pages affected by story flow, shared styles and linked objects. Discard work completed for an older revision. A canceled draft leaves the saved copy untouched.
4. For an opt-in linked export, update after a successful document save. Prepare the complete replacement privately. Recheck the destination and decline to overwrite an external edit. Retain the last complete output on cancellation or failure and show **Copy out of date** with a retry. An export failure cannot undo a successful document save. Export no journal, private paths, drafts, hidden text, source formulas, image metadata or pixels outside the published crop. Avoid automatic plain copies for private documents.

The default fixed page is script-free. Use authored reading order in the markup and page coordinates in the styles. Put text in headings, paragraphs and captions where possible. Give diagrams and figures text alternatives. Include only vetted local resources or embed the visible rendition. Handle fonts and permitted embedding explicitly. If different text metrics change a line break, flag the mismatch or offer a fixed drawing with equivalent readable text. For precise typography, compare the settled lines and the actual result before claiming fidelity.

## Where each part belongs

| Work | First useful test | Relative effort |
|---|---|---|
| Existing reading edition | [Reading output](../../desktop/src/book/reading.rs) reads a linked story once at its first visible frame. [Publication](../../desktop/src/book/publication.rs) writes a reading XHTML file and an EPUB. Keep this reflowable option. | Already present |
| Fixed page excerpt | Reuse D14's resolved placement facts for two rectangles, two images and their captions. Test the [five resize choices](DOCKET_PAGE_DESIGN_2026-12-18.md#what-changes-when-i-edit-width) without writing files in Studio. | Small, once the results are available |
| Full fixed pages | Connect settled placement and text ranges in steps 8–11 to the export work at steps 13–15. Test crops, overlapping objects, wrapping, bidirectional text, page boundaries, accessible order and fallback fonts. | Substantial |
| Author-entered HTML | Offer a separate explicit HTML fragment editor with a small documented set of text elements. Preview the corresponding typed changes before Apply. | Separate import and editing work |

## Writing HTML inside the Docket

Keep three modes distinct. The generated view is read-only with Copy. **Edit detached copy** works on a separate document. **Import HTML fragment** targets a selected story or caption and could initially support paragraphs, emphasis, strong text and line breaks. Show unsupported markup with its location and leave the draft intact. Use an inert parser and a documented allowlist. Never execute pasted scripts, load remote resources, treat ordinary prose as markup or infer relationships from matching coordinates. Keep the current grammar and dependencies unchanged during D14.

If a future editable HTML inspector changes B's left position to 80 mm, show **Change gap to 10 mm** and **Detach at 80 mm**. Require explicit unlocking first. Refuse a stale selection. Accepted edits use the same commands and one Undo as a visual edit. Importing a whole independently edited webpage is a different feature.

## Acceptance examples

- Check B's left edge at 75, 75, 105, 75 and 90 mm in the five cases. Read back the emitted values independently. Check a rotated case once the edge convention is defined.
- Wrap a single story around the caption across frames. Compare the visible text on each page with measured ranges. Read the complete story once in the reading edition. Check missing fonts, overset, and a caption growing from two to three lines.
- Verify one accepted edit, cancel, Undo, Redo, save, reopen, a failed export, a changed destination and a stale background result. Opening the copy offline must need neither Verity nor the source document.
- Verify that only the selected visible material leaves the document. Inspect real image bytes, alternative text and exported metadata. A CSS crop alone still carries the original picture.
