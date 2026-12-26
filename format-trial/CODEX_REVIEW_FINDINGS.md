# Verdict

Fit after corrections. I would not use the present ballot to authorise work.  
Keep one resolver, prove a custom design first and reproduce the old issue independently.  
Correct the start order, conversion promises, inheritance rules and missing tests before ruling.

## Findings

Numbers refer to the paper. Short source names follow its §9. Brief means SAVED_FORM_BRIEF.md. Studio means STUDIO_SHARED_TOOLS_2026-12-17.md. Rust paths start in the named crate's src folder. Recommendations are my judgement throughout.

### 1. §5 steps 4 and 6, §6.12 “steps 0 to 4 may start now”

**Checked.** Step 4 is S0 itself. AD:485-491 puts “all of type first” before that design. The difficulty is bigger than the scheduling disagreement in §8. CP:57-59,223-224 makes the last picture milestone depend on H1, which needs H2, a saved wrap setting blocked on S0. AD:382-385 explicitly leaves this unresolved. Waiting until step 6 to enforce the ruling starts the design too soon. Simply moving step 4 creates a circle.

**Replace with** a separate decision on proving picture wrap in memory to finish type, then saving and retesting it after S0. Until John settles that split or changes the order, gather cases only for S0. Keep CP:248's serial save work and CP:436,440's open proof, fingerprint and scheme questions.

### 2. §§1.3, 4.24, 5 steps 0 to 5 “touch no Book or Magazine code”

**Checked.** MAP:12-13,23-31 freezes the inventory too. Editing the guide or trackers in main changes the baseline even without Rust edits. MAP:58,141 distinguishes a new baseline from retaining the old snapshot. TRK:7,11,23,48-49 puts BM09 after BM08, requires approval per row and says “A cleanup review cannot close a BM row.” The inventory check checks documentation. BM09 is a responsibility, regardless of folder. Step 2 can use disposable files. Step 3 can be an isolated experiment. Neither requires writing a project. Neither proves that the production reader, preview or BM09 can start. PROJECT_CREATION.md:16 expressly requires separate product authorisation.

**Replace with** a written stop or suspension for mapping before changing its inputs, then reconciliation and a named authorised run. Distinguish scratch work from integration. Preserve tests first, separate authors and exact evidence per slice (PRG:88-95). Reconcile the specified Claude sign-off with A3 if Claude builds a slice.

### 3. §§1.1, 6.7 “every value ... still stated” and “stays body text”

**Checked in code.** Eight of nine fields already distinguish inheritance. Desktop editor/publication.rs:75-94,172-195 writes and restores −1 for absent alignment and `i64::MIN` for seven absent lengths. Composer alone selects a concrete mode. Document publication.rs:135-136 accepts composers 0 through 2. Brief:63-66,107-114 would turn absence into a statement if followed literally. A paragraph inheriting 11 pt and one explicitly set to 11 pt look identical until the base becomes 12 pt. Only the first should follow.

The draft is not the only source of meaning. Desktop book/reading.rs:217-229 looks up a paragraph serial in saved page levels, then falls back to the story level. Book/fields.rs:79-84,259-274 also handles headings, targets and generated fields. BM02_COMPATIBILITY.md:19,24-25 records heading and history comparisons. Blindly assigning Body either loses meaning or leaves two competing answers.

**Replace with** a field-by-field conversion preserving absence, explicit equality, concrete composer, runs, rules, identities and known heading evidence in its original scope. Infer nothing from appearance. Compare line ends, tags, targets and Undo after reopen, then edit the base and reset one value.

### 4. §§3.3, 6.6-7 “one rise of its number”

**Checked in code.** PUB-54 is the Issue version. Desktop book/opening/reader.rs:9-24,35-58 also distinguishes sealed JSON, VPUB and a journal. Record publication.rs:276-283 checks VPUB major 1. Publication_session.rs:39,59-88 identifies C11-3 and reads bytes without writing. Its replay.rs:41-69 applies the chain, then opens the final rows. A failed projection becomes “Invalid publication journal”. The Issue check says “Invalid magazine”. Neither establishes Brief:218's named “newer form” refusal in an already shipped reader.

