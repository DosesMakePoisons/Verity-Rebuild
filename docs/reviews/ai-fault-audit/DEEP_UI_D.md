# DEEP_UI_D: Stage 2 deep system and correctness audit, desktop book/data/save side

## Run record

| Item | Value |
| --- | --- |
| Stage | 2 (deep system and correctness audit) |
| Slice | DEEP_UI_D (desktop/src/book.rs and desktop/src/book/{assets, library, native, navigation, overflow, pages, studio, threads, verification, workspace} with listed children) |
| Model requested | `opus` |
| Effort | `high` |
| Model self-reported | claude-opus-5-5 (Opus 5.5) |
| Date | 2026-12-18 |
| Method | static reading only; nothing compiled, built, tested or run; no git; no network |

Stage 2 was specified for Opus 5.5 at high effort. This worker was started with model `opus`, effort `high`; the selector shows no version number.

## Files inspected

Read in full (all 18 files in the slice):

- desktop/src/book.rs (1146 lines)
- desktop/src/book/assets.rs (309)
- desktop/src/book/assets/panel.rs (240)
- desktop/src/book/assets/read.ps1 (34; read as text only, not run)
- desktop/src/book/library.rs (500)
- desktop/src/book/native.rs (616)
- desktop/src/book/native/history.rs (229)
- desktop/src/book/native/ownership.rs (188)
- desktop/src/book/navigation.rs (289)
- desktop/src/book/overflow.rs (350)
- desktop/src/book/pages.rs (394)
- desktop/src/book/studio.rs (589)
- desktop/src/book/threads.rs (501)
- desktop/src/book/tideline-links.json (140)
- desktop/src/book/verification.rs (333)
- desktop/src/book/workspace.rs (800)
- desktop/src/book/workspace/search.rs (358)
- desktop/src/book/workspace/search/catalog.rs (236)

Read in part: none of the slice files.

Assigned but not read: none.

Other files opened (only to follow a call or a rule):

- /tmp/audit_work/briefs/COMMON.md, /tmp/audit_work/briefs/STAGE2_DEEP.md, /tmp/audit_work/slices/DEEP_UI_D.txt, /tmp/audit_work/slices/DESKTOP_TEST_MODULES.txt
- docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md (full); docs/CODE_STANDARD.md L89-192; docs/BUILD_GUIDE.md L196-216, L398-459, L625-645; maps/ARCHITECTURE.md; desktop/README.md (full)
- desktop/src/main.rs L241-265, L505-534, L630-693, L915-945
- desktop/src/editor/history.rs (full); desktop/src/editor/publication.rs L250-359; desktop/src/editor/editing.rs L115-159; desktop/src/editor/binding.rs L1-40
- desktop/src/book/object.rs L1-83; desktop/src/book/art.rs L1-299; desktop/src/book/docks/paint.rs (full); desktop/src/book/fields.rs L60-99, L239-269; desktop/src/book/transform.rs L94-140, L255-284
- crates/record/src/publication_session.rs (full); crates/record/src/append_io.rs L37-61
- crates/document/src/story/session.rs L55-94; crates/document/src/document.rs (struct definition); crates/door/src/story/editing.rs L57-82, L138-150; crates/studio/src/lib.rs L66-115

desktop/tideline.json (487 KB) was not opened, as instructed.

## Findings

### B7 pass-through layer soup

### [DEEP_UI_D-01] Two import entry points and render_page only forward to the next layer
- Category: B7
- Severity: Low
- Surface: Private
- Location: desktop/src/book.rs:L410-L415 (`Book::import`, `Book::import_named`); desktop/src/book.rs:L464-L472 (`Book::render_page`)
- What the code does (read): `import` calls `import_named(data, "Embedded image")`, which calls `import_photo(data, Photo::new(name))`. `render_page` calls `paint_page(self, e, (v, out), (number, interaction, false))?` and returns `Ok(())`. A grep across desktop/src found `import` used only from desktop/src/book/verification.rs:233.
- Why it is a fault: code standard section 9 forbids pass-through wrappers; each layer adds a name to learn and nothing else.
- Human-idiomatic alternative: callers build the `Photo` and call `import_photo` directly; the one paint caller calls `paint_page` with the flag.
- Verification hint: remove the two forwarding methods and confirm every call site still names one function that does work.

