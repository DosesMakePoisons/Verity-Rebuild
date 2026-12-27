//! Own the physical file association for one open issue. The attempt lives
//! here, independently of a disposable writer and of the editor's dirty flags.
use super::*;
use magazine::{Attempt, Resolution};
use std::io::{self, ErrorKind};
use std::os::windows::fs::OpenOptionsExt;
use verity_document::Document;
use winapi_util::file::information;

mod reconciliation;

/// The file behind one open issue. Used by Book for opening, saving and recovery.
pub(super) struct IssueFile {
    // The writer closes before the files that storage holds open.
    pub(super) writer: Option<RecordSession<magazine::Tip>>,
    pub(super) storage: Storage,
    pub(super) path: Option<PathBuf>,
    /// The name offered when saving an issue that has no path yet.
    pub(super) untitled: &'static str,
    pub(super) hash: [u8; 32],
    pub(super) identity: Option<recovery::Identity>,
    /// The file is a journal, so Save adds to its end.
    pub(super) journal: bool,
    /// The issue was opened from a backup, so Save must make a new copy.
    pub(super) recovering: bool,
    /// Bytes written by the latest successful save.
    pub(super) last_bytes: usize,
}

impl IssueFile {
    pub(super) fn new(path: Option<PathBuf>, hash: [u8; 32]) -> Self {
        Self {
            writer: None,
            storage: Storage::default(),
            path,
            untitled: "Untitled",
            hash,
            identity: None,
            journal: false,
            recovering: false,
            last_bytes: 0,
        }
    }

    pub(super) fn caption_failure(&self, error: String) -> String {
        let Some(p) = &self.storage.pending else {
            return error;
        };
        format!(
            "Could not confirm the caption. {} Check the issue and its backup before submitting another proposal.",
            p.cause
        )
    }

    pub(super) fn claim_writer(&mut self, path: &Path) -> R<()> {
        #[cfg(test)]
        regression::page_baseline::pending::storage_entry();
        if self.storage.pending() {
            return Err(self.storage.message());
        }
        if self.writer.is_some() {
            return Ok(());
        }

        let attempt = Attempt::new(self.storage.length, self.hash);
        let claim = RecordSession::open_magazine(path, self.hash).and_then(|writer| {
            let pins = self.storage.pins(path)?;
            writer.check_claim(&mut |file, backup| pins.check(file, backup))?;
            Ok(writer)
        });
        match claim {
            Ok(writer) => self.writer = Some(writer),
            Err(error) => {
                self.failed(attempt, error, &[]);
                return Err(self.storage.message());
            }
        }
        Ok(())
    }

    /// Adds the next revision to the end of the file. False means the write failed and the
    /// attempt is recorded, so the caller must check what reached the disk.
    fn append(
        &mut self,
        path: &Path,
        (document, parts): (&Document, magazine::Parts),
        pages: &[Page],
    ) -> R<bool> {
        self.claim_writer(path)?;
        let writer = self.writer.as_mut().ok_or("Missing writer")?;
        let mut attempt = Attempt::new(self.storage.length, self.hash);
        let pins = ok(self.storage.pins(path))?;
        match writer.replace_checked((document, parts), &mut attempt, &mut |file, backup| {
            pins.check(file, backup)
        }) {
            Ok((hash, added)) => {
                self.hash = hash;
                self.last_bytes = added;
                self.storage.length += added as u64;
                Ok(true)
            }
            Err(error) => {
                self.failed(attempt, error, pages);
                Ok(false)
            }
        }
    }

