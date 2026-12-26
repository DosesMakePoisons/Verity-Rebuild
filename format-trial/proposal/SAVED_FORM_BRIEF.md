# Saved kinds, named styles and the page recipe

**A draft. Nobody has ruled any of it.** It is step 1 of the build order in Part 4 of
"Mediums and formats". It is written on paper. No code was changed.

Names are checked against `crates/document/src/model.rs` and `publication.rs` as they
stood on 2026-12-26. Record was not re-read; what is said of it comes from the survey.

## 1. What is there today

- `Own` is a closed list of ten stored things: Story, Paragraph, Frame, Project, Docket,
  Style, Page, Asset, Original, Format. Record mirrors it arm by arm in numbered slots.
- `Paragraph` holds `rules`, `text`, `style: [i64; 9]` (composer, alignment, size,
  leading, three indents, two spaces), `heights`, `advances`, `formats: Vec<FormatSpan>`
  and `provenance`. It has no kind and names no style.
- `FormatSpan` holds `end`, `face: [u8; 3]` (family index, size override, face flags),
  `tracking` and `color`.
- `Own::Style(BaseStyle)` is one style per document: a name and all thirteen `Formats`.
  Its comment says "without a basis". Record writes an empty basis slot.
- A role (`Body`, `Heading(n)`) exists only in the editing draft. No saved form.
- `PageFacts` holds `role`, `size: PageSize` (two `Length`s) and `working: Option<Identity>`.
  `Own::Format { original, definition: PageFormat }` and `PageFormat` is one field,
  `border_width`.
- `DocketFacts` holds `name` and `pagination`. Pagination is resolved docket, then
  defaults.
- A format can be imported: bytes kept as an Asset, a read-only `Original`, an editable
  working `Format`, and variations of it.

## 2. What is proposed

Three additions and one change. Two new arms in `Own`. No other new arm.

### 2.1 Kind (new arm)

`Own::Kind(KindFacts)`: a stored thing the document holds, pointed at by identity.

| Field | Type | Meaning |
|---|---|---|
| `name` | String | Unique among kinds of the same sort: "Body", "Dialogue" |
| `sort` | Text, Frame or Docket | What sort of thing it is a kind of |
| `level` | Option<NonZeroU8> | Outline level for a text kind; `None` for body text |
| `style` | Option<Identity> | The named style a text kind uses by default |
| `source` | Option<Identity> | The piece it was copied from (see 2.5); `None` if made here |

A kind is data, not an enum, so a medium can add "Dialogue" with no code change.
`level` carries what the draft's `Heading(n)` carries today.

### 2.2 Named styles (change to the Style arm)

`Own::Style` becomes `StyleFacts`:

| Field | Type | Meaning |
|---|---|---|
| `name` | String | Unique among styles |
| `basis` | Option<Identity> | The style it starts from; `None` only for the base style |
| `sets` | sparse `Formats` | Only the values this style states; the rest come from its basis |

The base style at `Identity::BASE_STYLE` keeps all thirteen values and has no basis.
Every other style states what it changes. Record already has the basis slot.

### 2.3 Paragraph and frame point at a kind

- `Paragraph` gains `kind: Identity`. Its nine numbers and its format spans stay, with
  a new meaning: they are the paragraph's **own overrides** over its style. A value is
  either stated or "as the style says". Alignment already allows -1; the same is
  needed for the other eight.
- `Frame` gains `kind: Option<Identity>`, `None` meaning a plain text frame.
- `DocketFacts` gains `kind: Option<Identity>`, `None` meaning a plain docket.

### 2.4 The page recipe (the Format arm grows)

`PageFormat` becomes `PageRecipe`. All lengths are `Length` in the guide's unit
(50,800 to the point).

| Field | Type | Meaning |
|---|---|---|
| `border_width` | Length | As today |
| `size` | Option<PageSize> | The sheet; `None` means "as the page says" |
| `margins` | top, bottom, inside, outside | Nonnegative |
| `columns` | count and gutter | Count from 1; gutter nonnegative |
| `facing` | bool | Inside and outside swap on left-hand pages |
| `bleed` | Length | Nonnegative |
| `furniture` | list of placed items | Each: a rectangle, a kind, and what it shows (page number, a collected text, fixed text) |
| `parent` | Option<Identity> | Another recipe it starts from |

A page keeps its own `size`. The recipe's size is used when a page is made by rule.
Baseline grids, column rules and unequal columns are left out.

### 2.5 Where a project's copy of a piece lives

Use what exists: the imported bytes are an `Asset`, a read-only `Original` points at
it, and the working things made from it (`Kind`, `Style`, `Format`) carry
`source: Option<Identity>` pointing at the Original. `Format` already has `original`.
This meets guide D5 and needs **one** more arm only if a piece's identity (name, maker,
version) must be stored apart from its bytes: `Own::Piece { asset, name, maker,
version }`. Recommended: add it, and let `Original` be reused only for page formats.

So the arms are: **Kind** (new), **Piece** (new), **Style** (changed), **Format**
(changed), and one new field each on Paragraph, Frame and Docket.

## 3. Conversion of an old file

Alpha decision 9 says a later version always opens an alpha file by converting it.

1. Make two kinds: "Body" and one "Heading n" for each level found, if the draft's
   roles were ever saved elsewhere; otherwise only "Body".
