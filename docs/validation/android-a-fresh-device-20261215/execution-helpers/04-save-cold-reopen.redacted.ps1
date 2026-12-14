& {
    $ErrorActionPreference = 'Stop'
    $lifeOsAdb = (Resolve-Path -LiteralPath '<WINDOWS_PROJECT>\platform-tools\adb.exe').Path
    $lifeOsSerial = '<DEVICE_SERIAL>'
    $lifeOsPackage = 'com.lifeos.review.v15.a'
    $lifeOsRoot = '<WINDOWS_PROJECT>\life-os-fresh-20261215-015206-232'
    $lifeOsPrior = Join-Path $lifeOsRoot '03b-readonly-native-snapshot'
    $lifeOsNewHash = '14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca'
    $lifeOsReceiptHash = '1b9aaba2b45934a1145f9782fd1cb6673a306bfbc49401b71f3abef620fa84c1'
    $lifeOsEmptyDbHash = 'eae6052645e29f1d2982a30f174acd212aadf574b961ccf5e51c1e6869c3e4bc'
    $lifeOsUtf8 = [Text.UTF8Encoding]::new($false)
    $lifeOsDir = Join-Path $lifeOsRoot '04-save-cold-reopen'
    $lifeOsZip = $lifeOsRoot + '-save-cold-reopen-evidence.zip'
    if ((Test-Path -LiteralPath $lifeOsDir) -or (Test-Path -LiteralPath $lifeOsZip)) {
        throw 'Existing phase-04 evidence found. STOP; do not rerun.'
    }
    $lifeOsPriorSummaryPath = Join-Path $lifeOsPrior 'SUMMARY.json'
    $lifeOsPriorSummary = Get-Content -LiteralPath $lifeOsPriorSummaryPath -Raw | ConvertFrom-Json
    if ($lifeOsPriorSummary.pid -ne '21463' -or $lifeOsPriorSummary.process_birth_ticks -ne '18738793' -or
        $lifeOsPriorSummary.native_lock_inode -ne '872191' -or
        $lifeOsPriorSummary.profile_id -ne 'a74e1dc527b10e0d8f039a8c12c3e68e' -or
        $lifeOsPriorSummary.installed_apk_sha256 -ne $lifeOsNewHash -or
        -not $lifeOsPriorSummary.capture_hashes_and_identities_unchanged) { throw 'Prior evidence mismatch. STOP.' }
    New-Item -ItemType Directory -Path $lifeOsDir | Out-Null
    Write-Host "Evidence directory: $lifeOsDir"
    $lifeOsStopAttempted = $false
    $lifeOsLaunchAttempted = $false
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



    function Assert-LifeOsEnvironment {
        param([string]$Prefix)
        if ((Invoke-LifeOsStep ($Prefix + '-device') @('get-state')).stdout.Trim() -ne 'device') { throw 'Device not authorized/ready.' }
        if ((Invoke-LifeOsStep ($Prefix + '-user') @('shell', 'am', 'get-current-user')).stdout.Trim() -ne '0') { throw 'Wrong Android user.' }
        if ((Invoke-LifeOsStep ($Prefix + '-uid') @('shell', 'run-as', $lifeOsPackage, 'id', '-u')).stdout.Trim() -ne '10246') { throw 'UID changed.' }
        if ((Invoke-LifeOsStep ($Prefix + '-root') @('shell', 'run-as', $lifeOsPackage, 'pwd')).stdout.Trim() -ne '/data/user/0/com.lifeos.review.v15.a') { throw 'Native root changed.' }
        if ((Read-LifeOsApkHash $Prefix) -ne $lifeOsNewHash) { throw 'APK bytes changed.' }
        $baseText = (Invoke-LifeOsStep ($Prefix + '-base-names') @('shell', 'run-as', $lifeOsPackage, 'ls', '-A', '.')).stdout
        $allowed = @('app_textures', 'app_webview', 'cache', 'code_cache', 'files', 'no_backup', 'shared_prefs', 'v15-a')
        foreach ($entry in ($baseText -split '\r?\n')) {
            if ($entry.Length -gt 0 -and $allowed -cnotcontains $entry) { throw 'Unknown native-root entry. Preserve and STOP.' }
        }
    }
    function Read-LifeOsOwner {
        param([string]$Prefix, [string]$ExpectedPid, [string]$ExpectedBirth)
        $appPid = (Invoke-LifeOsStep ($Prefix + '-pid') @('shell', 'pidof', $lifeOsPackage)).stdout.Trim()
        if ($appPid -notmatch '^[1-9]\d*$') { throw 'Missing or multiple app processes.' }
        $statText = (Invoke-LifeOsStep ($Prefix + '-stat') @('shell', 'run-as', $lifeOsPackage, 'cat', ('/proc/' + $appPid + '/stat'))).stdout
        $birth = Get-LifeOsBirthTicks $statText $appPid
        if ($ExpectedPid -and ($appPid -ne $ExpectedPid -or $birth -ne $ExpectedBirth)) { throw 'Process identity changed unexpectedly.' }
        $fds = (Invoke-LifeOsStep ($Prefix + '-fds') @('shell', 'run-as', $lifeOsPackage, 'ls', '-lan', ('/proc/' + $appPid + '/fd'))).stdout
        $proofs = @()
        foreach ($line in ($fds -split '\r?\n')) {
            if ($line -match '\s(\d+)\s+->\s+(?:/data/user/0|/data/data)/com\.lifeos\.review\.v15\.a/v15-a/\.v15-a\.lock$') {
                $fd = $Matches[1]
                $info = (Invoke-LifeOsStep ($Prefix + '-fdinfo-' + $fd) @('shell', 'run-as', $lifeOsPackage, 'cat', ('/proc/' + $appPid + '/fdinfo/' + $fd))).stdout
                $pattern = '(?m)^lock:\s+\d+:\s+FLOCK\s+ADVISORY\s+WRITE\s+' + $appPid + '\s+0*fe:0*3a:872191\s+0\s+EOF\s*$'
                if ($info -match $pattern -and $info -match '(?m)^ino:\s*872191\s*$') { $proofs += $fd }
            }
        }
        if ($proofs.Count -eq 0) { throw 'No matching kernel FLOCK on original lock inode.' }
        return [pscustomobject]@{ pid = $appPid; birth_ticks = $birth; lock_fds = $proofs; lock_inode = '872191'; lock_device = '65082' }
    }
    function Assert-LifeOsAbsent {
        param([string]$Prefix)
        $r = Invoke-LifeOsStep ($Prefix + '-pid-absent') @('shell', 'pidof', $lifeOsPackage) -AllowedExit @(0,1)
        if ($r.exit -ne 1 -or $r.stdout.Trim().Length -ne 0 -or $r.stderr.Trim().Length -ne 0) { throw 'App process not proven absent. STOP.' }
    }
    function Read-LifeOsSnapshot {
        param([string]$Prefix)
        $paths = @('v15-a/.v15-a.lock', 'v15-a/v15-a-synthetic.db', 'v15-a/v15-a-fresh.receipt.json')
        $names = (Invoke-LifeOsStep ($Prefix + '-names-before') @('shell', 'run-as', $lifeOsPackage, 'ls', '-A', 'v15-a')).stdout
        $actual = @($names -split '\r?\n' | Where-Object { $_.Length -gt 0 } | Sort-Object)
        if (($actual -join '|') -cne '.v15-a.lock|v15-a-fresh.receipt.json|v15-a-synthetic.db') { throw 'Unknown/partial/sidecar profile content. STOP.' }
        $identityArgs = @('shell', 'run-as', $lifeOsPackage, 'stat', '-c', '%d,%i,%u,%g,%a,%h,%s,%F,%n', '.', 'v15-a') + $paths
        $ids = (Invoke-LifeOsStep ($Prefix + '-identities-before') $identityArgs).stdout
        $lines = @($ids -split '\r?\n' | Where-Object { $_.Length -gt 0 })
        $patterns = @(
            '^65082,767033,10246,10246,700,\d+,\d+,directory,\.$',
            '^65082,896869,10246,10246,700,2,\d+,directory,v15-a$',
            '^65082,872191,10246,10246,600,1,0,regular empty file,v15-a/\.v15-a\.lock$',
            '^65082,897004,10246,10246,600,1,[1-9]\d*,regular file,v15-a/v15-a-synthetic\.db$',
            '^65082,509347,10246,10246,600,1,522,regular file,v15-a/v15-a-fresh\.receipt\.json$'
        )
        if ($lines.Count -ne 5) { throw 'Incomplete native identities.' }
        for ($n = 0; $n -lt 5; $n++) { if ($lines[$n] -cnotmatch $patterns[$n]) { throw 'Native file/directory identity drift. STOP.' } }
        $hashArgs = @('shell', 'run-as', $lifeOsPackage, 'sha256sum') + $paths
        $hashText = (Invoke-LifeOsStep ($Prefix + '-hashes-before') $hashArgs).stdout
        $map = Get-LifeOsHashes $hashText
        if ($map[$paths[0]] -ne 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855' -or
            $map[$paths[2]] -ne $lifeOsReceiptHash) { throw 'Lock bytes or original fresh receipt changed.' }
        $suffixes = @('lock', 'db', 'receipt.json')
        $copies = @()
        for ($n = 0; $n -lt 3; $n++) {
            $r = Invoke-LifeOsStep ($Prefix + '-export-' + $suffixes[$n].Replace('.', '-')) @('exec-out', 'run-as', $lifeOsPackage, 'cat', $paths[$n]) -BinaryOutput
            $local = Join-Path $lifeOsDir ($Prefix + '.' + $suffixes[$n])
            [IO.File]::Copy($r.stdout_file, $local, $false)
            $hash = (Get-FileHash -LiteralPath $local -Algorithm SHA256).Hash.ToLowerInvariant()
            if ($hash -ne $map[$paths[$n]]) { throw 'Export hash mismatch. STOP.' }
            $copies += [pscustomobject]@{ remote = $paths[$n]; local = [IO.Path]::GetFileName($local); bytes = (Get-Item -LiteralPath $local).Length; sha256 = $hash }
        }
        $afterHashes = (Invoke-LifeOsStep ($Prefix + '-hashes-after') $hashArgs).stdout
        $afterIds = (Invoke-LifeOsStep ($Prefix + '-identities-after') $identityArgs).stdout
        $afterNames = (Invoke-LifeOsStep ($Prefix + '-names-after') @('shell', 'run-as', $lifeOsPackage, 'ls', '-A', 'v15-a')).stdout
        if ($hashText -cne $afterHashes -or $ids -cne $afterIds -or $names -cne $afterNames) { throw 'Files changed during export. Preserve; do not retry.' }
        return [pscustomobject]@{ hashes = $map; identities = $ids; names = $names; exported_files = $copies }
    }
    function Assert-LifeOsSameSnapshot {
        param($Before, $After)
        if ($Before.identities -cne $After.identities -or $Before.names -cne $After.names) { throw 'Native identities/profile changed across stop/reopen.' }
        foreach ($key in $Before.hashes.Keys) {
            if ($Before.hashes[$key] -ne $After.hashes[$key]) { throw 'Data bytes changed across stop/reopen. Preserve; do not retry.' }
        }
    }
    try {
        Save-LifeOsJson 'CONTEXT.json' ([ordered]@{
            candidate_sha = '3b4e90edce9ed9af635f5d65feb7f803a4c4fef2'
            apk_sha256 = $lifeOsNewHash; package = $lifeOsPackage; serial = $lifeOsSerial; user = 0
            prior_zip_sha256 = 'e67f9090948e32e091bf1198a91e020aa83831da0db2e51fa73dab0642d32ee6'
            prior_summary_sha256 = (Get-FileHash -LiteralPath $lifeOsPriorSummaryPath -Algorithm SHA256).Hash.ToLowerInvariant()
            user_confirmation = 'User confirmed both requested synthetic saves succeeded in chat. No business operation is replayed by this script.'
            scope = 'Read-only captures, one package-only force-stop and one explicit activity start. No clear/install/uninstall/recovery or mutation replay.'
            ui_limit = 'Previous ADB screenshots were all black. UI readback must be separately confirmed by the user; no UI PASS recorded here.'
            original_pid = '21463'; original_birth_ticks = '18738793'; original_lock_inode = '872191'
        })
        Assert-LifeOsEnvironment 'before'
        $beforeOwner = Read-LifeOsOwner 'before-owner' '21463' '18738793'
        $before = Read-LifeOsSnapshot 'before-stop'
        if ($before.hashes['v15-a/v15-a-synthetic.db'] -eq $lifeOsEmptyDbHash) { throw 'DB still equals pre-save empty DB. STOP before force-stop.' }
        $null = Read-LifeOsOwner 'before-owner-confirm' $beforeOwner.pid $beforeOwner.birth_ticks
        $null = Invoke-LifeOsStep 'before-app-logcat' @('shell', 'logcat', '-d', ('--pid=' + $beforeOwner.pid), '-t', '400', '-v', 'threadtime')
        Save-LifeOsJson 'BEFORE_STOP.json' ([ordered]@{ owner = $beforeOwner; snapshot = $before; business_content_check = 'Pending independent read-only analysis of exported DB'; ui_saves = 'User reported both succeeded' })
        # Command intent is persisted before invocation. Never retry either mutation.
        $lifeOsStopAttempted = $true
        $null = Invoke-LifeOsStep 'force-stop-once' @('shell', 'am', 'force-stop', '--user', '0', $lifeOsPackage)
        Assert-LifeOsAbsent 'after-stop'
        $frozen = Read-LifeOsSnapshot 'stopped'
        Assert-LifeOsSameSnapshot $before $frozen
        Assert-LifeOsEnvironment 'stopped'
        Assert-LifeOsAbsent 'before-reopen'
        Save-LifeOsJson 'STOPPED.json' ([ordered]@{ process_absent = $true; snapshot_matches_before_stop = $true; snapshot = $frozen; force_stop_exit = 0 })
        $lifeOsLaunchAttempted = $true
        $launch = Invoke-LifeOsStep 'cold-start-once' @('shell', 'am', 'start', '-W', '--user', '0', '-n', 'com.lifeos.review.v15.a/com.lifeos.review.v15.a.MainActivity')
        if ($launch.stdout -notmatch '(?m)^Status:\s*ok\s*$' -or ($launch.stdout + $launch.stderr) -match '(?i)Error:|Warning:|Exception') { throw 'Activity start result unclear. Do not relaunch.' }
        Start-Sleep -Seconds 3
        Assert-LifeOsEnvironment 'after'
        $afterOwner = Read-LifeOsOwner 'after-owner' '' ''
        if ($afterOwner.birth_ticks -eq $beforeOwner.birth_ticks) { throw 'Not a proven new process birth. STOP.' }
        $after = Read-LifeOsSnapshot 'after-reopen'
        Assert-LifeOsSameSnapshot $before $after
        $null = Read-LifeOsOwner 'after-owner-confirm' $afterOwner.pid $afterOwner.birth_ticks
        $null = Invoke-LifeOsStep 'after-app-logcat' @('shell', 'logcat', '-d', ('--pid=' + $afterOwner.pid), '-t', '400', '-v', 'threadtime')
        Save-LifeOsJson 'SUMMARY.json' ([ordered]@{
            phase = 'synthetic_saves_and_one_controlled_cold_reopen_native_capture'
            candidate_sha = '3b4e90edce9ed9af635f5d65feb7f803a4c4fef2'; apk_sha256 = $lifeOsNewHash
            package = $lifeOsPackage; user = 0; uid = '10246'; profile_id = 'a74e1dc527b10e0d8f039a8c12c3e68e'
            before_owner = $beforeOwner; after_owner = $afterOwner
            force_stop_exit = 0; start_exit = $launch.exit; stopped_process_absent = $true
            original_lock_inode_retained = $true; new_process_flock_on_original_lock = $true
            native_hashes_and_identities_equal_before_stopped_after = $true
            before_export = $before.exported_files; stopped_export = $frozen.exported_files; after_export = $after.exported_files
            user_saves_reported_success = $true; business_content_independent_check = 'pending exported DB analysis'
            post_reopen_ui_readback = 'pending user observation; not inferred from hashes or am start'
            force_stop_attempts = 1; explicit_activity_start_attempts = 1; clear_install_uninstall_replay = $false
            platform_scope = 'Zenfone 10 ARM64 API35 user0. Not Windows canonical, full P0 negative matrix or power-loss durability.'
            evidence_directory = $lifeOsDir
        })
        Get-Content -LiteralPath (Join-Path $lifeOsDir 'SUMMARY.json') -Raw | Write-Host
    }
    catch {
        Save-LifeOsJson 'STOP.json' ([ordered]@{
            status = 'stopped_not_passed'; error = $_.ToString()
            force_stop_attempted = $lifeOsStopAttempted; cold_start_attempted = $lifeOsLaunchAttempted
            instruction = 'Preserve current state. Do not rerun, relaunch, clear, reinstall or save more content.'
            recorded_utc = [DateTimeOffset]::UtcNow.ToString('o')
        })
        Write-Host ($_.ToString())
    }
    finally {
        $sumPath = Join-Path $lifeOsDir 'SHA256SUMS.txt'
        $sumLines = @(Get-ChildItem -LiteralPath $lifeOsDir -File | Sort-Object Name | ForEach-Object {
            (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant() + '  ' + $_.Name
        })
        [IO.File]::WriteAllText($sumPath, ($sumLines -join "`r`n"), $lifeOsUtf8)
        Compress-Archive -LiteralPath $lifeOsDir -DestinationPath $lifeOsZip -CompressionLevel Optimal
        $zipHash = (Get-FileHash -LiteralPath $lifeOsZip -Algorithm SHA256).Hash.ToLowerInvariant()
        [IO.File]::WriteAllText(($lifeOsZip + '.sha256'), ($zipHash + '  ' + [IO.Path]::GetFileName($lifeOsZip)), $lifeOsUtf8)
        Write-Host "Upload evidence ZIP: $lifeOsZip"
        Write-Host "ZIP SHA-256: $zipHash"
        Write-Host 'Do not rerun. Keep app state. Send SUMMARY.json or STOP.json and the ZIP.'
    }
}
