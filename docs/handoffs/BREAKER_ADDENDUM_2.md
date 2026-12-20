# Addendum 2 to the breaker's first orders

**For all four agents of step B1b: the builder, the twin builder, the case writer and the writer
of the checker. The same text goes to each. Written 2026-12-20 by the planner, on the lead's
order, after the builder read its order and asked six things before writing code. It amends your
order where it says so, after addendum 1; everything else stands.** Every answer here is the
lead's reading, not the owner's words, except where a source is cited. No refusal and no word is
added.

## Who is asking, and why

The builder found that `Line::places()` could not be built truthfully from what Numbers offers;
that Exact's class numbers and its memory before line one were not fixed, though cases read them
through the trait; and six smaller points. Numbers is built and landed and does not change.

## 1. The places of a line (the interface changes)

`line::share_by_weights` places the shared shortfall only. A piece's place is also the natural
length before it, and no public maker of a `Rounded<Length>` lets the breaker add that length.
So a place is handed back in its two exact parts.

Old, in `crates/breaker/src/answer.rs`:

```rust
    pub fn places(&self) -> &[Rounded<Length>];
```

New:

```rust
pub struct Place {
    pub natural: Length,                 // the natural length before the piece on the line
    pub shared: Option<Rounded<Length>>, // the shortfall shared out before it; None: none
}
    pub fn places(&self) -> &[Place];
```

**Reading 16. A line's places.** `places()` holds one `Place` for each piece from `first()` up
to and including the break point the line ends at (to the last piece, at the paragraph's end),
then one for where the line ends, as before. A piece's place is `natural` plus the result of
`shared`. The sum is exact, since adding a whole length loses nothing, and its loss is
`shared`'s loss alone. `shared` is the place `line::share_by_weights` gives, under `line_place`,
for that piece's running weight, so the one rounding stays inside Numbers' sharing. On a line
set at its natural width (reading 10 and addendum 1), nothing is shared and every `shared` is
`None`. On a line whose shortfall is shared, every `shared` is `Some`, and the last is the whole
shortfall with nothing lost.

Two other ways were weighed and set aside. Sharing the whole line by weights would need weights
below nought where a glue's shrink passes its natural width, products past 64 bits, and a line
of width nought shares nothing. Rounding each place outside `line::share_by_weights`, through
`UnroundedLength::round` with the natural length as its origin, would give the same results and
losses under the cause `line_place`. But it would do the sharing's sum a second time in each
build, with the breaker no longer using the operation Numbers built for it.

## 2. Exact's classes and memory

**Reading 17. Exact's class numbers:** tight `Class(0)`, normal `Class(1)`, loose `Class(2)`,
very loose `Class(3)`, in the brief's order. Two lines are "more than one class apart" when
their numbers differ by more than one.

**Reading 18. Exact's memory.** Before line one, `first_memory()` is `Memory([0, 0, 0, 0])`: no
class. After a line of class c, `remember` gives `Memory([1, c, 0, 0])`: the first number says
a class is held, the second is the class. The last two are always nought.

## 3. The smaller points

**Reading 19. The try first fit uses.** First fit, chosen by the author or run as the fallback,
uses the scheme's first try: the kinds of break point it allows and the give it adds. Under
Exact that is its one try, spaces and typed hyphens. A scheme with no tries: first fit's lines
may end only at the paragraph's end, or by the last-resort and overrun rules of the brief's
section 6. The whole-paragraph search makes no try and falls back as
`fell_back_no_legal_answer`.

**Reading 20. The paragraph's end carries no charge.** A line that ends at the paragraph's end
is handed a charge of `Charge(0)`, as the checker's reading of Exact's cost already says.

**Reading 21. What `scheme_range` covers,** exactly and nothing else. Before any work, a
declaration is refused when: its step is not above nought; its memory bound is given and is
below nought; any of its three ranges has its least above its most;
`most_shortfall_or_give` is below nought; or its costs range passes the bound of reading 22.
And, reading 13: a score from question 2, or a cost from question 4 or 5, outside its declared
range.

**Reading 22. No total passes 128 bits.** A paragraph has at most 100,000 pieces, so at most
100,000 lines, and each line adds two costs. So a declared costs range must lie within
-850,705,917,302,346,158,658,436,518,579,420 to 850,705,917,302,346,158,658,436,518,579,420,
which is (2^127 - 1) / 200,000 rounded down. With that, no total can pass 128 bits, and no
refusal is needed for one. Exact's range, up to 1,220,000,000,000, is far inside it.

**How the search counts its work.** Two of the builder's points, whether last-resort ends are
walked in the same pass and what a line with a tab counts, are about how the search walks.
They change no answer, no cost and no refusal. They are readings 23 and 24 of the builders'
orders and the task list's section 4.4. The lead hands the two builders those passages with
this addendum.

## 4. The cases this adds (case writer)

- Places: a line set at its natural width has every `shared` of `None`, and its last natural
  equals the line's natural width. A stretched line's `shared` places equal those of
  `line::share_by_weights` for the same shortfall and weights. Each place is natural plus
  shared exactly, and the last `shared` is the shortfall with nothing lost.
- Through Exact's trait: each class number at each class edge; `first_memory()`; `remember`
  after each class; the neighbour charge between classes 0 and 2 and between 1 and 3, and none
  between 1 and 2.
- The test scheme with no tries: first fit's breaks fall only at the paragraph's end, or by the
  last-resort and overrun rules.
- A line ending at the paragraph's end costs as a charge of nought, under the test scheme
  whose cost reads the charge.
- `scheme_range` for each cause of reading 21, at each edge and one past it. A declaration
  outside none of them, such as a charges range wider than a piece's, is accepted.

## 5. The checker's writer

Nothing changes in what a right answer is, nor in your interface. Your class order and the
charge of nought at the paragraph's end already stand in your reading of Exact.

## What to do now

Take these in as part of your current task, and say in your report that you took in addendum
2. Builders: reopen what you have built for them only. Do not report a check you did not run.
