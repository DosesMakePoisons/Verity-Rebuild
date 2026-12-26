# Verity desktop

This is the single development source for the native Tideline editor. It has an independent Cargo lockfile for Windows UI dependencies and uses the engine directly from ../crates. The experiment archive is for historical comparisons only.

On Windows with the offline Cargo cache, Rust, Georgia and Segoe UI installed, run these commands from this folder.

~~~powershell
./Recheck.ps1
cargo test --locked --offline --release -- --ignored --test-threads=1 --nocapture
~~~

Recheck runs strict release Clippy for all targets, builds and tests the app, exercises editing and starts a second process to reopen the saved issue. Open bin/Verity.exe under the printed proof folder. Keep shared.bin beside it. With no file argument, or with `--new`, it starts an untitled publication with eight blank pages. Use `Verity.exe --tideline` for the sample issue. To open your own issue, pass its filename, for example `Verity.exe "Harbour issue.v11"`. If the file is missing or unreadable, Verity reports the failure and stops. Open in an existing window keeps the current issue if the chosen file fails to load. In the magazine Tab and Shift+Tab change the first-line indent from within a paragraph or selection. At the first caret of a linked continuation the footer explains where the paragraph begins. Ctrl+Tab inserts a literal tab. Backspace at the paragraph start removes one indent step.

In Alpha, choose a new filename for the first save, Save As, recovery or conversion of an older magazine. Pick a local NTFS folder and avoid names with an existing .bak file. Verity keeps the original. If someone else takes the name, choose another one. Ctrl+S on a current magazine still appends changes and keeps the previous revision in .bak. The current build reads versions 1, 2 and 3 and writes version 3. Older builds cannot read the new files.

At fit zoom, click a page thumbnail to navigate. Select a frame to inspect its size or choose a text or shape colour. Select an image to choose Fit or Fill. Click Page colour to change the paper. Use Panels to hide the docks and tool rail when you need more space. Export PNG writes all visible pages in reading order to a new folder under the selected directory.

### Saving an open issue

Close a current journal before renaming, moving or deleting it in Windows. Verity protects the filename when you open the issue and checks the file again when saving. A second program may still change its contents before Verity claims the writer.

If the footer says **Check save**, keep the issue open. Save again once the obstruction clears. If Verity can prove that a save finished, it confirms that revision without adding it twice. If the backup was interrupted, Save may offer **Finish backup**. That restores the previous generation only. Press Save again for your latest changes. When Verity cannot verify the files, use **Save As** with a new filename. The evidence needed to finish an interrupted backup lasts only for this opening.

### Docket

Select artwork and press F6. Use F7 to edit the first number or click a field.
Press Enter or Apply to accept the entry, or Escape to cancel it. Save, Save As, Open and Close leave an unfinished entry in place. After accepting the change, press Ctrl+S to save. The [D11 guide](../docs/plans/D11_NATIVE_DOCKET_2026-12-18.md)
covers formula inputs, preview, artwork history and the limits of local references.

For a data proof, select a standalone shape or photograph and click Flow. Add
`value @reference = 6000 [Pa]` with + Add. Press F9 or click Export table and
graph, then choose a folder. A new Docket folder holds the graph and table
pages as PNGs and a reading table with bars in `values.xhtml`. Each unit has
its own graph. Change speed from 3 to 4, press Enter and export again to see
pressure change from 4500 to 8000 Pa. This creates snapshots of the selected
asset’s extra definitions only. It leaves the magazine and its history alone.

### Tables and technical inserts

Choose Table on the left tool rail, press Ctrl+Alt+T, or type /table at the start of a paragraph or after whitespace in Type mode and press Enter. Ctrl+/ opens the insertion menu anywhere in the magazine. Ctrl+K searches all commands. Press Escape to keep the literal slash and query. Unknown slash words become ordinary text. Backspace on an empty slash query dismisses it.

| Menu command | Keyboard | Result |
| --- | --- | --- |
| /table | Ctrl+Alt+T | Editable grid |
| /math or /eq | Alt+M or Ctrl+Shift+M | Display equation |
| /graph | Ctrl+Alt+G | Chart from data |
| /plot | Insert menu | Sampled function chart with editable formulas |
| /callout | Ctrl+Alt+B | Highlighted text block |
| /code | Ctrl+Alt+C | Literal code block |
| /ref | Ctrl+Alt+R | Reference picker |
| /edit | F2 | Reopen the selected insert |

