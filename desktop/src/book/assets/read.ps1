# Optional Windows Imaging Component metadata. Missing tags never prevent placement.
function Read-VerityPhoto([string]$file) {
    $title = ''
    $credit = ''
    $stream = $null
    try {
        Add-Type -AssemblyName PresentationCore
        $stream = [IO.File]::OpenRead($file)
        $decoder = [Windows.Media.Imaging.BitmapDecoder]::Create($stream, 'DelayCreation', 'None')
        $tags = $decoder.Frames[0].Metadata
        if ($tags) {
            $title = [string]$tags.Title
            $credit = [string]($tags.Author -join ', ')
            if ($tags.Format -eq 'png') {
                for ($i = 0; $i -lt 64 -and (!$title -or !$credit); $i++) {
                    $chunk = "/[${i}]tEXt"
                    if (!$tags.ContainsQuery($chunk)) { break }
                    if (!$title -and $tags.ContainsQuery("$chunk/{str=Title}")) {
                        $title = [string]$tags.GetQuery("$chunk/{str=Title}")
                    }
                    if (!$credit -and $tags.ContainsQuery("$chunk/{str=Author}")) {
                        $credit = [string]$tags.GetQuery("$chunk/{str=Author}")
                    }
                }
            }
        }
    } catch {
        # Filename fallback is applied by Studio.
    } finally {
        if ($stream) { $stream.Dispose() }
    }
    ConvertTo-Json -Compress -InputObject @($file, $title, $credit)
}
if ($d.ShowDialog($owner) -eq 'OK') { Read-VerityPhoto $d.FileName }
