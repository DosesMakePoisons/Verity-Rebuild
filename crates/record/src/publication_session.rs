//! Single-file publication journal. A sealed base followed by sealed row and attachment patches.
use super::RecordSession;
use crate::{DocumentFields, FieldValue as V, fingerprint, wire};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Read, Seek, Write},
    path::Path,
};
use verity_document::Document;

/// Identifies the appendable desktop format.
pub const MAGIC: &[u8] = b"Verity-C11-3\n";
/// Individually replaceable page, image and history records.
pub type Parts = BTreeMap<String, Vec<u8>>;
/// Last verified publication state on the pinned file.
pub struct Tip {
    document: Document,
    parts: Parts,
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
    io::Error::other("Publication changed or interrupted. Reopen or use Save as.")
}
fn key(row: &V) -> Option<i64> {
    row.group()?.first()?.whole()
}
fn rows(fields: DocumentFields) -> Option<BTreeMap<i64, V>> {
    fields
        .rows
        .into_iter()
        .map(|r| Some((key(&r)?, r)))
        .collect()
}
fn patch(prior: Option<&Tip>, doc: &Document, parts: &Parts) -> io::Result<Vec<u8>> {
    use V::{Bytes, Group, List, Nothing, Text, Whole};
    let before = prior.map_or_else(
        || DocumentFields {
            counter: 0,
            rows: vec![],
        },
        |t| crate::document_fields(&t.document),
    );
    let after = crate::document_fields(doc);
    if after.counter < before.counter {
        return Err(changed());
    }
    let counter = after.counter;
    let previous = before.counter;
    let mut old = rows(before).ok_or_else(invalid)?;
    let mut edits = Vec::new();
    for r in after.rows {
        if old.remove(&key(&r).ok_or_else(invalid)?).as_ref() != Some(&r) {
            edits.push(r);
        }
    }
    edits.extend(old.into_keys().map(Whole));
    let mut attachments = vec![];
    for (name, value) in parts {
        if prior.and_then(|t| t.parts.get(name)) != Some(value) {
            attachments.push(Group(vec![Text(name.clone()), Bytes(value.clone())]));
        }
    }
    if let Some(t) = prior {
        for name in t.parts.keys().filter(|k| !parts.contains_key(*k)) {
            attachments.push(Group(vec![Text(name.clone()), Nothing]));
        }
        if edits.is_empty() && attachments.is_empty() && counter == previous {
            return Ok(vec![]);
        }
    }
    let mut body = vec![];
    let value = Group(vec![wire::whole(counter), List(edits), List(attachments)]);
    wire::encode(&value, &mut body);
    if wire::decode(&body).ok().flatten().as_ref() != Some(&value) {
        return Err(invalid());
    }
    let mut block = prior.map_or([0; 32], |p| p.seal).to_vec();
    block.extend_from_slice(&wire::to_count(body.len()).to_be_bytes());
    block.extend(body);
    block.extend(fingerprint(&block));
    Ok(block)
}
/// Validate the entire chain and materialize its last checked document and attachments.
/// # Errors
/// Refuses corrupt, truncated or structurally invalid publications.
pub fn read(bytes: &[u8]) -> io::Result<(Document, Parts)> {
    let mut rest = bytes.strip_prefix(MAGIC).ok_or_else(invalid)?;
    let mut prior = [0; 32];
    let mut rows = BTreeMap::new();
    let mut parts = Parts::new();
    let mut counter = 0;
    while !rest.is_empty() {
        let (head, _) = rest.split_at_checked(40).ok_or_else(invalid)?;
        if !head.starts_with(&prior) {
            return Err(invalid());
        }
        let n = usize::try_from(u64::from_be_bytes(
            head.get(32..)
                .ok_or_else(invalid)?
                .try_into()
                .map_err(|_| invalid())?,
        ))
        .map_err(|_| invalid())?;
        let (block, tail) = rest
            .split_at_checked(n.checked_add(40).ok_or_else(invalid)?)
            .ok_or_else(invalid)?;
        let (seal, next) = tail.split_at_checked(32).ok_or_else(invalid)?;
        prior = fingerprint(block);
        if seal != prior {
            return Err(invalid());
        }
        let decoded = wire::decode(block.get(40..).ok_or_else(invalid)?)
            .ok()
            .flatten()
            .ok_or_else(invalid)?;
        let [V::Whole(c), V::List(edits), V::List(entries)] =
            decoded.group().ok_or_else(invalid)?
        else {
            return Err(invalid());
        };
        if *c < counter {
            return Err(invalid());
        }
        counter = *c;
        apply(&mut rows, &mut parts, edits, entries)?;
        rest = next;
    }
    let doc = crate::open_document(DocumentFields {
        counter: counter.try_into().map_err(|_| invalid())?,
        rows: rows.into_values().collect(),
    })
    .map_err(|_| invalid())?;
    Ok((doc, parts))
}
/// Produce a self-contained first generation for atomic Save As.
/// # Errors
/// Refuses a snapshot that does not replay exactly.
pub fn base(doc: &Document, parts: &Parts) -> io::Result<Vec<u8>> {
    let mut bytes = MAGIC.to_vec();
    bytes.extend(patch(None, doc, parts)?);
    let (d, p) = read(&bytes)?;
    if d != *doc || p != *parts {
        return Err(invalid());
    }
    Ok(bytes)
}
fn contents(file: &mut fs::File) -> io::Result<Vec<u8>> {
    file.rewind()?;
    let mut bytes = vec![];
    file.read_to_end(&mut bytes)?;
    Ok(bytes)
}
impl RecordSession<Tip> {
    /// Claim an existing magazine only if it still matches the revision opened by the user.
    /// # Errors
    /// Refuses a conflicting writer, invalid journal or changed disk contents.
    pub fn open_magazine(path: &Path, expected: [u8; 32]) -> io::Result<Self> {
        let mut file = crate::append_io::open_locked(path).map_err(|_| {
            io::Error::other(
                "Cannot claim magazine for writing. Close other editors or use Save as.",
            )
        })?;
        let bytes = contents(&mut file)?;
        let mut digest = crate::digest::Prefix::new();
        digest.extend(&bytes);
        if digest.seal() != expected {
            return Err(changed());
        }
        let (document, parts) = read(&bytes)?;
        let seal = bytes.last_chunk().copied().ok_or_else(invalid)?;
        let file_stamp = file.metadata()?;
        Ok(Self {
            file,
            path: path.into(),
            closed: false,
            state: Box::new(Tip {
                document,
                parts,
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
    /// Bytes reread for the last append, including backup verification.
    pub fn verified_bytes(&self) -> u64 {
        self.state.read_bytes
    }

    /// Append only after verifying the pinned files and synchronizing the prior revision.
    /// # Errors
    /// On uncertain primary writes the caller must reopen. Backup failure leaves the primary intact.
    pub fn save_magazine(&mut self, doc: &Document, parts: Parts) -> io::Result<([u8; 32], usize)> {
        if self.closed {
            return Err(changed());
        }
        self.state.read_bytes = self.state.verified.check(&mut self.file, &self.path)?;
        let delta = patch(Some(&self.state), doc, &parts)?;
        if delta.is_empty() {
            return Ok((self.state.digest.seal(), 0));
        }
        let seal = delta.last_chunk().copied().ok_or_else(invalid)?;
        self.state.mirror(&self.path)?;
        self.closed = true;
        let checked = self.state.verified.append(&mut self.file, &delta)?;
        self.state.read_bytes = self.state.read_bytes.saturating_add(checked);
        self.state.digest.extend(&delta);
        self.state.document = doc.clone();
        self.state.parts = parts;
        self.state.seal = seal;
        let len = delta.len();
        self.state.pending = delta;
        self.closed = false;
        Ok((self.state.digest.seal(), len))
    }
}

impl Tip {
    fn mirror(&mut self, path: &Path) -> io::Result<()> {
        let mut name = path.as_os_str().to_owned();
        name.push(".bak");
        let backup = Path::new(&name);
        if self.backup.is_none() {
            let (file, verified, n) = seed_backup(backup, &self.pending)?;
            self.read_bytes = self.read_bytes.saturating_add(n);
            self.backup = Some((file, verified));
        } else if let Some((file, verified)) = &mut self.backup {
            let n = verified.check(file, backup)?;
            let written = verified.append(file, &self.pending)?;
            self.read_bytes = self.read_bytes.saturating_add(n).saturating_add(written);
        }
        Ok(())
    }
}

fn seed_backup(path: &Path, bytes: &[u8]) -> io::Result<(fs::File, Verified, u64)> {
    match fs::File::create_new(path) {
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e),
    }
    if fs::symlink_metadata(path)?.is_symlink() {
        return Err(changed());
    }
    let mut file = crate::append_io::open_locked(path)
        .map_err(|_| io::Error::other("Cannot claim backup file"))?;
    let old = contents(&mut file)?;
    if bytes.starts_with(&old) {
        file.write_all(bytes.get(old.len()..).ok_or_else(invalid)?)?;
    } else {
        file.rewind()?;
        file.write_all(bytes)?;
        file.set_len(wire::to_count(bytes.len()))?;
    }
    file.sync_all()?;
    if contents(&mut file)? != bytes {
        return Err(invalid());
    }
    let verified = Verified::new(&file.metadata()?, bytes);
    Ok((
        file,
        verified,
        wire::to_count(old.len()).saturating_add(wire::to_count(bytes.len())),
    ))
}

const CHUNK: usize = 32 * 1024;
struct Verified {
    length: u64,
    modified: Option<std::time::SystemTime>,
    blocks: Vec<[u8; 32]>,
    tail: Vec<u8>,
    cursor: usize,
}
impl Verified {
    fn new(meta: &fs::Metadata, bytes: &[u8]) -> Self {
        let mut result = Self {
            length: 0,
            modified: meta.modified().ok(),
            blocks: vec![],
            tail: vec![],
            cursor: 0,
        };
        result.extend(bytes);
        result
    }
    fn extend(&mut self, bytes: &[u8]) {
        self.length = self.length.saturating_add(wire::to_count(bytes.len()));
        let mut joined = std::mem::take(&mut self.tail);
        joined.extend_from_slice(bytes);
        let (full, partial) = joined.as_chunks::<CHUNK>();
        self.blocks.extend(full.iter().map(|b| fingerprint(b)));
        self.tail = partial.to_vec();
    }
    fn check(&mut self, file: &mut fs::File, _path: &Path) -> io::Result<u64> {
        let meta = file.metadata()?;
        if meta.len() != self.length || meta.modified().ok() != self.modified {
            return Err(changed());
        }
        #[cfg(unix)]
        check_name(&meta, _path)?;
        let mut checked = 0u64;
        // Rotate through sealed regions, including the first and last block every time.
        for (i, expected) in [0, self.cursor, self.blocks.len().saturating_sub(1)]
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .filter_map(|i| self.blocks.get(i).map(|hash| (i, hash)))
        {
            file.seek(io::SeekFrom::Start(wire::to_count(i.saturating_mul(CHUNK))))?;
            let mut data = vec![0; CHUNK];
            file.read_exact(&mut data)?;
            verify_region(&data, expected)?;
            checked = checked.saturating_add(wire::to_count(CHUNK));
        }
        self.cursor = if self.cursor.saturating_add(1) < self.blocks.len() {
            self.cursor.saturating_add(1)
        } else {
            0
        };
        let len = wire::to_count(self.tail.len());
        compare_at(file, self.length.saturating_sub(len), &self.tail)?;
        Ok(checked.saturating_add(len))
    }
    fn append(&mut self, file: &mut fs::File, data: &[u8]) -> io::Result<u64> {
        if file.seek(io::SeekFrom::End(0))? != self.length {
            return Err(changed());
        }
        file.write_all(data)?;
        file.sync_all()?;
        compare_at(file, self.length, data)?;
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

fn apply(
    rows: &mut BTreeMap<i64, V>,
    parts: &mut Parts,
    edits: &[V],
    entries: &[V],
) -> io::Result<()> {
    for r in edits {
        if let V::Whole(id) = r {
            rows.remove(id).ok_or_else(invalid)?;
        } else {
            rows.insert(key(r).ok_or_else(invalid)?, r.clone());
        }
    }
    for pair in entries {
        let [V::Text(k), v] = pair.group().ok_or_else(invalid)? else {
            return Err(invalid());
        };
        match v {
            V::Nothing => {
                parts.remove(k).ok_or_else(invalid)?;
            }
            V::Bytes(b) => {
                parts.insert(k.clone(), b.clone());
            }
            V::Group(_) | V::Text(_) | V::List(_) | V::Whole(_) => return Err(invalid()),
        }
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

#[test]
fn rotation_detects_same_length_damage_without_a_timestamp_change() -> io::Result<()> {
    let path = std::env::temp_dir().join(format!(
        "verity-rotation-{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let mut file = fs::File::create_new(&path)?;
    let original = vec![42; 6 * CHUNK + 7];
    file.write_all(&original)?;
    file.sync_all()?;
    let mut verified = Verified::new(&file.metadata()?, &original);
    file.seek(io::SeekFrom::Start(wire::to_count(2 * CHUNK)))?;
    file.write_all(&[99])?;
    file.sync_all()?;
    // Model storage returning a wrong byte while metadata stays consistent.
    verified.modified = file.metadata()?.modified().ok();
    assert_eq!(
        verified.check(&mut file, &path)?,
        wire::to_count(2 * CHUNK + 7)
    );
    assert_eq!(
        verified.check(&mut file, &path)?,
        wire::to_count(3 * CHUNK + 7)
    );
    assert!(verified.check(&mut file, &path).is_err());
    drop(file);
    fs::remove_file(path)
}
