//! Preserve package-owned data without executing the package.
/// Used by: publication hosts checking the supported object envelope.
pub const FEATURE: &str = "required/object-extensions";

/// Check the envelope independently of the installed packages.
/// # Errors
/// Refuse unsupported versions before any outside edit.
/// Used by: native readers and named measurements.
pub fn present(parts: &verity_record::magazine::Parts) -> std::io::Result<bool> {
    for name in parts.keys() {
        if name == "optional/" || (name.starts_with("required/") && name != FEATURE) {
            return Err(std::io::Error::other("unsupported_attachment"));
        }
    }
    match parts.get(FEATURE).map(Vec::as_slice) {
        None => Ok(false),
        Some([1]) => Ok(true),
        Some(_) => Err(std::io::Error::other("unsupported_object_extensions")),
    }
}
