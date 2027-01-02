# Hand-off: the review of the switch to the breaker

**For a ChatGPT reviewer in Codex, the strongest model available, at high effort. Written
2027-01-01 by the lead, a Claude session, on the owner's word ("Go on all of these", where
one of the things listed was a ChatGPT review of the switch).**

## Who is asking, and why

The owner is rebuilding Verity, his desktop publishing program, part by part in the
repository `verity-rebuild`. The breaker is the part that chooses where a paragraph's lines
break. It was built and reviewed earlier as a crate of its own, `crates/breaker`. On
2026-12-31 the window program was switched over to it: text whose line breaking is set to
Knuth-Plass is now set by the breaker and not by the window's earlier simple fill.

Claude models wrote the switch and everything after it, and only Claude models have read
it. The roster's rule A2 says nobody reviews what they wrote, and rule A3 says the reviewer
comes from the other model family. You are that review, and the first reader from outside
the family. Your job is to break the switch.

You are not shown the author's reasoning, and you should not ask for it. Use a conversation
that has not built or reviewed any part of Verity's line breaking.

## What you are given

The main checkout, `C:\Users\John\Desktop\Projects\verity-rebuild`, on `main`. **Change
nothing in it and run no gate in it.** To run anything, make your own copy of the
repository somewhere else and work there.

Review these three pieces of work, in this order of weight:

1. **The switch itself**, commit `47e9141` "Set Knuth-Plass text with the breaker". The
   difference from `b56b66f`. The files that matter are `desktop/src/font/composition.rs`,
   `desktop/src/font/plans.rs`, `desktop/src/font/pieces.rs`, and their tests
   `desktop/src/font/plan_tests.rs` and `desktop/src/font/comparison_tests.rs`.
2. **The word-split repair**, commit `30a22a0` "Stop a split word leaving one letter alone
   on a line". It changes which break points the window offers the breaker.
3. **The margin mark for a fallback**, commit `1fd5245` "Mark a paragraph in the margin
   when a line falls back", built 2027-01-01. The difference from `ef2b2ee`. It changed
   these files, and this hand-off came in the commit after it:
   - `crates/text-seam/src/flow.rs`, `crates/text-seam/src/lib.rs`,
     `crates/text-seam/tests/flow/check.rs`, `crates/text-seam/tests/flow/mixed.rs`,
     `crates/stand-in/src/lib.rs`, `crates/breaker/src/answer.rs` (comments only)
   - `desktop/src/font.rs`, `desktop/src/font/composition.rs`, `desktop/src/font/plans.rs`,
     `desktop/src/font/plan_tests.rs`
   - `desktop/src/editor/margin.rs` (new), `desktop/src/editor/margin_tests.rs` (new),
     `desktop/src/book/margin_tests.rs` (new), `desktop/src/editor.rs`,
     `desktop/src/pointer.rs`, `desktop/src/window.rs`, `desktop/src/window_tests.rs`,
     `desktop/src/main.rs`, `desktop/src/launch.rs`, `desktop/src/book.rs`,
     `desktop/src/book/scroll.rs`, `desktop/src/book/workspace.rs`
   - `docs/TECH_DEBT.md`, `maps/FILES.md`, `maps/ITEMS.md`

   Two later changes belong with it. Commit `217d66d` counts the marked lines in the
   comparison (`desktop/src/font/comparison_tests/fallbacks.rs`). Commit `ad5c5e5` "Show the
   margin mark for every story in the editing view" shows the mark for every story on every
   page of the editing view, not only the one being edited (`desktop/src/editor/margin.rs`,
   `desktop/src/book/painting.rs`, `scroll.rs`, `viewing.rs`, `desktop/src/pointer.rs`), and
   adds tests of a saved paragraph with no stated first-line indent
   (`desktop/src/book/unstated_indent_tests.rs`).