Use /text, /image, /page, /fields and /library for existing Studio tools.

**Table editor.** The starter grid demonstrates calculated totals. Use Grid to pick a blank size or set the row and column counts and click Resize. Tab and Shift+Tab move between cells. Drag the column dividers to set relative widths. Paste from Excel or import UTF-8 CSV starting in the current cell. Clear the starter data first if needed. Merge a rectangular selection to display its upper-left value, or Split all to restore the underlying cells. Choose text size, padding, accent, borders and repeating headers. Table limits are 26 columns, 500 rows and 24 rendered pages.

**Paste and import.** Clipboard tabs separate columns. When plain text contains commas and no tabs, choose Yes to split CSV, No to keep each line in one column, or Cancel to leave the grid untouched. Excel BIFF8 selections use spreadsheet columns. Import treats .csv as comma-separated and .tsv or .txt as tab-separated. The pasted rectangle replaces existing cells, including blanks and missing trailing values on shorter rows. A final newline ends the last record. Column widths range from 20 to 2,000. Applying an unchanged table leaves the publication and its history alone.

**Calculations.** Spaces before the initial = are ignored. Use =B2*C2, =SUM(D2:D8), =AVG(A1:A3), MIN, MAX, ABS, SQRT, parentheses and powers. Fill down copies a selected formula through the remaining rows and advances references. Arithmetic uses bounded decimal numbers. SIN and COS take radians, SIND and COSD take degrees. Trigonometry and square roots use floating point rounded to ten decimal places. Correct invalid references, division by zero or cycles before applying. Enter $sqrt(2)$ for math within a cell.

**Charts and equations.** The upper-right selector switches between table, bar, line and point views of the same grid. Charts show up to 100 equally spaced labels from A and values from B. Show data prints the grid below the chart. Use /plot for a 0 to 90 degree sample. Equation buttons insert math shorthand such as sqrt(2), sum_(i=1)^n i and mat(1,2;3,4). Standalone equations omit the dollar signs.

**Placement.** Use a blank page for a long table. Apply places an independent foreground frame on the current page. It can overlap existing text. Use Select to move, resize or rotate. F2 opens the grid or source editor. Recalculation and typesetting happen on Apply. Long tables add pages immediately after their starting page. Shortening a table clears surplus parts and keeps the pages for reuse. Duplicating a page makes an independent copy. Ctrl+Z in Select reverses the artwork change.

The Windows editor requires local Windows PowerShell and Windows Forms. Typst 0.15.1 and embedded fonts are built into the app. Files retain editable source and rendered PNGs. Use this build or newer to preserve the source on subsequent saves. General Typst scripting, inline math in flowing stories, automatic equation numbering and vector PDF export are outside this implementation.

### Smart Assets 2

Open **Assets → Library**, right-click a frame and choose **Components and styles**, or use Ctrl+K. Select one image, shape or plain standalone text frame. Use **Create component** to share content, or **Create shared style** for appearance. Rename the definition from any linked frame. Names are short labels, so renaming a definition or reordering pages keeps its links intact.

- For artwork, visit another page and choose **Place linked copy**. To reuse an existing frame, select a matching kind of object and choose **Link selected frame** or **Apply style to selection**. Each placement keeps its own position, dimensions and angle. Copying a page with a source creates linked instances.
- Replacing a component image or changing its metadata updates the linked artwork. Changing a linked image style shares Fit/Fill and caption mode while retaining separate pictures, titles and credits. Shapes share colour. Editing shared artwork from any instance updates the group. Use Select and Undo to reverse the whole change.
- For text, use **+ Text** or select an existing plain standalone frame, then link it from the Library. Click the source page and name in the Library to edit the source. Text components show the source paragraphs. A shared text style takes paragraph settings and the first character run from paragraph one. Type your own wording in each styled frame. Check Output for overset after editing. Fields, inline references and threaded stories stay separate.
- **Detach this copy** freezes artwork. **Restore local text & style** reveals the underlying text and formatting. **Unlink all copies** on the source removes the definition and restores local text throughout the group. Unlink before removing a source page. Use text Undo for typing and Select Undo for links. Open files containing links in this build or newer.

