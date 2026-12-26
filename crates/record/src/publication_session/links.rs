//! A retained name must not be changed by appending through a different name.
//! Used by: primary and mirror writes and explicit backup repair.
use std::{fs::File, io, path::Path};

pub(super) fn open_error(error: crate::RecordError) -> io::Error {
    if let crate::InTheWay::System(reason) = error.refusal.cause {
        return io::Error::other(format!("Cannot open publication for writing. {reason}"));
    }
    io::Error::other("Publication already in use. Close other editors or use Save as.")
}

pub(super) fn divergent() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Backup differs from this publication. Keep both files and use Save as.",
    )
}

fn shared() -> io::Error {
    io::Error::other("Cannot verify a single file name. Save a fresh copy.")
}

pub(super) fn single(_file: &File, path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let meta = _file.metadata()?;
        super::check_name(&meta, path)?;
        check_count(meta.nlink())
    }
    #[cfg(windows)]
    {
        windows_names(path)
    }
    #[cfg(not(any(windows, unix)))]
    {
        Err(shared())
    }
}

fn check_count(names: u64) -> io::Result<()> {
    if names != 1 {
        return Err(shared());
    }
    Ok(())
}

#[cfg(windows)]
fn windows_names(path: &Path) -> io::Result<()> {
    use std::{os::windows::process::CommandExt, process::Command};
    // The writer denies delete sharing. A new link can still appear after open.
    // Stable Rust does not expose the link count on Windows. Ask the system
    // for names without a shell or a search through the document directory.
    let root = std::env::var_os("SystemRoot").ok_or_else(shared)?;
    let utility = Path::new(&root).join(r"System32\fsutil.exe");
    if !utility.is_absolute() {
        return Err(shared());
    }
    let result = Command::new(utility)
        .args(["hardlink", "list"])
        .arg(std::fs::canonicalize(path)?)
        .creation_flags(0x0800_0000)
        .output()?;
    check_list(result.status.success(), &result.stdout)
}

#[cfg(windows)]
fn check_list(success: bool, bytes: &[u8]) -> io::Result<()> {
    let name = bytes.strip_suffix(b"\r\n").ok_or_else(shared)?;
    if !success || !name.starts_with(b"\\") {
        return Err(shared());
    }
    check_count(crate::wire::to_count(
        String::from_utf8_lossy(bytes).lines().count(),
    ))
}

#[cfg(all(test, windows))]
#[test]
fn exactly_one_complete_system_name() {
    let name = b"\\Folder name\\file\r\n";
    assert!(check_list(true, name).is_ok());
    assert!(check_list(false, name).is_err());
    for bad in [b"".as_slice(), b"\\broken", b"error\r\n", b"\\a\r\n\\b\r\n"] {
        assert!(check_list(true, bad).is_err());
    }
}

// Keep the creating handle. A second open could claim a replacement as a new file.
pub(super) fn claim_backup(path: &Path) -> io::Result<(File, bool)> {
    let mut options = File::options();
    options.read(true).write(true).create_new(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(crate::append_io::FILE_SHARE_READ);
    }
    match options.open(path) {
        Ok(file) => {
            #[cfg(not(windows))]
            file.try_lock().map_err(io::Error::from)?;
            Ok((file, true))
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            let file = crate::append_io::open_locked(path)
                .map_err(|_| io::Error::other("Cannot claim backup file"))?;
            Ok((file, false))
        }
        Err(error) => Err(error),
    }
}
