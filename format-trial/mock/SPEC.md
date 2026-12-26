# Format shell: build contract

A clickable mock of a publishing program's screens for choosing, getting, making and
changing a FORMAT. It is a throwaway to walk through the experience. No real program
code. Plain HTML, CSS and JavaScript, no libraries, no build step, no modules (plain
`<script src>` files in order). It must work opened from disk and when hosted under a
strict content policy: no remote images, no fetch, no alert/confirm/prompt, no downloads.

Folder (all paths below are inside it):
`C:\Users\John\AppData\Local\Temp\claude\s\822399301758\scratchpad\format-shell\`

## The model (read `js/data.js` first; do not change it)

- A **format** is a whole recipe for a kind of publication. Four sections, always shown
  in this order and by these names: **Medium**, **Page**, **Type**, **Output**.
- A **medium** is the first section of a format: what the publication is made of (its
  parts, what each part holds, and its rules). Book, Magazine, Handout, Poster, Journal.
  Several formats share one medium. A downloaded format can bring a new medium with it.
- A format file ends `.verityformat`. It is data only; nothing in it runs. Say so where
  a person installs or imports one.
- Words to use: publication, format, medium, part, page, story (one piece of text with
  its own chain of frames), frame, style, line breaking. Never "template", "theme",
  "article" (except as a part kind in the Journal medium), "document type".
- Where something does not fit, show graded states, never one yes/no:
  **carries over** (quiet, green), **adapted** (amber, says what changed),
  **needs your decision** (magenta, has a choice to make).

## Files and who writes them

| File | Writer |
|---|---|
| `js/data.js` | done already |
| `index.html`, `css/shell.css`, `js/app.js` | shell agent |
| `js/start.js`, `css/start.css` | flow agent "start" |
| `js/get.js`, `css/get.css` | flow agent "get" |
| `js/make.js`, `css/make.css` | flow agent "make" |
| `js/switch.js`, `css/switch.css` | flow agent "switch" |

Write only your own files. `index.html` links all five stylesheets and loads scripts in
this order: `js/data.js`, `js/app.js`, `js/start.js`, `js/get.js`, `js/make.js`,
`js/switch.js`, then an inline `Shell.boot()` call. A flow file missing or throwing must
not break the others (the shell wraps each step's render in try/catch and shows the
error text in the window).

## The page (shell agent)

One screen, `height:100%` on html and body, no body scroll.

- **Left rail** (about 270px): the name "Format shell", a small tag "A walkthrough, not
  the program", then the four walkthroughs. The current one is open and lists its steps
  as a numbered list; the current step is marked; any step is clickable.
- **Top strip** over the stage: "Step 2 of 4", the step's `doing` sentence large, its
  `why` sentence smaller under it.
- **Stage**: a mock program window (title bar reading "Verity" and the flow's `window`
  title, three inert window buttons) whose body is the element flows render into. The
  window fills the stage; its body scrolls on its own if a step is tall. The window
  body is `position: relative` so a flow's dialog can cover it.
- **Foot**: Back and Next buttons (Next on the last step reads "Next walkthrough" and
  opens the next flow's first step; on the very last it reads "Start over"). Left and
  right arrow keys do the same unless focus is in an input, select or textarea.
- Routing: `location.hash` is the flow id only (`#start`, `#get`, `#make`, `#switch`);
  the step is kept in script. On load and on `hashchange` show that flow.
- Under 900px wide the rail becomes a row of four buttons above the stage.
- `<title>Format shell</title>`, then
  `<meta name="claude:search" content="A clickable walkthrough of a publishing program's format screens: starting a publication from a format, getting a format, making your own format, and changing a publication's format. Example data only. A UI mock-up or prototype.">`.

### `window.Shell` (in `js/app.js`)

