# Repair 1A · Recovering a paragraph and a layout edit

The [original investigation](REPAIR_1A_E03B_CONTROLS.md) reproduced seven failures before this repair. This work covers the first ordinary text synchronisation refusal and the overlapping edits in [E03b](../plans/REPAIR_1A_IMMEDIATE_EXTRACTIONS.md#acceptance-tests-first). It does not start 1A.2.

## Publisher contract

A failed paragraph remains in its editor. A pending layout edit stays a preview. Retry checks the original story, revision, frame hosts, page identities and accepted document, as before. F5 accepts only the text. It never repeats Add. A banner asks for Enter to confirm the preview or Escape to cancel it. An outside click, a second release, pointer motion or switching windows cannot confirm the recovered preview. The rotation dialog also has its own explicit buttons.

| Example | What the tests require |
|---|---|
| Click Add with width 510 entered for a photograph 552 wide | If synchronisation fails, retain 510. F5 leaves the photograph at 552. Enter applies 510. The page count stays the same. Ordinary successful field-first Add still works. |
| Move a photograph or rotate it 15 degrees | Keep the destination or angle when refused. The photograph and anchored caption move together in one artwork step. Selection changes cannot redirect the move. |
| Adjust line spacing or resize a frame | A refused release cannot create an editor step or erase Redo. A full rescan uses the original frame plan. A refused spacing command cannot move the caret. |
| Resize in an automatically flowing story | The temporary frame plan can depend on a prior set of continuation pages. Escape cancels only the resize. F5 can then retry the text. The publisher must make that resize again. |
| More text arrives through the input method | Keep committed text separate. Copy with Ctrl+C before retrying or finishing the recovered preview. A failed clipboard transfer keeps the text available. |

File operations, page changes, history and competing commands wait while a recovered preview is held. The existing [Docket entry rule](REPAIR_1A_TD72_EXIT.md) remains separate. The control tests compare ordinary and recovered outcomes for six controls, including Undo, Redo, Save, reopen and a second Undo and Redo. A further trial starts with an existing Redo in each of the editor and artwork histories. The second resize in this trial starts at the editor handle directly.

## Responsibilities and limits

- [Editing policy](../../desktop/src/editing/gesture.rs) decides between a separate confirmation and cancellation first. [Desktop settlement](../../desktop/src/book/settlement.rs) identifies the active control and handles Retry, confirmation and cancellation.
- [Input](../../desktop/src/input.rs) handles the event order. The tests enter the production held-key route immediately after the window library supplies the logical key, press state and repeat or synthetic flag. This exercises preedit, flow preparation when applicable, routing and trailing publication. Pointer, focus and input-method tests use window events through App input. These are controlled tests. They do not simulate hardware or the operating system clipboard.
- [Transform installation](../../desktop/src/book/transform.rs) validates the placement and anchors before adding local history. [Frame snapshots](../../desktop/src/editor/resize.rs) separate the accepted plan from the displayed preview. A local installation owns the step even if subsequent publication fails. [Later-stage failures and emergency recovery](REPAIR_1A_FIRST_SYNC.md) remain separate work. There is no journal schema change or project-wide Undo redesign here.

## Evidence and test replacements

The old acceptance patch is historical and applies to the archived pre-repair tree only. The active [control tests](../../desktop/src/book/regression/page_baseline/pending/controls.rs), [settlement and history tests](../../desktop/src/book/regression/page_baseline/pending/controls/recovery.rs) and [menu tests](../../desktop/src/book/regression/page_baseline/pending/refusal_first.rs) supersede it.

- The six positive exit checks replace `e03b_finish_keeps_earlier_story_available` and its diagnostic fallback. Retaining a copyable paragraph alone no longer passes.
- `e03b_td73_add_press_preserves_story_but_loses_width` became `exit_width` and now requires a successful confirmation of 510.
- Two menu assertions requiring Retry to fail during a move or rotation were superseded. Both previews can now survive explicit text retry. Menu cancellation, the caret check and the originally optional rotation check remain covered.
- The direct Add spacing probe now checks the same early refusal as the other drags. A separate forced publication and a real motion event exercise failure while the control is active. The artwork trial repeats its actual last cursor point so the ordinary and refused attempts request the same move.
- A wider run caught an ordinary invalid-size regression. The existing `studio_transform_text_resize_align_and_refuse` assertion is unchanged and passed after the correction.

Local evidence is in the adjacent worktrees folder under `repair-1a-td73-fix`. The verified pre-repair source is in `before.zip`. The seven-failure reproduction is in `red.log`. The final inputs are identified by `before.txt`, `after.txt`, `files.txt` and `td73.diff`. The changed-input list over `48e8271` went from 69 to 80 paths. Its final SHA-256 is `9dcd38ec75f9cdc234bf6a1201aa01255499e686be688d539f0728482d194275`. Only the 28 paths in the delta belong to this repair under desktop and crates. The commands and outcomes are in `commands.txt`, `release-commands.txt` and the matching `final-*.log` files.

## Independent review and verification

**Claude Opus 5.5 approved the TD73 development implementation and tests, and cleared the E03b stop condition for 1A.2.** This is not a release approval. The first review requested a matching delta, completed logs, explicit documentation of the replaced tests and stronger keyboard evidence. The follow-up reviewed the corrections and found no remaining blocker. The two read-only verdicts are in `review1.json` and `review2.json`. Codex ran the tests and verified the source list and delta against the pre-repair archive. Claude did not recompute the hashes.

| Check | Result |
|---|---|
| Focused editing, journal and recovery | 97 passed |
| Default-feature controls and Docket | 50 passed, overlapping the focused run |
| Full desktop release suite | 450 passed, four known failures, five run separately |
| Separate sequential run | All five passed |
| Formatting, both strict Clippy runs and desktop development build | Passed |

The four [R1.04 cases](REPAIR_1_BASELINE.md#r102-and-r104-failures) remain visible in the release run. They are `r1_04_delete_eligibility`, `r1_04_delete_new_library_source`, `r1_04_late_add_focus_change` and `r1_04_late_move_endpoint_replaced`. Their original assertions remain unchanged.

During active input-method composition, held Enter and Escape wait for composition to end. A late commit is displayed as uninserted text. Ctrl+C must succeed before finishing the preview. Check keyboard translation, actual clipboard access and the clarity of the preedit feedback in a live Windows trial. Some menu and Docket tests still use logical keys. The development approval covers the controlled paths above.
