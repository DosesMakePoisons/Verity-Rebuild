# Addendum 1 to the breaker's first orders

**For all four agents of step B1b: the builder, the twin builder, the case writer and the writer
of the checker. The same text goes to each. Written 2026-12-20 by the planner, on the lead's
order, after the twin builder asked two questions at task T18. It amends your order where it
says so; everything else in your order stands.** Both changes are the lead's readings, not the
owner's words. No refusal and no word is added.

## Who is asking, and why

The twin builder found two points that the interface could not carry, in its words:

1. "How should Exact distinguish a lone word from words separated by rigid glue? Readings 6, 7
   and 9 need that distinction. Equal natural widths and zero give can produce identical
   `LineFacts` in both cases."
2. "How should setting distinguish a free last line from a judged one? Section 4.4 requires
   different spacing, but the scheme interface has no reader for that setting. Even a positive
   strain can round to a zero score."

Both gaps are real. In the first, a line of one box and a line of two boxes joined by glue with
no stretch and no shrink can hand Exact the same line facts, yet readings 6 and 9 give them
different answers. In the second, whether the last line is free is a field of Exact's own
settings, which the search never sees, and a score of nought does not say that a line falls
short.

## What a right answer is (for all four)

Nothing changes in what a right answer is. Readings 6 to 10 mean what they meant: "glue that
takes room" is every glue piece on the line except the glue that takes no room at a taken break
(reading 12). A lone word has none; a line with some glue has at least one, whatever its
stretch and shrink. A free last line that falls short is set at its natural width (reading 8); a
judged one shares its shortfall like any other line. **The checker's writer:** your checker's
interface and your reading of Exact do not change, and you need do nothing more.

## The change to the interface (builder, twin builder, case writer)

In `crates/breaker/src/scheme.rs`. Old:

```rust
    fn remember(&self, line: &LineFacts, class: Class) -> Memory;  // question 7, after a line
```

```rust
    pub letters: LetterGive,
```

New:

```rust
    fn remember(&self, line: &LineFacts, class: Class) -> Memory;  // question 7, after a line
    fn is_set_at_natural_width(&self, line: &LineFacts) -> bool;   // setting a chosen line
```

```rust
    pub letters: LetterGive,
    pub glue_pieces: u32,        // the glue pieces on the line that take room (reading 12)
```

- **`glue_pieces`** counts the glue pieces on the line, leaving out the glue that takes no room
  (reading 12). The standing give is not a piece and is not counted. Glue before the line's last
  tab is counted.
- **`is_set_at_natural_width`** is asked once for each line of the answer, after the breaks are
  chosen, before the line is set. It is not counted as work: the brief's work counts the search's
  judging, and setting comes after it. Exact answers yes exactly when the line ends at the
  paragraph's end, field 12 is free, and the line's shortfall is above nought. A scheme whose last
  line is made free by glue, as TeX's is, answers no, and its glue takes the shortfall.

Why these and not others: a count is the smallest fact that tells the two lines apart, and it is
the search's to give, since only the search knows which glue takes room. How a line is set
belongs to the scheme, whose settings say whether the last line is free; a reader on the scheme
keeps that out of the search. The TeX scheme can live with both (the task list, section 9).

## The readings that change

- **Readings 6, 7 and 9:** under Exact, "no glue that takes room" is `glue_pieces` of nought, and
  "some glue" is `glue_pieces` above nought.
- **Reading 8:** the search sets a free last line at its natural width because Exact answers yes
  to `is_set_at_natural_width`.
- **The setting of a chosen line** (the task list, the last paragraph of 4.4) now opens: "A line
  for which the scheme answers yes to `is_set_at_natural_width`, or which has no give (a lone
  word), or which overruns, is set at its natural width." The rest of the paragraph stands.

## The cases this adds (case writer)

- One box alone, and two boxes joined by glue with no stretch and no shrink, of the same natural
  width, on a line with no standing give and a shortfall above nought: through Exact's trait with
  `glue_pieces` of nought and of one, the first can be set, scores 10,000.00 and is very loose
  (reading 6); the second cannot be set in the try (reading 9). The checker's `cost_of_set`
  marks the first settable and the second not.
- The lone-last-word charge (field 11) on a last line of one box, and not on two boxes joined by
  rigid glue (reading 7).
- A word followed by its space at a taken break is still a lone word: that glue takes no room.
- The same paragraph under a free and a judged last line: through first fit, the same breaks and
  the same `work()`; the last line's places at its natural width when free, its shortfall shared
  when judged; and a last line whose strain is above nought but whose score rounds to nought, set
  at its natural width when free.
- `is_set_at_natural_width` through Exact's trait: yes for a free last line that falls short; no
  when it is judged, when it is not the last line, and when its shortfall is nought or below.
- The test scheme gives its own answer to `is_set_at_natural_width`, and the setting follows it.

## What to do now

Make the change where you are, as part of your current task, and say in your report that you
took in addendum 1. Builders: if your T20 is already past, reopen `scheme.rs` for these two
items only, and write the change into your report. Do not report a check you did not run.
