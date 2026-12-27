# Addendum 4 to the breaker's first orders

**For the builder, the case writer and whoever keeps the checker. Written 2026-12-27 by the
lead, after a blind attack on the breaker (`docs/plans/BREAKER_BUILD_REPORT.md`, last section).
The owner said "Yes fix" to its list on 2026-12-27. He was told then that a paragraph with a very
loose line would get a second try, and that an overlong word would affect only the lines round
it. The readings below are the lead's way of doing that, not his words. They amend addenda 1 to
3 and the first orders where they say so. Everything else stands.**

## The new readings

30. **A line with no give and a shortfall above nought can be set** (replaces reading 9, and
    joins reading 6). It makes no difference whether glue takes room on it. Its score is the
    worst the settings allow: 10,000.00 when field 4 is none, else the badness of field 4's
    strain. Its class is very loose, and it is set at its natural width. This holds in the search
    and in first fit. The lone-last-word charge still turns on `glue_pieces` (reading 7).
    *Why:* a tab leaves the glue before it with no give, so a line of two words and a tab could
    not be set though it fitted. Text that is not justified, handed over with no standing give,
    came out nearly a word to a line.
31. **Exact has a new last field, `extra_give`:** a length from nought to 2^37, or
    `setting_range`, checked after the other fields. At nought Exact makes its one try, as
    before. Above nought it makes a second try, with the same kinds of break and
    `added: extra_give`.
32. **The second try runs when the first gives no way to the paragraph's end, or when its winner
    has a ruined line:** one whose score is the worst the settings allow. Its answer is then used,
    with its own costs, worked with the added give. If the second try goes past a limit or finds
    no way, the first try's winner is used, if there was one. A line kept by reading 34 is never
    counted as a ruined line. Work is counted over both tries, and the second costs one unit when
    it begins (decision 36). The added give takes no share when a line is set, so a line's
    spaces are still shared by their own stretch.
33. **The search asks for this by a new question of the scheme,** `may_improve(attempt, winner)`,
    put only after a try succeeded and only when a later try is left. Its default answer is no,
    so a scheme that does not answer it stops at the first try that succeeds, as before.
    `WayOfBreaking` gains `worst`, the highest score among its lines, leaving out lines kept by
    reading 34 (nought when it has no others).
34. **A start that is stuck** (amends decision 58 and section 4.4, step 6). Exact's fallback is now
    `FallbackRun::FirstFitWhereStuck`. From a start where no end can be set, and whose first end is
    wider by its natural width than the line, the search keeps one line, chosen as first fit
    chooses it: the last last-resort end that fits, with the finding `last_resort_break`; else the
    first end, with the finding `overrun`. It is scored, classed and charged as first fit's line
    is. A start is not stuck when some end the try allows fits by its natural width and is refused
    for another reason, such as a loosest strain: no line is kept there, since first fit would
    take that end and nothing would report it. Its ends are walked again to choose it, and that work is counted too.
35. **A way with fewer such lines goes before any way with more,** whatever the totals. The tie
    order decides between ways with equally many. So a paragraph with any legal answer still gets
    its cheapest legal answer.
36. **What the answer says.** When a line given back carries a finding, the method is
    `whole_paragraph` and the reason is `fell_back_no_legal_answer`: no set of breaks kept every
    line within its limits, and the reason still stands. When there is no way to the end even so
    (a loosest strain too strict, say), or a limit is passed on the first try, the whole paragraph
    is set by first fit from its start, as before. `FirstFitFromStart` keeps its meaning, for
    schemes that ask for it.

37. **A word too wide for every line may be split wherever a line reaches it** (added later the
    same day; under `FirstFitWhereStuck` only). A stretch of pieces between two neighbouring
    ends of the kinds the try allows, or the paragraph's start or end, is too wide when, set at
    the start of a line, its natural width less its shrink is wider than the line in every
    slot: the end's own `adds` and the slot's standing give are included, and at the
    paragraph's start so is the glue before it. The last-resort break points inside such a
    stretch are then ends like any other for the search, from any start, at one unit of work
    each. A line that ends at one pays the break's charge, is judged like any other line, counts
    towards `worst`, and carries the finding `last_resort_break`. It is not a line kept by reading
    34. *Why:* the word must be split somewhere. If it had to start a line, the line before it
    would be left short, and the search would loosen every earlier line to fill it.
    Reading 34 still serves a word too wide only for some slots, one with no last-resort point
    inside, and a single box wider than its line. The author's own first fit, and first fit
    from the start, do not use this reading.

