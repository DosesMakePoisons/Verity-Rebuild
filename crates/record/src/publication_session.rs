//! Single-file publication journal. A sealed base followed by sealed row and attachment patches.
#[path = "publication_session/delta.rs"]
mod delta;
#[path = "publication_session/evidence.rs"]
mod evidence;
#[path = "publication_session/extents.rs"]
mod extents;
#[path = "publication_session/links.rs"]
mod links;
#[path = "publication_session/recovery.rs"]
mod recovery;
#[path = "publication_session/replay.rs"]
mod replay;
#[path = "publication_session/transfer.rs"]
mod transfer;
#[path = "publication_session/verify.rs"]
mod verify;
pub use evidence::{Attempt, CheckFile, Phase, Resolution};
#[cfg(feature = "journal-tests")]
#[path = "publication_session/trials.rs"]
pub mod trials;
use super::RecordSession;
use crate::{DocumentFields, FieldValue as V, fingerprint, wire};
use delta::{apply, patch};
use extents::Extents;
pub use recovery::{recover, resume_backup};
use replay::{frame, replay};
#[cfg(test)]
use std::io::Write;
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Read, Seek},
    path::Path,
};
use verity_document::Document;

/// Identifies the appendable desktop format.
pub const MAGIC: &[u8] = b"Verity-C11-3\n";
/// Individually replaceable page, image and history records.
pub type Parts = BTreeMap<String, Vec<u8>>;
#[derive(Clone, Copy)]
enum Save {
    Merge,
    Replace,
}
/// Last verified publication state on the pinned file.
pub struct Tip {
    document: Document,
    parts: Parts,
    extents: Extents,
    seal: [u8; 32],
    verified: Verified,
    backup: Option<(fs::File, Verified)>,
    pending: Vec<u8>,
    digest: crate::digest::Prefix,
    read_bytes: u64,
}
fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Invalid publication journal. Try the backup.",
    )
}
fn changed() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Publication changed or interrupted. Reopen or use Save as.",
    )
}
/// Validate the entire chain and materialize its last checked document and attachments.
/// # Errors
/// Refuses corrupt, truncated or structurally invalid publications.
pub fn read(bytes: &[u8]) -> io::Result<(Document, Parts)> {
    replay(bytes, None)
}

/// Produce a self-contained first generation for atomic Save As.
/// # Errors
/// Refuses a snapshot that does not replay exactly.
pub fn base(doc: &Document, parts: &Parts) -> io::Result<Vec<u8>> {
    let mut bytes = MAGIC.to_vec();
    bytes.extend(patch(None, doc, parts, Save::Replace)?.0);
    let (d, p) = read(&bytes)?;
    if d != *doc || p != *parts {
        return Err(invalid());
    }
    Ok(bytes)
}
fn contents(file: &mut fs::File) -> io::Result<Vec<u8>> {
    file.rewind()?;
    // Do not probe a byte beyond the claimed generation (it may be locked).
    let len = file.metadata()?.len();
    let mut bytes = Vec::new();
    file.take(len).read_to_end(&mut bytes)?;
    if wire::to_count(bytes.len()) != len || file.metadata()?.len() != len {
        return Err(changed());
    }
    Ok(bytes)
}
impl RecordSession<Tip> {
    /// Claim an existing magazine only if it still matches the revision opened by the user.
    /// # Errors
    /// Refuses a conflicting writer, invalid journal or changed disk contents.
    pub fn open_magazine(path: &Path, expected: [u8; 32]) -> io::Result<Self> {
        let mut file = crate::append_io::open_locked(path).map_err(links::open_error)?;
        let bytes = contents(&mut file)?;
        Self::from_claim(path, file, bytes, expected)
    }
    fn from_claim(
        path: &Path,
        file: fs::File,
        bytes: Vec<u8>,
        expected: [u8; 32],
    ) -> io::Result<Self> {
        let mut digest = crate::digest::Prefix::new();
        digest.extend(&bytes);
        if digest.seal() != expected {
            return Err(changed());
        }
        let mut extents = Extents::default();
        let (document, parts) = replay(&bytes, Some(&mut extents))?;
        let seal = bytes.last_chunk().copied().ok_or_else(invalid)?;
        let file_stamp = file.metadata()?;
        Ok(Self {
            file,
            path: path.into(),
            closed: false,
            state: Box::new(Tip {
                document,
                parts,
                extents,
                seal,
                verified: Verified::new(&file_stamp, &bytes),
                backup: None,
                pending: bytes,
                digest,
                read_bytes: 0,
            }),
            remaining: None,
        })
    }
    /// Bytes reread during a successful save, including backup checks on changes.
    /// A no-op verifies the primary alone. Disregard this count after failure.
    pub fn verified_bytes(&self) -> u64 {
        self.state.read_bytes
    }