Two new row kinds are plausible. The journal compares encoded rows by ID (delta.rs:25-45). But Document validation.rs:100-102 rejects another style. Record export.rs:74-125 writes fixed shapes, project.rs:93-115,171-179,235-237 treats a populated basis as unsupported on foundation open. The empty slot is not support. Paragraph, frame and docket also change. Detached history uses the same grammar (Record publication.rs:231-255, desktop book/native/history.rs:170,231). Book/native/combined/records.rs:24 fingerprints encoded rows.

**Replace with** one coordinated design with a version and old-reader test for each affected surface. Include validation, identity allocation, detached rows, fingerprints, replay, fallback, Door and CLI. Keep steps 6 and 7 private until one complete release or specify the intermediate reader. Repeat the compatibility decision for stored changes at 9 and 11. AD:471-472 requires a proved conversion for every change once alpha starts.

### 5. §6.7 “always opens ... to a free name”

**Checked.** Yes for reading a valid current journal into memory. No general conversion or free-name policy follows from Record. A fresh base verifies document and parts. An existing journal can still be claimed and appended (Record publication_session.rs:71-88,102-110,153-168). Desktop book/opening.rs:24-30,43-57 binds journal storage and refuses a dirty projection. PUB-68 to 73 distinguish merge, complete replacement which deletes omissions, and sealed legacy copies. BM02_COMPATIBILITY.md:24-26,32 shows why unsupported required data differs from optional bytes.

AD:468-472 promises conversion of alpha files. Keeping line ends versus relayout with notice is explicitly owed. Guide R8 and R11 are proposals about upgrades and the previous system respectively (514-524). Neither decides that question. F18:42 and SL:49 still require separate reversible content conversions. A new base alone does not preserve a journal's generations.

**Replace with** separate rulings on visual fidelity, history retained and copy-only saving for converted journals. Keep the original unclaimed for append across desktop and outside edits. Prove cancellation, occupied name, delayed confirmation, optional bytes, required-feature refusal, backup and reopened Undo/Redo. Keep recovery distinct from ordinary conversion (CL23_SAVE_CONFIRMATION.md:7-11, PRG:81-84).

### 6. §§2.4, 4.16, 6.4 and 6.8 “room for them”

**Checked omission.** Doc:451-452 requires one of each type per layer and an edition order. REVIEW.md:43-61 asks whether large print at 16 beats a project choice of 11. The paper answers which editions a local edit affects, not which value wins. It also reverses project and docket precedence from REVIEW:43 without showing the consequence. A project-wide font and the Long Read's own font compete. Two imported style sets at the same level have no tie rule. FOUR_BUNDLES.md:1046-1052 needs both removal and selective reuse from a second source.

**Replace with** a worked precedence table before step 3. I favour a project default below a docket exception, explicit edition defaults above shared defaults, then shared local edits and finally edition-local edits. Show reset at each level, duplicate refusal or explicit merge, pinned copies, removal and the exact winner. Decide what survives an edition deletion before S0. Do not add unused fields (CODE_STANDARD.md:212-221).

### 7. §§2.2, 4.5, 5.9 “It is D10 and D11 built”

**Checked by case.** Guide:474-477 supplies names and stable links, not the endpoints of a passage. A note on the second “echo” must follow that occurrence after inserting another echo, splitting the paragraph and repaginating (F17:11). A translation may point to a range in another story. Dual dialogue can be two ranges in one story (FOUR_BUNDLES.md:1041-1042). Moving a whole figure proves none of this. Resolving a scene from a heading is also different from preserving an authored range.

**Replace with** an explicit decision before S0 on which targets are stored, what edits at either end do, and how copy, deletion, Undo and missing targets behave. Keep range layout for later. Test a repeated phrase and one paired passage across reopen. Preserve logical reading order separately from coordinates (D14_HTML_PROJECTION_2026-12-18.md:19-23).

### 8. §§4.18, 5.14 and 6.10 “after the alpha”