### Smart Assets 1

Open **Assets** beside Pages and Links, right-click an image and choose Image assets, or search for Assets with Ctrl+K. The panel docks like other workspace tabs. Older layouts keep their panel positions and gain the Assets tab beside Pages.

The list follows visible page order. Click a thumbnail to jump to that placement. Click its + button to reuse the same embedded original on the current page. **+ Place**, **Place image** and **/image** add a separate JPEG, PNG or BMP even when artwork is selected. To change an existing image, select it and choose **Replace image** from the context menu or Ctrl+K. **Replace** changes the selected placement and keeps its frame, rotation, Fit or Fill setting and caption mode. Independent placements keep their original picture and metadata. Shared components update together. Undo and Redo use artwork history. Original file paths are not required for reopening.

Studio records the filename and reads supported title and author tags with Windows Imaging Component. A missing title falls back to the filename stem. Older embedded illustrations without filenames use display labels. Choose **Metadata** to edit title and credit for this placement. Replacing a picture loads the next image's metadata. Title and credit are stored in the magazine and leave the external image untouched.

Automatic captions start off. Choose **Title** for title and credit, **File** for the filename, or **Details** for title, source dimensions and effective PPI. A single line appears inside the lower edge of the image in the canvas, thumbnails, Preview and PNG proofs. It moves and rotates with the image and shortens long labels with an ellipsis. Very small frames can hide the strip. Existing editable caption frames are separate and unchanged.

Studio treats 72 page units as an inch. The print estimate uses embedded original dimensions. Fit shows the whole image using the larger of the two pixels-per-inch ratios. Fill crops at the smaller ratio. Rotation and view zoom do not change the estimate. Orange indicators and Output warnings identify placements below the 300 PPI target. This is a source-resolution check only. The decoded display image can be reduced to 2400 pixels on the long side, and PNG page proofs remain 1280 × 1680 pixels.

### Editing the page sequence

Click a thumbnail in Pages. The dark green top edge and dot mark the active page in a spread. Add inserts an empty editable text frame and automatic folio on a new page after the selection. Duplicate makes a separate editable copy. Delete removes the page from the publication and keeps its data for Undo. These commands also appear in Ctrl+K. One page must remain.

Drag onto the left or right half of another thumbnail to insert before or after it. The vertical green line marks the drop position. Use the wheel while dragging to reach distant pages. Escape or dropping outside cancels. Page actions leave Select active. Ctrl+Z and Ctrl+Y in Select reverse and repeat page actions through artwork history. In Type they apply to the active text instead.

Page numbers, facing pairs, Outline, generated contents, linked fields and export order follow the visible sequence. Literal text is unchanged. Automatic continuations follow their contents chain. Dragging one explicitly pins its placement. Deleting one while the contents still overflow can create another. Duplicating a continuation copies its current entries as ordinary text. Deleted sheets and previous edits remain in the working file.

Thread order remains explicit when pages move. A duplicate takes the visible portion of a threaded story into an independent frame. The last copied paragraph can need slightly tighter tracking when it ends mid-paragraph. A copy that cannot fit is refused. Deleting a threaded page keeps its frame in the original thread for recovery. Output flags the affected thread. Undo the deletion to restore it. Deleting a reference target leaves the author's link unresolved and blocks export until repaired or restored. Check Output for the affected page. The original Tideline template has some manually arranged labels. Use a generated contents frame for automatic sorting.


### Optional magazine attachments

In C11-3 journals, a part named `optional/` followed by a nonempty name carries opaque bytes. Use this prefix only for data that can safely be ignored while editing. Save and Save As retain the bytes, even after undo or redo. The editor does not interpret them or rewrite any references inside them when copying a page. Unknown parts outside this namespace still block opening. Older desktop builds may refuse files with optional parts.

Each save copies the optional bytes in memory to assemble a complete snapshot. An unchanged attachment adds no bytes to the journal patch. Save As writes a fresh base with the current undo and redo stacks.

See [live editing and publishing](../docs/plans/LIVE_PUBLISHING_2026-12-17.md) for the current save path and checks.

