# Verity rebuild: agent roster

**Draft 3, ruled by the owner on 2026-12-03.** It expands section 18 of the build guide. He
ruled yes on the six questions in section 11, which between them cover the roster's
proposals. The hooks and the hand-offs between model families still need a working trial. Model names are those on offer on this date and
will change; the *reason* for each choice is what should last.

## 1. What the roster is for

Two things: the program keeps working, and nobody marks their own work. Every rule below
serves one of those.

## 2. Rules every agent obeys

- **A1. An agent proposes; the gate decides.** No agent declares a part done, correct or safe.
  Its output is code, a test, a list of faults, a lesson card or a written finding.
- **A2. Nobody reviews what they wrote.** The writer, the case writer and the reviewer of one
  part are three different agents.
- **A3. The reviewer comes from the other model family.** If a Claude model built the part, a
  ChatGPT model reviews it, and the other way round. Two models from one family share blind
  spots. On a twin-built part the build to keep is chosen first, and then fresh reviewers
  are taken from the family that did not write it. Whoever wrote the discarded twin sits
  that review out.
- **A3a. Either family may own a part or build a twin,** under the same worktree limits,
  gates and independence rules.
- **A4. An agent that cannot run a check says so and stops.** Reporting what an unrun check
  "would" show is the one disqualifying error.
- **A5. One subject at a time.** One part, one rule or one question per run.
- **A6. Agents pass written files, not conversation.** Every result is a file, so every
  hand-off can be read later and nothing depends on a session surviving.
- **A7. No agent commits, merges or pushes.** The lead does, on the owner's word. **(ruled)**
- **A8. Each agent works in its own worktree with its own build folder.** **(ruled)**
- **A9. Every order opens with who asked for the work and why.**
- **A10. Only seers, the supervisor and the owner read old code,** as the build guide's rule
  A2 says. **(ruled in outline)**
- **A11. The strongest model goes where it is best and is not spent on routine work.** **(ruled)**

## 3. The roles

Effort is how hard the model is told to think. "Other family" means rule A3.

| Role | Model | Effort | May read | May change | Produces |
|---|---|---|---|---|---|
| **Owner** | A person | | Everything | Everything | Rulings. Code comments. |
| **Lead** | Claude Fable 5.2 | High | Everything except old code | The guide, briefs, the roster; merges on the owner's word | The order of work; questions put to the owner |
| **Brief writer** | Claude Fable 5.2 | High | The guide, the standard, lesson cards | Briefs | One brief per part |
| **Second opinion** | Other family from the brief writer, its strongest model | High | The guide, the brief | Nothing | What the brief leaves out or gets wrong, before the owner rules |
| **Planner** | Opus 5.5 | High | The guide, the standard, the ruled brief | The part's plan and task list | A plan that fixes the part's public interface, and an ordered task list, each task citing the rules it serves |
| **Case writer** | Opus 5.5 | High | The guide, the brief. Not the builder's code | The part's test cases | Named cases, each citing its rule, written from the brief as runnable checks that use only the public interface the plan fixes |
| **Builder** | Opus 5.5; Fable 5.2 for Numbers, Record and the text seam | High | The guide, the standard, the brief, the plan, the new code | The part's own crate | The part, passing the Quick gate |
| **Twin builder** | GPT-6.2 Astra | High | As the builder. Not the builder's code | Its own copy of the part | The same part built separately (rule W1), or a different part so two move at once |
| **Clarity reader** | Sonnet 5.5 | Medium | The standard, the new code | Nothing | Proposed changes to names, order and comments |
| **Fault planter** | Sonnet 5.5 | Medium | The guide, the part, its tests | A throwaway worktree only | The list for rule X6: rule, fault, the test that caught it, or "nothing caught it" |
| **Reviewers** | Other family, its strongest model | High | The guide, the standard, the brief, the new code. Not the builder's reasoning | Nothing | Findings, each with a failing case (rule W3) |
| **Finding checker** | Opus 5.5 | High | One finding and the code it names | Nothing | For each finding, one of three: confirmed, with the case that shows it; disproved, with the reason; or unresolved, naming the evidence that is missing |
| **Seer** | Opus 5.5 | High | The old repository only | Lesson cards | Answers to look-backs, with no old code in them |
| **Measurer** | Haiku 5.5 | Low | Gate logs | Nothing | Where build and test time went |
| **Lookup** | Haiku 5.5 | Low | The new code, the guide | Nothing | One found fact: where a thing is defined, what uses it |
| **Supervisor** | The family that did not build the part | High | Everything | Nothing | A decision when two agents disagree. Writes no code. **(ruled)** |

## 4. Four standing watches