```js
Shell.register(flow)   // called once by each flow file
Shell.boot()           // called once by index.html
Shell.h(tag, attrs, ...children)
   // makes an element. attrs: class, id, style (string), any attribute, and
   // on<event> functions (onclick, oninput, onchange). children: nodes, strings,
   // numbers, arrays of those; null/false are skipped.
Shell.pageThumb(page, opts)
   // page = a format's `page` object. Returns an element: the sheet drawn to its true
   // proportion with the margin box and column guides inside. opts.height = pixel
   // height (default 120); opts.spread = true draws two facing sheets; opts.lines =
   // true fills the columns with faint grey text lines; opts.label = caption under it.
Shell.formatCard(format, opts)
   // a tile: pageThumb, format name, "Medium · size label". opts.selected, opts.onclick,
   // opts.badge (text of a small badge). The medium name is looked up in DATA.mediums
   // unless opts.mediumName is given.
Shell.inspector(format, opts)
   // a panel listing the four sections of a format from the data: Medium (name, made
   // of, parts with what each holds, the rules that are on), Page (size, margins,
   // columns, facing pages), Type (styles count, body, line breaking preset, scheme,
   // search), Output (list). opts.medium = a medium object to use in place of the
   // lookup; opts.compact = true leaves out parts and rules.
Shell.toast(text)      // a short message at the foot of the window, gone in 3 s

flow = {
  id: 'start',               // also the hash
  title: 'Start a publication',
  blurb: 'one line for the rail',
  window: 'text for the window title bar',
  steps: [ { title, doing, why, render(root, ctx) } ]
}
ctx = {
  next(), back(), goto(stepIndex),
  rerender(),       // draws the current step again (keeps ctx.memo)
  memo,             // a plain object, one per flow, kept across its steps: put choices here
  data              // window.DATA
}
```

`render` is called with an emptied `root` every time the step is shown. Flows must
tolerate being entered at any step (fill missing `memo` values with sensible defaults).
Avoid calling `rerender()` on every keystroke of a text input (it would lose focus):
update only the part of the screen that depends on it.

### Classes `css/shell.css` must provide (flow agents use these, and add only what is
missing in their own css file, every selector there prefixed `.f-<flowid>`; a flow puts
that class on the top element it renders)

- `.go` on any element: the thing to click to move on. Gives it a soft pulsing ring in
  the accent colour (no pulse under `prefers-reduced-motion`).
- `.btn`, `.btn.primary`, `.btn.quiet`, `.btn.small`
- `.chip`, `.chip.on` (filter chips)
- `.tabs` holding `.tab`, `.tab.on`
- `.card` (a bordered surface), `.pane` (a side panel with its own scroll)
- `.tile`, `.tile.sel` (what `formatCard` returns)
- `.grid` (auto-fill tiles, min 150px), `.row` (flex row, gap, centred), `.stack`
  (flex column, gap), `.spread` (flex row, space between)
- `.split` (two columns: main and a 300px side pane), `.split3` (220px, main, 300px);
  both fill the window body's height and stack under 900px
- `.kv` holding `dt`/`dd` pairs in two columns
- `.field` (label over an input/select), inputs, selects, checkboxes, radios styled
- `.badge`, `.badge.ok`, `.badge.adapt`, `.badge.ask`, `.badge.new`
- `.tree` holding `.tree-item`, `.tree-item.sub`, `.tree-item.on`
- `.sheet-back` (covers the window body, dims it, centres its child) and `.sheet`
  (a dialog inside the window, max-height with its own scroll)
- `.h1`, `.h2`, `.muted`, `.small`, `.mono`
- `.toolbar` (a strip across the top of the window body)

### Tokens (in `:root` of `css/shell.css`; flows use only these, no raw colours)

`--bg` (stage), `--surface` (window and cards), `--surface-2` (rail, panes), `--line`,
`--ink`, `--ink-2` (secondary text), `--accent`, `--accent-ink` (text on accent),
`--accent-wash` (selected fill), `--ok`, `--ok-wash`, `--adapt`, `--adapt-wash`,
`--ask`, `--ask-wash`, `--paper` (the drawn sheet), `--guide` (margin and column
guides), `--radius`, `--font-ui`, `--font-pub`, `--font-mono`.

Design direction: a quiet working tool for print people. Cool grey neutrals leaning
slightly blue, ink near black-blue, accent a process cyan-blue (around #0c7fb0 in light,
lighter in dark), `--ask` a process magenta, `--adapt` an amber, `--ok` a green.
`--font-ui` IBM Plex Sans, `--font-mono` IBM Plex Mono (sizes and measurements are set
in mono with tabular figures), `--font-pub` Newsreader (used only for publication titles
and on drawn pages). Load them from Google Fonts with real fallbacks. Light palette in
bare `:root`; dark under `@media (prefers-color-scheme: dark)` guarded as
`:root:not([data-theme="light"])`, and again under `:root[data-theme="dark"]`; the drawn
sheet stays light paper in both. Small radii, 1px lines, no gradients, no emoji, no
shadows except under the window and dialogs. Visible keyboard focus.

