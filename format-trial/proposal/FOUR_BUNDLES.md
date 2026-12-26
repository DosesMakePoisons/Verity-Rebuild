# Four bundles written out in pieces

A paper exercise. Nothing here is built and no syntax is ruled. The aim is to write
Book, Magazine, Screenplay (with Stage play) and Comic book completely in the ten
pieces of the proposal, and to record every place where that would not go down.

Written 2026-12-26. It follows Part 4 of "Mediums and formats: the theory and how it
fits the code".

---

## 1. The notation

A file holds **bundles** and **pieces**. A piece is one block. A bundle is a list of
pieces and the bundle it builds on.

```
bundle "Name"  builds on "Other"  maker "Who"  version 1
  uses kinds "name", order "name", lead "name", looks "name", page "name",
       collectors "name", placement "name", workspace "name", values "name",
       editions "name"

piece kinds "name"
  ...one declaration to a line...
```

Rules of the notation:

- **A name in "double quotes" is declared in some piece.** Every quoted name used must
  be declared in this bundle or in one it builds on.
- **A name in [square brackets] comes from the program.** These are the fixed
  catalogue: capabilities, events, actions, views, tools, outputs, kinds of value and
  collector operations. A bundle may use them and may not add to them. Section 8 lists
  every one this exercise used.
- **Units are always written:** `mm`, `pt`, `in`, `px`, `lines`. Type is written
  `size/leading`, as in `10.5/14 pt`.
- **A bundle that builds on another** takes all its pieces. Using a piece of the same
  type replaces the whole piece. `adds` and `drops` inside a piece change it in part.
- **`rule`** lines may appear in the collectors, placement and editions pieces. A rule
  is `when [event] ... then [action] ...`.
- **`carries`** lists the facts a kind holds, each as `name: [kind of value]`. A fact
  marked `worked out` is filled by a collector and never typed.

The ten piece types and the words each may use:

| Piece | Lines it may hold |
|---|---|
| kinds | `docket`, `span`, `story`, `text`, `inline`, `frame`, `object` |
| order | `project holds`, `"X" holds`, `after "X" enter gives "Y" tab offers ...`, `pair` |
| lead | `in "docket kind" frames are [by rule] / [by hand]`, `repeat from` |
| looks | `look "kind" ...` |
| page | `sheet`, `bleed`, `margins`, `columns`, `grid`, `direction`, `parent`, `layout` |
| collectors | `collect "name" ...`, `rule` |
| placement | one line for each capability's settings, `rule` |
| workspace | `opens on`, `main move`, `tools`, `keys`, `outline shows` |
| values | `ask`, `hold` |
| editions | `edition "name" ...`, `rule` |

---

## 2. The general bundle

Every other bundle builds on this.

```
bundle "general"  maker "Verity"  version 1
  uses kinds "general kinds", order "general order", lead "general lead",
       looks "general looks", page "general page", collectors "general collectors",
       placement "general placement", workspace "general workspace",
       values "general values", editions "general editions"

piece kinds "general kinds"
  docket "Run"
  story  "Story"
  text   "Body"
  inline "Emphasis"
  inline "Strong"
  frame  "Text frame"
  frame  "Picture frame"
  object "Picture"   carries source: [file], description: [text]

piece order "general order"
  project holds "Run" many
  "Run" holds "Story" many
  "Story" holds "Body" many
  after "Body" enter gives "Body"

piece lead "general lead"
  in "Run" frames are [by rule] from parent "plain page"

piece looks "general looks"
  look "Body"      face "Serif" 11/15 pt  align left  indent first 0 mm  space before 0 pt after 6 pt
  look "Emphasis"  slant italic
  look "Strong"    weight bold

piece page "general page"
  sheet 210 x 297 mm   facing no
  margins top 25 mm bottom 25 mm inside 25 mm outside 25 mm
  columns 1
  parent "plain page"
    "Text frame" fills the margins

piece collectors "general collectors"
  collect "page number"  [count] pages across the project  style arabic

piece placement "general placement"
  [break lines]  preset "Body"  scheme "Exact"  search "Whole paragraph"
  [flow]         widows 2 lines  orphans 2 lines
  [paginate]     add pages as the text needs, take them away when it does not

piece workspace "general workspace"
  opens on [Write]
  main move "Type"
  tools [Styles], [Pages]
  keys  enter [next kind]   tab [change kind]

piece values "general values"
  ask  "Title"     [text]
  ask  "Author"    [name]
  hold "Language"  [choice] of "English (UK)", "English (US)"   default "English (UK)"

piece editions "general editions"
  edition "Reading"  output [reading pdf]
```

---

## 3. Book, and the format Trade paperback

The Book bundle holds what a book is. The format holds how this one looks.

```
bundle "Book"  builds on "general"  maker "Verity"  version 1
  uses kinds "book kinds", order "book order", lead "book lead",
       collectors "book collectors", workspace "book workspace", values "book values"

piece kinds "book kinds"
  drops docket "Run"
  docket "Front matter"
  docket "Chapter"        carries number: [count] worked out, title: [text] worked out
  docket "Plates"
  docket "Back matter"

  text "Half title"
  text "Book title"
  text "Subtitle"
  text "Author line"
  text "Imprint line"
  text "Dedication"
  text "Contents heading"
  text "Contents entry"    carries target: [link] worked out, page: [count] worked out
  text "Chapter number"    worked out
  text "Chapter title"
  text "Epigraph"
  text "Epigraph source"
  text "Body"
  text "Block quote"
  text "Verse"
  text "Section break"
  text "Note text"         carries number: [count] worked out
  text "Caption"
  text "Index heading"
  text "Index entry"       carries term: [text] worked out, pages: [list] worked out
  text "Running head"      worked out
  text "Folio"             worked out

  inline "Note mark"       carries note: [link]
  inline "Index mark"      carries term: [text], under: [text]

  frame "Note area"
  object "Note"            carries text: "Note text"

piece order "book order"
  project holds "Front matter" once, "Chapter" many, "Plates" any, "Back matter" once   in this order
  "Front matter" holds "Half title", "Book title", "Subtitle", "Author line",
                       "Imprint line", "Dedication", "Contents heading", "Contents entry"
  "Chapter" holds "Chapter number" once, "Chapter title" once, "Epigraph" any,
                  "Epigraph source" any, then "Body", "Block quote", "Verse",
                  "Section break", "Picture", "Caption" in any order
  "Plates" holds "Picture", "Caption"
  "Back matter" holds "Body", "Index heading", "Index entry"

  after "Chapter title"    enter gives "Body"            tab offers "Epigraph"
  after "Epigraph"         enter gives "Epigraph source" tab offers "Body"
  after "Epigraph source"  enter gives "Body"
  after "Body"             enter gives "Body"            tab offers "Block quote", "Verse", "Section break"
  after "Block quote"      enter gives "Body"            tab offers "Block quote"
  after "Verse"            enter gives "Verse"           tab offers "Body"
  after "Section break"    enter gives "Body"
  after "Caption"          enter gives "Body"

piece lead "book lead"
  in "Front matter" frames are [by rule] from parent "display page"
  in "Chapter"      frames are [by rule] from parent "chapter opener" for the first page, then "body page"
  in "Plates"       frames are [by hand]
  in "Back matter"  frames are [by rule] from parent "body page"

piece collectors "book collectors"
  collect "page number"     [count] pages   style roman lower in "Front matter"
                            [restart at] first "Chapter" style arabic
  collect "chapter number"  [count] "Chapter" dockets   fills "Chapter number" and "Chapter".number
  collect "chapter title"   [first in docket] "Chapter title"   fills "Chapter".title
  collect "contents"        [gather] "Chapter title" [with page number]
                            makes "Contents entry" in "Front matter" after "Contents heading"
  collect "head left"       value "Title"                             fills "Running head" on left pages
  collect "head right"      [nearest before] "Chapter title"          fills "Running head" on right pages
  collect "note number"     [count] "Note mark"  [restart at] each "Chapter"   fills "Note text".number
  collect "notes"           [gather] "Note" whose "Note mark" lands on the page   shows in "Note area"
  collect "index"           [gather] "Index mark" [with page number]  [sort] by term  [merge runs]
                            makes "Index entry" in "Back matter" after "Index heading"

  rule when [docket starts] "Chapter" then [start on] a right-hand page, [add page] from parent "blank" if needed
  rule when [kind is placed] "Body" following "Chapter title", "Section break" or "Block quote"
       then [set look] "Body, first"

piece workspace "book workspace"
  opens on [Write]
  main move "Pour"
  tools [Styles], [Chapters], [Notes], [Contents], [Index], [Pages], [Page settings]
  keys  enter [next kind]   tab [change kind]
  outline shows "Chapter" with number, title, pages

piece values "book values"
  ask  "Title"      [text]
  ask  "Subtitle"   [text]  may be empty
  ask  "Author"     [name]
  ask  "Chapters to start with"  [count]  default 12   then [make docket] "Chapter" that many
  hold "Publisher"  [text]
  hold "Year"       [count]
  hold "ISBN"       [text]
```

