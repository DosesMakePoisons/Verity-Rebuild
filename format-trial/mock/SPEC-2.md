# Format shell, part 2: two playable workflows

Read `SPEC.md` first: its rules, `window.Shell` API, classes, tokens and quality bar all
apply. Read `js/app.js` and `css/shell.css` to see the real shell. This part adds two
more flows to the same page. `index.html` already links `css/script.css`,
`css/comic.css` and loads `js/script.js`, `js/comic.js` after the first four flows.

| File | Writer |
|---|---|
| `js/script.js`, `css/script.css` (selectors prefixed `.f-script`) | agent "script" |
| `js/comic.js`, `css/comic.css` (selectors prefixed `.f-comic`) | agent "comic" |

Write only your two files. Do not change the shell, `data.js` or another flow.

## The idea both must show

- A **medium** is a way of working. It is data: the kinds of text it expects, what kind
  comes after what, its kinds of frame, and which view opens first.
- A **format** is one recipe inside a medium: page, grid, and the look of each kind.
- A **style** is the look of one kind of text.
- Every medium has **one main move**, and the program does everything else.
- Every medium is worked in the same three **views** of one set of records:
  **Write** (text as a stream by kind, no pages), **Arrange** (pages and frames, by
  hand), **Outline** (the parts in order). The medium only chooses which opens first.

In these two flows the steps ARE the views: each step is another view of the same
records held in `ctx.memo`. What is typed or drawn in one step must show in the others.
These are real working toys, not pictures: the person plays with them. Each non-final
step still has exactly one `.go` (a button that opens the next view). Inside each
window put a small row of view tabs (Write, Arrange, Outline, using `.tabs`/`.tab`)
marking the current one; clicking a tab goes to the step that shows that view.

Use only `<input>`, `<textarea>` and `<select>` for typing (never contenteditable):
the shell's arrow keys are ignored only while focus is in those. Call
`preventDefault()` on Tab and Enter where you use them. Give controls stable ids.
Never call `ctx.rerender()` while someone is typing or dragging; change the affected
elements directly.

Each flow shows, in a narrow side pane titled "What the medium says", the piece of
medium data that is driving the view right now (as a small table), with the row in use
marked. This is the point of the mock: the view knows nothing about screenplays or
comics; it reads the medium.

All story content is original, set in the same world: a harbour pilot MARA and her
nephew TOBIN on a night of very low water. The screenplay and the comic are both
called "Low Water". Plain, restrained writing. No real people, titles or brands.

---

## script: "Write a screenplay" (window: "Low Water")

Medium: Screenplay. Format: Feature screenplay (Letter, 12-point fixed-width type, so
set the text in `--font-mono`). Main move: **Next**.

Records: `memo.lines = [{ kind, text }]`. Kinds and their look (columns are character
positions on a 60-character line):

| Kind | Look | Enter gives next | Tab offers instead |
|---|---|---|---|
| Scene heading | capitals, from column 0 | Action | Character |
| Action | from column 0, wraps at 60 | Action | Character, Scene heading, Transition |
| Character | capitals, starts at column 22 | Dialogue | Parenthetical |
| Parenthetical | in brackets, column 16, wraps at 25 | Dialogue | none |
| Dialogue | column 10, wraps at 35 | Character | Action, Parenthetical, Scene heading |
| Transition | capitals, set right | Scene heading | Action |

Put this table in the code as one data object named `SCREENPLAY`, and a second one
`STAGE_PLAY` (kinds: Act and scene heading, Stage direction, Character, Dialogue; a
stage play sets the character name at the left and stage directions in italics with
brackets), each with about 45 to 60 lines of sample text of its own. The editor code
reads only that object.

