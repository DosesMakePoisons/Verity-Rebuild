# Public item map

Made by `cargo xtask maps`. Do not edit by hand.

## crates/breaker/src/answer.rs

- `pub struct Answer`
- `pub struct Line`
- `pub struct Place`
- `pub enum LineEnd`
- `pub enum Method`
- `pub enum FallbackReason`
- `pub enum Finding`
- `pub fn name`
- `pub fn name`
- `pub fn name`
- `pub fn lines`
- `pub fn method`
- `pub fn fallback_reason`
- `pub fn total`
- `pub fn work`
- `pub fn rest`
- `pub fn first`
- `pub fn end`
- `pub fn places`
- `pub fn cost`
- `pub fn findings`

## crates/breaker/src/exact.rs

- `pub struct ExactFields`
- `pub enum LastLine`
- `pub struct Exact`
- `pub fn new`

## crates/breaker/src/lib.rs

- `pub mod answer`
- `pub mod exact`
- `pub mod piece`
- `pub mod refusal`
- `pub mod scheme`
- `pub fn break_paragraph`

## crates/breaker/src/piece.rs

- `pub enum Piece`
- `pub struct LetterGive`
- `pub struct Glue`
- `pub struct Stretch`
- `pub struct BreakPoint`
- `pub enum BreakKind`
- `pub struct Charge`
- `pub struct Width`
- `pub enum AfterWidths`
- `pub enum WayOfSearching`
- `pub struct RequestParts`
- `pub struct Request`
- `pub fn new`
- `pub fn pieces`

## crates/breaker/src/refusal.rs

- `pub enum Refusal`
- `pub fn name`

## crates/breaker/src/scheme.rs

- `pub trait Scheme`
- `pub struct LineFacts`
- `pub enum WidthsAhead`
- `pub enum EndKind`
- `pub enum LineOrder`
- `pub enum Settable`
- `pub struct Score`
- `pub struct Class`
- `pub struct Cost`
- `pub struct Memory`
- `pub struct Try`
- `pub enum FallbackRun`
- `pub enum TieOrder`
- `pub struct WayOfBreaking<'a>`
- `pub struct DeclaredRange<T>`
- `pub enum InfiniteStretch`
- `pub struct Declaration`

## crates/cli/src/lib.rs

- `pub fn run`

## crates/document/src/calculation/number.rs

- `pub struct Unit`
- `pub fn named`
- `pub fn combine`
- `pub enum Amount`
- `pub fn spelling`
- `pub struct Quantity`
- `pub fn symbol`

## crates/document/src/calculation/series.rs

- `pub struct Sample`
- `pub struct Series`
- `pub enum SeriesError`
- `pub fn series`
- `pub fn refresh`
- `pub fn rows`
- `pub fn unit`
- `pub fn rename`
- `pub fn move_row`

## crates/document/src/calculation.rs

- `pub use number::{Amount, Quantity, Unit}`
- `pub use series::{Sample, Series, SeriesError}`
- `pub enum Operation`
- `pub enum Step`
- `pub enum Definition`
- `pub enum Problem`
- `pub struct Issue`
- `pub struct Trial`
- `pub fn new`
- `pub fn replace`
- `pub fn get`
- `pub fn evaluated`

## crates/document/src/change.rs

- `pub enum Change`
- `pub enum Outcome<Revision`
- `pub struct PagePlace`
- `pub fn apply`
- `pub fn apply_at`
- `pub fn apply_group`
- `pub fn page_count`
- `pub fn page_place`

## crates/document/src/document.rs

- `pub struct Document`
- `pub fn new`
- `pub fn snapshot`
- `pub fn open`
- `pub fn row`
- `pub fn dockets`
- `pub fn pages`

## crates/document/src/findings.rs

- `pub enum Broken`
- `pub struct Finding`
- `pub const fn name`
- `pub const fn sentence`

## crates/document/src/fixtures.rs

- `pub const SECTIONS: [`
- `pub fn length`
- `pub fn fixture`
- `pub fn done`
- `pub fn start`
- `pub fn page`
- `pub fn book`
- `pub fn with_story`

## crates/document/src/formats.rs

- `pub fn page_format`
- `pub fn page_definition`
- `pub fn page_facts`

## crates/document/src/identity.rs

- `pub struct Identity`
- `pub struct IdentityCounter`
- `pub const PROJECT: Self`
- `pub const STARTING_DOCKET: Self`
- `pub const BASE_STYLE: Self`
- `pub const fn new`
- `pub const fn value`
- `pub const START: Self`
- `pub const fn from_saved`
- `pub const fn value`
- `pub fn reserve`
- `pub fn including`

## crates/document/src/lib.rs

- `pub mod calculation`
- `pub use pagination::{`
- `pub mod publication`
- `pub mod story`
- `pub use change::{Change, Outcome, PagePlace}`
- `pub use document::Document`
- `pub use findings::{Broken, Finding}`
- `pub use identity::{Identity, IdentityCounter}`
- `pub use links::{PageLinks, PageSource}`
- `pub use model::{`
- `pub use refusal::Refusal`
- `pub use replay::{Direction, ReplayError, Write}`
- `pub use rows::LiveRow`
- `pub mod fixtures`

## crates/document/src/links.rs

- `pub struct PageSource`
- `pub struct PageLinks`
- `pub fn page_source`
- `pub fn new`
- `pub fn document`
- `pub fn into_document`
- `pub fn page_place`
- `pub fn format_users`
- `pub fn format_users_in`
- `pub fn format_counts_in`
- `pub fn asset_sources`
- `pub fn apply`
- `pub fn replay`

## crates/document/src/model.rs

- `pub enum Facing`
- `pub enum Slant`
- `pub enum Alignment`
- `pub struct Formats`
- `pub struct ProjectFacts`
- `pub struct DocketFacts`
- `pub struct BaseStyle`
- `pub struct ProjectStart`
- `pub struct PageSize`
- `pub enum PageRole`
- `pub struct PageFacts`
- `pub struct PageFormat`
- `pub enum Own`
- `pub struct Row`
- `pub struct Snapshot`

## crates/document/src/pagination.rs

- `pub const fn keyword`
- `pub fn parse`
- `pub enum NumberStyle`
- `pub enum Opening`
- `pub enum Visibility`
- `pub enum Overflow`
- `pub enum Contraction`
- `pub enum Numbering`
- `pub fn keyword`
- `pub fn parse`
- `pub struct DocketPagination`
- `pub const fn legacy`
- `pub fn resolved`
- `pub fn check_links`
- `pub fn check_page_deletion`
- `pub fn check_page_frames`
- `pub fn promotion`

## crates/document/src/publication.rs

- `pub enum RgbSpace`
- `pub enum ColorSpec`
- `pub fn valid`
- `pub struct FormatSpan`
- `pub struct ProvenanceSpan`
- `pub struct Story`
- `pub struct Paragraph`
- `pub struct Frame`
- `pub fn valid`
- `pub fn story_hosts`