```
bundle "Trade paperback"  builds on "Book"  maker "Verity"  version 1
  uses looks "trade looks", page "trade page", placement "trade placement",
       editions "trade editions"

piece looks "trade looks"
  look "Body"             face "Serif" 10.5/14 pt  align justified  indent first 5 mm  space before 0 after 0  hyphens yes
  look "Body, first"      as "Body"  indent first 0 mm
  look "Half title"       face "Serif" 14/18 pt  align centre  case small capitals  space before 60 mm
  look "Book title"       face "Serif" 28/32 pt  align centre  space before 50 mm
  look "Subtitle"         face "Serif" 14/18 pt  align centre  slant italic  space before 6 mm
  look "Author line"      face "Serif" 14/18 pt  align centre  space before 20 mm
  look "Imprint line"     face "Serif" 8/11 pt   align left
  look "Dedication"       face "Serif" 10.5/14 pt  align centre  slant italic  space before 60 mm
  look "Contents heading" face "Serif" 16/20 pt  align centre  space after 12 mm
  look "Contents entry"   face "Serif" 10.5/16 pt  align left  page number at right with leader dots
  look "Chapter number"   face "Serif" 12/14 pt  align centre  case small capitals  before text "Chapter "
  look "Chapter title"    face "Serif" 20/24 pt  align centre  space before 6 mm  after 14 mm  line breaking "Headline"
  look "Epigraph"         face "Serif" 9.5/13 pt  align left  slant italic  indent left 20 mm right 10 mm
  look "Epigraph source"  face "Serif" 9.5/13 pt  align right  before text "— "  space after 8 mm
  look "Block quote"      face "Serif" 9.5/13 pt  align justified  indent left 6 mm right 6 mm  space before 7 pt after 7 pt
  look "Verse"            face "Serif" 10/14 pt  align left  indent left 10 mm  each line kept whole
  look "Section break"    text "* * *"  align centre  space before 14 pt after 14 pt
  look "Note text"        face "Serif" 8/10.5 pt  align justified  number before text, then a space
  look "Note mark"        raised  size 60%
  look "Caption"          face "Serif" 8.5/11 pt  align left  slant italic
  look "Index heading"    as "Contents heading"
  look "Index entry"      face "Serif" 8.5/11 pt  align left  indent hanging 4 mm
  look "Running head"     face "Serif" 8/10 pt  case small capitals  align outside
  look "Folio"            face "Serif" 9/10 pt  align outside
  look "Note area"        rule above 0.25 pt, 20 mm long   space above 4 mm

piece page "trade page"
  sheet 152.4 x 228.6 mm   facing yes
  bleed 3 mm
  margins top 19 mm bottom 22 mm inside 22 mm outside 16 mm
  columns 1
  parent "body page"
    "Text frame" fills the margins
    "Note area" at the foot of the "Text frame"
    furniture "Running head" 8 mm above the margins, shows "head left" or "head right"
    furniture "Folio" on the head line, at the outside, shows "page number"
  parent "chapter opener"
    "Text frame" fills the margins, starting 55 mm below the top margin
    "Note area" at the foot of the "Text frame"
    furniture "Folio" 8 mm below the margins, centred, shows "page number"
  parent "display page"
    "Text frame" fills the margins
  parent "blank"

piece placement "trade placement"
  [break lines]  preset "Body"  scheme "Exact"  search "Whole paragraph"
  [break lines]  for "Chapter title": preset "Headline"
  [flow]         widows 2 lines  orphans 2 lines
  [flow]         keep "Chapter number" with next,  keep "Chapter title" with next 2 lines
  [flow]         keep "Epigraph" with "Epigraph source"
  [flow]         "Verse" splits only between lines
  [float]        "Picture" with its "Caption": top of page, then next page
  [float]        "Note area" at most one third of the "Text frame"; a note may run on to the next page
  [paginate]     add pages as the text needs
  rule when [text does not fit] in "Plates" then [warn] "A plate's caption does not fit its frame"

piece editions "trade editions"
  edition "Print"    output [print pdf]   standard "PDF/X-4"  with bleed
  edition "Reading"  output [reading pdf] standard "PDF/UA-2"  single pages
  edition "E-book"   output [epub]        page none
                     hides "Running head", "Folio", "Note area"
                     shows "Note" at the end of its "Chapter", linked from its "Note mark"
```

---

## 4. Magazine, the format Feature magazine, and one feature that departs

