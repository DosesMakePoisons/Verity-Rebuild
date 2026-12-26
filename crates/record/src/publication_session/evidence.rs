//! A synchronous magazine write receipt. Never persisted or inferred from UI state.
use super::{
    Parts, RecordSession, Tip, Verified, changed, contents, fingerprint, fs, io, links, read,
    transfer, verify, wire,
};
use std::{io::Seek, path::Path};
use verity_document::Document;

/// Check the claimed handle against the opening and keep its identity pinned.
/// The flag distinguishes the backup from the primary.
pub type CheckFile<'a> = dyn FnMut(&fs::File, bool) -> io::Result<()> + 'a;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Revision {
    pub(super) len: u64,
    pub(super) hash: [u8; 32],
}
impl Revision {
    fn of(data: &[u8]) -> Self {
        Self {
            len: wire::to_count(data.len()),
            hash: fingerprint(data),
        }
    }
}

/// Last operation entered. Moving beyond a sync means it succeeded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    /// Acquire and verify the original.
    #[default]
    Check,
    /// Claim and verify the previous generation.
    Backup,
    /// Extend the backup.
    MirrorWrite,
    /// Flush the backup.
    MirrorSync,
    /// Read the finished backup.
    MirrorRead,
    /// Check names again before writing.
    Name,
    /// Extend the primary.
    Write,
    /// Flush the primary.
    Sync,
    /// Read the finished primary.
    Read,
}

/// Trusted references and ordered evidence for one attempted replacement.
pub struct Attempt {
    prior: Revision,
    pub(super) target: Option<Revision>,
    pub(super) phase: Phase,
    pub(super) created: bool,
    pub(super) start: Option<u64>,
    pub(super) fragment: Option<Revision>,
    pub(super) conflict: bool,
}

/// Result of a fresh exclusive inspection. No automatic primary writes.
pub enum Resolution {
    /// Exact prior generation. Retain both claims through the next attempt.
    Retry(RecordSession<Tip>),
    /// Confirmed intended generation and exact prior backup.
    Saved(RecordSession<Tip>),
    /// Explicit consent required for a proven interrupted backup.
    Incomplete,
    /// Backup finished separately. The publication is still unsaved.
    Finished,
}
impl Attempt {
    /// Bind to the full previous length and digest.
    pub fn new(len: u64, hash: [u8; 32]) -> Self {
        Self {
            prior: Revision { len, hash },
            target: None,
            phase: Phase::Check,
            created: false,
            start: None,
            fragment: None,
            conflict: false,
        }
    }
    /// Last step entered by this attempt.
    pub fn phase(&self) -> Phase {
        self.phase
    }
    /// Full expected generation if a patch was prepared.
    pub fn intended(&self) -> Option<(u64, [u8; 32])> {
        self.target.map(|r| (r.len, r.hash))
    }
    pub(super) fn interrupted_write(&mut self, file: &mut fs::File, mirror: bool) {
        if mirror {
            self.interrupted(file);
        }
    }
    pub(super) fn interrupted(&mut self, file: &mut fs::File) {
        self.fragment = contents(file).ok().map(|b| Revision::of(&b));
        if self.fragment.is_none_or(|r| r.len >= self.prior.len) {
            self.conflict = true;
        }
    }
    fn needs_completion(&self, old: &[u8]) -> io::Result<bool> {
        let Some(fragment) = self.fragment else {
            return Ok(false);
        };
        let start = self.start.ok_or_else(changed)?;
        if fragment != Revision::of(old) || fragment.len < start {
            return Err(changed());
        }
        Ok(self.created || fragment.len > start)
    }
    /// Check the exact file pair after dropping the failed writer. Completion
    /// requires explicit consent and never creates or truncates a file.
    /// # Errors
    /// Invalid data freezes this opening. An access failure permits inspection only.
    pub fn inspect(
        &self,
        path: &Path,
        finish: bool,
        (known_backup, check): (bool, &mut CheckFile<'_>),
    ) -> io::Result<Resolution> {
        #[cfg(feature = "journal-tests")]
        super::trials::hit(super::trials::Fault::Inspect)?;
        if self.conflict || matches!(self.phase, Phase::Sync | Phase::MirrorSync) {
            return Err(changed());
        }
        let mut file = claim(path)?;
        check(&file, false)?;
        links::single(&file, path)?;
        let bytes = contents(&mut file)?;
        let actual = Revision::of(&bytes);
        let saved = self.phase == Phase::Read && Some(actual) == self.target;
        if !saved && (actual != self.prior || self.phase == Phase::Read) {
            return Err(changed());
        }
        let mut session = RecordSession::from_claim(path, file, bytes, actual.hash)?;
        let mut name = path.as_os_str().to_owned();
        name.push(".bak");
        let backup = Path::new(&name);
        let missing = !backup.try_exists()?;
        if missing && (known_backup || self.created || self.start.is_some() || saved || finish) {
            return Err(changed());
        }
        if missing {
            return Ok(Resolution::Retry(session));
        }
        let mut other = claim(backup)?;
        check(&other, true)?;
        verify::names(Some((&session.file, path)), &other, backup)?;
        let old = contents(&mut other)?;
        let size = usize::try_from(self.prior.len).map_err(|_| changed())?;
        let previous = session.state.pending.get(..size).ok_or_else(changed)?;
        let suffix = previous.strip_prefix(old.as_slice()).ok_or_else(changed)?;
        if fingerprint(previous) != self.prior.hash {
            return Err(changed());
        }
        if self.needs_completion(&old)? && !suffix.is_empty() {
            // Once completion begins any failure leaves the mirror uncertain.
            return complete(finish, &mut other, previous, old.len())
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e));
        }
        if finish
            || (!suffix.is_empty()
                && matches!(
                    self.phase,
                    Phase::MirrorRead | Phase::Name | Phase::Write | Phase::Read
                ))
        {
            return Err(changed());
        }
        read(&old)?;
        let verified = Verified::new(&other.metadata()?, &old);
        session.state.backup = Some((other, verified));
        session.state.pending.drain(..old.len());
        if saved {
            Ok(Resolution::Saved(session))
        } else {
            Ok(Resolution::Retry(session))
        }
    }
}

