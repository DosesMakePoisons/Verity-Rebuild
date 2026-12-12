# Public item map

Made by `cargo xtask maps`. Do not edit by hand.

## crates/document/src/change.rs

- `pub enum Change`
- `pub enum Outcome`
- `pub fn apply`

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

## crates/document/src/formats.rs

- `pub fn page_format`
- `pub fn page_definition`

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

- `pub use change::{Change, Outcome}`
- `pub use document::Document`
- `pub use findings::{Broken, Finding}`
- `pub use identity::{Identity, IdentityCounter}`
- `pub use model::{`
- `pub use refusal::Refusal`
- `pub use replay::{Direction, ReplayError, Write}`
- `pub use rows::LiveRow`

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
- `pub struct PageFacts`
- `pub struct PageFormat`
- `pub enum Own`
- `pub struct Row`
- `pub struct Snapshot`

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
- `pub mod measure`
- `pub mod quarter_turn`
- `pub mod ratio`
- `pub mod refusal`
- `pub mod rounding`
- `pub mod skew`
- `pub mod unrounded`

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

## crates/record/src/append.rs

- `pub fn append_title`

## crates/record/src/append_probe.rs

- `pub struct AppendProbe`
- `pub fn with_append_probe<T>`

## crates/record/src/append_types.rs

- `pub struct TitleEdit`
- `pub enum SourceName`
- `pub enum NotYetBuilt`
- `pub struct CheckedState`
- `pub enum AppendOutcome`
- `pub struct AttemptedAppend`
- `pub struct StorageError`
- `pub struct AppendFailure`

## crates/record/src/asset_stream.rs

- `pub struct AssetBytes<'a>`

## crates/record/src/changes.rs

- `pub struct ChangeInspection`
- `pub fn inspect_changes`

## crates/record/src/digest.rs

- `pub fn fingerprint`

## crates/record/src/export.rs

- `pub fn document_fields`

## crates/record/src/faults.rs

- `pub enum IoPoint`
- `pub struct IoFault`
- `pub fn with_io_faults<T>`
- `pub use active::{IoFault, with_io_faults}`

## crates/record/src/fields.rs

- `pub struct DocumentFields`
- `pub enum FieldValue`
- `pub enum FieldGroup`
- `pub enum RecordError`

## crates/record/src/inspect/assets.rs

- `pub use crate::asset_stream::AssetBytes`
- `pub fn asset_bytes`

## crates/record/src/inspect.rs

- `pub use assets::AssetBytes`
- `pub struct Inspection`
- `pub fn inspect_first_file`

## crates/record/src/journal.rs

- `pub struct JournalInspection`
- `pub struct AppliedTitle`
- `pub struct UnsupportedRecord`
- `pub fn inspect_journal`

## crates/record/src/lib.rs

- `pub use append::append_title`
- `pub use append_types::{`
- `pub mod test_support`
- `pub use crate::append_probe::{AppendProbe, with_append_probe}`
- `pub use crate::faults::{IoFault, IoPoint, with_io_faults}`
- `pub use changes::{ChangeInspection, inspect_changes}`
- `pub use digest::fingerprint`
- `pub use export::document_fields`
- `pub use fields::{DocumentFields, FieldGroup, FieldValue, RecordError}`
- `pub use inspect::{AssetBytes, Inspection, inspect_first_file}`
- `pub use journal::{AppliedTitle, JournalInspection, UnsupportedRecord, inspect_journal}`
- `pub use project::open_document`
- `pub use refusal::RecordRefusal`
- `pub use types::{`
- `pub use write::create_new`

## crates/record/src/project.rs

- `pub fn open_document`

## crates/record/src/refusal.rs

- `pub enum RecordRefusal`
- `pub const fn name`
- `pub const fn sentence`

## crates/record/src/types.rs

- `pub enum ActorKind`
- `pub struct Actor`
- `pub struct SealedRecord`
- `pub struct Created`
- `pub enum Coverage`
- `pub struct Position`
- `pub enum InTheWay`
- `pub struct FileFinding`
- `pub struct Report`
- `pub struct FileRefusal`
- `pub struct FileFailure`

## crates/record/src/write.rs

- `pub fn create_new`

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
- `pub fn run_gate`
- `pub fn check_tree`
- `pub fn step_failures`
- `pub fn is_over_budget`
- `pub fn write_maps`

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

## xtask/src/report.rs

- `pub fn say`
- `pub fn warn`

## xtask/src/steps.rs

- `pub struct StepResult`
- `pub fn run`

## xtask/src/walk.rs

- `pub fn text_files`
- `pub fn shown`
- `pub fn is_rust_source`

## xtask/tests/cases.rs

- `pub fn first`
- `pub struct Second`
- `pub const THIRD: u8`