```
bundle "Magazine"  builds on "general"  maker "Verity"  version 1
  uses kinds "magazine kinds", order "magazine order", lead "magazine lead",
       collectors "magazine collectors", workspace "magazine workspace",
       values "magazine values"

piece kinds "magazine kinds"
  drops docket "Run"
  docket "Cover"
  docket "Contents"
  docket "Department"   carries name: [text]
  docket "Feature"      carries title: [text] worked out, writer: [name] worked out
  docket "Advertising"

  story "Main story"
  story "Sidebar"
  story "Furniture text"

  text "Masthead"
  text "Issue line"        worked out
  text "Cover line"
  text "Kicker"            worked out
  text "Headline"
  text "Standfirst"
  text "Byline"            carries writer: [name]
  text "Body"
  text "Crosshead"
  text "Pull quote"
  text "Caption"
  text "Credit"
  text "Sidebar heading"
  text "Sidebar body"
  text "Contents entry"    carries page: [count] worked out
  text "Jump line"         worked out
  text "Folio"             worked out
  text "Running foot"      worked out

  inline "End mark"        worked out
  inline "Drop capital"

  frame "Text frame"
  frame "Picture frame"
  frame "Sidebar box"
  frame "Pull quote box"
  frame "Furniture frame"
  frame "Advertisement"    carries advertiser: [text], size: [choice] of "Full page", "Half page", "Quarter page"

piece order "magazine order"
  project holds "Cover" once first, then "Contents", "Department", "Feature", "Advertising" in the author's order
  "Cover" holds "Furniture text" with "Masthead", "Issue line", "Cover line"
  "Contents" holds "Furniture text" with "Contents entry"
  "Department" holds "Main story" many, "Sidebar" any
  "Feature" holds "Main story" once, "Sidebar" any
  "Main story" holds "Headline" once, "Standfirst" any, "Byline" any, then "Body", "Crosshead", "Pull quote"
  "Sidebar" holds "Sidebar heading" once, then "Sidebar body"
  "Picture frame" holds "Picture", and may have "Caption", "Credit"

  after "Headline"        enter gives "Standfirst"    tab offers "Byline", "Body"
  after "Standfirst"      enter gives "Byline"        tab offers "Body"
  after "Byline"          enter gives "Body"
  after "Body"            enter gives "Body"          tab offers "Crosshead", "Pull quote"
  after "Crosshead"       enter gives "Body"
  after "Pull quote"      enter gives "Body"
  after "Sidebar heading" enter gives "Sidebar body"
  after "Sidebar body"    enter gives "Sidebar body"
  after "Caption"         enter gives "Credit"

piece lead "magazine lead"
  in "Cover"        frames are [by hand]
  in "Contents"     frames are [by hand]
  in "Department"   frames are [by hand] starting from parent "department page"
  in "Feature"      frames are [by hand] starting from parent "feature page"
  in "Advertising"  frames are [by hand]

piece collectors "magazine collectors"
  collect "page number"   [count] pages across the project   style arabic
  collect "feature title" [first in docket] "Headline"        fills "Feature".title
  collect "feature writer" [first in docket] "Byline".writer  fills "Feature".writer
  collect "kicker"        "Department".name                    fills "Kicker"
  collect "issue line"    values "Issue number", "Issue date", "Cover price"   fills "Issue line"
  collect "running foot"  values "Magazine name", "Issue date"                 fills "Running foot"
  collect "contents"      [gather] "Feature" title, "Standfirst" [with page number]
                          and "Department" name [with page number]
                          makes "Contents entry" in "Contents"
  collect "jump to"       page of the next "Text frame" in the story's chain   fills "Jump line" as "Continued on page N"
  collect "jump from"     page of the previous "Text frame" in the chain       fills "Jump line" as "Continued from page N"
  collect "copy fit"      [measure] each story's text against its frames, in lines over or under
  collect "ad list"       [gather] "Advertisement" advertiser, size [with page number]   shown in [Outline]

  rule when [story jumps] "Main story" then [add mark] "Jump line" at the foot of the frame it leaves
                                         and [add mark] "Jump line" at the head of the frame it enters
  rule when [story ends] "Main story" then [add mark] "End mark" after its last word
  rule when [text does not fit] any story then [warn] with the count from "copy fit"

piece workspace "magazine workspace"
  opens on [Arrange]
  main move "Place"
  tools [Frames], [Pictures], [Furniture], [Grid], [Threads], [Colour], [Copy fit], [Styles], [Pages]
  keys  enter [next kind]   tab [change kind]
  outline shows "Department", "Feature" with title, writer, pages, and "copy fit"

piece values "magazine values"
  ask  "Magazine name"  [text]
  ask  "Issue number"   [text]
  ask  "Issue date"     [date]
  ask  "Departments"    [list] of [text]   then [make docket] "Department" for each, with that name
  ask  "Features to start with"  [count]  default 4   then [make docket] "Feature" that many
  hold "Cover price"    [text]
  hold "Accent colour"  [colour]  default "Process cyan"
```

```
bundle "Feature magazine"  builds on "Magazine"  maker "Verity"  version 1
  uses looks "feature mag looks", page "feature mag page",
       placement "feature mag placement", editions "feature mag editions"

piece looks "feature mag looks"
  look "Body"            face "Serif" 9/11.5 pt  align justified  indent first 3.5 mm  hyphens yes  on the baseline grid
  look "Drop capital"    3 lines deep
  look "Headline"        face "Display" 36/38 pt  align left  line breaking "Headline"
  look "Standfirst"      face "Sans" 13/17 pt  align left  space after 4 mm
  look "Byline"          face "Sans" 8/10 pt  case capitals  tracking 60  before text "By "
  look "Crosshead"       face "Sans" 9.5/11.5 pt  weight bold  space before 11.5 pt
  look "Pull quote"      face "Display" 20/23 pt  align left  colour "Accent colour"
  look "Caption"         face "Sans" 7.5/9.5 pt  align left
  look "Credit"          face "Sans" 6/8 pt  case capitals
  look "Sidebar heading" face "Sans" 11/13 pt  weight bold  colour "Accent colour"
  look "Sidebar body"    face "Sans" 8.5/11.5 pt  align left
  look "Kicker"          face "Sans" 8/10 pt  case capitals  tracking 80  colour "Accent colour"
  look "Masthead"        face "Display" 90/90 pt  align centre
  look "Issue line"      face "Sans" 8/10 pt  case capitals
  look "Cover line"      face "Sans" 16/18 pt  weight bold
  look "Contents entry"  face "Sans" 10/13 pt  page number before text, weight bold
  look "Jump line"       face "Sans" 7/9 pt  slant italic  align right
  look "Folio"           face "Sans" 8/10 pt  weight bold  align outside
  look "Running foot"    face "Sans" 7/10 pt  case capitals  align outside
  look "End mark"        text "■"  colour "Accent colour"  size 70%
  look "Sidebar box"     fill "Accent colour" 12%  inset 3 mm
  look "Pull quote box"  rule above 1 pt "Accent colour"
  look "Picture frame"   no border

piece page "feature mag page"
  sheet 212.7 x 276.2 mm   facing yes
  bleed 3 mm
  margins top 15 mm bottom 18 mm inside 16 mm outside 13 mm
  grid 12 units across, gutter 4 mm, baseline 11.5 pt from the top margin
  columns 3
  parent "feature page"
    furniture "Folio" 8 mm below the margins, at the outside, shows "page number"
    furniture "Running foot" on the folio line, 10 mm in from the folio, shows "running foot"
  parent "feature opener"  builds on "feature page"
    no "Running foot"
  parent "department page"  builds on "feature page"
    furniture "Kicker" 7 mm above the margins, at the outside, shows "kicker"
  parent "cover"
  parent "advert"

piece placement "feature mag placement"
  [tidy]         snap frame edges to the grid within 3 mm
  [thread]       frames of one story are linked in the order the author links them
  [flow]         widows 2 lines  orphans 2 lines   "Crosshead" kept with next 2 lines
  [break lines]  preset "Body"  scheme "Exact"  search "Whole paragraph"
  [break lines]  for "Headline", "Pull quote", "Standfirst": preset "Headline"
  [wrap]         text keeps 4 mm clear of "Picture frame", "Pull quote box", "Sidebar box"
  [attach]       "Caption" and "Credit" to their "Picture frame"
  [paginate]     never: pages are added and removed by the author

piece editions "feature mag editions"
  edition "Print"    output [print pdf]   standard "PDF/X-4"  with bleed, as spreads no
  edition "Reading"  output [reading pdf] standard "PDF/UA-2"  reading order from [reading order] within each story,
                     stories in the order: "Main story", then "Sidebar", then furniture
```

