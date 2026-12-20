# Verity — independent second opinion, 2026-12-19

**For the owner and the lead. W4 review of the distributor brief, the text engine brief and the consolidated plan.**

I read the documents and checked the relevant code at `d646124d81fcbeb316d0c12f055908e600567546`. I did not consult the earlier reviews, other Verity conversations or the old repositories. I changed nothing, built nothing and ran no tests.

All the recommendations below are advice. None is a ruling.

## My judgement

The main division of work is sound. I would keep the distributor in Placement, the paragraph question with its list of widths, and the breaker working in whole numbers independently of fonts.

**I would return both briefs for another draft before ruling on them.** The largest problems are in what the search is allowed to forget, what counts as a legal break, what an old layout may safely reuse, and what a saved fingerprint can establish.

These are repairable without abandoning the design. Several would be expensive to discover after the public interfaces and the first rules number had been fixed.

I use **D** for the distributor brief, **T** for the text engine brief, **DP** and **TP** for their earlier plans, and **M** for the consolidated plan's merged decisions. Code references below are relative to the repository.

---

# Findings, in order of harm if built as written

## 1. The search can throw away the only answer that fits

**T §4, decisions 5, 29, 41 and 44. TP §4.3. M8–10, B2.**

The brief's three things identifying a candidate are insufficient. The earlier plan remembers one more essential thing, the number of consecutive hyphenated lines, but still leaves several decisions to the builder.

Consider three words of widths 6, 3 and 10, spaces of width 1, and successive line widths of 10, 6 and 10. Use ragged text, no shrinking and no emergency cuts.

- Putting the first two words together fills the first line perfectly. The remaining word cannot fit the second line.
- Putting 6 on the first line and 3 on the second leaves the third line for 10.

Both ways reach the same point in the text. Keeping just the cheaper one loses the only ordinary solution.

The same fault returns with hyphens even when line numbers are kept. Suppose two ways reach a hyphen at the same place, on the same line, in the same class. The cheaper has already ended two lines running in hyphens, the other only one. The limit is two. If the next line must end in a hyphen, only the dearer candidate survives.

The paper's discussion at lines 2185–2204 of `1981 Knuth.txt` supports keeping unlike line numbers apart. It does not establish that Verity's additional rules can be ignored.

**Recommendation — replace the candidate rule with the following.**

> Keep the cheapest way of reaching each break, separately for every difference that can change the legality or cost of what follows.
>
> These differences include the next place in the list of widths, the previous occupied line's class, the consecutive hyphen count, anything carried onto the next line by the break, and any outstanding requirement about the number of lines. Before the first line there is no previous class.
>
> Two candidates may be combined only when every continuation available to one is available to the other at the same additional cost.

There are three further details to specify.

- A hyphen limit of zero means unlimited. The search must still remember whether the previous line ended in a hyphen when there is a charge for successive hyphens.
- The break's identity must distinguish two choices at the same text position that add or carry different material.
- The actual line count and route taken must remain available for ties, returning the answer and stopping at the end of the room.

### When line numbers may be combined

The rule applies once **all remaining widths are the same**, and once no remaining rule distinguishes the line numbers.

For `100, 100, 40, 100, 100, ...`, the first two widths being equal establishes nothing. The third line still matters.

For the request for one line more or fewer, keep the counts apart throughout. First establish the ordinary best count, then seek the requested count. Say what happens if it cannot be obtained.

### Ties need a complete rule

“Longer first differing line” could mean more text, greater natural width or greater width after setting. Justified lines can all have the same finished width.

**Recommendation — M8 and M58.** Prefer lower total cost, then fewer occupied lines, then the later end in the original text at the first differing break, then the earlier occupied place at the first differing place, then a fixed order of break kinds. Use the same comparison when discarding an equal-cost candidate during the search.

This belongs in the brief before the twin builds.

---

## 2. The rules about glue permit breaks the author forbade

**T §§3–4, decisions 1 and 13. TP §§1.2–1.3. M5 and M14.**

The brief permits a break at glue immediately following a box. The plan uses ordinary glue between letters and for a space at which breaking is forbidden.

That gives the breaker permission to break inside ordinary words and at nonbreaking spaces, without a hyphen or an emergency.

There is a second contradiction. TP §1.2 limits glue's shrink to its usual width. Section 1.3 gives letter glue a usual width of zero and allows it to shrink. Under its own definition that glue cannot shrink at all.

The paper's original convention depends on how its items are constructed, including the arrangement of prohibiting penalties. See `1981 Knuth.txt`, lines 331–349. The Verity pieces have different arrangements.

**Recommendation.**

> A line may end only at an explicitly supplied break point. Glue alone never grants permission to break.

Keep the four kinds of piece. Give adjustable letter spacing its own bounded adjustment, or attach that adjustment to the neighbouring advances. Do not disguise it as zero-width ordinary glue.

Also specify the treatment of consecutive spaces, spaces on both sides of a taken break, empty paragraphs, forced breaks, the source positions of discarded spaces and the caret positions that remain available to the author.

This needs settling before B1b.

---

## 3. An early stopping rule in the search is unsafe

**TP §§1.2, 2.1 and 4.3. B2.**

The plan suggests trying ends from a given start until a line becomes too long to shrink. That is safe only if every later possible end must be at least as wide at its narrowest.

Verity does not yet require that.

Take a line of width 10.

- The first piece is 9 wide.
- A possible hyphen adds 2 if taken. The line would be 11 wide, so it fails.
- Leave the hyphen untaken and include the next piece, width 1. The line is exactly 10.

Stopping at the failed hyphen misses a perfect line.

Knuth and Plass expressly require a restriction on minimum widths before using this saving. See `1981 Knuth.txt`, lines 2075–2088 and 2303–2309.

Hanging punctuation, discretionary replacements and tabs need particular care here.

**Recommendation.** Stop trying later ends only when a proved lower bound on every later end exceeds the available width. Exclude material that appears only at the particular break being tried. Until that proof exists, continue searching.

Add the example above as a compulsory case.

---

## 4. The largest search is substantially bigger than the plan says

**T36. TP §§4.3 and 4.5. M10, B2.**

The figure of 90,000 lines judged assumes that every start has about twelve ends worth trying. Twelve is an estimate for body text. It is not a bound.

Here is a bound for the proposed search without empty places.

Let:

- \(n\) be the number of possible ends, including the paragraph end.
- \(P\) be the number of distinguishable stages in the width list, including the final repeating stage.

After reaching the \(i\)th break, there can be up to \(\min(i,P)\) different line counts worth keeping. There are up to \(n-i\) later ends to try.

The number of different start, end and width-stage combinations is therefore at most

\[
n+\sum_{i=1}^{n-1}\min(i,P)(n-i).
\]

When every line can have a different width, this becomes

\[
n+\frac{n^3-n}{6}.
\]

For the plan's paragraph of 300 break points:

| Widths | Upper bound on line judgements |
|---|---:|
| One width throughout | 45,150 |
| Up to 25 distinguishable stages | 1,034,150 |
| Different widths throughout | 4,500,250 |

These are bounds, not predictions of ordinary use. They do show why the claim that the new shaped search is cheaper even at its worst should be withdrawn.

There is more work after judging a line. Four classes and a hyphen limit of nine give as many as 40 previous class and hyphen-count combinations. The arithmetic of the line may be shared, but those candidates still have to be considered. Keeping the candidates also costs memory.

A paragraph with a million pieces and one legal break defeats the claim in TP §4.5 that the number of pieces is bounded by the number of lines judged.

Tabs can defeat quick subtraction of running totals. Comparing long tied paths can itself become expensive.

**Recommendation.**

1. Publish separate limits on pieces, stored candidates and search work.
2. Define precisely what counts as work, including rejected trials, additional passes, candidate comparisons and any scanning needed for tabs.
3. Fix the order of the search and the point at which the limit stops it.
4. Give equivalent repeating width lists the same treatment before counting work. Adding another copy of the repeating width must not cause an otherwise identical question to fall back.
5. Measure the 300-break example, a deliberately broad search, a long unbreakable word, tabs and a paragraph with many tied answers.

Two million is a reasonable number to investigate. It has no supporting timing yet.

---