See the [integration review](../docs/plans/PRODUCTION_INTEGRATION_2026-12-17.md) for storage, rendering, validation and performance limits.

**Artwork history** survives saving and reopening. Use Undo artwork and Redo artwork in the right panel. Widen the window or zoom out if the panel is hidden. Artwork and text have separate histories. Save a new copy if an older build must keep opening the original.

See the [publication review](../docs/plans/PUBLICATION_REVIEW_2026-12-17.md) for bounded verification during repeated saves, initial full checks and the delayed detection of silent damage.

## Verity Studio · Tier 1A

Use the left rail for typing, moving or resizing text frames, and adjusting individual line gaps or paragraph leading. Click a thumbnail to visit a page. Use the footer arrows when zoomed in. Click the zoom percentage to fit the page. Panels toggles the side docks. The docks yield to the page when space runs out.

The upper controls follow the selection. Selecting an image or shape switches to artwork commands. Back to type restores the typography controls. The inspector shows position and size in page coordinates. Click a position or size to edit it in Select mode. The footer shows snap settings, feedback and save state.

Preview opens a clean read-only view. Use Previous and Next, arrow keys or Page Up and Page Down. Escape or Back to edit restores the original editing page and selection. Export PNG writes all visible pages in reading order independently of the preview page.

The executable accepts `--studio-smoke` for a native five-frame check of the publication, caret and preview round trip. Combine it with `--tideline` to check the sample. Recheck explicitly selects Tideline for its editing exercise and passes the saved filename for the second process. The original --smoke still exercises the typography fixture. See [Tier 1A verification](../docs/plans/STUDIO_1A_2026-12-17.md).

## Verity Studio · Tier 1B

Click Select on the left or above the canvas. The active item starts selected. Click another item to replace the selection. Shift-click adds or removes individual text frames, pictures and shapes on the same page. Ctrl+A selects the page contents, including background art. Click a blank area to clear.

* Drag a selected item to move the selection, the blue lower-right handle to size it or the gold handle to rotate. Watch the outline and values as you drag. Release the left button to apply. Press Escape or right-click to cancel, even over a dock. Arrow keys nudge by one page unit.
* Click X, Y, Width, Height or Angle and type a value. Enter applies, Tab moves to the next field and Escape cancels. The inspector's position and size boxes also open these fields. Switching away from the window discards a pending dimension edit. Position and size are in whole page units before rotation. Angle sets one item's orientation. Turn rotates a group relative to its current orientation. Both use degrees with one decimal place.
* Left, Center X, Right, Top, Center Y and Bottom align one item to the page or multiple items to the selection. The alignment calculation uses the rotated outline. Text layout rectangles still have to fit the page. An overset refusal leaves the selection unchanged.
* In Select mode use Undo and Redo or Ctrl+Z and Ctrl+Y for transforms and artwork. Each group edit is one step. Click Done or press Escape to return to type. Text has its own history. Select the caption together with an image to rotate the pair.

Keep a separate copy if an earlier build must edit your file. Older readers can ignore orientation and group history. See [the Tier 1B review](../docs/plans/STUDIO_1B_2026-12-17.md).

### Selection and right-click controls

Drag from blank canvas to select intersecting frames. Use **Box** on the left or **Box Select** above the canvas to start a box over an object that is already selected. The highlight and count update as you drag in either direction. On release, the tool goes back to Select. Shift-drag adds frames. Shift-click toggles a frame in Select. Full-page backgrounds stay out of box selections. You can still click them or select all.

**Rotate** is available on the left rail, the transform bar and the canvas right-click menu. Drag around the selection center or enter degrees in Angle or Turn. In Select mode V chooses Select, M chooses Box Select and R chooses Rotate. Escape cancels a drag. Right-click a frame to see relevant commands for text, pictures or the selected group. Click outside the menu or press Escape to dismiss.

The [interaction checks](../docs/plans/STUDIO_SELECTION_2026-12-17.md) cover box selection, rotation, menus and paragraph indentation.

### Precision controls