**One feature that departs.** A long read that sets its own look: two wide columns,
a large headline, a picture across the opening spread, no folio on the opener. It is a
bundle whose scope is one kind of docket, so it holds only the pieces it changes.

```
bundle "Long read"  builds on "Feature magazine"  for docket "Feature"  maker "Estuary"  version 1
  uses looks "long read looks", page "long read page"

piece looks "long read looks"
  adds
  look "Headline"     face "Display" 64/62 pt  align left  colour "Paper"
  look "Standfirst"   face "Serif" 15/20 pt  slant italic
  look "Body"         face "Serif" 10/13 pt  align justified  indent first 4 mm  on the baseline grid
  look "Drop capital" 5 lines deep  colour "Accent colour"
  look "Pull quote"   face "Display" 26/28 pt  align centre

piece page "long read page"
  adds
  margins top 20 mm bottom 22 mm inside 20 mm outside 24 mm
  grid baseline 13 pt from the top margin
  columns 2
  parent "long read opener"  builds on "feature opener"
    "Picture frame" across both pages, to the bleed
    no "Folio"
  parent "long read page"  builds on "feature page"
```

How the project says which feature takes it. This line is the project's own, not part
of any bundle:

```
docket "The Last Ferry" of kind "Feature" uses bundle "Long read"
```

---

## 5. Screenplay, two formats, and Stage play

```
bundle "Screenplay"  builds on "general"  maker "Verity"  version 1
  uses kinds "screenplay kinds", order "screenplay order", lead "screenplay lead",
       collectors "screenplay collectors", workspace "screenplay workspace",
       values "screenplay values"

piece kinds "screenplay kinds"
  drops docket "Run", text "Body"
  docket "Title page"
  docket "Script"

  span "Scene"   begins at "Scene heading"
                 carries number: [count] worked out, length: [length] worked out

  text "Script title"
  text "Credit"
  text "Author line"
  text "Contact"
  text "Draft line"       worked out
  text "Scene heading"    carries setting: [choice] of "INT.", "EXT.", "INT./EXT.",
                                  place: [text], time: [choice] of "DAY", "NIGHT", "DAWN", "DUSK", "CONTINUOUS", "LATER"
  text "Action"
  text "Character"        carries name: [name], extension: [choice] of none, "V.O.", "O.S.", "CONT'D"
  text "Parenthetical"
  text "Dialogue"         carries speaker: [name] worked out
  text "Transition"
  text "Shot"
  text "Page number"      worked out
  text "Scene number"     worked out
  text "More mark"        worked out
  text "Revision mark"    worked out

piece order "screenplay order"
  project holds "Title page" once, "Script" once   in this order
  "Title page" holds "Script title", "Credit", "Author line", "Contact", "Draft line"
  "Script" holds "Story" once
  "Story" holds "Scene heading", "Action", "Character", "Parenthetical", "Dialogue", "Transition", "Shot"
  "Character" must be followed by "Dialogue" or "Parenthetical"
  "Parenthetical" must be followed by "Dialogue"

  after "Scene heading"  enter gives "Action"          tab offers "Character"
  after "Action"         enter gives "Action"          tab offers "Character", "Scene heading", "Transition", "Shot"
  after "Character"      enter gives "Dialogue"        tab offers "Parenthetical"
  after "Parenthetical"  enter gives "Dialogue"
  after "Dialogue"       enter gives "Character"       tab offers "Action", "Parenthetical", "Scene heading"
  after "Transition"     enter gives "Scene heading"   tab offers "Action"
  after "Shot"           enter gives "Action"

  pair "Dual dialogue" sets two runs of "Character", "Parenthetical", "Dialogue" side by side

piece lead "screenplay lead"
  in "Title page" frames are [by rule] from parent "title page"
  in "Script"     frames are [by rule] from parent "script page"

piece collectors "screenplay collectors"
  collect "page number"   [count] pages of "Script"   style arabic   fills "Page number"
  collect "scene number"  [count] "Scene" spans        fills "Scene".number and "Scene number"
  collect "scene length"  [measure] each "Scene" in eighths of a page   fills "Scene".length
  collect "speaker"       [nearest before] "Character".name   fills "Dialogue".speaker
  collect "cast"          [gather] "Character".name [distinct], with a [count] of speeches   shown in [Outline]
  collect "places"        [gather] "Scene heading".place [distinct]
  collect "scene list"    [gather] "Scene" number, heading, length, speakers   shown in [Outline]
  collect "draft line"    values "Draft date", "Revision"   fills "Draft line"

  rule when [kind crosses a page end] "Dialogue"
       then [add mark] "More mark" with text "(MORE)" under the part that stays
        and [repeat] its "Character" at the head of the next page with " (CONT'D)" after the name
  rule when [numbering is locked] and [kind is inserted after lock] "Scene heading"
       then [number as] the scene before it and a letter: 12A, 12B
  rule when [numbering is locked] and [text does not fit] on a locked page
       then [add page] numbered as that page and a letter: 34A
  rule when [kind changes after lock] any text then [add mark] "Revision mark" with text "*" in the right margin of each changed line

piece workspace "screenplay workspace"
  opens on [Write]
  main move "Next"
  tools [Kind of line], [Scenes], [Cast], [Revisions], [Lock numbering]
  keys  enter [next kind]   tab [change kind]   right arrow at the end of a line [take suggestion]
  suggest for "Character".name from "cast", the speaker before last first
  suggest for "Scene heading".place from "places"
  outline shows "scene list", "cast"

piece values "screenplay values"
  ask  "Title"       [text]
  ask  "Written by"  [list] of [name]
  hold "Based on"    [text]  may be empty
  hold "Contact"     [text]
  hold "Draft date"  [date]
  hold "Revision"    [choice] of "White", "Blue", "Pink", "Yellow", "Green", "Goldenrod"   default "White"
```