## 5. Kept lines can be wrong even when the full check passes

**D10 and D14. T27. DP §§4.1–4.2. M1 and M21. Steps C1, C3 and J4.**

This is the largest risk in the existing integration.

Today's code has several ways of keeping old work.

| Code | What it keeps or checks |
|---|---|
| `crates/text-seam/src/cache.rs` 69–80 | Returns a complete old answer immediately when the existing tests for sameness pass |
| `cache.rs` 90–102 | Keeps natural and corrected layouts, and chooses the narrower or full check |
| `cursor/composition.rs` 39–112 | Keeps a prefix, resumes from it and can rejoin the old answer |
| `cursor/composition.rs` 118–155 | Keeps rows before the first changed room |
| `cursor.rs` 304–332, 358–385 | Rejoins or reuses work during continuation and resizing |
| `cursor/rules.rs` 54–163, 190–287 | Moves text for keep rules and balances the result |

The full check replays the places and validates the answer's structure. It does not ask whether the paragraph engine would now choose better breaks. See `cursor/composition.rs` 162–257 and `cursor.rs` 148–198.

A perfectly legal, inferior old line can pass it.

For a small case, take words 6, 3, 3, spaces 1, ragged give equal to the width and the plan's lone-word charge.

- With widths 10 and 7, the best answer starts `6 | 3 3`.
- With widths 10 and 3, it starts `6 3 | 3`.

The first frame did not change. Reuse based on the first frame can return an old first line that still fits and passes the full check.

There is a further case. A frame need not have held an old line to matter. Appending a new frame to a held paragraph changes what the search knows about its future. The existing resize code can keep everything up to the old remainder. The last paragraph must be reconsidered from its beginning.

### The four proposed things that identify a kept answer

Pieces, widths, breaking style and rules number are enough **only if they contain the entire resolved question**. The plans explicitly leave several things outside those four.

These can also change an answer:

- The search chosen by the author.
- Alignment and justification.
- The tab stops and their origin.
- The starting position, first-line status and preceding hyphen or class history.
- The actual end of the available places and whether the last width repeats.
- An outstanding line-count request, search limit or tolerance pass.
- The language, hyphenation data and discretionary break material, unless already completely expressed in the pieces.
- Font, font version, size, tracking, shaping features, character grouping, inline widths and the mapping back to the author's text, wherever these affect the pieces or drawing.

A landed result has further dependencies. These include frame identity and order, position, paragraph spacing, leading, gap overrides, direction, keep rules, forced starts, obstacles, clearance and the other frame settings.

**Recommendation.** Keep three separate kinds of answer.

1. The measured pieces and their relationship to the author's text.
2. The breaker's answer to an entire resolved paragraph question.
3. The distributor's landing of that answer in actual frames.

Reuse each only when its own inputs agree. On a changed paragraph or changed future widths, reconsider the whole affected paragraph, and any earlier heading or keep chain that can move with it.

C1 should include the immediate return at `cache.rs` 75–80 if its promise really is “the full check always”. Its present five-line change misses that path.

**The decisive proof** is to compare the complete answer obtained with kept work against a fresh answer with everything discarded. Do this after edits, two separate frame resizes, adding and removing frames, moving a picture, changing tabs and changing a keep rule. Compare the methods, findings and actual positions as well as the breaks.

---

## 6. The proposed save note can interfere with the next save

**T §8, decisions 33–34. TP §§6.1, 6.5 and 6.7. M39 and S1.**

The earlier plan checked whether an older reader could get past an unknown part. It did not follow the opened file through the next ordinary edit and save.

That distinction matters.

### Native Record save

`crates/record/src/inspect/parts.rs` 59–75 treats an unknown kind as opaque. That much is correct.

But `record/src/append.rs` 52–62 requires the verified and captured lengths of an ordinary starting file to equal the expected starting length. A trailing note adds bytes.

`record/src/journal.rs` 174–182 also requires the end of the ordinary journal interval to equal both file lengths. `inspect/state.rs` 84–87 maintains that interval only across contiguous changes.

`append/grouped.rs` 73–91 then shows how an ordinary edit can lose the normal append path and require a starting file.

**Recommendation.** Make the optional part an expressly supported boundary in inspection, interval accounting and appending. Prove all of these sequences before choosing its position.

- Save, open, edit, save, open.
- Two saves with different notes.
- A change appended by a program that ignores the note.
- A partial note, a damaged note and an older valid note.
- A clean copy followed by another edit.

Opening once is inadequate evidence.

### Windows journal

The brief says that the note belongs to no chain of seals. The host's attachment is inside a sealed block.

`record/src/publication_session/delta.rs` 46–76 puts the attachments into the block before computing its fingerprint. `publication_session.rs` 62–82 verifies that block.

A note inside the block cannot straightforwardly contain the final seal of the very block containing it. The seal depends on the note itself.

Also, an omitted attachment is not necessarily deleted. The delta writer removes omitted attachments on replacement, at lines 52–56. An old proof can otherwise survive a save on which a docket is unsettled.

**Recommendation.** Bind the note to an independently defined fingerprint of the authored state used for the layout, excluding the note itself. Include relevant artwork and frame settings. Explicitly replace or remove old proofs. Say that the host's attachment is sealed with its block, but does not participate in Undo or determine the document.

The normal reader rejects an incomplete block. Recovery is a separate operation with its own requirements, at `publication_session/recovery.rs` 27–49 and `desktop/src/book/recovery.rs` 15–30. The plan should test the actual recovery path.

---

## 7. The account of older readers is partly wrong

**T §8. TP §§6.1–6.2. M37–43. S1–S3.**

I checked the three readers. They do not all have the simple behaviour described in the brief.

| New saved thing | What today's code establishes |
|---|---|
| Existing composition values 0, 1, 2 and alignment −1 through 3 | Accepted. `crates/document/src/publication.rs` 134–137 |
| A tenth paragraph setting | Rejected by the exact count. `crates/record/src/publication.rs` 16–26 |
| An extra paragraph link | The existing paragraph reader accepts only its stated tail arrangements. `publication.rs` 168–190 |
| A fourteenth base format | Rejected. `project/values.rs` 43–77 |
| A new kind of style row | Unknown row kind fails decoding. `project/kind.rs` 102–106 and `project.rs` 263–284 |
| A fifth project value for the rules number | Existing project has exactly four. `project/kind.rs` 60–66 and `project.rs` 171–179 |
| A new spill word | Existing parser must recognise it. `project/values.rs` 111–120 |
| An authored soft hyphen | Text can be stored. Both current engines refuse to set it. `desktop/src/font/composition.rs` 179–193 and `crates/stand-in/src/lib.rs` 63–69 |
| An unknown native part | Skipped during ordinary inspection, subject to the append problem above |
| A host attachment named `optional/` followed by a nonempty name | Accepted. `crates/door/src/extensions.rs` 9–38 |
| A `VPUB` section numbered 128–255 | Skipped. `crates/record/src/publication.rs` 277–305 |
| A newer native layout or recognised newer record form | Explicit version refusals exist. `record/src/inspect/versions.rs` 53–61 and 85–97 |

Four corrections follow.

**First**, `VPUB` is not test-only. The Windows host reads it at `desktop/src/book/opening.rs` 70–89 and `book/native.rs` 88–95. Its reader requires major version 1 and ignores the minor byte. A minor version increase alone will not require refusal.

**Second**, failure to understand an authored row does not always mean a clean refusal of the whole native file. Record can recover an earlier readable state when later material cannot be applied. See `record/src/inspect.rs` 86–106, 176–206 and `inspect/recovery.rs` 119–164. The ordinary host journal reader, by comparison, can give a generic invalid-file result.

**Third**, the host extracts and preserves optional attachments. See `desktop/src/book/opening.rs` 75, 199–201 and `book/saving.rs` 49–56, 118–121. A program able to preserve the old proof while changing the document can leave it stale.

**Fourth**, pictures currently live in the host's artwork structure. `desktop/src/book.rs` 70–105 shows the picture object, rectangle, extensions and page angles. S3 cannot assume that adding an object field to Document and Record automatically makes the existing host refuse an unfamiliar picture setting.

**Recommendation.** Separate three cases in the compatibility ruling.