fn complete(
    finish: bool,
    file: &mut fs::File,
    previous: &[u8],
    offset: usize,
) -> io::Result<Resolution> {
    if !finish {
        return Ok(Resolution::Incomplete);
    }
    if file.seek(io::SeekFrom::End(0))? != wire::to_count(offset) {
        return Err(changed());
    }
    let suffix = previous.get(offset..).ok_or_else(changed)?;
    transfer::write(file, suffix, true)?;
    transfer::finish(file, true)?;
    #[cfg(feature = "journal-tests")]
    transfer::readback(true)?;
    if contents(file)? != previous {
        return Err(changed());
    }
    Ok(Resolution::Finished)
}

fn claim(path: &Path) -> io::Result<fs::File> {
    if !path.try_exists()? {
        return Err(changed());
    }
    crate::append_io::open_locked(path).map_err(links::open_error)
}

impl RecordSession<Tip> {
    /// Match a recovered generation against the current complete inventory.
    pub fn matches_magazine(&self, doc: &Document, parts: &Parts) -> bool {
        self.state.document == *doc && self.state.parts == *parts
    }
    /// Replace a complete inventory and retain evidence on failure. Drop
    /// this writer before inspecting a failure, even a mirror failure.
    /// # Errors
    /// A failed claim, check, transfer or verification leaves the attempt available.
    pub fn replace_checked(
        &mut self,
        revision: (&Document, Parts),
        attempt: &mut Attempt,
        check: &mut CheckFile<'_>,
    ) -> io::Result<([u8; 32], usize)> {
        if attempt.prior.len != self.state.verified.length
            || attempt.prior.hash != self.state.digest.seal()
            || attempt.target.is_some()
        {
            return Err(changed());
        }
        check(&self.file, false)?;
        self.append_magazine(revision, super::Save::Replace, (attempt, check))
    }
    /// Verify the primary at preclaim, before accepting a proposal.
    /// # Errors
    /// Refuses a mismatched identity.
    pub fn check_claim(&self, check: &mut CheckFile<'_>) -> io::Result<()> {
        check(&self.file, false)
    }
}
