# The decimal's representation: three alternatives compared

**Written 2026-12-14 by the lead, on the owner's word. A comparison for his ruling and for a
second opinion from the other model family (roster W4). Nothing here is built, and nothing is
to be built from it until it has been reviewed and he has ruled.**

## 1. The question

The owner asked whether the decimal "unnecessarily restricts our future numerical
capabilities by requiring retained trailing zeros to occupy coefficient capacity", and named
three alternatives to compare. He ruled that N8 and every existing test stay as they are
meanwhile, with no silent normalising and no exception made for zero.

**What the decimal is today** (N8, Dec 1 to Dec 7; `crates/numbers/src/decimal.rs`). Two
fields: the digits, a signed whole number of at most 18 digits, and the places, 0 to 18.
The value is the pair, so 1.20 and 1.2 differ (Dec 2). It takes 16 bytes in memory and is
saved as two 64-bit wholes, digits then places (Record brief, Sea 3). All its arithmetic is
worked in one signed 128-bit whole number, and every bound is written down (N2, Gen 7; plan
section 7): a sum is below 2 x 10^36 and a product below 10^36, against a limit near
1.7 x 10^38.

**The restriction, stated exactly.** A place that is kept costs a digit whether or not it
holds anything. Three consequences, each true of the build today:

| Asked for | Today | Why |
|---|---|---|
| 999,999,999,999,999,999 plus 0.0 | `decimal_range` | The sum carries one place, and 18 nines at one place is 19 digits |
| 5 written with 18 places | `decimal_range` | 5 followed by 18 zeros is 19 digits |
| 123,456,789,012.12345678 | `decimal_range` | 20 digits, none of them a retained zero |

The first two are the owner's concern: the amount fits easily and only retained zeros are
refused. The third is a different limit, real digits, and only one of the alternatives moves
it. The comparison keeps the two apart, because an alternative can cure one and not the other.

## 2. The alternatives

**Alternative 1: significant digits, an exponent, and the places kept.** Three fields: the
digits with trailing zeros taken off, the power of ten that puts them in place, and the count
of places the value is written with. 1.20 is 12, exponent -1, two places; 1.2 is 12, exponent
-1, one place. The value is still the amount and the places together, so Dec 2 holds in the
same words. Retained zeros cost nothing: 18 nines plus 0.0 is 18 nines at one place.

It comes in two widths, and the choice matters:

- **1a, a free exponent.** Zeros are taken off the whole number too, so 12,000 is 12 with
  exponent 3. This reaches amounts far above 18 digits. It also puts a second power of ten
  beside the one Document already keeps for a value (Document decision 19c, -999 to 999),
  and two fields would then say the same thing.
- **1b, fractional zeros only.** The digits are held at the fewest places that carry the
  amount, and the written count is kept beside them. The exponent runs from -18 to 0 and is
  simply "the fewest places". Nothing new can be reached except what retained zeros were
  blocking. This is the smallest change that answers the owner's concern.

**Alternative 2: a packed 128-bit decimal, 36 digits and 36 places.** The same pair as today,
wider. It fits: 36 digits need 120 bits, the sign one, a count from 0 to 36 six, which is 127
of 128. Every value of today's decimal is a value of this one, unchanged.

**Alternative 3: today's decimal, with a wider exact result between steps.** The saved type
does not change. Exact add, subtract and multiply gain a form that hands back the whole
result, at most 37 digits and 36 places, in a second type that is never saved. The caller
then narrows it: exactly, which refuses if it does not fit, or to a named count of places,
which is a named rounding with its loss reported. The build already works this way inside
(`multiply_to_places` forms the product whole and rounds it once); the alternative makes the
whole result something a caller can hold.

## 3. The comparison

| | Today | 1b: digits, fewest places, places kept | 2: packed 128-bit | 3: wide result between steps |
|---|---|---|---|---|
| **Retained zeros cost capacity** | Yes | No | Yes, at 36 digits and not 18 | Yes in what is saved; no in the wide result |
| **Real digits** | 18 | 18 | 36 | 18 saved; up to 37 between steps |
| **Largest amount** | Below 10^18 | Below 10^18 | Below 10^36 | Below 10^18 saved |
| **What makes two values the same** | Digits and places | Amount and places: the same thing | Digits and places | Unchanged |
| **Forms that must be refused as unsound when read** | Digits or places out of range | Also: digits ending in zero while places could be fewer; places kept below the fewest; zero not at exponent 0 | Also: the spare bit set; places above 36 | Unchanged |
| **Exact add and multiply refuse** | When the written result passes 18 digits or 18 places | Only when the real digits pass 18, or places pass 18 | When the written result passes 36 digits or 36 places | Never, for one step from two saved decimals; the narrowing refuses or rounds |
| **Working stays inside 128 bits (N2, Gen 7)** | Yes | Yes, the same bounds | No. A product is below 10^72, about 240 bits | Yes, if two wide results are never combined |
| **A rounding's loss stays an exact fraction** | Yes | Yes | No. A bottom can reach 10^72, past what a loss holds | Yes. A bottom reaches 10^36, which fits |
| **Public interface** | | `digits()` changes meaning; one accessor added; `new` gains nothing or one argument | `new` and `digits()` move from 64 to 128 bits; `to_ratio` becomes refusable for real inputs | Additions only: one type, three operations, two narrowings |
| **Size and alignment in memory** | 16 bytes, aligned to 8 | 16 bytes, aligned to 8 | 16 bytes, aligned to 16; fields read by shift and mask | Saved type unchanged; the wide type is 32 bytes and is not stored |
| **Cost of an ordinary sum** | One 128-bit add | The same, then up to 18 divisions by ten to take zeros off | 128-bit steps for small values, hand-written 256-bit steps for large | Unchanged |
| **Saved form** | Two wholes | Three wholes; every old value converts exactly | The digits no longer fit one 64-bit whole | Unchanged |
| **Existing cases** | | Example 3 and its kin turn from refusal to result | Every case at the 18-digit edge turns | All stand; cases are added |

