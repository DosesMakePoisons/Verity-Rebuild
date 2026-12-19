# Page design in Docket

**Working proposal for author trials · 18 December 2026**

A reader should be able to predict what will happen when a number changes. The shortest useful input is a single value in the selected field. The editor shows what it means, what it follows, and what else it affects. A person can work visually throughout.

These are candidate additions to the [version 1 grammar](DOCKET_GRAMMAR_2026-12-18.md). [D11](D11_NATIVE_DOCKET_2026-12-18.md) and [D12](D12_NATIVE_LAYOUT_AND_SERIES_2026-12-18.md) define the current native subset. [D13](D13_CONTRACTION_AND_MEASUREMENT_2026-12-18.md) starts testing physical lengths and paper sizes in the Studio reader. Preserve existing Docket files. Test wording before promoting any spelling to the grammar or saving new fields.

## Start with the object

Choose a picture from Assets and drag it onto the page. Its Docket opens at the corresponding image. When the picture moves, the block gains a light tint and the changing value appears in gray with an underline. Select the width and the page outlines the two matching edges. Click the caption’s gap and the page measures from the bottom of the picture to the top of the caption.

```text
page @harbor {
  size: 8.5in x 11in

  border {
    repeat: @diamond
    gap: 5mm
    inset: 7mm
  }

  image @cove {
    asset: @picture1
    description: "A lighthouse above a sheltered cove"
    left: 25mm
    top: 84mm
    width: 78mm
    resize: proportional
    wrap: around
    wrap-gap: 4mm

    caption {
      text [The light at Shelter Cove]
      width: match image locked
      place: 10mm below image
      max-lines: 2
      background: light blue
      background-opacity: 50%
      font: "Times New Roman"
      font-size: 9pt
      style: bold, italic
    }
  }
}
```

The asset picker offers a thumbnail, a friendly name and where it is used. `@picture1` is the shared artwork. `@cove` is this placement. Two placements of one asset have different crops, geometry, locks, captions and descriptions. Moving one cannot move the other. Show **Image 2** for navigation only. Type `image` to place a picture, use `figure` for the numbered publication role, and use `asset` to choose the resource. Both picture forms use the same placement controls. Reserve internal IDs for inspection and round trips. Resolve a typed name once to its identity, then keep the link through rename and reorder. A missing or ambiguous name opens a choice with previews.

## Make punctuation predictable

| Form | Meaning | Example |
|---|---|---|
| `:` | Name a property on the object I am editing | `top: 25mm` or `width: match image` |
| `=` | Define a named input or calculation | `value @gap = 5mm` or `formula @inset = @gap * 2` |
| `-` | Join the words of one property or handle | `font-size`, `wrap-gap`, `@front-cover` |
| `.` | Look inside a named thing, or separate decimal digits | `@cove.width`, `@results.speed`, `8.5in` |
| `@` | Refer to something named | `asset: @picture1` |
| `#` | Inspect a stable ID or specify a hex color | `#p12`, `#ADD8E6` |
| `,` | Combine independent choices in a list | `style: bold, italic` |
| `{ }` and `[ ]` | Group properties and enclose written content | `caption { text [North shore] }` |
| `" "` | Protect a literal name | `font: "Times New Roman"` |

Read a property as “has” and a definition as “is defined as.” A property can follow a named value, as in `gap: @gap`. Use spaces around subtraction, as in `@page-width - @inset`. Use `and` in a condition. In a style list suggest a comma when someone types `&`. Keep `&` literal in prose. A table cell may still use the existing spreadsheet cue. Within a conditional expression `=` retains its comparison meaning.

Keep simple properties short. Accept `font size`, `font-size`, `font_size`, `FontSize` and `Font Size` as completion searches for one field. Show `font-size` on insertion. Suggest `italic` for “italics” and `gap` for “gap-pattern” in a border. A suggestion takes an explicit acceptance. Leave names, prose, formulas and old spellings untouched. Keep the old header keywords and IDs available in the original dialect. Distinguish a suggested edit from syntax that the parser accepts.

