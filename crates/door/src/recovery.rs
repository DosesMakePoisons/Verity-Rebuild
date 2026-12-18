//! Protect recovery generations during outside edits.
//! Used by: caption and measurement exchanges.
use std::{fs, io, path::Path};

fn named_backup(path: &Path) -> bool {
    path.as_os_str()
        .to_string_lossy()
        .trim_end_matches([' ', '.'])
        .to_ascii_lowercase()
        .ends_with(".bak")
}

pub(super) fn check(path: &Path) -> io::Result<()> {
    if [path, fs::canonicalize(path)?.as_path()]
        .into_iter()
        .any(named_backup)
    {
        return Err(io::Error::other("recovery_copy"));
    }
    Ok(())
}
