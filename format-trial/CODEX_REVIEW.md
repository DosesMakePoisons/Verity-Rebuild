# Hand-off: a second opinion on the consolidated format proposal

**For a ChatGPT reviewer, the strongest model available, at high effort. Written
2026-12-26 by a Claude session, on the owner's word: "write the hand-off for Codex to
review the proposal".**

## Stop first: who may do this review

Roster rule W4 says a brief gets a second opinion from the other model family before
the owner rules on it. Every part of this proposal, and every test of the work it
joins, was done by Claude models. So you must be a ChatGPT model, in a fresh
conversation.

**Stop, and tell the owner at once, if this conversation:**

- wrote or reviewed any of the Book and Magazine plans, the cleanup plans, or
  "Starting a project";
- has been shown a Claude session's summary of this proposal, beyond this file.

A reviewer who helped write one side cannot judge how fairly the two sides were
joined. The owner then starts a clean conversation.

## Who is asking, and why

John is rebuilding Verity, his desktop publishing program, in Rust, in the repository
`verity-rebuild`. His aim, in his words: Book and Magazine "are getting disassembled
for their parts and books and magazines etc are going to become customers of the
format layer of the program". And: "we don't just want to make a bunch of formats. we
need to make it flexible enough to do it any way needed."

Two bodies of work bear on that aim:

- **A.** Proposals of 25 and 26 December on how formats should be organised. One
  Claude session wrote them and tested them with copies of itself.
- **B.** The earlier plans: the Book and Magazine programme and its inventory, the
  cleanup, "Starting a project", the first-publication plans, the text plan, the
  breaker's layering, the alpha, the guide, the debt list and the word list.

A second Claude session joined A and B into one paper for John to rule from. **You are
reviewing that paper.** John will make thirteen decisions from it. He has not ruled on
any of it. Your job is to find what it gets wrong, what it leaves out, and where it is
unfair to A or to B, before he does.

He wants plain words and short sentences. He rules one decision at a time, each set
beside how other programs do it and what it touches.

## What you are given

**The paper under review**

`C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\format-script\format-trial\CONSOLIDATED_PROPOSAL.md`

It is on branch `format-script`, commit `63620a4`.

**A, in the same folder**

| File | What it is |
|---|---|
| `proposal/MEDIUMS_AND_FORMATS_DOC_COPY.md` | A plain-text copy of A's main write-up, five parts. The original is a Claude Doc you cannot open. Tables are flattened to rows. This copy is not committed. |
| `proposal/REVIEW.md` | A's own hard re-read of its Part 4 |
| `proposal/SAVED_FORM_BRIEF.md` | A draft brief for the saved form, with nine decisions |
| `proposal/FOUR_BUNDLES.md` | Book, Magazine, Screenplay and Comic book written out in full |
| `script_format.js` | A runnable trial of one format. `node format-trial/script_format.js` from the worktree root. |
| `HANDOFF.md` | The order the paper was written to. Read its "Done looks like". |

Leave `mock/` alone. It is a clickable sketch and the paper sets it aside.

**B, in the main checkout, and only there**

`C:\Users\John\Desktop\Projects\verity-rebuild`

Most of B is **uncommitted or untracked in the main checkout** and is not in the
`format-script` worktree at all. Read B from the main checkout. The paper's section 9
lists the files by short name. The ones that carry most weight:

- `docs/plans/BOOK_AND_MAGAZINE_PROGRAMME.md`, `_TRACKER.md`, `_TESTS.md`,
  `_RESPONSIBILITIES.md`
- `docs/plans/book-magazine/decisions.tsv` and `audit/assembly.md`
- `docs/plans/PROJECT_CREATION.md`, `REPAIR_ARCHITECTURE.md`, `CLEANUP_TRACKER.md`
- `docs/plans/ALPHA_DEFINITION_AND_EXIT_TESTS_2026-12-20.md`,
  `CONSOLIDATED_PLAN_2026-12-19.md`, `BREAKER_LAYERING_2026-12-20.md`
- `docs/plans/DOCKET_GRAMMAR_2026-12-18.md` and the first-publication plans of 17 and
  18 December
- `docs/TECH_DEBT.md`, `docs/WORDS.md`, `maps/programme/PROGRAMME.md`

**Your rules**

- `docs/BUILD_GUIDE.md`: section 2 (the words), section 7 (D1 to D14), section 9 (which
  part may use which), section 16 (packages), rules G5, H10, R8, R11, and the open
  rulings in section 24. Each rule's label says whether it is ruled or only proposed.
- `docs/AGENT_ROSTER.md`: rules A1 to A9 and W4.
- `docs/CODE_STANDARD.md`: sections 5 and 9, for what counts as building ahead of need.

## Standing limits

- **Change nothing in the main checkout.** It holds other sessions' uncommitted work.
  Do not commit, stash, reset, format or tidy there. Read only.
- **Change nothing in the worktree** except the one file under "What to give back".
- **Run no gate and no cargo command.** The gate's guard is not built in the worktree.
  `node format-trial/script_format.js` is the one thing you may run.
- **Do not rule.** Recommend. Where the paper recommends and you agree, say so in a
  line and move on.