These do not belong to one part. Each guards something that a passing gate does not prove.
They come from what the old system taught. Their effort was ruled on 2026-12-04.

| Watch | Guards | Model | Effort | Runs when | Produces |
|---|---|---|---|---|---|
| **Record keeper** | The guide and the code still agree. A ruling made in talk has been written down. | Sonnet 5.5 | Medium | Before a part starts; after any ruling | A proposed correction to the guide, or "no difference", naming what it checked |
| **End-to-end watch** | The proofs still pass: the package return trip (X14), the lab handout (X13), and from build step 15 the open-file test (X15). | Opus 5.5 | High | Any change to the save, an importer, an exporter or the door; and from step 15, to the reader's view, its writable fields or the code that applies outside changes | A failing case with the smallest document that shows it, or a new case added |
| **Save safety watch** | Saving, crashing mid-save, reopening, snapshots and undo. Faults here survive a green gate. | Opus 5.5; the other family reviews | High | Any change to the record part | Planted faults that were caught, or one that was not, with the case that should have caught it |
| **Word keeper** | The words. Every word the code, its comments and its descriptions use has a written meaning, and no two meanings of one word conflict. | Sonnet 5.5 *(proposed)* | Medium *(proposed)* | After a part is built and before the clarity reader; after any change to guide section 2; before a brief is ruled | The word list `docs/WORDS.md`, kept current: each word, its meanings, and the public items that use it. A list of words used without a meaning, words used against their meaning, and meanings that conflict, each with the file and line |

The word keeper was added on 2026-12-10, on the owner's word: he asked for another worker that
keeps a defined set of words for the Verity code, with the functions and operations that use
them, so that comments and descriptions use precise and well-defined language. A word may
have more than one meaning; two meanings may not conflict. Guide section 2 remains where a
word is defined (H10). The word keeper may change only `docs/WORDS.md` and its own report. It proposes changes
to section 2 to the lead and changes to names and comments to the builder; it changes
neither itself. Its model and effort are the lead's proposal until the owner rules.

## 5. Four working methods

- **W1. Twin builds for the parts that decide what is saved.** For Numbers, Record and the
  text seam, the builder and the twin builder each build the part from the same brief,
  without seeing each other's work. The same checks are run against both, through the public
  interface, and what each does is compared with the ruled brief. A difference is one of
  three things: a fault in one build, a faulty case, or a product question the brief did not
  answer. Only the last goes to the owner, and his answer is written into the brief. One
  build is then kept and the other thrown away.
  The breaker's search and its Exact scheme are also built twice, once by each model family,
  with a checker that tries every set of breaks on small paragraphs. The two builds must
  agree on every case before rules number 1 is frozen. Both are kept until the revisit
  recorded in `docs/TECH_DEBT.md`, which decides whether one is retired. A later scheme is
  built twice or once as the owner rules for it; the TeX scheme is built once and proved
  against real TeX. **(ruled 2026-12-19, as debt to revisit; worded 2026-12-20)**
  The checker is written by the most capable model available.
  **(ruled 2026-12-20)**
- **W2. A plan and a task list stand between the brief and the build.** The planner writes
  them. Before any code is written, an agreement check confirms that every rule the brief
  cites appears in a task, every task serves a rule, and nothing in the plan contradicts the
  guide.
- **W3. Review comes in two sizes.** The ordinary review is one blinded reviewer, run after
  the first green Full gate for each proposed commit. It needs no request and satisfies the
  build guide's rule B10. The full review is a fixed script the owner asks for: four
  reviewers each look at one thing (correctness, the code standard, the guide's rules, save
  safety). When it runs, it stands in for the ordinary review. In both sizes the finding
  checker tries to disprove every finding. Confirmed and unresolved findings reach the
  owner, with the count of those disproved. A review that confirms nothing says what it tried.
- **W4. Every brief gets a second opinion from the other model family** before the owner
  rules on it.

## 6. How one part moves

1. The brief writer writes the brief.
2. The second opinion is taken (W4). The owner rules on the brief.
3. The planner writes the plan and the task list. The agreement check runs (W2).
4. The case writer and the builder start together, in separate worktrees. Neither sees the
   other's work until both are done. For the three save-defining parts the twin builder
   starts too (W1).
5. The cases are run against the code. Disagreements go to the supervisor, and to the owner
   if the brief was unclear.
6. The clarity reader proposes changes. The builder makes them.
7. The Full gate runs, with its watchdog.
8. The fault planter fills in the X6 list.
9. The ordinary review runs, or the full review if the owner asked for it (W3).
10. Fixes pass the Full gate again.
11. The lead reports to the owner: what was built, the X6 list, the confirmed findings, and
    the map difference. On the owner's word, the lead commits.

