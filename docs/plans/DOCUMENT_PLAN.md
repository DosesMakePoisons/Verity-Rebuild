# Document public interface for the first non-text build

The owner requested the first Document build for decisions 1, 2, 8 and 9a. The interface below is the contract for this slice of `verity-document` in `crates/document`. Record owns files, seals, blob bytes and history. Door owns the selection. Document accepts explicit targets and returns checked changes. See [saved fields](DOCUMENT_FIELDS.md) and [ordered tasks](DOCUMENT_TASKS.md).

## Identity and allocation

```rust
Identity::PROJECT                     // Identity(0)
Identity::STARTING_DOCKET             // Identity(1)
Identity::BASE_STYLE                  // Identity(2)
Identity::new(value: u64) -> Option<Identity>
Identity::value(self) -> u64
IdentityCounter::START                // after creation of the three initial entries
IdentityCounter::from_saved(value: u64) -> Option<IdentityCounter>
IdentityCounter::value(self) -> u64
IdentityCounter::reserve(self, count: u64) -> Result<IdentityCounter, Refusal>
IdentityCounter::including(self, made: Identity) -> IdentityCounter
```

The counter is the largest spent identity. Reserve the entire count on a candidate before assigning consecutive identities in Idn 8 order. Publish that candidate only upon success. Zero requested identities leave the counter alone. Range is inclusive through 9,007,199,254,740,991. Decode failure yields no typed value so a snapshot reader can collect every finding from raw rows. Applying a historical creation calls `including` after verifying write fit. Deletion and Undo never lower the ceiling. An identity is a name, so constructing a valid number says nothing about whether it is in use. No author command can choose a new thing's number.

## Document and Record

```rust
Document::new(start: ProjectStart) -> Result<Document, Refusal>
Document::apply(&self, change: Change) -> Result<Outcome, Refusal>
Document::snapshot(&self) -> Snapshot
Document::open(snapshot: Snapshot) -> Result<Document, Vec<Finding>>
Document::replay(&self, writes: &[Write], direction: Direction) -> Result<Document, ReplayError>
Document::pages(&self) -> impl Iterator<Item = Identity> + '_
Document::page_format(&self, page: Identity) -> Result<Option<Identity>, Refusal>
```

`ProjectStart` takes title, author, language, starting docket name, facing, first page number, base style name and all thirteen format values. See the field table for types and ordering. No hidden default. `Snapshot` carries the counter and the sequence of raw thing rows, retaining duplicates until validation. Each `Finding` has public fields `part: &'static str` (always `"document"`), `kind: Broken` and `things: Vec<Identity>`. Its fixed name and sentence come from `kind.name()` and `kind.sentence()`. The brief defines distinctness and ordering in §§4.13 and 4.15. Ordinary refusals expose part, fixed name, thing or limit when applicable, and sentence per §4.14.

On open and after a fitting replay group, compare every pair of equal docket names and every pair of equal style names separately, including repeated occurrences of the same identity. Emit each distinct `NameTwice` tuple in ascending identity order, including `[id, id]`. A docket and a style may have the same name. A stored name or label outside its scalar-count range gives `OutOfRange` on the owner. Add `NameNotAllowed` when a character independently violates Obj 6 or Obj 12. A nonempty `Row::order` on a style, page, asset, imported reference or working format gives `DataNotOfType` on the owner. Its entries supply no links or ownership edges. Its own fields still undergo validation. The whole report follows the brief's printed finding order, then identity tuple, with each finding occurring once.

`Outcome` is either NothingToDo or Done containing the new document, ordered writes and read dependencies. An explicit no-op still checks named things and supplied values. Retaining an earlier document shares the entire unmodified order on rename and untouched portions on one-item insertion or move (Gen 13). `Direction` is Forward or Backward. `Write` has four public forms:

```rust
Made(Row)
Removed(Row)
Own { id: Identity, earlier: Own, new: Own }
List { id: Identity, list: u8, place: usize, earlier: Vec<Identity>, new: Vec<Identity> }
```

The list number is one-based. Reverse replay reverses write order and swaps the sides. Compare the earlier side with the working state left by the preceding writes in that direction. Making a row requires only a currently vacant identity. Removing a row requires the complete matching row. Own requires its earlier own values and writes the own fields of that kind. List requires its earlier run at the stated list and place. The first misfitting write returns `ReplayError::Refused(Refusal::DoesNotFit(id))`, naming the made/removed row or changed owner. A final broken state gives `ReplayError::Broken(Vec<Finding>)`. Only the complete valid result is published. Failure leaves the input document and its ceiling intact.

A fitting asset own write can replace its fingerprint. A fitting working-format own write can change the optional original, including temporary detachment and restoration in either direction. A final detached working row is representable and Document accepts it if the whole result is valid. Record checks a previously verified imported working definition against its association at each completed journal group. Detachment still present at that boundary gives Record's `not_by_the_rules` and preserves the last verified revision and counter. Restoring the original before publication passes this history check.