    /// Add or update named attachments. Omitted attachments stay byte-for-byte intact.
    /// Returns the whole journal seal and the number of bytes appended, zero on a no-op.
    /// # Errors
    /// On uncertain primary writes the caller must reopen. Backup failure leaves the primary intact.
    pub fn save_magazine(&mut self, doc: &Document, parts: Parts) -> io::Result<([u8; 32], usize)> {
        self.unobserved(doc, parts, Save::Merge)
    }

    /// Save a complete attachment inventory. Every omitted name is deleted.
    /// Callers must include unknown parts they want to retain.
    /// Returns the whole journal seal and the number of bytes appended, zero on a no-op.
    /// # Errors
    /// On uncertain primary writes the caller must reopen. Backup failure leaves the primary intact.
    pub fn replace_magazine_parts(
        &mut self,
        doc: &Document,
        parts: Parts,
    ) -> io::Result<([u8; 32], usize)> {
        self.unobserved(doc, parts, Save::Replace)
    }

    fn unobserved(
        &mut self,
        doc: &Document,
        parts: Parts,
        save: Save,
    ) -> io::Result<([u8; 32], usize)> {
        let mut attempt = Attempt::new(self.state.verified.length, self.state.digest.seal());
        self.append_magazine((doc, parts), save, (&mut attempt, &mut |_, _| Ok(())))
    }
    fn append_magazine(
        &mut self,
        (doc, parts): (&Document, Parts),
        save: Save,
        (attempt, check): (&mut Attempt, &mut CheckFile<'_>),
    ) -> io::Result<([u8; 32], usize)> {
        if self.closed {
            return Err(changed());
        }
        let (delta, updates) = patch(Some(&self.state), doc, &parts, save)?;
        let mut intended = self.state.digest.clone();
        intended.extend(&delta);
        attempt.target = Some(evidence::Revision {
            len: self
                .state
                .verified
                .length
                .checked_add(wire::to_count(delta.len()))
                .ok_or_else(changed)?,
            hash: intended.seal(),
        });
        if delta.is_empty() {
            self.state.read_bytes = self.state.verified.check(
                &mut self.file,
                &self.path,
                &self.state.extents.runs(&self.state.parts),
            )?;
            return Ok((self.state.digest.seal(), 0));
        }
        let seal = delta.last_chunk().copied().ok_or_else(invalid)?;
        attempt.phase = Phase::Backup;
        self.state
            .mirror(&mut self.file, &self.path, (attempt, check))?;
        attempt.phase = Phase::Name;
        // The mirror consumed the pending generation. Never repeat it after a refusal.
        self.closed = true;
        check(&self.file, false)?;
        #[cfg(feature = "journal-tests")]
        trials::hit(trials::Fault::Name)?;
        links::single(&self.file, &self.path)?;
        let checked = self
            .state
            .verified
            .append(&mut self.file, &delta, attempt)?;
        self.state.read_bytes = self.state.read_bytes.saturating_add(checked);
        self.state.digest = intended;
        self.state.document = doc.clone();
        match save {
            Save::Merge => self.state.parts.extend(parts),
            Save::Replace => self.state.parts = parts,
        }
        self.state.extents.extend(updates);
        self.state.seal = seal;
        let len = delta.len();
        self.state.pending = delta;
        self.closed = false;
        Ok((self.state.digest.seal(), len))
    }
}

impl Tip {
    fn mirror(
        &mut self,
        primary: &mut fs::File,
        path: &Path,
        (attempt, check): (&mut Attempt, &mut CheckFile<'_>),
    ) -> io::Result<()> {
        let mut name = path.as_os_str().to_owned();
        name.push(".bak");
        let backup = Path::new(&name);
        let runs = self.extents.runs(&self.parts);
        if self.backup.is_none() {
            self.read_bytes = self.verified.check(primary, path, &runs)?;
            let (file, n) = seed_backup(
                backup,
                &self.pending,
                Seed::Normal(primary, path),
                (attempt, check),
            )?;
            // Seed readback proved exact equality. Only the file stamp differs.
            let mut verified = self.verified.clone();
            verified.modified = file.metadata()?.modified().ok();
            self.read_bytes = self.read_bytes.saturating_add(n);
            self.backup = Some((file, verified));
        } else if let Some((file, verified)) = &mut self.backup {
            check(file, true)?;
            let n = verify::before_mirror(
                (primary, path, &self.verified),
                (file, backup, verified),
                &runs,
            )?;
            attempt.start = Some(verified.length);
            let written = verified.append(file, &self.pending, attempt)?;
            self.read_bytes = n.saturating_add(written);
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum Seed<'a> {
    Normal(&'a fs::File, &'a Path),
    Resume,
}
fn seed_backup(
    path: &Path,
    bytes: &[u8],
    mode: Seed<'_>,
    (attempt, check): (&mut Attempt, &mut CheckFile<'_>),
) -> io::Result<(fs::File, u64)> {
    // An existing sibling can be pinned without touching its bytes. A new
    // sibling must never be created beside an aliased primary.
    let (mut file, created, primary) = match mode {
        Seed::Normal(primary, name) => {
            if let Ok(file) = crate::append_io::open_locked(path) {
                (file, false, Some((primary, name)))
            } else {
                links::single(primary, name)?;
                let (file, created) = links::claim_backup(path)?;
                (file, created, None)
            }
        }
        Seed::Resume => {
            let (file, created) = links::claim_backup(path)?;
            (file, created, None)
        }
    };
    attempt.created = created;
    check(&file, true)?;
    if fs::symlink_metadata(path)?.is_symlink() {
        return Err(changed());
    }
    let old = contents(&mut file)?;
    // Check the claimed sibling, never a separate preflight read. An existing
    // backup must be complete unless the caller explicitly requests repair.
    let suffix = bytes
        .strip_prefix(old.as_slice())
        .ok_or_else(links::divergent)?;
    if !created && matches!(mode, Seed::Normal(..)) {
        read(&old)?;
    }
    attempt.start = Some(wire::to_count(old.len()));
    if created {
        attempt.fragment = Some(evidence::Revision {
            len: 0,
            hash: fingerprint(&[]),
        });
    }
    #[cfg(feature = "journal-tests")]
    if created {
        trials::hit(trials::Fault::Created)?;
    }
    verify::names(primary, &file, path)?;
    attempt.fragment = None;
    attempt.phase = Phase::MirrorWrite;
    if let Err(e) = transfer::write(&mut file, suffix, true) {
        attempt.interrupted(&mut file);
        return Err(e);
    }
    attempt.phase = Phase::MirrorSync;
    transfer::finish(&file, true)?;
    attempt.phase = Phase::MirrorRead;
    #[cfg(feature = "journal-tests")]
    transfer::readback(true)?;
    if contents(&mut file)? != bytes {
        return Err(invalid());
    }
    Ok((
        file,
        wire::to_count(old.len()).saturating_add(wire::to_count(bytes.len())),
    ))
}

const CHUNK: usize = 32 * 1024;
#[derive(Clone)]
struct Verified {
    length: u64,
    modified: Option<std::time::SystemTime>,
    blocks: Vec<[u8; 32]>,
    tail: Vec<u8>,
}
impl Verified {
    fn new(meta: &fs::Metadata, bytes: &[u8]) -> Self {
        let (full, partial) = bytes.as_chunks::<CHUNK>();
        Self {
            length: wire::to_count(bytes.len()),
            modified: meta.modified().ok(),
            blocks: full.iter().map(|b| fingerprint(b)).collect(),
            tail: partial.to_vec(),
        }
    }
    fn extend(&mut self, bytes: &[u8]) {
        self.length = self.length.saturating_add(wire::to_count(bytes.len()));
        let mut joined = std::mem::take(&mut self.tail);
        joined.extend_from_slice(bytes);
        let (full, partial) = joined.as_chunks::<CHUNK>();
        self.blocks.extend(full.iter().map(|b| fingerprint(b)));
        self.tail = partial.to_vec();
    }
    fn check(
        &self,
        file: &mut fs::File,
        _path: &Path,
        runs: &[extents::Run<'_>],
    ) -> io::Result<u64> {
        let meta = file.metadata()?;
        if meta.len() != self.length || meta.modified().ok() != self.modified {
            return Err(changed());
        }
        #[cfg(unix)]
        check_name(&meta, _path)?;
        file.rewind()?;
        verify::blocks(file, &self.blocks, runs)?;
        let len = wire::to_count(self.tail.len());
        compare_at(file, self.length.saturating_sub(len), &self.tail)?;
        Ok(self.length)
    }
    fn append(
        &mut self,
        file: &mut fs::File,
        data: &[u8],
        attempt: &mut Attempt,
    ) -> io::Result<u64> {
        let mirror = attempt.phase == Phase::Backup;
        if file.seek(io::SeekFrom::End(0))? != self.length {
            return Err(changed());
        }
        attempt.phase = if mirror {
            Phase::MirrorWrite
        } else {
            Phase::Write
        };
        if let Err(e) = transfer::write(file, data, mirror) {
            attempt.interrupted_write(file, mirror);
            return Err(e);
        }
        attempt.phase = if mirror {
            Phase::MirrorSync
        } else {
            Phase::Sync
        };
        transfer::finish(file, mirror)?;
        attempt.phase = if mirror {
            Phase::MirrorRead
        } else {
            Phase::Read
        };
        #[cfg(feature = "journal-tests")]
        transfer::readback(mirror)?;
        compare_at(file, self.length, data)?;
        #[cfg(feature = "journal-tests")]
        if !mirror {
            trials::hit(trials::Fault::Length)?;
        }
        let meta = file.metadata()?;
        let count = wire::to_count(data.len());
        if meta.len() != self.length.saturating_add(count) {
            return Err(changed());
        }
        self.extend(data);
        self.modified = meta.modified().ok();
        Ok(count)
    }
}
fn compare_at(file: &mut fs::File, at: u64, expected: &[u8]) -> io::Result<()> {
    file.seek(io::SeekFrom::Start(at))?;
    let mut data = vec![0; expected.len()];
    file.read_exact(&mut data)?;
    if data != expected {
        return Err(changed());
    }
    Ok(())
}
#[cfg(unix)]
fn check_name(meta: &fs::Metadata, path: &Path) -> io::Result<()> {
    use std::os::unix::fs::MetadataExt;
    let current = fs::metadata(path)?;
    if (meta.dev(), meta.ino()) != (current.dev(), current.ino()) {
        return Err(changed());
    }
    Ok(())
}

fn verify_region(data: &[u8], expected: &[u8; 32]) -> io::Result<()> {
    if fingerprint(data) == *expected {
        Ok(())
    } else {
        Err(changed())
    }
}