- **Do not restart Book or Magazine work,** and do not design the format layer afresh.
  If you think the whole approach is wrong, say so once, with the case that shows it,
  and then review the paper as it stands.
- Rule A4: if you cannot open a file or check a claim, say so. Do not report what a
  check "would" show.

## What to look for

Put your effort in this order.

**1. Is B reported fairly?** B was read for the paper by five smaller Claude agents, and
the lead read their notes, not most of the plans. A sixth agent checked about 105 line
citations and about 20 were wrong or overstated; those were corrected. That rate
suggests more remain.

- Check the paper's citations against B yourself, hardest where a decision rests on
  one: sections 1.2, 3.3, 4 and 5.
- Look for anything in B the paper misses that bears on formats, the saved form, the
  order of work, or the pauses. The reviews under `docs/reviews/`, the Studio plans,
  `CLEANUP_CONTRACTS.md` and D11 to D14 were read by nobody.

**2. Is A reported fairly?** The paper drops or renames much of A.

- Does it lose anything A got right? Look at what section 7 leaves out, and at A's
  Part 5 and `REVIEW.md`.
- Does it keep anything of A's that A's own review had already shown to be weak?

**3. The vocabulary, section 2.** Check each proposed word against guide section 2 and
`docs/WORDS.md` for a meaning it would conflict with.

- "Format", "setting", "override", "kind" and "role", "page setup", "section",
  "collector", "edition", "medium", "span".
- Is "kind maps to role" sound, or does it hide a second list the program must keep?
- Is "section" a worse collision than the one it avoids?
- Does renaming the guide's small "format" to "setting" break a ruled sentence?

**4. The layering, section 3.**

- The paper puts the resolver in Document with no new part. Is that right under guide
  section 9 and G5, or does it make Document hold what G5 says lives outside the core?
- Can Studio and placement work really be handed plain resolved facts, or does some
  step need the resolver where it may not be used?
- Is the comparison with the breaker's preset, scheme and search fair?

**5. The order, section 5.** This is where the paper most departs from A.

- It builds the resolver on plain data before any saved-form change, and puts the
  saved-form brief inside the save design. Does that honour the ruling "all of type
  first, then the saving design", and the ruling that an alpha file always opens by
  converting?
- Is each step's test something that could not pass before that step? Name any test
  that could pass today, or that cannot be run at all.
- Steps 0 to 4 are said to touch no saved file and no Book or Magazine code. Is that
  true of step 2 and step 3?
- Does anything in steps 6 to 12 need something that only step 14 supplies?
- The paper leaves BM17 to BM19 off the table. Is that safe?

**6. The saved form.** Read `proposal/SAVED_FORM_BRIEF.md` against
`crates/document/src/model.rs`, `publication.rs`, and Record
(`crates/record/src/publication_session.rs` and its folder). **Record was not re-read
by anyone on the Claude side.**

- Would the brief's two new stored things and two changed ones fit how Record mirrors
  Document today?
- Is "the old file draws the same because every value is still stated in the same
  place" true, given the nine numbers become overrides?
- Decision 7 says an old file is read into memory and nothing is written until the
  author saves to a free name. Does Record's reader allow that today?

**7. The thirteen decisions, section 6.**

- For each: is the recommendation the right one, is the blast radius honest, and is
  anything missing that John would need before he rules?
- "How other programs do it" is from the writer's general knowledge and was not looked
  up. Correct any that is wrong. Say where you are unsure yourself.
- Is any decision really two? Is any pair really one?
- Is a decision missing altogether?

**8. What a format cannot say.** A's own review found that ties between pieces of
content, spans, and editions were holes. The paper folds these into guide rules D10
and D11, a later "span", and "room in the save design". Is that enough, or does it put
off a choice that the save design cannot make without?

## What you must not lean on

- The paper's own confidence. Its section 8 lists what it could not check.
- The counts in `FOUR_BUNDLES.md`. They were tallied by eye.
- A's user research (Part 3 of the copy). Much of it was read as search summaries.

## What to give back

One file, and nothing else:

`C:\Users\John\Desktop\Projects\verity-rebuild-worktrees\format-script\format-trial\CODEX_REVIEW_FINDINGS.md`

If your sandbox cannot write there, paste the same text in your reply and say so.

Write it in this order.

1. **A verdict in three lines.** Is the paper fit for John to rule from as it stands,
   fit after named corrections, or not fit? Say which.
2. **Findings, most serious first.** For each:
   - where in the paper (section, and a few of its words);
   - what is wrong or missing;
   - the evidence: a quotation with `file:line`, or the case that shows it;
   - what you would put in its place, in one or two sentences;
   - how sure you are: checked against the source, or your judgement.
3. **The thirteen decisions, one line each:** agree, agree with a change, or disagree,
   and why in a clause.
4. **What you could not open, run or check.**
5. **What you tried that found nothing.** A review that confirms a section should say
   what it tested there.

Keep it to what John needs. He will read the verdict and the decision lines first.

## After the review

The findings go back to the Claude session that wrote the paper. A finding checker
tries to disprove each one. What stands is corrected in the paper, and the corrected
paper goes to John with the count of findings confirmed and disproved.