For the read-only imported reference itself, the asset binding under its identity is fixed. An Own that changes its asset gives `DoesNotFit(id)`. If a group removes that reference and makes an imported reference under the same identity with a different asset, the rebinding gives the same refusal, in either direction. Changing visibility or restoring the same binding is eligible for ordinary replay. The named constraint belongs to Kind 6's asset field. Vacancy is the complete earlier side of Made.

## Author operations

Each row is a variant of `Change`. Names in parentheses are its input fields. An identity denotes a thing of the named kind. A place denotes a zero-based list position (Gen 8). Lengths use Numbers' exact length type. These operations cover empty pages only until object ownership has its own build.

| Variants | Observable effect |
|---|---|
| SetTitle(String), SetAuthor(String), SetLanguage(String) | Each sets one project fact. Use its creation-time value checks, naming project 0 for a bad character or tag and the limit for excessive plain text. An equal value gives NothingToDo. Otherwise emit one named Own write of the project facts and no new identity or read dependency. |
| AddDocket(name, facing, first_number, place), RenameDocket(docket, name), MoveDocket(docket, place), DeleteDocket(docket) | Unique name, one peer order. Refuse the last docket or one that still holds content. |
| AddPage(docket, place, width, height), MovePage(page, place), DeletePage(page) | Positive dimensions. A move is within the same run. Project traversal follows the docket order, then the page run. |
| AddAsset(fingerprint, label), ImportFormat(asset, definition), MakeFormat(definition) | Record supplies the verified 32-byte fingerprint; AddAsset returns its new id in the Made write. A duplicate fingerprint names the asset already held. Import binds an immutable reference to that asset and makes one working format, allocating the original before the working copy. Creation without an import has no reference. Definition is the editable border width for this slice. |
| LinkFormat(pages, working), SetFormat(working, definition) | Link a set of pages to a working definition (or detach with None). A shared edit writes the definition once. |
| VaryFormat(working, pages, definition) | Give exactly its selected pages one fresh variation in one change. Copy the original association. A page using another format, or no format, gives `format_not_used` and its page ID. A valid empty selection changes nothing. |
| HideOriginal(original, hidden) | Change only visibility. All working definitions and the stored original's asset association survive. |

A caller observes assigned identities in the Made writes. Apply emits edits to survivors by identity (own values then lists), then removals by identity, then creations in allocation order. Report read dependencies for copied definitions. One Undo restores the earlier links, exact list positions and deleted identities. Record stores and verifies the original bytes against the fingerprint. In this slice, a caller uses the working link for display, print and export. A missing or unverifiable working definition enters the ordinary validation/recovery path.

For Rust callers the variant fields above use `Identity` for a thing, `Vec<Identity>` for the explicit set of pages, `Option<Identity>` for a detachable link, `usize` for a list place, `u32` for a first page number, `String` for names and labels, `[u8; 32]` for the fingerprint and `bool` for visibility. `Facing` has variants Single, FirstRight and FirstLeft. `PageFormat` holds `border_width: Length`; width and height are each `Length` too. Border width is the first worked property used to exercise sharing. A format describes one editable value in this build; richer design properties can extend the table. Readers inspect the working row through the typed snapshot while rendering is outside the slice.

The Rust interface for project creation groups the inputs as `ProjectStart { project: ProjectFacts, docket: DocketFacts, style: BaseStyle }`. `BaseStyle` contains its name and a `Formats` struct with all thirteen values required. The grouped constructors for the insert variants are `Change::AddDocket(DocketFacts, usize)` and `Change::AddPage(Identity, usize, PageSize)`. `PageSize` holds the width and height. `Document::dockets()` yields the docket order and `Document::row(id)` looks up a live row. The typed snapshot represents all seven foundation row forms with their fixed empty fields implicit. A Record adapter must verify those fields before constructing a row.

For shared page formats, `Own::Page(PageFacts)` carries the exact page size and optional working identity. `Document::page_definition(page)` follows that link to the properties used for publishing. Hiding the imported reference changes only its visibility. Record reads the original through the working definition's original reference and its asset fingerprint. The selected pages form a set. Resolve all named identities before evaluating the other VaryFormat inputs. When the set is nonempty, check capacity for one identity first. Validate the supplied width even for an empty set, returning `FormatOutOfRange(None)` for a negative width of the proposed variation. Selection membership follows value checks. Return `FormatNotUsed` with the lowest mismatching page.

A destination outside its allowed list range gives `PlaceOutOfRange(Identity::PROJECT)` for dockets or `PlaceOutOfRange(docket)` for pages. On open and final replay only a project row at identity 0 can own a docket. A nonzero project row contributes neither possible nor definite docket membership. Check its own fields and the targets of its links as usual. See the foundation rulings at the start of the Document brief for each certain and ambiguous duplicate-target case, retained-memory measurement, and Record responsibilities.

