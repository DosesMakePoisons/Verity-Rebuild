# Writing a Docket

**Version 1 authoring proposal · 18 December 2026**

John chose Verity's own language for authors. Try these examples before settling the spelling. The working subset covers the older page form and [selected artwork with numbers and formulas](D11_NATIVE_DOCKET_2026-12-18.md). [D12](D12_NATIVE_LAYOUT_AND_SERIES_2026-12-18.md) adds a table, graph and reading proof for those values. The prose, equation and script examples below remain proposals. The [grammar](DOCKET_GRAMMAR_2026-12-18.md) defines the proposal. The [build order](DOCKET_LANGUAGE_AND_FIRST_PUBLICATION_2026-12-18.md) says when each part becomes usable.

## Start with a sentence

An author can work entirely on the page. In a paragraph's text field, ordinary typing stays ordinary.

```story
At 3 m/s the pressure is 4,500 Pa.
```

Select the 3 and its unit, choose **Name value** and type **speed**. The editor offers to reuse that value elsewhere. Selecting another 3 does nothing unless the author links it. In the source view, a name starting with `@` points to one thing. Braces show where that thing's current content appears.

```story
At {@speed} the pressure is {@pressure}.
```

An author who only wants to change the speed can open the value and type `4`. The unit stays visible beside the field. The same change can be made in Source.

```fragment
value @speed = 4 [m/s]
```

A selected value opens with its original identity attached. An identically spelled name pasted into a new scope never silently takes over someone else's value.

## Make a calculation visible

Choose **Calculate** to connect the pressure. The editor supplies names from the current docket, shows their types and offers a preview. This whole example starts a new docket.

```docket
docket "Flow report" {
  value @density = 1000 [kg/m³]
  value @speed = 3 [m/s]
  formula @pressure [Pa] = @density * @speed^2 / 2

  story @report {
    heading [Dynamic pressure]
    text [At {@speed} the pressure is {@pressure}.]
    text [See {number @law} and {number @plot}.]
  }

  equation @law [q = (rho v^2) / 2]
  table @results {
    columns [speed [m/s], pressure [Pa]]
    row [1, 500]
    row [2, 2000]
    row [@speed, @pressure]
  }
  graph @plot {
    type: line
    data: @results
    x: speed
    y: pressure
    title: "Pressure by speed"
    description: "Pressure rises with the square of speed."
  }
}
```

The equation prints the symbolic relationship. The formula computes it. With speed changed from 3 to 4 m/s, the sentence, last table row, graph point and reading edition must agree on 8,000 Pa. The equation remains symbolic. Inspecting the point should identify its row, the speed and density. Undo restores all four uses to 4,500 Pa together. Rename the speed and confirm every reference still points to the same value.

## Add page design only when needed

The [page design discussion draft](DOCKET_PAGE_DESIGN_2026-12-18.md) adds a trial vocabulary for physical placement, conversion hints, neighboring pages, caption links, decorative repeats, locks and folded views of a linked story. Try these ideas with authors before changing the proposed grammar.

A blank project starts with the project's page, style and flow defaults. A named frame lets the author choose exactly where the story runs.

```docket
docket "Field notes" {
  style @body {
    font: "New Computer Modern"
    size: 11pt
    leading: 14pt
    align: justify
  }
  page @first {
    size: 210mm x 297mm
    margin: 20mm
    columns: 2
    gutter: 6mm
    frame @column at (20mm, 20mm) size (82mm, 250mm) {
      story: @notes
    }
  }
  story @notes {
    heading [Observations]
    text using @body [Wind fell overnight. {strong [Check the gauge.]}]
    callout [Repeat each reading twice.]
    code "value @speed = 4 [m/s]"
  }
}
```

The last line prints a code sample. It cannot change the speed. The same literal rule applies to text pasted into a normal visual paragraph. The editor escapes special characters when it shows that text in Source.

## Automate a repeated edit

**Caption selected figures** is the first authoring task. A form supplies the target story, caption style, label and chosen figures. The proposed shorthand for a selection inside a draft reads as follows.

```action
caption selected figures in @notes with @caption labeled "Figure"
```

Here is the reusable form. The four inputs also define the fields in its Run dialog. This example requires a project with a story, a caption style and eligible figures.

```script
script "Caption figures" {
  input pictures as figures
  input destination as story
  input appearance as style
  input prefix as text
  caption pictures in destination with appearance labeled prefix
}
```

Preview lists each figure, new caption, skipped existing caption and error. The author can inspect the proposed edits in reading order or cancel. Accept once. One Undo reverses the group. Running it again on the same accepted selection creates no duplicate captions. Reopening only restores the accepted work.

A more advanced script can use the same expressions. This one adds rows to a separate, initially empty two-column table with the same units as the report.

```script
script "Add readings" {
  for each speed from 1 to 4 {
    let pressure = 1000 * speed^2 / 2
    add row [speed, pressure] to @readings
  }
}
```

These rows are a snapshot of the run. Use a formula when later changes should recalculate. Before accepting another run, the preview shows the additional rows. A temporary interaction in an exported publication changes only the reader's copy.

## Readability and accessibility checks

The following are Verity design choices informed by Lea Verou's work. They need observation with actual authors.

- **Start small.** A person changing one number should not need a page header, internal ID or program. Offer the next useful control beside the selection. Follow Verou's [analysis of effort and usability cliffs](https://lea.verou.me/blog/2025/user-effort/).
- **Reuse familiar operations.** A table column, graph and sentence can use the same value. Give common tasks a short command and let people combine the same pieces for harder tasks. See [Verou on composable features](https://lea.verou.me/blog/2023/eigensolutions/).
- **Ask before teaching.** Let participants write what they expect, then try the proposed wording. Compare a direct caption action with a loop. This adapts the elicitation approach of [Verou, Alrashed and Karger on end-user actions](https://lea.verou.me/papers/mavo-actions.pdf#page=4). No usability study of Verity is claimed here.

| Task for a first-time author | What to observe |
|---|---|
| Write a paragraph and change its type size | Can they start without learning markup and find Source from the selection? |
| Name one of two equal numbers and reuse it | Can they predict which occurrence changes, then undo it? |
| Make a chart from the table and correct the unit | Do the field names, column choices and preview explain the correction? |
| Add captions with one already present | Can they predict the skipped item and explain how to reverse the run? |
| Fix an unknown reference using keyboard and speech feedback | Can they reach the exact token, hear the problem and choose a fix without losing their place? |

Record initial wording, task completion, errors, help requests, unexpected changes and whether the author could predict the result before Apply. Test with non-programmers, keyboard-only users and screen-reader users. Revise and repeat any task that requires an explanation of the parser or produces an unexpected edit. Track remaining barriers before promoting the syntax.

**Editor requirements.** Visual, Source, Split and Script share the current selection. Offer command completion, discoverable examples and an accessible list of references. Every command must work by keyboard. Preserve focus and selection across previews. Give controls visible names, group related fields, expose status and line errors to assistive technology, and describe changes in words as well as color. A shortcut or hover must never be the only route.

| Draft | Proposed message |
|---|---|
| `@speeds` | “I can’t find a value named ‘speeds’. Did you mean ‘speed’?” |
| `margin: 20` | “Choose a unit for the margin. Try 20 mm.” |
| Wrong units in a row | “Row 3 expects speed in m/s. This cell contains pressure in Pa.” |
| Circular calculation | “Pressure needs force, and force needs pressure. Change one of these formulas.” |
| Stale source | “The document changed after this preview. Review the new version before applying.” |

Offer a correction with the affected range highlighted and announced. Never auto-rebind, auto-convert, silently discard text or run a script to fix an error.
