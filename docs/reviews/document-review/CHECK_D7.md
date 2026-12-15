# Finding check: D7, `does_not_fit` names no thing

Checker: Opus 5.5, finding checker (roster W3). The gate decides; this is a proposal.

## Verdict: confirmed

A `does_not_fit` refusal carries no thing. Section 4.14 exempts four names from naming a thing,
and `does_not_fit` is not among them. `ReplayError::Refused` holds only the `Refusal`, so it does
not say which write failed either.

## Brief text relied on (requirements/DOCUMENT_BRIEF.md)

- 4.14, "What a refusal carries" (ruled 2026-12-10, questions 5 and 6): "What is in the way is
  one thing, named by its identity: the thing the change asked for that failed the check." It
  then names the exemptions: "`limit_passed` gives the limit ... and no thing.
  `identities_used_up`, `working_fault` and a Numbers refusal give nothing. Where the thing that
  failed is one the change would have made, it has no identity yet, and nothing is given."
  `does_not_fit` is not on this list.
- 4.14, "The one error type": "`does_not_fit` is the refusal of a write and not of a change ...
  they are listed last and have no place in the order of naming." This takes it out of the
  order of naming. It does not take it out of the rule on what a refusal carries.
- Gen 11: "A write that makes a thing carries one [identity]". So the "would have made"
  exemption cannot cover a misfitting write. Every write names an identity.
- Decision 39(d): "If an earlier value differs, stop at that write and return `does_not_fit`."
- Decision 35(a) allows "or nothing" in general. Section 4.14 is where that ruling lands, and it
  lists which names give nothing.
- Plan (candidate/docs/plans/DOCUMENT_PLAN.md:34): refusals "expose part, fixed name, thing or
  limit when applicable ... per §4.14". The plan does not exempt `does_not_fit` either.

## Attempts to disprove

1. **Is it exempt anywhere?** I searched the whole brief for `does_not_fit` (lines 883, 1253,
   2222, 2226, 2290), "give(s) nothing", "in the way" and "refusal of a write". Only 4.14 lists
   exemptions, and `does_not_fit` is not one of them. Change logs 9 and 10 change nothing here.
   Limit: the ruling sheets lie outside the folders I may read, so I did not read them. The
   brief says each ruling of 2026-12-10 "is quoted where it lands", and this one lands in 4.14.
2. **The "change, not write" wording.** The rule says "the thing the change asked for". A strict
   reader could argue it does not reach a write's refusal. This is the one ambiguity. It does not
   carry, because the exemptions are listed by name and a write always names an identity.
3. **Does replay say which write failed some other way?** Not in what it returns. The public
   surface (lib.rs) exports `ReplayError { Refused(Refusal), Broken(Vec<Finding>) }`. It has no
   index and no thing. `put` is private, and there is no public way to apply a single write.
   My case B shows three groups that misfit at different positions, on different things ([1]
   list, [3] own values, [1] made again). All three return the identical
   `Err(Refused(DoesNotFit))`. A caller can still locate the write by replaying prefixes: a
   prefix that ends before the misfit gives `Broken`/`Ok`, not `Refused`. That workaround costs
   a clone and a full walk for each prefix, and 4.14 asks for the thing in the refusal itself.

## Commands and results

- `sha256sum -c SHA256SUMS.txt` in the packet, before and after: 126 of 126 OK.
- `cargo test --offline --target-dir .../check-target/d7 --test d7_check -- --nocapture
  --test-threads=1` in check-repro/d7:
  - `a_stale_list_write_names_no_thing` FAILED, which shows the finding. It replays
    `List(1,1,0,[9],[])` on a new project. Result: `Err(Refused(DoesNotFit))`, part document,
    name does_not_fit, thing None, limit None. Expected thing `Some(Identity(1))`.
  - `misfits_at_different_writes_are_indistinguishable` passed. All three groups returned
    `Err(Refused(DoesNotFit))`. The prefix without the misfit returned
    `Err(Broken([InNoList [3]]))`.
- The reviewer's own case: `cargo test --offline --no-fail-fast --target-dir
  .../check-target/d7 --test reproduced d7 -- --nocapture --test-threads=1` in
  review-repro/document. `d7_does_not_fit_names_no_thing` FAILED: left None, right
  Some(Identity(1)). This matches the reviewer's report.

## Corrections to the finding

- **File:line.** refusal.rs is 141 lines long, so the reviewer's lines are wrong. The unit
  variant `DoesNotFit` is at refusal.rs:37, not :154. The arm of `thing()` that gives `None` is
  refusal.rs:99-102 (the function is 86-104), not :216-219. The raise sites in replay.rs are
  correct, but line 125 is missing: the `checked_add` overflow also returns `DoesNotFit`.
  formats.rs:168 is correct. That site is a change, not a write (see Q1).
- **Reasoning.** "Record can locate [the write] only from the thing it names" goes too far.
  Several writes in one group can name the same thing. Sea 8's move is two writes on one
  page's list. So the thing alone does not locate the write, and replaying prefixes can. The
  finding rests on 4.14 alone, not on 39(d).
- **Severity.** "Wrong result (refusal contents)" stands. The missing field is published (code
  standard section 9), so the fix changes the published shape. It is cheaper to fix before
  anything depends on it. The independent cases (independent/replay.rs:66, :88;
  independent/formats.rs:98) and the builder's cases assert the unit `DoesNotFit`. They follow
  the plan's interface and will need the same change.
- Which identity to give for `does_not_fit` is not spelled out. The write's own identity (the
  owner of the list or own values, or the thing made or removed) is the natural reading. The
  owner or the lead should confirm it.
