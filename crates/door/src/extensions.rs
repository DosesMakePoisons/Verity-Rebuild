//! Preserve package-owned data without executing the package.
/// Used by: publication hosts checking the supported object envelope.
pub const FEATURE: &str = "required/object-extensions";

/// Check the envelope independently of the installed packages.
/// # Errors
/// Refuse unsupported versions before any outside edit.
/// Used by: native readers and named measurements.
pub fn present(parts: &verity_record::magazine::Parts) -> std::io::Result<bool> {
    for name in parts.keys() {
        if !supported(name) {
            return Err(std::io::Error::other("unsupported_attachment"));
        }
    }
    match parts.get(FEATURE).map(Vec::as_slice) {
        None => Ok(false),
        Some([1]) => Ok(true),
        Some(_) => Err(std::io::Error::other("unsupported_object_extensions")),
    }
}

// Only optional data may be opaque under a name the host does not know.
// The desktop reader still owns payload, slot and history consistency checks.
fn supported(name: &str) -> bool {
    if matches!(name, FEATURE | "linked-selection" | "page-slots") {
        return true;
    }
    let Some((kind, key)) = name.split_once('/') else {
        return false;
    };
    match kind {
        "optional" | "asset" => !key.is_empty(),
        "page" | "inline" | "floor" | "detached" | "detached-owner" => index(key),
        "art" => stack(key),
        "step" => key
            .split_once('/')
            .is_some_and(|(base, tail)| index(base) && stack(tail)),
        _ => false,
    }
}

fn stack(key: &str) -> bool {
    key.split_once('/')
        .is_some_and(|(side, slot)| matches!(side, "0" | "1") && index(slot))
}

fn index(key: &str) -> bool {
    !key.starts_with('+') && (key == "0" || !key.starts_with('0')) && key.parse::<u64>().is_ok()
}