- An unknown authored file format requires explicit version or required-feature handling.
- A recognised format with a newer rules number can open for clearly labelled reading.
- An unknown optional result note may be ignored, with no claim of verified fidelity.

Test each supported form against an actual older reader. Do not promise a particular refusal name until that reader has been shown to produce it.

### A missing note must never change the authored rules number

TP §6.7 combines “there is no note” with “there is no rules number”, then chooses the newest rules.

That breaks the purpose of M37 and the ruled guide G4. A lost derived note cannot overrule an authored project setting.

**Recommendation.** Honour a present rules number even when every proof is missing. Report that the previous result cannot be checked. Use the legacy-document policy only when the authored rules number itself is absent.

---

## 8. The proposed fingerprint cannot prove that nothing moved

**T19–21 and §8. TP §§6.3–6.6. M39, M40, M44. S1 and S4.**

The seven line facts make a useful check of line breaking. They fall short of the promise about movement.

Consider two letters with advances 5 and 7. A newer shaper gives them advances 6 and 6.

The line is still 12 wide. The text range, frame, baseline, starting position, line ending and total adjustment to spaces are unchanged. The second letter has moved one unit.

The same font file can produce this difference under a changed shaping library.

Other missed changes include:

- Different distribution of the same total adjustment over three spaces.
- A changed accent position or letter offset.
- A changed ligature or substituted glyph with the same advance.
- A widened letter drawn differently at unchanged line ends.
- A frame moving on its page while its line coordinates relative to the frame remain unchanged.
- An inline object moving, or a different part of the text being held over.

The plan itself acknowledges one of these and dismisses it on the assumption that a font fingerprint will catch it. That assumption fails when the font is identical and the shaping code changes.

There is a present implementation reason to be careful. `desktop/src/font.rs` 212–221 measures the line again for drawing. `font/raster.rs` 87–105 and 119–138 show the glyph identities, offsets and pairing with the returned line stops.

**Recommendation.** Either narrow the promise to “the recorded line facts agree”, or fingerprint the finished positions that are actually drawn.

I favour the second. Include stable page, story and frame identities, final page coordinates, glyph identities and font faces, source ranges, offsets, advances, scales, discretionary material, inline objects and the end of the placed text. Include the relevant drawing direction and transforms.

This can be done while visiting the finished layout. It does not require saving the glyphs.

Move the work needed to obtain those facts forward from S4 to before S1.

A stale, absent or unsettled proof means **unverified**. An unavailable font or changed shaping program should be reported even when individual line ends agree. Guide R9 requires unresolved fidelity issues to be surfaced on opening following recovery.

### Keeping twenty rules numbers

The plan's arithmetic is reasonable for the breaker alone. Twenty copies of 1,400 lines give about 28,000 lines. Five or six copies give 7,000–8,400.

The cost estimate omits the distributor, the measurer's own decisions, the old data tables, the interfaces to old code, old assessment limits, compiler changes and the cases needed to keep those combinations working.

It also says a sealed copy uses Numbers alone. That can be true of the breaker. It cannot describe the entire distributor and measurer.

**Recommendation.** Keep a versioned description of the whole set of rules, with references to separately retained methods and tables. Share unchanged methods between numbers. Keep permanent worked cases and saved-document cases for each number. Establish a controlled way to repair old implementations without changing their promised answers.

Record the shaping version actually used on reopening separately from the version originally associated with the document. Otherwise an old rules number will claim that an unavailable shaping version was used.

I would accept the lesser promise for outside shaping code once the stronger movement check exists. Twenty versions are workable in principle. The claim that they require almost no care is unsupported.

---

## 9. Leading alone leaves a real hole in the page

**D2, D9, D22–24 and §§4–6. M22, M23 and M51. C6 and C7.**

I would retain a fixed distance between ordinary baselines. The present proposal confuses that distance with the full region occupied by the printed letters.

Take leading 20, an ordinary rise of 17 and a fall of 5. Baselines at 20 and 40 give the first line ink down to 25 and the next line ink starting at 23. The two overlap by 2.

Or let a line of size 20 have its height set to 200 percent. The existing guide-height calculation gives 32 instead of 16. Today's placement adds 16 to the advance. Removing that adjustment while enlarging the letters can bring the second line up into the first.

The opposite problem appears beside a picture. A line with baseline 20 has a descender reaching 24. A picture starts at 22. Even with clearance 2, its grown top is 20. The proposed band `[0,20)` passes. The descender enters the picture by 2.

An underline is an existing example. `desktop/src/font/raster.rs` 130–132 draws it below the baseline.

Decisions 22–24 do not cure all of this.

- **22** can reserve whole lines for a heading of known height. It does not say what happens when a tall item is discovered only after the break has been chosen. The ruled seam treatment of an inline object supplies its width alone, as the seam sheet's row 4c records.
- **23** concerns stranded lines. It does not prevent collisions.
- **24** reports an oversized mark. Ordinary descenders, underlines and enlarged words still need a rule.

### Refusing a pair of settings is insufficient

The existing size-19 example checks out.

`crates/document/src/story.rs` 164–176 gives heights 4 and 15 at 25 and 100 percent. The current advance becomes \(8+4-15=-3\), then `text-seam/src/cursor.rs` 47–56 forces it to 1. The two settings are validated separately in `document/src/publication.rs` 127–132.

Under the new proposal that same advance becomes 8. The old calculation is no longer a sound reason to refuse the pair. Whether the actual ink overlaps can also depend on the font and adjacent line.

**Recommendation.**

> Keep the baseline pitch fixed. Give the ordinary line a stated region above and below its baseline for checking the frame and obstacles. Reserve known taller material in whole pitches before asking the breaker. Report any actual ink outside the allowed region, including ordinary letters and decorations.

The owner should rule separately on permitted ink outside the outer frame and permitted ink over a picture. I would allow the first as a setting and require a warning or prevention for the second.

Document should refuse intrinsically impossible settings. Placement should report collisions that can only be known from the finished text.

### A set gap introduces another dependency

A gap is attached to a byte. Whether that byte starts a line depends on earlier breaks. Changing the gap then changes the widths farther down.

Restarting from that line freezes an earlier choice made against the wrong later widths. It may be a perfectly acceptable authoring rule, but it gives up the claim that the final entire paragraph was chosen at lowest cost.

**Recommendation.** Define an effective gap as a boundary at which preceding choices become fixed, or reconsider the paragraph under the ruled round of passes. Report settings stranded in the middle of a line after any reflow, including ordinary typing and resizing.

---

## 10. The five-pass ruling cannot safely be left until after this plan

**D15. M20. Consolidated §§4 and 6. C3 and S1.**

The plan recognises the old eight-pass implementation and leaves its correction until later. Yet C3 and S1 rely on knowing whether layout settled.

`crates/studio/src/pagination/settle.rs` 199–227 measures before detecting a repeated state. It returns errors for a cycle and exhaustion.

`desktop/src/book/native/combined/settlement.rs` 15, 31 and 69–78 supplies eight passes. Lines 157–179 also show that some single-frame stories are skipped in that measurement.

The placement sheet's rows 5d and 5e are both material. Changing eight to five would fix only part of the fault.

**Recommendation.** Put the existing round under the ruling before relying on settled status for the new distributor or proof.

Each pass must produce a complete usable answer. Test whether it has settled first, including pass five. If it has not, check whether the next whole question has already been asked before asking it. Otherwise stop after five. Return the last complete answer with its unsettled finding.

Specify how keep retries, changed shown words and other causes of repetition participate. Several independent rounds of five can quietly become far more than five passes.

---

# The search and its arithmetic

## 11. Stopping at the room and leaving a place empty need different guarantees

**D13. T8, T9 and T30. TP §§2.6 F and 4.3. M17 and M50.**

### Setting part of a paragraph

Planning the complete paragraph with a repeating last width and returning its prefix is mathematically well defined. It finds the prefix of the best *imagined complete paragraph*. It need not find the answer that places the most text in the available room.

Take one available line of width 10, three words of widths 6, 3, 3, spaces of 1, ragged give equal to the width, and the plan's ordinary charges.