Performance figures are not in the table because none was measured. The rows say what work is
added, not how long it takes.

## 4. Each of the owner's points

- **Numerical integrity.** All three keep the rule that a step is exact or refused, and that
  rounding is named and reports its loss. Alternative 2 is the one that strains it: its
  products do not fit the 128-bit working, so Numbers would need its own 256-bit multiply and
  divide. H14 forbids outside code in Numbers, so that code is written and proved here, and
  it becomes the part of Numbers most likely to hold a fault.
- **Identity and canonical form.** Today every value has one form, with nothing to
  canonicalise. Alternative 1 introduces a form that must be kept canonical after every
  operation, and a saved record that is not canonical must be refused, or two records of one
  value would have different fingerprints. It needs one rule about zero (its exponent is
  always 0). That is a rule of encoding and not of arithmetic, but the owner asked for no
  zero-specific exceptions, so it is named here for him to weigh.
- **Magnitude and precision.** Only alternative 2 holds more real digits in a saved value.
  Whether a saved value needs more than 18 is the question behind it. Document already
  carries magnitude apart from the digits (the power of ten of decision 19c), and 18 digits is
  more than a double carries. No brief yet names a saved value that needs 19.
- **Arithmetic closure and intermediate overflow.** A product of two 18-digit decimals has up
  to 36 digits. Today that is refused unless the caller asks for a rounding in the same call.
  Alternative 3 closes one step exactly and lets the caller decide afterwards. It does not
  close a chain: a wide result times a decimal can reach 54 digits, so a chain narrows between
  steps or is refused. Alternative 2 closes nothing more than today, one size up: 36 nines
  plus 0.0 is refused for the same reason 18 nines plus 0.0 is now.
- **Exact loss reporting.** Covered in the table. Alternative 2 would force the mark "too
  fine to state" onto roundings of decimals, which the brief now reserves for doubles.
- **Existing public interfaces.** Alternative 3 fits cross-brief ruling 12 as it stands:
  Numbers gains additions when their first user is built. Alternatives 1 and 2 change
  signatures that the twin build and 1,100 cases were written against.
- **Document semantics.** A decimal is what an author typed, places included. All three keep
  that. Alternative 1a overlaps Document's power of ten and is the one to avoid for that
  reason. Under 1b and 2, how a value is shown and written through the door changes: the door
  writes a decimal as its digits and its places, and under 1b the digits as written can run
  to 36.
- **Save compatibility.** Alternative 3 changes nothing saved. Alternative 1b adds a third
  whole; old values convert exactly and without choice, and new values that use the gain
  cannot be read by an older reader. Alternative 2 does not fit Record's 64-bit items (Sea
  1), so the save form itself would change. The Record ruling sheet already holds that public
  file compatibility is reviewed before the first user release; a change to the saved decimal
  belongs before that review and not after.
- **Future collaboration.** Two machines must reach the same bytes for the same value. Whole
  numbers give that in every alternative. The risk is two encodings of one value, which
  alternative 1 must rule out by refusing non-canonical forms, and alternative 2 by fixing the
  spare bit. Mixed versions are the other risk: a newer writer can make values an older reader
  must refuse, under 1b and 2.

## 5. Combinations

- **3 with the range of 2.** This is the useful meeting of the two. The wide result of
  alternative 3 has the range alternative 2 proposes, 36 places and a digit more than its 36 for a sum, but it
  is never saved, never packed and never multiplied by another wide result, so it stays inside
  the 128-bit working. It gives the capacity of 2 where capacity is needed, between steps,
  without 2's costs.
- **3 first, 1b later if wanted.** Alternative 3 is purely additive and forecloses nothing.
  If 1b is ruled in afterwards, the wide type is unaffected and the narrowing simply succeeds
  more often.