## crates/document/src/refusal.rs

- `pub enum Refusal`
- `pub const fn part`
- `pub const fn name`
- `pub const fn thing`
- `pub const fn limit`
- `pub const fn sentence`

## crates/document/src/replay.rs

- `pub enum Direction`
- `pub enum Write`
- `pub enum ReplayError`
- `pub fn replay`

## crates/document/src/rows.rs

- `pub struct LiveRow`
- `pub fn order`
- `pub fn to_row`

## crates/document/src/spreads.rs

- `pub fn spread_index`
- `pub fn spread_count`
- `pub fn spread_pages`

## crates/document/src/story/actions.rs

- `pub struct Position`
- `pub enum Action<'a>`
- `pub fn headings`
- `pub fn resolved`

## crates/document/src/story/rules.rs

- `pub enum BreakBefore`
- `pub struct ParagraphRules`
- `pub fn stored`
- `pub fn read`

## crates/document/src/story/session.rs

- `pub struct Review<'a>`
- `pub fn proposed`
- `pub struct Session<'a>`
- `pub fn new`
- `pub fn current`
- `pub fn preview<'b>`
- `pub fn accept`
- `pub fn undo`
- `pub fn redo`
- `pub fn fragment_floor`
- `pub fn reserve_fragments`
- `pub fn history`
- `pub fn install_history`
- `pub struct Pending<'a>`
- `pub fn accept_pending`
- `pub fn withdraw_pending`

## crates/document/src/story/stored.rs

- `pub enum StoredError`
- `pub const STORED_FIRST: usize`
- `pub const STORED_BEFORE: usize`
- `pub fn stored`
- `pub fn read`

## crates/document/src/story.rs

- `pub use rules::{BreakBefore, ParagraphRules}`
- `pub use actions::{Action, Position}`
- `pub use session::{Pending, Review, Session}`
- `pub use stored::StoredError`
- `pub enum Role`
- `pub enum Composition`
- `pub struct Overrides`
- `pub fn resolve`
- `pub enum Attachment`
- `pub struct Ink`
- `pub struct Paragraph`
- `pub fn rules`
- `pub fn serial`
- `pub fn provenance`
- `pub fn height_at`
- `pub fn guide_height`
- `pub fn advance_at`
- `pub fn ink`
- `pub fn role`
- `pub fn same_paragraph`
- `pub fn text`
- `pub fn local`
- `pub fn attachments`
- `pub enum Edit<'a>`
- `pub enum Error`
- `pub struct Draft<'a>`
- `pub fn new`
- `pub fn shared`
- `pub fn owner`
- `pub fn same_styles`
- `pub fn paragraphs`
- `pub fn edit`

## crates/document/tests/cases.rs

- `pub mod fixtures`

## crates/door/src/caption.rs

- `pub struct Edit<'a>`
- `pub struct Preview`
- `pub fn seal`
- `pub fn read`
- `pub fn preview`
- `pub fn before`
- `pub fn accept`

## crates/door/src/confirmation.rs

- `pub enum GroupReview<'a>`
- `pub struct ReviewedGroup<'a>`
- `pub fn review_group`
- `pub fn confirm`
- `pub fn preview`
- `pub fn destination`
- `pub fn attribution`
- `pub fn writes`

## crates/door/src/decision.rs

- `pub enum Input`
- `pub struct Decision`
- `pub fn decision`
- `pub fn base`
- `pub fn inputs`
- `pub fn check`
- `pub fn use_answer`
- `pub fn use_users`
- `pub fn use_count`
- `pub fn use_outside`

## crates/door/src/discovery.rs

- `pub const DISCOVERY_VERSION: u16`
- `pub struct Operation`
- `pub enum Projection`
- `pub const PROJECT_READ_NAMES: [&'static str`
- `pub fn operations`

## crates/door/src/draft.rs

- `pub struct WorkingState`
- `pub fn base`
- `pub fn done`
- `pub struct DraftItem`
- `pub enum DraftChange<'a>`
- `pub enum DraftError`
- `pub struct FailedMember`
- `pub struct Draft`
- `pub fn draft`
- `pub fn new`
- `pub fn state`
- `pub fn original`
- `pub fn made`
- `pub fn resolve`
- `pub fn ask`
- `pub fn apply`

## crates/door/src/extensions.rs

- `pub const FEATURE: &str`
- `pub fn present`

## crates/door/src/group.rs

- `pub enum ReadSource`
- `pub struct Member`
- `pub fn command`
- `pub fn writes`
- `pub fn visit_writes`
- `pub fn reads`
- `pub struct Group`
- `pub struct Preview`
- `pub fn group`
- `pub fn new`
- `pub fn use_outside`
- `pub fn draft`
- `pub fn members`
- `pub fn apply`
- `pub fn finish`
- `pub fn state`
- `pub fn start`
- `pub fn report`
- `pub fn inputs`
- `pub fn members`
- `pub fn visit_writes`
- `pub fn writes`

## crates/door/src/lib.rs

- `pub mod caption`
- `pub mod extensions`
- `pub mod measure`
- `pub mod story`
- `pub use confirmation::{GroupReview, ReviewedGroup}`
- `pub use decision::{Decision, Input}`
- `pub use discovery::{DISCOVERY_VERSION, Operation, Projection}`
- `pub use draft::{Draft, DraftChange, DraftError, DraftItem, FailedMember, WorkingState}`
- `pub use group::{Group, Member, Preview, ReadSource}`
- `pub use lines::FormatBatch`
- `pub use proposal::{Choice, Proposal, ReviewError}`
- `pub use query::{Facts, Question}`
- `pub use scope::{DocketAnswer, DocketCount, DocketGrant, DocketUsers, DocketView, Scope}`
- `pub use trial::{GroupTrialError, TitleTrialError}`
- `pub use written::{FormatUsers, NotAsked}`
- `pub struct Revision`
- `pub enum Replay`
- `pub enum ReadError`
- `pub const fn part`
- `pub const fn name`
- `pub struct Capture`
- `pub fn publication_base`
- `pub fn open`
- `pub fn with_page_links`
- `pub fn without_page_links`
- `pub fn revision`
- `pub fn report`
- `pub fn unsupported`
- `pub fn coverage`
- `pub fn replay_complete`
- `pub fn ask<'a>`
- `pub fn ask_batch<'a>`
- `pub struct Answer<'a>`
- `pub fn capture`
- `pub fn question`
- `pub fn facts`

## crates/door/src/lines.rs

- `pub fn write_read`
- `pub fn written_batch<'a>`
- `pub fn write_inspection`
- `pub fn write_findings`
- `pub struct FormatBatch<'a>`
- `pub fn answers`
- `pub fn write_lines`
- `pub fn write_lines`
- `pub fn write_lines`
- `pub fn write_read`

## crates/door/src/measure.rs

- `pub const PREFIX: &str`
- `pub struct Change<'a>`
- `pub fn read`
- `pub fn review`
- `pub const PROFILE: &str`
- `pub fn view`
- `pub fn proposal`

