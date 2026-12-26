# How Verity divides publishing responsibilities

**John adopted these three decisions provisionally.** They apply across the [nine publishing contracts](../TECH_DEBT.md#what-the-nine-provisional-contracts-cover) and to the review of earlier repairs. They leave the 40 [grouped proposals](REPAIR_GROUPS.md) at their existing review status. They grant no implementation or release approval.

## 1. Organise by responsibility

Use a dedicated file as the default home for a responsibility. Give each consequential decision one authoritative implementation. Callers may check the same rule at several entry points. They should all ask the same owner.

Keep a coherent operation together when splitting it would make its guarantees harder to check. Follow the existing [files and modules ruling](../CODE_STANDARD.md#7-files-and-modules). Keep useful existing libraries. Introduce stricter access controls or a separate library when complexity, reuse or risk justifies the cost. Explain the specific problem that stronger isolation solves, such as a second caller that can discard author work.

For example, Add, Save and Visit can all need earlier typing to finish. One owner determines how much of the typing has been accepted. Each caller owns the decision to continue its own action. Add alone knows whether it began adding a manual page.

## 2. Keep publishing decisions independent of the desktop

A publishing rule must be usable and testable without launching Verity, constructing its application or window, dispatching keys or clicks, opening a chooser, or interpreting a message. This applies even when the source file lives under `desktop/`.

The desktop translates input and presents outcomes. Pass the rule the relevant facts and the user's explicit choices. Return a decision, any effects already accepted, what remains to do and the reason for a refusal. Keep platform work such as reading the clipboard or obtaining a Windows file handle at the appropriate boundary. A storage test may use real files without involving the interface.

For example, the editor can report an unfinished paragraph while storage reports an interrupted backup. Keep both facts. The interface can give **Check save** priority, explain the paragraph and offer safe actions. Changing the wording or hiding a toolbar must leave the decisions unchanged.

## 3. Retire Book as the general publication container

Treat `desktop/src/book.rs` and `desktop/src/book/` as transitional. Dismantle their general application role progressively as repairs reach each responsibility. Give new shared publishing rules a format-neutral home. Apply the same test wherever Magazine conventions are embedded. Book and Magazine are publication formats that use the same engine as a publisher's custom format.

For each responsibility, retain a suitable owner, extract shared behaviour, delegate a convention to the format, preserve a compatibility path or retire a superseded route. Several outcomes can apply to one file. Keep authored settings, page and story identities, links, histories, existing readers and recovery intact. An old name alone never justifies deletion or a file conversion.

Begin with the [repair-by-repair map](BOOK_AND_MAGAZINE_RESPONSIBILITIES.md) and [file index](BOOK_AND_MAGAZINE_FILES.md). These are proposed assignments. This decision does not fix the final folder layout, require new libraries or authorise changing saved work.

## Applying the decisions to a repair

In the specification or review, answer four questions in proportion to the change.

1. Which file owns the decision, and which callers or duplicate implementations give it up?
2. Which facts and choices cross the boundary? What survives success, refusal, partial completion and retry?
3. Which test exercises the decision without the desktop? Which separate test proves the actual desktop action follows that decision?
4. Which overlaps remain, what risk do they pose and when should they be revisited?

Separate moves that preserve behaviour from new publishing behaviour. Run existing checks across a move. Write acceptance tests for the new behaviour before implementing it. Preserve earlier review records and record any change to their assumptions.

The [earlier review of Repairs 4 and 1A](../reviews/REPAIR_1A_ARCHITECTURE_CHECK.md) applied the first two decisions. The [current map](BOOK_AND_MAGAZINE_RESPONSIBILITIES.md) supersedes its example location for edit acceptance.