- **1b with 2.** Possible, and it would be the widest form: 36 real digits with free retained
  zeros. It carries both sets of costs and nothing asks for it.
- **1a with Document's power folded in.** Not advised. Document keeps the authored power as
  written; a canonical exponent would have to keep a second, authored one beside it.

## 6. Recommendation

1. **Take alternative 3, with the wide result given the 36-digit, 36-place range of
   alternative 2, as the next addition to Numbers**, built when its first user is (ruling
   12). It changes nothing saved, nothing ruled and no existing case, and it removes the most
   common forced refusal: an exact product or sum that would fit after an explicit, reported
   narrowing.
2. **Treat alternative 1b as the direct answer to the owner's concern, and put it to him as a
   separate ruling on N8**, because it changes what the type accepts. It is cheap in memory
   and working, but it changes Example 3 and cases like it from a refusal to a result, changes
   `digits()`, adds a canonical form that Record must check, and adds a whole to the save.
   If it is wanted, the time is before the public-compatibility review, not after.
3. **Do not take alternative 2 as the saved form.** It does not remove the restriction the
   owner described; it moves it from 18 to 36. It breaks N2 and Gen 7, needs hand-written
   256-bit arithmetic in the part that may use no outside code, cannot report every loss as a
   fraction, and does not fit a saved item.

Under all three recommendations the owner's ruling of today stands unchanged for now: 18
nines plus 0.0 is `decimal_range`.

## 7. What has not been done, and what a reviewer should check

- **Nothing was measured or built.** No timing, no trial type, no changed case. The bit
  counts are worked from 10^36 < 2^120, 10^72 < 2^240 and 2 x 10^36 < 2^127 - 1.
- **Only the briefs were searched for users of a decimal,** not every plan. Document, Record,
  the door and the script host name it; shape work and placement work do not.
- **The reviewer should try to break three claims:** that 1b accepts every value today's type
  accepts and gives the same answer wherever today's type answers; that the wide result of
  alternative 3 never needs more than 128 bits in any operation offered on it; and that no
  brief needs a saved value of more than 18 real digits.
- **For the owner, if 1b is of interest:** whether a rule that zero's exponent is always 0
  counts as a zero-specific exception; and whether a value whose written form runs to 36
  digits is acceptable to show and to write through the door.

## 8. Corrections after the second opinion (2026-12-14)

The reviewer's summary reached the lead; its two reports and its package did not. The points
below were checked by the lead from the summary alone. Sections 1 to 7 are left as written so
that the review can still be read against them.

- **36 digits, not 37 (confirmed; the comparison was wrong).** Of two decimals lined up at the
  larger count of places, only the one with fewer places is scaled. The largest sum is
  (10^18 - 1) x 10^18 + (10^18 - 1) = (10^18 - 1)(10^18 + 1) = 10^36 - 1, which has 36
  digits. Sections 2, 3 and 5 say 37; the bound "below 2 x 10^36" in section 1 is true but
  loose. A wide result needs 36 digits and 36 places for any one exact step.
- **The narrow form of alternative 1 needs no rule about zero (confirmed; the comparison was
  wrong).** One rule serves every value: while the places are above 0 and the digits divide
  by ten, take a zero off. Zero divides by ten, so the same rule brings it to 0 places, and
  the places kept still record how it was written. Sections 3, 4 and 7 name a zero rule; it
  belongs only to 1a, the free exponent, and the question put to the owner in section 7
  falls away for 1b.
- **Alternative 3 needs a tighter limit than the table gives (confirmed).** A wide result
  times a decimal can reach 10^54, past 128 bits. Section 4 says so; the table's "if two wide
  results are never combined" does not. The safe statement is that a wide result takes part
  in no arithmetic at all: it is only compared, narrowed or rounded. The reviewer says it has
  worked the exact limits; they have not been seen.
- **The case against alternative 2 is partly overstated (accepted in part).** A wider
  coefficient can be saved as more than one 64-bit whole, as alternative 1b's third whole
  is, so "does not fit a saved item" is not an objection of its own. The objections that
  stand are the loss that can no longer always be an exact fraction and the wider working
  through all of Numbers. The reviewer's claim that some operations can settle their range
  early inside 128 bits has not been checked.
- **A fourth form, not yet assessed.** The reviewer proposes add and subtract "to requested
  places", beside the present `multiply_to_places` and `divide`, before any new public type
  is introduced. It would answer Example 3 by an explicit, reported step with no wide type.
  It needs the reviewer's report before it can be compared.

**Later the same day, the reviewer's full report arrived:**
`docs/reviews/CODEX_NUMBERS_JOB_2_REPRESENTATION.md`. It gives the exact limits for
alternative 3 (its section 2), the fourth route in full, and five questions for the owner.
The lead has read it but not yet set it against sections 1 to 8 point by point; do that
before any of the alternatives is built.