## crates/door/src/proposal.rs

- `pub struct Choice`
- `pub enum ReviewError`
- `pub struct Proposal`
- `pub fn propose`
- `pub fn choices`
- `pub fn preview`
- `pub fn select`

## crates/door/src/query.rs

- `pub enum Question<'a>`
- `pub enum Facts<'a>`

## crates/door/src/scope.rs

- `pub enum Scope`
- `pub struct DocketGrant<'a>`
- `pub struct DocketView<'a>`
- `pub type DocketUsers<'a>`
- `pub type DocketCount<'a>`
- `pub struct DocketAnswer<'a, T>`
- `pub fn docket_view`
- `pub fn operations`
- `pub fn format_users<'a>`
- `pub fn count_format_users<'a>`
- `pub fn complete_in`
- `pub fn replay_complete`
- `pub fn subjects`
- `pub fn count`
- `pub fn users`

## crates/door/src/story/editing.rs

- `pub struct Plan<'a>`
- `pub fn proposed`
- `pub fn preview<'b>`
- `pub fn replace`
- `pub fn accept`
- `pub fn undo`
- `pub fn redo`
- `pub fn role_selected`
- `pub fn format_selected`
- `pub fn fragment_floor`
- `pub fn reserve_fragments`
- `pub fn history`
- `pub fn install_history`
- `pub struct Pending<'a>`
- `pub fn accept_pending`
- `pub fn bind_pending`
- `pub fn withdraw_pending`

## crates/door/src/story/host_trial.rs

- `pub struct HostTrial<'a>`
- `pub fn host_trial`
- `pub fn show`
- `pub fn changed`
- `pub fn restore`

## crates/door/src/story/linked.rs

- `pub struct Hosts<'a>`
- `pub fn linked_story`
- `pub fn adopt_hosts`
- `pub fn hosts`

## crates/door/src/story/measurement.rs

- `pub struct Measurement<'a>`
- `pub fn require_progress`
- `pub fn measure_linked<'a>`
- `pub fn reflow<'a, E: measure::Engine>`
- `pub struct Reflow<'a, 'doc, E>`
- `pub fn place<'a>`
- `pub fn measure<'a>`

## crates/door/src/story/observed.rs

- `pub enum Dependency`
- `pub struct Observation`
- `pub fn observe`
- `pub fn reusable`

## crates/door/src/story/selection.rs

- `pub struct Span`
- `pub struct Selection`
- `pub fn ranges`
- `pub struct Placement`
- `pub fn select`
- `pub fn fragments`
- `pub fn placements`
- `pub fn paragraph_indices`

## crates/door/src/story.rs

- `pub use measurement::{Measurement, Reflow}`
- `pub use host_trial::HostTrial`
- `pub use linked::Hosts`
- `pub use selection::{Placement, Selection, Span}`
- `pub use verity_document::story::{`
- `pub use verity_document::{Alignment, Identity}`
- `pub enum Error`
- `pub struct Stamp`
- `pub fn base`
- `pub fn owner`
- `pub struct Story<'a>`
- `pub struct View<'a>`
- `pub fn story`
- `pub fn publication_story`
- `pub fn stamp`
- `pub fn read`
- `pub fn paragraphs`
- `pub fn paragraph`
- `pub fn headings`
- `pub fn resolved`
- `pub use editing::{Pending, Plan}`
- `pub use observed::{Dependency, Observation}`
- `pub use verity_text_seam as measure`
- `pub fn measure`
- `pub fn spacing`
- `pub fn flow`
- `pub use verity_placement as placement`
- `pub enum PlaceError`
- `pub fn place<'a>`
- `pub fn trial_place<'a>`
- `pub fn highlights`

## crates/door/src/trial.rs

- `pub enum TitleTrialError`
- `pub fn trial_title`
- `pub enum GroupTrialError`
- `pub fn trial_group`

## crates/door/src/written.rs

- `pub struct NotAsked<'a>`
- `pub struct FormatUsers`
- `pub fn new`
- `pub fn scope`
- `pub fn formats`
- `pub fn parse`
- `pub fn in_project<'a>`
- `pub fn in_docket<'a>`

## crates/numbers/src/angle.rs

- `pub struct Angle`
- `pub fn new`
- `pub fn new_by_whole_turns`
- `pub fn count`
- `pub fn plus`
- `pub fn minus`
- `pub fn negate`
- `pub fn quarter_turns`

## crates/numbers/src/child_steps.rs

- `pub struct ChildSteps`
- `pub const ZERO: ChildSteps`
- `pub fn new`
- `pub fn count`
- `pub fn plus`
- `pub fn minus`
- `pub fn negate`
- `pub fn scale`
- `pub fn scale_to_length`
- `pub fn to_length`

## crates/numbers/src/decimal.rs

- `pub struct Decimal`
- `pub fn new`
- `pub fn digits`
- `pub fn places`
- `pub fn compare_amount`
- `pub fn plus`
- `pub fn minus`
- `pub fn negate`
- `pub fn multiply`
- `pub fn multiply_to_places`
- `pub fn to_places`
- `pub fn divide`
- `pub fn to_ratio`
- `pub fn to_length`
- `pub fn to_child_steps`
- `pub fn to_angle`
- `pub fn to_skew`

## crates/numbers/src/double.rs

- `pub fn length_from_bits`
- `pub fn child_steps_from_bits`
- `pub fn angle_from_bits`
- `pub fn skew_from_bits`

## crates/numbers/src/length.rs

- `pub struct Length`
- `pub const ZERO: Length`
- `pub fn new`
- `pub fn count`
- `pub fn plus`
- `pub fn minus`
- `pub fn negate`
- `pub fn scale`
- `pub fn scale_to_child_steps`
- `pub fn to_child_steps`

## crates/numbers/src/lib.rs

- `pub mod angle`
- `pub mod child_steps`
- `pub mod decimal`
- `pub mod double`
- `pub mod length`
- `pub mod line`
- `pub mod measure`
- `pub mod quarter_turn`
- `pub mod ratio`
- `pub mod refusal`
- `pub mod rounding`
- `pub mod skew`
- `pub mod unrounded`

## crates/numbers/src/line.rs

- `pub fn badness`
- `pub fn share_by_weights`

## crates/numbers/src/measure.rs

- `pub const UNITS_PER_POINT: Ratio`
- `pub const UNITS_PER_INCH: Ratio`
- `pub const UNITS_PER_MILLIMETRE: Ratio`
- `pub const CHILD_STEPS_PER_POINT: Ratio`
- `pub const CHILD_STEPS_PER_INCH: Ratio`
- `pub const CHILD_STEPS_PER_MILLIMETRE: Ratio`
- `pub const NANODEGREES_PER_DEGREE: Ratio`

## crates/numbers/src/quarter_turn.rs

- `pub enum QuarterTurns`
- `pub fn turn_lengths`
- `pub fn turn_child_steps`
- `pub fn turn_unrounded_lengths`
- `pub fn turn_unrounded_child_steps`