* Right-click a frame and choose **Rotate...**. Type a signed angle in degrees. Positive values rotate clockwise. Enter or Apply commits. Escape or Cancel discards it. The dialog sets one frame's angle or turns a group by the entered amount. **Reset rotation** sets each orientation to zero in place. Use Undo to restore earlier positions too.
* In Select, press **G** and move the pointer. **X** restricts motion to horizontal and **Y** to vertical. Repeat an axis to release it, or switch axes during a move. Enter or a left click applies. Escape or a right click cancels. The axis keys also work during a selection drag or resize.
* Right-click a text frame and choose **Line gap and height**, or select **Lines** on the left. Drag the green upper guide (right handle) to change the space above a line. Drag the orange baseline (left handle) to stretch or compress the letters vertically from 25% to 250%. Width and horizontal caret positions stay fixed. Following lines move with the edit. Release the left button to apply. Press Escape or right-click to cancel, even over a dock.
* Choose **Leading** to set the whole paragraph's baseline spacing. This clears individual spacing overrides while retaining vertical scales. Undo restores the overrides.

Both adjustments follow the source character at the line start. If rewrapping puts that character inside a line, its adjustment becomes inactive until it starts a line again. Use this build to reopen files with vertical scaling. Older builds cannot read the additional paragraph data.

### Continuous scrolling

Use the wheel or trackpad over the editing canvas to move through the magazine. Adjacent sheets share the viewport. Ctrl+wheel zooms around a point on the paper and Shift+wheel pans horizontally. Page Up, Page Down and thumbnails jump to a page. Fit Page centers the page nearest the middle of the viewport.

The navigator follows the viewport. A caret or selection stays on its editing page while you browse. Click a visible page to edit it, or type to return to the existing selection. If the editing page and visible page differ, the footer shows the editing page. Preview keeps its separate page controls.

### Personal workspaces and commands

Drag the name of a panel tab. Drop over another tab to insert before it, over the side of the window to dock left or right, near the bottom center to dock below, or in the middle to float inside Studio. Click the open tab to collapse it. Click again to expand. Escape cancels a drag. The wheel scrolls content under the pointer in a short dock.

General, Type, Design, Dynamic and Preflight each remember their own arrangement. Save layout copies the current arrangement to the single Custom slot. Lock prevents dragging while keeping tab selection available. Reset restores the current preset. Studio stores these preferences under %LOCALAPPDATA%/Verity/workspace.json separately from the publication and Undo history. The first change creates the file. If the file cannot be read, Studio uses defaults without overwriting the original.

Use File for Open, Save, Save as, image placement and other publication actions. Use Find, Ctrl+K or F3 for command search. Type a few words in any order, then use the arrow keys and Enter or click a result. Escape dismisses search. If a result’s destination changes, reopen search to see the current choices. Input method composition appears in the status area. Committed text enters the active search or story directly. Ctrl+Shift+K cycles the story composer. In Select mode W toggles Preview and Tab hides or shows the panels. When typing, W types a letter and Tab remains indentation. Tab in a dimension field still advances between fields.

The Links panel follows the active story and jumps to each linked frame. The Dynamic preset uses those existing links. The Output panel checks overset stories and missing image references and provides PNG export. This is a limited check of the current magazine. It does not certify press readiness.

### Facing pages

Click Spreads in the footer or search for Facing pages with Ctrl+K. Tideline uses a left-to-right binding. The cover and back cover stand alone, with three facing pairs in reading order. Click either side to edit it. The thin spine guide appears only on the editing canvas. Preview hides it. The Pages panel shows the same pairs and the footer displays their folios. Use Page Up and Page Down or the footer arrows to jump a spread at a time.

This is a per-session view choice. Opening Studio starts in single-page mode. Each page retains its own frames, artwork and export. A single object cannot span the spine. Hide the docks with Panels for more room.

### Tideline navigation

Press Ctrl+K and search for Outline or a headline to focus its frame. Ctrl+click a contents number, label, subtitle or article running header in the editor. In Preview a single click follows the same link. Click the footer on pages 2 through 7 to return to contents. Esc leaves Preview at the original edit location.

The edit canvas shows the stored, editable source text. Preview and PNG export resolve linked text from the saved story keys in src/book/tideline-links.json. The four article entries keep their original editorial labels until their headlines change. Editing the text of a derived frame directly overrides it until the original text is restored. Generated text uses the first formatting run. If a field no longer fits, shorten the headline, adjust the destination frame, or supply a shorter label. Missing targets leave the stored text in place with no jump.

