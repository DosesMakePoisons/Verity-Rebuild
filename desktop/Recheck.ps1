$ErrorActionPreference='Stop'
$root=$PSScriptRoot
if(!$env:CARGO_TARGET_DIR){$env:CARGO_TARGET_DIR="$root/target"}
$run=Join-Path "$env:CARGO_TARGET_DIR/proof" ([guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory "$run/bin" | Out-Null
Push-Location $root
try{
 cargo clippy --locked --offline --release --all-targets -- -D warnings *> "$run/clippy.log"
 if($LASTEXITCODE){throw "Clippy failed, see $run"}
 cargo test --locked --offline *> "$run/test.log"
 if($LASTEXITCODE){throw "Tests failed, see $run"}
 cargo build --release --locked --offline *> "$run/release.log"
 if($LASTEXITCODE){throw "Release build failed, see $run"}
 $exe="$run/bin/Verity.exe"
 Copy-Item "$env:CARGO_TARGET_DIR/release/verity-c11.exe" $exe
 Copy-Item "$root/../crates/door/tests/fixtures/shared.bin" "$run/bin"
 function Invoke-VerityRun([string]$arguments,[string]$name){
  $process=Start-Process $exe -ArgumentList $arguments -WindowStyle Hidden -PassThru -RedirectStandardError "$run/$name.log"
  if(!$process.WaitForExit(60000)){throw "Timeout in $name"}
  if($process.ExitCode){throw "Failed $name, see $run"}
 }
 Invoke-VerityRun ('--tideline "--check='+$run+'/edit" --exercise') 'integration'
 Invoke-VerityRun ('"'+$run+'/edit/edited.v11" "--check='+$run+'/reopen" --continue') 'reopen'
 $rows=foreach($page in 1..8){
  $one=(Get-FileHash "$run/edit/edited$page.png").Hash
  $two=(Get-FileHash "$run/reopen/page$page.png").Hash
  if($one -ne $two){throw "Page $page changed"}
  "Page $page   $one   identical"
 }
 $rows|Set-Content "$run/pixels.txt"
 if((Get-FileHash "$run/edit/edited.v11").Hash -ne (Get-FileHash "$run/reopen/issue.v11.bak").Hash){throw "File changed after reopening"}
 if((Get-FileHash "$run/edit/edited.v11").Hash -eq (Get-FileHash "$run/reopen/issue.v11").Hash){throw "Continued edit missing"}
 Get-Content "$run/edit/checks.txt"
 Get-Content "$run/test.log" -Tail 3
 $run
}finally{Pop-Location}
