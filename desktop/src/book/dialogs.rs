//! Native file, export and colour dialogs.
use super::*;

pub(super) fn dialog(mode: &str) -> R<String> {
    use std::os::windows::process::CommandExt;
    let script = match mode {
        "export" => {
            "$d=[Windows.Forms.FolderBrowserDialog]::new();$d.Description='Select a folder for page proofs'"
        }
        "save" => {
            "$d=[Windows.Forms.SaveFileDialog]::new();$d.Filter='Verity magazine|*.v11';$d.FileName='Tideline.v11'"
        }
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
        "image" => include_str!("assets/read.ps1"),
        "export" => "if($d.ShowDialog($owner) -eq 'OK'){$d.SelectedPath}",
        "remove" => {
            r#"[Windows.Forms.MessageBox]::Show($owner,'Remove this object?','Verity','YesNo','Question','Button2').ToString()"#
        }
        "close" => {
            r#"[Windows.Forms.MessageBox]::Show($owner,'Save changes to this magazine?','Verity','YesNoCancel','Question').ToString()"#
        }
        "color" => "if($d.ShowDialog($owner) -eq 'OK'){($d.Color.ToArgb() -band 16777215)}",
        _ => "if($d.ShowDialog($owner) -eq 'OK'){$d.FileName}",
    };
    let code = format!(
        "$ErrorActionPreference='Stop';[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false);Add-Type -AssemblyName System.Windows.Forms;$owner=[Windows.Forms.Form]::new();$owner.TopMost=$true;$owner.ShowInTaskbar=$false;$owner.Opacity=0;$owner.Show();{script};{tail};$owner.Dispose()"
    );
    let res = ok(std::process::Command::new("powershell.exe")
        .creation_flags(0x08000000)
        .args(["-NoProfile", "-STA", "-Command", &code])
        .output())?;
    if !res.status.success() {
        return Err(String::from_utf8_lossy(&res.stderr).into_owned());
    }
    Ok(ok(String::from_utf8(res.stdout))?.trim().into())
}

pub(super) fn open_dialog<'a>(b: &mut Book<'a>, e: &mut Editor<'a>, view: &mut View) -> R<()> {
    if b.close(e)? {
        let path = dialog("open")?;
        if !path.is_empty() {
            let (new, ed) = Book::load(b.cap, Some(path.into()))?;
            let mut new = new;
            new.docks = std::mem::take(&mut b.docks);
            new.panels_hidden = b.panels_hidden;
            new.facing = b.facing;
            new.docket.open = b.docket.open;
            *b = new;
            *e = ed;
            *view = b.fitted(view.size);
        }
    }
    Ok(())
}
pub(super) fn save_dialog(b: &mut Book, e: &Editor, choose: bool, bar: &mut Bar) -> R<()> {
    if b.save(e, choose)? {
        bar.report = if b.last_bytes == 0 {
            "Already saved".into()
        } else {
            format!("Saved · {} bytes written", b.last_bytes)
        };
    }
    Ok(())
}
pub(super) fn export_dialog(b: &Book, e: &Editor, bar: &mut Bar) -> R<()> {
    let path = dialog("export")?;
    if !path.is_empty() {
        let target = b.export_pages(e, Path::new(&path))?;
        bar.report = format!(
            "{} PNGs in {}",
            b.total(),
            target.file_name().unwrap_or_default().to_string_lossy()
        );
    }
    Ok(())
}
pub(super) fn import_dialog(b: &mut Book, target: Option<usize>) -> R<()> {
    let reply = dialog("image")?;
    if !reply.is_empty() {
        let old = std::mem::take(&mut b.transform);
        b.select_art(target);
        if let Err(error) = b.import_reply(&reply) {
            b.transform = old;
            return Err(error);
        }
    }
    Ok(())
}
pub(super) fn choose_color(target: &mut u32) -> R<()> {
    let s = dialog("color")?;
    if !s.is_empty() {
        *target = ok(s.parse())?;
    }
    Ok(())
}
