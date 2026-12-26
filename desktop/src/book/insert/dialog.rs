//! Windows dialog adapter for the editable insert model.
use super::*;
pub(super) fn dialog(m: &Model, message: &str) -> R<Option<Model>> {
    #[cfg(test)]
    if let Some(result) = super::controls::reply(m, message) {
        return result;
    }
    run_dialog(m, message, include_str!("editor.ps1"))
}
pub(super) fn run_dialog(m: &Model, message: &str, script: &str) -> R<Option<Model>> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    let mut child = ok(Command::new("powershell.exe")
        .creation_flags(0x08000000)
        .args(["-NoProfile", "-STA", "-Command", script])
        .env("VERITY_HINT", message)
        .env("VERITY_MIN_WIDTH", MIN_WIDTH.to_string())
        .env("VERITY_MAX_WIDTH", MAX_WIDTH.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn())?;
    ok(child
        .stdin
        .take()
        .unwrap()
        .write_all(STANDARD.encode(ok(serde_json::to_vec(m))?).as_bytes()))?;
    let result = ok(child.wait_with_output())?;
    if !result.status.success() {
        return Err(String::from_utf8_lossy(&result.stderr).into_owned());
    }
    if result.stdout.is_empty() {
        return Ok(None);
    }
    ok(serde_json::from_slice(&result.stdout)).map(Some)
}