## crates/numbers/src/ratio.rs

- `pub struct Ratio`
- `pub fn new`
- `pub fn top`
- `pub fn bottom`
- `pub fn multiply`
- `pub fn turn_over`
- `pub fn negate`
- `pub fn plus`
- `pub fn minus`

## crates/numbers/src/refusal.rs

- `pub enum Refusal`
- `pub fn name`

## crates/numbers/src/rounding.rs

- `pub enum Direction`
- `pub enum Cause`
- `pub fn name`
- `pub struct Rounding`
- `pub enum Mark`
- `pub fn name`
- `pub struct ExactLoss`
- `pub fn top`
- `pub fn bottom`
- `pub enum Loss`
- `pub struct Rounded<T>`
- `pub fn result`
- `pub fn lost`
- `pub fn cause`

## crates/numbers/src/skew.rs

- `pub struct Skew`
- `pub fn new`
- `pub fn count`
- `pub fn negate`

## crates/numbers/src/unrounded.rs

- `pub struct UnroundedLength`
- `pub fn new`
- `pub fn negate`
- `pub fn plus`
- `pub fn scale`
- `pub fn scale_to_child_steps`
- `pub fn round`
- `pub struct UnroundedChildSteps`
- `pub fn new`
- `pub fn negate`
- `pub fn plus`
- `pub fn scale`
- `pub fn scale_to_length`
- `pub fn round`

## crates/package/src/lib.rs

- `pub struct Duotone`
- `pub fn new`
- `pub fn pixel`
- `pub struct Saved<'a>`
- `pub enum Refusal`
- `pub fn needs_render`

## crates/placement/src/columns.rs

- `pub fn columns`

## crates/placement/src/lib.rs

- `pub use verity_shapes::{Obstacle, Page, Point, Size}`
- `pub struct Frame<'a>`
- `pub enum Error`
- `pub struct Plan<'a>`
- `pub fn new`
- `pub fn dedicated_first`
- `pub fn frames`
- `pub fn place<'b>`
- `pub use verity_text_seam::Cache`
- `pub use placed::{Candidate, Caret, Highlight, LineView, Move, Placed}`

## crates/placement/src/placed/view.rs

- `pub struct LineView<'a>`
- `pub enum Move`
- `pub struct Highlight`
- `pub fn line`
- `pub fn page_lines`
- `pub fn navigate`
- `pub fn highlights`
- `pub fn baseline_gap`

## crates/placement/src/placed.rs

- `pub struct Caret`
- `pub struct Placed<'a>`
- `pub fn engine`
- `pub fn rows`
- `pub fn remainder`
- `pub fn frame`
- `pub fn page`
- `pub fn carets`
- `pub fn nearest`
- `pub struct Candidate`
- `pub fn candidates`
- `pub fn strip_candidates`
- `pub use view::{Highlight, LineView, Move}`
- `pub fn place_cached<'a, 'doc>`

## crates/record/src/append/trial.rs

- `pub struct EditBasis<'a>`
- `pub struct EditTrial`
- `pub enum TrialOutcome`
- `pub fn trial`
- `pub fn trial_group`
- `pub fn trial_group_with`
- `pub fn append_group`
- `pub fn append_matching_group`
- `pub fn append`

## crates/record/src/append.rs

- `pub fn append_title`

## crates/record/src/append_types.rs

- `pub struct TitleEdit`
- `pub struct GroupEdit`
- `pub enum SourceName`
- `pub enum NotYetBuilt`
- `pub struct CheckedState`
- `pub enum AppendOutcome`
- `pub struct AttemptedAppend`
- `pub struct StorageError`
- `pub enum StorageOperation`
- `pub const fn name`
- `pub enum Recovery`
- `pub enum PublicationCheck`

## crates/record/src/asset_stream.rs

- `pub struct AssetBytes<'a>`

## crates/record/src/digest.rs

- `pub fn fingerprint`

## crates/record/src/export.rs

- `pub fn document_fields`

## crates/record/src/fields.rs

- `pub struct DocumentFields`
- `pub enum FieldValue`
- `pub enum FieldGroup`

## crates/record/src/inspect/assets.rs

- `pub use crate::asset_stream::AssetBytes`
- `pub fn asset_bytes`

## crates/record/src/inspect.rs

- `pub use assets::AssetBytes`
- `pub struct Inspection`
- `pub fn open_file`

## crates/record/src/journal.rs

- `pub struct AppliedTitle`
- `pub struct UnsupportedRecord`

## crates/record/src/lib.rs

- `pub use append::append_title`
- `pub use append::trial::{EditBasis as TitleBasis, EditTrial as TitleTrial}`
- `pub use append::trial::{EditBasis, EditTrial, TrialOutcome}`
- `pub use append_types::{`
- `pub mod publication`
- `pub use digest::fingerprint`
- `pub use export::document_fields`
- `pub use fields::{DocumentFields, FieldGroup, FieldValue}`
- `pub use inspect::{AssetBytes, Inspection, open_file}`
- `pub use journal::{AppliedTitle, UnsupportedRecord}`
- `pub use project::open_document`
- `pub use refusal::RecordRefusal`
- `pub use session::{RecordSession, magazine}`
- `pub use types::{`
- `pub use write::{Created, create_new}`

## crates/record/src/project.rs

- `pub fn open_document`

## crates/record/src/publication.rs

- `pub fn encode_rows`
- `pub fn decode_rows`
- `pub fn encode`
- `pub fn decode`

## crates/record/src/publication_session/evidence.rs

- `pub type CheckFile<'a>`
- `pub enum Phase`
- `pub struct Attempt`
- `pub enum Resolution`
- `pub fn new`
- `pub fn phase`
- `pub fn intended`
- `pub fn inspect`
- `pub fn matches_magazine`
- `pub fn replace_checked`
- `pub fn check_claim`

## crates/record/src/publication_session/recovery.rs

- `pub fn resume_backup`
- `pub fn recover`

## crates/record/src/publication_session/trials.rs

- `pub enum Fault`
- `pub fn writes`
- `pub fn during<T>`
- `pub fn sequence<T>`

## crates/record/src/publication_session.rs

- `pub use evidence::{Attempt, CheckFile, Phase, Resolution}`
- `pub mod trials`
- `pub use recovery::{recover, resume_backup}`
- `pub const MAGIC: &[u8]`
- `pub type Parts`
- `pub struct Tip`
- `pub fn read`
- `pub fn base`
- `pub fn open_magazine`
- `pub fn verified_bytes`
- `pub fn save_magazine`
- `pub fn replace_magazine_parts`

## crates/record/src/refusal.rs

- `pub enum RecordRefusal`
- `pub const fn name`
- `pub const fn sentence`

## crates/record/src/session.rs

- `pub struct RecordSession<T`
- `pub fn open`
- `pub fn document`
- `pub fn state`
- `pub fn head`
- `pub fn byte_len`
- `pub fn append_group`
- `pub mod magazine`