### Rust declarations for the foundation

The crate root exports these types. Each field below is public except the representations of Document, LiveRow's order, Identity and IdentityCounter. All listed Document types implement Clone, Debug, PartialEq and Eq. Identity, IdentityCounter, Facing, Slant, Alignment, PageSize, PageFacts, PageFormat, Direction, Broken and Refusal also implement Copy. Identity, Broken and Finding implement Ord and PartialOrd.

```rust
enum Facing { Single, FirstRight, FirstLeft }
enum Slant { Upright, Slanted }
enum Alignment { Start, End, Centre, Justified }
struct Formats {
    family: String, size: Length, weight: u16, slant: Slant, language: String,
    alignment: Alignment, leading: Length, start_indent: Length, end_indent: Length,
    first_indent: Length, space_before: Length, space_after: Length, hyphenation: bool,
}
struct ProjectFacts { title: String, author: String, language: String }
struct DocketFacts { name: String, facing: Facing, first_number: u32 }
struct BaseStyle { name: String, formats: Formats }
struct ProjectStart { project: ProjectFacts, docket: DocketFacts, style: BaseStyle }
struct PageSize { width: Length, height: Length }
struct PageFacts { size: PageSize, working: Option<Identity> }
struct PageFormat { border_width: Length }
enum Own {
    Project(ProjectFacts), Docket(DocketFacts), Style(BaseStyle), Page(PageFacts),
    Asset { fingerprint: [u8; 32], label: String },
    Original { asset: Identity, hidden: bool },
    Format { original: Option<Identity>, definition: PageFormat },
}
struct Row { id: Identity, own: Own, order: Vec<Identity> }
struct Snapshot { counter: u64, rows: Vec<Row> }
// Only these two LiveRow fields are public.
struct LiveRow { pub id: Identity, pub own: Own, /* private order */ }
Document::row(&self, id: Identity) -> Option<&LiveRow>
LiveRow::order(&self) -> impl Iterator<Item = Identity> + '_
LiveRow::to_row(&self) -> Row
Document::dockets(&self) -> impl Iterator<Item = Identity> + '_
Document::page_definition(&self, page: Identity) -> Result<Option<PageFormat>, Refusal>
enum Change {
    SetTitle(String), SetAuthor(String), SetLanguage(String),
    AddDocket(DocketFacts, usize), RenameDocket(Identity, String),
    MoveDocket(Identity, usize), DeleteDocket(Identity),
    AddPage(Identity, usize, PageSize), MovePage(Identity, usize), DeletePage(Identity),
    AddAsset([u8; 32], String), ImportFormat(Identity, PageFormat), MakeFormat(PageFormat),
    LinkFormat(Vec<Identity>, Option<Identity>), SetFormat(Identity, PageFormat),
    VaryFormat(Identity, Vec<Identity>, PageFormat), HideOriginal(Identity, bool),
}
enum Outcome { NothingToDo, Done(Document, Vec<Write>, Vec<Identity>) }
enum Direction { Forward, Backward }
enum ReplayError { Refused(Refusal), Broken(Vec<Finding>) }
enum Broken {
    IdentityTwice, IdentityOutOfRange, InNoList, PointsToNothing,
    PointsToWrongKind, InTwoLists, NameTwice, NameNotAllowed, BytesAlreadyHeld,
    CharacterNotAllowed, SizeNotPositive, NoDocket, NoBaseStyle,
    BasisNotAllowed, OutOfRange, DataNotOfType,
}
struct Finding { part: &'static str, kind: Broken, things: Vec<Identity> }
enum Refusal {
    IdentitiesUsedUp, NoSuchThing(Identity), WrongKind(Identity), LimitPassed(&'static str),
    CharacterNotAllowed(Option<Identity>), NameNotAllowed(Option<Identity>),
    SizeNotPositive(Option<Identity>), FormatOutOfRange(Option<Identity>),
    PlaceOutOfRange(Identity), NameTaken(Identity), BytesAlreadyHeld(Identity),
    FormatNotUsed(Identity), AlwaysKept(Identity), DocketNotEmpty(Identity),
    DoesNotFit(Identity), WorkingFault,
}
Broken::name(self) -> &'static str
Broken::sentence(self) -> &'static str
Refusal::part(self) -> &'static str
Refusal::name(self) -> &'static str
Refusal::sentence(self) -> &'static str
Refusal::thing(self) -> Option<Identity>
Refusal::limit(self) -> Option<&'static str>
```

`verity_numbers::length::Length::new(count: i64)` constructs a checked length and `Length::count(self) -> i64` returns the exact units. A borrowed live row exposes its stored order without constructing a vector. Use `to_row()` for an owned transport row with its full order. To construct stored inputs, use `Row { id, own, order: vec![...] }`. A snapshot materializes ordinary vectors explicitly. Comparing retained revisions excludes explicit caller-owned copies made by `snapshot()` or `to_row()`.
