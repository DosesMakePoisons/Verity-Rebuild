//! CL13. The drive check decides from the path prefix and sends only a drive letter outside.
use super::*;

#[test]
fn cl13_drive_check_refuses_network_and_relative_prefixes() {
    for name in [
        r"\\example.invalid\share\issues",
        r"\\?\UNC\example.invalid\share\issues",
        r"issues\copy.v11",
        r"..\issues",
        r"\issues",
    ] {
        assert_eq!(
            local_ntfs(Path::new(name)),
            Err(UNSUPPORTED.to_owned()),
            "{name}"
        );
    }
}

#[test]
fn cl13_drive_check_allows_the_temp_drive_by_letter_alone() -> R<()> {
    let temp = std::env::temp_dir();
    let Some(Component::Prefix(drive)) = temp.components().next() else {
        return Err("TEMP has no drive prefix".into());
    };
    assert!(
        matches!(drive.kind(), Prefix::Disk(_)),
        "TEMP must be on a lettered drive"
    );
    local_ntfs(&temp)?;
    // This folder never exists. Its name would end the script if a shell read it.
    let mut unread = PathBuf::from(drive.as_os_str());
    unread.push(r"\");
    unread.push(format!("cl13-{}';exit 1;#$(throw)", uid()));
    local_ntfs(&unread)?;
    assert_eq!(
        fs::symlink_metadata(&unread)
            .map(drop)
            .map_err(|e| e.raw_os_error()),
        Err(Some(2))
    );
    Ok(())
}
