//! Opn 1 and Ast 2. Fail reads on one disk without affecting any other caller.
use crate::disk::Disk;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};

pub(super) enum ReadDisk {
    At(u64, &'static str),
    Budget(u64, &'static str),
}

struct Reader<'a> {
    file: &'a mut File,
    disk: &'a mut ReadDisk,
}

impl Disk for ReadDisk {
    fn reader<'a>(&'a mut self, file: &'a mut File) -> impl Read + Seek + 'a {
        Reader { file, disk: self }
    }
}

impl Seek for Reader<'_> {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.file.seek(to)
    }
}

impl Read for Reader<'_> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let count = u64::try_from(bytes.len()).expect("read length");
        let start = self.file.stream_position()?;
        let range = start..start.saturating_add(count);
        match self.disk {
            ReadDisk::At(offset, msg) if range.contains(offset) => {
                return Err(io::Error::other(*msg));
            }
            ReadDisk::Budget(left, msg) if count > *left => return Err(io::Error::other(*msg)),
            ReadDisk::At(..) | ReadDisk::Budget(..) => (),
        }
        let n = self.file.read(bytes)?;
        if let ReadDisk::Budget(left, _) = self.disk {
            *left = left
                .checked_sub(u64::try_from(n).expect("actual read"))
                .expect("within budget");
        }
        Ok(n)
    }
}

#[test] // Ast 2
fn asset_read_failure_keeps_the_inspection_and_allows_retry() {
    use super::{ATLAS, Folder, InTheWay, fingerprint, open_file, part};
    let folder = Folder::new("asset-read");
    let path = folder.path();
    let bytes = b"original asset";
    let hash = fingerprint(bytes);
    let asset = part(3, bytes, hash);
    std::fs::write(&path, [ATLAS, &asset].concat()).expect("asset");
    let mut view = open_file(&path).expect("opens without fetching assets");
    let mut disk = ReadDisk::Budget(0, "asset read");
    let Err(failure) = view.asset_on(&mut disk, hash) else {
        unreachable!("asset must fail")
    };
    assert_eq!(failure.refusal.name, "file_not_read");
    assert_eq!(failure.refusal.cause, InTheWay::System("asset read".into()));
    assert_eq!(
        failure.report.expect("checked evidence").verified_end,
        view.report.verified_end
    );
    let mut read = Vec::new();
    view.asset_bytes(hash)
        .expect("retry")
        .read_to_end(&mut read)
        .expect("original");
    assert_eq!(read, bytes);
}

/// Opn 2. Reject many complete but false markers without fetching a buffer per candidate.
/// The good header crosses the buffer boundary and must still be found.
#[test]
fn dense_false_markers_do_not_force_repeated_buffer_reads() {
    let folder = super::Folder::new("dense-markers");
    let path = folder.path();
    let mut bytes = crate::wire::MARKER.repeat(1_024);
    bytes.extend(super::ATLAS);
    std::fs::write(&path, &bytes).expect("write markers");
    // One scan plus one 21-byte head per marker and room for the ordinary file.
    let mut disk = ReadDisk::Budget(40_000, "repeated scan");
    let view = crate::inspect::open_on(&mut disk, &path).expect("recovered project");
    assert_eq!(view.report.state_at.expect("joined snapshot").number, 2);
    assert_eq!(view.report.captured_len, 8_192 + 1_337);
    assert_eq!(std::fs::read(&path).expect("unchanged"), bytes);
}

/// Count both groups and their children. The last empty item fits, one more is refused.
#[test]
fn nested_bodies_share_one_item_limit() {
    let mut bytes = vec![6];
    bytes.extend(2_u64.to_be_bytes());
    for count in [499_999_u64, 499_998] {
        bytes.push(5);
        bytes.extend(count.to_be_bytes());
        bytes.extend(std::iter::repeat_n(
            0,
            usize::try_from(count).expect("item count"),
        ));
    }
    assert!(matches!(crate::wire::decode(&bytes), Ok(Some(_))));
    let at = 9 + 9 + 499_999 + 1;
    bytes[at..at + 8].copy_from_slice(&499_999_u64.to_be_bytes());
    bytes.push(0);
    let failure = crate::wire::decode(&bytes).expect_err("item limit");
    assert_eq!(failure.refusal.name, "reader_limit");
    assert_eq!(
        failure.refusal.cause,
        crate::InTheWay::Limit("decoded_items")
    );
}

/// Refuse oversized metadata before fetching its body. The same extent as an asset is opaque.
#[test]
fn metadata_limit_precedes_body_reads_and_exempts_assets() {
    use std::io::Write;
    let folder = super::Folder::new("large-metadata");
    let path = folder.path();
    let body = 67_108_865_u64;
    for kind in [2, 3] {
        let mut header = crate::wire::MARKER.to_vec();
        header.push(kind);
        header.extend(body.to_be_bytes());
        header.extend_from_slice(&crate::fingerprint(&header)[..4]);
        let mut file = File::create(&path).expect("test extent");
        file.write_all(super::ATLAS).expect("original");
        file.write_all(&header).expect("head");
        let end = 1337 + 53 + body;
        file.set_len(end).expect("claimed extent");
        drop(file);
        let mut disk = ReadDisk::Budget(1337 + 53, "body must not be read");
        let result = crate::inspect::open_on(&mut disk, &path);
        if kind == 2 {
            let error = result.expect_err("metadata limit");
            assert_eq!(error.refusal.name, "reader_limit");
            assert_eq!(
                error.refusal.cause,
                crate::InTheWay::Limit("metadata_bytes")
            );
            assert_eq!(error.report.expect("checked prefix").verified_end, 1337);
        } else {
            assert_eq!(result.expect("opaque asset").report.verified_end, end);
        }
        assert_eq!(std::fs::metadata(&path).expect("original").len(), end);
    }
}

/// Ast 2. A caller's edited report cannot move the end used to locate a missing asset.
#[test]
fn a_lookup_uses_the_captured_file_end() {
    let folder = super::Folder::new("captured-end");
    let path = folder.path();
    std::fs::write(&path, super::ATLAS).expect("original");
    let mut view = crate::open_file(&path).expect("checked");
    view.report.captured_len = 0;
    let missing = view
        .asset_bytes(crate::fingerprint(b"absent"))
        .expect_err("no asset");
    assert_eq!(
        missing.report.expect("lookup evidence").findings[0].offset,
        1337
    );
    assert_eq!(view.report.findings[0].offset, 1337);
}
