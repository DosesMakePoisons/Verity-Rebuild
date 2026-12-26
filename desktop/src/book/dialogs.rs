//! Native file, export and colour dialogs.
use super::{R, ok};
use std::{
    io::Write,
    path::{Path, PathBuf},
};
mod commands;
pub(super) use commands::{choose_color, export_dialog, import_dialog, open_dialog, save_dialog};

#[cfg(test)]
thread_local! {
    static ANSWERS: std::cell::RefCell<std::collections::VecDeque<(&'static str,String)>> = const {std::cell::RefCell::new(std::collections::VecDeque::new())};
}

#[cfg(test)]
pub(super) fn replies<const N: usize>(answers: [(&'static str, &str); N]) {
    ANSWERS.with_borrow_mut(|queue| {
        assert!(queue.is_empty());
        queue.extend(answers.map(|(kind, value)| (kind, value.to_owned())));
    });
}

#[cfg(test)]
pub(super) fn without_prompts<T>(call: impl FnOnce() -> T) -> T {
    replies([("no prompt expected", "")]);
    let result = call();
    ANSWERS.with_borrow_mut(|answers| {
        assert_eq!(answers.pop_front().unwrap().0, "no prompt expected")
    });
    result
}

pub(super) fn dialog(mode: &str) -> R<String> {
    prompt(mode, None)
}

pub(crate) fn launch_error(message: &str) -> R<()> {
    exchange("launch", None, message.as_bytes()).map(drop)
}

pub(super) fn save_name(source: Option<&Path>, untitled: &str) -> R<PathBuf> {
    exchange("save", source, untitled.as_bytes()).map(PathBuf::from)
}

fn prompt(mode: &str, source: Option<&Path>) -> R<String> {
    exchange(mode, source, &[])
}
pub(super) fn exchange(mode: &str, source: Option<&Path>, payload: &[u8]) -> R<String> {
    #[cfg(test)]
    if let Some((expected, value)) = ANSWERS.with_borrow_mut(std::collections::VecDeque::pop_front)
    {
        assert_eq!(expected, mode);
        return Ok(value);
    }
    use std::os::windows::process::CommandExt;
    let script = match mode {
        "recovery-folder" => {
            "$d=[Windows.Forms.FolderBrowserDialog]::new();$d.Description='Choose an empty folder for all recovery copies'"
        }
        "export" => {
            "$d=[Windows.Forms.FolderBrowserDialog]::new();$d.Description='Select a folder for page proofs'"
        }
        "save" => include_str!("save.ps1"),
        "open" => {
            "$d=[Windows.Forms.OpenFileDialog]::new();$d.Filter='Verity magazine|*.v11;*.v11.bak'"
        }
        "image" => {
            "$d=[Windows.Forms.OpenFileDialog]::new();$d.Filter='Pictures|*.jpg;*.jpeg;*.png;*.bmp'"
        }
        "color" => "$d=[Windows.Forms.ColorDialog]::new();$d.FullOpen=$true",
        _ => "",
    };
    let tail = match mode {
        "launch" => {
            r"[Console]::InputEncoding=[Text.UTF8Encoding]::new($false);[Windows.Forms.MessageBox]::Show($owner,[Console]::In.ReadToEnd(),'Verity','OK','Error')"
        }
        "finish" => {
            r"[Windows.Forms.MessageBox]::Show($owner,'Verity interrupted this backup. Finish backup from the verified previous issue? Your changes will stay open until you save again. You can also use Save As under a new name.','Verity','YesNo','Warning','Button2').ToString()"
        }
        "incomplete" => {
            r"[Windows.Forms.MessageBox]::Show($owner,'Backup still incomplete. The issue remains open. Save again to finish the backup, or use Save As for a new copy.','Verity','OK','Warning').ToString()"
        }
        "finished" => {
            r"[Windows.Forms.MessageBox]::Show($owner,'Backup finished. Save again to write your changes.','Verity','OK','Information').ToString()"
        }
        "checked" => {
            r"[Windows.Forms.MessageBox]::Show($owner,'Save reported a problem. Verity checked the issue and its history. The save finished.','Verity','OK','Warning').ToString()"
        }
        "rescue" => {
            "[Windows.Forms.MessageBox]::Show($owner,'The original changed or cannot be verified. Save the open work as a recovery copy under a new name?','Verity','YesNo','Warning','Button2').ToString()"
        }
        "image" => include_str!("assets/read.ps1"),
        "compare" => include_str!("resize_recovery/compare.ps1"),
        "export" | "recovery-folder" => "if($d.ShowDialog($owner) -eq 'OK'){$d.SelectedPath}",
        "remove" => {
            r"[Windows.Forms.MessageBox]::Show($owner,'Remove this object?','Verity','YesNo','Question','Button2').ToString()"
        }
        "close" => {
            r"[Windows.Forms.MessageBox]::Show($owner,'Save changes to this magazine? No discards any unsaved work. Cancel keeps the issue open so you can use Save As.','Verity','YesNoCancel','Question','Button3').ToString()"
        }
        "color" => "if($d.ShowDialog($owner) -eq 'OK'){($d.Color.ToArgb() -band 16777215)}",
        _ => "if($d.ShowDialog($owner) -eq 'OK'){$d.FileName}",
    };
    let code = format!(
        "$ErrorActionPreference='Stop';[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);Add-Type -AssemblyName System.Windows.Forms;$owner=[Windows.Forms.Form]::new();$owner.TopMost=$true;$owner.ShowInTaskbar=$false;$owner.Opacity=0;$owner.Show();{script};{tail};$owner.Dispose()"
    );
    let mut child = ok(std::process::Command::new("powershell.exe")
        .env("VERITY_SAVE_SOURCE", source.unwrap_or(Path::new("")))
        .creation_flags(0x08000000)
        .args(["-NoProfile", "-STA", "-Command", &code])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn())?;
    let written = child
        .stdin
        .take()
        .ok_or("Missing dialog input")?
        .write_all(payload);
    let res = ok(child.wait_with_output())?;
    ok(written)?;
    if !res.status.success() {
        return Err(String::from_utf8_lossy(&res.stderr).into_owned());
    }
    Ok(ok(String::from_utf8(res.stdout))?.trim().into())
}

pub(super) fn choice(mode: &str, text: &str, retry: bool) -> R<String> {
    #[cfg(test)]
    if let Some((expected, answer)) = ANSWERS.with_borrow_mut(std::collections::VecDeque::pop_front)
    {
        assert_eq!(expected, mode);
        return Ok(answer);
    }
    use std::io::Write;
    use std::os::windows::process::CommandExt;
    use std::process::Stdio;
    let mut child = ok(std::process::Command::new("powershell.exe")
        .creation_flags(0x08000000)
        .env("VERITY_CHOICE", mode)
        .env("VERITY_RETRY", if retry { "1" } else { "0" })
        .args(["-NoProfile", "-STA", "-Command", include_str!("choice.ps1")])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn())?;
    let sent = child
        .stdin
        .take()
        .ok_or("Cannot open review")?
        .write_all(text.as_bytes());
    let result = ok(child.wait_with_output())?;
    ok(sent)?;
    if !result.status.success() {
        return Err("Could not show review. Your work is still open.".into());
    }
    Ok(ok(String::from_utf8(result.stdout))?.trim().into())
}
