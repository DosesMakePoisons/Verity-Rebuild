# Adversarial review of Part 4 (the pieces proposal)

Written from the conversation, not from a fresh read of the doc. The reviewer wrote the
proposal, so discount agreement and weigh the objections.

**Verdict.** The proposal is right that pieces beat a list of formats. It is wrong to
claim the ten pieces are enough, and it underspecifies the two things that will decide
whether it works: how content relates to other content, and how layers are resolved
once Editions and per-docket pieces exist.

## 1. Works the ten pieces express badly or not at all

| Work | What fails | Fix |
|---|---|---|
| Critical edition (text, apparatus, commentary, translation in bands on one page) | Order has "what follows what" and one late addition, "paired stories". It has no general way to tie a span of one story to a span of another, or to stack several stories in bands on a page. | New piece: **Ties** (anchors between spans). Plus a capability for several note streams per page. |
| Legal document (numbered clauses, nested, cross-references that renumber, defined terms) | Collectors number things, but nothing says a reference points at a clause and must follow it. Defined terms are a value used as text with a link back. | Ties again. Collectors need nesting ("1.2(a)"). |
| Newspaper (jumps, late replacement of one story, fixed ad slots) | "A story may jump" was a medium rule in the mock and vanished from Part 4. Lead by hand has no notion of a reserved slot that content competes for, or of replacing a story while keeping the hole. | Placement needs **slots** (a frame that exists before its content). Capability: copy fitting to a fixed hole. |
| Textbook (margin notes, sidebars keyed to a line, callouts) | Placement lists floats for figures. A margin note is anchored to a line and must travel with it; two notes may collide. | Ties for the anchor. New capability: anchored side placement with collision rules. |
| Picture book (text on art, text shaped by the picture) | Lead by hand covers it, but Looks assumes a style per kind. Here every block is a one-off, so everything is an override. The "from the format / yours" display becomes noise. | No new piece. Needs a declared **free** mode for a docket kind where one-offs are normal and not shown as overrides. |
| Annual report (charts from data, figures that must match the text) | Values are "named facts". A chart needs a table of values and a recipe. Repeat from data was bolted onto Lead. | Values must grow to **tables and series**, or a Data piece must be split out. This is the Dynamic kit; Part 4 dropped kits without saying so. |
| Tabletop RPG book (stat blocks) | A stat block is an object with a schema and its own small layout. Kinds says objects "carry facts" but nothing lays out a structured object. | Capability: a small box layout for structured objects. Kinds must allow nested fields. |
| Forms (fields to fill, tab order, required) | No piece describes an input the reader fills. Editions says what a reader sees, not what a reader may do. | Out of scope for now, but say so. It collides with the alpha's reader controls. |
| Calendar or planner | Repeat from data covers it only if dates are data. A month grid is a table layout driven by a rule (weeks, which day starts). | Script or a capability. Rules cannot compute a calendar. |
| Poetry (significant line and indentation) | Line breaking is a capability asked for "preset, scheme, search". Poetry needs breaks that are content and turnovers that are layout. Kinds has no way to say "line ends are meaning here". | A property on a kind: authored line ends, with a turnover rule. Small, but it reaches the breaker. |
| Right-to-left, vertical, mixed direction | Page has size, margins, grid. Nothing states writing direction, binding side or column order. The comic's "reading direction" was a design choice in the mock and is absent from the pieces. | Direction belongs in Page and in Order (reading order). Needs capability work in the text engine. |
| Accessible output (tagged PDF, reading order, alt text) | Editions lists outputs. Tags need each kind mapped to a standard role, and each picture needs a description field. | Kinds needs a **meaning** field (heading level, list, figure). Without it PDF/UA-2, already ruled for the alpha, cannot be met. |
| Translations kept in step | Paired stories covers facing pages. It does not cover two editions whose text differs but must stay aligned paragraph by paragraph, with a mark when the source changed. | Ties, plus Editions must allow different content, not only different looks. |

**Pattern.** Six of thirteen fail for the same reason: there is no piece for relations
between pieces of content. That is the single most serious hole.

## 2. Contradictions and overlaps

- **Order against Lead.** Order says a Chapter holds Body. Lead says who places frames.
  "Repeat from data" was put in Lead, but it creates dockets, which is structure, which
  is Order. One of the two owns "what exists"; the proposal does not say which.
- **Collectors against Values.** A scene count is a collected number. A title is a
  value. A running head uses both. If a collector's result can be used as a value, the
  two are one piece with two sources. If not, furniture needs two mechanisms.
- **Placement against rules.** "A speech never splits" appears as a Placement setting
  and as a rule example. "A Chapter starts on a right-hand page" was a medium rule in
  the mock, a rule in level 4, and is arguably Page. The same intent has three homes.
