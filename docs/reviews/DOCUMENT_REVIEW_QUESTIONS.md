# Document foundation review decisions

John approved the eight rulings and the confirmed fixes on December 11, 2026.
The [approved handoff](../handoffs/DOCUMENT_TO_FOUR_PAGE_ALPHA.md#approved-owner-rulings)
gives the implementation wording. The [checked findings](DOCUMENT_REVIEW_FINDINGS.md)
preserve the original review verdicts.

## Part 1. The eight decisions

### 1. Is a repeated identity one thing or two? (from D1 and D2)

A stored state should never hold two rows with one number. When it does, the check already
refuses it (`identity_twice`). The question is what else it reports about those rows.

- Today it is both: names treat the two rows as two things (so a docket repeated gives a name
  clash with itself), and links treat them as one (the last row given wins), so the report
  changes with the order the rows came in.
- **(a) Two things.** Check each row against everything. Links to that number are ambiguous: a
  link to it is reported if either row is the wrong kind.
- **(b) One broken thing.** Report `identity_twice`, check each row's own values on their own,
  and report nothing that depends on which of the rows is "the" one: no name clash among them,
  no link findings through that number.

**Approved.** Refuse the duplicate ID and keep the existing two-row name-clash rule.
Report link findings that can be established without choosing a duplicate as the target.
Reversing the rows must yield the same findings.

### 2. Which thing does a misfitting write name? (from D7)

When replay meets a write whose "what was there" is not there, it refuses with `does_not_fit`
and names nothing. Your ruled 4.14 says a refusal names the thing in the way, and
`does_not_fit` is not on the short list of names that may give nothing.

**Approved.** Name the thing whose own values or list the write changes, or the
thing it makes or removes. (The independent cases expect the bare form today and will change
with it.)

### 3. May a change to a list cost the length of the whole list? (from D5)

Keeping the earlier document beside the changed one (for undo, a trial run or a grouped edit)
must not cost more as the untouched part grows (Gen 13). Today a rename of a docket copies its
whole page list: 8 bytes a page, 8 MB at a million pages. Adding one page copies it twice over.

**Approved.** A rename shares the untouched page list. A one-item insertion or move shares
untouched portions, including while Undo holds the prior revision. Measure retained memory
as well as row sharing.

### 4. Which name refuses VaryFormat on a page that does not use the format? (Q1)

Today it is `does_not_fit`, which 4.14 keeps for writes, not changes. None of the 36 names fits.
Sharing the name also stops a script telling a stale journal write from an author's wrong
selection.

- **(a)** A new name, ruled with its first user (cross-brief ruling 11), such as
  `format_not_used`.
- **(b)** Treat a page that does not use the format as nothing to do for that page.

**Approved.** Refuse the change with `format_not_used`.

### 5. Where is "an asset keeps its picture" checked? (Q2)

Replay refuses a fitting write that changes an asset's fingerprint, but accepts the same change
split over two groups. Gen 5 says replay checks only fit. A single stored state cannot know what
an asset was bound to before, so this is a fact about history.

**Approved.** Record checks the asset's binding across journal history, including removal and
recreation in separate groups. Document checks replay fit and validates the resulting state.

### 6. The fields the foundation cannot hold yet (Q3)

Anchors, descriptions, extension data, a docket's reading order, a page's parent, hidden list
and objects, and a style's basis cannot be held in a row yet. A file with any of them filled in
is refused by the Record adapter, not by Document's check, and under no ruled name.

**Approved.** Record refuses a populated unsupported field with `field_not_supported`.
Enumerate the affected fields, preserve the last verified document on refusal, and extend
Document as the corresponding features are built.

### 7. What does `place_out_of_range` name? (Q4)

For an insertion it names the holder (the project or the docket); for a move, the moved thing.

**Approved.** Name the owner of the destination list for both insertion and move.

### 8. Setting the title, author and language (Q5)

Str 1 says each of the project's three facts is set later by a change of its own. The
foundation has no such change, and the plan does not say it was put off.

**Approved.** Add changes for title, author and language now. Undo restores the prior value
and preserves the spent allocation ceiling.

## Part 2. Approved fixes

- **D1.** The list of findings for a broken file depends on row order. Fix follows question 1.
- **D3.** Varying a format over no pages with a bad width says "nothing to do" instead of
  refusing the width.
- **D4.** A second style with no basis is reported under the wrong name.
- **D5.** Keeping an earlier document copies whole lists. Fix follows question 3.
- **D6.** A finding does not say which part found it (`document`). The plan left it out too.
- **D7.** `does_not_fit` names no thing. Fix follows question 2.
- **S1.** The two write shapes take their values by position, with the earlier and the new
  value of one type side by side; give them named fields before Record publishes the save
  format.
- **S2.** Single-letter names in several places.
- **S3.** Public items lack their used-by lists (guide H11).

## Part 3. Thrown out

- **D2** (a repeated docket clashes with its own name): disproved. The brief's own words call
  the two rows two things. It is folded into question 1.
- **S3's second half** (comments without failure behaviour): disproved. Every function that can
  fail says how.
