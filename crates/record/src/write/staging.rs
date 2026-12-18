//! Temporary ownership for exclusive first saves (Wri 3 and Wri 4).
//! Used by: `Publication::publish`, `Publication::failed_link`, `Publication::abandon`, `Publication::collision`.
use crate::disk::Disk;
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

/// Stage beside the target, using the current directory for a bare file name.
/// Used by: `claim`, `Temporary::new`.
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
    /// Used by: `Disk::stage`.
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
/// Windows denies access to a name whose deletion waits for another program's handle. The name
/// may then remain, which says nothing against the save. The caller still verifies the target.
/// Only a missing file proves the name gone. A missing folder means the save may have moved too.
/// Used by: `Cleanup::confirm`.
#[cfg(windows)]
fn find_leftover(
    name: std::path::PathBuf,
    lookup: io::Result<std::fs::Metadata>,
) -> io::Result<Option<std::path::PathBuf>> {
    const ERROR_FILE_NOT_FOUND: i32 = 2;
    match lookup {
        Err(error) if error.raw_os_error() == Some(ERROR_FILE_NOT_FOUND) => Ok(None),
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => Ok(Some(name)),
        Err(error) => Err(error),
        Ok(_) => Ok(Some(name)),
    }
}

/// Wri 4. A name being deleted may remain (5). A missing file is gone (2). A missing folder or
/// drive (3, 15) and any other failed lookup stay failures.
#[cfg(all(windows, test))]
#[test]
fn a_denied_lookup_reports_a_possible_leftover() {
    let find = |code| {
        let lookup = Err(io::Error::from_raw_os_error(code));
        find_leftover("held.tmp".into(), lookup)
    };
    assert!(matches!(find(5), Ok(Some(_))));
    assert!(matches!(find(2), Ok(None)));
    for code in [3, 15, 1117] {
        assert!(find(code).is_err(), "error {code}");
    }
}

#[cfg(target_os = "linux")]
impl Temporary {
    /// `O_TMPFILE` gives the attempt an inode with no name another writer can replace.
    /// Used by: `Disk::stage`.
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
    /// Used by: `Disk::stage`.
    pub(crate) fn new(_target: &Path) -> io::Result<Self> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Safe first-save publication is unavailable on this platform.",
        ))
    }
}

impl Temporary {
    /// Give the finished bytes their first permanent name without replacing any winner.
    /// Used by: `Disk::link`.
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
    /// Used by: `Publication::publish`, `Publication::collision`, `Publication::abandon`.
    pub(super) fn finish(self, storage: &mut impl Disk) -> io::Result<()> {
        match self.release(storage)? {
            None => Ok(()),
            Some(_) => Err(io::Error::other("The temporary name is still in use.")),
        }
    }

    /// Check cleanup even if closing fails. A close error takes precedence over the
    /// cleanup result. Otherwise report any leftover path or cleanup error.
    /// Used by: `Publication::publish`, `Temporary::finish`.
    pub(super) fn release(self, storage: &mut impl Disk) -> io::Result<Option<std::path::PathBuf>> {
        let closed = storage.close(self.file);
        closed.and(storage.confirm(self.cleanup))
    }
}

impl Cleanup {
    /// On Windows report a leftover temporary name without removing any replacement. On
    /// Linux flush the directory that received the link.
    /// Used by: `Disk::confirm`.
    pub(crate) fn confirm(self) -> io::Result<Option<std::path::PathBuf>> {
        #[cfg(windows)]
        {
            let lookup = std::fs::symlink_metadata(&self.name);
            find_leftover(self.name, lookup)
        }
        #[cfg(target_os = "linux")]
        {
            self.folder.sync_all().map(|()| None)
        }
        #[cfg(not(any(windows, target_os = "linux")))]
        {
            Err(io::ErrorKind::Unsupported.into())
        }
    }
}

/// Exercise both forms of destination so a bare name cannot send staging to an empty path.
/// Used by: the Record test target.
#[cfg(all(test, any(windows, target_os = "linux")))]
#[test] // Wri 3
fn publication_uses_the_named_parent_or_current_directory() -> Result<(), String> {
    let mut rows = crate::cases::table::Table::default();
    for (target, parent) in [("atlas.verity", "."), ("book/atlas.verity", "book")] {
        rows.check(target, || {
            assert_eq!(
                directory(Path::new(target)),
                Path::new(parent),
                "Wri 3: {target}"
            );
        });
    }
    rows.finish()
}

/// Windows can deny creation while the last reader holds a delete-pending name.
/// An inaccessible directory must still fail on the first attempt.
/// Used by: `claim`.
#[cfg(windows)]
fn occupied(name: &Path, kind: io::ErrorKind) -> bool {
    kind == io::ErrorKind::AlreadyExists
        || (kind == io::ErrorKind::PermissionDenied && std::fs::symlink_metadata(name).is_ok())
}