**Checked.** TD:84-86,220,223 defers extension design and flags reconciliation. AD:63-66,270-275,316,351-360,473-475 and TD:949-951 retain actual scripts and the plot package trip. Neither a format package nor today's Duotone example discharges that trip. O9 is proposed, open 16 (guide:833-835). Calling the step 7 file a package in §2.2 while postponing versions and dependencies leaves no safe import contract. Decision 6 already records a version.

**Replace with** separate choices for inert interchange, general installation, house rules and script execution. Step 7 needs a readable version, required features, dependency closure, identity remapping and a refusal path. Installation and automatic upgrades can wait. Keep the alpha conflict visible for an explicit ruling. A's question of whether house rules should exist remains open even if their boundary is accepted.

### 9. §§5.2, 5.6 and 6.10 “keeps and marks idle”

**Checked.** DOCKET_GRAMMAR:19-21,70,195-198 distinguishes refusing unsupported input from preserving older content. TST:81,88 protects required dependencies. Brief:152-156,210-212 gives both base and basis fallback for a removed style. A missing required kind cannot silently become editable Body. A style based on a red parent with a black base exposes the difference.

**Replace with** four cases. Refuse invalid new input with a location and retain the draft. Preserve opaque optional data. Protect readable work against unsafe writes on missing requirements. Preview deliberate deletion with affected users and an explicit replacement. Restore A's change report for switching and upgrading, with cancellation and one Undo (Doc:97-116, REVIEW:110-112).

### 10. §§3.3, 5.8-12 “wherever they fit”

**Checked.** TRK:29-38 puts BM17-19 before BM20. PUB-55 itself depends on BM18. TST:121-152 requires growth, protected photos, local crops, caption links, optional data and insert rollback. The poster requires moving artwork at step 7. The handout needs inserts. PRG:83 retains table growth and gaps. BM15 disappears into a numbering test. Step 9 tests two editions before step 11 supplies them. Step 8 already uses Magazine before the custom-first proof.

**Replace with** explicit BM15 and BM17-19 checkpoints before BM20, with earlier consumers tested against existing operations. Use custom data at step 8 and a separate compatibility fixture. Prove two candidate edition inputs at 9 and repeat on real saved editions at 11. Treat step 12 as qualification of the supplied files after the custom route works.

### 11. §§2.1-2.4, 4.6 “six names for one thing”

**Checked.** A creation default, a live shared definition, a parent page and a local choice do different jobs. Guide D5:456-464 rules shared working formats and exclusions. Parent artwork chains are provisional and may be any finite length. Studio:378,409,528 distinguishes shared change, variation, promotion and growth from the last occupied size. Brief:78-86,127-130 makes page size always win. A linked page can never inherit a later size under that rule. Brief:110's border-only conversion also lacks defaults for required margins, columns and furniture.

PageRole is protection and release authority, not a record of how each frame was placed (Document model.rs:167-188). Adding a photo can promote a generated page without making its other frames hand-placed.

**Replace with** a choice per field between copied initial value, ongoing link and explicit exception. Show two shared pages, one excluded foldout and a promoted continuation through change, reset and Undo. Decide whether a parent supplies artwork or setup defaults. Keep release authority independent of both.

### 12. §§2.1, 6.2 and 6.6 “a kind maps to a role”

**Checked.** This adds a second vocabulary. Guide:184-190 describes text meaning. Brief:39-43 offers only three sorts and an outline level. That cannot distinguish Body from Caption or cover all seven sorts at §2.4. D13 asks for a stable style link. The brief reaches it only through a kind. Two Dialogue paragraphs with different named styles cannot be expressed directly. The thirteen Formats fields omit composer, tracking and colour (Document model.rs:56-95, publication.rs:49-59,81-93). Brief Q1 cannot explain those choices.

**Replace with** separate decisions on semantic mapping and independent style assignment. Allow many kinds per meaning. Specify unknown meanings, heading levels and export mapping. Retain one semantic authority across draft, stored text and output. Test two kinds sharing a style and one kind with two styles. Reconcile the missing Style source field and whether it targets Piece or Original (Brief:50-58,91-99).

### 13. §§3.2, 4.10 and 4.15 “anything ... asks one resolver”