    /// Installs a fresh copy at `path` and makes it the open file.
    pub(super) fn install(&mut self, path: &Path, data: &[u8]) -> R<()> {
        let installation = recovery::install(path, data)?;
        let storage = Storage::installed(path, installation.id, data.len()).map_err(|e| {
            format!(
                "A copy was created at {} but cannot be protected. Keep your work open. {e}",
                path.display()
            )
        })?;
        let rescue = self.storage.rescue();
        self.storage = storage;
        if rescue {
            self.storage.notice =
                Some("Saved a new copy. The original still needs checking.".into());
        }
        self.recovering = false;
        self.writer = None;
        self.journal = true;
        self.last_bytes = data.len();
        self.hash = fingerprint(data);
        self.identity = Some(installation.id);
        self.path = Some(path.into());
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Storage {
    pins: Option<Pins>,
    length: u64,
    pending: Option<Pending>,
    pub(super) notice: Option<String>,
}

struct Pins {
    path: PathBuf,
    folder: recovery::Folder,
    primary: fs::File,
    backup: Option<fs::File>,
}

struct Pending {
    attempt: Attempt,
    cause: String,
    state: State,
    pages: Vec<Page>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum State {
    Inspect,
    Retry,
    Incomplete,
    Frozen,
}

fn conflict() -> io::Error {
    io::Error::new(
        ErrorKind::InvalidData,
        "The publication or its backup changed or has another name",
    )
}
fn pin(path: &Path) -> io::Result<fs::File> {
    fs::File::options()
        .read(true)
        .share_mode(3)
        .custom_flags(0x0020_0000)
        .open(path)
}

impl Pins {
    fn inspect(&mut self, attempt: &Attempt, finish: bool) -> io::Result<Resolution> {
        let path = self.path.clone();
        let known = self.backup.is_some();
        attempt.inspect(
            &path,
            finish,
            (known, &mut |file, backup| self.check(file, backup)),
        )
    }
    fn check(&mut self, handle: &fs::File, backup: bool) -> io::Result<()> {
        self.folder.check().map_err(|_| conflict())?;
        let id = recovery::identity(handle).map_err(|_| conflict())?;
        let name = if backup {
            recovery::sibling(&self.path)
        } else {
            self.path.clone()
        };
        let named = pin(&name)?;
        if recovery::identity(&named).map_err(|_| conflict())? != id
            || information(handle)?.number_of_links() != 1
        {
            return Err(conflict());
        }
        let held = if backup {
            self.backup.get_or_insert(named)
        } else {
            &self.primary
        };
        if recovery::identity(held).map_err(|_| conflict())? != id {
            return Err(conflict());
        }
        Ok(())
    }
}

impl Storage {
    pub(super) fn open(path: &Path, primary: fs::File, len: usize) -> R<Self> {
        let folder = recovery::Folder::guard(path)?;
        let named = ok(pin(path))?;
        if recovery::identity(&primary)? != recovery::identity(&named)? {
            return Err(conflict().to_string());
        }
        Ok(Self {
            pins: Some(Pins {
                path: path.into(),
                folder,
                primary,
                backup: None,
            }),
            length: len as u64,
            ..Self::default()
        })
    }

    fn installed(path: &Path, id: recovery::Identity, len: usize) -> R<Self> {
        let file = ok(pin(path))?;
        if recovery::identity(&file)? != id {
            return Err(conflict().to_string());
        }
        Self::open(path, file, len)
    }

    pub(super) fn pending(&self) -> bool {
        self.pending.is_some()
    }
    pub(super) fn attempt_state(&self) -> Option<State> {
        self.pending.as_ref().map(|p| p.state)
    }
    pub(super) fn incomplete(&self) -> bool {
        self.pending
            .as_ref()
            .is_some_and(|p| p.state == State::Incomplete)
    }
    pub(super) fn rescue(&self) -> bool {
        self.pending
            .as_ref()
            .is_some_and(|p| p.state != State::Retry)
    }
    fn pins(&mut self, path: &Path) -> io::Result<&mut Pins> {
        self.pins
            .as_mut()
            .filter(|p| p.path == path)
            .ok_or_else(conflict)
    }
    fn message(&self) -> String {
        let Some(p) = &self.pending else {
            return "Keep this issue open.".into();
        };
        let next = match p.state {
            State::Retry => "The previous issue is intact. Save again when the file is available.",
            State::Inspect => "Save again to check the files, or use Save As.",
            State::Incomplete => {
                "The backup is incomplete. Use Save to review Finish backup, or Save As for a new copy."
            }
            State::Frozen => {
                "Visible changes may be incomplete. Save As under a new name. Reopening may still leave this file blocked."
            }
        };
        format!(
            "Save problem. {} The last verified file held {} bytes. Your edits, artwork and history remain open. {next}",
            p.cause, self.length
        )
    }
    fn freeze_if(&mut self, freeze: bool) {
        if freeze {
            self.freeze();
        }
    }
    fn freeze(&mut self) {
        if let Some(p) = &mut self.pending {
            p.state = State::Frozen;
        }
        self.pins = None;
    }
}

impl Book<'_> {
    pub(super) fn append_journal(&mut self, path: &Path, parts: magazine::Parts) -> R<()> {
        #[cfg(test)]
        regression::page_baseline::pending::storage_entry();
        self.disk.storage.notice = None;
        if self.confirm_previous(path, &parts)? {
            return Ok(());
        }
        if self.disk.append(
            path,
            (&self.work.live.document, parts),
            &self.work.doc.pages,
        )? {
            self.mark_saved();
            return Ok(());
        }
        self.after_refusal(path)
    }
}
