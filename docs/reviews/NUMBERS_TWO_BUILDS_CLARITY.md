# Numbers: which of the two builds is clearer

**Read 2026-12-10, blind: the reader (Opus 5.5) was given the two builds as A and B and was
not told who built either. A is the twin, built by ChatGPT's Astra. B is the first build,
built by Claude's Fable. The reader has no write tool, so the lead wrote its findings down.
The choice is the owner's.**

## Its judgement

Keep B, the first build, for this owner. "Fairly sure: about five to one." Both are well
made. Three reasons decide it:

1. **If a bound is ever wrong, B mostly says so and A mostly gives a wrong number.** B checks
   52 steps that should never fail and returns `working_fault` from each. A has 11 such
   branches and 71 calls that wrap round silently. The plan allows A's way where the bound is
   written beside the step, but several of A's have none.
2. **B's reasons can be followed from the page.** A's are short, use undefined mathematical
   words, and often leave out what the caller must promise.
3. **B is written in the guide's words.** A search for outside words, such as numerator,
   modulo and significand, found 71 lines in A and none in B.

## Size

| | A, the twin | B, the first build |
|---|---|---|
| Lines of code | 1,058 | 1,154 |
| Comment lines | 562 | 1,243 |
| Longest file | `decimal.rs`, 288 | `decimal.rs`, 396 (the limit is 400) |
| Longest function | 39 lines | 33 lines |

A is shorter mainly because it explains less.

## Reasons whose arithmetic was checked

Thirteen in A and twelve in B. Every bound in B holds. In A every step is safe, but one
reason is not true of every caller (`fraction.rs:19`) and one is misleading
(`unrounded.rs:193`). Five places in A have a reason missing or unsaid. The most serious is
`fraction.rs:24-30`: the rounding rests on a bottom above zero and neither checks nor says so.

## What B should take from A if it is kept

- One shared step that carries the loss and the cause through the range check, as A's
  `try_map` does. B writes this out 11 times; sharing it gives `decimal.rs` room.
- Refuse more than 18 places at the top of the function, not at the end.
- The plain `turn_over` in place of one that calls itself.
- Named users on `Refusal`.

And in B itself: delete the loose sentence at `bits.rs:194-195`; say "a negative power" at
`bits.rs:169-174`; rename the variant `Worth::Fraction`, which holds a `Division`; cut
repeated comment text, since the owner rewrites the comments.

## Not checked

The reader ran nothing. It did not check every used-by list, all 71 wrapping calls or all 52
branches. Whether the two agree is in `docs/proofs/NUMBERS_TWIN_COMPARISON.md`.
