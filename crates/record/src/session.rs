//! A checked session retaining the original writer lock through each append.
//! The pinned handle is rechecked before publication. An uncertain result
//! requires closing the session and inspecting the file before any retry.
use crate::append::{SessionAdmission, admit_group_for_session, split};
use crate::append_io::commit;
use crate::disk::{Disk, LocalDisk};
use crate::{AppendOutcome, CheckedState, GroupEdit, RecordError, SealedRecord};
use std::fs::File;
use std::io::Seek;
use std::path::Path;
use verity_document::Document;

/// An open, OS-locked publication session keeping the verified tip revision live in memory.
pub struct RecordSession<T = CheckedState> {
    file: File,
    path: std::path::PathBuf,
    closed: bool,
    state: Box<T>,
    remaining: Option<u64>,
}

impl RecordSession {
    /// Lock the file, verify its chain and retain the open handle for subsequent appends.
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
            path: path.to_owned(),
            closed: false,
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

    /// Recheck the stored chain before writing the admitted group to the pinned handle,
    /// updating the in-memory `Document` tip and byte cursor only on success.
    /// # Errors
    /// Refuses stale expected heads, invalid edits, or storage errors. Reopen after a failed commit.
    pub fn append_group(&mut self, edit: GroupEdit) -> Result<AppendOutcome, RecordError> {
        if self.closed {
            return Err(RecordError::checked(
                crate::RecordRefusal::ChangedElsewhere,
                crate::InTheWay::None,
                self.state.clone(),
            ));
        }
        let expected = edit.expected;
        let admission = admit_group_for_session(&self.state, self.remaining, edit)
            .map_err(|(name, cause)| RecordError::checked(name, cause, self.state.clone()))?;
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
            } => self.commit_group(&body, writes, next_document),
        }
    }
    fn commit_group(
        &mut self,
        body: &crate::FieldValue,
        writes: Vec<verity_document::Write>,
        next_document: Document,
    ) -> Result<AppendOutcome, RecordError> {
        let mut disk = LocalDisk;
        let prev_len = self.state.report.captured_len;
        self.closed = true;
        let mut handle = self.file.try_clone().map_err(RecordError::read)?;

        handle.rewind().map_err(RecordError::read)?;
        let checked = crate::inspect::inspect_handle(&mut disk, handle)?;
        if checked.project != self.state.project
            || checked.report != self.state.report
            || checked.starting_snapshot != self.state.starting_snapshot
        {
            return Err(RecordError::checked(
                crate::RecordRefusal::ChangedElsewhere,
                crate::InTheWay::None,
                self.state.clone(),
            ));
        }
        let result = commit(
            &self.path,
            checked.file,
            self.state.clone(),
            body,
            writes,
            &mut disk,
        )?;
        let AppendOutcome::Accepted {
            change: head,
            byte_len: end,
            ..
        } = result
        else {
            return Ok(result);
        };
        self.closed = false;
        let appended = end.saturating_sub(prev_len);
        if let Some(rem) = &mut self.remaining {
            *rem = rem.saturating_sub(appended);
        }
        self.state.document = next_document;
        self.state.report.last_joined = Some(head);
        self.state.report.state_at = Some(head);
        self.state.report.verified_end = end;
        self.state.report.captured_len = end;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ActorKind, RecordRefusal, create_new, open_file};
    use std::io::{Read, SeekFrom, Write};
    use verity_document::{
        Alignment, BaseStyle, Change, DocketFacts, Facing, Formats, Identity, PageSize,
        ProjectFacts, ProjectStart, Slant,
    };
    use verity_numbers::length::Length;

    fn start_project() -> Result<ProjectStart, String> {
        Ok(ProjectStart {
            project: ProjectFacts {
                title: "Session Book".into(),
                author: "Carbon".into(),
                language: "en".into(),
            },
            docket: DocketFacts {
                name: "Main".into(),
                pagination: verity_document::DocketPagination::legacy(Facing::Single, 1),
            },
            style: BaseStyle {
                name: "Base".into(),
                formats: Formats {
                    family: "Text Serif".into(),
                    size: Length::new(508_000).map_err(|err| format!("{err:?}"))?,
                    weight: 400,
                    slant: Slant::Upright,
                    language: "en".into(),
                    alignment: Alignment::Start,
                    leading: Length::new(609_600).map_err(|err| format!("{err:?}"))?,
                    start_indent: Length::ZERO,
                    end_indent: Length::ZERO,
                    first_indent: Length::ZERO,
                    space_before: Length::ZERO,
                    space_after: Length::ZERO,
                    hyphenation: true,
                },
            },
        })
    }

    #[test]
    fn pinned_session_appends_multiple_groups_without_reopen_and_blocks_competing_writer()
    -> Result<(), String> {
        let dir = std::env::temp_dir().join(format!(
            "verity-session-{}-{:?}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|err| format!("{err:?}"))?
                .as_nanos()
        ));
        std::fs::create_dir(&dir).map_err(|err| format!("{err:?}"))?;
        let path = dir.join("pinned.verity");
        let created = create_new(
            &path,
            [7_u8; 32],
            ActorKind::Person,
            "John",
            None,
            start_project()?,
        )
        .map_err(|err| format!("{err:?}"))?;

        let mut session = RecordSession::open(&path).map_err(|err| format!("{err:?}"))?;
        assert_eq!(session.head(), Some(created.head));
        // Competing writer is rejected immediately by OS lock while RecordSession holds the handle.
        let competing = RecordSession::open(&path);
        assert!(matches!(
            competing,
            Err(err) if err.refusal.name == RecordRefusal::OpenElsewhere.name()
        ));

        let page_size = PageSize {
            width: Length::new(30_240_000).map_err(|err| format!("{err:?}"))?,
            height: Length::new(42_768_000).map_err(|err| format!("{err:?}"))?,
        };
        for i in 0..5_usize {
            let head = session.head().ok_or("Missing head")?;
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
                .map_err(|err| format!("{err:?}"))?;
            assert!(matches!(outcome, AppendOutcome::Accepted { .. }));
        }
        assert_eq!(session.document().pages().count(), 5);
        let final_head = session.head();
        drop(session);

        // Reopen cleanly from scratch and verify exact bit-identical replay.
        let reopened = open_file(&path).map_err(|err| format!("{err:?}"))?;
        assert_eq!(reopened.report.state_at, final_head);
        assert_eq!(reopened.document.pages().count(), 5);
        drop(reopened);
        damage(&path, final_head.ok_or("Missing head")?)?;
        std::fs::remove_file(&path).map_err(|err| format!("{err:?}"))?;
        std::fs::remove_dir(dir).map_err(|err| format!("{err:?}"))?;
        Ok(())
    }
    fn damage(path: &Path, final_head: SealedRecord) -> Result<(), String> {
        // Simulate same-size media damage through the original locked handle.
        let mut live = RecordSession::open(path).map_err(|err| format!("{err:?}"))?;

        let mut byte = [0; 1];
        live.file
            .seek(SeekFrom::End(-1))
            .map_err(|err| format!("{err:?}"))?;
        live.file
            .read_exact(&mut byte)
            .map_err(|err| format!("{err:?}"))?;
        live.file
            .seek(SeekFrom::End(-1))
            .map_err(|err| format!("{err:?}"))?;
        live.file
            .write_all(&[byte[0] ^ 1])
            .map_err(|err| format!("{err:?}"))?;
        live.file.sync_all().map_err(|err| format!("{err:?}"))?;
        let edit = || GroupEdit {
            expected: final_head,
            actor: 1,
            time: None,
            commands: vec![Change::SetTitle("Damaged".into())],
            worked_from: vec![],
        };
        assert!(live.append_group(edit()).is_err());
        assert!(live.closed);
        assert!(live.append_group(edit()).is_err());
        assert_eq!(
            live.byte_len(),
            live.file
                .metadata()
                .map_err(|err| format!("{err:?}"))?
                .len()
        );
        drop(live);
        Ok(())
    }
}

#[path = "publication_session.rs"]
pub mod magazine;
