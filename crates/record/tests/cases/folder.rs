//! X5. Each case owns its working directory until the last file closes.
//! Used by the Record file, append, publication and recovery tests.
use std::{fs, io, path::PathBuf};

pub(crate) struct Folder(pub(crate) PathBuf);

impl Folder {
    /// Only claim a new directory. A previous run may have left one at the same name.
    pub(crate) fn create(label: &str) -> io::Result<Self> {
        let process = std::process::id();
        let root = std::env::temp_dir();
        for attempt in 0..1024 {
            let path = root.join(format!("verity-record-{process}-{label}-{attempt}"));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::other("No unused Record test folder"))
    }

    pub(crate) fn new(label: &str) -> Self {
        Self::create(label).expect("exclusive test folder")
    }

    pub(crate) fn path(&self) -> PathBuf {
        self.0.join("project.verity")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let result = fs::remove_dir_all(&self.0);
        if !std::thread::panicking() {
            result.expect("release owned test folder");
        }
    }
}
