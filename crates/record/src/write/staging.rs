//! Temporary ownership for exclusive first saves (Wri 3 and Wri 4).
//! Used by: `write::publish`, `write::failed_link`, `write::abandon`, `write::collision`.
use crate::disk::Disk;
use crate::faults::{self, IoPoint};
use std::{fs::File, io, path::Path};

/// Closing the original handle releases staging storage. Cleanup never unlinks a pathname.
#[derive(Debug)]
pub(crate) struct Temporary {
    pub(super) file: File,
    cleanup: Cleanup,
}

/// Evidence needed after the staging handle closes.
#[derive(Debug)]
pub(crate) struct Cleanup {
    #[cfg(windows)]
    name: std::path::PathBuf,
    #[cfg(target_os = "linux")]
    folder: File,
}

#[cfg(any(windows, target_os = "linux"))]
fn directory(path: &Path) -> &Path {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

#[cfg(windows)]
impl Temporary {
    /// Deny moves, deletions and competing writes until the original handle closes.
    /// Delete-on-close belongs to that handle even when another process reuses the name.
    pub(crate) fn new(target: &Path) -> io::Result<Self> {
        use crate::append_io::FILE_SHARE_READ;
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_DELETE_ON_CLOSE: u32 = 0x0400_0000;
        let mut options = File::options();
        options
            .create_new(true)
            .write(true)
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .custom_flags(FILE_FLAG_DELETE_ON_CLOSE);
        claim(target, &options)
    }
}

/// A replacement observed after close must survive even if it arrived before confirmation.
#[cfg(windows)]
fn confirm_absence(name: &Path) -> io::Result<()> {
    match std::fs::symlink_metadata(name) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
        Ok(_) => Err(io::Error::other("The temporary name is still in use.")),
    }
}

#[cfg(target_os = "linux")]
impl Temporary {
    /// O_TMPFILE gives the attempt an inode with no name another writer can replace.
    pub(crate) fn new(target: &Path) -> io::Result<Self> {
        use rustix::fs::{Mode, OFlags, openat};
        let folder = File::open(directory(target))?;
        let flags = OFlags::TMPFILE | OFlags::RDWR | OFlags::CLOEXEC;
        let file = openat(&folder, ".", flags, Mode::RUSR | Mode::WUSR)?;
        Ok(Self {
            file: File::from(file),
            cleanup: Cleanup { folder },
        })
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
impl Temporary {
    /// Refuse before creating a file where the platform cannot guarantee ownership at cleanup.
    pub(crate) fn new(_target: &Path) -> io::Result<Self> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Safe first-save publication is unavailable on this platform.",
        ))
    }
}

impl Temporary {
    /// Give the finished bytes their first permanent name without replacing any winner.
    /// Used by: `write::publish`.
    pub(crate) fn link(&self, target: &Path) -> io::Result<()> {
        #[cfg(windows)]
        {
            std::fs::hard_link(&self.cleanup.name, target)
        }
        #[cfg(target_os = "linux")]
        {
            use rustix::fs::{AtFlags, CWD, linkat};
            use std::os::fd::AsRawFd;
            // procfs lets ordinary users publish an unnamed inode without special capabilities.
            let source = format!("/proc/self/fd/{}", self.file.as_raw_fd());
            let name = target.file_name().ok_or(io::ErrorKind::InvalidInput)?;
            linkat(
                CWD,
                source,
                &self.cleanup.folder,
                name,
                AtFlags::SYMLINK_FOLLOW,
            )?;
            Ok(())
        }
        #[cfg(not(any(windows, target_os = "linux")))]
        {
            let _target = target;
            Err(io::ErrorKind::Unsupported.into())
        }
    }

    /// Release the original handle before confirming cleanup or directory durability.
    /// Used by: `write::publish`, `write::collision`, `write::abandon`.
    pub(super) fn finish(self, storage: &mut impl Disk, point: IoPoint) -> io::Result<()> {
        let closed = storage.close(self.file);
        let confirmed = faults::at(point).and_then(|()| storage.confirm(self.cleanup));
        closed.and(confirmed)
    }
}

impl Cleanup {
    /// A replacement must survive even if it arrived immediately after close.
    pub(crate) fn confirm(self) -> io::Result<()> {
        #[cfg(windows)]
        {
            confirm_absence(&self.name)
        }
        #[cfg(target_os = "linux")]
        {
            self.folder.sync_all()
        }
        #[cfg(not(any(windows, target_os = "linux")))]
        {
            Err(io::ErrorKind::Unsupported.into())
        }
    }
}

#[cfg(all(test, any(windows, target_os = "linux")))]
#[test]
fn publication_uses_the_named_parent_or_current_directory() {
    for (target, parent) in [("atlas.verity", "."), ("book/atlas.verity", "book")] {
        assert_eq!(
            directory(Path::new(target)),
            Path::new(parent),
            "Wri 3: {target}"
        );
    }
}

#[cfg(windows)]
fn claim(target: &Path, options: &std::fs::OpenOptions) -> io::Result<Temporary> {
    for attempt in 0..u64::MAX {
        let candidate = format!(".verity-{}-{attempt}.tmp", std::process::id());
        if target.file_name().is_some_and(|name| {
            name.to_string_lossy()
                .trim_end_matches(['.', ' '])
                .eq_ignore_ascii_case(&candidate)
        }) {
            continue;
        }
        let name = directory(target).join(candidate);
        match options.open(&name) {
            Ok(file) => {
                return Ok(Temporary {
                    file,
                    cleanup: Cleanup { name },
                });
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::other("No unused temporary name is available."))
}

#[cfg(all(windows, test))]
#[test]
#[allow(
    clippy::expect_used,
    reason = "Each Windows ownership check must fail its case."
)]
fn a_reused_temporary_name_never_authorizes_removal() {
    use std::io::Write;
    let folder = (0..1024)
        .map(|attempt| {
            std::env::temp_dir().join(format!("record-reuse-{}-{attempt}", std::process::id()))
        })
        .find(|path| std::fs::create_dir(path).is_ok())
        .expect("exclusive test folder");
    let temp = Temporary::new(&folder.join("unused.verity")).expect("exclusive temporary file");
    let name = temp.cleanup.name.clone();
    let moved = folder.join("moved");
    std::fs::rename(&name, &moved).expect_err("Wri 4 pins the file until close");
    drop(temp.file);
    let mut replacement = File::create_new(&name).expect("original name released on close");
    replacement
        .write_all(b"other owner")
        .expect("replacement bytes");
    drop(replacement);
    crate::disk::LocalDisk
        .confirm(temp.cleanup)
        .expect_err("Wri 4 refuses cleanup of a replacement");
    assert_eq!(
        std::fs::read(&name).expect("replacement survived"),
        b"other owner"
    );
    std::fs::remove_file(name).expect("release test fixture");
    std::fs::remove_dir(folder).expect("release owned folder");
}
