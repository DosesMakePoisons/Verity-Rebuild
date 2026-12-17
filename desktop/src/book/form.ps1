$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
Add-Type -AssemblyName System.Windows.Forms
$f=[Windows.Forms.Form]::new()
$form=ConvertFrom-Json -InputObject $env:VERITY_FORM
$title=$form.title
$fields=$form.fields
$limit=$form.limit
$f.Text="Verity Studio    /    $title"
$buttons=18+68*$fields.Count
$f.ClientSize=[Drawing.Size]::new(440,($buttons+52))
$f.StartPosition='CenterScreen'
$f.TopMost=$true
$f.FormBorderStyle='FixedDialog'
function New-Field($label,$value,$y){
$l=[Windows.Forms.Label]::new()
$l.Text=$label
$l.SetBounds(18,$y,392,20)
$f.Controls.Add($l)
$t=[Windows.Forms.TextBox]::new()
$t.SetBounds(18,($y+22),400,27)
# WinForms counts UTF-16 units. Rust applies the character limit after cleanup.
$t.MaxLength=2*$limit
$t.Text=$value
$f.Controls.Add($t)
return $t
}
$inputs=@(for($i=0;$i -lt $fields.Count;$i++){
    New-Field $fields[$i][0] $fields[$i][1] (16+68*$i)
})
$save=[Windows.Forms.Button]::new()
$save.SetBounds(318,$buttons,100,32)
$save.Text='Apply'
$save.DialogResult='OK'
$f.Controls.Add($save)
$f.AcceptButton=$save
$cancel=[Windows.Forms.Button]::new()
$cancel.SetBounds(210,$buttons,100,32)
$cancel.Text='Cancel'
$cancel.DialogResult='Cancel'
$f.Controls.Add($cancel)
$f.CancelButton=$cancel
$f.ActiveControl=$inputs[0]
$inputs[0].SelectAll()
if($f.ShowDialog() -eq 'OK'){
    ConvertTo-Json -Compress -InputObject @($inputs | ForEach-Object { $_.Text })
}
$f.Dispose()
