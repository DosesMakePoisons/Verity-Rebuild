//! Shared Windows adapter for short text fields. Cancel returns no edits.
use super::{R, ok};
use std::os::windows::process::CommandExt;

pub(super) fn edit<const N: usize>(
    title: &str,
    fields: [(&str, &str); N],
    limit: usize,
) -> R<Option<[String; N]>> {
    run(title, fields, limit, include_str!("form.ps1"))
}
fn run<const N: usize>(
    title: &str,
    fields: [(&str, &str); N],
    limit: usize,
    script: &str,
) -> R<Option<[String; N]>> {
    let result = ok(std::process::Command::new("powershell.exe")
        .creation_flags(0x08000000)
        .env(
            "VERITY_FORM",
            serde_json::json!({"title":title,"fields":fields.as_slice(),"limit":limit}).to_string(),
        )
        .args(["-NoProfile", "-STA", "-Command", script])
        .output())?;
    if !result.status.success() {
        return Err(String::from_utf8_lossy(&result.stderr).into_owned());
    }
    if result.stdout.is_empty() {
        return Ok(None);
    }
    let values: Vec<String> = ok(serde_json::from_slice(&result.stdout))?;
    let values: [String; N] = values.try_into().map_err(|_| "Unexpected field count")?;
    let cleaned = values.map(|s| verity_studio::field_text(&s, limit));
    let changed = cleaned.iter().zip(fields).any(|(new, (_, old))| new != old);
    Ok(changed.then_some(cleaned))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_fields_apply_cancel_and_unchanged() -> R<()> {
        let template = include_str!("form.ps1");
        assert!(template.contains("$f.ShowDialog()"));
        let simulate = |code: &str| template.replace("$f.ShowDialog()", code);
        let one = [("Name", "Côte")];
        let unchanged = simulate("'OK'");
        assert_eq!(run("Name", one, 15, &unchanged)?, None);
        let cancel = simulate("$( $inputs[0].Text='Changed'; 'Cancel' )");
        assert_eq!(run("Name", one, 15, &cancel)?, None);
        let apply = simulate("$( $inputs[0].Text+='  海'; 'OK' )");
        assert_eq!(run("Name", one, 15, &apply)?, Some(["Côte 海".into()]));
        let pair = [("Title", "Pier"), ("Credit", "Éva")];
        assert_eq!(
            run("Metadata", pair, 180, &apply)?,
            Some(["Pier 海".into(), "Éva".into()])
        );
        Ok(())
    }
}