```
bundle "Feature screenplay"  builds on "Screenplay"  maker "Verity"  version 1
  uses looks "screenplay looks", page "screenplay page",
       placement "screenplay placement", editions "screenplay editions"

piece looks "screenplay looks"
  every look: face "Fixed width" 12/12 pt  align left  hyphens no
  look "Scene heading"  case capitals  indent left 0 in  space before 24 pt
                        built as: setting, a space, place, " - ", time
  look "Action"         indent left 0 in  width 6.0 in  space before 12 pt
  look "Character"      case capitals  indent left 2.2 in  space before 12 pt
                        built as: name, then " (" extension ")" if there is one
  look "Parenthetical"  indent left 1.6 in  width 2.0 in  before text "("  after text ")"
  look "Dialogue"       indent left 1.0 in  width 3.5 in
  look "Transition"     case capitals  align right  space before 12 pt  after text ":"
  look "Shot"           case capitals  indent left 0 in  space before 12 pt
  look "Page number"    align right  after text "."
  look "Scene number"   hidden
  look "More mark"      indent left 2.2 in
  look "Revision mark"  hidden
  look "Script title"   case capitals  align centre  space before 3.5 in
  look "Credit"         align centre  space before 24 pt
  look "Author line"    align centre  space before 12 pt
  look "Contact"        align left  at the foot of the frame
  look "Draft line"     align right  at the foot of the frame

piece page "screenplay page"
  sheet 8.5 x 11 in   facing no
  margins top 1.0 in bottom 1.0 in left 1.5 in right 1.0 in
  columns 1
  parent "script page"
    "Text frame" fills the margins, 54 lines deep
    furniture "Page number" 0.5 in from the top, at the right margin, shows "page number", not on the first page
  parent "title page"
    "Text frame" fills the margins

piece placement "screenplay placement"
  [break lines]  scheme "Exact"  search "First fit"  ragged right  no hyphens
  [flow]         keep "Scene heading" with next 2 lines
  [flow]         keep "Character" with next,  keep "Parenthetical" with next
  [flow]         keep "Transition" with the line before
  [flow]         "Dialogue" splits only at the end of a sentence, with 2 lines or more on each side
  [flow]         "Action" splits only at the end of a sentence
  [paginate]     add pages as the text needs
  [lock]         off

piece editions "screenplay editions"
  edition "Reading"  output [reading pdf]  standard "PDF/UA-2"
  edition "Print"    output [print pdf]
  edition "Exchange" output [final draft file]
```

```
bundle "Shooting script"  builds on "Feature screenplay"  maker "Verity"  version 1
  uses looks "shooting looks", page "shooting page", collectors "shooting collectors",
       placement "shooting placement", editions "shooting editions"

piece looks "shooting looks"
  adds
  look "Scene number"   shown  face "Fixed width" 12/12 pt
  look "Revision mark"  shown
  look "Scene mark"     case capitals

piece page "shooting page"
  adds
  parent "script page"
    furniture "Scene number" in the left margin, 0.75 in from the paper edge, beside each "Scene heading"
    furniture "Scene number" in the right margin, 0.4 in from the paper edge, beside each "Scene heading"
    furniture "Draft line" 0.5 in from the top, at the left margin, shows "draft line"

piece collectors "shooting collectors"
  adds
  text "Scene mark"  worked out
  rule when [span crosses a page end] "Scene"
       then [add mark] "Scene mark" with text "(CONTINUED)" at the foot of the page, at the right
        and [add mark] "Scene mark" with text "CONTINUED:" at the head of the next page, with its "scene number"

piece placement "shooting placement"
  adds
  [lock]  on: page numbers and scene numbers

piece editions "shooting editions"
  adds
  edition "Revision pages"  output [print pdf]  only pages changed since the lock, paper colour from "Revision"
```

```
bundle "Stage play"  builds on "Screenplay"  maker "Verity"  version 1
  uses kinds "stage kinds", order "stage order", collectors "stage collectors",
       workspace "stage workspace", values "stage values"

piece kinds "stage kinds"
  drops text "Scene heading", "Action", "Parenthetical", "Transition", "Shot"
  drops span "Scene"
  docket "Characters page"
  span "Act"           begins at "Act heading"    carries number: [count] worked out
  span "Stage scene"   begins at "Scene heading"  carries number: [count] worked out, setting: [text]
  text "Act heading"
  text "Scene heading"     carries setting: [text]
  text "Stage direction"
  text "Cast entry"        carries name: [name] worked out, note: [text]
  inline "Direction"

piece order "stage order"
  project holds "Title page" once, "Characters page" once, "Script" once   in this order
  "Characters page" holds "Cast entry"
  "Story" holds "Act heading", "Scene heading", "Stage direction", "Character", "Dialogue"
  "Dialogue" may hold "Direction"
  after "Act heading"      enter gives "Scene heading"
  after "Scene heading"    enter gives "Stage direction"   tab offers "Character"
  after "Stage direction"  enter gives "Character"         tab offers "Stage direction", "Scene heading"
  after "Character"        enter gives "Dialogue"
  after "Dialogue"         enter gives "Character"         tab offers "Stage direction", "Scene heading", "Act heading"

piece collectors "stage collectors"
  drops "scene number", "scene length", "places", "scene list"
  collect "act number"    [count] "Act" spans   style roman capitals
  collect "scene number"  [count] "Stage scene" spans  [restart at] each "Act"
  collect "cast page"     [gather] "Character".name [distinct] in order of first speech
                          makes "Cast entry" in "Characters page"
  collect "scene list"    [gather] "Act", "Stage scene" number, setting, speakers   shown in [Outline]

piece workspace "stage workspace"
  opens on [Write]
  main move "Next"
  tools [Kind of line], [Acts and scenes], [Cast], [Cues]
  keys  enter [next kind]   tab [change kind]   right arrow at the end of a line [take suggestion]
  suggest for "Character".name from "cast", the speaker before last first
  outline shows "scene list", "cast"

piece values "stage values"
  ask  "Title"       [text]
  ask  "Written by"  [list] of [name]
  hold "Contact"     [text]
  hold "Draft date"  [date]
```

```
bundle "Manuscript play"  builds on "Stage play", takes page and editions from "Feature screenplay"
  uses looks "manuscript play looks", placement "manuscript play placement"

piece looks "manuscript play looks"
  every look: face "Fixed width" 12/12 pt  align left  hyphens no
  look "Act heading"      case capitals  align centre  space before 24 pt  built as: "ACT ", act number
  look "Scene heading"    case capitals  align centre  space before 12 pt  built as: "Scene ", scene number
  look "Stage direction"  indent left 2.5 in  slant italic  before text "("  after text ")"  space before 12 pt
  look "Direction"        slant italic  before text "("  after text ")"
  look "Character"        case capitals  align centre  space before 12 pt
  look "Dialogue"         indent left 0 in  width 6.0 in
  look "Cast entry"       indent hanging 2.0 in   built as: name in capitals, a tab, note

piece placement "manuscript play placement"
  [break lines]  scheme "Exact"  search "First fit"  ragged right  no hyphens
  [flow]         keep "Character" with next
  [flow]         keep "Act heading" with next,  keep "Scene heading" with next 2 lines
  [flow]         "Dialogue" splits only at the end of a sentence, with 2 lines or more on each side
  [paginate]     add pages as the text needs
  rule when [span starts] "Act" then [start on] a new page
```