This is a template feature for Tideline. Adding a text frame does not register a new heading. PNG files contain the rendered text without interactive links.

### Authoring fields

Click in one standalone text frame or select it with Select. Open Fields next to Spreads in the footer, or use Ctrl+K. Search by field name or target title, scroll with the wheel, or use the arrow keys and Enter.

- Mark article or section frames Heading 1, 2 or 3. Tideline's four original article frames default to level 1. The heading includes all the paragraphs in its frame.
- Use a separate frame for a two-digit page number or Page N of total.
- Choose Running header for the latest level 1 heading on or before the current page, or search for a specific title to keep the header linked to that heading.
- Choose Cross-reference and pick a heading to generate See page N. Use Ctrl+click to follow it in Edit or click in Preview.
- In another frame, choose Contents and a maximum heading depth. Rows use page order, then top to bottom and left to right. Each generated paragraph links to its heading. Move and resize the frame with Select. Additional continuation sheets are generated automatically.
- Use Plain text to remove a field or Restore template defaults to resume Tideline's original behavior. Search for either action in Fields. A dot identifies an explicit selection or the default option.

Assignment switches to Select. Use Undo and Redo in Select for page and field changes, including after reopening. Type edits the underlying source, which remains in the file. The generated frame appears in Select, Preview and PNG output. Contents uses a compact 16-unit style with 21-unit leading and the source's first ink run. Other generated fields inherit the first paragraph and ink run. A failed assignment keeps the previous setting. If a later edit breaks a reference or causes overflow, the canvas can show source text. Preview diagnoses the problem and export stops before creating the output folder. Repair the target or resize the frame.

These settings are saved with the page. Use this build for files containing fields. Older builds do not understand the new settings.

### Inline references, threaded headings and contents continuation

Use Type and place the caret in a paragraph of a linked story. Choose Fields beside Spreads or use Ctrl+K. Search for Paragraph heading and select a level. Use Body paragraph to clear the role. This assigns a structural role without restyling the text. The Outline, contents and target lists read the heading from the paragraph and use the frame where it starts. A split keeps the role with the surviving paragraph ID. Undo can restore a joined-away target.

Place a caret in ordinary text with no range selected. Search for Inline followed by a few words of the target heading. Inserting the reference creates a short See page N link. Ctrl+click follows it in Edit, and one click follows it in Preview. The separate Cross-reference command still generates a whole frame. Inline links use the insertion's original text span. Editing inside the link breaks the span, leaving ordinary copy. Text Undo and Redo also undo and redo insertion. The Type canvas shows the resolved page number alongside live selections and the caret. The stored phrase remains the original occurrence. Editing inside that phrase converts it to ordinary text. If the heading is removed, repair the reference before export.

Select a standalone text frame and choose Contents frame or Start flowing contents. Select the deepest heading level to include. Contents rows fill that frame first. Optional frames marked Continue contents on later authored pages take the next whole rows. Spare frames stay blank. A frame must still fit its own stored source.

### Automatic continuation pages

Studio inserts editable pages directly after the contents, or after the last manually linked contents frame. Use the Pages dock, scrolling or Page Down to reach them. Edit the continuation heading with Type, resize the contents frame with Select, add your own frames or images, and change the paper colour. Contents entries still come from the source headings. Ctrl+click an entry in Edit or click it in Preview to jump to its source. Use Fields → Plain text to remove a binding if you want to write independent copy in that frame.

When the contents shrink, Studio hides unused, untouched sheets and reuses them when the contents grow again. Customized sheets remain visible even if their generated list becomes empty. Undo your changes to restore automatic removal. Hidden sheets retain their saved rows and history. Page fields, spreads, links, thumbnails and PNG filenames follow the visible reading order. A heading too tall for an entire sheet or page numbers that fail to settle block Preview and export. Shorten the heading or resize the contents frame. Start new contents lists on original pages. Use this version of Studio to reopen files with added pages.

Wide windows show dock shortcuts, file actions and extra context commands on the ribbon. In Type, use Inline link with a caret, or Cross-reference for the target picker. Select offers rotation controls. Only buttons that fit are shown. Ctrl+K and the footer Fields menu remain available on narrower screens.