**Checked rules, judgement on boundary.** G5 is ruled. Guide:537-559 permits Studio and Placement to use Document. Plain types alone do not grant everyone access to its functions. Drawing goes through Door. D5 supports resolving owned facts in Document. It does not move catalogue selection, tool availability or package rules there. The breaker's scheme is executable behaviour, not another layer of defaults. BL:33-37,68-72,231-250 describes a plan, not evidence of today's second resolver or two production callers. CP:440 leaves scheme persistence open.

**Replace with** Document for inherited stored facts only. Hand revision-specific inputs to layout. Recompute for a proposed continuation or changed page side and verify against full layout (D12_NATIVE_LAYOUT_AND_SERIES_2026-12-18.md:7). Keep measured destinations with settlement. A footnote number is “never stored” (BRIEFS_RULING_SHEET.md:29). Calling every collector result a document value conflicts with C1 if it becomes an authored record (guide:195-196,683-684).

### 14. §5 “something that could not be done before it”

**Checked against specifications and existing controls.** These are discriminating tests I recommend. Existing coverage below is documented, not rerun.

| Step | What the test must distinguish |
|---|---|
| 0-1 | Review the actual changed definitions and trace one moved and one new decision. The existing 185 and a clean inventory are baseline evidence. Keep retired IDs and successors (CLEANUP_CONTRACTS.md:40). |
| 2 | Separate author defaults from invariants. Never let a format choose Issue version or waive legacy validation. PUB-11 says fewer than eight **or no story**, not exactly eight. PUB-62 distinguishes text and nontext. Try a valid nine-page legacy issue and an invalid seven-page one. |
| 3 | Change the inherited value behind an equal override, reset just that property, inspect every candidate and reject a missing requirement. A plain trial cannot prove panel, permissions or history (TST:79-82, FT:50). |
| 4-5 | A signed design and unchanged behaviour are valid review evidence. Add a hand conversion of a journal with history and name the callers that surrender each decision. PRG:91 forbids manufactured failures for pure moves. |
| 6 | Old page equality and copy/reopen already have controls (BM02:19-25). Add an actual shared style edit, one Undo and a cold paragraph (AD:250). Test the real frozen reader, not a rewritten one. |
| 7 | Studio already tests A4 snapshot reopen (D13_CONTRACTION_AND_MEASUREMENT_2026-12-18.md:31). Test actual desktop trim through print, one inch at 3,657,600 units, shared change and exclusion (AD:226,251). Add Cancel, bad import, retry, later Add, preview/export and separate format reuse (PROJECT_CREATION.md:9-10,20-25). Brief test 9 needs a continuation consumer. |
| 8 | Existing indent tests alone prove old behaviour. Vary one setting, cover reverse from 120, and remove the capture fallback. Before retiring PUB-40 compare 41 and 1 both ways and a reference at a wrap boundary (assembly.md:7,24, CL23_NUMBERING.md:7-11). |
| 9 | Test contraction, an authored photo, interrupted growth, a dangling destination and failure to settle (TST:121-131). |
| 10 | The script already prints stored lines. Change the Enter/Tab table, repeat in two views and reopen with the source absent. Schedule Order and its persistence before this test (script_format.js:40-59, Doc:467). |
| 11 | Change only edition or placement at the same content revision. Check hidden answers in exported text and links, not just preview. A stale-content check alone does not require editions. |
| 12-13 | Keep TST:170-201 including the injected dependency, CLI, recovery and combined build. Remove both supplied files and fixture fallback. Distinguish sample reproduction from an empty new Magazine. |
| 14 | Repeat after upgrade on two installations. A format-only trip tests neither rule limits nor script effects. Give each a separate test if approved. |

### 15. §§2, 4.7 and 7 “one vocabulary”

**Checked.** A already proposes one underlying file type (Doc:330,428). Its open question about separately sharing a page setup survives that choice. FT:41,46,139,145 uses section for publication content. “Change this section's style” is now ambiguous in the same panel. Guide:78-79 reserves breaker piece. Guide:102-106 already uses line breaking settings compatibly. I found no ruled sentence requiring the small word format for a style property. D5's working format and G5 still require explicit treatment. Update the table at guide:443 and S1:647 as well.