## The four walkthroughs

Each step's `doing` is what the person does, in the second person, one sentence. `why`
is one sentence on what the program is doing for them. Screens must look like a real
working program with believable content from `js/data.js`, never empty placeholders.
Controls that are part of the story work (selecting, typing, toggling update the
screen); everything else may be inert. Exactly one element per step carries `.go` and
calls `ctx.next()`, except a final step, which has none.

### start: "Start a publication" (window: "Home")
1. **Home.** A shelf of the three publications (title in `--font-pub`, its format name
   and medium, pages, edited) and a "New publication" button (`.go`).
2. **Choose a format.** Chips to filter by medium (All, Book, Magazine, Handout) over a
   grid of the installed formats as `formatCard`s; clicking one selects it and fills
   the side `inspector`. A quiet "Get more formats" and "Make your own" link row under
   the grid (inert here). "Use this format" (`.go`) in the side pane. Default selection:
   Trade paperback.
3. **Answer what the format asks.** A dialog titled with the format name. Its fields
   come from the chosen medium's `asks` (so a Book asks title, author, chapters; a
   Magazine asks name, issue, features), prefilled with the examples. One line: "These
   questions come from the Book medium." "Create" (`.go`).
4. **The publication opens.** `split3`: a parts tree built from the medium's parts and
   the answers (twelve chapters if 12 was typed); page thumbnails in the middle
   (spreads if the page is facing, a few with lines, labelled with page roles such as
   "Title page", "Chapter opener"); right pane headed "Format" showing the format name,
   medium and a compact inspector, with a "Change format" button (inert).

### get: "Get a format" (window: "Formats")
1. **The format library.** Tabs "On this computer" (on) and "Available". The installed
   formats grouped under their medium names. A toolbar with "Import from a file" (inert
   here) and the Available tab is `.go`.
2. **Browse what is available.** The four not-installed formats as cards with maker,
   size on disk and their `about` line. Selecting one fills the inspector. Academic
   journal is selected by default and its inspector shows a `badge new` line: "Brings a
   new medium: Journal". "Look inside" on it is `.go`.
3. **Look inside before installing.** A dialog for Academic journal: who made it,
   version, size; the four sections in full; the Journal medium's parts and rules; a
   plain statement "A format is data only. Nothing in it runs. Installing it adds 1
   format and 1 medium." "Install" (`.go`).
4. **Installed.** Back on "On this computer": a new "Journal" group holding Academic
   journal with a `badge new`; a toast "Academic journal installed"; the format marked
   installed (set a flag in `memo`, do not change `DATA`). "Import from a file" is `.go`.
5. **Import one from a file.** A dialog showing a file `field-guide.verityformat` being
   read, then a report in graded states: carries over (Medium: Field guide, 3 part
   kinds; Page: 120 × 190 mm; 12 styles); adapted (2 styles ask for a font that is not
   on this computer, shown with the replacement and a select to choose another);
   needs your decision (it names a line breaking scheme "TeX" that is not installed:
   radio "Use Exact instead" / "Keep the name and warn me until TeX is installed").
   "Add to my formats" closes it with a toast. Final step.

### make: "Make your own format" (window: "New format")
A six-step maker. Keep a row of the six step names across the top of the window
(Start, Medium, Page, Type, Output, Save) marking where you are, and a live preview
pane on the right in steps 2 to 5 (a spread drawn from the current choices with
`pageThumb`, plus a one-line summary). All choices live in `ctx.memo.draft`.
1. **Start from something.** Three choices as cards: "A copy of a format" (with a
   select of installed formats, default Feature magazine), "Blank", "From a publication
   you have open". Continue is `.go`. The walkthrough's story is a "Field guide".
2. **Medium: say what it is made of.** A select "Use a medium you have" or "Make a new
   medium", preset to new, named "Field guide". An editable list of part kinds: each
   row has a name input, what it holds (comma text), a "repeats" checkbox and a remove
   button; "Add a part kind" adds a row. Prefilled: Cover; Key (holds: Key spread);
   Species entry (holds: Entry opener, Entry pages; repeats); Glossary. Under it the
   rules as checkboxes taken from the copied format's medium, with their sentences.
   The preview pane shows the parts as a small tree that updates as you type.
