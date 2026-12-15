//! Wri 4 and Wri 6. The folder of a new save moves away before its cleanup is confirmed.
//! Used by: the Record library's test target.
use super::{ATLAS, ActorKind, Folder, fs, project, start};
use crate::disk::{Disk, LocalDisk};
use crate::write::{NewProject, create_on, staging::Cleanup};
use crate::{PublicationCheck, Recovery};
use std::{io, path::PathBuf};

struct Moves {
    from: PathBuf,
    to: PathBuf,
}

impl Disk for Moves {
    fn confirm(&mut self, cleanup: Cleanup) -> io::Result<Option<PathBuf>> {
        fs::rename(&self.from, &self.to)?;
        LocalDisk.confirm(cleanup)
    }
}

/// The lookup then fails on the folder. That cannot show that the save is where it was asked for.
#[test] // Wri 4, Wri 6
fn a_missing_folder_never_confirms_a_save() {
    let folder = Folder::new("moved-folder");
    let (from, to) = (folder.0.join("original"), folder.0.join("moved"));
    fs::create_dir(&from).expect("folder for the save");
    let path = from.join("project.verity");
    let input = NewProject {
        project: project(),
        actor_kind: ActorKind::Person,
        actor_name: "Ada",
        time: Some(1_796_904_000),
        start: start(),
    };
    let mut disk = Moves {
        from,
        to: to.clone(),
    };
    let failure = create_on(&mut disk, &path, input).expect_err("nothing is at that path");
    assert_eq!(failure.refusal.name, "write_outcome_unknown");
    assert!(matches!(
        failure.recovery.as_deref(),
        Some(Recovery::Publication {
            observed: PublicationCheck::Unreadable(_),
            ..
        })
    ));
    let moved = fs::read(to.join("project.verity")).expect("the whole save moved");
    assert_eq!(moved, ATLAS);
}