38. **A last try may split a word too wide for only some lines** (added 2026-12-27, after the
    second blinded review; the owner said "Yes, fix it first" when told that a long word could
    then be split in the narrow part when the only other choice is badly spaced lines). It
    amends readings 31, 32, 36 and 37.
    - `Try` gains `split_charge`, a cost or none, within the scheme's declared costs, or
      `scheme_range` when a line pays it. It is read only under `FirstFitWhereStuck`.
      With none a try works as before.
    - With a charge, a stretch (as reading 37 measures one) that is too wide for at least one
      slot but not for all may be split too, but only by a line whose own slot, or the slot
      after it, the stretch is too wide for. Past the last width listed, the slot after is the
      last width again. The last-resort points inside are then ends for that line, at one unit
      of work each. A line that ends at one is judged like any other, pays `split_charge`
      besides its own cost and charges, counts towards `worst`, and carries the finding
      `last_resort_break`. It is not a line kept by reading 34. A line that reading 34 keeps
      never pays the charge.
    - A stretch too wide for every slot is split as reading 37 says, at no charge.
    - Exact makes a third try whenever it makes a second (an `extra_give` above nought): the
      second's kinds and give, with a charge of half a ruined line's cost, rounded down: half of
      (100 x line charge + the worst score the settings allow) squared.
    - It is asked for as the second is: when the try before gave no way, or its winner has a
      ruined line. If it passes a limit or finds no way, the last winner stands. So it does
      when it came from a try that differs only by having no charge, and the new winner has as
      many lines kept by reading 34 and no lower a total, or has more: splitting must gain.
    - The caller takes `extra_give` from the narrowest width. A twentieth of a far wider line
      hides the ruined lines in the narrow ones, and this try is then never asked for.
    - A try that differs from the one before it only by having a charge is not made, and costs
      no work, when no stretch is too wide for some slots and not for all. (Under
      `FirstFitFromStart` it is made as before, since the charge is not read.) So a paragraph
      of one width never reaches it.
    - The reason `fell_back_no_legal_answer` then also means that every legal answer the tries
      found had a ruined line.
    *Why:* a narrow run of lines that opens into a wide one, as beside a picture, set one word
    to a line until the wide line was reached, only to keep the long word whole. The charge
    makes a split happen only where it saves more than half of a ruined line.

## Points the case writer asked about, settled by the lead

- **"Ruined"** is a score at or above the worst the settings allow. With a loosest strain below
  one, a tight line can score above it.
- **An overrun that ends at a last-resort point** reports only the overrun, as before.
- **A line kept on the second try** is scored with the added give, like every line of that try.
- **"Every slot"** is every width listed, whether or not the paragraph reaches it.
- **When the first try finds no way and the second passes a limit,** the reason is
  `fell_back_out_of_budget`.
- **When the first winner stands,** the work reported is all the work done, the second try's
  included, so it can be above the limit by the last end's units.
- **A finding on a planned line that is not given back,** since the room ended, gives no reason.

## The interface, as changed

```rust
pub struct ExactFields { /* as before, then */ pub extra_give: Length }
pub enum FallbackRun { FirstFitFromStart, FirstFitWhereStuck }
pub struct WayOfBreaking<'a> { pub total: Cost, pub lines: u32, pub route: &'a [usize], pub worst: Score }
pub struct Try { /* as before, then */ pub split_charge: Option<Cost> }
// in Scheme, with a default answer of false:
fn may_improve(&self, attempt: &Try, winner: &WayOfBreaking<'_>) -> bool;
```

## What does not change

What a line costs, the tie order, the limits, the count of work for an end, the proved stop,
places, and every rule of a scheme that declares `FirstFitFromStart`. A walk now goes straight to
the first box or tab after its start instead of reading each piece before it; no count changes.
