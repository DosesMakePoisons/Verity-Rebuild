# Hand-off: second opinion on the Numbers brief

**For a ChatGPT model, the strongest available, at high effort. Written 2026-12-04 by the
lead, on the owner's word ("Yes, write it").**

## Who is asking, and why

The owner is rebuilding Verity, his desktop publishing program, part by part in a new
repository called `verity-rebuild`. Step 1 is the Numbers part: lengths, ratios, decimals,
angles and skews, named rounding, and the finer grid of a child page. Its brief was drafted
by a Claude model. The roster's rule W4 says every brief gets a second opinion from the
other model family before the owner rules on it. You are that second opinion.

The brief is the only text the planner, the case writer and two builders working apart
will build from. Whatever it leaves out or gets wrong is built twice. Nothing is built
until the owner rules, so this is the cheapest moment to find a fault.

## What you may read, and what you may change

Read only these two files, in the repository or as attached:

- `docs/BUILD_GUIDE.md`: the rules. Labels say what is ruled and what is only proposed.
- `docs/briefs/NUMBERS_BRIEF.md`: the brief, draft 1.

Change nothing. Do not read the old Verity repositories or look for them. The brief cites
look-backs (L1 to L35) answered by lesson cards; take the facts it reports from them as
given, and say so if a conclusion seems not to follow from the fact as stated.

## What to look for

Say what the brief leaves out or gets wrong. In particular:

1. **Against the guide.** Any statement in the brief that contradicts a rule, above all a
   ruled one (N1 to N5, G1, F1). Any rule the Numbers part must serve that the brief does
   not cover. Say when a point rests on a rule that is only proposed.
2. **The 15 decisions in section 1.** For each: is the recommended answer sound, what does
   it cost later, and is a better choice missing from those offered? Decisions 2 and 3
   narrow ruled rules (N1, N4); decisions 8 to 11 settle N7, for which the old work gives
   no reason for 1,024 and no proof beyond one level of nesting. Weigh those hardest.
3. **The arithmetic.** Check every worked number again by your own calculation (rule X7):
   the limits, the table of roundings in 3.4, Rnd 4, Len 6 and Len 7, the ratio cases, the
   decimal cases, Ang 3, and Chi 3 to Chi 8. Give any that differ, with your working.
4. **Whether it can be built and tested from the text alone.** A statement two builders
   could read two ways. A behaviour with no stated result at a limit. An operation a later
   part will plainly need that is missing, or one that is present with no rule asking for
   it. A proof in section 6 that could pass while the part is wrong.
5. **Gen 7,** the claim that every working value fits 128 bits and that no operation is
   refused only because a working value is large. Try to find an operation in the brief
   where it cannot hold.
6. **What is left open.** The brief writer could not settle three things: how to prove
   that mixing the two grids does not build, with no outside code; whether adding and
   subtracting ratios belongs at step 1; and whether the door from a double is built at
   step 1 or later. Give your view on each.

## What to give back

A written reply the owner will paste to the lead. For each point:

- the section or statement of the brief it concerns (such as "decision 9" or "Rat 3");
- what is wrong or missing, in one or two sentences;
- the numbers or the guide rule that show it;
- what you would write instead, marked as your recommendation.

Order the points by how much harm each would do if built as written. Then list, in one
line each, the decisions you agree with as they stand. If you checked the arithmetic and
found nothing, say which numbers you checked. Write in plain words.

Your reply is advice. The owner rules; nothing you recommend is ruled until he says so.
