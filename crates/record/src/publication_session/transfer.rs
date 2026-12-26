//! Single write and finish boundaries shared by seed and append.
#[cfg(feature = "journal-tests")]
use super::trials::{Fault, hit};
use std::{
    fs::File,
    io::{self, Write},
};

pub(super) fn write(file: &mut File, bytes: &[u8], mirror: bool) -> io::Result<()> {
    #[cfg(feature = "journal-tests")]
    {
        if !mirror {
            primary_start(file, bytes)?;
        }
        if let Err(e) = hit(if mirror {
            Fault::MirrorPartial
        } else {
            Fault::Partial
        }) {
            let (first, _) = bytes.split_at(bytes.len() / 2);
            super::trials::count_write(mirror);
            file.write_all(first)?;
            return Err(e);
        }
    }
    #[cfg(feature = "journal-tests")]
    super::trials::count_write(mirror);
    let _ = mirror;
    file.write_all(bytes)
}

pub(super) fn finish(file: &File, mirror: bool) -> io::Result<()> {
    #[cfg(feature = "journal-tests")]
    hit(if mirror {
        Fault::MirrorSync
    } else {
        Fault::Sync
    })?;
    let _ = mirror;
    file.sync_all()
}

#[cfg(feature = "journal-tests")]
pub(super) fn readback(mirror: bool) -> io::Result<()> {
    hit(if mirror {
        Fault::MirrorRead
    } else {
        Fault::Read
    })
}
#[cfg(feature = "journal-tests")]
fn primary_start(file: &mut File, bytes: &[u8]) -> io::Result<()> {
    hit(Fault::Before)?;
    if let Err(e) = hit(Fault::First) {
        if let Some(first) = bytes.first() {
            super::trials::count_write(false);
            file.write_all(&[*first])?;
        }
        return Err(e);
    }
    Ok(())
}