1. **Write** (title: "Write"). `split`: the page-less stream on the left, the side pane
   on the right. The sample opens with the first scene and a half written and the caret
   on a new empty line whose kind came from the table.
   - The current line is an `<input>` drawn in place with that kind's look; other lines
     are plain text. Clicking a line makes it current. Up and Down arrows move between
     lines. Focus the input when the step is shown.
   - **Enter** keeps the line and opens a new line under it of the "Enter gives next"
     kind. **Tab** changes the current line's kind to the next one in its "Tab offers"
     list (cycling back to the kind Enter gave). **Backspace** on an empty line removes
     it and moves up.
   - Just above the current line, a small quiet hint: the kind's name, then
     "Enter: Dialogue. Tab: Parenthetical".
   - Capitals are applied by the kind as you type, not typed by the person.
   - A Character line offers the names already used, the most likely first (the
     speaker before the last one): show them as small chips under the line; the Right
     arrow at the end of the text or a click takes the first. A Scene heading line
     offers INT. and EXT. and the places already used the same way.
   - The side pane shows the medium's table with the current kind's row marked, a count
     ("3 scenes, 2 speakers, about 2 pages"), and one line: "Nothing here is about
     pages. The format makes the pages."
   - `.go`: a button "See the pages".
2. **Pages** (title: "Arrange", the Arrange view; in this medium the program arranges).
   The same lines set as real pages: sheets drawn large enough to read, 12-point
   fixed-width, each kind at its column, wrapped by counting characters, 54 lines to a
   page, page numbers top right, scene numbers in both margins beside each scene
   heading. Where a speech crosses a page end, "(MORE)" under it and the name with
   "(CONT'D)" on the next page. A strip above: "2 pages, about 2 minutes on screen.
   The program made every page. You can change nothing here by hand, and you never
   need to." The side pane shows the format's part: page size, type, the column of each
   kind, lines to a page. A select "Format" with two choices, "Feature screenplay" and
   "Shooting script (scene numbers, wider margins)", re-sets the pages. `.go`: "See the
   outline".
3. **Outline** (title: "Outline"). One row per scene, read from the Scene heading
   lines: number, heading, length in eighths of a page (film people count this way:
   "1 3/8"), who speaks in it. Up and Down buttons on a row move that scene's lines in
   `memo.lines`. Under it a cast list with each speaker's number of speeches. A note:
   "This list is not typed. It is read from the kinds of line." `.go`: "Try another
   medium".
4. **Another medium, the same view** (title: "Change the medium"). The Write view
   again, exactly the same editor code, with a select at the top: Screenplay / Stage
   play. Choosing Stage play swaps in `STAGE_PLAY` and its sample; the kinds, their
   look, what Enter gives and what Tab offers all change, and the side pane's table
   with them. A line: "The Write view is the same program. Only the medium's table
   changed." Each medium keeps its own lines in `memo`. Final step, no `.go`.

Step `doing` lines should say what to try with the hands, for example "Type a line,
press Enter, and press Tab to change what kind of line it is."

---

## comic: "Lay out a comic page" (window: "Low Water, No. 1")

Medium: Comic book. Format: Standard comic (168 × 260 mm page, live area inset 12 mm,
gutter 4 mm). Main move: **Draw a box**.

Records, all in `memo`:
```
pages:  [{ id, panels: [panelId...] }]            // 3 pages; page 1 is the one worked on
panels: { id: { x, y, w, h,                        // millimetres on the page, or null if it has no box yet
                desc,                              // what the picture shows
                lines: [{ kind: 'Caption'|'Balloon'|'Sound', who, text }],
                art: 'none'|'sketch'|'placed', file } }
gutter: 4                                          // mm
```
Reading order is never stored: it is worked out (rows from the top, then left to
right; boxes whose tops are within 10 mm count as one row) and shown as a number in
each panel's corner. Page 1 starts with a wide panel across the top and two panels in
a second tier, leaving the bottom third empty. Pages 2 and 3 are already full.

