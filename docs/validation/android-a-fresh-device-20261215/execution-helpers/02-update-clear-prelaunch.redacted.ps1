& {
    $ErrorActionPreference = 'Stop'
    $lifeOsAdb = (Resolve-Path -LiteralPath '<WINDOWS_PROJECT>\platform-tools\adb.exe').Path
    $lifeOsSerial = '<DEVICE_SERIAL>'
    $lifeOsPackage = 'com.lifeos.review.v15.a'
    $lifeOsPreflightDir = '<WINDOWS_PROJECT>\life-os-fresh-20261215-015206-232'
    $lifeOsOldHash = 'ef1af4cb8f4c62c2e76538944ebac494fdcd3ea3a4032d52d4f117dfc3ef27c2'
    $lifeOsNewHash = '14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca'
    $lifeOsUtf8 = [Text.UTF8Encoding]::new($false)
    $lifeOsPreflightPath = Join-Path $lifeOsPreflightDir 'PREFLIGHT.json'
    $lifeOsPreflight = Get-Content -LiteralPath $lifeOsPreflightPath -Raw | ConvertFrom-Json
    if ($lifeOsPreflight.phase -ne 'read_only_preflight' -or $lifeOsPreflight.serial -ne $lifeOsSerial -or
        $lifeOsPreflight.package -ne $lifeOsPackage -or $lifeOsPreflight.user -ne '0' -or
        $lifeOsPreflight.fixed_apk_sha256 -ne $lifeOsNewHash -or $lifeOsPreflight.installed_apk_sha256 -ne $lifeOsOldHash) {
        throw '前檢紀錄不符；停止，不更新或清除。'
    }
    $lifeOsApk = (Resolve-Path -LiteralPath $lifeOsPreflight.apk_path_on_windows).Path
    if ((Get-Item -LiteralPath $lifeOsApk).Length -ne 34728154 -or
        (Get-FileHash -LiteralPath $lifeOsApk -Algorithm SHA256).Hash.ToLowerInvariant() -ne $lifeOsNewHash) {
        throw '固定 APK 已變動；停止。'
    }
    $lifeOsDir = Join-Path $lifeOsPreflightDir '02-update-clear'
    if (Test-Path -LiteralPath $lifeOsDir) { throw '已有本次操作目錄；保留現況，不重跑更新或清除。' }
    New-Item -ItemType Directory -Path $lifeOsDir | Out-Null
    Write-Host "紀錄目錄：$lifeOsDir"

    function Save-LifeOsJson {
        param([string]$Name, $Value)
        $lifeOsBytes = $lifeOsUtf8.GetBytes(($Value | ConvertTo-Json -Depth 8))
        $lifeOsStream = [IO.File]::Open((Join-Path $lifeOsDir $Name), [IO.FileMode]::CreateNew)
        try { $lifeOsStream.Write($lifeOsBytes, 0, $lifeOsBytes.Length); $lifeOsStream.Flush($true) }
        finally { $lifeOsStream.Dispose() }
    }

    function Invoke-LifeOsStep {
        param([string]$Name, [string[]]$Command, [int]$TimeoutMs = 30000, [int[]]$AllowedExit = @(0))
        $lifeOsArgs = @('-s', $lifeOsSerial) + $Command
        foreach ($lifeOsArg in $lifeOsArgs) {
            if ($lifeOsArg -notmatch '^[A-Za-z0-9._:/=,+~%\\ \-]+$' -or $lifeOsArg.EndsWith('\')) {
                throw 'ADB 參數形狀不符；停止。'
            }
        }
        Save-LifeOsJson ($Name + '.command.json') ([ordered]@{
            executable = $lifeOsAdb; args = $lifeOsArgs; requested_utc = [DateTimeOffset]::UtcNow.ToString('o')
        })
        $lifeOsOutPath = Join-Path $lifeOsDir ($Name + '.stdout')
        $lifeOsErrPath = Join-Path $lifeOsDir ($Name + '.stderr')
        $lifeOsOut = [IO.File]::Open($lifeOsOutPath, [IO.FileMode]::CreateNew)
        $lifeOsErr = [IO.File]::Open($lifeOsErrPath, [IO.FileMode]::CreateNew)
        $lifeOsProc = New-Object System.Diagnostics.Process
        $lifeOsProc.StartInfo.FileName = $lifeOsAdb
        $lifeOsProc.StartInfo.Arguments = ($lifeOsArgs | ForEach-Object { '"' + $_ + '"' }) -join ' '
        $lifeOsProc.StartInfo.UseShellExecute = $false
        $lifeOsProc.StartInfo.CreateNoWindow = $true
        $lifeOsProc.StartInfo.RedirectStandardOutput = $true
        $lifeOsProc.StartInfo.RedirectStandardError = $true
        $lifeOsStarted = $false; $lifeOsExit = $null; $lifeOsTimedOut = $false; $lifeOsFailure = $null
        try {
            $lifeOsStarted = $lifeOsProc.Start()
            $lifeOsOutTask = $lifeOsProc.StandardOutput.BaseStream.CopyToAsync($lifeOsOut)
            $lifeOsErrTask = $lifeOsProc.StandardError.BaseStream.CopyToAsync($lifeOsErr)
            if (-not $lifeOsProc.WaitForExit($TimeoutMs)) {
                $lifeOsTimedOut = $true
                $lifeOsProc.Kill()
                $lifeOsProc.WaitForExit()
            }
            $null = $lifeOsOutTask.GetAwaiter().GetResult()
            $null = $lifeOsErrTask.GetAwaiter().GetResult()
            $lifeOsExit = $lifeOsProc.ExitCode
        }
        catch { $lifeOsFailure = $_.ToString() }
        finally { $lifeOsOut.Dispose(); $lifeOsErr.Dispose(); $lifeOsProc.Dispose() }
        $lifeOsOutput = [IO.File]::ReadAllText($lifeOsOutPath, [Text.Encoding]::UTF8)
        $lifeOsErrorText = [IO.File]::ReadAllText($lifeOsErrPath, [Text.Encoding]::UTF8)
        Save-LifeOsJson ($Name + '.result.json') ([ordered]@{
            started = $lifeOsStarted; exit = $lifeOsExit; timed_out = $lifeOsTimedOut
            wrapper_error = $lifeOsFailure; finished_utc = [DateTimeOffset]::UtcNow.ToString('o')
        })
        Write-Host "[$Name] exit=$lifeOsExit"
        if ($lifeOsFailure -or $lifeOsTimedOut -or $AllowedExit -notcontains $lifeOsExit) {
            Write-Host $lifeOsOutput; Write-Host $lifeOsErrorText
            throw "$Name 未成功或結果不明；保留 $lifeOsDir，不重試、不卸載，也不要開啟 App。"
        }
        return [pscustomobject]@{ stdout = $lifeOsOutput; stderr = $lifeOsErrorText; exit = $lifeOsExit }
    }

    function Read-LifeOsApkHash {
        param([string]$Prefix)
        $lifeOsPathsText = (Invoke-LifeOsStep ($Prefix + '-apk-path') @('shell', 'pm', 'path', '--user', '0', $lifeOsPackage)).stdout
        $lifeOsPaths = @($lifeOsPathsText -split '\r?\n' | Where-Object { $_.Trim().Length -gt 0 })
        if ($lifeOsPaths.Count -ne 1 -or $lifeOsPaths[0].Trim() -notmatch '^package:(/data/app/[A-Za-z0-9_./=+~\-]+/base\.apk)$') {
            throw '安裝的 APK 路徑不是單一預期 base APK；停止。'
        }
        $lifeOsPath = $Matches[1]
        $lifeOsHashText = (Invoke-LifeOsStep ($Prefix + '-apk-hash') @('shell', 'sha256sum', $lifeOsPath)).stdout
        if ($lifeOsHashText -notmatch '^([0-9A-Fa-f]{64})\s') { throw 'APK hash 無法核對；停止。' }
        return $Matches[1].ToLowerInvariant()
    }

    if ((Invoke-LifeOsStep 'device-state' @('get-state')).stdout.Trim() -ne 'device') { throw '指定裝置未就緒；停止。' }
    if ((Invoke-LifeOsStep 'current-user' @('shell', 'am', 'get-current-user')).stdout.Trim() -ne '0') { throw '目前不是 user 0；停止。' }
    if ((Invoke-LifeOsStep 'model' @('shell', 'getprop', 'ro.product.model')).stdout.Trim() -ne 'ASUS_AI2302') { throw '裝置型號漂移；停止。' }
    if ((Invoke-LifeOsStep 'abi' @('shell', 'getprop', 'ro.product.cpu.abi')).stdout.Trim() -ne 'arm64-v8a') { throw 'ABI 漂移；停止。' }
    if ((Invoke-LifeOsStep 'api' @('shell', 'getprop', 'ro.build.version.sdk')).stdout.Trim() -ne '35') { throw 'API 與前檢不符；停止。' }
    $lifeOsUsersText = (Invoke-LifeOsStep 'users' @('shell', 'pm', 'list', 'users')).stdout
    $lifeOsUserMatches = [regex]::Matches($lifeOsUsersText, 'UserInfo\{(\d+):')
    if ($lifeOsUserMatches.Count -eq 0) { throw '無法辨識 user/profile；停止。' }
    foreach ($lifeOsUserMatch in $lifeOsUserMatches) {
        $lifeOsOtherUser = $lifeOsUserMatch.Groups[1].Value
        if ($lifeOsOtherUser -eq '0') { continue }
        $lifeOsOtherPackages = (Invoke-LifeOsStep ('package-user-' + $lifeOsOtherUser) @('shell', 'pm', 'list', 'packages', '--user', $lifeOsOtherUser, $lifeOsPackage)).stdout
        if ($lifeOsOtherPackages -match ('(?m)^package:' + [regex]::Escape($lifeOsPackage) + '\r?$')) {
            throw '另一個 profile 也裝有同 package；更新會共用 APK，先保全停止。'
        }
    }
    $lifeOsCurrentHash = Read-LifeOsApkHash 'before'
    if ($lifeOsCurrentHash -ne $lifeOsOldHash) { throw '手機 APK 與前檢不符；停止。' }
    $lifeOsUidBefore = (Invoke-LifeOsStep 'uid-before' @('shell', 'run-as', $lifeOsPackage, 'id', '-u')).stdout.Trim()
    if ($lifeOsUidBefore -notmatch '^\d+$') { throw '無法核對 App UID；停止。' }
    $lifeOsNativeBefore = (Invoke-LifeOsStep 'native-base-before' @('shell', 'run-as', $lifeOsPackage, 'pwd')).stdout.Trim()
    if ($lifeOsNativeBefore -ne '/data/user/0/com.lifeos.review.v15.a') { throw '原生資料根與前檢不符；停止。' }
    $null = Invoke-LifeOsStep 'inventory-before' @('shell', 'run-as', $lifeOsPackage, 'ls', '-lan', '.')
    $null = Invoke-LifeOsStep 'identity-before' @('shell', 'run-as', $lifeOsPackage, 'stat', '-c', '%d,%i,%u,%g,%a,%h,%s,%F,%n', '.')

    Save-LifeOsJson 'OPERATION_INTENT.json' ([ordered]@{
        serial = $lifeOsSerial; package = $lifeOsPackage; user = 0; old_apk_sha256 = $lifeOsOldHash
        target_apk_sha256 = $lifeOsNewHash; target_version = '0.3.9'; target_version_code = 10
        preflight_file_sha256 = (Get-FileHash -LiteralPath $lifeOsPreflightPath -Algorithm SHA256).Hash.ToLowerInvariant()
        scope = 'Same-signer update followed by one pm clear for this package/user only; stop before first launch. No uninstall or fallback.'
        founder_authorization_summary = '捨棄 Zenfone 10 上 Life OS 全部本機資料；先核對 package 與固定 APK，再清除該 App 資料。不得影響其他 App 或恢復原廠設定。'
        recorded_utc = [DateTimeOffset]::UtcNow.ToString('o')
    })
    $lifeOsInstall = Invoke-LifeOsStep 'install-fixed-apk' @('install', '-r', '--user', '0', '--no-streaming', $lifeOsApk) -TimeoutMs 120000
    if ($lifeOsInstall.stdout -notmatch '(?m)^Success\s*$') { throw '更新未得到明確 Success；停止，不清資料。' }
    if ((Read-LifeOsApkHash 'updated') -ne $lifeOsNewHash) { throw '手機上新 APK hash 不符；停止，不清資料。' }
    $lifeOsUpdatedDump = (Invoke-LifeOsStep 'updated-package-details' @('shell', 'dumpsys', 'package', $lifeOsPackage)).stdout
    if ($lifeOsUpdatedDump -notmatch '(?m)^\s*versionCode=10(?:\s|$)' -or $lifeOsUpdatedDump -notmatch '(?m)^\s*versionName=0\.3\.9\s*$') {
        throw '更新後版本不符；停止，不清資料。'
    }
    if ((Invoke-LifeOsStep 'uid-after-update' @('shell', 'run-as', $lifeOsPackage, 'id', '-u')).stdout.Trim() -ne $lifeOsUidBefore) {
        throw '更新後 App UID 改變；停止，不清資料。'
    }

    Save-LifeOsJson 'CLEAR_INTENT.json' ([ordered]@{
        serial = $lifeOsSerial; package = $lifeOsPackage; user = 0; verified_apk_sha256 = $lifeOsNewHash
        requested_utc = [DateTimeOffset]::UtcNow.ToString('o'); authorized_scope = 'Only this app user 0 data; once; no global reset'
    })
    $lifeOsClear = Invoke-LifeOsStep 'clear-app-user0-once' @('shell', 'pm', 'clear', '--user', '0', $lifeOsPackage)
    if ($lifeOsClear.stdout.Trim() -ne 'Success') { throw '清除結果不明；保留紀錄，不重試或開啟 App。' }
    if ((Read-LifeOsApkHash 'after-clear') -ne $lifeOsNewHash) { throw '清除後 APK 來源漂移；停止，不啟動。' }
    $lifeOsPid = Invoke-LifeOsStep 'process-after-clear' @('shell', 'pidof', $lifeOsPackage) -AllowedExit @(0, 1)
    if ($lifeOsPid.exit -ne 1 -or $lifeOsPid.stdout.Trim().Length -ne 0 -or $lifeOsPid.stderr.Trim().Length -ne 0) { throw '清除後仍有 App 程序或狀態不明；停止。' }
    $lifeOsUidAfter = (Invoke-LifeOsStep 'uid-after-clear' @('shell', 'run-as', $lifeOsPackage, 'id', '-u')).stdout.Trim()
    $lifeOsNativeAfter = (Invoke-LifeOsStep 'native-base-after-clear' @('shell', 'run-as', $lifeOsPackage, 'pwd')).stdout.Trim()
    if ($lifeOsUidAfter -ne $lifeOsUidBefore -or $lifeOsNativeAfter -ne $lifeOsNativeBefore) { throw '清除後 OS 身分不符；停止。' }
    $null = Invoke-LifeOsStep 'identity-after-clear' @('shell', 'run-as', $lifeOsPackage, 'stat', '-c', '%d,%i,%u,%g,%a,%h,%s,%F,%n', '.')
    $null = Invoke-LifeOsStep 'inventory-after-clear' @('shell', 'run-as', $lifeOsPackage, 'ls', '-lan', '.')
    $lifeOsNamesText = (Invoke-LifeOsStep 'names-after-clear' @('shell', 'run-as', $lifeOsPackage, 'ls', '-A', '.')).stdout
    $lifeOsNames = @($lifeOsNamesText -split '\r?\n' | Where-Object { $_.Length -gt 0 })
    $lifeOsUnknown = @($lifeOsNames | Where-Object { @('cache', 'code_cache', 'lib') -notcontains $_ })
    Save-LifeOsJson 'PRELAUNCH_CONTENTS.json' ([ordered]@{ entries = $lifeOsNames; unknown_entries = $lifeOsUnknown; uid = $lifeOsUidAfter; native_base = $lifeOsNativeAfter })
    if ($lifeOsUnknown.Count -gt 0) { throw '清除後出現預期外內容；保留原樣，不刪除或開啟 App，貼回紀錄。' }
    $lifeOsAfterDump = (Invoke-LifeOsStep 'after-clear-package-details' @('shell', 'dumpsys', 'package', $lifeOsPackage)).stdout
    Save-LifeOsJson 'SUMMARY.json' ([ordered]@{
        phase = 'updated_cleared_before_first_launch'; serial = $lifeOsSerial; package = $lifeOsPackage; user = 0
        installed_apk_sha256 = $lifeOsNewHash; version = '0.3.9'; version_code = 10; uid = $lifeOsUidAfter; uid_preserved = $true
        install_exit = $lifeOsInstall.exit; clear_exit = $lifeOsClear.exit; clear_result = $lifeOsClear.stdout.Trim()
        app_process_absent = $true; native_base = $lifeOsNativeAfter; native_base_entries = $lifeOsNames
        old_A_root_or_operation_material_present = $false; prelaunch_unknown_entries = $lifeOsUnknown
        first_launch_performed = $false; uninstall_performed = $false; force_stop_command_performed = $false
        package_state_lines = @($lifeOsAfterDump -split '\r?\n' | Where-Object { $_ -match '^\s*(versionCode=|versionName=|User 0:)' })
        limit = 'Only prelaunch absence of old A material observed; actual fresh initialization and business-table emptiness still pending.'
        evidence_directory = $lifeOsDir
    })
    Get-ChildItem -LiteralPath $lifeOsDir -File | Where-Object { $_.Name -ne 'SHA256SUMS.txt' } | ForEach-Object {
        (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant() + '  ' + $_.Name
    } | Set-Content -LiteralPath (Join-Path $lifeOsDir 'SHA256SUMS.txt') -Encoding UTF8
    Get-Content -LiteralPath (Join-Path $lifeOsDir 'SUMMARY.json') -Raw
    Write-Host '已停在首次啟動前；請保持 App 關閉，貼回 SUMMARY 或原錯誤。'
}