| Imagined complete paragraph | Cost | Words placed in the real room |
|---|---:|---:|
| `6` then `3 3` | \(16.4^2+100=368.96\) | 1 |
| `6 3` then `3` | \(100+100+2,500=2,700\) | 2 |

The proposed search returns one word when two fit.

That is defensible if stability when another identical frame arrives is the aim. It conflicts with the unqualified instruction to set as much text as the room allows.

**Recommendation.** Keep the repeating-width policy and state its purpose and cost explicitly. The last visible line remains an ordinary paragraph line. Give it no free-last-line treatment unless the paragraph really ends there.

Specify the zero-width-list case, and return enough information to resume after the last real place. Do not repeat a first-line indent accidentally when inventing later widths.

### Leaving a place empty

This does **not** inherently break the search.

Consider widths 4 and 10, and one indivisible word of width 8. The first place cannot contain the word. Paying to pass it gives a valid answer.

A search that keeps only the cheapest candidate at the current text position can discard the paid candidate because no text has advanced.

**Recommendation.** Treat skipping as a separate choice that advances the physical place, consumes no text and adds its charge. Preserve the previous occupied line's class and hyphen history. Record which places were skipped.

Permit skipping only in the expressly stated circumstances. TP's suggestion that the next opening must be wider is a reasonable first restriction. Forbid endless skips in the repeating tail and skips after the paragraph ends.

The search remains capable of finding the best answer because every choice advances either the text or the place. The work calculation must then include the additional reachable places and skip choices.

**Example F does not prove its conclusion.** A 22-wide word in a 30-wide place leaves 8 with no stretch. The local comparison with a charge of 10,000 is persuasive. Without the rest of the paragraph and its following widths, the cheapest complete answer is unknown.

### The remaining qualification

Trying without hyphens first and accepting any satisfactory answer can miss a cheaper answer using hyphens. The paper itself explains this limitation of successive tolerances at lines 2310–2333.

**Recommendation.** Promise the best answer within the successful search, its allowed breaks, its supplied widths and its applicable rules. Make no claim of absolute optimality across the deliberately preferred first try, fallback, gap restarts and keep retries.

---

## 12. The exact cube is preferable, with explicit limits

**T3, T41 and T42. TP §§2.1–2.6. M2, M3 and M7.**

I worked the examples by hand using both choices.

For exact badness I used

\[
B=\min\left(10000,\ \operatorname{nearest}_{0.01}
\left(100\frac{|s|^3}{g^3}\right)\right).
\]

Here \(s\) is the shortfall and \(g\) is the relevant give.

For the small numbers in the examples, TeX uses

\[
r=\left\lfloor\frac{297|s|}{g}\right\rfloor,\qquad
B=\left\lfloor\frac{r^3+131072}{262144}\right\rfloor
\]

