# Layouts arrive on stdin. No publication content is evaluated as script.
[Console]::InputEncoding = [Text.UTF8Encoding]::new($false)
$variants = @()
while ($null -ne ($line = [Console]::ReadLine())) {
    $variants += ($line | ConvertFrom-Json)
}
$form = [Windows.Forms.Form]::new()
$form.Text = 'Verity   |   Recover a resize'
$form.StartPosition = 'CenterScreen'
$form.AutoScroll = $true
$form.ClientSize = [Drawing.Size]::new((360 * $variants.Count + 20), 730)
function Place-Control($type, $text, $x, $y, $w, $h) {
    $control = New-Object ('Windows.Forms.' + $type)
    $control.Text = $text
    $control.SetBounds($x, $y, $w, $h)
    $form.Controls.Add($control)
    $control
}
$intro = Place-Control Label "Compare layouts and choose one to open. All versions will be saved as separate .v11 files in a folder you choose. Your original stays unchanged." 16 12 670 40
$cancel = Place-Control Button 'Stay here' 16 680 140 32
$cancel.DialogResult = 'Cancel'
$form.CancelButton = $cancel
$form.AcceptButton = $cancel
for ($i = 0; $i -lt $variants.Count; $i++) {
    $v = $variants[$i]
    $x = 16 + 360 * $i
    $title = Place-Control Label ($v.name + '   |   ' + $v.pages.Count + ' pages') $x 59 330 22
    $list = Place-Control ComboBox '' $x 84 330 25
    $list.DropDownStyle = 'DropDownList'
    foreach ($page in $v.pages) { [void]$list.Items.Add(($page -split "`n")[0]) }
    $preview = Place-Control PictureBox '' $x 116 330 432
    $preview.SizeMode = 'Zoom'
    $detail = Place-Control TextBox '' $x 554 330 65
    $detail.Multiline = $true
    $detail.ScrollBars = 'Vertical'
    $detail.ReadOnly = $true
    $list.Tag = @($v, $preview, $detail)
    $list.Add_SelectedIndexChanged({
        $version, $box, $facts = $this.Tag
        $n = $this.SelectedIndex
        $facts.Text = $version.pages[$n].Replace("`n", "`r`n")
        if ($box.Image) { $box.Image.Dispose(); $box.Image = $null }
        if ($version.proofs[$n]) {
            $stream = [IO.MemoryStream]::new([Convert]::FromBase64String($version.proofs[$n]))
            $picture = [Drawing.Image]::FromStream($stream)
            $box.Image = [Drawing.Bitmap]::new($picture)
            $picture.Dispose()
            $stream.Dispose()
        } else { $facts.AppendText("  Preview unavailable") }
    })
    $list.SelectedIndex = 0
    $pick = Place-Control Button ('Open ' + $v.name + '.v11') $x 628 330 36
    $pick.Tag = $v.name
    $pick.Add_Click({ $form.Tag = $this.Tag; $form.DialogResult = 'OK' })
}
if ($form.ShowDialog($owner) -eq 'OK') { $form.Tag }
$form.Dispose()
