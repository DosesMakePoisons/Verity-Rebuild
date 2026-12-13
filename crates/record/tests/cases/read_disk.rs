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