## crates/record/src/types.rs

- `pub enum ActorKind`
- `pub struct Actor`
- `pub struct SealedRecord`
- `pub enum Coverage`
- `pub struct Position`
- `pub enum InTheWay`
- `pub struct FileFinding`
- `pub struct Report`
- `pub fn word_needed`
- `pub enum RefusalKind`
- `pub struct FileRefusal`
- `pub const fn kind`
- `pub struct RecordError`

## crates/record/src/write.rs

- `pub struct Created`
- `pub fn create_new`

## crates/shapes/src/bounds.rs

- `pub struct Bounds`
- `pub fn bounds`
- `pub fn packed_bounds`

## crates/shapes/src/compact.rs

- `pub struct Packed`
- `pub fn from_path`
- `pub fn start`
- `pub fn is_closed`
- `pub fn counts`
- `pub fn pieces`

## crates/shapes/src/grids.rs

- `pub enum Coordinates`
- `pub struct GridLevel`
- `pub struct GridPlacement`
- `pub fn place_across`

## crates/shapes/src/lib.rs

- `pub use path::{Path, Piece}`
- `pub use point::{Local, Page, Point, Size}`
- `pub enum Refusal`
- `pub struct Rectangle`
- `pub fn new`
- `pub fn size`
- `pub fn radius`
- `pub enum Shape<'a>`
- `pub use bounds::Bounds`
- `pub use compact::Packed`
- `pub use transform::{Chain, Failure, Level, Placement, Step}`
- `pub use strip::{Coverage, Fill, QueryError, Region, Relation, Run, Strip}`
- `pub use grids::{Coordinates, GridLevel, GridPlacement, place_across}`
- `pub use obstacle::{Obstacle, WrapError}`

## crates/shapes/src/obstacle.rs

- `pub enum WrapError`
- `pub struct Obstacle`
- `pub fn new`
- `pub fn around`

## crates/shapes/src/path.rs

- `pub enum Piece`
- `pub struct Path<'a>`
- `pub const MAX_POINTS: usize`
- `pub fn new`
- `pub fn start`
- `pub fn pieces`
- `pub fn is_closed`

## crates/shapes/src/point.rs

- `pub enum Local`
- `pub enum Page`
- `pub struct Point<Space`
- `pub fn new`
- `pub fn shifted`
- `pub fn turned`
- `pub struct Size`
- `pub fn new`
- `pub fn width`
- `pub fn height`

## crates/shapes/src/strip.rs

- `pub enum Fill`
- `pub enum Region`
- `pub enum QueryError`
- `pub enum Relation`
- `pub struct Run`
- `pub struct Strip`
- `pub struct Coverage`
- `pub fn available`
- `pub fn classify`

## crates/shapes/src/transform.rs

- `pub struct Level`
- `pub enum Failure`
- `pub struct Step`
- `pub struct Placement`
- `pub struct Chain<'a>`
- `pub fn new`
- `pub fn place`
- `pub fn inverse_candidate`

## crates/stand-in/src/lib.rs

- `pub struct StandIn`

## crates/studio/src/code/bindings.rs

- `pub struct Declaration<'a>`
- `pub struct Draft`
- `pub struct Preview`
- `pub fn read`
- `pub fn read_trial`
- `pub fn declarations`
- `pub fn id`
- `pub fn trial`
- `pub fn source`
- `pub fn preview`
- `pub fn highlight`
- `pub fn create`

## crates/studio/src/code/focus.rs

- `pub struct Focus`
- `pub struct Edit<'a>`
- `pub fn new`
- `pub fn project`

## crates/studio/src/code/paper.rs

- `pub enum Paper`
- `pub fn size`
- `pub fn recognize`
- `pub struct TrimComparison`
- `pub fn inspect`
- `pub fn differences`

## crates/studio/src/code/picture_trial/anchors.rs

- `pub fn page`
- `pub fn preview_page`
- `pub fn bounds`

## crates/studio/src/code/picture_trial/authored.rs

- `pub struct AuthoredPictures<'a>`
- `pub fn read_pictures<'a>`
- `pub fn source`
- `pub fn current`
- `pub fn preview`
- `pub fn preview_text`
- `pub fn preview_edge`
- `pub fn preview_link`
- `pub fn revert`

## crates/studio/src/code/picture_trial/border/read.rs

- `pub enum BorderField`
- `pub struct BorderTerm`
- `pub const BORDER_FIELDS: &[BorderTerm]`

## crates/studio/src/code/picture_trial/border/repeat.rs

- `pub const PREVIEW_LIMIT: u64`
- `pub struct EdgeRun`
- `pub struct Mark`
- `pub struct BorderLayout`
- `pub fn count`
- `pub fn runs`
- `pub fn warning`
- `pub fn estimated`
- `pub fn marks`
- `pub fn mark`
- `pub fn region`

## crates/studio/src/code/picture_trial/border.rs

- `pub use read::{BORDER_FIELDS, BorderField, BorderTerm}`
- `pub use repeat::{BorderLayout, EdgeRun, Mark, PREVIEW_LIMIT}`
- `pub struct Border`
- `pub fn new`
- `pub fn border`
- `pub fn set_border`
- `pub fn border_layout`

## crates/studio/src/code/picture_trial/draft.rs

- `pub struct Preview`
- `pub fn new`
- `pub fn id`

## crates/studio/src/code/picture_trial/edges/geometry.rs

- `pub fn edge_segments`

## crates/studio/src/code/picture_trial/edges/read.rs

- `pub fn preview_edge`

## crates/studio/src/code/picture_trial/edges.rs

- `pub enum Side`
- `pub struct Vertex`
- `pub struct Segment`
- `pub struct CutControl`
- `pub enum EdgeEdit`
- `pub fn edit_edge`
- `pub fn cut_control`

## crates/studio/src/code/picture_trial/links/condition.rs

- `pub enum Comparison`
- `pub struct Condition`
- `pub struct LockRule<'a>`
- `pub struct LockReading<'a>`
- `pub fn lock_rule<'a>`
- `pub fn read_lock_rule<'a>`
- `pub fn current`
- `pub fn preview`

## crates/studio/src/code/picture_trial/links/read.rs

- `pub fn preview_link`

## crates/studio/src/code/picture_trial/links/words.rs

- `pub struct RelationshipTerm`
- `pub const RELATIONS: &[RelationshipTerm]`

## crates/studio/src/code/picture_trial/links.rs

- `pub use condition::{Comparison, Condition, LockReading, LockRule}`
- `pub use words::{RELATIONS, RelationshipTerm}`
- `pub enum Relation`
- `pub enum LinkAction`
- `pub struct Link`
- `pub enum Spacing`
- `pub struct Links`
- `pub fn link`

## crates/studio/src/code/picture_trial/movement.rs

- `pub fn move_by`

## crates/studio/src/code/picture_trial/palette.rs

- `pub enum Paint`
- `pub struct Swatch`
- `pub fn swatch`
- `pub fn swatches`
- `pub fn define_color`
- `pub struct JoinedStyle`