and gives 10,000 when \(r>1290\). Its large-number cases have additional guards. I checked these against [TeX's original source, `badness` and `try_break`](https://raw.githubusercontent.com/TeX-Live/texlive-source/trunk/texk/web2c/tex.web).

The following comparisons retain Verity's stated feasibility rules, ordinary line charge of 10, neighbouring-line charge of 3,000 and lone-word charge of 2,500. I used no imaginary previous class on line one.

### Individual line judgements

| Example and strain | Exact badness | TeX \(r\) | TeX badness | Exact line cost | TeX line cost |
|---|---:|---:|---:|---:|---:|
| A, \(1/2\) | 12.50 | 148 | 12 | 506.25 | 484 |
| B, \(-9/20\) | 9.11 | 133 | 9 | 365.1921 | 361 |
| C and D, \(13/6\) | 1,017.13 | 643 | 1,014 | 1,054,996.0369 | 1,048,576 |
| C, \(7/3\) | 1,270.37 | 693 | 1,270 | 1,639,347.3369 | 1,638,400 |
| C and D, \(-5/6\) | 57.87 | 247 | 57 | 4,606.3369 | 4,489 |
| D, \(19/3\) | 10,000 | 1,881 | 10,000 | 100,200,100 | 100,000,000 |
| D, \(-3/4\) | 42.19 | 222 | 42 | 2,723.7961 | 2,704 |
| E, \(3\) | 2,700 | 891 | 2,698 | 7,344,100 | 7,333,264 |
| E, \(3/8\) | 5.27 | 111 | 5 | 233.1729 | 225 |

B's second case, \(-21/20\), is impossible under M7 with either judgement.

TeX also caps the square when the line charge plus badness reaches 10,000. The exact plan caps badness and then squares the sum. That explains the difference of 200,100 in the capped line.

### Complete paragraph costs

| Example | Exact form | TeX form |
|---|---:|---:|
| C, first fit | 2,697,443.3738 | 2,690,076 |
| C, whole paragraph | 11,812.6738 | 11,578 |
| D, first fit | 101,258,196.0369 | 101,051,676 |
| D, whole paragraph | 9,930.1330 | 9,793 |
| D, stated next-best arrangement | 1,058,602.2869 | 1,052,160 |

For D's first-fit answer, using TeX's badness but retaining Verity's larger square instead gives **101,251,776**.

The supplied exact arithmetic in A–E agrees with my working. The two methods prefer the same illustrated whole-paragraph arrangements in C and D. Those examples do not establish that the methods always agree.

The heading example in TP §4.4 shows a real difference. Shortfalls of 9 and 18 against 134 give exact badnesses of 0.03 and 0.24. TeX gives zero for both. The exact form distinguishes the more even heading, while the coarser form can leave it to the tie rule.

### The class edges differ too

TeX's 12 and 99 are approximations to the paper's edges. They are not identical.

At a strain of exactly 1, the exact rule calls the line loose. TeX computes badness 100 and calls it very loose. A strain just over one half can still receive badness 12 in TeX.

These class changes can add 3,000 on a neighbouring line. That can matter much more than the small difference in badness.

**Recommendation.** Choose the exact cube, exact class edges and exact feasibility test together. Keep the break's published charge outside the square and add it once. Describe that as Verity's chosen scale of charges. TeX squares positive break penalties, so a TeX penalty number cannot be copied directly into Verity.

### Does the exact cube fit Numbers?

**Yes for the stated bounded integer operands. No general proof has yet been supplied for everything that produces those operands.**

TP §4.5 does explicitly limit width, shortfall and give to \(2^{37}\) steps. With that restriction,

\[
|s|^3,\ g^3 \le 2^{111},
\]

and

\[
10000|s|^3 < 2^{125}.
\]

Signed 128-bit working values go up to \(2^{127}-1\). The products fit.

At the guide's scale, \(2^{37}\) units is approximately 954.44 metres. The plan's 950 metres is a fair approximation.

`crates/numbers/src/working.rs` 31–35 and 78–110 has the appropriate 128-bit working division and rounding. `rounding.rs` 118–146 and 173–209 can carry the exact loss. An ordinary stored `Ratio` cannot generally hold the cubed numerator and denominator, as N4 and `ratio.rs` establish.

Four qualifications are essential.

1. A limit on the **line width** alone is insufficient. The allowed stretch of several spaces and letters can exceed it.
2. A comparison using \(1,000,000g^3\) to apply the cap can overflow 128 bits. Divide safely before applying the cap or use an independently proved comparison.
3. Fractional style values can produce enormous intermediate products before reaching whole steps. State where the give becomes a whole number, with its named rounding, or prove the larger calculation.
4. Running widths for an entire paragraph, tab positions, carried material and products used in sharing out the adjustment also need limits and checked operations.

An overlong candidate must not make the whole paragraph fail when it can simply be ruled out safely.

### Is the running total guarded?

TP §2.3 promises checked addition. That is the right instruction. The proposed implementation does not exist, and the plan's numerical justification understates the maximum.

With TP §3.1's largest charges:

- The largest square is \(11,000^2=121,000,000\).
- Hyphen, successive hyphen and neighbour charges can add 3,000,000.
- A lone final word can add 10,000,000.

A conservative bound is **134,000,000 per occupied line**, plus 10,000,000 per paid empty place. This assumes the break charge is the hyphen charge where applicable and has no separate unlimited addition.

In ten-thousandths that is \(1.34\times10^{12}\) per occupied line. Ten thousand such lines fit signed 64-bit working. A separately published limit on accepted lines and paid skips is still needed if that is the proof being used.

**Recommendation.** Use checked 128-bit accumulation and give every charge an explicit bound. Never turn an overflow into a saturated score, because that invents ties. Keep the internal total separate from Numbers' published 18-digit Decimal limit.

I favour adding the operation to Numbers. I would call its rounding cause `line_badness`, since the rounding happens before the cost is squared. `line_cost` is acceptable if defined precisely.

The price of the exact choice is a larger integer division and a slightly more demanding range proof. The price of the TeX choice is additional scaled divisions, historical guard constants, coarser decisions and different class boundaries. I cannot say which is faster on the owner's machine.

---

## 13. Zero give, fallback and overrun are being treated as the same event

**T9, T30 and T41. TP §§2.1, 4.3 and 4.5. M8 and M10.**

The plan gives maximum badness to a positive shortfall with zero give. The brief requires feasibility to be decided from the strain itself. Division by zero supplies no strain to compare.

There are also perfectly ordinary lines that are too loose under a style but shorter than their allowed width. Reporting them as overruns is false.

**Recommendation.** Write the cases separately.

| Circumstance | Required result |
|---|---|
| Exact fit, including zero give | Strain zero |
| Excess larger than permitted shrink | Impossible in the ordinary search |
| Short free last line | No loose-line charge |
| Ragged line | Judge by the stated ragged rule |
| Justified short line with no give | Explicit one-word exception or explicitly infeasible |
| Search budget exhausted | Named fallback with a specified deterministic method |
| No legal complete path | Separately named fallback with stated emergency permissions |
| Actual ink or advance beyond the permitted width | Place and report the measured excess |
| Arithmetic outside the published range | Named refusal |

Keeping “one candidate alive” is incomplete. Which one, at what point, with which rules relaxed, and how does it finish?

I would use a fully specified first-fit restart for an exhausted whole-paragraph search, with a guaranteed advancing emergency cut where necessary. The consolidated plan deliberately replaced that earlier proposal, but it did not supply an equally precise replacement.

Reserve enough work for completing the fallback.

---

# Wrapping and grading

## 14. The wrapping examples work, subject to a missing ink rule

**D §5, decisions 4, 5 and 16–19. DP §1.4. M24. C5.**

I worked all eight steps.

| Step | Finding and recommendation |
|---|---|
| 1. Band | Correct for the proposed baseline grid. Separately define the actual region protected for ink above and below it. |
| 2. Free space | Requiring the opening to be free at every height is correct for an upright rectangular region. Apply it to the protected region. Include the existing conservative allowance for transformed geometry. |
| 3. Openings | Half-open intervals and touching edges are suitable. Require sorted, disjoint, maximal openings and inward rounding of usable space. |
| 4. Least width | One leading is a plausible initial setting. It is a design choice, with no evidence yet that it is suitable for headlines and narrow columns. Apply it to plain frames too. |
| 5. Widest opening | The brief's directional tie rule is sufficient once the openings are sorted and rounded. Use the paragraph's base direction. |
| 6. Indents | The brief refuses a narrow result and M24 skips it. Resolve the contradiction. I favour skipping a temporarily narrow band and reporting permanent impossibility. |
| 7. No opening | Moving one leading is sound. Apply paragraph spacing only once. Bound the search and return a useful reason if no line can ever fit. |
| 8. End | A baseline on the bottom fits under the stated geometric convention. Whether ink may extend below the frame is a separate ruling. |

The relevant code is `crates/shapes/src/strip.rs` 102–130 and 176–221, `obstacle.rs` 91–131 and 165–167, `crates/placement/src/lib.rs` 147–182, and `crates/text-seam/src/cursor.rs` 47–79, 214–251.

The existing stroke allowance is effectively clearance plus the upward-rounded half stroke plus a geometry guard. An odd stroke of 5 contributes 3, before clearance and guard.

### Reworked examples A–G

For height 100 and leading 20, the initial baselines are 20, 40, 60, 80 and 100.

| Example | Widths selected in successive bands | Total usable width |
|---|---|---:|
| A. Plain | 240, 240, 240, 240, 240 | 1,200 |
| B. Side picture | 240, 175, 175, 175, 240 | 1,005 |
| C. Off-centre picture | 240, 95, 95, 95, 240 | 765 |
| D. Full-width picture | 240, blocked, blocked, 240, 240 | 720 |
| E. Leaning sides | 216, 192, 168, 144, 120 | 840 |
| F. Centred picture | 240, 85, 85, 85, 240 | 735 |
| G. Height 15 | No line | 0 |

B starts at 65 in each narrowed band.

C selects `[0,95)` over `[165,240)`.

D gives baselines 20, 80 and 100. A one-unit retry would give 20, 70 and 90. The first baseline stays where it was.

E gives left edges 12, 24, 36, 48 and 60, with right edges 228, 216, 204, 192 and 180. The limiting position at the bottom of each band is correct even when the bottom itself is excluded.

F gives `[0,85)` and `[155,240)`. The left opening wins for left-to-right text and the right opening for right-to-left.

**All seven worked geometrical examples agree with the proposed rule.** They do not exercise descenders, strokes, fractional intersections, indents or a changed leading.

### The exact-half claim about a turned picture needs correction

`crates/shapes/src/transform.rs` 165–175 first tries nearest rounding. It uses the midpoint calculation rounded downward only after the nearest result is uncertain.

`interval.rs` 146–171 and 205–228 already has exact treatment for the relevant 30-degree values and 45-degree skews.

An exact half and an uncertain interval around a half are different cases. The suggested turned-picture example does not establish which branch is reached or that the chosen opening changes by one unit.

N3 also requires rounding the local distance before adding the origin. A local distance of 3.5 with origin −10 gives −6 under nearest rounding. Rounding the final −6.5 directly would give −7.

**Recommendation.** Retain the ruled N6 treatment. Test exact positive and negative halves, nonzero origins and genuinely uncertain enclosures separately. Name the inward, outward, half-stroke and curve roundings and preserve their losses as N3 requires. Withdraw any assertion that the particular turned-picture fault has already been demonstrated.

---

## 15. The proposed grade leaves out some of its own inputs

**D6 and D23. DP §§2.2–2.3. M25, M32 and M51. C7.**

The brief says a place depends on four things. The proposed presets then allow the least width, choice of opening and blocked step to change. These can change the places with the geometry, top, leading and direction all unchanged.

A plain frame is also described as needing only height divided by leading. That is true only for an eligible rectangle with enough width, beginning at the correct top, with applicable spacing already accounted for.

A frame can be shaped without having an obstacle.

**Recommendation.** Separate the unfiltered geometrical openings from the author's rules for using them. Keep the survey independently. Include all applied selection and stepping settings in the identity of a kept stretch.

Preserve the boundaries of blocked regions even when omitting them from the list passed to the breaker.

That last point matters for D23. Dropping a stretch of one available place is not equivalent to preventing one actual line above or below a picture. Two available places can contain a single line because the paragraph ends there. A lone available opening beside a picture may be perfectly satisfactory.

D's example D would lose the line at baseline 20 if the first isolated region were forbidden. That changes the example from three lines to two.

**Recommendation.** Make the no-single-line rule a distributor decision tested against actual landed text. Define precisely which side of which obstacle it applies to and whether a shortage of room may override it.

---

## 16. The estimate is useful, but the claimed bounds are false

**D7 and §7. DP §§3.2–3.4. M35. E1.**

I checked the worked walk.

- The first frame supplies 1,005. The remaining 995 require five widths of 240. Total 10.
- The reduced first frame supplies 805. The remaining 1,195 require six widths of 200. Total 11.

The sums are correct. The second frame contains five lines. The eleventh line would be in a third frame.

The first number is also not a mathematical least count. Three words of width 10 with two spaces of 1 have natural length 32. At width 10, three lines suffice because the two spaces at breaks disappear. Dividing natural length by width suggests four.

Shrinking can have the same effect. The proposed upper calculation can reach zero or a negative width when the widest unbreakable piece is at least as wide as an opening.

**Recommendation.** Call both calculations estimates. Give the estimate a defined response for narrow openings, tabs, compulsory breaks and unbreakable material. Never use either as permission to omit text or as proof that a page can be removed.

`crates/studio/src/pagination/allocation/linked.rs` 135–194 already checks progress during growth. Preserve that safeguard. Adding an estimated batch of pages is sensible, but there is no proof that a correction of one page will always suffice.

---

# The build and its proofs

## 17. The gate's closed list is real, and there are further dependency decisions

**Guide §9. M6, M12, M16, M30 and M54. B1b, J1, J3, H1 and E1.**

The consolidated plan is right about the Windows host.

`xtask/src/parts.rs` 196–207 contains a closed list. Neither the present text engine nor a replacement breaker is on it. Lines 236–250 permit the stand-in in eligible tests. They do not permit an arbitrary new breaker.

The ruled Windows-host paragraph in guide §9 agrees.

| Proposed use | Finding |
|---|---|
| Breaker uses Numbers alone | Sound. Narrow the existing engine row when renaming it. |
| Placement uses the seam, Shape work, Document and Numbers | Already allowed. |
| Placement invokes a breaker directly | Forbidden. Keep the engine question in the seam. |
| The host uses the breaker | Requires M12 and matching changes to the guide and gate. |
| The stand-in uses the breaker | Requires a change to its permitted list. State the guide change expressly in J3. |
| The door uses the breaker as an alternative to M12 | Also forbidden today. The door excludes both engines at `parts.rs` 103–106. |
| The seam uses breaker-specific types | Forbidden. Give the seam its own plain question and answer. |
| Document stores a breaker crate's style type | Forbidden. Document may use Numbers. It must own its saved representation. |
| Studio asks Placement or the seam directly | Forbidden. Retain the host-supplied measurement operation. |
| The door creates a proof from answers supplied to it | Allowed, provided it need not invoke or import the breaker directly. |
| The measurer moves into the core | A later dependency and outside-code ruling under H14. |

H1 needs one further design decision. The host cannot directly import Shape work to construct arbitrary paths, fills and transform chains. Placement exposes an obstacle, but constructing it needs more than the obstacle's name. See `crates/placement/src/lib.rs` 9–28 and `crates/shapes/src/obstacle.rs` 76–81.

**Recommendation.** Supply a suitable owned obstacle description or constructor through Placement and the door. Keep the host's dependency list as small as the other decisions permit.

---

## 18. The proposed move cannot be three pure renames

**M57 and M59. C2a–C2c.**

The cache depends on private seam state and methods. `crates/text-seam/src/flow.rs` 20–25 gives `Flow` crate-private fields. `cursor/composition.rs` contains the operations used by the cache at lines 18, 39, 118, 168 and 261.

Moving the cache alone to another crate makes those private facilities unavailable.

The later move also affects public names. `crates/door/src/story.rs` 200–239 exposes the seam and uses its spacing and flow types. `text-seam/src/breaks.rs` 53–64 implements a method on `Question`. That implementation cannot simply move to a different crate while the type stays behind.

`spacing.rs` contains both paragraph-boundary calculations and an `Ink` type. They deserve separate placement decisions.

**Recommendation.** Split the move by working interfaces.

1. Isolate and test the portion that validates one engine answer.
2. Establish the landing types and operations that Placement will own.
3. Move a working landing path together with its consumers.
4. Move the cache when the operations it needs are reachable there.
5. Move dependent tests with each working change and remove the old paths.

There may be several small commits within these steps. Code Standard §10 asks for changes above about 400 changed lines to be split. C2b's 1,075 lines, B1b's estimated 650 and B2's estimated 800 cannot simply be assumed to satisfy it.

Also check the existing `Mutex` in `text-seam/src/cache.rs` 33 against Code Standard §4. The move does not supply the ruling required for interior mutability in the core.

---

## 19. Milestone 1 currently promises something its answer cannot carry

**M8, M13–15. B1b, J1, J2 and C4.**

The current one-line answer has stops, ending and overrun. It has no field for the chosen method or fallback reason. See `crates/text-seam/src/flow.rs` 83–90 and 126–141.

The host cannot deliver Milestone 1's promise that an author will be told when the search falls back without some addition to that path.

Further, `crates/placement/src/placed.rs` 40–42 and 285–287 refuses an overrun on both fresh and cached placements. C4 changes that, yet the consolidated plan puts C4 on no milestone's path.

The seam also refuses a multiple-group overrun at `cursor.rs` 179–188. The emergency rule must agree with this restriction or change it deliberately.

**Recommendation.** Bring forward the small part of C4 needed for actual overrun placement and method reporting. Fix the published names before the first answer that uses them.

### The five permitted differences in J1 are incomplete

The comparison should also expect and separately account for:

- Several spaces becoming one break opportunity.
- The changed tab calculation and permission to break before tabs.
- Rounding each space's give rather than taking a fraction of the total.
- The host's minimum stretch of one step.
- The host's zero letter pool when no ordinary space remains.
- Treatment of the first line's class.
- The order of tied answers.
- The treatment of trailing spaces and the width retained for the caret.

See `desktop/src/font/composition.rs` 5–8, 30–80 and 140–145, and `font/composition/breaks.rs` 67–105.

The existing search seeds the first previous class as normal. It can therefore charge 3,000 for an unusually loose first line. The worked examples omit that charge. I favour the examples. There is no preceding line.

**Recommendation.** Accept exact, testable differences before the comparison, including M14 and M15. Avoid a general category called “nearly tied”, which can excuse an actual error.

A test of 400 words should use an admitted paragraph, remain within the host's current 4,096-byte restriction unless that restriction is deliberately changed, and demonstrate that the whole-paragraph method actually completed. Counting the resulting lines proves very little.

---

## 20. Several proofs would pass with the wrong implementation

**Consolidated §4, especially B2, C3, J3, J4, C7 and S1.**

| Proposed proof | What could still be wrong | Recommendation |
|---|---|---|
| B2 gives a better answer than first fit | A defective search can beat first fit | Enumerate every legal arrangement for small cases independently and compare the winning cost and breaks |
| B2 repeats the question 1,000 times | A repeatable wrong answer passes | Include the missing-state, unsafe-pruning and tie cases above |
| C3 resizes a later frame | The temporary engine answering one line at a time can be insensitive to that later width | Use an independent test engine deliberately influenced by the later width |
| J4 beats first fit on D | The engine could still ignore the supplied future widths | Compare the same paragraph under constant widths and changed later widths, and require the expected earlier break to change |
| C7 compares a grade with nothing kept | Both paths may share the same faulty calculation | Compare against independently worked coordinates and openings |
| S1 saves and reopens with matching fingerprints | Both sides may omit the same moving thing | Change a glyph offset, frame origin and distribution of spaces independently |
| P1 gives three different sets of breaks | Arbitrary differences can pass | Check which field caused each difference, with expected breaks and costs |

J3 also needs a specific odd-size case. The stand-in at `crates/stand-in/src/lib.rs` 100–107 has its own half-em treatment. At size 11, separately rounding two halves can give 6 and 6, while cumulative placement gives 11 in total. The promise that every non-hyphen case stays unchanged needs qualifying if the new spacing calculation changes that result.

---

## 21. I would change the milestone order

**Consolidated §§4–5 and 9.**

### Milestone 1

The shortest logical route is B1a, B1b, B2, J1 and J2, with the reporting and overrun work just described included before the switch.

C1 is a worthwhile early safeguard. It is not a technical dependency of the independent breaker or shadow comparison. I would run it alongside them.

`measure()` serves E1 and later fitting work. It is unnecessary for Milestone 1. Defer it until its complete question, including tabs, is known.

The second breaker implementation need not finish before Milestone 1 under the proposed plan. Its public interface and independent test arrangements do need settling before the first implementation establishes the answer by accident.

### Milestone 2

Keep C3 and J4, with a width-aware test engine and the corrected reuse rule.

J5 currently retires `line` after J3 and J4. C3 says paragraphs with explicit line gaps still use `line` until C6. J5 therefore depends on C6 or on an equivalent working replacement.

I checked the uncertainty about different-width linked frames. `desktop/src/editor/resize.rs` 169–194 resizes a selected frame and sends a preview through the linked flow. `editor/publication.rs` 204–213 rebuilds frames from their individual rectangles. There is a credible existing route to demonstrate the milestone. I did not operate the window.

### Milestone 3

There are pictures in a usable host-side form. `desktop/src/book.rs` 70–105 stores picture data and rectangles, with angles on the page. The missing work is connecting them to the relevant frames, including their transforms, page identities, clipping, clearance and lifetime.

`desktop/src/book/native/linked.rs` is included under `#[cfg(test)]` at `book/native.rs` 66–67. Changing that file does not establish the production path.

The frame constructors also return plans with long-lived borrowed data. H1 needs to say who owns the obstacle lists after the host rebuilds the plan.

**Recommendation.** Trace the production creation, restoration, resize and reflow paths. Demonstrate moving, rotating, deleting and undoing the picture while text is already present. Check that neighbouring pages and unrelated frames have not changed.

The host's scale is a prerequisite for numerical picture clearance. I would investigate it earlier than H1, because it also affects the first comparison with the host and the credibility of the one-leading minimum.

### Saved-file steps

S1 needs the stronger finished-position information, corrected settlement and an agreed append protocol before it writes anything. S2's identical-bytes test must compare against an S1-format document without the optional style fields.

S3 needs the artwork storage decision described above.

S4 needs the old-rule test and the discretionary glyph information. That drawing information should already have been made available for S1.

---

# Other decisions for the owner

## 22. Letter adjustment has two different limits in the documents

**T7, T25 and T35. TP §§2.4, 2.6 E and 3.1. M14, M33 and L1.**

Example E's arithmetic is correct. The space receives 2.25 and the letters 15.75.

But 15.75 divided by the stated 170 of letter width is approximately **9.26 percent**. The proposed initial letter-expansion limit is two percent, or 3.4 against that total.

E proves proportional sharing for its deliberately generous inputs. It cannot establish that the proposed two-percent setting works.

There is also a distinction between a space's stated stretch, which the brief allows a line to exceed, and a letter expansion limit that is supposed to be a real stop.

**Recommendation.** State which limits are soft and which are hard. When a pool reaches a hard limit, redistribute the remainder among the pools still allowed to give. Judge the line by what can actually be drawn.

Include an E-sized example that binds at two percent and another with no remaining space to absorb the difference. Specify the named cumulative rounding used to keep the final position correct.

---

## 23. Presets can express a useful range of house styles, with limits

**T §§5 and 5a, decisions 46–50. TP §3.1. M31, M32, M42 and M47.**

A newspaper may require **no hyphen on the last line before a page turn**, while allowing hyphens elsewhere and beside a column break.

No field in the proposed table expresses that. The breaker receives widths without page-boundary information. Adding a field alone would not give it the information needed to obey the rule.

Other examples include protecting the last two words of a headline together, forbidding breaks between a person's initials and surname, and charging for several short neighbouring lines without making any individual one illegal.

There are also differences within the proposed tables. T §5 mentions a numbered order of spending give, expansion steps and permission to skip a place. Section 5a lacks some of these. TP §3.1's sixteen fields omit several more, including hanging and the two tolerances.

Field-by-field inheritance also needs a saved distinction between an explicit value and “take the project's value”. A link to an entirely filled second table does not supply that distinction.

`crates/document/src/validation.rs` 100–101 confirms the present restriction on named styles. That affects the later layers. It does not prevent defining project and paragraph inheritance properly now.

**Recommendation.**

> A preset can express any combination of the published rules and settings the program understands. Adding new values requires no programmer. A new kind of rule may require new information or a new method.

Make one authoritative field list with units, limits, defaults, inheritance, applicability to each search and the rules number that introduced each field.

A preset's name is useful for the author. The resolved values and recorded overrides must determine the result.

Show unavailable settings as unavailable on P1. The six proposed presets have not been tried on pages, so their starting values remain experiments.

---

## 24. The source accounts need several corrections

**T §§4 and 16. D §§4–5.**

I checked the relevant passages in the owner's supplied Knuth–Plass paper, Thành thesis and typesetting source collection, and checked the corresponding public TeX and Japanese-layout sources.

| Source | Finding and recommendation |
|---|---|
| Knuth and Plass, lines 428–430 | Undefined strain has infinite badness in the paper. Replace “no badness at all” with the paper's actual convention and state Verity's chosen exception separately. |
| Knuth and Plass, lines 494–504 | Positive and negative penalties have different formulae. The description of charges inside the square applies to the positive case. |
| Knuth and Plass, lines 2075–2088, 2303–2309 | The restriction needed for early abandonment of a start has been omitted. Reinstate it or omit that shortcut. |
| Knuth and Plass, lines 2310–2333 | The paper expressly qualifies optimality when using successive tolerances. Carry the qualification into the brief. |
| TeX, `badness` and `try_break` | Its class boundaries, penalty scale and emergency behaviour are more specific than the brief suggests. Keep Verity's independent choices explicit. [TeX source](https://raw.githubusercontent.com/TeX-Live/texlive-source/trunk/texk/web2c/tex.web) |
| Thành, lines 4194–4219 | Knuth's suggestion minimises the larger relative use of the two pools, including discrete expansion choices. Simple proportional sharing is the continuous special case. |
| Thành, lines 3993–4041 | The reported viewing exercise supports trying modest expansion. It does not establish two percent as a universal safe limit for arbitrary faces, sizes and readers. |
| Japanese layout, supplied collection line 20132 | The source gives examples of very narrow text areas and advises against a single main-text line in the block direction. It does not establish an unconditional rule deleting any isolated usable place beside a picture. [W3C JLREQ, figures 268–269](https://www.w3.org/TR/jlreq/) |

For the Thành distinction, take the source's pools of 200 and 500 and a required addition of 100. Continuous sharing gives the letters about 28.57. If letter expansion is allowed only at 0, 50, 100 and so on, the best permitted choice under the suggested maximum comparison is 0, with the space pool taking 100. A choice of 50 would already use a quarter of the letter pool.

The difference can change a break.

The Knuth–Plass account of keeping line counts separate, the reported book experiment and the description of trying without discretionary hyphens first are substantially sound.

I did not independently reproduce every claim about SILE, Adobe's products, the complete pdfTeX and microtype implementations, Liang's experiments or Cassowary. I cannot authenticate the claim that every original was read by the earlier authors. The supplied transcriptions also contain damaged mathematical signs. I would keep the source references and remove the blanket assurance where the precise passage has not been checked.

---

## 25. The guide needs a short, explicit reconciliation before construction

**Guide §§2, 4, 9, 10, 11, 18 and 19. Consolidated §§6 and 9.**

The distinction between ruled and proposed matters here.

### Existing rulings needing attention

- **N3.** Every conversion that loses a fraction needs its cause, direction and loss. This includes the host-to-piece conversion, letter and space allowances, tab calculations, placement, strokes and line judging. `desktop/src/font/raster.rs` 93–101 still performs integer divisions directly.
- **N4.** Do not promise that a cubed ratio can live in the published Ratio type.
- **N6.** Preserve the exact special-angle cases. Test them separately from uncertain geometry.
- **G4.** The authored rules number cannot be overridden by a missing derived proof.
- **R9 and R10.** Opening after recovery must surface unresolved fidelity issues. Refusals must be understandable and identify the cause.
- **Guide §9.** Change the ruled host dependency list together with its gate check.
- **Guide §10, step 3 and roster W1.** The native Record builds must write identical bytes and reopen each other's closed files in fresh processes. Agreement on one new function alone does not establish that.
- **Seam sheet row 23.** Equal shares and `line_place` have earlier ruling history. The move to proportional sharing needs an explicit reconciliation with that history.
- **Placement sheet 5d–5e.** The present pass loop remains inconsistent with the owner's fixed ground.

The repository has Record alpha branches named for the two model families. Their existence does not establish two complete, current, independent Record implementations. I would qualify TP §6.1's assertion that there is no second build until their actual standing is recorded.

The six-second Record-test rule is present in `.config/nextest.toml` 1–6. Nothing in S1 should assume an extension of it. The existing save cost remains recorded debt. Measure any additional cost separately.

### Proposed guide passages to revise

The Typst wording in S1–S3, S7, S10, the parts table, the definition of the text engine, and the associated build-order and open-ruling references need one consistent replacement. S7 is ruled in outline. The owner's retirement decision supplies the reason to update it.

Do not count the other proposed wording as an existing prohibition on the new design.

### Words

The word keeper's list in consolidated §9 is a good beginning. I would add the following distinctions.

| Word | Meanings to separate or define |
|---|---|
| Box | Outer rectangle, frame and indivisible line piece |
| Measure | Guide conversion ratio, natural text length and the operation that obtains it |
| Run | A range of formatted text, an engine line answer and a geometrical opening |
| Placer | The engine's final horizontal positioning and the distributor's landing of lines |
| Placement | The guide's appearance of a source and the act of landing text |
| Stretch | The give of glue and a succession of available line places |
| Mark | A rounding-loss mark, a format mark and a printed accent or annotation |
| Direction | Rounding direction and reading direction |
| Style | A named Document style, breaking settings and a copied preset |
| Step | A guide unit, a host subdivision, an expansion increment and a construction step |
| Note | An editor's annotation and the derived layout comparison information |
| Settled | A completed, stable answer as distinct from a usable answer returned at a stop |

Also define baseline, leading, rise, fall, ink, glyph, joined group, caret stop, shaping, tracking, indent, hanging, tolerance, class, candidate, last-resort break, shortfall, give, strain, badness, overrun, hold, grow, spill, clearance, survey, grade, working piece and rules number.

A6 and A7 deserve an explicit completion check. The author-facing briefs need a short ordinary editing session showing typing, resizing a frame, a provisional display, a changed answer, saving and reopening, including what the author sees when a fallback or warning occurs.

The broken table cells for T12 and T40 and the absent T38 are minor editorial matters. Preserve the existing decision identities and mark 38 unused.

---

# The fifteen decisions before Milestone 1

The following is my answer to each of the fifteen, including the later cost of accepting it.

| M | Advice | Cost or missing choice |
|---:|---|---|
| 1 | **Yes.** Run the full check. | Include complete cache hits. A full placement check cannot establish optimal breaking. Measure typing cost. |
| 2 | **Exact cube.** | Requires the bounded arithmetic and total guards above. Gains useful discrimination between nearly even lines. |
| 3 | **Yes to Numbers.** Prefer `line_badness`. | A published arithmetic operation must have a narrow, proved contract and independent cases. |
| 4 | **Yes.** Whole steps and exact ratios. | Define every conversion to those steps. Identical measured inputs are still needed for identical results. |
| 5 | **Yes to four pieces and a font-independent breaker, with corrections.** | Explicit break permission, letter adjustment, tabs and word information must be settled before the interface. |
| 6 | **Yes.** Breaker on Numbers alone, measurer in the host initially. | Moving the measurer later will need a separate dependency and outside-code decision. |
| 7 | **Yes.** Exact feasibility and an unsquared additive charge. | Define zero give, exceptional lines and the scale of penalties. Published TeX penalties will need translation. |
| 8 | **Partly.** Free last line and deterministic ties. | Replace “keep one alive” with a complete fallback rule. Specify the total order on tied answers. |
| 9 | **Yes.** Two searches and one initial ragged setting. | A balanced heading needs a last-line rule and its own settings. A different ragged charge alone does not guarantee evenness. |
| 10 | **Yes to deterministic work limits.** | Count all material search work and bound memory and preparation too. Two million remains provisional. |
| 11 | **Yes.** Independent breaker builds. | Genuine independence costs a second implementation and separate case writing. Agree the interface and arithmetic first. |
| 12 | **Yes.** Permit direct host use. | Change the guide and gate together. Going through the door would need a different permission of its own. |
| 13 | **Revise.** Pre-agree the differences before the shadow run. | The proposed five kinds miss real changes. Require explanations for each changed result and preserve the dated comparison. |
| 14 | **Revise.** Proportional adjustment is a reasonable starting method. | Zero-width ordinary glue cannot supply the promised shrink and can introduce illegal breaks. Specify hard limits now. |
| 15 | **Yes to a stated meaning for value 1, with an explicit compatibility choice.** | Existing headings may move. The missing alternative is a legacy mapping that preserves today's last-line treatment until the owner accepts migration. |

### Decisions that cannot sensibly be answered apart

- **M2, M3 and M7** determine one scoring calculation.
- **M5 and M14** determine whether the pieces can express the spacing the breaker is supposed to choose.
- **M8, M10 and M29** determine what happens at failure and how the author is told.
- **M13–15** determine what the shadow comparison is allowed to find.
- **M17, M18 and M21** determine the question and whether an answer can be reused.
- **M22–25, M28 and M51** determine the meaning of a usable line place.
- **M37–40, M44 and M46** determine what the reopening promise actually covers.

### Questions repeated or insufficiently separated

- M8 and M58 ask for the tie rule twice. The owner should rule the ordering. The lead may settle its wording.
- M6 and M12 both concern the breaker's position in the parts table. The second is a genuine additional permission, and the two should be put together.
- M40 and M46 distinguish retaining old behaviour from the date a sealed copy is made. Keep that distinction explicit.
- M14 and M33 sound like the same allocation decision. The genuine later decision is the separate capped letter pool and its drawing method.
- M26 says nothing derived is saved, while M39 saves a derived fingerprint. Amend M26 to exclude saved lines, grades and reusable layout answers while permitting comparison information.
- M16 records a decision already given. It is an instruction to the record keeper, rather than another question for the owner.

The sixty numbered entries are present. Their count should not be taken as sixty independent product choices.

---

# Decisions I agree with as they stand

These are the merged choices I would retain without reopening their basic product question. Where earlier findings concern their implementation, those corrections still apply.

- **M1** — Run the full check in every build.
- **M4** — Use whole steps and exact ratios.
- **M6** — Keep the breaker independent of fonts and initially keep measurement in the host.
- **M9** — Build first fit and whole paragraph first.
- **M11** — Build the breaker independently twice.
- **M12** — Permit the host to use the breaker directly, with the matching gate change.
- **M16** — Put the distributor in Placement.
- **M18** — Permit planning across frame boundaries.
- **M19** — Recognise the existing `line_place` cause explicitly.
- **M20** — Give keep rules to the distributor under the ruled round.
- **M25** — Grade frames ahead and retain unchanged geometrical work.
- **M27** — Connect pictures to real window frames as obstacles.
- **M28** — Investigate and rule the host's scale.
- **M29** — Fix published refusal names before using them.
- **M30** — Retain the stand-in as a test engine.
- **M31** — Provide a settings preview that saves nothing.
- **M34** — Support the three hanging choices.
- **M35** — Offer an explicitly approximate held-text estimate.
- **M36** — Have the owner judge starting settings on actual pages before rules 1.
- **M37** — Store one authored, undoable project rules number.
- **M41** — Require independent Record implementations of the saved-format change.
- **M43** — Store clearance with the relevant object once its representation is settled.
- **M44** — Return the information actually needed to draw the chosen glyphs.
- **M45** — Try automatic hyphenation on a separately controlled second search.
- **M47** — Defer further preset inheritance layers.
- **M48** — Defer spill.
- **M49** — Defer the additional fitting and column-filling choices.
- **M50** — Defer paid empty places until their usefulness has been demonstrated.
- **M52** — Begin with the stated Latin scope.
- **M53** — Give the seam its independent second implementation.
- **M54** — Defer moving outside shaping code into the core.
- **M55** — Treat shared preset files as a later published format.
- **M56** — Defer working pieces.
- **M59** — Let the lead decide internal names and locations within the ruled boundaries.
- **M60** — Let the lead arrange the cases and gate coverage, subject to independent case writing.

---

## What I could not establish

I did not build, execute or time anything. I therefore cannot certify gate passage, typing speed, the proposed work allowance, the real cost of twenty retained rules versions, the behaviour of a damaged future save, or the actual appearance of the six presets.

I could establish the arithmetic, several counterexamples, the present dependency restrictions, the relevant reader behaviour and the missing information in the proposed interfaces by reading alone.

**My recommendation to the owner is to retain the overall design and require the search contract, the cache contract, the ink rule and the save-and-reopen contract to be rewritten before construction.** Those four corrections will protect most of the value of the work already done.
