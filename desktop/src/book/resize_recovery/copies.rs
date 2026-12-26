//! Install and verify every recovery copy. The caller holds the guards until adoption.
use super::{Book, Capture, Editor, Layout, Path, R, fingerprint, recovery};

type Reopened<'a> = (Book<'a>, Editor<'a>);
pub(super) fn install_set<'a>(
    cap: &'a Capture,
    folder: &str,
    layouts: Vec<Layout>,
    target: usize,
) -> R<(Option<Reopened<'a>>, Vec<recovery::Installation>)> {
    let mut guards = Vec::new();
    let mut selected = None;
    for (i, layout) in layouts.into_iter().enumerate() {
        let path = Path::new(folder).join(format!("{}.v11", layout.name));
        recovery::destination(&path)?;
        let guard = recovery::install(&path, &layout.bytes)?;
        let (b, ed) = Book::open_file(cap, path)?;
        if b.disk_hash != fingerprint(&layout.bytes) || b.file_identity != Some(guard.id) {
            return Err("Recovery copy changed".into());
        }
        guards.push(guard);
        if i == target {
            selected = Some((b, ed));
        }
    }
    Ok((selected, guards))
}
