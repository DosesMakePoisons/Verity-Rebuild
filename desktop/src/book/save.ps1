$d = [Windows.Forms.SaveFileDialog]::new()
$d.Filter = 'Verity magazine|*.v11'
$d.Title = 'Save under a new filename'
$d.OverwritePrompt = $false
$source = $env:VERITY_SAVE_SOURCE
$d.FileName = [Console]::In.ReadToEnd() + '.v11'
if ($source) {
    $d.InitialDirectory = [IO.Path]::GetDirectoryName($source)
    $stem = [IO.Path]::GetFileNameWithoutExtension($source)
    $d.FileName = "$stem 2.v11"
}
# An editable suggestion only. The storage operation decides who gets the name.
$d.add_FileOk({
    param($sender, $event)
    $file = $sender.FileName
    if ([IO.File]::Exists($file) -or [IO.File]::Exists("$file.bak")) {
        $event.Cancel = $true
        [void][Windows.Forms.MessageBox]::Show('That name is in use or reserved by a backup. Choose another filename.', 'Verity')
    }
})
