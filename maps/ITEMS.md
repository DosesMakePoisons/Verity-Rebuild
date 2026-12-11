# Public item map

Made by `cargo xtask maps`. Do not edit by hand.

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
