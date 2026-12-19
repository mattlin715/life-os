[CmdletBinding()]
param(
  [Parameter(Mandatory=$true)][string]$Mirror,
  [Parameter(Mandatory=$true)][string]$Transfer,
  [Parameter(Mandatory=$true)][string]$Logs
)
$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT' -or $env:PROCESSOR_ARCHITECTURE -ne 'AMD64') { throw 'Windows x64 required' }
$Mirror = (Resolve-Path -LiteralPath $Mirror).Path
$Transfer = (Resolve-Path -LiteralPath $Transfer).Path
$Logs = [IO.Path]::GetFullPath($Logs)
if ($Logs.StartsWith($Mirror, [StringComparison]::OrdinalIgnoreCase)) { throw 'Use an external log directory' }
if (Test-Path -LiteralPath $Logs) { throw 'Use an unused log directory' }
$mirrorCheck = Join-Path $PSScriptRoot 'mirror.mjs'
$node = Join-Path $Mirror '.tools\node-v24.18.0-win-x64\node.exe'
$null = New-Item -ItemType Directory -Path $Logs
function Assert-LifeOsMirror([string]$Step) {
  & $node $mirrorCheck check $Mirror $Transfer > (Join-Path $Logs "$Step.json") 2> (Join-Path $Logs "$Step.stderr")
  $code = $LASTEXITCODE
  Set-Content -LiteralPath (Join-Path $Logs "$Step.exit") -Value $code
  if ($code -ne 0) { throw "Mirror drift or check failure at $Step" }
}
function Assert-LifeOsVersion([string]$Tool, [string]$Expected) {
  $actual = & $Tool --version
  if ($LASTEXITCODE -ne 0 -or ($actual -join ' ') -notmatch $Expected) { throw "Wrong version for $Tool" }
  Add-Content -LiteralPath (Join-Path $Logs 'versions.log') -Value "$Tool $actual"
}
Push-Location $Mirror
try {
  Assert-LifeOsMirror 'before'
  $env:RUSTUP_TOOLCHAIN = '1.96.1-x86_64-pc-windows-msvc'
  . .\scripts\use-local-dev-env.ps1
  Assert-LifeOsVersion 'node' '^v24\.18\.0$'
  Assert-LifeOsVersion 'pnpm' '^11\.10\.0$'
  Assert-LifeOsVersion 'rustc' '^rustc 1\.96\.1 '
  Assert-LifeOsVersion 'cargo' '^cargo 1\.96\.1 '
  Assert-LifeOsVersion 'git' '^git version '
  $argv = '-NoProfile -ExecutionPolicy Bypass -File .\scripts\verify.ps1'
  $exe = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
  $null = New-Item -ItemType File -Path (Join-Path $Transfer 'canonical.attempt')
  Set-Content -LiteralPath (Join-Path $Logs 'command.txt') -Value "powershell $argv"
  $job = Start-Process -FilePath $exe -ArgumentList $argv -WorkingDirectory $Mirror -NoNewWindow -Wait -PassThru -RedirectStandardOutput (Join-Path $Logs 'stdout.log') -RedirectStandardError (Join-Path $Logs 'stderr.log')
  $code = $job.ExitCode
  if ($null -eq $code) { throw 'Unknown process result' }
  Set-Content -LiteralPath (Join-Path $Logs 'canonical.exit') -Value $code
  Assert-LifeOsMirror 'after'
} finally {
  Pop-Location
  Get-ChildItem -LiteralPath $Logs -File | Where-Object { $_.Name -ne 'hashes.csv' } | Get-FileHash -Algorithm SHA256 | Export-Csv -LiteralPath (Join-Path $Logs 'hashes.csv') -NoTypeInformation
}
exit $code
