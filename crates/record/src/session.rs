//! Pinned, OS-locked in-memory `RecordSession` holding one open `.verity` file handle and
//! verified tip state across sequential edits — eliminating stateless path re-opens, whole-file
//! SHA-256 re-verification, and external two-database coordination (CF-08 / CF-09).
//! Used by: interactive hosts and integration tests.

use crate::append::{SessionAdmission, admit_group_for_session, split};
use crate::append_io::commit_on_handle;
use crate::disk::{Disk, LocalDisk};
use crate::{AppendOutcome, CheckedState, GroupEdit, RecordError, SealedRecord};
use std::fs::File;
use std::path::Path;
use verity_document::Document;

/// An open, OS-locked publication session keeping the verified tip revision live in memory.
pub struct RecordSession {
    file: File,
    state: Box<CheckedState>,
    remaining: Option<u64>,
}

impl RecordSession {
    /// Lock the file once, verify its chain once, and hold the handle open for `O(Δ)` appends.
    /// # Errors
    /// Returns `OpenElsewhere` if another writer holds the OS lock, or any inspection failure.
    pub fn open(path: &Path) -> Result<Self, RecordError> {
        let mut disk = LocalDisk;
        let file = disk.lock(path)?;
        let view = crate::inspect::inspect_handle(&mut disk, file)?;
        let remaining = view.remaining;
        let (file, state) = split(view);
        let remaining = remaining.or_else(|| crate::append::initial_remaining(&state));
        Ok(Self {
            file,
            state,
            remaining,
        })
    }

    /// Borrow the verified in-memory `Document` tip with zero disk I/O.
    pub fn document(&self) -> &Document {
        &self.state.document
    }

    /// Borrow the full checked state evidence.
    pub fn state(&self) -> &CheckedState {
        &self.state
    }

    /// The current verified tip record head, if joined.
    pub fn head(&self) -> Option<SealedRecord> {
        self.state.report.state_at
    }

    /// Current verified file byte length.
    pub fn byte_len(&self) -> u64 {
        self.state.report.captured_len
    }

    /// Admit and append a grouped change directly to the pinned open handle in `O(Δ)` I/O,
    /// updating the in-memory `Document` tip and byte cursor without re-reading the file.
    /// # Errors
    /// Refuses stale expected heads, invalid edits, or storage errors while leaving the session intact.
    pub fn append_group(&mut self, edit: GroupEdit) -> Result<AppendOutcome, RecordError> {
        let expected = edit.expected;
        let admission = admit_group_for_session(&self.state, self.remaining, edit).map_err(
            |(name, cause)| RecordError::checked(name, cause, self.state.clone()),
        )?;
        match admission {
            SessionAdmission::Nothing => Ok(AppendOutcome::NothingToAdd {
                head: expected,
                state: self.state.clone(),
            }),
            SessionAdmission::Inspect(reason) => Ok(AppendOutcome::InspectionOnly {
                reason,
                state: self.state.clone(),
            }),
            SessionAdmission::Append {
                body,
                writes,
                next_document,
            } => {
                let mut disk = LocalDisk;
                let prev_len = self.state.report.captured_len;
                let (head, end) = commit_on_handle(&mut self.file, &self.state, &body, &mut disk)?;
                let appended = end.saturating_sub(prev_len);
                if let Some(rem) = &mut self.remaining {
                    *rem = rem.saturating_sub(appended);
                }
                self.state.document = next_document;
                self.state.report.last_joined = Some(head);
                self.state.report.state_at = Some(head);
                self.state.report.verified_end = end;
                self.state.report.captured_len = end;
                Ok(AppendOutcome::Accepted {
                    project: self.state.project,
                    change: head,
                    byte_len: end,
                    writes,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ActorKind, RecordRefusal, create_new, open_file};
    use verity_document::{
        Alignment, BaseStyle, Change, DocketFacts, Facing, Formats, Identity, PageSize,
        ProjectFacts, ProjectStart, Slant,
    };
    use verity_numbers::length::Length;

    fn start_project() -> ProjectStart {
        ProjectStart {
            project: ProjectFacts {
                title: "Session Book".into(),
                author: "Carbon".into(),
                language: "en".into(),
            },
            docket: DocketFacts {
                name: "Main".into(),
                facing: Facing::Single,
                first_number: 1,
            },
            style: BaseStyle {
                name: "Base".into(),
                formats: Formats {
                    family: "Text Serif".into(),
                    size: Length::new(508_000).unwrap(),
                    weight: 400,
                    slant: Slant::Upright,
                    language: "en".into(),
                    alignment: Alignment::Start,
                    leading: Length::new(609_600).unwrap(),
                    start_indent: Length::ZERO,
                    end_indent: Length::ZERO,
                    first_indent: Length::ZERO,
                    space_before: Length::ZERO,
                    space_after: Length::ZERO,
                    hyphenation: true,
                },
            },
        }
    }

    #[test]
    fn pinned_session_appends_multiple_groups_without_reopen_and_blocks_competing_writer() {
        let dir = std::env::temp_dir().join("verity_carbon21_session_test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("pinned.verity");
        let _ = std::fs::remove_file(&path);
        let created = create_new(
            &path,
            [7_u8; 32],
            ActorKind::Person,
            "John",
            None,
            start_project(),
        )
        .unwrap();

        let mut session = RecordSession::open(&path).unwrap();
        assert_eq!(session.head(), Some(created.head));
        // Competing writer is rejected immediately by OS lock while RecordSession holds the handle.
        let competing = RecordSession::open(&path);
        assert!(matches!(
            competing,
            Err(err) if err.refusal.name == RecordRefusal::OpenElsewhere.name()
        ));

        let page_size = PageSize {
            width: Length::new(30_240_000).unwrap(),
            height: Length::new(42_768_000).unwrap(),
        };
        for i in 0..5_usize {
            let head = session.head().unwrap();
            let outcome = session
                .append_group(GroupEdit {
                    expected: head,
                    actor: 1,
                    time: None,
                    commands: vec![
                        Change::SetTitle(format!("Edition {}", i + 1)),
                        Change::AddPage(Identity::STARTING_DOCKET, i, page_size),
                    ],
                    worked_from: Vec::new(),
                })
                .unwrap();
            assert!(matches!(outcome, AppendOutcome::Accepted { .. }));
        }
        assert_eq!(session.document().pages().count(), 5);
        let final_head = session.head();
        drop(session);

        // Reopen cleanly from scratch and verify exact bit-identical replay.
        let reopened = open_file(&path).unwrap();
        assert_eq!(reopened.report.state_at, final_head);
        assert_eq!(reopened.document.pages().count(), 5);
        let _ = std::fs::remove_file(&path);
    }
}
