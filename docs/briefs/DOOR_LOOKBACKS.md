# The door: look-backs for the seers

**Proposed 2026-12-05 by the brief writer. Approved by the owner on 2026-12-05 ("Yes, approve
the door and shape work lists").**

The owner asked on 2026-12-05 for more preparation to run ahead of the build. Step 4 is the door,
with the command-line tool and a very small XHTML writer. The brief writer asks these questions
because the door's brief must say how the old system let anything read or change a document and
where that went wrong, and the brief writer may not read old code to find out (A2). No seer
starts until the owner approves this list (A3; guide section 25, item 3). Each answer is then
written into the brief, so it is never asked twice (A5). This is a list of questions, not a brief.

## How every card answers

- It says what the old system did, the numbers, the trap it fell into and the test that caught
  it, in words and with no old code (A4). It gives no advice on the new design and no view on an
  open ruling. Where the old tree holds no answer, it says "not found" and where the seer
  looked. It never guesses. Each fact is marked as read from code, a test or a note.
- A question about a limit has four possible answers, and the card says which: the number
  wrapped round, stopped at the limit, caused a panic, or came back as an error.
- The old tree holds a newer engine and an older system. Each answer says which it is about, and
  answers for both where both have the thing. A fault is given with its ledger row, if any.
- The seer finds each old thing by what it does; the old system had no part called a door. "A
  way in" means any code path by which a document was read or changed. "A request" means the
  smallest thing a caller could ask to have changed. Where the old code used another word, the
  card gives it once and says what it meant.
- A refusal's words are given exactly as the user or the caller met them. No timings (B3, P5).

## Earlier answers this list relies on (A5)

The Numbers and Document cards answer these, and they are not asked again.

- **L40 (card E):** the older system's requests refused a change that would leave a pointer to a
  thing that is gone, each cause under its own name; other broken states were met only on saving.
- **L41 (card F):** requests and grouped edits were numbered by 32-bit counters, and the state of
  the document by a 64-bit count. A counter at its largest value caused a panic (P8-767).
- **L42, L47, L52 (cards F, G, H):** the old window made some single acts as several requests.
  A copy stopped at its third request, refused as out of date, and left a part-made group
  (P8-596). A refused outline still deleted the second shape (P8-589). Ungroup sent a place of
  minus 1, and its test passed on prepared data the real way in never gave (P8-595).
- **L49, L52 (card H):** the request that turned a shape checked only that the shape existed. A
  move from 0 to minus 0 spent a record and an undo step (P8-199).
- **L58, L60 (cards J, K):** two previews that wrote nothing: of a replaced picture, bound to
  the new file's fingerprint, and of a generated list. L93 asks whether there were others.

The Record list (L61 to L85) is not yet answered. This list repeats none of it: L61 (kinds of
record), L62 and L64 (what a record named, and its maker), L69 (how a group was saved), L70 (an
undo refused), L77 and L82 (refusals on opening).

## Door card 1: the ways in

- **L86.** List every way a document was changed: each old window, a tool, a script, an importer,
  a test helper, a repair on opening. Did each pass through one shared way in, or reach the
  document by a path of its own? Count the paths. What could each path of its own do that the
  shared one would have refused? *Feeds G2, section 9 (the door), O1.*
- **L87.** What was a request? List its kinds and count them. What did each carry: its target's
  identity (L41), new values, who asked, the state of the document it was made against? Did one
  request make exactly one record (L61), or could it make none or several? *Feeds G2, R1, R2.*
- **L88.** In how many forms did one request exist: a typed value inside the program, a written
  form sent from a window, a form saved in the journal? Was each form made from one description
  or written out by hand? Which faults came of two forms disagreeing? *Feeds G2, E1, X9.*

**Must not hold:** the old names of requests beyond a count. **Numbers as:** whole counts.

## Door card 2: checking and refusing

- **L89.** What was checked before a request was carried out, and in what order: that its target
  existed, that a value was in range, that no broken state (L40) would follow, a lock? Was every
  check finished before anything changed, and which requests could be refused part-way and
  leave a half-made change? Which checks did only a window make? *Feeds G2, R10, H7, X8.*
- **L90.** What form did a refusal take: a fixed name, words, the thing in the way? Count the
  refusals. Were the words made in one place or by each way in, and did every way in show the
  same words for one cause? Which refusals named no cause, or put two causes under one name?
  *Feeds R10, G2, X8.*
- **L91.** Did a request say which state of the document it was made against? When the document
  had changed since, what happened: a refusal (give its words), the change made anyway, or a
  silent overwrite? What did each caller do next, and which faults followed? *Feeds G2, R4, R6.*
- **L92.** What happened to a request that would change nothing, such as setting a value to the
  one it already had: refused, accepted with no record, or a record and an undo step spent? How
  was "nothing" judged? Give the tests and the faults beyond P8-199. *Feeds R1, R7, R10, G1.*

**Must not hold:** a view on which checks the door should make. **Numbers as:** whole counts.

## Door card 3: trial runs and grouped edits

- **L93.** Could a caller ask what a change would do without making it? For which requests? Was
  it done on a copy, by doing and then undoing, or by separate code that foretold the result?
  Did a test prove the trial and the real change agreed, and which faults made them differ?
  *Feeds section 2 (Trial run), C5, V6, X9.*
- **L94.** What did such a trial answer: the refusals, the things that would change, the losses?
  What bound it to the state it was made on, and what happened when the document or a file
  changed between the trial and the real change? *Feeds C5, V6, R10.*
- **L95.** From the caller's side, how were several requests asked for as one step? If one in the
  middle was refused, did the earlier ones stand or was all undone? Could a reader see the
  half-done state? Could a group hold a group? Give any limit on a group's size and what
  happened at it. *Feeds R7, C5, V6, H7.*
- **L96.** List every act a window made as several separate requests that the author saw as one.
  For each: what was left half-made when one failed, whether one undo took it all back, and the
  test that caught it or that none did. P8-589 and P8-596 are known. *Feeds R7, G2, X6.*

**Must not hold:** how a window drew a preview. **Numbers as:** whole counts; steps in order.

## Door card 4: reading

- **L97.** What could a caller read, and how: the stored document only, or also worked-out
  answers such as outer boxes, settled lines and page numbers? Was reading done through the same
  way in as changing? Which callers read the document's inner state directly? *Feeds G2, M7, V2.*
- **L98.** Was a read bound to one state? Could a caller read while a change was half made? Did
  an answer say which state it showed? How did a caller learn of a change: a notice, a list of
  what changed, or by reading everything again? *Feeds G2, R2, P3, section 2 (Cache).*
- **L99.** Which faults came from a caller's own copy of the document falling behind or
  disagreeing with the program's: a stale copy in a window, a thing found by its place in a
  list, a count made in different measures on each side? Give the numbers, the trap and the
  test for each. *Feeds G2, G4, P3, X6.*

**Must not hold:** the layout of any written form. **Numbers as:** whole counts.

## Door card 5: the tool, importers, scripts and the XHTML writer

- **L100.** Was there a tool run from a command line that opened, read or changed a document
  with no window? List what it could do and what only a window could do. What did it hand back:
  exit numbers, words, a form another program could read? Did it show a refusal in the same
  words as a window? *Feeds G2, R10, X13, section 2 (Outside items).*
- **L101.** How did each importer put what it had read into a document: by the same requests as a
  window, one at a time or as one step, or by building the document directly? Which checks of
  L89 did a direct path skip, and which faults followed? *Feeds G2, section 13, I10, R7.*
- **L102.** Which other programs drove the old system: a test script, a second program, an AI?
  Through which way in? Could any do what a window could not? Which tests passed only because
  their prepared data held something the real way in never gave? *Feeds G2, O11, X7, X13.*
- **L103.** When the old system wrote XHTML, which facts did it read as stored (a heading, a
  caption's figure, reading order) and which did it work out from appearance or a naming habit?
  Which faults gave a wrong heading level, order or link in the output? *Feeds G3, E2, D9, D11.*

**Must not hold:** exported files. **Numbers as:** exit numbers as written; whole counts.

## Door card 6: tests and faults

- **L104.** Which tests ran one change through two ways in and compared the two results, and by
  what measure? Which tests walked every kind of request, not a sample, and what did each check:
  its refusals, its undo, its written form? Give the count of kinds covered. *Feeds G2, X8, X9.*
- **L105.** Which faults do the old tests, notes and ledger trace to the ways in, to requests or
  to refusals, beyond those named above? For each: the numbers, the trap, and the test that
  caught it or that none did. *Feeds G2, R10, X6.*

**Must not hold:** more of a real document than a fault needs. **Numbers as:** whole counts.

## Considered and left out

- **What a record held, how a group was saved, undo, seals and the save file.** The Record list,
  L61 to L85. Card 3 here asks only what a caller could ask and what it was told.
- **What the document held, identity and links.** Cards E to K.
- **How a script was run and sealed off; what an importer kept or lost; the full XHTML export.**
  Steps 5, 12 and 13. L101 to L103 ask only which way in each used and what was not stored.
- **How a window drew, dragged, snapped or showed a refusal on screen.** Step 10 (T4, P3).
- **The reader's view and outside changes (V1 to V7); shared work (R6).** Steps 15 and 17.
- **Timings of requests.** B3 and P5 trust no figure from the old machine.
- **What the door's requests, names or tests should be.** A seer reports what was.

## Open rulings that hold up this step

The guide's table (section 24) sets no open ruling against step 4. Three things still bear on it.

- G2, the rule the door exists to keep, is labelled proposed, not ruled.
- The door is built on Record, so rulings 3, 5, 6, 11 and 14, set against step 3, come first.
- Rulings 8 and 15 (what runs in the app, and a script's language) are set against step 5. Step 4
  builds the way in that step 5's first script uses. L95 and L102 bring the old facts.