1. **Draw a box** (title: "Arrange"). `split`: the page drawn large on the left (an
   SVG or positioned divs, to true proportion, live area shown faintly), side pane on
   the right.
   - Press and drag anywhere empty on the page to draw a rough rectangle (pointer
     events with `setPointerCapture`; works with mouse and touch; `touch-action: none`
     on the page). While dragging, show the rough box dashed.
   - On release the program **tidies** it, and the person sees it happen: the rough
     outline stays as a faint dashed ghost for about a second while the tidy panel
     takes its place (no motion under `prefers-reduced-motion`).
   - Tidy, in this order: clamp to the live area; snap each edge to the nearest of
     these within 9 mm: a live-area edge, another panel's same-side edge, another
     panel's facing edge plus or minus the gutter; if a gap to the live-area edge or to
     a neighbour would be narrower than 14 mm, close it (extend to the live edge, or to
     one gutter from the neighbour); if it still overlaps a panel, pull back the edge
     with the smallest overlap to one gutter away; refuse (ghost fades, a toast "No
     room for a panel there") if it ends smaller than 18 × 18 mm.
   - Each panel shows its reading number, a grey placeholder for the picture, and its
     balloon and caption text set small inside if it has any. Click selects a panel;
     Delete or a "Remove panel" button in the pane removes it; numbers update.
   - Side pane "What the medium says": frame kinds (Panel, Balloon, Caption, Sound),
     the page's grid (live area, gutter), and the tidy rules above in four short lines,
     the one that last fired marked. Under it, the selected panel's record shown
     plainly (its numbers in mm, mono).
   - `.go`: "Change the gutters".
2. **Move the gutters** (title: "Arrange").  The same page.
   - A slider for the gutter (1 to 10 mm): every gap between neighbours follows at
     once; outer edges stay on the live area.
   - Drag a panel's edge (a wide invisible grab strip along each edge, cursor shows
     the direction): the facing edges of neighbours across that gutter move with it,
     so the gutter keeps its width. Limits stop a panel going under 18 mm.
   - Three buttons "Lay this page out as": "Three tiers", "Splash and strip", "Grid of
     six". Each keeps the same panels and their words, in reading order, and gives
     them new boxes (if the layout has fewer boxes than panels, the extra panels are
     listed under the page as "No box yet"; if more, empty boxes are new panels).
   - An "Undo" button steps back through this page's changes (keep a small history).
   - `.go`: "Write the page".
3. **Write the same page** (title: "Write"). Left: the page as a comic script, one
   block per panel in reading order: "PANEL 3", a description field, then its lines,
   each a kind select (Caption, Balloon, Sound), a speaker field (hidden for Caption
   and Sound), and the words. Enter in the words field adds the next line (after a
   Balloon, another Balloon with the other speaker; after a Caption, a Balloon) and
   moves focus to it; Enter in an empty words field of the last line adds a new panel
   instead. "Add a panel" also adds one. A panel made here has no box: it shows a
   `badge ask` "No box yet" and a button "Give it the free space", which places it in
   the largest empty rectangle of the live area (if none, a toast says so). Right: the
   page small, live, with words appearing in the panels as they are typed. Side pane
   content moves under the small page: the medium's kinds of text for a comic and what
   follows what. A line: "The box and the words are one record. Draw it or write it."
   `.go`: "See the whole issue".
4. **Outline: drafting or finishing** (title: "Outline"). Three page thumbnails across
   the top (page 1 live from the records), with Up/Down or Left/Right buttons to
   reorder pages. Below, a table of page 1's panels: number, description, words count,
   and a select for the picture: "None yet", "Sketched here", "Placed from a file"
   (shows a file name such as `lw01_p01_03.tif`). The page thumbnail shows the three
   states differently (empty grey; a loose scribble drawn in SVG; a solid toned block
   with the file name). A summary that recounts as selects change: "Drafting here: 3
   panels sketched in the program. Finishing here: 2 panels placed from files. 1 panel
   has no picture." A line: "Either way it is the same record. The program can be
   where the page is drafted, where it is finished, or both." Final step, no `.go`.

---

## Testing (each agent, its own flow)

A working harness from the earlier check is in
`C:\Users\John\AppData\Local\Temp\claude\s\822399301758\scratchpad\shell-verify\`
(`drive.js`, `interact.js`: they drive headless Microsoft Edge with node). Copy what
you need into a NEW folder of your own, `scratchpad\verify-script\` or
`scratchpad\verify-comic\`, and do not edit the originals. Use it to: load your flow,
visit every step by a real click on `.go`, take a screenshot of each at 1100 × 700
(and step 1 at 420 × 800 and in dark mode), and LOOK at each screenshot. Then exercise
the real interactions with real key and pointer events (script: type a line, Enter,
Tab, Backspace on empty, arrows, taking a suggestion, moving a scene, switching
medium; comic: draw three boxes including one that needs snapping, one that overlaps
and one too small, delete, gutter slider, edge drag, the three layouts, undo, adding a
panel in Write and giving it space, changing a picture's state). Fix what fails. Report
exactly what you saw working and what you did not test.
