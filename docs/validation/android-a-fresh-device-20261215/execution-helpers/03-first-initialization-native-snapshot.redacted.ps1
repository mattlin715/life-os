& {
    $ErrorActionPreference = 'Stop'
    $lifeOsAdb = (Resolve-Path -LiteralPath '<WINDOWS_PROJECT>\platform-tools\adb.exe').Path
    $lifeOsSerial = '<DEVICE_SERIAL>'
    $lifeOsPackage = 'com.lifeos.review.v15.a'
    $lifeOsRoot = '<WINDOWS_PROJECT>\life-os-fresh-20261215-015206-232'
    $lifeOsNewHash = '14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca'
    $lifeOsUtf8 = [Text.UTF8Encoding]::new($false)
    $lifeOsClearedPath = Join-Path $lifeOsRoot '02-update-clear\SUMMARY.json'
    $lifeOsCleared = Get-Content -LiteralPath $lifeOsClearedPath -Raw | ConvertFrom-Json
    if ($lifeOsCleared.phase -ne 'updated_cleared_before_first_launch' -or $lifeOsCleared.serial -ne $lifeOsSerial -or
        $lifeOsCleared.package -ne $lifeOsPackage -or $lifeOsCleared.user -ne 0 -or $lifeOsCleared.uid -ne '10246' -or
        $lifeOsCleared.installed_apk_sha256 -ne $lifeOsNewHash -or $lifeOsCleared.clear_result -ne 'Success' -or
        -not $lifeOsCleared.app_process_absent -or $lifeOsCleared.first_launch_performed -or
        $lifeOsCleared.old_A_root_or_operation_material_present -or @($lifeOsCleared.native_base_entries).Count -ne 0) {
        throw '清除後 checkpoint 與已核對結果不符；停止，不啟動。'
    }
    $lifeOsDir = Join-Path $lifeOsRoot '03-first-initialization'
    $lifeOsZip = $lifeOsRoot + '-through-first-initialization-evidence.zip'
    if ((Test-Path -LiteralPath $lifeOsDir) -or (Test-Path -LiteralPath $lifeOsZip)) {
        throw '已有首次啟動紀錄；保留現況，不重跑啟動或清資料。'
    }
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
        param([string]$Name, [string[]]$Command, [int]$TimeoutMs = 30000, [int[]]$AllowedExit = @(0), [switch]$BinaryOutput)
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
        $lifeOsOutput = if ($BinaryOutput) { $null } else { [IO.File]::ReadAllText($lifeOsOutPath, [Text.Encoding]::UTF8) }
        $lifeOsErrorText = [IO.File]::ReadAllText($lifeOsErrPath, [Text.Encoding]::UTF8)
        Save-LifeOsJson ($Name + '.result.json') ([ordered]@{
            started = $lifeOsStarted; exit = $lifeOsExit; timed_out = $lifeOsTimedOut
            wrapper_error = $lifeOsFailure; finished_utc = [DateTimeOffset]::UtcNow.ToString('o')
        })
        Write-Host "[$Name] exit=$lifeOsExit"
        if ($lifeOsFailure -or $lifeOsTimedOut -or $AllowedExit -notcontains $lifeOsExit) {
            Write-Host $lifeOsOutput; Write-Host $lifeOsErrorText
            throw "$Name 未成功或結果不明；保留 $lifeOsDir，不重試、不清資料，也不要再次啟動 App。"
        }
        return [pscustomobject]@{ stdout = $lifeOsOutput; stderr = $lifeOsErrorText; exit = $lifeOsExit; stdout_file = $lifeOsOutPath }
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


    function Get-LifeOsBirthTicks {
        param([string]$Text, [string]$ExpectedPid)
        if (-not $Text.StartsWith($ExpectedPid + ' (')) { throw '程序 stat 的 PID 不符；停止。' }
        $lifeOsEnd = $Text.LastIndexOf(')')
        if ($lifeOsEnd -lt 0) { throw '程序 stat 形狀不符；停止。' }
        $lifeOsFields = $Text.Substring($lifeOsEnd + 1).Trim() -split '\s+'
        if ($lifeOsFields.Count -lt 20 -or $lifeOsFields[19] -notmatch '^\d+$') { throw '無法辨識程序 birth ticks；停止。' }
        return $lifeOsFields[19]
    }
    function Get-LifeOsHashes {
        param([string]$Text)
        $lifeOsMap = @{}
        foreach ($lifeOsLine in ($Text -split '\r?\n')) {
            if ($lifeOsLine.Length -eq 0) { continue }
            if ($lifeOsLine -notmatch '^([a-fA-F0-9]{64})\s+(.+)$') { throw '原生 hash 輸出形狀不符；停止。' }
            $lifeOsName = $Matches[2]
            if ($lifeOsMap.ContainsKey($lifeOsName)) { throw '重複 hash 路徑；停止。' }
            $lifeOsMap[$lifeOsName] = $Matches[1].ToLowerInvariant()
        }
        if ($lifeOsMap.Count -ne 3) { throw '原生三檔 hashes 不完整；停止。' }
        return $lifeOsMap
    }

    if ((Invoke-LifeOsStep 'device-state' @('get-state')).stdout.Trim() -ne 'device') { throw '裝置未就緒；停止。' }
    if ((Invoke-LifeOsStep 'current-user' @('shell', 'am', 'get-current-user')).stdout.Trim() -ne '0') { throw '不是 user 0；停止。' }
    if ((Invoke-LifeOsStep 'uid-before-launch' @('shell', 'run-as', $lifeOsPackage, 'id', '-u')).stdout.Trim() -ne '10246') { throw 'App UID 漂移；停止。' }
    if ((Read-LifeOsApkHash 'before-launch') -ne $lifeOsNewHash) { throw '手機 APK 已變動；停止。' }
    $lifeOsNoPid = Invoke-LifeOsStep 'process-before-launch' @('shell', 'pidof', $lifeOsPackage) -AllowedExit @(0, 1)
    if ($lifeOsNoPid.exit -ne 1 -or $lifeOsNoPid.stdout.Trim().Length -ne 0 -or $lifeOsNoPid.stderr.Trim().Length -ne 0) {
        throw '首次啟動前已有程序或狀態不明；停止，不重啟。'
    }
    $lifeOsNativeBase = (Invoke-LifeOsStep 'native-base-before-launch' @('shell', 'run-as', $lifeOsPackage, 'pwd')).stdout.Trim()
    if ($lifeOsNativeBase -ne '/data/user/0/com.lifeos.review.v15.a') { throw '原生資料根不符；停止。' }
    $null = Invoke-LifeOsStep 'inventory-before-launch' @('shell', 'run-as', $lifeOsPackage, 'ls', '-lan', '.')
    $lifeOsPreNamesText = (Invoke-LifeOsStep 'names-before-launch' @('shell', 'run-as', $lifeOsPackage, 'ls', '-A', '.')).stdout
    $lifeOsPreNames = @($lifeOsPreNamesText -split '\r?\n' | Where-Object { $_.Length -gt 0 })
    if (@($lifeOsPreNames | Where-Object { @('cache', 'code_cache', 'lib') -notcontains $_ }).Count -gt 0) {
        throw '首次啟動前出現其他內容；保留原樣，不啟動或清除。'
    }
    $null = Invoke-LifeOsStep 'device-time-before-launch' @('shell', 'date', '-u', '+%Y-%m-%dT%H:%M:%SZ')
    Save-LifeOsJson 'FIRST_LAUNCH_INTENT.json' ([ordered]@{
        serial = $lifeOsSerial; package = $lifeOsPackage; user = 0; verified_apk_sha256 = $lifeOsNewHash
        component = 'com.lifeos.review.v15.a/com.lifeos.review.v15.a.MainActivity'
        scope = 'One first native launch after verified app-data clear. No input, save, force-stop, re-launch, clear or recovery in this script.'
        recorded_utc = [DateTimeOffset]::UtcNow.ToString('o')
    })
    $lifeOsLaunch = Invoke-LifeOsStep 'first-launch-once' @('shell', 'am', 'start', '-W', '--user', '0', '-n', 'com.lifeos.review.v15.a/com.lifeos.review.v15.a.MainActivity') -TimeoutMs 90000
    if ($lifeOsLaunch.stdout -notmatch '(?m)^Status:\s*ok\s*$') { throw '首次啟動未取得明確 Status ok；保留紀錄，不重跑。' }
    Write-Host '請看手機：不要輸入或保存任何內容，也不要按其他操作。'
    $lifeOsUiStatus = (Read-Host '畫面穩定且正常顯示今天頁面時輸入 READY；若有錯誤或未完成則輸入 ERROR').Trim().ToUpperInvariant()
    Save-LifeOsJson 'USER_SCREEN_STATUS.json' ([ordered]@{
        reported = $lifeOsUiStatus; kind = 'User observation only; not native P0 or independent S3 proof'
        recorded_utc = [DateTimeOffset]::UtcNow.ToString('o')
    })
    $lifeOsPidResult = Invoke-LifeOsStep 'first-process' @('shell', 'pidof', $lifeOsPackage) -AllowedExit @(0, 1)
    if ($lifeOsPidResult.exit -ne 0 -or $lifeOsPidResult.stdout.Trim() -notmatch '^[1-9]\d*$') {
        $null = Invoke-LifeOsStep 'failed-launch-app-uid-logcat' @('shell', 'logcat', '-d', '--uid=10246', '-t', '400', '-v', 'threadtime')
        $null = Invoke-LifeOsStep 'failed-launch-inventory' @('shell', 'run-as', $lifeOsPackage, 'ls', '-lan', '.')
        throw '未觀察到單一 App 程序；保存 UID 篩選的既有日誌（可能含舊事件），不再次啟動。'
    }
    $lifeOsPid = $lifeOsPidResult.stdout.Trim()
    $lifeOsStatBefore = (Invoke-LifeOsStep 'first-process-stat-before' @('shell', 'run-as', $lifeOsPackage, 'cat', ('/proc/' + $lifeOsPid + '/stat'))).stdout
    $lifeOsBirth = Get-LifeOsBirthTicks $lifeOsStatBefore $lifeOsPid
    $null = Invoke-LifeOsStep 'first-app-pid-logcat' @('shell', 'logcat', '-d', ('--pid=' + $lifeOsPid), '-t', '400', '-v', 'threadtime')
    $null = Invoke-LifeOsStep 'native-base-inventory' @('shell', 'run-as', $lifeOsPackage, 'ls', '-lan', '.')
    $lifeOsBaseNamesText = (Invoke-LifeOsStep 'native-base-names' @('shell', 'run-as', $lifeOsPackage, 'ls', '-A', '.')).stdout
    $lifeOsBaseNames = @($lifeOsBaseNamesText -split '\r?\n' | Where-Object { $_.Length -gt 0 })
    if ($lifeOsBaseNames -contains 'v15-a-init-repair-20261205.jsonl' -or $lifeOsBaseNames -contains 'v15-a-publish-finish-20261206') {
        throw '首次啟動後出現舊操作材料；保全停止，不重跑或清資料。'
    }
    $lifeOsScreen = Invoke-LifeOsStep 'first-screen' @('exec-out', 'screencap', '-p') -BinaryOutput
    [IO.File]::Copy($lifeOsScreen.stdout_file, (Join-Path $lifeOsDir 'first-screen.png'), $false)
    if ($lifeOsUiStatus -ne 'READY') { throw '畫面未確認可用；保留截圖、日誌與現況，不重啟或清資料。' }

    $lifeOsProfileNames = (Invoke-LifeOsStep 'profile-names-before-export' @('shell', 'run-as', $lifeOsPackage, 'ls', '-A', 'v15-a')).stdout
    $lifeOsExpectedFiles = @('.v15-a.lock', 'v15-a-fresh.receipt.json', 'v15-a-synthetic.db')
    $lifeOsActualFiles = @($lifeOsProfileNames -split '\r?\n' | Where-Object { $_.Length -gt 0 } | Sort-Object)
    if (($lifeOsActualFiles -join '|') -cne (($lifeOsExpectedFiles | Sort-Object) -join '|')) {
        throw '原生 profile 不是完整三檔形狀；保留 partial／unknown，不重試或清理。'
    }
    $lifeOsPaths = @('v15-a/.v15-a.lock', 'v15-a/v15-a-synthetic.db', 'v15-a/v15-a-fresh.receipt.json')
    $lifeOsIdentityArgs = @('shell', 'run-as', $lifeOsPackage, 'stat', '-c', '%d,%i,%u,%g,%a,%h,%s,%F,%n', '.', 'v15-a') + $lifeOsPaths
    $lifeOsIdentitiesBefore = (Invoke-LifeOsStep 'identities-before-export' $lifeOsIdentityArgs).stdout
    $lifeOsLockText = (Invoke-LifeOsStep 'lock-identity' @('shell', 'run-as', $lifeOsPackage, 'stat', '-c', '%d,%i,%u,%g,%a,%h,%s,%F', 'v15-a/.v15-a.lock')).stdout.Trim()
    if ($lifeOsLockText -notmatch '^(\d+),(\d+),10246,10246,600,1,0,regular empty file$') {
        throw '鎖檔身分、型態、權限或零長度不符；停止。'
    }
    $lifeOsLockDev = $Matches[1]; $lifeOsLockInode = $Matches[2]
    $lifeOsFdListing = (Invoke-LifeOsStep 'first-process-fds' @('shell', 'run-as', $lifeOsPackage, 'ls', '-lan', ('/proc/' + $lifeOsPid + '/fd'))).stdout
    $lifeOsLockFds = @()
    foreach ($lifeOsLine in ($lifeOsFdListing -split '\r?\n')) {
        if ($lifeOsLine -match '\s(\d+)\s+->\s+(?:/data/user/0|/data/data)/com\.lifeos\.review\.v15\.a/v15-a/\.v15-a\.lock$') {
            $lifeOsLockFds += $Matches[1]
        }
    }
    if ($lifeOsLockFds.Count -eq 0) { throw '未觀察到目標程序的原鎖 FD；停止。' }
    $lifeOsLockProofs = @()
    foreach ($lifeOsFd in $lifeOsLockFds) {
        $lifeOsFdInfo = (Invoke-LifeOsStep ('lock-fdinfo-' + $lifeOsFd) @('shell', 'run-as', $lifeOsPackage, 'cat', ('/proc/' + $lifeOsPid + '/fdinfo/' + $lifeOsFd))).stdout
        $lifeOsPattern = '(?m)^lock:\s+\d+:\s+FLOCK\s+ADVISORY\s+WRITE\s+' + $lifeOsPid + '\s+[0-9a-fA-F]+:[0-9a-fA-F]+:' + $lifeOsLockInode + '\s+0\s+EOF\s*$'
        if ($lifeOsFdInfo -match $lifeOsPattern -and $lifeOsFdInfo -match ('(?m)^ino:\s*' + $lifeOsLockInode + '\s*$')) {
            $lifeOsLockProofs += [pscustomobject]@{ fd = $lifeOsFd; pid = $lifeOsPid; inode = $lifeOsLockInode; observed_os_flock_write = $true }
        }
    }
    if ($lifeOsLockProofs.Count -eq 0) { throw 'FD 與 OS FLOCK／PID／inode 未能配對；停止。' }
    $lifeOsHashArgs = @('shell', 'run-as', $lifeOsPackage, 'sha256sum') + $lifeOsPaths
    $lifeOsHashesBefore = (Invoke-LifeOsStep 'hashes-before-export' $lifeOsHashArgs).stdout
    $lifeOsHashMap = Get-LifeOsHashes $lifeOsHashesBefore
    $lifeOsExports = @(
        @{ label = 'fresh-db'; remote = 'v15-a/v15-a-synthetic.db'; local = 'fresh-before-save.db' },
        @{ label = 'fresh-receipt'; remote = 'v15-a/v15-a-fresh.receipt.json'; local = 'fresh-before-save.receipt.json' },
        @{ label = 'fresh-lock'; remote = 'v15-a/.v15-a.lock'; local = 'fresh-before-save.lock' }
    )
    $lifeOsCopies = @()
    foreach ($lifeOsExport in $lifeOsExports) {
        $lifeOsCopy = Invoke-LifeOsStep $lifeOsExport.label @('exec-out', 'run-as', $lifeOsPackage, 'cat', $lifeOsExport.remote) -BinaryOutput
        $lifeOsLocal = Join-Path $lifeOsDir $lifeOsExport.local
        [IO.File]::Copy($lifeOsCopy.stdout_file, $lifeOsLocal, $false)
        $lifeOsLocalHash = (Get-FileHash -LiteralPath $lifeOsLocal -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($lifeOsLocalHash -ne $lifeOsHashMap[$lifeOsExport.remote]) { throw '原生匯出 bytes hash 不符；保留原件，停止。' }
        $lifeOsCopies += [pscustomobject]@{ remote = $lifeOsExport.remote; local = $lifeOsExport.local; bytes = (Get-Item -LiteralPath $lifeOsLocal).Length; sha256 = $lifeOsLocalHash }
    }
    $lifeOsReceipt = [IO.File]::ReadAllText((Join-Path $lifeOsDir 'fresh-before-save.receipt.json'), [Text.Encoding]::UTF8) | ConvertFrom-Json
    if ($lifeOsReceipt.format -ne 'life-os/android-v15-a/direct-fresh-1' -or
        $lifeOsReceipt.contract_id -ne 'life-os/android-v15-a/schema-1' -or
        $lifeOsReceipt.application_id -ne $lifeOsPackage -or $lifeOsReceipt.schema_version -ne 15001 -or
        $lifeOsReceipt.profile_id -notmatch '^[a-f0-9]{32}$' -or
        $lifeOsReceipt.ddl_digest -ne '053ae375a816df6ffe63df58a8ca69d61f2f0f5b225c6a485f087b499c49dc58' -or
        $lifeOsReceipt.object_manifest_digest -ne 'a8d383bfd708933a0f980a2bc6351feb80228e6d5180cd2680b027965151ae20' -or
        $lifeOsReceipt.empty_data_manifest_digest -ne 'ded7ec71cef1db399afdb7dbc24bb8dd4f434a1c3692d2160eb5a59459af5fda') {
        throw 'fresh receipt 契約欄位不符；保留原件，停止。'
    }
    $lifeOsHashesAfter = (Invoke-LifeOsStep 'hashes-after-export' $lifeOsHashArgs).stdout
    $lifeOsIdentitiesAfter = (Invoke-LifeOsStep 'identities-after-export' $lifeOsIdentityArgs).stdout
    $lifeOsNamesAfter = (Invoke-LifeOsStep 'profile-names-after-export' @('shell', 'run-as', $lifeOsPackage, 'ls', '-A', 'v15-a')).stdout
    if ($lifeOsHashesBefore -cne $lifeOsHashesAfter -or $lifeOsIdentitiesBefore -cne $lifeOsIdentitiesAfter -or $lifeOsProfileNames -cne $lifeOsNamesAfter) {
        throw '擷取期間檔案／身分變動；保留證據，不重試或保存內容。'
    }
    $lifeOsPidAfter = (Invoke-LifeOsStep 'first-process-after-export' @('shell', 'pidof', $lifeOsPackage)).stdout.Trim()
    if ($lifeOsPidAfter -ne $lifeOsPid) { throw '擷取期間程序改變；停止。' }
    $lifeOsStatAfter = (Invoke-LifeOsStep 'first-process-stat-after' @('shell', 'run-as', $lifeOsPackage, 'cat', ('/proc/' + $lifeOsPid + '/stat'))).stdout
    if ((Get-LifeOsBirthTicks $lifeOsStatAfter $lifeOsPid) -ne $lifeOsBirth) { throw '程序 birth ticks 改變；停止。' }
    $null = Invoke-LifeOsStep 'device-time-after-initialization' @('shell', 'date', '-u', '+%Y-%m-%dT%H:%M:%SZ')
    Save-LifeOsJson 'SUMMARY.json' ([ordered]@{
        phase = 'first_initialization_native_snapshot_before_user_save'; serial = $lifeOsSerial; package = $lifeOsPackage; user = 0
        installed_apk_sha256 = $lifeOsNewHash; launch_exit = $lifeOsLaunch.exit; ui_status = $lifeOsUiStatus
        pid = $lifeOsPid; process_birth_ticks = $lifeOsBirth; uid = '10246'
        native_base = $lifeOsNativeBase; native_base_entries = $lifeOsBaseNames; profile_files = $lifeOsActualFiles; native_device_id = $lifeOsLockDev; native_lock_inode = $lifeOsLockInode
        os_lock_proofs = $lifeOsLockProofs; exported_files = $lifeOsCopies
        profile_id = $lifeOsReceipt.profile_id; initialized_at = $lifeOsReceipt.initialized_at; receipt_contract_fields_match = $true
        capture_hashes_and_identities_unchanged = $true; process_identity_unchanged_during_capture = $true
        saved_user_content = $false; cold_restart_performed = $false
        independent_business_zero_check = 'pending read-only analysis of exported device DB'
        independent_on_device_S3_event = 'not emitted; native admit source path and independent DB checks must be reported separately'
        evidence_directory = $lifeOsDir
    })
    $lifeOsArchiveDirs = @($lifeOsRoot)
    $lifeOsPriorDirs = @('<WINDOWS_PROJECT>\life-os-fresh-20261215-014404-149', '<WINDOWS_PROJECT>\life-os-fresh-20261215-014841-402')
    $lifeOsMissingPriorDirs = @()
    foreach ($lifeOsPriorDir in $lifeOsPriorDirs) {
        if (Test-Path -LiteralPath $lifeOsPriorDir) { $lifeOsArchiveDirs += $lifeOsPriorDir }
        else { $lifeOsMissingPriorDirs += $lifeOsPriorDir }
    }
    Save-LifeOsJson 'ARCHIVE_CUSTODY.json' ([ordered]@{ included_directories = $lifeOsArchiveDirs; missing_prior_attempt_directories = $lifeOsMissingPriorDirs })
    Get-ChildItem -LiteralPath $lifeOsDir -File | Where-Object { $_.Name -ne 'SHA256SUMS.txt' } | ForEach-Object {
        (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant() + '  ' + $_.Name
    } | Set-Content -LiteralPath (Join-Path $lifeOsDir 'SHA256SUMS.txt') -Encoding UTF8
    Compress-Archive -LiteralPath $lifeOsArchiveDirs -DestinationPath $lifeOsZip -CompressionLevel Optimal
    $lifeOsZipHash = (Get-FileHash -LiteralPath $lifeOsZip -Algorithm SHA256).Hash.ToLowerInvariant()
    [IO.File]::WriteAllText(($lifeOsZip + '.sha256'), ($lifeOsZipHash + '  ' + [IO.Path]::GetFileName($lifeOsZip)), $lifeOsUtf8)
    Get-Content -LiteralPath (Join-Path $lifeOsDir 'SUMMARY.json') -Raw
    Write-Host "請上傳診斷 ZIP：$lifeOsZip"
    Write-Host "ZIP SHA-256：$lifeOsZipHash"
    Write-Host '先不要輸入或保存任何內容，不要關閉／重啟 App；等待匯出 DB 的唯讀核對。'
}
