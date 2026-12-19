# Single-use Windows Server 2022 runner. No credentials, cache or shared toolchain.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
if ($env:HOST_KIND -ne 'github-hosted' -or $env:RUNNER_ARCH -ne 'X64' -or $env:RUNNER_OS -ne 'Windows') {
  throw 'Only a standard Windows x64 hosted runner is allowed'
}
$base = "D:\lifeos-$env:GITHUB_RUN_ID-$env:GITHUB_RUN_ATTEMPT"
$null = New-Item -ItemType Directory -Path $base
$root = "$base\src"
$tools = "$root\.tools"
$nodeDir = "$tools\node-v24.18.0-win-x64"
$rustup = (Get-Command rustup.exe).Source
$env:RUSTUP_TOOLCHAIN = '1.96.1-x86_64-pc-windows-msvc'
$env:RUSTUP_HOME = "$tools\rustup"
$env:CARGO_HOME = "$tools\cargo"
$env:CARGO_TARGET_DIR = "$base\target"
$env:CARGO_INCREMENTAL = '0'
$env:CARGO_TERM_COLOR = 'never'
$env:CI = 'true'
$env:PYTHONDONTWRITEBYTECODE = '1'
$PSVersionTable.PSVersion.ToString()
powershell -NoProfile -Command '$PSVersionTable.PSVersion.ToString()'
Get-CimInstance Win32_OperatingSystem | Select-Object Caption,Version,OSArchitecture
Get-PSDrive D | Select-Object Name,Free
git --version
python --version
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationVersion
if (!$vs) { throw 'MSVC x64 missing' }
"Visual Studio $vs"
Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\Lib" -Name
python "$PSScriptRoot\reconstruct.py" $root
Set-Location $root
$null = New-Item -ItemType Directory -Path $tools
$dist = 'https://nodejs.org/dist/v24.18.0'
$file = 'node-v24.18.0-win-x64.zip'
Invoke-WebRequest "$dist/SHASUMS256.txt" -OutFile "$base\sums"
$expected = @(Get-Content "$base\sums" | Where-Object { $_ -match '^[a-f0-9]{64} +node-v24\.18\.0-win-x64\.zip$' })
if ($expected.Count -ne 1) { throw 'Node checksum unavailable' }
Invoke-WebRequest "$dist/$file" -OutFile "$base\$file"
if ((Get-FileHash "$base\$file").Hash -ne $expected[0].Substring(0,64)) { throw 'Node checksum mismatch' }
$expected
Expand-Archive -LiteralPath "$base\$file" -DestinationPath $tools
$env:Path = "$nodeDir;$tools\pnpm\node_modules\.bin;$env:CARGO_HOME\bin;$env:Path"
node "$PSScriptRoot\check.mjs" $root
npm.cmd install --prefix "$tools\pnpm" --no-fund --no-audit --no-save --package-lock=false pnpm@11.10.0
$null = New-Item -ItemType Directory -Path "$env:CARGO_HOME\bin" -Force
foreach ($proxy in @('rustup','cargo','rustc','rustdoc')) {
  Copy-Item -LiteralPath $rustup -Destination "$env:CARGO_HOME\bin\$proxy.exe"
}
rustup toolchain install $env:RUSTUP_TOOLCHAIN --profile minimal --no-self-update
. .\scripts\use-local-dev-env.ps1
if ((node --version) -ne 'v24.18.0' -or (pnpm.cmd --version) -ne '11.10.0' -or
    (rustc --version) -notmatch '^rustc 1\.96\.1 ' -or (cargo --version) -notmatch '^cargo 1\.96\.1 ') {
  throw 'tool version mismatch'
}
rustc -vV
pnpm.cmd install --frozen-lockfile
cargo fetch --locked --manifest-path src-tauri/Cargo.toml --target x86_64-pc-windows-msvc
python "$PSScriptRoot\execute.py" $root
exit $LASTEXITCODE