## crates/studio/src/code/picture_trial/references.rs

- `pub enum ReferenceKind`
- `pub struct Reference`
- `pub struct ReferenceMenu`
- `pub fn reference_menu`

## crates/studio/src/code/picture_trial/regions/bezier.rs

- `pub struct BezierHandles`

## crates/studio/src/code/picture_trial/regions/connect.rs

- `pub struct Connection`
- `pub struct PendingConnection`
- `pub fn pending_connection`
- `pub fn connect`
- `pub fn cancel_connection`
- `pub fn confirm_connection`

## crates/studio/src/code/picture_trial/regions/connect_read.rs

- `pub fn preview_connect`

## crates/studio/src/code/picture_trial/regions/fit.rs

- `pub fn dimensions`
- `pub fn largest_rectangle`
- `pub fn holes`

## crates/studio/src/code/picture_trial/regions/geometry.rs

- `pub use bezier::BezierHandles`
- `pub use joined::{HandleEnd, HandleMode, JoinedEdge, JoinedOutline, JoinedVertex, OutlineEdit}`
- `pub use selection::{PartSelection, ShapePart}`
- `pub struct Cell`
- `pub struct Region`
- `pub fn measurements_are_estimates`
- `pub fn cells`
- `pub fn bounds`
- `pub fn contains`
- `pub fn combine`

## crates/studio/src/code/picture_trial/regions/handles.rs

- `pub enum HandleEnd`
- `pub enum HandleMode`

## crates/studio/src/code/picture_trial/regions/joined.rs

- `pub use handles::{HandleEnd, HandleMode}`
- `pub struct JoinedVertex`
- `pub struct JoinedEdge`
- `pub fn curved`
- `pub struct JoinedOutline`
- `pub enum OutlineEdit`
- `pub fn vertices`
- `pub fn edges`
- `pub fn vertex`
- `pub fn edge`
- `pub fn joined_outline`
- `pub fn edit_outline`

## crates/studio/src/code/picture_trial/regions/measure.rs

- `pub struct Measure`
- `pub struct Area`
- `pub fn is_estimate`
- `pub fn square_steps`
- `pub fn square_mm`
- `pub fn percent_of`
- `pub fn area`
- `pub enum Scope`
- `pub struct Space`
- `pub fn negative_space`
- `pub struct Clearance`
- `pub fn clearance`

## crates/studio/src/code/picture_trial/regions/outline.rs

- `pub fn spans_at`

## crates/studio/src/code/picture_trial/regions/read.rs

- `pub fn preview_boolean`
- `pub fn query_space`
- `pub fn query_gap`
- `pub fn query_holes`

## crates/studio/src/code/picture_trial/regions/selection.rs

- `pub struct PartSelection`
- `pub enum ShapePart`

## crates/studio/src/code/picture_trial/regions.rs

- `pub use super::palette::JoinedStyle`
- `pub use connect::{Connection, PendingConnection}`
- `pub use geometry::{`
- `pub use measure::{Area, Clearance, Measure, Scope, Space}`
- `pub enum Boolean`
- `pub struct Combination`
- `pub struct Compound`
- `pub fn compound`
- `pub fn region`
- `pub fn evaluate`
- `pub fn combine`
- `pub fn convert_to_path`
- `pub fn apply_boolean`
- `pub fn merge`

## crates/studio/src/code/picture_trial/shapes.rs

- `pub enum ShapeKind`
- `pub const SHAPE_FIELDS: &[Term]`
- `pub fn name`
- `pub fn create_shape`

## crates/studio/src/code/picture_trial/words.rs

- `pub enum Field`
- `pub struct Term`
- `pub const FIELDS: &[Term]`
- `pub enum Resize`
- `pub struct Gap`
- `pub enum Axis`
- `pub enum Third`
- `pub enum Align`
- `pub enum Edge`
- `pub enum PageAnchor`
- `pub enum Property`
- `pub enum Sizing`
- `pub enum Edit`
- `pub enum Command`

## crates/studio/src/code/picture_trial.rs

- `pub mod border`
- `pub use authored::AuthoredPictures`
- `pub use draft::Preview`
- `pub use edges::{CutControl, EdgeEdit, Segment, Side, Vertex}`
- `pub use links::{`
- `pub use palette::{Paint, Swatch}`
- `pub use references::{Reference, ReferenceKind, ReferenceMenu}`
- `pub use regions::{`
- `pub use shapes::{SHAPE_FIELDS, ShapeKind}`
- `pub use words::{`
- `pub struct Picture`
- `pub struct Draft`
- `pub fn picture`
- `pub fn preview`
- `pub fn preview_text`
- `pub fn preview_images`
- `pub fn command`

## crates/studio/src/code/plan.rs

- `pub struct DocketPlan`
- `pub fn changes`
- `pub fn checked_outcome`
- `pub fn plan_docket_edit`
- `pub fn plan_with_verified_empty_pages`

## crates/studio/src/code/units.rs

- `pub enum PhysicalUnit`
- `pub fn display`
- `pub struct Measurement<'a>`
- `pub fn measure`

## crates/studio/src/code.rs

- `pub mod bindings`
- `pub mod focus`
- `pub use paper::{Paper, TrimComparison}`
- `pub mod picture_trial`
- `pub use units::{Measurement, PhysicalUnit, measure}`
- `pub use plan::{DocketPlan, plan_docket_edit, plan_with_verified_empty_pages}`
- `pub struct Diagnostic`
- `pub fn format_docket`

## crates/studio/src/lib.rs

- `pub enum Target`
- `pub fn text`
- `pub type Selection`
- `pub fn single`
- `pub fn toggle`
- `pub enum ObjectAction`
- `pub const ALL: [Self`
- `pub fn label`
- `pub enum ObjectKind`
- `pub fn check`
- `pub fn actions`
- `pub fn field_text`
- `pub mod panel`
- `pub use panel::PanelRows`
- `pub mod code`
- `pub mod pages`
- `pub mod pagination`

## crates/studio/src/pages/commands.rs

- `pub struct Target<I>`
- `pub fn resolve`
- `pub enum Edit<I`
- `pub const BUTTONS: [Self`
- `pub const fn labels`
- `pub fn check`
- `pub enum Step`
- `pub const fn labels`
- `pub fn destination`
- `pub enum DocketAction`
- `pub const fn label`
- `pub fn check`
- `pub fn resolve_page`

## crates/studio/src/pages/dockets.rs

- `pub fn ordered`
- `pub enum DocketEdit<'a>`
- `pub enum EditError`
- `pub fn action`
- `pub fn apply`

## crates/studio/src/pages/roles.rs

- `pub fn protection`
- `pub enum PageEdit`
- `pub const fn label`
- `pub fn change`
- `pub fn apply`

## crates/studio/src/pages.rs

- `pub mod commands`
- `pub mod dockets`
- `pub mod roles`
- `pub struct Page<'a>`
- `pub enum Row<'a>`
- `pub fn rows<'a>`
- `pub fn rows_with_defaults<'a>`