- **Editions against layers.** The resolver order ends: format, docket, project, spot.
  Editions adds a second axis. If the large-print edition's format says 16 point and the
  project's own rule says 11 point, which wins? If the author sets a value "at this
  spot", is that for all editions or the one on screen? Unspecified, and it is the
  commonest thing a user will do.
- **Workspace against the three views.** Workspace names "the opening view". A project
  with a text-led docket and a page-led docket has two answers.
- **Kinds against kits.** Part 1 had kits. Part 4 has none and does not say where Math
  and Dynamic went.

**Questions the resolver cannot answer as specified**

1. Spot change against edition format: which wins, and in which editions does it apply?
2. Two pieces of the same type at the same layer (two Looks pieces installed on one
   docket): merge, or last wins? In what order?
3. A bundle that builds on another, whose base is then updated: does the copy in the
   project follow?
4. A rule's action against a direct setting: is a rule a layer, and where?
5. A piece removed from a layer: do values it set fall back, or stay as the project's own?

## 3. Where rules turn into a language

The fixed lists of events and actions will hold for a month. The three requests that
break them:

1. **Conditions with arithmetic and comparison across things.** "When the last page of a
   chapter has fewer than five lines, tighten the chapter." This needs counting, a
   threshold and a retry.
2. **Variables and state.** "Number appendices A, B, C but restart figures in each."
   Authors will ask to store and reuse a result.
3. **Loops and lookups.** "For each speaker, make an edition with their lines marked."

**Proposed hard boundary.** A rule is one event, at most one condition that compares a
single fact to a constant, and one action. No arithmetic, no names for results, no rule
that triggers another rule, no retry. Anything else is a script. State the boundary in
the guide before the first rule exists, and give the refusal a name.

A second boundary is needed and missing: **rules must not affect layout in a way that
changes whether they fire.** "When a speech crosses a page, do X" where X moves the
speech is a loop. The observation-laps ruling exists because of exactly this.

## 4. Where "any layer" becomes unexplainable

**Scenario.** An author changes Dialogue to 11 point. Nothing happens on screen. The
docket they are in carries its own Looks piece, installed by a downloaded bundle that
builds on another bundle, and a rule in the format resets Dialogue in scenes marked
Flashback. Four sources, two of them never seen by the author. "Explain" prints a
chain of six entries. This is Scrivener's compile again, with better tooling.

**Constraints that would prevent it**

- Each piece type has a short list of layers it may sit at, not all of them. Kinds and
  Order only at medium level. Looks and Page at format, docket kind and docket.
  Workspace only at medium.
- At most one piece of each type per layer.
- A hard cap on bundle depth: a bundle may build on one other, which builds on general.
- A change that has no visible effect must say so at once and name what is overriding it.

## 5. What is wrong in the build order

- **Step 1 is three projects, not one.** Part 2 found a closed list of stored things
  mirrored arm by arm in Record. Kinds, named styles and a real page recipe are each a
  saved-form change in two crates, and alpha decision 9 makes each a conversion forever.
- **The unit of the page is missing.** 640 by 840 with no unit is ruled debt. No Page
  piece means anything until that is done. It is not in the order.
- **Roles exist only in the editing draft.** The order assumes the saved model is where
  kinds go. The draft-to-saved path has no encoding. That is step 0.
- **The resolver before collectors is right, but lifting is in step 2.** Lifting
  rewrites which layer owns a value. It needs Undo across layers and the journal. That is
  not a step 2 item.
- **Views are buried in step 4.** There is no Write or Arrange view. The screenplay step
  hides a whole window rewrite.
- **Editions at step 6 is too late for the saved form.** If editions change what "a
  project's own rule" means, the saved form of step 2 is wrong and must be converted.
  Decide the edition axis in step 2 even if it is built in step 6.
- **Lifting the sample's constants is gone.** Part 2's step 4 was the proof test. Part 4
  dropped it. Without it Book and Magazine are never shown to reproduce today.
- **The programme's pause and the parts table are not mentioned.**

## 6. Five changes, ranked

1. **Add an eleventh piece, Ties:** anchors and relations between spans of content
   (references, notes, margin items, paired and aligned text). Fold "paired stories"
   into it.
2. **Specify the edition axis in the resolver now.** State how a spot change, a project
   rule and an edition's format rank, and what "here" means when several editions exist.
3. **Restrict where each piece type may sit, one per layer, bundle depth of two.** Give
   up "any piece at any layer".
4. **Draw the rules boundary before any rule:** one event, one constant comparison, one
   action, no chaining, no layout feedback.
5. **Rewrite the build order from the code:** step 0 is the page unit and a saved
   encoding for kinds; restore the sample-reproduces test; decide editions early; name
   the views as their own step.

Also worth doing: merge Collectors and Values or define the join; say where kits went;
add a meaning field to Kinds for accessible output; put direction into Page.
