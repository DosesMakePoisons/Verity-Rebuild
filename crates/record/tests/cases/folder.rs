//! Per-test working directories for independent, concurrent native file opens.
//! Used by: the public Record file tests.
use std::{fs, path::PathBuf};

pub(super) struct Folder(pub(super) PathBuf);
impl Folder {
    pub(super) fn new(label: &str) -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir();
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("case clock")
            .as_nanos();
        let path = root.join(format!(
            "verity-record-builder-{}-{label}-{unique}-{sequence}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("exclusively create case directory");
        Self(path)
    }
    pub(super) fn path(&self) -> PathBuf {
        self.0.join("project.verity")
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("remove owned test directory");
    }
}