## crates/studio/src/pagination/allocation/linked.rs

- `pub struct LinkedRun`
- `pub struct Fit`
- `pub fn linked_flow`

## crates/studio/src/pagination/allocation.rs

- `pub use linked::{Fit, LinkedRun, linked_flow}`
- `pub struct Demand<'a>`
- `pub struct Allocation`
- `pub fn allocate`
- `pub fn allocate_contents`
- `pub fn measured_fragments`

## crates/studio/src/pagination/contraction.rs

- `pub enum HostUse`
- `pub enum Evidence`
- `pub enum Keep`
- `pub enum Unknown`
- `pub enum Decision`
- `pub fn review_surplus`

## crates/studio/src/pagination/destinations.rs

- `pub struct Placements`
- `pub struct Destinations`
- `pub struct Destination<'a>`
- `pub fn confirm_destinations`
- `pub enum Reading<'a>`
- `pub fn confirm_sequence`
- `pub fn confirm_reading`
- `pub fn content`
- `pub fn object`
- `pub fn side_count`
- `pub fn resolve`

## crates/studio/src/pagination/flow.rs

- `pub fn flow`

## crates/studio/src/pagination/output.rs

- `pub struct Side`
- `pub fn output_plan`

## crates/studio/src/pagination/protection.rs

- `pub enum Target`
- `pub fn page`
- `pub fn content`
- `pub enum Intent`
- `pub fn protection`

## crates/studio/src/pagination/session.rs

- `pub struct Review`
- `pub fn layout`
- `pub fn outcome`
- `pub struct Session`
- `pub fn new`
- `pub fn document`
- `pub fn focus`
- `pub fn dirty`
- `pub fn mark_saved`
- `pub fn history_depth`
- `pub fn last_reads`
- `pub fn prepare`
- `pub fn destinations`
- `pub fn apply`
- `pub fn replay`

## crates/studio/src/pagination/settle.rs

- `pub fn confirm_projection`

## crates/studio/src/pagination.rs

- `pub mod contraction`
- `pub use destinations::{`
- `pub use flow::flow`
- `pub mod protection`
- `pub use allocation::{`
- `pub use output::{Side, output_plan}`
- `pub use session::{Review, Session}`
- `pub use settle::confirm_projection`
- `pub struct Limits`
- `pub struct Reference`
- `pub struct Fragment`
- `pub struct Layout`
- `pub struct Input<'a>`
- `pub struct Pass`
- `pub enum Error`
- `pub fn message`

## crates/studio/src/panel.rs

- `pub const COLUMN: u16`
- `pub const TABS: i64`
- `pub struct PanelRows<A>`
- `pub fn new`
- `pub fn content_height`
- `pub fn max_scroll`
- `pub fn scroll`
- `pub fn visible`
- `pub fn hit`
- `pub fn contains`

## crates/text-seam/src/breaks.rs

- `pub enum BreakError`
- `pub struct Breaks<'a>`
- `pub enum Reach`
- `pub enum Retarget`
- `pub fn breaks<'b>`
- `pub fn affected`
- `pub fn compare`

## crates/text-seam/src/cache.rs

- `pub struct Checked`
- `pub struct Cache<'doc>`
- `pub struct CompositionPlan<'a>`
- `pub fn compose`

## crates/text-seam/src/cursor/composition.rs

- `pub fn compose`
- `pub fn check`

## crates/text-seam/src/flow.rs

- `pub struct Room`
- `pub struct Flow<'a>`
- `pub enum Failure`
- `pub enum End`
- `pub struct Stop`
- `pub enum Fallback`
- `pub fn name`
- `pub fn sentence`
- `pub struct Run`
- `pub struct Slot`
- `pub struct Row`
- `pub trait Engine`
- `pub struct Layout<'a>`
- `pub fn new`
- `pub fn with_clearance`
- `pub fn dedicated_first`
- `pub fn rooms`
- `pub fn question`
- `pub struct StripRequest`
- `pub trait Clearance: std::fmt::Debug`

## crates/text-seam/src/lib.rs

- `pub use verity_numbers::length::Length`
- `pub enum Error`
- `pub enum Direction`
- `pub struct Band`
- `pub struct Question<'a>`
- `pub fn new`
- `pub fn paragraph`
- `pub fn formats`
- `pub fn band`
- `pub use spacing::{Boundary, Gap, Ink, Line, Spacing, SpacingError, spacing}`
- `pub use breaks::{BreakError, Breaks, Reach, Retarget}`
- `pub use flow::{`
- `pub use cache::{Cache, Checked, CompositionPlan}`

## crates/text-seam/src/spacing.rs

- `pub enum Boundary`
- `pub struct Spacing`
- `pub fn spacing`
- `pub enum SpacingError`
- `pub struct Ink`
- `pub fn new`
- `pub struct Line`
- `pub struct Gap`
- `pub fn gap`

## crates/window/src/camera.rs

- `pub fn locate`
- `pub fn pan`
- `pub fn zoom`

## crates/window/src/input/edit.rs

- `pub enum Command<'a>`
- `pub enum Overflow`
- `pub struct Review<'doc>`
- `pub fn remainder`
- `pub fn insertion`
- `pub fn proposed`
- `pub fn finish`
- `pub fn review`
- `pub fn review_with<T>`

## crates/window/src/input.rs

- `pub use edit::{Command, Overflow, Review}`
- `pub enum InputError`
- `pub enum Key`
- `pub struct Interaction<'s, 'doc, E>`
- `pub fn new`
- `pub fn layout`
- `pub fn focus`
- `pub fn span`
- `pub fn draw`
- `pub fn targets`
- `pub fn point`
- `pub fn press`
- `pub fn fragments`

## crates/window/src/lib.rs

- `pub use raster::Image`
- `pub struct Camera`
- `pub struct Marks`
- `pub enum Error`
- `pub fn draw`
- `pub use input::{Command, InputError, Interaction, Key, Overflow, Review}`

## crates/window/src/raster.rs

- `pub struct Image`
- `pub fn rows`

## desktop/src/bar.rs

- `pub const HEIGHT: u32`
- `pub const STRIP: u32`
- `pub const FOOT: u32`
- `pub const MAGAZINE_HEIGHT: u32`
- `pub fn footer`
- `pub fn header_height`
- `pub struct Bar`
- `pub enum Menu`
- `pub enum Action`
- `pub fn click`
- `pub fn paint`
- `pub fn mode_name`
- `pub fn tool_hint`

## desktop/src/book/art.rs

- `pub fn object_history`

## desktop/src/book/destination.rs

- `pub fn follow`

## desktop/src/book/history_command.rs

- `pub fn history`

## desktop/src/book/interaction.rs

- `pub fn on_page`
- `pub fn object_input`
- `pub fn peers`

## desktop/src/book/painting.rs

- `pub fn paint`

## desktop/src/book/saving.rs

- `pub fn title`
- `pub fn close`