---

## 6. Comic book, the format Standard comic, and a Scroll edition

```
bundle "Comic book"  builds on "general"  maker "Verity"  version 1
  uses kinds "comic kinds", order "comic order", lead "comic lead",
       collectors "comic collectors", workspace "comic workspace", values "comic values"

piece kinds "comic kinds"
  drops docket "Run", text "Body"
  docket "Cover"
  docket "Story pages"

  frame "Panel"        carries number: [count] worked out, starts scene: [yes or no],
                               description: "Panel description"
  frame "Balloon"      carries number: [count] worked out, speaker: [name],
                               voice: [choice] of "Speech", "Thought", "Whisper", "Shout", "Radio",
                               tail to: [point]
  frame "Caption box"  carries number: [count] worked out, voice: [choice] of "Narration", "Speaker", "Place and time"
  frame "Sound"        carries number: [count] worked out
  frame "Title block"

  text "Panel description"
  text "Balloon text"
  text "Caption text"
  text "Sound text"
  text "Issue title"
  text "Credits"          worked out
  text "Page heading"     worked out
  text "Panel heading"    worked out
  text "Line label"       worked out
  text "Folio"            worked out

  object "Art"   carries source: [file] or [sketch],
                         stage: [choice] of "None", "Thumbnail", "Pencils", "Inks", "Colours"

piece order "comic order"
  project holds "Cover" once, "Story pages" once   in this order
  a page of "Story pages" holds "Panel" many
  "Panel" holds "Art" once, and "Caption box", "Balloon", "Sound" in any number
  "Balloon" holds "Balloon text";  "Caption box" holds "Caption text";  "Sound" holds "Sound text"
  "Cover" holds "Art", "Title block" with "Issue title", "Credits"

  after "Panel description"  enter gives "Balloon text"   tab offers "Caption text", "Sound text"
  after "Caption text"       enter gives "Balloon text"   tab offers "Caption text", "Sound text"
  after "Balloon text"       enter gives "Balloon text"   tab offers "Caption text", "Sound text"
  after "Sound text"         enter gives "Balloon text"   tab offers "Caption text"
  enter on an empty last line of a "Panel" makes a new "Panel" and gives "Panel description"

piece lead "comic lead"
  in "Cover"        frames are [by hand]
  in "Story pages"  "Panel" frames are [by hand], then [tidy]
                    "Balloon", "Caption box", "Sound" frames are [by hand], [attach]ed to their "Panel"
                    a frame made in [Write] has no box until the author gives it one

piece collectors "comic collectors"
  collect "page number"    [count] pages of "Story pages"   style arabic   fills "Folio" and "Page heading" as "PAGE N"
  collect "reading order"  [reading order] of "Panel" on each page
  collect "panel number"   [count] "Panel" in "reading order"  [restart at] each page
                           fills "Panel".number and "Panel heading" as "PANEL N"
  collect "line number"    [count] "Caption box", "Balloon", "Sound" in "reading order" within the page
                           [restart at] each page   fills their number
  collect "line label"     number, then the speaker in capitals or "CAPTION" or "SFX"   fills "Line label"
  collect "words"          [count] words in each "Balloon", each "Panel", each page
  collect "speakers"       [gather] "Balloon".speaker [distinct]
  collect "art status"     [gather] "Art".stage for each "Panel"   shown in [Outline]
  collect "credits"        values "Writer", "Artist", "Letterer", "Colourist"   fills "Credits"

  rule when [count passes] "words" in a "Panel" over 35 then [warn] "This panel holds more than 35 words"
  rule when [count passes] "words" in a "Balloon" over 25 then [warn] "This balloon holds more than 25 words"
  rule when [frame has no box] "Panel" then [warn] "No box yet"

piece workspace "comic workspace"
  opens on [Arrange]
  main move "Draw a box"
  tools [Panels], [Gutters], [Balloons], [Captions], [Sound], [Page layouts], [Art], [Pages]
  keys  enter [next kind]   tab [change kind]   right arrow at the end of a line [take suggestion]
  suggest for "Balloon".speaker from "speakers", the speaker before last first
  outline shows pages with "art status", "words"

piece values "comic values"
  ask  "Title"         [text]
  ask  "Issue number"  [count]
  ask  "Pages to start with"  [count]  default 22
  hold "Writer"        [name]
  hold "Artist"        [name]
  hold "Letterer"      [name]
  hold "Colourist"     [name]
```

```
bundle "Standard comic"  builds on "Comic book"  maker "Verity"  version 1
  uses looks "comic looks", page "comic page", placement "comic placement",
       editions "comic editions"

piece looks "comic looks"
  look "Panel"             border 1 pt black
  look "Balloon"           fill white  border 0.75 pt black  inset 2 mm  shape from voice:
                           "Speech" oval, "Thought" cloud, "Whisper" dashed oval, "Shout" burst, "Radio" jagged
  look "Caption box"       fill "Pale yellow"  border 0.5 pt black  inset 1.5 mm
  look "Sound"             no fill  no border
  look "Balloon text"      face "Comic" 7/8 pt  case capitals  align centre  hyphens no
  look "Caption text"      face "Comic" 7/8 pt  case capitals  slant italic  align left
  look "Sound text"        face "Display" 24/24 pt  case capitals
  look "Issue title"       face "Display" 60/56 pt  case capitals
  look "Credits"           face "Comic" 7/9 pt  case capitals
  look "Folio"             hidden
  look "Panel description" face "Fixed width" 12/12 pt
  look "Page heading"      face "Fixed width" 12/12 pt  case capitals  weight bold  space before 24 pt
  look "Panel heading"     face "Fixed width" 12/12 pt  case capitals  space before 12 pt
  look "Line label"        face "Fixed width" 12/12 pt  case capitals

piece page "comic page"
  sheet 168 x 260 mm   facing yes
  bleed 3 mm
  margins top 12 mm bottom 12 mm inside 12 mm outside 12 mm
  grid gutter 4 mm across and down
  direction left to right, top to bottom
  parent "story page"
  parent "cover"
  layout "Three tiers"       3 rows; row 1 one panel, row 2 two panels, row 3 one panel
  layout "Splash and strip"  one panel 70% of the height, then a row of three
  layout "Grid of six"       3 rows of 2
  parent "script page"
    sheet 8.5 x 11 in  margins 1.0 in on every side
    "Text frame" fills the margins

piece placement "comic placement"
  [tidy]          on [frame is drawn] "Panel":
                  keep inside the margins; snap each edge within 9 mm; close a gap under 14 mm;
                  pull back from an overlap to one gutter; refuse under 18 x 18 mm
  [tidy]          dragging an edge moves the facing edges of neighbours, keeping the gutter
  [re-box]        applying a layout gives the page's panels its boxes in "reading order";
                  panels left over have no box; boxes left over become new panels
  [reading order] rows from the top, tops within 10 mm count as one row, then by "direction"
  [attach]        "Balloon", "Caption box", "Sound" move and scale with their "Panel"
  [fit]           "Balloon" grows to its text plus its inset; "Caption box" the same
  [flow]          none: no text runs from one frame to another
  [paginate]      never: pages are added and removed by the author
  rule when [value changes] grid gutter then [run] [tidy] on every page of "Story pages"

piece editions "comic editions"
  edition "Print"   output [print pdf]  standard "PDF/X-4"  with bleed
                    hides "Panel description", "Page heading", "Panel heading", "Line label"
  edition "Proof"   output [reading pdf]
                    shows "Line label" number beside each "Balloon", "Caption box", "Sound"; "Art" at 40%
  edition "Script"  output [reading pdf]  page from parent "script page"  lead [by rule]
                    hides "Art" and every frame's box
                    shows, in "reading order": "Page heading", then for each "Panel": "Panel heading",
                    "Panel description", then each "Line label" with its text
  edition "Scroll"  output [image strip]  uses page "scroll strip", placement "scroll placement"
                    hides "Folio", "Panel description", "Page heading", "Panel heading", "Line label"
```

