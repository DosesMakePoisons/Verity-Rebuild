//! Hold the local destination folder and its ancestors during a whole-file save.
use super::*;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::process::CommandExt;
use std::path::{Component, Prefix};
use winapi_util::file::information;

const DIRECTORY: u32 = 0x0200_0000;
const OPEN_REPARSE: u32 = 0x0020_0000;
const REPARSE: u64 = 0x400;
const UNSUPPORTED: &str = "Choose a local NTFS folder without links for this copy.";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::book) struct Identity(u64, u64);

pub(in crate::book) fn identity(file: &fs::File) -> R<Identity> {
    let info = ok(information(file))?;
    if info.file_attributes() & REPARSE != 0 || info.file_index() == 0 {
        return Err(UNSUPPORTED.into());
    }
    Ok(Identity(info.volume_serial_number(), info.file_index()))
}

// Query the drive type once per whole-file attempt. Only a drive letter crosses
// the process boundary. No publisher path is evaluated by the shell.
fn local_ntfs(path: &Path) -> R<()> {
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        return Err(UNSUPPORTED.into());
    };
    let Prefix::Disk(letter) = prefix.kind() else {
        return Err(UNSUPPORTED.into());
    };
    let root = std::env::var_os("SystemRoot").ok_or(UNSUPPORTED)?;
    let program = PathBuf::from(root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    if !program.is_absolute() || !letter.is_ascii_alphabetic() {
        return Err(UNSUPPORTED.into());
    }
    let script = "$d=[IO.DriveInfo]::new($env:VERITY_SAVE_DRIVE);if($d.DriveType -ne 'Fixed' -or $d.DriveFormat -ne 'NTFS'){exit 1}";
    let result = ok(std::process::Command::new(program)
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("VERITY_SAVE_DRIVE", char::from(letter).to_string())
        .creation_flags(0x0800_0000)
        .output())?;
    if !result.status.success() {
        return Err(UNSUPPORTED.into());
    }
    Ok(())
}

fn open_dir(path: &Path, finish: bool) -> R<fs::File> {
    // Permit other readers and writers. Deny delete sharing while each name is pinned.
    let file = ok(fs::File::options()
        .read(true)
        .write(finish)
        .share_mode(3)
        .custom_flags(DIRECTORY | OPEN_REPARSE)
        .open(path))?;
    identity(&file)?;
    Ok(file)
}

pub(in crate::book) struct Folder {
    chain: Vec<(PathBuf, fs::File)>,
}

impl Folder {
    pub(super) fn hold(path: &Path) -> R<Self> {
        Self::pin(path, true)
    }
    pub(in crate::book) fn guard(path: &Path) -> R<Self> {
        Self::pin(&ok(std::path::absolute(path))?, false)
    }
    fn pin(path: &Path, install: bool) -> R<Self> {
        let parent = path.parent().ok_or(UNSUPPORTED)?;
        let mut parents: Vec<_> = parent.ancestors().collect();
        parents.reverse();
        if install {
            local_ntfs(parent)?;
        }
        let mut chain = Vec::new();
        for name in parents {
            let file = open_dir(name, install && name == parent)?;
            chain.push((name.to_path_buf(), file));
        }
        let folder = Self { chain };
        folder.check()?;
        Ok(folder)
    }

    pub(in crate::book) fn check(&self) -> R<()> {
        self.chain.iter().try_for_each(|(name, handle)| {
            (identity(handle)? == identity(&open_dir(name, false)?)?)
                .then_some(())
                .ok_or_else(|| "The destination folder changed. Choose another folder.".into())
        })
    }

    pub(super) fn finish(&self) -> R<()> {
        let (_, folder) = self.chain.last().ok_or(UNSUPPORTED)?;
        ok(folder.sync_all())?;
        self.check()
    }
}

#[cfg(test)]
mod cl13;
