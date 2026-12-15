# Finding check: S1, S2, S3 of the Document foundation review

Checked against the packet copy (SHA256 of every src file matches SHA256SUMS.txt). Rule text is
from requirements/CODE_STANDARD.md (draft 3) and requirements/BUILD_GUIDE.md. Nothing was built
or run apart from reading, grep and sha256sum; clippy was not run.

## S1 - CONFIRMED, narrowed. Severity: standard (minor); drop "published" from the title.

Rule text:
- Std s5: "More than four parameters become one struct with named fields, written out as a struct
  literal at the call" and "Two parameters of the same plain type are a swap waiting to happen.
  Give them their own types (section 3)."
- Std s4: "Fields that simply belong together, where every combination is valid, are public and
  the type is written out as a struct literal."
- Std s9: "Anything published is different: a field in the save file, a package interface, ...
  Changing or removing one needs a ruling on compatibility."

Lines that hold:
- replay.rs:24 `Own(Identity, Own, Own)` and replay.rs:26
  `List(Identity, u8, usize, Vec<Identity>, Vec<Identity>)`: exact. Write is public (lib.rs:25
  `pub use replay::{Direction, ReplayError, Write}`).
- replay.rs:71-74 binds `(id, a, b)` / `(id, b, a)` and `(id, n, p, a, b)` / `(id, n, p, b, a)`:
  exact. The swap is deliberate (Backward exchanges earlier and new) and correct.
- Why s5 reaches it: in Rust a tuple variant is a constructor function, so `Write::List` is a
  five-argument function; clippy's too_many_arguments (threshold 4, clippy.toml) does not see it.
  Construction sites are positional: change.rs:161, 177, 197, 211-212; formats.rs:223.

Attempts to disprove, and what they leave:
- Literal scope: s5 speaks of "parameters" under "Functions"; nothing in the standard exempts or
  names enum variants. The finding rests on the constructor reading plus s4. An owner could rule
  the other way; no such ruling is in the packet.
- "Same plain type": Own and Vec<Identity> are not plain types in the s3/s5 sense (the examples
  are i64-like). That leg is weak as worded; the real point is that earlier and new have one type
  and a swap compiles. u8 and usize differ, so a typed variable cannot be swapped into the other
  slot; only literals could be.
- Impact: a swapped Own or List write is refused at replay (replay.rs:106 checks row.own ==
  before; replay.rs:126 checks the run equals before), and apply goes through replay, so a swap
  fails safe as does_not_fit rather than corrupting state.
- s9 leg does not hold yet: DOCUMENT_FIELDS.md line 3 says "Record owns publication of the
  complete E1 format" and "The trial's private encodings do not define the save format". Write
  is a crate interface, not yet a saved field; "package interface" in s9 is not shown to mean a
  Rust crate's public types. The reviewer's own note ("before Record publishes E1") is the right
  framing: settle it before E1, not a breach now.
- The positional form comes from the builder's own plan (DOCUMENT_PLAN.md line 36: "Own(identity,
  earlier group, new group), or List(identity, list number, zero-based place, earlier run, new
  run)"). The brief (Gen 4, DOCUMENT_BRIEF.md 1222-1226) lists the contents but not a positional
  Rust form. No owner approval of the plan's Rust shape is in the packet.

## S2 - CONFIRMED, with one wrong citation. Severity: standard (minor) stands.

Rule text: Std s3: "No single-letter names except an index in a three-line loop." Also s3:
"Whole words from the guide's word list. No abbreviations beyond id, min, max." No exception for
closures, match bindings or short scopes.

Lines that hold:
- model.rs:234 `Self::Page(p)` (used in the guard on the same line).
- model.rs:267 `let f = &style.formats;` (used through line 275).
- model.rs:292-294 `a`, `b` in three match arms.
- replay.rs:71-74 `n`, `p`, `a`, `b`.
- Closures: `c` at model.rs:201, 214, 225; `x` at model.rs:275; `e` at formats.rs:197.

Line that does not hold:
- validation.rs:231 is `Self::InTwoLists => {` inside Broken::sentence; no `r` there. `r` is at
  validation.rs:99 and 108 (closures), with `p` at validation.rs:103.

Uncited instances of the same kind: change.rs:141 `d`; change.rs:166 and document.rs:45 `e`.
validation.rs:118 `i` is a loop index but the loop spans five lines (118-122); borderline, not
cited.

Tool note: clippy pedantic (many_single_char_names) is on but its default threshold is not
reached by these; I did not run clippy, so I do not state its result.

## S3 - CONFIRMED for the used-by lists; the "some lack failure behaviour" leg is DISPROVED as
## worded. Most cited line ranges are wrong. Severity: standard (minor) stands.

Rule text:
- Std s8: "The comment on an item says what it does and what it promises: its effects, what it
  returns, how it can fail, what it rounds, and its used-by list."
- Guide H11 (ruled): "Every public item has a comment and a used-by list. The owner writes or
  rewrites the comments. A tool checks the used-by lists are true."
- "The owner writes or rewrites" does not waive the list's presence. No tool checks it yet:
  candidate/xtask/src/maps.rs:5-6 says "the check that used-by lists are true is not built yet".

Used-by missing on public functions (holds):
- document.rs:17-21 new, 54-55 snapshot, 64-68 open, 87-88 row, 92-93 dockets, 99-100 pages
  (the reviewer's 87-100 covers the last three).
- formats.rs:8-20 page_format and page_definition.
- change.rs:54-58 apply (the reviewer's change.rs:165-169 is the body of private fn insert, not a
  public item comment).
- refusal.rs:61-114 part, name, thing, limit, sentence (the reviewer's refusal.rs:178-231 does not
  exist; the file has 141 lines).
- validation.rs:197-219 Broken::name and Broken::sentence (the reviewer's validation.rs:329-351
  does not exist; the file has 270 lines. The same mismatch affects D1/D2/D4/D6 citations of
  validation.rs:205-390, outside this check).
- Uncited: replay.rs:39-43 Document::replay.
- The convention is in use elsewhere in the same crate: identity.rs:31, 42, 54, 65, 76, 86 carry
  item-level "Used by:" lines; so do the repository's xtask files. Files carry only a file-level
  "Used by:" (s8's first kind), which does not stand in for the item list.

Failure behaviour (does not hold as worded):
- Every cited fallible function has an "# Errors" section: document.rs:19-20 new, 66-67 open,
  formats.rs:10-11 and 18-19, change.rs:56-57 apply, replay.rs:41-42. The rest (snapshot, row,
  dockets, pages, Refusal/Broken accessors) return no error, so there is no failure to state.
  The reviewer names no function that lacks it. At most some Errors text is vague (apply does not
  name does_not_fit or identities_used_up; new does not say which refusal wins), which is a
  quality point, not an absent statement.