## Hints belong to the editor

Hints appear in a separate, muted column. They never become part of copied source, search results, the journal, the story, or the printed page. Accepting a suggested rewrite is an explicit source edit. Show the most useful hint on the current line, with details available by keyboard. Pin an unresolved warning next to the object even when folded. Use words, icons and an accessible description along with color. Announce the settled result once, avoiding chatter during a drag.

| Author enters | Editor shows | Meaning |
|---|---|---|
| `size: 8.5inch x 11inch` | US Letter · 215.9 × 279.4 mm | Exact equivalence |
| `size: 8.5"x 11"` | US Letter · Use `8.5in x 11in` | Offer a spacing and inch-mark correction only in a size field. Accept the rewrite explicitly. |
| `size: 210mmx297mm` | A4 · Use `210mm x 297mm` | Highlight the missing spaces. Leave the typed digits alone. |
| `size: A4` | 210 × 297 mm · ≈ 8.2677 × 11.6929 in | Exact preset, abbreviated display |
| `size: 297mm × 210mm` | A4 · landscape | Orientation shown separately |
| `size: 210mm x 296.9mm` | Custom · 0.1 mm shorter than A4 | Offer **Use A4**. Never silently snap. |
| `left: 25 mm` | From left of page · ≈ 0.9843 in | Reference edge plus conversion |
| `top: 25cm` | 250 mm · 29.4 mm left below this edge on Letter | Legal input. Check the actual image and caption together. |
| `gap: 5mm` | ≈ 0.1969 in | Only the displayed conversion is abbreviated |
| `font-size: 9` | 9 pt · using the font-size default | Show the inferred unit before acceptance |
| `width: match image` | Follows @cove · 78 mm | Offer **Use current width** to detach |
| `top: 0.00001mm` | Rounded to 1 grid step · 0.44 step smaller | Placement changes. Expose exact loss and direction. |
| `opacity: 150%` | Enter 0% to 100% | An invalid edit stays private |

**Units.** Teach `mm`, `cm`, `in` and `pt`. Try aliases `inch` and `inches`, spaces between number and unit, and `x` or `×` between dimensions. Accept preset names such as Letter, US Letter and A4 in the size field. Bare page distances require a visible project unit or an explicit choice. A percent must name or inherit an unambiguous reference. Physical lengths and data units such as m/s use separate typed readers. Keep the typed number, trailing places, unit and source range even when another display unit is selected.