3. **Page: size, margins, columns.** Number inputs for width and height in mm, a
   select of common sizes (A5, 120 × 190 mm, 6 × 9 in, Letter, A4) that fills them,
   four margin inputs, columns 1 to 4, a facing pages checkbox. The preview redraws on
   every input. Start at 120 × 190 mm with 2 columns.
4. **Type: styles and line breaking.** A short list of styles (Body, Heading, Species
   name, Caption, Key entry) each with a size/leading text input, and four selects:
   line breaking preset (Body, Headline), scheme (Exact; "TeX, not installed" disabled),
   search (Whole paragraph, First fit), last line (Free to be short, Judged like the
   others). One muted sentence per select saying what it means in plain words.
5. **Output: what it can be exported as.** Checkboxes: Print PDF (PDF/X-4) with a bleed
   input in mm; Reading PDF (PDF/UA-2); two disabled ones marked "later": EPUB, Web
   page. When Print is on and bleed is 0, show an `adapt` note that pictures will stop
   at the trim edge.
6. **Save and share.** A name input ("Field guide, pocket"), the finished format shown
   with the same four-section layout as `Shell.inspector` (build a format-shaped object
   from the draft and pass it with `opts.medium`), and two buttons: "Save to my
   formats" (toast, then shows it as a card with `badge new`) and "Copy as a file to
   share" (shows a note that the file is `field-guide-pocket.verityformat`, data
   only). Final step.

### switch: "Change a publication's format" (window: "Tide Tables")
1. **A book that should become a magazine serial.** The open publication Tide Tables
   (Trade paperback, Book): parts tree (Front matter, 12 chapters, Back matter), page
   spreads, right pane "Format" with "Change format" as `.go`.
2. **Pick the format to change to.** A dialog with installed formats as cards, the
   current one marked "Current". Selecting shows a two-column comparison of the four
   sections, current against chosen, with differing lines marked. Default choice:
   Feature magazine. "See what would change" (`.go`). One line: "Nothing changes yet."
3. **Read the report before anything changes.** Three groups, each with a count:
   - Carries over: all text of 12 stories; 9 of 14 styles match by name; 41 pictures;
     the contents list.
   - Adapted: page size 6 × 9 in to 8⅜ × 10⅞ in, so every page is laid out again;
     1 column becomes 3; 12 chapters become 12 features; 5 styles with no match are
     kept as the publication's own styles.
   - Needs your decision (each a radio pair, the first preselected): running heads have
     no place in the Magazine medium (Drop them / Keep them as a publication rule);
     3 footnotes, and this medium has no footnote place (Turn into notes at the end of
     each feature / Keep at the foot of the page as a publication rule); chapters start
     on a right-hand page, features need not (Follow the magazine / Keep right-hand
     starts as a publication rule); the Index part has no part kind to go to (Keep as
     a department named Index / Leave out of the publication, kept in the saved copy).
   A footer: "A copy of the publication as it is now is kept. One Undo brings it
   back." and "Change format" (`.go`). The radios work and are remembered in `memo`.
4. **The publication in its new format.** The same workspace now on Feature magazine:
   tree of Cover, Contents, departments (Index if kept), 12 features; three-column
   spreads; right pane showing the new format, an `adapt` line "Laid out again: 212
   pages became 148", a list of the decisions taken, and "Undo change of format"
   (clicking it goes back to step 1 with a toast). If "as a publication rule" was
   chosen anywhere, show a line "This publication has N rules of its own on top of its
   format" with N computed. Final step.

## Quality bar

- No console errors. Entering any step directly works.
- Nothing clipped; text wraps. Works at 1100 × 700 and at 400px wide (panes stack).
- British spelling in what the person reads. Short plain sentences. No em-dash asides.
- Do not write to any file but yours, and do not run git.
- This machine's write hook refuses the first write of each new file and asks for
  four facts (who loads the file, that nothing else serves the purpose, any data
  layout, the instruction quoted). State them in your reply text and write again.
  The instruction to quote is: "make a shell version of the user interface and how
  selecting different formats and mediums or creating our own can go". A similar hook
  may refuse the first shell command; state the request and what the command checks,
  then run it again.
