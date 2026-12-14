& {
    $ErrorActionPreference = 'Stop'
    $lifeOsAdb = (Resolve-Path -LiteralPath '<WINDOWS_PROJECT>\platform-tools\adb.exe').Path
    $lifeOsSerial = '<DEVICE_SERIAL>'
    $lifeOsPackage = 'com.lifeos.review.v15.a'
    $lifeOsExpectedHash = '14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca'
    $lifeOsDir = Join-Path '<WINDOWS_PROJECT>' ('life-os-fresh-' + (Get-Date -Format 'yyyyMMdd-HHmmss-fff'))
    New-Item -ItemType Directory -Path $lifeOsDir -ErrorAction Stop | Out-Null
    $lifeOsUtf8 = [System.Text.UTF8Encoding]::new($false)
    Write-Host "紀錄目錄：$lifeOsDir"
    $lifeOsApkInput = (Read-Host '貼上 0.3.9 APK 的完整檔案路徑').Trim().Trim('"')
    $lifeOsApk = (Resolve-Path -LiteralPath $lifeOsApkInput).Path
    $lifeOsApkFile = Get-Item -LiteralPath $lifeOsApk
    $lifeOsApkHash = (Get-FileHash -LiteralPath $lifeOsApk -Algorithm SHA256).Hash.ToLowerInvariant()
    $lifeOsLocalApk = [ordered]@{ path = $lifeOsApk; bytes = $lifeOsApkFile.Length; sha256 = $lifeOsApkHash; expected_sha256 = $lifeOsExpectedHash }
    [IO.File]::WriteAllText((Join-Path $lifeOsDir 'LOCAL_APK.json'), ($lifeOsLocalApk | ConvertTo-Json), $lifeOsUtf8)
    if ($lifeOsApkFile.PSIsContainer -or $lifeOsApkFile.Length -ne 34728154 -or $lifeOsApkHash -ne $lifeOsExpectedHash) {
        throw 'APK 大小或 SHA-256 不符；停止，不操作手機。'
    }

    function Read-LifeOsFresh {
        param([string]$Name, [string[]]$Command)
        $lifeOsArgs = @('-s', $lifeOsSerial) + $Command
        foreach ($lifeOsArg in $lifeOsArgs) {
            if ($lifeOsArg -notmatch '^[A-Za-z0-9._:/=,+~\-]+$') { throw 'ADB 參數含未允許字元；停止。' }
        }
        $lifeOsOutPath = Join-Path $lifeOsDir ($Name + '.stdout')
        $lifeOsErrPath = Join-Path $lifeOsDir ($Name + '.stderr')
        $lifeOsOut = [IO.File]::Open($lifeOsOutPath, [IO.FileMode]::CreateNew)
        $lifeOsErr = [IO.File]::Open($lifeOsErrPath, [IO.FileMode]::CreateNew)
        $lifeOsProc = New-Object System.Diagnostics.Process
        $lifeOsProc.StartInfo.FileName = $lifeOsAdb
        $lifeOsProc.StartInfo.Arguments = $lifeOsArgs -join ' '
        $lifeOsProc.StartInfo.UseShellExecute = $false
        $lifeOsProc.StartInfo.CreateNoWindow = $true
        $lifeOsProc.StartInfo.RedirectStandardOutput = $true
        $lifeOsProc.StartInfo.RedirectStandardError = $true
        $lifeOsStarted = [DateTimeOffset]::UtcNow.ToString('o')
        $lifeOsTimedOut = $false
        try {
            $lifeOsProc.Start() | Out-Null
            $lifeOsOutTask = $lifeOsProc.StandardOutput.BaseStream.CopyToAsync($lifeOsOut)
            $lifeOsErrTask = $lifeOsProc.StandardError.BaseStream.CopyToAsync($lifeOsErr)
            if (-not $lifeOsProc.WaitForExit(30000)) {
                $lifeOsTimedOut = $true
                $lifeOsProc.Kill()
                $lifeOsProc.WaitForExit()
            }
            $null = $lifeOsOutTask.GetAwaiter().GetResult()
            $null = $lifeOsErrTask.GetAwaiter().GetResult()
            $lifeOsExit = $lifeOsProc.ExitCode
        }
        finally { $lifeOsOut.Dispose(); $lifeOsErr.Dispose(); $lifeOsProc.Dispose() }
        $lifeOsRecord = [ordered]@{ executable = $lifeOsAdb; args = $lifeOsArgs; started_utc = $lifeOsStarted; exit = $lifeOsExit; timed_out = $lifeOsTimedOut }
        [IO.File]::WriteAllText((Join-Path $lifeOsDir ($Name + '.command.json')), ($lifeOsRecord | ConvertTo-Json -Depth 5), $lifeOsUtf8)
        Write-Host "[$Name] exit=$lifeOsExit"
        if ($lifeOsTimedOut -or $lifeOsExit -ne 0) {
            Write-Host ([IO.File]::ReadAllText($lifeOsErrPath, [Text.Encoding]::UTF8))
            throw "$Name 未成功；紀錄保留在 $lifeOsDir，不重跑、不清資料。"
        }
        return [IO.File]::ReadAllText($lifeOsOutPath, [Text.Encoding]::UTF8)
    }

    $lifeOsState = (Read-LifeOsFresh 'device-state' @('get-state')).Trim()
    if ($lifeOsState -ne 'device') { throw '指定裝置未就緒；停止。' }
    $lifeOsModel = (Read-LifeOsFresh 'model' @('shell', 'getprop', 'ro.product.model')).Trim()
    $lifeOsAbi = (Read-LifeOsFresh 'abi' @('shell', 'getprop', 'ro.product.cpu.abi')).Trim()
    $lifeOsKernel = (Read-LifeOsFresh 'kernel-architecture' @('shell', 'uname', '-m')).Trim()
    $lifeOsApi = (Read-LifeOsFresh 'api' @('shell', 'getprop', 'ro.build.version.sdk')).Trim()
    $lifeOsUser = (Read-LifeOsFresh 'current-user' @('shell', 'am', 'get-current-user')).Trim()
    if ($lifeOsModel -ne 'ASUS_AI2302' -or $lifeOsAbi -ne 'arm64-v8a' -or $lifeOsKernel -ne 'aarch64' -or $lifeOsUser -ne '0') {
        throw "裝置／ABI／user 與原目標不符；停止。紀錄：$lifeOsDir"
    }
    if ($lifeOsApi -notmatch '^\d+$' -or [int]$lifeOsApi -lt 30) { throw 'API 不符合 fresh 前置；停止。' }
    $lifeOsDump = Read-LifeOsFresh 'package-details' @('shell', 'dumpsys', 'package', $lifeOsPackage)
    if ($lifeOsDump -notmatch ('(?m)^\s*Package \[' + [regex]::Escape($lifeOsPackage) + '\]')) { throw '沒有找到指定 package；停止。' }
    $lifeOsPaths = Read-LifeOsFresh 'installed-apk-path' @('shell', 'pm', 'path', '--user', '0', $lifeOsPackage)
    $lifeOsPaths = @($lifeOsPaths -split '\r?\n' | Where-Object { $_.Trim().Length -gt 0 })
    if ($lifeOsPaths.Count -ne 1) { throw 'APK 路徑不是預期的單一 base APK；停止。' }
    $lifeOsInstalledApk = $lifeOsPaths[0].Trim()
    if ($lifeOsInstalledApk -notmatch '^package:(/data/app/[A-Za-z0-9_./=+~\-]+/base\.apk)$') { throw '安裝路徑形狀不符；停止。' }
    $lifeOsInstalledApk = $Matches[1]
    $lifeOsInstalledHashText = Read-LifeOsFresh 'installed-apk-sha256' @('shell', 'sha256sum', $lifeOsInstalledApk)
    if ($lifeOsInstalledHashText -notmatch '^([A-Fa-f0-9]{64})\s') { throw '未取得手機 APK hash；停止。' }
    $lifeOsInstalledHash = $Matches[1].ToLowerInvariant()
    $lifeOsRoot = (Read-LifeOsFresh 'app-native-directory' @('shell', 'run-as', $lifeOsPackage, 'pwd')).Trim()
    $null = Read-LifeOsFresh 'app-directory-inventory' @('shell', 'run-as', $lifeOsPackage, 'ls', '-lan', '.')
    $lifeOsSummary = [ordered]@{
        phase = 'read_only_preflight'; serial = $lifeOsSerial; model = $lifeOsModel
        api = $lifeOsApi; abi = $lifeOsAbi; kernel = $lifeOsKernel; user = $lifeOsUser
        package = $lifeOsPackage; apk_path_on_windows = $lifeOsApk; fixed_apk_sha256 = $lifeOsApkHash
        installed_apk_sha256 = $lifeOsInstalledHash; app_native_directory = $lifeOsRoot
        package_version_lines = @($lifeOsDump -split '\r?\n' | Where-Object { $_ -match '^\s*(userId=|versionCode=|versionName=|dataDir=|User 0:)' })
        app_data_cleared = $false; app_installed_or_updated = $false; app_started_or_stopped = $false
        evidence_directory = $lifeOsDir
    }
    $lifeOsJson = $lifeOsSummary | ConvertTo-Json -Depth 6
    [IO.File]::WriteAllText((Join-Path $lifeOsDir 'PREFLIGHT.json'), $lifeOsJson, $lifeOsUtf8)
    Get-ChildItem -LiteralPath $lifeOsDir -File | Where-Object { $_.Name -ne 'SHA256SUMS.txt' } | ForEach-Object {
        (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant() + '  ' + $_.Name
    } | Set-Content -LiteralPath (Join-Path $lifeOsDir 'SHA256SUMS.txt') -Encoding UTF8
    $lifeOsJson
}
