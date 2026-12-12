//! Private fixture copies and checked observations shared by the native file cases.

use std::fmt::Debug;
use std::fs;
use std::io::{self, Error, ErrorKind};
use std::path::{Path, PathBuf};

use verity_record::{FileFailure, Inspection, inspect_first_file};

struct Directory(PathBuf);

impl Directory {
    fn create(name: &str) -> io::Result<Self> {
        for suffix in 0..1024 {
            let leaf = format!("verity-native-{name}-{}-{suffix}", std::process::id());
            let path = std::env::temp_dir().join(leaf);
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => (),
                Err(error) => return Err(error),
            }
        }
        Err(Error::other("No fresh directory for the native file case"))
    }
}

impl Drop for Directory {
    fn drop(&mut self) {
        // A failed assertion must also release the private copy.
        drop(fs::remove_dir_all(&self.0));
    }
}

pub(super) fn with_target(
    name: &str,
    check: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    let directory = Directory::create(name)?;
    let result = check(&directory.0.join("project.verity"));
    if let Err(error) = result {
        return Err(Error::other(format!("{name}: {error}")));
    }
    Ok(())
}

pub(super) fn with_fixture(
    name: &str,
    check: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/native_file/fixtures")
        .join(format!("{name}.bin"));
    let bytes = fs::read(source)?;
    with_target(name, |path| {
        fs::write(path, &bytes)?;
        let result = check(path);
        assert_eq!(fs::read(path)?, bytes, "Input bytes changed for {name}");
        result
    })
}

pub(super) fn checked(path: &Path) -> io::Result<Inspection> {
    inspect_first_file(path).map_err(unexpected)
}

pub(super) fn refused<T>(operation: Result<T, FileFailure>) -> io::Result<FileFailure> {
    operation
        .err()
        .ok_or_else(|| Error::other("Expected a file refusal"))
}

pub(super) fn unexpected(error: impl Debug) -> Error {
    Error::other(format!("{error:?}"))
}

pub(super) fn digest(hex: &str) -> io::Result<[u8; 32]> {
    let mut bytes = [0; 32];
    if hex.len() != 64 {
        return Err(Error::other("Expected exactly 64 hexadecimal digits"));
    }
    for (byte, pair) in bytes.iter_mut().zip(hex.as_bytes().as_chunks::<2>().0) {
        *byte = u8::from_str_radix(std::str::from_utf8(pair).map_err(Error::other)?, 16)
            .map_err(Error::other)?;
    }
    Ok(bytes)
}

/// Observable typed details used by the independent cases.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum InTheWay<'a> {
    Other,
    Version { found: i64, supported: i64 },
    System(&'a str),
    Document(verity_document::Refusal),
    Findings(&'a [verity_document::Finding]),
    Fingerprint([u8; 32]),
}

pub(super) struct Notice<'a> {
    pub(super) part: &'static str,
    pub(super) name: &'static str,
    pub(super) sentence: &'static str,
    pub(super) cause: InTheWay<'a>,
}