### B8 shadow state instead of derived state

### [DEEP_UI_D-02] `dirty` is stored although it is derived, and is written directly from outside publish
- Category: B8
- Severity: Low
- Surface: Private
- Location: desktop/src/book.rs:L113 (`Book::dirty`), recomputed at desktop/src/book.rs:L291 (`Book::publish`)
- What the code does (read): `publish` sets `self.dirty = self.history_dirty || self.saved_pages != self.doc.pages`. Separately desktop/src/book/threads.rs:L261-L262 (`insert_link`) sets `b.history_dirty = true; b.dirty = true;` by hand, and `mark_saved` (book.rs L298-L302) clears it. The pages themselves are held in `doc.pages`, `art.observed` (art.rs L55), `saved_pages` and the preview cache, and the per-page vectors `doc.pages`, `art.observed`, `previews` and the per-story vectors `doc.stories`, `editors` are kept the same length by hand in at least four places: book.rs L403-L405, pages.rs L191-L195, overflow.rs L138-L142 and the rollback at overflow.rs L93-L99.
- Why it is a fault: the unsaved-changes flag can disagree with the facts it summarises between a direct write and the next publish, and every new path that adds a page or story must remember to grow five vectors in step (build guide E1, each fact held in one place).
- Human-idiomatic alternative: compute `is_dirty()` from `history_dirty` and the saved-pages comparison when asked; hold per-page data in one record per page so growth and rollback touch one vector.
- Verification hint: add a page-creating path that forgets `previews.push(None)`; nothing refuses it until an index panics during paint.

### B9 boolean soup instead of state machines or enums

### [DEEP_UI_D-03] Save target is spread over `file`, `journal`, `writer`, `disk_hash` and `last_bytes`
- Category: B9
- Severity: Low
- Surface: Private
- Location: desktop/src/book.rs:L111-L114, L128-L129 (fields of `Book`)
- What the code does (read): whether the next save appends to a journal, rewrites a legacy file, or needs a dialog is decided by the combination of `journal: bool`, `writer: Option<RecordSession>`, `file: Option<PathBuf>`, `disk_hash` and `last_bytes`. `write` (L303-L350) tests `same && self.journal`, then later sets `self.writer = None; self.journal = true;` on the full-rewrite path.
- Why it is a fault: several combinations (for example `journal == true`, `file == None`) have no meaning, and nothing in the type stops them; the reader must reconstruct the state machine from `write`, `claim_writer` and `load`.
- Human-idiomatic alternative: one enum such as Unsaved, Legacy(path, hash), Journal(path, session, hash) owned by the book.
- Verification hint: list every assignment to these five fields and check each resulting combination against the save branch it selects.

### B10 inverted hourglass splitting

None found. Files inspected: all 18 slice files. `Book::write` (book.rs L303-L350) and `Book::load` (L152-L256) are long and mixed, which is noted under Incidental observations, but neither is an inverted-hourglass split.

### B11 suboptimal primitives and hot-path waste