## desktop/src/book/verification.rs

- `pub fn check_issue`

## desktop/src/book.rs

- `pub struct ParagraphData`
- `pub struct Room`
- `pub struct Text`
- `pub struct Book<'a>`
- `pub fn proxy`

## desktop/src/display.rs

- `pub struct DisplayList`
- `pub enum Command`
- `pub const SUBUNITS: i64`
- `pub fn srgb`
- `pub fn screen_color`
- `pub fn fill`
- `pub fn glyph`
- `pub mod swatch`
- `pub fn serialize<S: Serializer>`
- `pub fn deserialize<'de, D: Deserializer<'de>>`

## desktop/src/editing/recovery_model.rs

- `pub fn ordinary`
- `pub fn linked`
- `pub fn scope`
- `pub fn resume`

## desktop/src/editor/checks.rs

- `pub fn place_test_caret`
- `pub fn trace`
- `pub fn check_geometry`
- `pub fn compare_layout`
- `pub fn try_frame_height`
- `pub fn compare_frames`
- `pub fn check_cache`

## desktop/src/editor/editing.rs

- `pub fn visible_selection`
- `pub fn at_continuation`
- `pub fn publication_tab`
- `pub fn tab`
- `pub fn edit`

## desktop/src/editor/formatting.rs

- `pub fn paragraph_count`
- `pub fn breaks_by_paragraph`
- `pub fn state`
- `pub fn mixed`
- `pub fn cycle_story`
- `pub fn select_all`
- `pub fn format`

## desktop/src/editor/history.rs

- `pub fn history`

## desktop/src/editor/margin.rs

- `pub struct Hover`

## desktop/src/editor/publication.rs

- `pub fn show_slot`
- `pub fn slot_index`
- `pub fn snapshot`
- `pub fn rectangles`
- `pub fn translate`

## desktop/src/editor/resize/finish.rs

- `pub fn finish_resize`

## desktop/src/editor/resize/preview.rs

- `pub fn preview_resize`

## desktop/src/editor/resize.rs

- `pub fn drag_target`
- `pub fn active_frame`
- `pub fn hover_frame`
- `pub fn grip_cursor`
- `pub fn can_scale`
- `pub fn start_resize`
- `pub fn gesture_origin`

## desktop/src/editor/restore.rs

- `pub fn restore`

## desktop/src/editor/sample.rs

- `pub fn sample`

## desktop/src/editor/tools.rs

- `pub enum Mode`
- `pub struct Tools`
- `pub fn spacing`
- `pub fn adjusting`
- `pub fn enabled`
- `pub fn snap`
- `pub fn edge_at`
- `pub fn mode`
- `pub fn tool_cursor`
- `pub fn start_tool`
- `pub fn drag_gap`
- `pub fn finish_gap`

## desktop/src/editor/typography.rs

- `pub fn justify_story`
- `pub fn is_title`
- `pub fn title_size`
- `pub fn check_edges`

## desktop/src/editor.rs

- `pub use margin::Hover`
- `pub use tools::{Mode, Tools}`
- `pub struct Editor<'a>`
- `pub fn is_magazine`
- `pub fn frame_at`
- `pub fn guides`
- `pub fn collapsed`
- `pub fn paint`
- `pub fn image`
- `pub fn point`
- `pub fn click`
- `pub fn key`
- `pub enum Format`
- `pub struct Mixed`
- `pub use sample::sample`

## desktop/src/font.rs

- `pub struct Face`
- `pub const FAMILIES: &[`
- `pub const COLORS: [u32`
- `pub struct Fonts`
- `pub fn load`
- `pub fn width`
- `pub fn label`
- `pub fn draw`
- `pub fn title_metrics`

## desktop/src/view.rs

- `pub struct View`
- `pub fn fit`
- `pub fn portrait`
- `pub fn pixel`
- `pub fn zoom`
- `pub fn center_sheet`
- `pub fn sheet_height`
- `pub fn pan`
- `pub fn resize`
- `pub fn paper`
- `pub fn rect`
- `pub fn screen`

## xtask/src/budget.rs

- `pub fn budget`

## xtask/src/error.rs

- `pub enum GateError`

## xtask/src/exemptions.rs

- `pub fn apply`

## xtask/src/faults.rs

- `pub const BASE_BRANCH: &str`
- `pub const DIFF_FILE: &str`
- `pub const FAULT_PLANTING_ARGS: &[&str]`
- `pub fn step_name`
- `pub fn write_change_diff`
- `pub fn plant_faults`

## xtask/src/gate.rs

- `pub enum Level`
- `pub fn from_word`
- `pub fn word`
- `pub struct GateLock`
- `pub fn take`
- `pub struct Planned`
- `pub fn run`
- `pub fn run_gate`
- `pub fn check_tree`
- `pub fn step_failures`
- `pub fn require_tests`
- `pub fn is_over_budget`
- `pub fn write_maps`
- `pub fn commands`

## xtask/src/hook.rs

- `pub const GATE_LOCK: &str`
- `pub fn names_old_place`
- `pub fn is_subagent`
- `pub fn history_change`
- `pub fn gate_is_running`
- `pub fn edited_path`
- `pub fn shell_folder`
- `pub fn locked_for_shell`
- `pub fn locked_worktree`

## xtask/src/hygiene.rs

- `pub const MAX_SOURCE_LINES: usize`
- `pub enum Finding`
- `pub fn check_file`

## xtask/src/lib.rs

- `pub mod budget`
- `pub mod error`
- `pub mod exemptions`
- `pub mod faults`
- `pub mod gate`
- `pub mod hook`
- `pub mod hygiene`
- `pub mod manifest`
- `pub mod maps`
- `pub mod parts`
- `pub mod proofs`
- `pub mod report`
- `pub mod steps`
- `pub mod walk`

## xtask/src/manifest.rs

- `pub fn read_manifest`
- `pub fn unread_lines`

## xtask/src/maps.rs

- `pub const MAPS_FOLDER: &str`
- `pub struct SourceFile`
- `pub struct Maps`
- `pub fn build`
- `pub fn public_items`

## xtask/src/parts.rs

- `pub const PROGRAM: &str`
- `pub const OUTSIDE_PREFIX: &str`
- `pub struct PartRule`
- `pub const PARTS: &[PartRule]`
- `pub struct Manifest`
- `pub enum Violation`
- `pub fn allowed_for`
- `pub fn check`

## xtask/src/proofs.rs

- `pub struct Proof`
- `pub const PROOFS: &[Proof]`
- `pub fn args`
- `pub fn require_result`

## xtask/src/report.rs

- `pub fn say`
- `pub fn warn`

## xtask/src/steps.rs

- `pub struct StepResult`
- `pub fn run`
- `pub fn run_in`

## xtask/src/walk.rs

- `pub fn text_files`
- `pub fn shown`
- `pub fn is_rust_source`

## xtask/tests/cases.rs

- `pub fn first`
- `pub struct Second`
- `pub const THIRD: u8`
