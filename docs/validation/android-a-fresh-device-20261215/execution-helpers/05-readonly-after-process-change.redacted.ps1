& {
    $ErrorActionPreference = 'Stop'
    $lifeOsAdb = (Resolve-Path -LiteralPath '<WINDOWS_PROJECT>\platform-tools\adb.exe').Path
    $lifeOsSerial = '<DEVICE_SERIAL>'
    $lifeOsPackage = 'com.lifeos.review.v15.a'
    $lifeOsRoot = '<WINDOWS_PROJECT>\life-os-fresh-20261215-015206-232'
    $lifeOsNewHash = '14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca'
    $lifeOsReceiptHash = '1b9aaba2b45934a1145f9782fd1cb6673a306bfbc49401b71f3abef620fa84c1'
    $lifeOsEmptyDbHash = 'eae6052645e29f1d2982a30f174acd212aadf574b961ccf5e51c1e6869c3e4bc'
    $lifeOsUtf8 = [Text.UTF8Encoding]::new($false)
    $lifeOsDir = Join-Path $lifeOsRoot '05-readonly-after-process-change'
    $lifeOsZip = $lifeOsRoot + '-readonly-after-process-change-evidence.zip'
    if ((Test-Path -LiteralPath $lifeOsDir) -or (Test-Path -LiteralPath $lifeOsZip)) {
        throw 'Existing phase-05 evidence found. STOP; do not rerun.'
    }
    $lifeOsPhase04 = Join-Path $lifeOsRoot '04-save-cold-reopen'
    $lifeOsStopPath = Join-Path $lifeOsPhase04 'STOP.json'
    $lifeOsPriorStop = Get-Content -LiteralPath $lifeOsStopPath -Raw | ConvertFrom-Json
    if ($lifeOsPriorStop.status -ne 'stopped_not_passed' -or $lifeOsPriorStop.error -ne 'Process identity changed unexpectedly.' -or
        $lifeOsPriorStop.force_stop_attempted -ne $false -or $lifeOsPriorStop.cold_start_attempted -ne $false) {
        throw 'Phase-04 stop record differs. Preserve and STOP.'
    }
    New-Item -ItemType Directory -Path $lifeOsDir | Out-Null
    Write-Host "Read-only evidence directory: $lifeOsDir"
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

    try {
        Save-LifeOsJson 'CONTEXT.json' ([ordered]@{
            candidate_sha = '3b4e90edce9ed9af635f5d65feb7f803a4c4fef2'; apk_sha256 = $lifeOsNewHash
            phase04_zip_sha256 = 'd451ea2f91a589f14bf390e3c745cd9be5af540aaab6bc25184e4d65205ea155'
            phase04_stop_sha256 = (Get-FileHash -LiteralPath $lifeOsStopPath -Algorithm SHA256).Hash.ToLowerInvariant()
            phase04_observed_pid = '32337'; phase04_observed_birth_ticks = '18917112'
            scope = 'Read only: no force-stop, start, install, clear, uninstall, recovery, business replay or UI automation.'
            process_rule = 'Observe current process within fixed package/UID/APK; require same PID and birth throughout capture. A later process is recorded, not claimed to be the first process.'
            ui_readback = 'Pending user confirmation; no screenshot/UI success inferred.'
            evidence_limit = 'Missing paired pre-stop saved DB cannot be recreated. This is a current read-only observation, not a replacement for missing historical raw evidence.'
        })
        Assert-LifeOsEnvironment 'current'
        $owner = Read-LifeOsOwner 'current-owner' '' ''
        $snapshot = Read-LifeOsSnapshot 'current-saved'
        $null = Read-LifeOsOwner 'current-owner-confirm' $owner.pid $owner.birth_ticks
        $null = Invoke-LifeOsStep 'current-app-logcat' @('shell', 'logcat', '-d', ('--pid=' + $owner.pid), '-t', '400', '-v', 'threadtime')
        Save-LifeOsJson 'SUMMARY.json' ([ordered]@{
            phase = 'readonly_saved_data_after_observed_process_change'
            candidate_sha = '3b4e90edce9ed9af635f5d65feb7f803a4c4fef2'; apk_sha256 = $lifeOsNewHash
            package = $lifeOsPackage; user = 0; uid = '10246'; profile_id = 'a74e1dc527b10e0d8f039a8c12c3e68e'
            current_owner = $owner
            same_process_as_phase04 = ($owner.pid -eq '32337' -and $owner.birth_ticks -eq '18917112')
            original_lock_inode_and_file_identities_match = $true
            capture_hashes_and_identities_stable = $true
            db_differs_from_pre_save_empty_db = ($snapshot.hashes['v15-a/v15-a-synthetic.db'] -ne $lifeOsEmptyDbHash)
            fresh_receipt_unchanged = $true; exports = $snapshot.exported_files
            business_contents = 'Pending independent read-only DB analysis; changed hash alone is not proof of expected save contents.'
            prior_manual_restart_method = 'Pending user account; cannot infer cause from PID change.'
            post_reopen_ui_readback = 'Pending user confirmation.'
            paired_pre_stop_saved_snapshot = 'not acquired; not recreated'
            force_stop_commands = 0; start_commands = 0; clear_install_uninstall_replay = $false
            platform_limit = 'Not complete P0 negative matrix, Windows canonical, or power-loss durability.'
            evidence_directory = $lifeOsDir
        })
        Get-Content -LiteralPath (Join-Path $lifeOsDir 'SUMMARY.json') -Raw | Write-Host
    }
    catch {
        Save-LifeOsJson 'STOP.json' ([ordered]@{
            status = 'stopped_not_passed'; error = $_.ToString()
            scope = 'Read-only capture; no device mutation performed.'
            instruction = 'Preserve evidence. Do not rerun, clear, stop or relaunch.'
            recorded_utc = [DateTimeOffset]::UtcNow.ToString('o')
        })
        Write-Host ($_.ToString())
    }
    finally {
        $sumLines = @(Get-ChildItem -LiteralPath $lifeOsDir -File | Sort-Object Name | ForEach-Object {
            (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant() + '  ' + $_.Name
        })
        [IO.File]::WriteAllText((Join-Path $lifeOsDir 'SHA256SUMS.txt'), ($sumLines -join "`r`n"), $lifeOsUtf8)
        Compress-Archive -LiteralPath $lifeOsDir -DestinationPath $lifeOsZip -CompressionLevel Optimal
        $zipHash = (Get-FileHash -LiteralPath $lifeOsZip -Algorithm SHA256).Hash.ToLowerInvariant()
        [IO.File]::WriteAllText(($lifeOsZip + '.sha256'), ($zipHash + '  ' + [IO.Path]::GetFileName($lifeOsZip)), $lifeOsUtf8)
        Write-Host "Upload evidence ZIP: $lifeOsZip"
        Write-Host "ZIP SHA-256: $zipHash"
        Write-Host 'Read-only capture ended. Do not rerun or restart. Send SUMMARY/STOP and ZIP.'
    }
}
