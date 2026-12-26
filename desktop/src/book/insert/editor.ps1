$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
Add-Type -AssemblyName System.Windows.Forms

[Windows.Forms.Application]::EnableVisualStyles()
$m=[Text.Encoding]::UTF8.GetString([Convert]::FromBase64String([Console]::In.ReadToEnd()))|ConvertFrom-Json
$f=[Windows.Forms.Form]::new()
$f.Text='Verity Studio   /   '+$m.kind
$f.Font=[Drawing.Font]::new('Segoe UI',10)
$f.BackColor=[Drawing.Color]::FromArgb(245,248,249)
$f.ForeColor=[Drawing.Color]::FromArgb(20,55,62)
$f.StartPosition='CenterScreen'
$f.TopMost=$true
$f.FormBorderStyle='FixedDialog'
$f.MaximizeBox=$false
$f.ClientSize=[Drawing.Size]::new(880,540)
function Add-Element($type,$x,$y,$w,$h,$text){
 $obj=New-Object ("Windows.Forms."+$type)
 $obj.SetBounds($x,$y,$w,$h)
 $obj.Text=$text
 $f.Controls.Add($obj)
 return $obj
}
function Add-Button($x,$y,$w,$text,$act){
 $button=Add-Element Button $x $y $w 32 $text
 $button.FlatStyle='Flat'
 $button.FlatAppearance.BorderSize=0
 $button.BackColor=[Drawing.Color]::FromArgb(211,233,234)
 $button.Add_Click($act)
 return $button
}
function Add-Number($x,$label,$value,$min,$max){
 $null=Add-Element Label $x 20 64 25 $label
 $num=Add-Element NumericUpDown ($x+64) 17 60 30 ''
 $num.Maximum=$max
 $num.Minimum=$min
 $num.Value=$value
 return $num
}
$size=Add-Number 18 'Type pt' $m.size 6 48
$accent=Add-Button 155 14 95 'Colour' {
 $picker=[Windows.Forms.ColorDialog]::new()
 $picker.Color=$accent.BackColor
 if($picker.ShowDialog() -eq 'OK'){$accent.BackColor=$picker.Color}
 $picker.Dispose()
}
$accent.BackColor=[Drawing.ColorTranslator]::FromHtml('#'+$m.color)
$accent.ForeColor=[Drawing.Color]::White
$status=Add-Element Label 18 450 844 43 ''
$cancel=Add-Button 640 493 100 'Cancel' {$f.DialogResult='Cancel'}
$f.CancelButton=$cancel
$save=Add-Button 751 493 110 'Apply' {$f.DialogResult='OK'}
$save.BackColor=[Drawing.Color]::FromArgb(0,111,104)
$save.ForeColor=[Drawing.Color]::White
$gridMode=$m.kind -in 'Table','Graph'
$minWidth=[int]$env:VERITY_MIN_WIDTH
$maxWidth=[int]$env:VERITY_MAX_WIDTH
function Set-GridSize($h,$w){
 if($h -gt 500 -or $w -gt 26){throw 'Maximum size is 500 rows by 26 columns'}
 $g.ColumnCount=$w
 $g.RowCount=$h
 for($j=0;$j -lt $w;$j++){$g.Columns[$j].MinimumWidth=$minWidth;$g.Columns[$j].HeaderText=[string][char](65+$j)}
 for($j=0;$j -lt $h;$j++){$g.Rows[$j].HeaderCell.Value=[string]($j+1)}
}
function Resize-Grid {
 if($rows.Value -lt $g.RowCount -or $cols.Value -lt $g.ColumnCount){
  if([Windows.Forms.MessageBox]::Show('Remove cells outside the new grid and clear merges?','Resize','OKCancel') -ne 'OK'){return}
  $m.merges=@()
 }
 Set-GridSize ([int]$rows.Value) ([int]$cols.Value)
}
function Read-GridText([string]$text,[string]$delimiter=','){
 if(!$text.Length){return}
 # Match one complete field at the current offset, including its separator.
 # A blank record is data. A final newline terminates the preceding record.
 $d=[regex]::Escape($delimiter)
 $field=[regex]::new(('\G(?:"((?:[^"]|"")*)"|([^{0}\r\n]*))({0}|\r\n|\r|\n|\z)' -f $d))
 $lines=[Collections.ArrayList]::new()
 $line=[Collections.ArrayList]::new()
 $max=0
 $pos=0
 while($true){
  $match=$field.Match($text,$pos)
  if(!$match.Success -or (!$match.Groups[1].Success -and $match.Groups[2].Value.StartsWith('"'))){
   throw ('Malformed quoted field in row '+($lines.Count+1))
  }
  $value=if($match.Groups[1].Success){$match.Groups[1].Value.Replace('""','"')}else{$match.Groups[2].Value}
  if([Text.Encoding]::UTF8.GetByteCount($value) -gt 4096){throw 'Cell exceeds 4096 UTF-8 bytes'}
  [void]$line.Add($value)
  if($line.Count -gt 26){throw 'Maximum size is 26 columns'}
  $pos+=$match.Length
  if($match.Groups[3].Value -eq $delimiter){continue}
  [void]$lines.Add($line)
  $max=[Math]::Max($max,$line.Count)
  if($lines.Count -gt 500){throw 'Maximum size is 500 rows'}
  if($pos -ge $text.Length){break}
  $line=[Collections.ArrayList]::new()
 }
 $r=$g.CurrentCell.RowIndex
 $c=$g.CurrentCell.ColumnIndex
 Set-GridSize ([Math]::Max($g.RowCount,($r+$lines.Count))) ([Math]::Max($g.ColumnCount,($c+$max)))
 foreach($line in $lines){
  for($j=0;$j -lt $max;$j++){
   $g.Rows[$r].Cells[$c+$j].Value=if($j -lt $line.Count){$line[$j]}else{''}
  }
  $r++
 }
 $rows.Value=$g.RowCount
 $cols.Value=$g.ColumnCount
}
function Select-Delimiter([string]$text,[bool]$spreadsheet){
 if($text.Contains([char]9) -or !$text.Contains(',') -or $spreadsheet){return [string][char]9}
 $sample=$text.Substring(0,[Math]::Min(100,$text.Length))
 $choice=[Windows.Forms.MessageBox]::Show($f,("Split at commas? Yes uses CSV. No keeps one column."+[Environment]::NewLine+$sample),'Paste','YesNoCancel','Question','Button2')
 if($choice -eq 'Yes'){return ','}
 if($choice -eq 'No'){return [string][char]9}
}
function Paste-Cells {
 try{
  $text=[Windows.Forms.Clipboard]::GetText()
  $delimiter=Select-Delimiter $text ([Windows.Forms.Clipboard]::ContainsData('Biff8'))
  if($delimiter){Read-GridText $text $delimiter}
 }catch{$status.Text=$_.Exception.Message}
}
function Mark-Merges {
 foreach($row in $g.Rows){foreach($cell in $row.Cells){$cell.Style.BackColor=[Drawing.Color]::White}}
 foreach($area in $m.merges){
  for($y=$area[0];$y -lt ($area[0]+$area[2]);$y++){
   for($x=$area[1];$x -lt ($area[1]+$area[3]);$x++){$g.Rows[$y].Cells[$x].Style.BackColor=[Drawing.Color]::LightCyan}
  }
 }
}
function Merge-Cells {
 $sel=$g.SelectedCells
 if($sel.Count -lt 2){return}
 $x=$sel|Measure-Object ColumnIndex -Minimum -Maximum
 $y=$sel|Measure-Object RowIndex -Minimum -Maximum
 $h=$y.Maximum-$y.Minimum+1
 $w=$x.Maximum-$x.Minimum+1
 if(($h*$w) -ne $sel.Count){$status.Text='Select a rectangle first';return}
 $m.merges+=,@([int]$y.Minimum,[int]$x.Minimum,[int]$h,[int]$w)
 Mark-Merges
}
if($gridMode){
 $dataBox=Add-Element CheckBox 18 493 128 32 'Show data'
 $dataBox.Checked=$m.show_data
 $null=Add-Button 241 493 96 'Clear cells' {
  if([Windows.Forms.MessageBox]::Show('Clear cell values and merges?','Clear','OKCancel') -eq 'OK'){
   foreach($row in $g.Rows){foreach($cell in $row.Cells){$cell.Value=''}}
   $m.merges=@()
   Mark-Merges
  }
 }
 $null=Add-Button 349 493 105 'Import CSV' {
  $csv=[Windows.Forms.OpenFileDialog]::new()
  $csv.Filter='Delimited files|*.csv;*.tsv;*.txt'
  if($csv.ShowDialog() -eq 'OK'){
   try{
    $delimiter=if([IO.Path]::GetExtension($csv.FileName) -eq '.csv'){','}else{[string][char]9}
    Read-GridText ([IO.File]::ReadAllText($csv.FileName)) $delimiter
   }catch{$status.Text=$_.Exception.Message}
  }
  $csv.Dispose()
 }
 $null=Add-Button 466 493 120 'Fill down' {
  [void]$g.EndEdit()
  $start=$g.CurrentCell
  $formula=([string]$start.Value).Trim()
  if(!$formula.StartsWith('=')){$status.Text='Select a formula to fill the column below.';return}
  for($j=$start.RowIndex+1;$j -lt $g.RowCount;$j++){
   $gap=$j-$start.RowIndex
   $g.Rows[$j].Cells[$start.ColumnIndex].Value=[regex]::Replace($formula,'(?i)\b([a-z])([0-9]+)',{param($match) $match.Groups[1].Value+([int]$match.Groups[2].Value+$gap)})
  }
 }
 $padding=Add-Number 266 'Padding' $m.padding 0 24
 $header=Add-Element CheckBox 409 15 155 30 'Repeat header'
 $header.Checked=$m.header
 $border=Add-Element CheckBox 572 15 93 30 'Borders'
 $border.Checked=$m.borders
 $chart=Add-Element ComboBox 688 16 173 30 ''
 $chart.DropDownStyle='DropDownList'
 $chart.Items.AddRange(@('Table','Bar','Line','Points'))
 $chart.SelectedItem=if($m.kind -eq 'Graph'){$m.chart}else{'Table'}
 $f.ClientSize=[Drawing.Size]::new(880,588)
 $placementLabel=Add-Element Label 18 546 200 28 'Table and contents'
 $placement=Add-Element ComboBox 220 541 640 30 ''
 $placement.DropDownStyle='DropDownList'
 $choices=@('Together','FixedStart','FixedContents','BothFixed','AfterContents','AllowGap')
 $placement.Items.AddRange(@('Keep table together','Lock table start and move contents if needed','Lock contents position','Lock both positions','Start after contents on the last contents page','Allow contents to interrupt this table'))
 if($m.placement -in $choices){$placement.SelectedIndex=[array]::IndexOf($choices,$m.placement)}
 elseif($m.kind -eq 'Table'){[void]$placement.Items.Add('Keep previous page order');$placement.SelectedIndex=6}
 else{$placement.SelectedIndex=0}
 $placement.Enabled=$chart.SelectedItem -eq 'Table'
 $chart.Add_SelectedIndexChanged({$placement.Enabled=$chart.SelectedItem -eq 'Table'})
 $rows=Add-Number 18 'Rows' $m.rows.Count 1 500
 $cols=Add-Number 155 'Columns' $m.widths.Count 1 26
 $rows.Top=62
 $cols.Top=62
 foreach($ctl in $f.Controls){if($ctl.Text -in 'Rows','Columns'){$ctl.Top=65}}
 $gridPicker=Add-Button 152 493 80 'Grid...' {
  $pick=[Windows.Forms.Form]::new()
  $pick.Text='Blank grid'
  $pick.FormBorderStyle='FixedToolWindow'
  $pick.StartPosition='CenterParent'
  $pick.ClientSize=[Drawing.Size]::new(252,234)
  $pick.TopMost=$true
  $note=[Windows.Forms.Label]::new()
  $note.SetBounds(10,207,232,24)
  $note.Text='Choose columns x rows'
  $pick.Controls.Add($note)
  for($i=0;$i -lt 80;$i++){
   $button=[Windows.Forms.Button]::new()
   $button.Tag=$i
   $button.SetBounds((7+24*($i%10)),(8+24*[Math]::Floor($i/10)),22,22)
   $button.FlatStyle='Flat'
   $button.Add_MouseEnter({
    $x=$this.Tag%10
    $y=[Math]::Floor($this.Tag/10)
    $note.Text=([string]($x+1))+' columns x '+($y+1)+' rows'
    foreach($item in $pick.Controls){
     if($null -eq $item.Tag){continue}
     $item.BackColor=if($item.Tag%10 -le $x -and [Math]::Floor($item.Tag/10) -le $y){[Drawing.Color]::Teal}else{[Drawing.Color]::White}
    }
   })
   $button.Add_Click({$pick.Tag=$this.Tag;$pick.DialogResult='OK'})
   $pick.Controls.Add($button)
  }
  if($pick.ShowDialog($f) -eq 'OK' -and [Windows.Forms.MessageBox]::Show('Replace the current grid with blank cells?','New grid','OKCancel') -eq 'OK'){
   $cols.Value=1+$pick.Tag%10
   $rows.Value=1+[Math]::Floor($pick.Tag/10)
   $m.merges=@()
   $g.Rows.Clear()
   Set-GridSize ([int]$rows.Value) ([int]$cols.Value)
   $g.CurrentCell=$g.Rows[0].Cells[0]
  }
  $pick.Dispose()
 }
 $null=Add-Button 291 58 72 'Resize' {Resize-Grid}
 $null=Add-Button 370 58 87 '+ Row' {if($rows.Value -lt 500){$rows.Value++;Resize-Grid}}
 $null=Add-Button 464 58 93 '+ Column' {if($cols.Value -lt 26){$cols.Value++;Resize-Grid}}
 $null=Add-Button 564 58 90 'Paste' {Paste-Cells}
 $null=Add-Button 661 58 85 'Merge' {Merge-Cells}
 $null=Add-Button 753 58 108 'Split all' {$m.merges=@();Mark-Merges}
 $g=Add-Element DataGridView 18 105 844 330 ''
 $g.Add_ColumnWidthChanged({if($_.Column.Width -gt $maxWidth){$_.Column.Width=$maxWidth}})
 $g.AllowUserToAddRows=$false
 $g.AllowUserToDeleteRows=$false
 $g.BackgroundColor=[Drawing.Color]::White
 $g.RowHeadersWidth=56
 $g.SelectionMode='CellSelect'
 $g.AutoSizeColumnsMode='None'
 $g.ColumnHeadersHeight=30
 $g.DefaultCellStyle.SelectionBackColor=[Drawing.Color]::Teal
 $g.RowTemplate.Height=27
 Set-GridSize $m.rows.Count $m.widths.Count
 for($j=0;$j -lt $g.ColumnCount;$j++){$g.Columns[$j].Width=$m.widths[$j]}
 for($i=0;$i -lt $g.RowCount;$i++){
  for($j=0;$j -lt $g.ColumnCount;$j++){$g.Rows[$i].Cells[$j].Value=$m.rows[$i][$j]}
 }
 Mark-Merges
 $g.Add_KeyDown({if($_.Control -and $_.KeyCode -eq 'V'){$_.SuppressKeyPress=$true;Paste-Cells}})
 $f.ActiveControl=$g
 $status.Text='Tab moves between cells. Drag dividers for widths. Paste CSV or Excel. Merge uses the top-left value.'+[Environment]::NewLine+'Try =SUM(B2:B8), =B2*C2 or $sqrt(2)$. Charts use labels from A and numbers from B.'
}else{
 $inputBox=Add-Element TextBox 18 106 844 324 ''
 $inputBox.Multiline=$true
 $inputBox.AcceptsReturn=$true
 $inputBox.AcceptsTab=$true
 $inputBox.ScrollBars='Vertical'
 $inputBox.Font=[Drawing.Font]::new('Consolas',15)
 $inputBox.Text=$m.code
 $inputBox.SelectAll()
 $f.ActiveControl=$inputBox
 $status.Text='Text will be placed in an editable frame. Select it and press F2 to revise.'
 if($m.kind -eq 'Equation'){
  $x=18
  foreach($pair in @('Fraction|a/b','Power|x^2','Index|x_i','Root|sqrt(2)','Sum|sum_(i=1)^n i','Integral|integral_0^1 x dif x','Greek|theta','Matrix|mat(1,2;3,4)','Brackets|(x+y)')){
   $t=$pair.Split('|')
   $btn=Add-Button $x 58 88 $t[0] {$inputBox.SelectedText=$this.Tag;[void]$inputBox.Focus()}
   $btn.Tag=$t[1]
   $x+=94
  }
  $status.Text='Enter Typst math without dollar signs. For example, 1/2 rho v^2 or cos(theta) + sin(theta).'
 }
}
if($m.kind -eq 'Graph'){$status.Text='Column A labels the horizontal axis. Column B supplies the values. Enter =SIND(A2) or =COSD(A2) and fill down.'}
if($env:VERITY_HINT){$status.ForeColor=[Drawing.Color]::Firebrick;$status.Text=$env:VERITY_HINT}
if($env:VERITY_HINT -like 'Choose again. Cancel and select the page again.*'){$save.Enabled=$false}
if($f.ShowDialog() -eq 'OK'){
 $m.size=[int]$size.Value
 $m.color=($accent.BackColor.ToArgb().ToString('X8')).Substring(2)
 if($gridMode){
  [void]$g.EndEdit()
  $m.rows=@()
  foreach($r in $g.Rows){$m.rows+=,@($r.Cells|ForEach-Object {[string]$_.Value})}
  $m.widths=@($g.Columns|ForEach-Object {$_.Width})
  $m.show_data=$dataBox.Checked
  $m.padding=[int]$padding.Value
  $m.header=$header.Checked
  $m.borders=$border.Checked
  if($chart.SelectedItem -eq 'Table'){
   $m.kind='Table'
   if($placement.SelectedIndex -lt $choices.Count){
    $m | Add-Member NoteProperty placement $choices[$placement.SelectedIndex] -Force
   }
  }else{$m.kind='Graph';$m.chart=$chart.SelectedItem;$m.PSObject.Properties.Remove('placement')}
 }else{$m.code=$inputBox.Text}
 [Console]::Write(($m|ConvertTo-Json -Compress -Depth 8))
}
$f.Dispose()