2. Every paragraph gets `kind = Body`.
3. The base style is kept as it is. No other style is made.
4. Each paragraph's nine numbers stay as stated overrides. Its spans stay.
5. Each `PageFormat` becomes a recipe with only `border_width` stated.

Nothing is inferred. A paragraph that looked like a heading stays a Body with
overrides. The page looks the same because every value that drew it is still stated
at the same place. The form number rises to 2, and form 1 is read by this conversion.

A later, separate, optional step may offer "these 14 paragraphs share the same
overrides: make them a style". That is the author's choice, never automatic.

## 4. The resolver's first two questions

**Q1. What is the look of this run of text?** Layers, later wins:
base style, then the basis chain of the kind's style, then the kind's style, then the
paragraph's own overrides, then the run's span.
Answer: each of the thirteen values with its source, one of
`base`, `style(name)`, `paragraph`, `run`.

**Q2. What is the recipe for this page?** Layers, later wins:
the recipe's parent chain, then the recipe linked by `working`, then the page's own
`size`.
Answer: each field with its source, one of `recipe(name)`, `page`.

Both follow the shape `DocketPagination::resolved` already has. The piece and medium
layers of Part 4 slot in above `base` later, with no change to the answer's shape.

## 5. Refusals and graded states

Refused when entered (a fixed name each, in Numbers' short pattern):

- `kind_missing`: a paragraph, frame or docket names a kind that is not there.
- `kind_sort`: a paragraph names a frame kind, and so on.
- `style_loop`: a basis chain or a parent chain returns to itself.
- `name_taken`: two kinds of one sort, or two styles, share a name.
- `recipe_range`: a negative margin, a column count of nought, margins wider than
  the sheet.

Graded, never refused:

| State | When | What the author sees |
|---|---|---|
| Carries over | The value comes from a style or recipe | Nothing |
| Yours | The paragraph or page states its own value | The value marked, with reset |
| Idle | A kind's style, or a recipe's furniture kind, was removed | Kept, marked idle, drawn with the base style |
| Old file | Read by conversion | A note once: "opened from an earlier form" |

Deleting a style in use is not refused: its users fall back to its basis and are
listed. Deleting a kind in use is refused until its users are given another kind.

## 6. Left out on purpose

Order (what follows what), collectors, rules, editions, mediums as bundles, the
window's views, character styles, tables and objects, and any change to the window's
640 by 840 counts. The family index in a span is left as it is.

## 7. Decisions for the owner

Each: the recommendation; how others do it; blast radius.

1. **A kind is a stored thing, not an enum.** Recommend yes. InDesign and Word have no
   kinds, only style names; LaTeX and Typst have them as commands or functions.
   Radius: Document, Record, the draft's `Role`, the window's heading look-ups.
2. **A kind and its style are two things.** Recommend yes: the kind says what it is,
   the style how it looks, so a format can swap looks. InDesign and Word merge them;
   Typst separates element from show rule. Radius: small now, large later if merged.
3. **Styles have a basis and state only what differs.** Recommend yes. InDesign
   "Based on", Word "Style based on", LaTeX by redefinition. Radius: the Style arm,
   validation, one new refusal.
4. **The paragraph's nine numbers become overrides, each able to say "as the style
   says".** Recommend yes. InDesign and Word show overrides with a plus sign and a
   clear command; LaTeX has local groups. Radius: every reader of `Paragraph.style`,
   in the window above all.
5. **Conversion infers nothing.** Recommend yes. InDesign and Word import local
   formatting as overrides; Pandoc guesses headings. Radius: one conversion step.
6. **The page keeps its own size; the recipe's size is for pages made by rule.**
   Recommend yes. InDesign allows per-page sizes over the document's; Word sizes by
   section; Typst sets the page by rule. Radius: `PageFacts`, allocation of
   continuation pages.
7. **Furniture is part of the recipe now, with page number and fixed text only.**
   Recommend yes, collected text waiting for collectors. InDesign parent pages; Word
   headers and footers; LaTeX page styles. Radius: the hard-coded folio and
   continuation pages in the window.
8. **A `Piece` arm records name, maker and version of an imported piece.** Recommend
   yes. InDesign and Word keep no such record; Typst pins package versions.
   Radius: one arm in Document and Record.
9. **The form number rises to 2 with this change, in one step.** Recommend yes, one
   conversion and not four. Radius: Record's version check and its proofs.

Each ruling made on paper should get a tech-debt entry. The named moment to revisit
all nine: when the first second format is applied to a real project.

## 8. Tests that would prove it

1. An old file opens and every page is drawn the same, compared by the kept layout.
2. An old file, opened and saved, reopens equal to itself.
3. Two styles, one kind each: switch the kinds' styles and the look follows, with no
   paragraph changed.
4. A paragraph with one stated override keeps it when its style changes, and reset
   removes it.
5. Q1 names the right source for each of the thirteen values at each layer.
6. A basis chain of three resolves; a loop is refused as `style_loop`.
7. Deleting a style in use lists its users and they draw from its basis.
8. A paragraph naming a missing kind is refused as `kind_missing`; a file holding one
   opens, draws with the base style and reports it.
9. A recipe with margins and two columns gives a continuation page whose frame sits
   inside the margins; a facing left page swaps inside and outside.
10. A page with its own size keeps it when its recipe's size changes.
11. A kind named "Dialogue" is added, used and saved with no code change, and a build
    that has never heard the name opens the file.
12. The form 1 reader refuses a form 2 file by name, as "newer form" does today.