### [DEEP_UI_D-04] Generated and contents frames are re-typeset on every repaint, including caret blinks
- Category: B11
- Severity: Medium
- Surface: Private
- Location: desktop/src/book.rs:L969-L988 (`paint_page`, the `generated` binding)
- What the code does (read): for each story drawn, `paint_page` calls `book.styled_live(i, e)`, `book.live_inline(i, e)` or `book.field(i)` on every paint. `field` (navigation.rs L124-L153) builds a fresh `Editor` through `self.live.editor(...)`; for Contents and Continue roles it first calls `resolve` (fields.rs L248) then `partition` (threads.rs L344) then `flow` (threads.rs L316-L343), which for every frame in the contents chain runs `capacity` (threads.rs L298-L315), a binary search that clones the text and calls `Editor::restore` on each probe. `styled_live` (library.rs L168) and the shared projection (threads.rs L179) also build editors. Repaints are requested by the caret blink timer (main.rs L650-L664) and by input; no cache holds the generated editors (only thumbnails are cached).
- Why it is a fault: a contents page costs about log2(n) full typesets per chained frame, per visible page, per blink, while nothing has changed; on a long issue this is visible latency for an idle caret.
- Human-idiomatic alternative: compute generated text once per publish (or when its inputs' revision changes) and keep the resulting editor in a cache keyed by story, invalidated where `live.invalidate` already runs.
- Verification hint: open an issue with a contents page listing several dozen headings and a Continue frame, leave the caret blinking, and count `Editor::restore` calls per second.

### [DEEP_UI_D-05] Every input event deep-compares all pages twice
- Category: B11
- Severity: Low
- Surface: Private
- Location: desktop/src/book.rs:L284-L291 (`Book::publish`)
- What the code does (read): `App::input` (main.rs L517-L525) calls `b.publish(&self.editor)` after every routed event, including pointer moves. `publish` calls `art.capture`, which starts with `pages == self.observed` (art.rs L55), and then evaluates `self.saved_pages != self.doc.pages`. Pages carry their objects, fields and insert models.
- Why it is a fault: two full structural comparisons of every page per mouse move is work proportional to the whole issue for an event that usually changes nothing.
- Human-idiomatic alternative: bump a page revision counter where pages are mutated and compare counters.
- Verification hint: profile pointer motion over a 40-page issue with large inserted tables.

### B12 boundary re-conversion

### [DEEP_UI_D-06] Embedded images cross raw and base64 three times, and every save decodes all of them
- Category: B12
- Severity: Medium
- Surface: Private
- Location: desktop/src/book/native.rs:L393-L395 (`Live::parts`)
- What the code does (read): the native file stores raw asset bytes in parts. `unpack` re-encodes each one to base64 (native.rs L433-L439) because `Issue.assets` is `BTreeMap<String, String>` (book.rs L100); `load` immediately base64-decodes each again to build the image (book.rs L183-L187); `import_photo` stores `STANDARD.encode(data)` (book.rs L445). On every save `Live::parts` runs `STANDARD.decode(value)` for every asset to rebuild the raw parts, and the record session then compares every part with the previous one (crates/record/src/publication_session.rs, read).
- Why it is a fault: the bytes have one meaning (the file's raw image) but are held as a third-larger text copy alongside the decoded `RgbaImage`, and each save pays a decode of all assets even when none changed; cost grows with every photo in the issue (C14-adjacent).
- Human-idiomatic alternative: keep asset bytes as `Vec<u8>` (or a shared buffer) from unpack to parts; convert to base64 only at the JSON template boundary that needs it.
- Verification hint: save an issue containing twenty 5 MB photos after a one-character edit and measure time and peak memory in `Live::parts`.

### C13 atomicity, durability and partial failure

### [DEEP_UI_D-07] Full-rewrite save leaves the temp file behind on failure and replaces `.bak` before the new file is in place
- Category: C13
- Severity: Low
- Surface: Private
- Location: desktop/src/book.rs:L328-L342 (`Book::write`, full-rewrite branch)
- What the code does (read): creates `path.{uid}.tmp` with `create_new`, writes and `sync_all`s it, reads it back and compares, then, if `path` exists, `fs::copy(path, path.bak)`, then `fs::rename(temp, path)`. Any `?` after L330 returns without removing the temp file. The `.bak` copy is neither synced nor verified, and the directory is not synced after the rename.
- State at each step (read and inferred): before L337 the old file and old `.bak` are intact and a complete temp file exists. After L337-L341 the old `.bak` has been overwritten by the current file. If L342 fails (for example the target is locked by another process on Windows, inferred), the user is told the save failed, the temp file stays on disk under a generated name, and `.bak` no longer holds what it held before. Example: the user opened `X.v11.bak` after the primary was damaged, then saved as `X.v11`; the damaged primary is copied over the `.bak` before the rename. The in-memory book and the temp file still hold the data, so nothing is lost while the program runs.
- Why it is a fault: build guide R9 asks that a document never be stranded; a failed save should leave the disk as it was and tidy its own scratch file.
- Human-idiomatic alternative: on any error after creating the temp file, remove it; rotate the backup only after the rename succeeds (or rename the old file to `.bak` and then rename the temp into place), and sync the directory.
- Verification hint: hold `X.v11` open with a deny-write share on Windows, save as `X.v11`, and inspect the folder and `.bak` contents afterwards.

### [DEEP_UI_D-08] Inserting a page reference types the label before the step that can refuse
- Category: C13
- Severity: Low
- Surface: Private
- Location: desktop/src/book/threads.rs:L233-L252 (`App::insert_link`)
- What the code does (read): `self.editor.edit(Command::Text(&label))?` and `self.sync_page(slot)?` insert "See page N" into the story first; then the origin lookup can fail with "Missing reference origin" (L242) or "Reference changed during insertion" (L252). On that error the function returns before `b.inline.push(...)`, so the label stays in the story as plain text with no link record.
- Why it is a fault: the action is one user step (R7) but its failure leaves half of it applied; the text will not renumber when pages move. Whether the two error arms are reachable in practice was not established (inferred rare).
- Human-idiomatic alternative: compute the origin before editing, or undo the inserted text on the error path.
- Verification hint: force `cursor_source` to land at a paragraph whose origins end before the caret and run Insert reference.

### C14 unbounded work and missing limits

### [DEEP_UI_D-09] Text undo history is unbounded and every step is persisted as a full story publication
- Category: C14
- Severity: Medium
- Surface: Private
- Location: desktop/src/book/native.rs:L204-L212 (`History::update`)
- What the code does (read): the editor's undo stack grows on every recorded step with no cap (desktop/src/editor/history.rs L9-L14, `record` pushes to `self.undo`), and the document session pushes the whole previous draft to `past` on every accepted edit (crates/document/src/story/session.rs L74-L76). `History::update` truncates the stored list to the cached length and extends it with `encode_stack`, which turns each new step into a complete VPUB publication of that story padded to at least eight empty pages, base64-encoded (native.rs L511-L541). `Live::parts` stores the whole past and future lists for every story on every save (native.rs L410-L419). On load each saved step is decoded and re-typeset with `Editor::restore_bound` (book.rs L863-L865 into editor/history.rs L123-L145).
- Why it is a fault: file size, save time and open time grow with every edit ever made to a story, without a limit or a pruning rule; a long editing life makes the file slow to open, which R9 and the parts table's "document never stranded" intent do not allow.
- Human-idiomatic alternative: cap the persisted history (by step count or bytes) with an explicit floor, store steps as deltas against the current story, and restore them lazily on first undo.
- Verification hint: make 5,000 single-character edits in one story, saving periodically, and measure file size and open time.

### [DEEP_UI_D-10] File dialogs block the window thread with no timeout
- Category: C14
- Severity: Low
- Surface: Private
- Location: desktop/src/book.rs:L579-L582 (`dialog`)
- What the code does (read): starts `powershell.exe -NoProfile -STA -Command <script>` and waits with `.output()` on the event-loop thread. No timeout is set.
- Why it is a fault: while PowerShell starts (or if it hangs, for example under a slow profile-independent policy check, inferred), the main window does not repaint or respond to close.
- Human-idiomatic alternative: use a native dialog crate on the UI thread, or run the child on a worker and poll it from the event loop with a deadline.
- Verification hint: replace powershell.exe on PATH order with a process that sleeps, open the Open dialog, and try to move or close the main window.

### C15 semantic and edge-case drift

### [DEEP_UI_D-11] A missing page sequence defaults to pages 0 to 7 whatever the page count
- Category: C15
- Severity: Low
- Surface: Private
- Location: desktop/src/book/pages.rs:L11-L18 (`impl Default for Sequence`)
- What the code does (read): `Sequence::default()` is `pages: (0..8).collect()`. `initial` (pages.rs L58-L61) and `sequence` (L156-L158) use it whenever `pages[0].sequence` is `None`; `validate` (L43-L57) returns `Ok` immediately when there is no sequence. `load` accepts any `pages.len() >= 8` (book.rs L178). `rank` returns `unwrap_or(0)` (overflow.rs L42-L44), so a page outside the order is numbered as page 1.
- Why it is a fault: a file with more than eight manual pages and no stored sequence opens with the extra pages silently outside the reading order and misnumbered, instead of being refused or repaired and reported (R9, R10). This program appears always to store a sequence once pages are added (pages.rs L136-L138, read), so reachability is through older or hand-made files (inferred).
- Human-idiomatic alternative: derive the default from the manual page count, or refuse a file whose page count and sequence disagree.
- Verification hint: open a native file with ten manual pages and no `sequence` field, and look at the navigator and page numbers.

### C16 boundary and trust checks

### [DEEP_UI_D-12] A failed dialog shows PowerShell's raw stderr as the error message
- Category: C16
- Severity: Low
- Surface: Private
- Location: desktop/src/book.rs:L583-L585 (`dialog`)
- What the code does (read): when the child exits non-zero, `dialog` returns `String::from_utf8_lossy(&res.stderr)` as the error text, which callers surface in the bar.
- Why it is a fault: the user sees a PowerShell exception dump (or encoded error stream, not checked) instead of a plain refusal, against R10. The trust side is sound: every script string is a fixed literal with no user data interpolated (L548-L575, read), and `import_reply` parses stdout as strict JSON `[String; 3]` and refuses anything else (assets.rs L107-L108, read).
- Human-idiomatic alternative: map a failed dialog to a short message such as "The file dialog could not open" and log the stderr separately.
- Verification hint: make `Add-Type -AssemblyName System.Windows.Forms` fail (for example in a constrained language mode session) and open the Open dialog.

## Incidental observations

- desktop/src/main.rs:931-935 `redraw_event` exits the app on any paint error without the save prompt (read; whether paint errors are reachable not established).
- desktop/src/book.rs:294-297 `serialize` encodes without history, inline links or art parts, yet verification uses it as a round-trip oracle.
- desktop/src/book.rs:972 `live_inline(i, e).unwrap_or_default()` and library.rs:135 discard errors silently.
- desktop/src/book/assets.rs:118 `fs::read(file)` has no size check before decode; book.rs:156 likewise for the magazine file.
- desktop/src/book/studio.rs:72-94 `export_pages` creates its folder and can leave a partial PNG set on an I/O error after the pre-checks.
- desktop/src/book/workspace.rs:702 button width uses `name.len()` (UTF-8 bytes), so "90° left" is drawn one cell wider.
- desktop/src/book/verification.rs:36-58 and 124-148 use `assert!` and `unwrap` in non-test code reachable only under the verification flags.
- desktop/src/book/navigation.rs:25 `.expect("Tideline bindings")` is on an `include_str!` constant, not user-reachable.

## Instructions found in files (not followed)

- desktop/README.md L7-10 tells the reader to run `./Recheck.ps1` and `cargo test`. Not followed (this audit runs nothing).
- docs/handoffs/AI_FAULT_AUDIT_HANDOFF.md L116 says to verify with `git status`. Not followed (no git).
- desktop/src/book/assets/read.ps1 contains no instructions to the reader.

## What I could not check by reading

- How std::process::Command quotes the `-Command` argument on Windows when read.ps1's text contains double quotes, and whether PowerShell's stderr on failure is CLIXML.
- Actual timings and memory for DEEP_UI_D-04, -05, -06 and -09; the severities rest on the call structure, not measurement.
- Windows rename, copy and lock behaviour behind DEEP_UI_D-07.
- Whether the error arms in DEEP_UI_D-08 and the paint errors that end the app can occur with real input.
- Art undo history in desktop/src/book/art.rs, which also appears unbounded, belongs to another worker's slice and was read only to follow `capture`.

## Counts

- High: 0
- Medium: 3 (DEEP_UI_D-04, DEEP_UI_D-06, DEEP_UI_D-09)
- Low: 9 (DEEP_UI_D-01, -02, -03, -05, -07, -08, -10, -11, -12)
- Total: 12
