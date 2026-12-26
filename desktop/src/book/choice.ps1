$ErrorActionPreference = 'Stop'
[Console]::InputEncoding = [Text.UTF8Encoding]::new($false)
$text = [Console]::In.ReadToEnd()
Add-Type -AssemblyName System.Windows.Forms
$form = [Windows.Forms.Form]::new()
$form.Text = 'Verity - Pending edit'
$form.TopMost = $true
$form.StartPosition = 'CenterScreen'
$form.ClientSize = [Drawing.Size]::new(700,480)
$form.MinimumSize = [Drawing.Size]::new(650,350)
$body = [Windows.Forms.TextBox]::new()
$body.Multiline = $true
$body.ReadOnly = $true
$body.ScrollBars = 'Vertical'
$body.SetBounds(16,16,668,394)
$body.Anchor = 'Top,Bottom,Left,Right'
$body.Font = [Drawing.Font]::new('Segoe UI',11)
$body.Text = $text
if ($body.Text -cne $text) { throw 'Incomplete review' }
$form.Controls.Add($body)
function Add-Choice($left,$caption,$value) {
    $button = [Windows.Forms.Button]::new()
    $button.SetBounds($left,426,200,38)
    $button.Anchor = 'Bottom,Right'
    $button.Text = $caption
    $button.Tag = $value
    $button.Add_Click({ $form.Tag = $this.Tag; $form.Close() })
    $form.Controls.Add($button)
    return $button
}
$stay = Add-Choice 48 'Stay open' 'Cancel'
$form.AcceptButton = $stay
$form.CancelButton = $stay
$form.ActiveControl = $stay
switch ($env:VERITY_CHOICE) {
    'undo-pending' {
        $stay.Text = 'Keep pending edit'
        $null = Add-Choice 484 'Undo pending edit' 'Undo'
    }
    'pending-close' {
        if ($env:VERITY_RETRY -eq '1') { $null = Add-Choice 266 'Retry edit and stay open' 'Retry' }
        $null = Add-Choice 484 'Leave without saving...' 'Leave'
    }
    'confirm-loss' {
        $form.Text = 'Verity - Confirm loss of all unsaved work'
        $null = Add-Choice 484 'Lose changes and leave' 'Leave'
    }
    default { throw 'Unknown choice' }
}
$null = $form.ShowDialog()
$form.Tag
$form.Dispose()