```
piece page "scroll strip"
  sheet 800 px wide, as long as the content   no pages
  margins left 0 px right 0 px
  direction top to bottom

piece placement "scroll placement"
  [make frames]   one "Panel" to a row, in "reading order", scaled to the full width
  gap 200 px between panels; 800 px before a "Panel" whose starts scene is yes
  [attach]        "Balloon", "Caption box", "Sound" keep their place within their "Panel"
                  until the author moves them in this edition
  [fit]           as in "comic placement"
  [slice]         cut the strip for export every 1,280 px at most, never through a "Panel",
                  "Balloon", "Caption box" or "Sound"
```

---

## 7. What would not go down on paper

### 7.1 The piece list was short by four kinds of thing

1. **Spans.** A scene is not a docket: it is not a run of pages, and scenes share
   pages. An act, a stage scene and a comic script's page-and-panel grouping are the
   same. I added `span`: a stretch of a story that begins at a kind and carries facts.
   "A part is a docket of a given kind" is true for chapters and features and false
   for scenes. The Outline view needs both.
2. **Kinds of story.** A magazine feature holds a main story and sidebars that never
   join. The order piece could not say what a feature holds without `story` kinds.
3. **Inline kinds.** A note mark, an index mark, an end mark, a drop capital and a
   direction inside a speech are kinds of a run inside a paragraph. The proposal's
   Kinds piece had text, frame, docket and object only.
4. **Rules have no home.** The proposal made rules a level, not a piece. Every bundle
   needed them, and I put each in the piece whose subject it touched (collectors,
   placement, editions). Three sat equally well in two pieces. Either rules are an
   eleventh piece or each rule must name the piece it belongs to.

### 7.2 Facts that two pieces wanted to own

| Fact | Pieces that claimed it | How I wrote it | Still open |
|---|---|---|---|
| Where the folio and running head sit | Page (furniture) and Collectors (shows where) | Collector says what; Page furniture says where and names the collector | A collector with no furniture naming it is worked out and never seen |
| Generated words: "Chapter ", "(", ")", "By ", " (CONT'D)", "PAGE 3" | Looks (`before text`), Collectors (`fills ... as`), rules (`add mark with text`) | All three, by feel | One owner is needed, or translation into another language touches three pieces |
| What a line is built from: scene heading = setting, place, time | Kinds (the facts) and Looks (`built as`) | Looks | Then typing "EXT. QUAY - NIGHT" must be read back into three facts, which is behaviour |
| The gutter | Page (grid) and Placement (tidy) | Page holds the number; Placement reads it | A rule had to watch the value to run tidy again |
| Keep with next, splits only at a sentence | Placement settings and rule actions | Placement settings of [flow] | The proposal listed them as neither |
| Scene numbers shown or hidden | Looks (`hidden`), Editions (`hides`), Page (furniture present or not) | Looks in the base format, furniture in the shooting format | Three ways to hide one thing |
| Panel layouts ("Three tiers") | Page (they are frame boxes) and Workspace (they are a tool) | Page, as `layout` | A layout is a parent page for hand-led frames; the notion did not exist |
| Capitals | Looks (`case capitals`) and the stored text | Looks | Agrees with the mock; names typed in capitals in another kind stay capital |
| What an edition changes | Editions and every other piece | An edition may name another page and placement piece, and switch lead | An edition is close to a second format; the line between them is thin |

### 7.3 Values whose layer was unclear

- **Sheet size inside one magazine.** The long read may change margins, columns and
  grid. It cannot change the sheet. Nothing in the notation says which facts of a
  Page piece may vary by docket and which are fixed for the whole project.
- **The line that says a feature uses "Long read".** It belongs to the project, not
  to any bundle. The project file therefore needs its own small notation.
- **"Accent colour".** A value, set once for the issue, used by looks. A feature
  wanting its own accent would need a value at docket level; values were written as
  project-wide only.
- **The next-kind table.** The research says writers want to change it. A change is
  the project's own rule over the Order piece, which so far only bundles hold.
- **Hand placement by edition.** The Scroll edition lets the author move balloons in
  that edition only. So a hand-placed frame has one place for each edition, and
  "placement is the project's content" becomes "placement is content, kept by edition".
  This is the largest consequence of adding editions.
- **Lock.** Whether numbering is locked is a fact about a project at a moment, not a
  setting of a format. The format can only say that locking is allowed.
- **Revision colour.** A value, but one that changes with each revision set and marks
  which pages belong to which. It behaves like a history, not a value.
- **A frame with no box.** A panel written in the script exists with no place. That is
  a state of content the layers do not describe.
- **Parent page per page.** Which parent a hand-led page starts from is chosen by the
  author for each page. That choice is stored on the page, outside every piece.

### 7.4 Capabilities, events and actions I had to invent

Part 4 named eight capabilities, five events and seven actions. Writing four bundles
needed 19, 19 and 13.

Invented capabilities (11): [paginate], [thread], [wrap], [attach], [fit], [re-box],
[reading order], [lock], [track revisions], [slice], and the placing of balloons by
rule in the Scroll edition, which I folded into [make frames].

Invented events (14): [docket ends], [page starts], [story ends], [span starts],
[span crosses a page end], [story jumps], [frame is drawn], [frame has no box],
[text does not fit], [count passes], [numbering is locked],
[kind is inserted after lock], [kind changes after lock], and the condition
"following" on [kind is placed].

Invented actions (7): [add mark], [start on], [add page], [number as],
[make docket], [run], and "linked from" in the E-book edition.

### 7.5 What needed more than rules

1. **Reading typed text into facts.** "EXT. QUAY - NIGHT" into setting, place and
   time; "MARA (V.O.)" into name and extension. Either the author fills fields, which
   breaks the flow, or a small reader per kind is needed. That is a script or a new
   capability, [read facts].