/// Skip the target's own name and any occupied temporary names. Return only a file created by
/// this attempt, or the first error other than a collision.
/// Used by: `Temporary::new`.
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
            Err(error) if occupied(&name, error.kind()) => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::other("No unused temporary name is available."))
}

/// Check that the open handle pins its name and that cleanup leaves a later owner's replacement
/// intact.
/// Used by: the Record test target.
#[cfg(all(windows, test))]
#[test] // Wri 4
#[allow(
    clippy::expect_used,
    reason = "Each Windows ownership check must fail its case."
)]
fn a_reused_temporary_name_never_authorizes_removal() {
    use std::io::Write;
    let folder = crate::cases::Folder::new("reuse");
    let temp = Temporary::new(&folder.0.join("unused.verity")).expect("exclusive temporary file");
    let name = temp.cleanup.name.clone();
    let moved = folder.0.join("moved");
    std::fs::rename(&name, &moved).expect_err("Wri 4 pins the file until close");
    drop(temp.file);
    let mut replacement = File::create_new(&name).expect("original name released on close");
    replacement
        .write_all(b"other owner")
        .expect("replacement bytes");
    drop(replacement);
    let leftover = crate::disk::LocalDisk
        .confirm(temp.cleanup)
        .expect("report replacement");
    assert_eq!(leftover.as_deref(), Some(name.as_path()));
    assert_eq!(
        std::fs::read(&name).expect("replacement survived"),
        b"other owner"
    );
    std::fs::remove_file(name).expect("release test fixture");
    assert!(
        std::fs::read_dir(&folder.0)
            .expect("owned folder")
            .next()
            .is_none()
    );
}

/// Wri 3. A reader holding a delete-pending temporary file must not block the next save.
#[cfg(all(windows, test))]
#[test]
#[allow(
    clippy::expect_used,
    reason = "The case requires two exclusive staging handles."
)]
fn a_reader_holding_the_first_name_leaves_the_next_available() {
    let folder = crate::cases::Folder::new("held-name");
    let path = folder.path();
    let first = Temporary::new(&path).expect("first staging file");
    let held = File::open(&first.cleanup.name).expect("other reader");
    drop(first.file);
    let second = Temporary::new(&path).expect("next staging file");
    assert_ne!(first.cleanup.name, second.cleanup.name);
    drop(held);
    assert!(
        first
            .cleanup
            .confirm()
            .expect("released first name")
            .is_none()
    );
    second
        .finish(&mut crate::disk::LocalDisk)
        .expect("second cleanup");
}

/// Wri 4. A remaining name is informational only after an exact reinspection.
/// The stand-in supplies the target bytes while a real Windows reader holds the staging file.
#[cfg(all(windows, test))]
#[test]
#[allow(
    clippy::expect_used,
    reason = "A failed staging operation must fail this case."
)]
fn only_a_verified_target_can_succeed_with_a_leftover() {
    use crate::write::{NewProject, create_on};
    struct Held {
        reader: Option<File>,
        correct: bool,
    }
    impl Disk for Held {
        fn link(&mut self, temp: &Temporary, path: &Path) -> io::Result<()> {
            use std::io::{Read, Seek, Write};
            self.reader = Some(File::open(&temp.cleanup.name)?);
            let mut staged = temp.file.try_clone()?;
            staged.rewind()?;
            let mut bytes = Vec::new();
            staged.read_to_end(&mut bytes)?;
            bytes.truncate(bytes.len().saturating_sub(usize::from(!self.correct)));
            File::create_new(path)?.write_all(&bytes)
        }
    }
    for correct in [true, false] {
        let folder = crate::cases::Folder::new("note");
        let path = folder.path();
        let mut disk = Held {
            reader: None,
            correct,
        };
        let input = NewProject {
            project: [1; 32],
            actor_kind: crate::ActorKind::Person,
            actor_name: "Ada",
            time: None,
            start: crate::cases::start(),
        };
        let result = create_on(&mut disk, &path, input);
        drop(disk.reader);
        if correct {
            let saved = result.expect("verified save");
            let leftover = saved.leftover_beside.expect("leftover note");
            assert_eq!(leftover.parent(), path.parent());
            assert_ne!(leftover, path);
            assert!(!leftover.exists());
            assert_eq!(
                crate::open_file(&path).expect("checked").report.state_at,
                Some(saved.head)
            );
        } else {
            assert_eq!(
                result.expect_err("unverified save").refusal.name,
                "write_outcome_unknown"
            );
        }
    }
}

/// Wri 3. A denial alone must not consume the sequence of temporary names.
#[cfg(all(windows, test))]
#[test]
fn denied_creation_requires_a_real_collision() {
    let folder = crate::cases::Folder::new("occupied");
    let absent = folder.path();
    assert!(occupied(&absent, io::ErrorKind::AlreadyExists));
    assert!(!occupied(&absent, io::ErrorKind::PermissionDenied));
    assert!(occupied(&folder.0, io::ErrorKind::PermissionDenied));
    assert!(!occupied(&folder.0, io::ErrorKind::NotFound));
}