[Numbers](../../crates/numbers/src/measure.rs) gives one inch, 25.4 mm and 72 pt exactly 3,657,600 steps. One mm is 144,000 steps. Convert centimeters by an exact factor of ten. Keep the [named rounding and loss](../BUILD_GUIDE.md#4-numbers) when an input falls between steps. Preserve exact values for layout through successive unit switches. A rounded hint must never be read back as the next input. Use precise dimensions for preset recognition before rounding. Distinguish a rounded calculation, a rounded placement and a rounded display. Refuse unrepresentable arithmetic and lossy operations on a protected exact measurement.

**Neighbors.** Compare with the preceding and following visible authored pages in the same section, skipping generated parity blanks. Compare physical trim dimensions and orientation separately from margin, bleed, zoom and facing side. When both neighbors agree, say “Page 3 is Letter. Pages 2 and 4 use A4.” When they differ, identify each side. At an end, mention only the available neighbor. Do not warn if there is no comparable page. Offer **Match previous**, **Match next** or **Keep custom size**. Preview reflow and affected anchored objects before applying. An intentional foldout can keep its size. Recheck the decision when the size or its neighbors change. Never resize neighboring pages as a side effect.

## Placement is a relationship

- **Reference edge.** `left: 25mm` puts the left edge of the image 25 mm from the left page trim. `top: 25cm` uses the top trim. In a placement field, “25 mm from left” and “25 cm from top” can be suggested as these two properties. Show “of page” in gray. Make other anchors explicit, such as `left: 5mm from margin`. Offer inside and outside for facing pages. Show the resolved physical side. Reject conflicting constraints, such as fixed left, right and width when none is allowed to adapt.
- **Dynamic sizing.** Keep an image’s aspect ratio when only width is supplied. Distinguish resizing the frame from cropping or fitting its content. A drag can adjust an offset. It cannot silently break a formula or detach a linked width. Offer **Edit input** or **Use current value**. Preview the dependent changes and reject circular links.
- **Caption.** In a nested caption, “image” means its parent placement. Below attaches caption top to image bottom, above attaches bottom to top, left attaches right to left and right attaches left to right. Positive distance is the clear gap. Along the shared edge align starts unless specified. Match width stays a live horizontal size link. Offer match height for a side caption. Moving the image moves the caption. Reflow text after a resize. Use the measured caption extent for fit and wrap. An inherited caption is a single semantic caption in reading order.
- **Color.** `color` controls text. `background` fills the box. `background-opacity` fades only that fill. `opacity` fades the whole selected object including text. Show a swatch, canonical color and resolved opacity. Preview “light blue” as a named swatch with its color space. Ask when a document swatch and a built-in color share the name. Offer a font fallback visibly before substitution.
- **Decorative borders.** Start with a solid stroke or one repeated asset along an inset rectangle. The gap measures edge to edge. For a 100 mm run and 10 mm tiles with 5 mm gaps, seven tiles fit exactly. For 104 mm, center those seven with 2 mm clear at each end. Preserve the motif size and requested gap. Reserve corners once, report leftover space, and warn when nothing fits. Later add independent corners, alternating motifs, rotation with the edge, mirrored sides, open paths and two-dimensional tessellations with separate row and column gaps, stagger and clipping. Distinguish **Repeat along edge** from **Tile area**. Decorative marks stay out of reading order. Reuse one asset and a bounded repeat instruction. Avoid thousands of independent page objects.

## What changes when I edit width?

The default for a new picture or shape is **Keep proportions**. The dimension edited most recently drives the other, using the exact ratio of the visible box at the start of the gesture. Preserve the original asset and the current crop. A caption or text frame normally reflows when its width changes. Its type stays the same size. Changing a frame and changing the artwork inside it are separate controls.

For the first trial, put a 90 × 60 mm picture at 10 mm from the left edge. Its right edge is at 100 mm. Set the width to 60 mm. The faint outline shows the old box. Only the author's choice changes which edges move.

| Button or handle | Proposed Docket instruction | Visible size | Result on the page |
|---|---|---|---|
| Keep proportions | `resize: proportional` (default) | 60 × 40 mm | Whole picture, same proportions. Left edge stays at 10 mm. |
| Stretch or compress | `resize: stretch` | 60 × 60 mm | Whole picture, compressed horizontally. Left edge stays at 10 mm. |
| Crop from left | `resize: crop left` | 60 × 60 mm | Hide 30 mm at the left. Visible edges are 40 and 100 mm. |
| Crop from right | `resize: crop right` | 60 × 60 mm | Hide 30 mm at the right. Visible edges are 10 and 70 mm. |
| Crop both sides | `resize: crop both sides` | 60 × 60 mm | Hide 15 mm at each side. Visible edges are 25 and 85 mm. |

For a typed size, keep the top left fixed unless the author chose another anchor or a crop edge. A dragged handle fixes its opposite edge or corner. Preview the anchor. Editing height works in reverse, with top, bottom or both for a crop. Allow unequal trims through individual crop handles. Store the resulting crop in the placement's source coordinates. Reopening or reapplying the same size must never take a second bite out of the picture. Widening a crop reveals available source content. Stop at the source boundary and offer a separate fit or scale choice.

Show the coupled dimension in muted text as the author types. When changing height to 40 mm, show **Width follows · 60 mm**. If width is a locked 90 mm, explain **Height 40 mm would change locked width to 60 mm**. Offer a vertical crop, vertical compression or explicit unlock. A locked left edge rules out cropping from the left in this example. Do the same check for formulas, parent locks and linked fields. Never silently switch resize modes. When both requested dimensions conflict with the ratio, keep the draft and offer the same choices.

## Caption fit in both directions

| Author chooses | What the editor measures or offers |
|---|---|
| **Maximum lines** · `max-lines: 2` | Use up to two lines. A short caption occupies one. |
| **Reserve lines** · `reserve-lines: 2` | Allocate space for two lines even when the text uses one. Show overflow beyond that box. |
| **Fit text** · automatic height | Grow or shrink the box with the measured text. Show how many lines it uses. |
| **Find a size that fits** | Given a width, line limit and minimum readable size, preview the largest tested type size that fits. Apply only on request. |

Treat these line controls as alternatives. A fixed box height can also limit the available room. Use the actual shaped lines, font, leading, padding, paragraph spacing and available width. Check horizontal overflow and clipped glyphs even when the line count fits. A locked size or linked width stays protected. Do not shrink the type, clip the text or rewrite a link to make a warning disappear.

For a reproducible trial, pin a font and a passage whose measured line count changes from two at 7 pt to three at 8 pt at the same width. At 8 pt show **Caption needs 3 lines · limit 2** at both the caption and the Docket field. Keep all the words accessible. Offer **Allow 3 lines**, **Edit text**, **Widen** or **Try 7 pt** when available. Preview effects on the parent, neighboring objects and story. Returning to 7 pt clears the warning only after remeasurement. Report any remaining overset in the publication check.

## Thirds, spacing and overlap

**Choose an area.** Try `horizontal: right third of page` and `vertical: bottom third of page`. Offer the equivalent **3 of 3** in a row or column picker. In a placement field, `3/3rd` opens a choice of the last column or the last row when the axis is unknown. In arithmetic, `3/3` still equals one. Label the reference area (trim, margins or frame). Offer start, center and end alignment inside it. Center by default for this trial. Keep the object size unless **Fill area** is explicitly chosen. If it does not fit, show the excess and offer alternatives. Preserve the relationship after a page resize.

On an A4 page 210 mm wide, the right third extends from 140 to 210 mm. A centered 40 mm picture starts at 155 mm. A 90 mm picture exceeds the region by 20 mm. Compute boundaries from the original span before rounding to avoid gaps between thirds.

**Keep a gap.** Select two placements, choose **Keep gap**, then pick which one follows. The proposed source lives on the follower. This example keeps B's left edge 5 mm beyond A's visible right edge. B can still move vertically.

```text
image @a {
  left: 10mm
  top: 20mm
  width: 90mm
}
image @b {
  left: 5mm right of @a locked
  top: 20mm
  width: 30mm
}
```

B starts at 105 mm. The five resize choices above move B to **75, 75, 105, 75 and 90 mm**, respectively. Measure the visible placement edges, even when two placements use the same source asset. Reserve a separate choice for spacing from a caption or group. For rotated or irregular outlines, show the chosen bounds before linking.

- **Set gap once** writes the resulting position. **Keep gap** follows A. **Lock** protects the relationship and the 5 mm value. **Freeze here** replaces an unlocked link with the current position. These are four distinct choices.
- Dragging B horizontally edits an unlocked gap. For a locked gap, offer to move the pair or unlock the link. Moving the pair changes A once. A vertical drag on B preserves its horizontal link. Explain conflicts before applying anything.
- Reject a circular dependency or two incompatible horizontal constraints. A missing target stays unresolved. Retain the original identity on rename or reorder. Never bind to another object with the same displayed name.

**Overlap and text flow.** Highlight collisions during a drag. For overlapping artwork offer **Bring forward**, **Send backward**, **Bring to front** and **Send to back** within the selected stacking context. A move never silently changes stacking or reading order. Offer **Allow overlap** for an intentional overlay. Reordering changes which object is visible. It does not move either object or clear a text-wrap rule.

For a new foreground picture in the trial, suggest **Wrap around** with a visible gap. Retain an existing object's wrap choice. With wrapping enabled, move the picture and caption as one attachment and supply both measured obstacles to story layout. Exclude the caption's own text from its parent's wrap. Recompute the old and new regions, following frames, folded story previews and any overset. With wrapping off, flag obscured text and offer **Wrap around** or **Keep overlay**. Changing the stacking order alone must never enable or disable wrapping.

## Locks that explain what is protected

Use the same lock action on the canvas, in the Docket and by keyboard. Put a padlock at the end of a protected line. Give it a readable name such as “Left position locked. Unlock.” The source equivalent is `left: 25mm locked`. Keep `#` for IDs and color. A lock applies to a named field or a stable selection, never a line number.

| Selected scope | Source form | What stays fixed |
|---|---|---|
| Property | `width: 78mm locked` | The width. Resizing another edge is allowed if width remains fixed. |
| Relationship | `width: match image locked` | The instruction to follow the image. The resulting width may change. |
| Caption field | `max-lines: 2 locked` | The limit. Text and other unlocked fields remain editable. |
| Placement | `lock: position` | Its anchor and offsets. Size, appearance and content remain editable. |
| Frame | `lock: geometry` | Position, size and transform. Its story can still flow. |
| Story or object content | `lock: content` | Text, asset assignment or data. Its appearance and placement remain editable. |
| Object or group | `lock: all` | Authored object fields, deletion and group membership. Protect descendants through their ancestor. |

A multi-selection applies the chosen lock to each selected object in one reversible change. Preserve previous individual locks. Show **Mixed** for a mixed selection. Allow selection, inspection, copying and explicit unlocking while locked. Report an inherited lock at its owner. Never use a lock to express permissions. Pasting a replacement block, editing a style or using a script must respect the same checks as dragging. History restores prior locks with the change.

A lock protects the authored instruction. A locked `width: match image` continues to follow the image. Say “Link locked · width follows @cove.” To hold the measured width, offer **Freeze at 78 mm** as a separate explicit change that replaces the link with a literal. Likewise a locked frame can show different story text after reflow. If a requested operation would rewrite protected fields, explain which ones and reject the group unless the author explicitly chooses a smaller scope.

## One operation for each publishing action

An author can discover an operation by its button, find it by name, use a keyboard shortcut, edit the Docket or eventually invoke it in a reviewed script. Give each operation one definition of valid targets, inputs, dependencies, locks, preview, refusal and undo behavior. The inspector can show **What will change?** before applying it. Use the existing vocabulary for labels and search terms.

| Author's intent | Button or gesture | Docket or command | What persists |
|---|---|---|---|
| Keep or change proportions | Chain beside width and height | `resize: proportional` or `resize: stretch` | Size, resize behavior and anchor |
| Trim a placement | Crop handle | `resize: crop right` and a new width | Visible frame and source crop |
| Protect one field | Padlock beside the field | Append `locked` to that field | The protected instruction |
| Keep two pictures apart | Select both and choose Keep gap | `left: 5mm right of @a locked` | Target identity, edge, distance and lock |
| Limit a caption | Maximum lines | `max-lines: 2` | Limit and complete caption text |
| Move an image one level | Bring forward | Run **Bring forward** once on the selection | Resulting stack order |
| Flow around a picture | Wrap around | `wrap: around` and `wrap-gap: 4mm` | Flow rule and clearance |
| Check how much fits | Inspect caption | Ask for measured lines and overflow | Nothing. The answer belongs to this layout. |

Separate properties that remain true, one-time actions and questions about the current layout. Reopening a file never reruns **Bring forward**, a crop gesture or a script. Selecting a button can reveal its Docket equivalent or command name. Keep commands that require selection or a live layout out of automatic document evaluation.

For a wording trial, compare typing `width: 60mm` on A with the script instruction `set @a.width to 60mm`. Both must use A's current resize mode and lock checks. Try `bring @a forward` for a one-time command and `lines(@a.caption)` for a read-only question. The latter two are candidate spellings for later work. A line count requires a settled layout and cannot drive the same caption's layout in a formula. Preserve the [first script's narrow scope](DOCKET_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md#when-to-build-each-piece).

For every supported action, preview the source edits and all affected objects on a private revision. Tint the active block, underline the changing value and outline followers. State the reason for a skipped or blocked choice in words. Escape discards the entire preview. Apply checks the revision and locks again, then records one change for the full edit. Undo and Redo must restore the same crop, links, locks, order and story flow after reopening. Keep status text, suggestions and computed previews out of the stored source.

## One story, many windows

Write the story once. Reference that story in every linked frame. Preserve the source continuously across pages, spreads, columns, hard breaks and empty frames.

```text
story @crossing {
  text [The tide had turned by the time we reached the harbor.]
}

frame @third at (20mm, 55mm) size (170mm, 190mm) {
  story: @crossing
  next: @fourth
}
```

A folded frame displays an excerpt from its current layout. An example of the editor display for a longer story follows.

```text
▸ Flowing story · @crossing · Frame 3 of 5 · Page 3
  “The tide had turned … along the shore.”
  Wrap around @cove and caption · 4 mm clear
  Previous frame   Open story here   Next frame
```

1. Derive the excerpt from the exact laid-out range of this frame at the displayed revision. Use the first visible phrase and the last visible phrase with an ellipsis only when content was omitted. Preserve soft breaks, whitespace, grapheme boundaries and both caret occurrences at a shared byte. Automatic hyphens and page furniture never get inserted into source prose.
2. Selecting a frame highlights its range in the one story. Opening the folded preview reveals that range with surrounding context. Selecting prose highlights every affected frame. Editing either view changes the same story once. Keep the caret tied to its text when the boundary moves. Folding is a local view preference.
3. Show an empty frame as **Waiting for text**. At the final frame show overflow separately, including the first unplaced words and a navigation action. Never put overset words in the visible excerpt. The reading edition emits the story once.
4. Opt in to wrapping for each piece of furniture. Outline its actual exclusion and name the cause, such as “Photo and caption leave 4 mm here.” Distinguish text wrapping within a fixed box from an instruction to move the box. Default decorations to wrap off. Permit rectangular clearance first. Add contours and multi-run lines after separate comparisons. Repeated page furniture must resolve to its source and its current occurrence.
5. Moving, rotating, removing or changing furniture invalidates affected line bands, including earlier keeps. Recompute both old and new occupied areas, downstream frames, overset, excerpts and selection. Use the same proposed layout for preview and canvas. Mark a pending measurement as updating. Never present last revision’s excerpt as current. Commit once on release or restore every previous range on Cancel.

## A vocabulary authors can discover

Maintain one vocabulary for completion, inspector labels, documentation, hints and errors. Have the reader consume the same accepted names. Each term needs its scope, type, accepted spelling, search aliases, unit and default, permissible range, compatible targets, examples, dependencies, conflict messages, keyboard label, minimum version and implementation status. Only offer actions supported by the selected object. Use familiar synonyms for finding a feature and one predictable spelling when inserting it.

| Area | Words to try with authors | Question the editor should answer |
|---|---|---|
| Page and spread | size, orientation, margin, inside, outside, bleed, columns, gutter, facing, opening page | What edge or facing side am I measuring from? |
| Placement | left, top, right, bottom, center, align, gap, offset, width, height, match, fit, crop, rotate, flip, anchor | What moves if the page or another object changes? |
| Appearance | color, background, opacity, border, stroke, fill, corner, shadow, layer, order | Which part changes, and what remains visible? |
| Repetition | repeat, tile, inset, gap, stagger, mirror, rotate, corners, clip | How many fit and what happens at the ends? |
| Typography | font, font size, bold, italic, leading, tracking, baseline, indent, space before, keep with next, language | Which style is inherited and what did I override? |
| Flow and furniture | story, frame, next, wrap, wrap gap, contour, caption, header, footer, folio, master, override | Where does the text continue and what displaced it? |
| Data and notation | value, formula, unit, precision, equation, row, column, series, graph, axis, label | Is this literal, calculated, rounded, or displayed differently? |
| Reference and reading | number, page, note, link, description, decorative, reading order, repeat header | Where is this used and what will be read aloud? |
| Protection and review | lock, unlock, freeze, follow, inherited, mixed, preview, apply, cancel, undo | What is protected and what will change with it? |

## Order and acceptance cases

- **Alongside C8b.** In Studio's language work, try the vocabulary and expected answers above using isolated examples. Compare the five width edits, the resulting gap positions, lock conflicts, word spacing, inch marks and the two meanings of the last third. Preserve the existing Docket dialect. Keep these proposed spellings out of production readers until tested with authors.
- **Now, author trials.** Follow the [readability method](DOCKET_AUTHORING_2026-12-18.md#readability-and-accessibility-checks). Ask a first-time author to place an image, attach a caption and lock only its position before showing syntax. Record their words. Compare “10 mm below image” and “10 mm down.” Ask what happens after resize, how to tell an approximation from a warning and how to find the current text in frame 3. Test keyboard and speech feedback as well as pointing.
- **First page-design slice, steps 1–4.** Specify physical geometry for existing files before enabling unit placement. The [page parser](../../crates/studio/src/code/units.rs) currently reads mm, cm, in and pt, while [native placement](../../desktop/src/book/transform/docket.rs) requires whole page units and tenths of degrees. Keep the grid conversion and authored spelling separate. Show exact, approximate and lossy cases. Test both Letter and A4 against unequal neighbors and an intentional exception. No implicit migration.
- **Then selected artwork and protection.** Establish stable asset and placement identities, unit-aware offsets and caption links. Test a locked width with editable height, a link versus a frozen value, two placements of one asset, inherited locks, mixed selection, deletion, late failure, save, reopen, Undo and Redo.
- **Steps 2–4, then 8–11.** Compare a visual edit and its Docket equivalent on the same revision. Test a locked follower and an editable axis, a cycle, a missing target, deliberate overlap, one-step reordering and stale previews. For measured captions, change 7 pt to 8 pt, repair overflow, then move across two linked frames. Compare with a full layout. Exercise cancel, one Undo, save, quit, reopen and Redo. Repeat through a reviewed command when the script host exists. Keep cross-page relationships behind C9 destinations.
- **Linked layout, steps 8–11.** Prototype the folded story from existing checked rows first. [Placement](../../crates/placement/src/lib.rs) can find the widest clear interval. [Native automatic flow](../../desktop/src/book/native/gestures.rs) currently passes empty obstacle lists. Supply matching obstacles to allocation and final editor placement before enabling live wrap. Compare with fresh layout after a photo crosses two frames, after caption growth and after a repeated header changes. Check keyboard navigation, empty and overflowing frames, reading output and history.
- **Shape and insert work.** Reuse shared physical measurements, asset references and drawing operations. Prove one repeat along an edge and corners first, then two-axis tile patterns. Test exact fit, a partial repeat, a motif wider than the run, zero pitch, bounded extreme counts, rotation, clipping and print output. Preserve the current C8 and C9 sequence and [both pre-alpha checks](DOCKET_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md#before-the-four-page-editing-alpha).