2. **Exchange files.** Writing a Final Draft file, or reading one, needs a map from
   each kind to the other program's names. A map is data, but dual dialogue, revision
   sets and locked pages need code. This is an importer and exporter, outside pieces.
3. **Index page ranges.** "12–14, 30" needs runs merged and sub-entries nested. I
   wrote `[merge runs]` as a collector operation; nesting by `under` was not expressible.
4. **Notes in the e-book.** Turning footnotes into linked notes at the chapter's end
   is written as one line in the edition, and it is real behaviour.
5. **Revision pages.** "Only pages changed since the lock, on coloured paper" needs
   a record of what changed in each revision set. That is [track revisions] plus
   history; a rule cannot hold history.
6. **A panel across the spine.** A frame belongs to one page. A spread-wide panel
   needs a frame on two pages or a page that is a spread.
7. **Tails.** Where a balloon's tail points is a point set by hand. Keeping it aimed
   at a speaker when the panel moves needs the speaker's position in the art, which
   nothing knows.
8. **Accessible reading order on a hand-made page.** The magazine's Reading edition
   needs an order for frames nobody ordered. I wrote one line; it is a real problem.
9. **Dual dialogue.** Written as `pair`. It is two short columns inside one story,
   not two stories. "Paired stories" from the proposal was the wrong shape for it.

### 7.6 Smaller things

- **Removing in a build.** Stage play drops five kinds of text from Screenplay.
  Nothing says what happens to text of a dropped kind in a project that changes
  medium. The proposal's answer is "kept and marked idle"; the notation has no word
  for what it then looks like.
- **"Takes page and editions from".** Manuscript play wanted Stage play's kinds and
  Feature screenplay's page. Building on one bundle was not enough. A bundle needs to
  take single pieces from a second one.
- **Units.** Four are needed at once: millimetres, points, inches, and pixels for the
  scroll. Screenplays are specified in inches and lines.
- **"Every look".** Screenplays set one face for everything. Without a way to say so,
  the face is repeated on every line.
- **Looks for frames.** Balloon shape by voice is a look that depends on a fact.
  Written as `shape from voice`. Looks that read facts are a small language.
- **Collectors shown only in a view.** The cast list and the art status never reach a
  page. A collector's `shown in [Outline]` is a Workspace matter written in Collectors.
- **Order has three jobs.** What follows what (keys), what may hold what (structure),
  and what must follow (`"Character" must be followed by`). The third is a check with
  no stated result when broken.
- **Counts.** The four bundles hold 121 text, inline, frame, docket, span, story and
  object kinds, 41 collectors and 21 rules.

---

## 8. The fixed catalogue this exercise implies

Names a bundle may use and may not add to.

### Capabilities (19)

| # | Name | What it does | In Part 4 |
|---|---|---|---|
| 1 | [break lines] | Breaks a paragraph into lines by preset, scheme and search | yes |
| 2 | [flow] | Runs text through a chain of frames; widows, orphans, keeps, where a kind may split | yes |
| 3 | [make frames] | Makes frames by rule from a parent page or a row rule | yes |
| 4 | [paginate] | Adds and removes pages as the text needs | no |
| 5 | [thread] | Links hand-placed frames into a chain | no |
| 6 | [tidy] | Snaps hand-drawn frames to a grid and to each other | yes |
| 7 | [re-box] | Gives existing frames new boxes from a layout, in order | no |
| 8 | [attach] | Ties a frame or text to another so they move together | no |
| 9 | [fit] | Sizes a frame to its text | no |
| 10 | [float] | Places an object by rule: where it may go and what to try next | yes |
| 11 | [wrap] | Keeps text clear of another frame | no |
| 12 | [collect] | Gathers kinds, counts, measures, fills worked-out text | yes |
| 13 | [reading order] | Orders the frames of a page | no |
| 14 | [suggest] | Offers the next kind, and names and places read from the content | yes |
| 15 | [lock] | Freezes numbers; inserts are lettered | no |
| 16 | [track revisions] | Records what changed since a lock, by revision set | no |
| 17 | [edition] | Makes one output, showing and hiding, with its own page and placement | yes |
| 18 | [slice] | Cuts a strip into pieces without cutting through a frame | no |
| 19 | [read facts] | Reads typed text into the facts a kind carries | no (needed, not written) |

### Events (19)

1. [docket starts]
2. [docket ends]
3. [page starts]
4. [page ends]
5. [story ends]
6. [span starts]
7. [kind is placed], with the condition "following" another kind
8. [kind crosses a page end]
9. [span crosses a page end]
10. [story jumps] to a page that is not the next
11. [frame is drawn]
12. [frame has no box]
13. [text does not fit]
14. [count passes] a stated number
15. [value changes]
16. [edition is made]
17. [numbering is locked]
18. [kind is inserted after lock]
19. [kind changes after lock]

### Actions (13)

1. [set look]
2. [add furniture]
3. [add mark]: worked-out text beside a kind, a line or a page edge
4. [repeat]: a kind's text again on the next page
5. [move to]: the next column, frame or page
6. [start on]: a right-hand page or a new page
7. [add page]: from a parent, blank or lettered
8. [show]
9. [hide]
10. [warn]
11. [number as]: a number and a letter after a lock
12. [make docket]: once for each count or list entry
13. [run]: a capability again

### Other fixed lists the bundles drew on

- **Views (3):** [Write], [Arrange], [Outline].
- **Outputs (5):** [print pdf], [reading pdf], [epub], [image strip], [final draft file].
- **Kinds of value (12):** [text], [name], [count], [date], [choice], [list], [length],
  [file], [sketch], [colour], [point], [link], and [yes or no] as a thirteenth if it is
  not a choice of two.
- **Collector operations (11):** [count], [gather], [distinct], [sort], [merge runs],
  [measure], [nearest before], [first in docket], [restart at], [with page number],
  and the values of the project used directly.
- **Tools (32 named):** Styles, Pages, Page settings, Chapters, Notes, Contents, Index,
  Frames, Pictures, Furniture, Grid, Threads, Colour, Copy fit, Kind of line, Scenes,
  Cast, Revisions, Lock numbering, Acts and scenes, Cues, Panels, Gutters, Balloons,
  Captions, Sound, Page layouts, Art, and the three views' own.

---

## 9. What the exercise says about the proposal

- **It held for books and screenplays.** Both went down with little invented, and the
  second screenplay format and the stage play were small files. That is the claim of
  the proposal working.
- **It strained on the magazine and the comic.** Where the author leads, most of what
  matters is not in any piece: which parent a page uses, where each frame sits, which
  frames link, which feature takes which look. The pieces describe the tools and the
  defaults, and the project file carries the rest.
- **The catalogue is the real design.** Ten pieces were easy to name. The 19
  capabilities, 19 events and 13 actions are where the program's reach is decided, and
  they more than doubled on first contact with four bundles. A fifth and sixth bundle
  should be written before any of the three lists is fixed.
- **Editions change more than expected.** Once one content has several editions, hand
  placement, hiding, page and even lead vary by edition. An edition and a format may
  be one thing seen from two sides.