Step 4 is the main guard on integrity. Tests written by the author of the code tend to
check what the code does. Tests written from the brief check what was asked for.

## 7. How the roles are held in place

- **Each role is a file** in the new repository under `.claude/agents/`, naming its model,
  effort, tools and limit on turns. The files point at this roster and add no role of their own.
- **The wall is a fact.** The new repository holds no old code. A seer is started inside the
  old repository and has no write access to the new one.
- **Permissions, not promises.** A reader role is given no editing tools. A builder is given
  no access outside its worktree.
- **Three guards run as hooks.** A hook is a small check the tooling runs by itself before
  an action, so it does not depend on any agent behaving well.
  - A read of the old repository by any agent but a seer or the supervisor is blocked.
  - While a gate runs, an edit to the source or inputs of the worktree under test is
    blocked. The gate may still write its logs, and other worktrees are not affected. Every
    shell command run from inside that worktree is blocked too (ruled 2026-12-03).
  - A commit not made by the lead is blocked.
- **A guard is not called enforced until it has been tried** through the real tools of both
  model families.
- **The full review of W3 is run as a workflow,** so no step can be skipped. A workflow
  starts many agents, so it runs only when the owner asks for it.
- **ChatGPT roles get their orders as written hand-offs** and return written results, as now.

## 8. What is deliberately left out

- **Large self-organising groups,** where a managing agent hands work to other managers.
  Nobody answers for a given line of code, and the cost cannot be bounded.
- **Agents talking freely in a shared room.** Rule A6 covers this.
- **Unattended overnight loops for building.** They are allowed only for mechanical work,
  such as planting faults or writing lesson cards, and only with a written stop condition.

## 9. Improving the roles between parts

This borrows the method of Google Research's Harness-squared (github.com/google-research/harness2)
without installing it. That project runs only on Linux, drives OpenCode and Codex and not
Claude Code, and is built for running benchmarks. Its two ideas are what is useful here.

- **L1. A role is made of named pieces:** its standing order, its limits, its memory, its
  tool guidance, its helper agents, its skills and its scripts. A change to a role names the
  piece it changes.
- **L2. A role is changed by trial, not by feel.** When a role does poorly, two or three
  versions of the piece are written, each is run on the same practice tasks, and the results
  are compared. Verity has something the Google method lacks: the gate, the case writer's
  cases and the X6 list say which version did better.
- **L3. Each role has a small fixed set of practice tasks,** kept in the repository, so every
  trial compares like with like. A practice task is a real piece of past work with a known
  good result. One task the role has never seen is held back and run before a changed role
  is adopted, because a role can learn to repeat a familiar answer without getting better.
- **L4. Each role keeps a lessons file.** After every part, lessons are added to it, and
  each lesson cites its evidence: a gate log, a confirmed finding or a planted fault. A
  lesson with no evidence is not added. The next part's agents start from that file.
- **L5. An agent may propose a change to its own role. It may not adopt one.** The lead
  adopts changes to standing orders, memory, tool guidance and skills. Only the owner
  changes a limit.
- **L6. The limits are never part of the trial.** The old-code wall, who may commit, who
  reviews whom, and what each role may read and change are fixed by this roster.
- **L7. Trials run with the same limits as real work.** The Google project's own notes warn
  that its runs have open network access and a switched-off sandbox. Ours do not.

## 10. Cost

- Fable is used for three things only: the lead, the briefs, and building the three parts
  that decide what is saved.
- **Until Fable's limit resets (2026-12-12, 1:00 EST), Opus 5.5 leads and writes the
  briefs,** beside Sonnet and ChatGPT's Astra in their own roles. The owner's word,
  2026-12-10. It ends with the reset.
- Opus carries most building, planning, case writing, finding checks and the watches.
- Sonnet and Haiku carry reading, measuring and looking things up.
- A second implementation is budgeted for Numbers, Record and the text seam. The cost of
  comparing the twins and settling their differences is measured separately by the measurer.
- A fresh session is started for each part. A very long session costs more every turn.

## 11. Rulings

The owner ruled yes on all six on 2026-12-03.

1. **Review by the other model family (A3).** This replaces the earlier rule of a blinded
   Opus reviewer.
2. **A case writer separate from the builder.**
3. **ChatGPT builds as well as reviews (A3a).**
4. **The four working methods of section 5,** as written.
5. **The three hooks of section 7.** Their purposes are ruled. They are not called enforced
   until they have been tried through both families' real tools.
6. **Improving the roles by trial (section 9).**
7. **The word keeper (section 4),** ruled in on 2026-12-10. Its model and effort are not yet
   ruled.
