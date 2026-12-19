# Verity rebuild: code standard

**Draft 3, 2026-12-03.** The first draft was written blind. The second took in the two videos
the owner named (Kantan Coding: "3 More Laws of Writing Readable Code" and "Linus's Laws of
Writing Readable Code") and their comments. Rules changed or added because of them are
marked **(video)** or **(comments)**. It expands section 19 of the build guide. The original
draft is unruled. Subsequent owner rulings are marked below. Draft 3 applies six changes from an outside review (section 12).

The aim: a person who knows Rust but not Verity can open any file, read it top to bottom
once, and say what it does and why.

## 1. What a tool enforces

A rule a tool can check is never left to a reviewer.

| Tool | What it holds |
|---|---|
| `rustfmt`, settings kept in the repository | Layout. Line width 100. Stable options only. |
| `clippy`, one list in `[workspace.lints]` | Everything in section 2. A warning fails. |
| `rustc` lints | `missing_docs`, `unreachable_pub`, `unused`, `unsafe_code` (see the scope table). |
| `rustdoc` | Broken links between comments fail. |
| `cargo-deny` | Licences, known flaws, two versions of one crate. |
| `cargo-machete` | Outside code that is listed but not used. |
| `cargo-nextest` | Running tests side by side. |
| `cargo-mutants` | Planting faults automatically. It helps with guide rule X6 but does not satisfy it alone (section 2). |
| `typos` | Spelling in code and comments. |
| `rust-toolchain.toml`, `Cargo.lock` | One pinned compiler and one pinned set of outside code. |
| `.editorconfig`, `.gitattributes` | Line endings, UTF-8, final newline. |
| The parts test (guide H8) | Which part may use which. |
| Quick, Full and Deep (guide H9) | Rust code lines, file explanations and independent exceptions under section 7. |
| The map tool | File and function sizes, used-by lists, near-duplicate functions. |

Reference texts, in order of authority: this standard; the Rust API Guidelines for naming;
the official Rust Style Guide for layout.

## 2. Clippy: the lint list

- **Whole groups on:** `all`, and `pedantic` with a short written list of exceptions.
- **No hidden failure:** `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`,
  `indexing_slicing`.
- **No leftovers:** `dbg_macro`, `print_stdout`, `print_stderr`.
- **Number safety:** `as_conversions`, `arithmetic_side_effects`, `float_arithmetic` (per
  crate, as the guide's H3 says), `cast_possible_truncation`, `cast_sign_loss`.
- **Size and shape:** `too_many_lines` (60), `too_many_arguments` (4), `cognitive_complexity`,
  `excessive_nesting` (3). The line limit may be lifted for one function, with a written
  reason, when the function is long but flat (section 5).
- **Honest matches:** `wildcard_enum_match_arm`, so adding a variant forces every `match` on
  it to be visited.
- **Clear imports:** `wildcard_imports`.
- **Banned things, in `clippy.toml`:** `HashMap` and `HashSet` in the core; the system's
  `sin`, `cos` and the rest where doubles are strict.

Every `#[allow]` carries a one-line reason and is listed by the map tool.

**Where each rule applies.** Every crate in the workspace takes the shared list with
`[lints] workspace = true`. A crate that leaves this out fails the gate.

| Scope | Rules |
|---|---|
| Every crate | Formatting, the whole-group lints, no leftovers, clear imports, honest matches, size and shape. `unsafe_code` is set to `deny`. |
| The core | Also: no hidden failure, number safety, the banned collections. Each core crate adds `#![forbid(unsafe_code)]` at its top, which cannot be relaxed further down. |
| Shape work and the text engine | As the core, but `float_arithmetic` is allowed, and the system's `sin` and `cos` stay banned. |
| Drawing and the window | `unsafe_code` stays at `deny`, so one approved exception can be allowed in place, by ruling (guide H6). This is why the workspace level is `deny` and not `forbid`. |
| The command-line tool | One module owns everything written to the screen and is the only place the printing lints are allowed. The rest of the tool hands it text. |

**What satisfies guide rule X6.** Each part keeps a short list with three columns: the rule,
the fault that was planted, and the test that caught it. Every rule the part's tests cite
has at least one row. A fault from `cargo-mutants` counts when it is that fault. A clean
mutation run with no such list does not satisfy X6. For example, the row for X14 is a save
that throws away extension data it does not understand while the artwork still looks right.

## 3. Names

- Whole words from the guide's word list. No abbreviations beyond `id`, `min`, `max`.
- Types are nouns, functions are verbs, and a function that answers yes or no starts with
  `is_` or `has_`.
- Follow the API Guidelines for conversions: `as_` is free, `to_` costs something, `into_`
  consumes.
- The unit lives in the type, not the name: `Length`, `Angle`, `Ratio`, never `width_pt: i64`.
- A public parameter that picks a mode is a named enum, not a `bool`. A function that
  answers yes or no returns `bool`.
- No single-letter names except an index in a three-line loop.
- A name says what the thing really does. A function called `create_user` that is handed a
  finished user is misnamed. **(comments)**
- A constant is named for what it means, not for its value, and the name is kept short.
  A long, vague constant name is worse than the number. **(comments)**
- A constant is defined beside the one place that uses it, or in the part that owns the
  idea. **(comments)**

## 4. Types

- Make the wrong thing impossible to write. A value that has been checked gets its own type,
  so it is checked once.
- **Fields that must agree with each other are private, and the type is made only by a
  checked constructor.** `Ratio` is the model: its bottom is never zero and it is always in
  lowest terms, so no caller may set its two numbers directly.
- **Fields that simply belong together, where every combination is valid, are public** and
  the type is written out as a struct literal.
- No `Default` on a type where a default would be a silent decision.
- No interior mutability (`Cell`, `RefCell`, `Mutex`) in the core without a ruling.
  - **Owner ruling, 2026-12-15.** Door may use a per-member `OnceLock` for a borrowed
    project write derived entirely from immutable earlier and new values. Its presence
    must not affect equality, admission, replay or saved bytes. No other use of
    interior mutability is covered by this exception.
- No global state.
- Derive `Debug` on everything; derive `Clone`, `Eq`, `Ord` only where they mean something.

## 5. Functions

- One job, and at most four parameters.
- **Nesting is the real limit:** at most three levels. Deep indentation is the warning that a
  function is doing too much. **(video)**
- **Allowed length shrinks as complexity grows.** The default is 60 lines. A long but flat
  function, such as one `match` with many simple arms, may be longer. A tangled one should
  be far shorter. **(video)**
- **Do not split a function only to make it shorter.** A helper exists because it is used
  twice or because it is a real idea with a name. Thirty lines read in order beat ten
  helpers the reader must chase. **(comments)**
- **More than four parameters become one struct with named fields,** written out as a struct
  literal at the call, because the caller can read it directly. If the fields must agree
  with each other, use a checked constructor (section 4). A builder needs a ruling.
  **(comments, against the video)**
- Two parameters of the same plain type are a swap waiting to happen. Give them their own
  types (section 3). **(video)**
- Guard clauses first, then the main path, unindented. **(comments)**
- Conditions are written in the positive. No `if !is_not_ready`. **(comments)**
- Where branches differ only in data, use a table of data, not a chain of branches.
  **(comments)**
- An iterator chain longer than four steps is split, and the middle is given a name.
- No generic parameter until two real callers need it. No trait until there is a seam.
- No macros of our own without a ruling. They hide code from the reader and from the maps.
- No `async` in the core.
- A function returns a value or an error. It does not log and carry on.

## 6. Errors

- One error enum per crate, written by hand, each variant naming its cause in plain words.
- No `anyhow`, no `Box<dyn Error>`, no string errors in the core.
- `let _ =` on a result is forbidden. A result is used or returned.
- `#[must_use]` on anything that reports a loss, such as a named rounding.
- **A message a user can see is never broken across lines in the source,** even past the
  line width, so that searching the code for the words on screen finds it. **(video)**
- **Every refusal also has a short fixed name,** so it can be found without its wording.
  **(comments)**

## 7. Files and modules

**H9, ruled 2026-12-18.** Keep one subject per file. Aim for 400 code lines.
Split by responsibility when that makes a change easier to follow. Keep a single
cohesive operation together when a split would hide its invariants. Preserve useful
names, spacing, explanations and tests.

| Rust code lines | Quick, Full and Deep |
| --- | --- |
| Below 400 | No length message. Reviewers still check the subject. |
| 400–500 | Warn and continue. Review the file's scope. |
| 501–700 | Require a written explanation in the header. Warn and continue if present. |
| Above 700 | Also require an [independently reviewed exception](H9_REVIEWS.md) covering this path and size. Warn and continue if both requirements pass. |

A missing requirement fails the gate. The length warning is advisory. Compiler and
Clippy warnings still fail. Put the reason among the opening line comments, before
any Rust code or block comment. Explain what a split would make harder to check.

```rust
// H9 reason: Read the encoder and decoder together to compare field order.
```

The gate counts each nonblank line with Rust code once, including attributes, braces,
test code and nonblank lines inside multiline literals. A trailing comment adds no
line. Lines containing only ordinary comments, documentation or nested block comments
are free. The file map continues to report physical lines for navigation.

Keep large, purely textual test tables in `.cases` fixtures with one row per example.
Load them with `include_str!` so edits rebuild the tests. Review their coverage and
readability separately. They appear in the file map and receive the line-ending check.
Rust fixtures, test helpers and assertions follow the same H9 rules as production.
The 60-line function rule in section 5 and the change guidance in section 10 still apply.
Earlier plans describing a 400-line file ceiling refer to the previous rule.

- Order inside a file: the file's comment; public types; public functions; private helpers.
- Tests live in the crate's one test program, not inside source files.
- `pub(crate)` unless something outside the crate uses it.
- No re-export mazes. A thing is imported from where it is defined.
- At most two levels of module below the crate.

## 8. Comments

There are three kinds of comment, and only these three.

- **The file's opening comment** says what the file is for, where it fits in the larger
  picture, and what uses it. Nothing else can carry that. **(comments)**
- **The comment on an item** says what it does and what it promises: its effects, what it
  returns, how it can fail, what it rounds, and its used-by list. A reader should not have
  to read the body to learn these. It also gives a second witness when hunting a fault: the
  code says what happens, the comment says what was meant. The owner writes or rewrites
  these. **(comments)**
- **A comment inside a body** says why, never how. If the how needs explaining, the code is
  rewritten until it does not. **(video)**
- The one exception: a method that is hard in itself, such as taking a matrix apart, gets a
  short account of the idea and where it comes from. It never repeats the code line by line.
  **(comments)**
- A comment that only restates the line below it is deleted. Such comments are the ones
  that go stale and mislead. **(video)**
- No commented-out code, no to-do notes, no history ("used to be...").
- Numbers are written to be read: `50_800`.
- A number gets a name when the reader needs to know why that value was chosen.
  `UNITS_PER_POINT` earns its name. The `2` and `4` in a test that `ratio(2, 4)` equals
  `ratio(1, 2)` stay on the page.

## 9. Against the habits of machine-written code

- No code "for later". An unused parameter, option or variant is deleted.
- No wrapper that only passes its arguments on.
- No second helper that does what an existing one does under a new name.
- No defensive check for something the type already rules out.
- Private code is deleted, not deprecated.
- **Anything published is different:** a field in the save file, a package interface, a
  command-line option, a refusal's fixed name. It may have users outside the repository, so
  an empty used-by list does not show it is safe to remove. Changing or removing one needs a
  ruling on compatibility. Verity's promise that an older document or package can come back
  depends on this.
- Fewer, plainer lines beat clever ones. If a reviewer has to stop and work it out, it is
  rewritten.

## 10. Changes

- One purpose per commit, and the message says why.
- A formatting change is never mixed with a change in behaviour.
- A change that needs more than about 400 changed lines is split.

## 11. What the videos and their comments changed

- **Added:** user-visible messages kept on one line; allowed length tied to complexity;
  positive conditions; tables of data over chains of branches; the three kinds of comment.
- **Softened:** the flat 60-line limit. The most-liked objection in the comments was that
  splitting for its own sake scatters the logic and makes code harder to follow.
- **Rejected from the videos:** the builder pattern for many parameters, which the comments
  argued against almost with one voice, and eight-wide tab indentation, because `rustfmt`
  settles layout for Rust and nobody should fight it. The point behind the tabs advice, that
  deep nesting is the fault, is kept.
- **Left alone:** tabs against spaces. `rustfmt` decides.
- **Not in the videos at all:** enforcement by tools, the lint list, types that make mistakes
  impossible, errors, modules, and the rules against machine-written habits. Those stand
  from the blind draft.

## 12. What the outside review changed

1. Deleting freely is limited to private code. Published things need a compatibility ruling.
2. The ban on `bool` covers only parameters that pick a mode. Yes-or-no functions return `bool`.
3. Types with fields that must agree use a checked constructor. The claim that a builder
   cannot enforce required fields was wrong and is removed.
4. Each lint now has a stated scope, every crate must inherit the shared list, and
   `unsafe_code` is `deny` at the workspace so the drawing crate can hold one approved exception.
5. Rule X6 is satisfied by a list of rule, fault and catching test, not by a mutation run alone.
6. A number is named when its value needs explaining, not merely because it is not 0 or 1.

All the tools named in section 1 were installed and run on the pinned compiler on
2026-12-03, on the owner's word. Quick runs `typos`. Full adds `cargo-nextest`,
`cargo-machete` and `cargo-deny`'s licence, ban and source checks. Deep adds `cargo-deny`'s
known-flaws check, which needs the network, and `cargo-mutants`, which plants faults only in
the code changed since `main` (ruled 2026-12-04).