**Replace with** “format section” in full or simply “the styles in this format”. Keep setting and override, including an explicitly equal setting. Qualify story span versus formatting run and edition versus saved copy. Medium is harmless on the shelf. Preserve A's direction, binding side, authored line ends and reading-order cases in the trials (REVIEW:24-26). Six more files without the comic can miss hand placement entirely.

### 16. §§6.2-7, 6.10 “Others”

**Checked against vendor sources linked here.** [InDesign Export Tagging](https://helpx.adobe.com/content/dam/help/en/pdf/indesign_reference.pdf#page=315) maps styles to output tags. A CSS class need not convey a semantic role. [Final Draft](https://kb.finaldraft.com/hc/en-us/articles/27495373454740) and [Scrivener](https://www.literatureandlatte.com/downloads/scrivener-mac-user_manual-altcolour.pdf#page=87) support custom templates. [Typst](https://typst.app/docs/changelog/0.11.0/) supports template packages. [Word](https://support.microsoft.com/en-us/word/converting-documents-to-a-newer-format) can stay in compatibility mode. Its [AutoOpen](https://learn.microsoft.com/en-us/office/vba/word/concepts/customizing-word/auto-macros) is a specific mechanism, not the behaviour of every macro.

**Replace with** these narrow comparisons. Drop the every-major-version claim, the Figma library equivalence, unsupported usage and complaint rankings, and blanket claims about Pandoc and Final Draft. None decides Verity's file policy.

## The thirteen decisions

1. **Agree with a change.** Keep publication format and setting. Preserve D5 and clarify G5 explicitly.
2. **Disagree.** Split names from the role model, page inheritance and collector ownership.
3. **Agree with a change.** One file type and a shelf label. Decide separately whether a single setup can travel alone.
4. **Agree with a change.** Trial four visible levels. Decide precedence, duplicate sources and removal together with 8.
5. **Agree with a change.** Resolve stored project facts in Document. Keep external interpretation and layout results outside it.
6. **Disagree.** Keep one design after type. Vote separately on representation, version boundaries and fresh twin scope (AD:290,405).
7. **Agree with a change.** Convert valid alpha files without writing on open. Decide reflow, history and copy policy separately.
8. **Disagree.** Set edition precedence and ownership now. Defer the full editor.
9. **Agree with a change.** Keep both proofs. Include linked growth, a technical insert and the four-page then 25-page trial (NF:13-14).
10. **Disagree.** Separate inert exchange, package installation, house rules and the ruled alpha script and package cases.
11. **Agree.** Defer kits until reuse is demonstrated. Home tabs need no storage decision.
12. **Disagree.** Authorise isolated trials separately from baseline changes, BM work, New and S0.
13. **Agree.** W4 is already required (AGENT_ROSTER.md:109-110). Record this opinion and retain independent review of later briefs.

## What I could not open, run or check

I used the supplied worktree paper and local Doc copy. I did not verify the commit, private conversation, original Claude Doc, outside evidence archives or inventory hashes. I sampled the wider plans, reviews, register and Rust paths. I did not audit every caller or citation. I left mock alone. No Cargo, gate, inventory checker, conversion, editor or historical binary ran. No result here certifies current test status. I did not verify the remaining vendor analogies, including exact InDesign save prompts, or any usage statistics.

## What I tried that found nothing

I found no contrary language in PRG:23,50,57,62,113 or REPAIR_ARCHITECTURE.md:3,9,23 on the common engine, provisional status or separating responsibilities without new crates. TRK:5-11 and CLEANUP_TRACKER.md:3 support the reported pauses. I found no written release in the mapping programme or tracker. The earlier held CL23 report alone does not overturn the later tracker and follow-ups.

I checked the supplied vocabulary against guide §2 and WORDS.md, including docket and story at WORDS:916-924,1125-1132. I found no additional conflicting definition for medium, collector or page setup. F17:11, F18:42, SL:49 and NF:185 support the quoted narrower examples. I found no reason to rename Record's magazine API.

I ran only the permitted Node trial. It printed two scenes, with Mara and Tobin in the first, nobody in the second and one speech each. The same stored lines feed page, scene and cast output. That is useful evidence for the separation in §3. It exercises no file reader or save path.