Read first: `docs/BUILD_GUIDE.md` (the rules; section 2 defines the words),
`docs/CODE_STANDARD.md`, `docs/AGENT_ROSTER.md`, and in `docs/TECH_DEBT.md` the last entry
(TD81) and the entry "How a fallback and an overrun are shown is ruled before a mark has
been drawn". You may read `crates/breaker`, `crates/text-seam`, `crates/placement` and
`crates/door` to check a claim. The breaker crate itself is not under review here: it has
had its own. Do say so if the switch shows a fault in it.

Do not read `docs/reviews/` or `docs/plans/BREAKER_BUILD_REPORT.md`, so that your reading
is your own. Do not read the old Verity repositories or look for them.

## What the owner has already ruled

These are fixed ground. Do not argue them; do say if the code breaks one.

- **Knuth-Plass text is set by the breaker**, and it is the default for new text.
- **A fallback is shown by a mark in the margin beside the paragraph**; pointing at it
  shows one sentence; nothing prints (2026-12-20).
- **The quiet fallback is recorded as debt**, TD81 (2026-12-31).
- **Halves round away from zero**, and every rounding is named (guide N3).

The look of the mark and the wording of its four sentences are the lead's proposals. The
owner has not seen the mark in a window. Say what you think of them, briefly; they are not
the main work.

## What to look for

In order of how much a fault would cost:

1. **A line that differs from what the breaker chose.** `plans.rs` plans a whole paragraph
   and hands the page one line at a time. Look for any way the page can be given a line the
   plan did not choose, or a line from a plan made for other widths, another alignment or
   other text. The kept plans are compared on all they were planned from; try to find
   something a line depends on that is not in that comparison.
2. **A paragraph that crosses into a column of another width.** Where the next line does
   not start where the plan for that width has one, the lines just ahead are planned again
   from there (`lines_ahead`, about a dozen lines). Find a paragraph where this gives a
   worse line than planning the whole, a line that never ends, or different lines on a
   second asking.
3. **The first-line indent.** `Plans::line` works out two widths from the width asked and
   the indent. Check the arithmetic for the first line and for later lines, for hanging
   indents, and against `Question::band` in `crates/text-seam/src/lib.rs`, which the page
   asks first.
4. **The caret's stops.** A space that ends a line takes no room in the plan but the caret
   can stand after it. Check the stops `run` makes against what
   `crates/text-seam/src/cursor.rs` accepts, at a paragraph's end and at a broken line.
5. **The word-split rule.** `strands_a_letter` in `pieces.rs` withholds a break that would
   leave a word's first or last letter alone where the narrowest line holds two letters.
   Find text where it withholds a break the paragraph needs, so that a line runs over or
   the breaker refuses, or where it still leaves a letter alone when it need not. Think of
   words of two and three letters, punctuation, typed hyphens, tabs and letters of very
   different widths.
6. **The fallback and its cause.** When the plan gives no line, `Fonts::line` fills the
   line by the earlier method and puts a cause on it (`Run.fallback`). Find a line that is
   filled the earlier way and carries no cause, a line that carries a cause it should not,
   or a cause that goes stale when rows are kept and copied by the caches in
   `crates/text-seam/src/cache.rs` and `cursor/composition.rs`. Note that a paragraph with
   one split word carries "no legal answer" on every line; say whether that is right.
7. **The mark.** It is drawn with the guides so that export and Preview never have it.
   Find a way it reaches an exported or previewed page, is drawn beside the wrong
   paragraph, or is not redrawn when the pointer moves on or off it.
8. **The change to the seam.** `Run` gained a public field and `Fallback` is a new public
   type with two published names of the lead's choosing. Say whether this belongs in the
   seam, and whether anything that builds a `Run` was missed.
9. **The tests.** For each of the above, say whether a test would catch the fault you
   looked for. The plan tests ask the engine directly and so pass by `Question::band`; say
   where that hides something.

## What to hand back

A written result the owner can paste to the lead. For each finding:

- one sentence saying what is wrong, in plain words;
- the file and line;
- the smallest text, widths and settings that show it, and what happens against what
  should;
- whether you ran it or only read it;
- how bad it is: wrong lines on a page, a refused page, a misleading mark, or untidy code.

Then a short list of what you looked for and did not find, so the owner knows what was
covered. Say plainly what you could not check. Do not repair anything.
