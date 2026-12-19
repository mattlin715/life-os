[CmdletBinding()]
param(
    [string]$AdbPath = 'D:\Lin\Project\platform-tools\adb.exe',
    [string]$ApkDirectory = $PSScriptRoot,
    [string]$EvidenceParent = 'D:\Lin\Project',
    [switch]$NoUnfinishedDraft
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 2
if (-not $NoUnfinishedDraft) { throw 'Save or explicitly abandon any unfinished Life OS draft first. Then run with -NoUnfinishedDraft. No device command was run.' }
$adb = (Resolve-Path -LiteralPath $AdbPath).Path
$utf8 = [Text.UTF8Encoding]::new($false)
$main = 'com.lifeos.review.v15.a'
$proof = 'com.lifeos.review.v15.a.b1b2'
$runner = 'com.lifeos.review.v15.a.b1b2.runner'
$expectedApk = '14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca'
$expectedDb = 'c89f88a5cb5be2564ca86f7a847961fd90340da2d9d942967353da5de8d42f3f'
$expectedReceipt = '1b9aaba2b45934a1145f9782fd1cb6673a306bfbc49401b71f3abef620fa84c1'
# SHA-256 of the previously authorized serial. Do not embed the private serial in public source.
$expectedSerial = 'c22e1a96317995c13539ea0fa712a46a8dd34d8908ff762123de97e42b89fc8c'
$artifacts = @{
    'LifeOS-A-PlatformProof-r5-arm64-0202482b0207.apk' = '0202482b020745aa045e872fa0647bf2ce48ed11d45f2cc74876fc06aea50875'
    'LifeOS-A-B1B2-Instrumentation-r7-3f09cf0ca447.apk' = '3f09cf0ca447c9f36beaa06d20238f5c73a29f1e7756ea9e18e7cb2a6a790e9a'
}
$approvedInstallPaths = @{}
foreach ($name in $artifacts.Keys) {
    $path = Join-Path $ApkDirectory $name
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing APK: $path. No device command was run." }
    if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() -ne $artifacts[$name]) { throw "APK hash mismatch: $name. No device command was run." }
    $approvedInstallPaths[(Resolve-Path -LiteralPath $path).Path] = $artifacts[$name]
}
$run = 'b1b2-' + [DateTimeOffset]::UtcNow.ToString('yyyyMMddTHHmmss') + '-' + [Guid]::NewGuid().ToString('N').Substring(0,8)
$dir = Join-Path $EvidenceParent ('life-os-' + $run)
if (Test-Path -LiteralPath $dir) { throw 'Evidence path exists; never overwrite.' }
$null = New-Item -ItemType Directory -Path $dir
$serial = $null
$phase = 'read_only_preflight'
$failed = $false
$platformAttempted = $false; $uiAttempted = $false
$platformPassed = $false; $uiPassed = $false
$platformCollected = $false; $uiCollected = $false
$control = @{ counter=0; serial=$null }
function Save-Json([string]$Name, $Value) {
    $bytes = $utf8.GetBytes(($Value | ConvertTo-Json -Depth 16))
    $s = [IO.File]::Open((Join-Path $dir $Name), [IO.FileMode]::CreateNew)
    try { $s.Write($bytes,0,$bytes.Length); $s.Flush($true) } finally { $s.Dispose() }
}
function Format-LifeOsAdbArguments {
    param([string[]]$Command,[string]$Serial,[hashtable]$ApprovedInstallPaths)
    if (-not $Command -or $Command.Count -eq 0) { throw 'Empty ADB command.' }
    $isInstall = $Command[0] -ceq 'install'
    if ($isInstall) {
        if ($Command.Count -ne 5 -or $Command[1] -cne '-t' -or $Command[2] -cne '--user' -or $Command[3] -cne '0') {
            throw 'Unsupported install command shape.'
        }
        if (-not $ApprovedInstallPaths.ContainsKey($Command[4])) { throw 'Unapproved local APK path.' }
    }
    $argv = if ($Serial) { @('-s',$Serial) + $Command } else { $Command }
    for ($i=0; $i -lt $argv.Count; $i++) {
        $a = $argv[$i]
        if ($isInstall -and $i -eq ($argv.Count - 1)) {
            # Exactly a pre-hashed local APK, passed to CreateProcess without a shell.
            # Windows backslashes/spaces are allowed only in this one host-file field.
            $absolute = ($a -match '^[A-Za-z]:[\\/]') -or ($a.StartsWith('/') -and -not $a.StartsWith('//'))
            if (-not $absolute -or $a -match '["\x00-\x1F]' -or -not $a.EndsWith('.apk',[StringComparison]::OrdinalIgnoreCase)) {
                throw 'Unsupported local APK path shape.'
            }
        } elseif ($a -notmatch '^[A-Za-z0-9._:/=,+~% \-]+$') {
            throw 'Unsupported remote ADB argument shape.'
        }
    }
    # Quotes and terminal backslashes are excluded above. Embedded Windows path
    # separators therefore survive native argv parsing without shell expansion.
    return [pscustomobject]@{ argv=[string[]]$argv; arguments=($argv | ForEach-Object { '"'+$_+'"' }) -join ' ' }
}
function Step {
    param([string]$Name,[string[]]$Command,[int[]]$AllowedExit = @(0),[int]$Timeout = 30000,[switch]$Binary)
    $control.counter++
    $prefix = '{0:d3}-{1}' -f $control.counter,$Name
    $prepared = Format-LifeOsAdbArguments -Command $Command -Serial $control.serial -ApprovedInstallPaths $approvedInstallPaths
    $argv = $prepared.argv
    if ($Command[0] -ceq 'install') {
        if ((Get-FileHash -LiteralPath $Command[4] -Algorithm SHA256).Hash.ToLowerInvariant() -ne $approvedInstallPaths[$Command[4]]) {
            throw 'Local APK bytes changed; preserve and stop.'
        }
    }
    Save-Json ($prefix+'.command.json') ([ordered]@{ executable=$adb; args=$argv; requested_utc=[DateTimeOffset]::UtcNow.ToString('o') })
    $outPath=Join-Path $dir ($prefix+'.stdout');$errPath=Join-Path $dir ($prefix+'.stderr')
    $o=[IO.File]::Open($outPath,[IO.FileMode]::CreateNew);$e=[IO.File]::Open($errPath,[IO.FileMode]::CreateNew)
    $p=New-Object Diagnostics.Process
    $p.StartInfo.FileName=$adb;$p.StartInfo.Arguments=$prepared.arguments
    $p.StartInfo.UseShellExecute=$false;$p.StartInfo.CreateNoWindow=$true
    $p.StartInfo.RedirectStandardOutput=$true;$p.StartInfo.RedirectStandardError=$true
    $exit=$null;$timedOut=$false;$failure=$null
    try {
        $null=$p.Start()
        $ot=$p.StandardOutput.BaseStream.CopyToAsync($o);$et=$p.StandardError.BaseStream.CopyToAsync($e)
        if(-not $p.WaitForExit($Timeout)) { $timedOut=$true;$p.Kill();$p.WaitForExit() }
        $null=$ot.GetAwaiter().GetResult();$null=$et.GetAwaiter().GetResult();$exit=$p.ExitCode
    } catch { $failure=$_.ToString() } finally { $o.Dispose();$e.Dispose();$p.Dispose() }
    Save-Json ($prefix+'.result.json') ([ordered]@{exit=$exit;timed_out=$timedOut;wrapper_error=$failure;finished_utc=[DateTimeOffset]::UtcNow.ToString('o')})
    Write-Host "[$Name] exit=$exit"
    if($timedOut -or $failure -or $AllowedExit -notcontains $exit) { throw "$Name failed/unknown. Preserve evidence; do not rerun instrumentation." }
    $text=if($Binary){$null}else{[IO.File]::ReadAllText($outPath,[Text.Encoding]::UTF8)}
    return [pscustomobject]@{stdout=$text;path=$outPath;exit=$exit}
}
function Hash-Text([string]$Text) {
    $h=[Security.Cryptography.SHA256]::Create()
    try { return ([BitConverter]::ToString($h.ComputeHash($utf8.GetBytes($Text)))).Replace('-','').ToLowerInvariant() } finally {$h.Dispose()}
}
function Installed-Hash([string]$Tag,[string]$Package) {
    $p=(Step ($Tag+'-path') @('shell','pm','path','--user','0',$Package)).stdout.Trim()
    if($p -notmatch '^package:(/data/app/[A-Za-z0-9_./=+~\-]+/base\.apk)$') { throw "Unexpected/split APK path: $Package" }
    $h=(Step ($Tag+'-hash') @('shell','sha256sum',$Matches[1])).stdout
    if($h -notmatch '^([0-9a-fA-F]{64})\s') {throw 'Malformed APK digest'}
    return $Matches[1].ToLowerInvariant()
}
function Capture-Main([string]$Tag,[switch]$RequireBaseline) {
    $names=(Step ($Tag+'-names') @('shell','run-as',$main,'ls','-A','v15-a')).stdout -split '\r?\n' | Where-Object {$_ -ne ''} | Sort-Object
    if(($names -join ',') -cne '.v15-a.lock,v15-a-fresh.receipt.json,v15-a-synthetic.db') {throw 'Unexpected A sidecar or missing material. Preserve and stop.'}
    $paths=@('v15-a/.v15-a.lock','v15-a/v15-a-fresh.receipt.json','v15-a/v15-a-synthetic.db')
    $before=(Step ($Tag+'-hashes-before') (@('shell','run-as',$main,'sha256sum')+$paths)).stdout
    $identities=(Step ($Tag+'-identities-before') (@('shell','run-as',$main,'stat','-c','%d,%i,%u,%g,%a,%h,%s,%F,%n','.','v15-a')+$paths)).stdout
    $identityRows=@($identities -split '\r?\n' | Where-Object {$_ -ne ''})
    if($identityRows.Count -ne 5) {throw 'Incomplete native identities'}
    foreach($line in $identityRows) {
        $parts=$line -split ','
        if($parts.Count -ne 9 -or $parts[2] -ne '10246' -or $parts[3] -ne '10246') {throw 'Native owner/identity differs'}
        if($parts[8] -in @('.','v15-a')) {
            if($parts[7] -ne 'directory' -or $parts[4] -ne '700') {throw 'Native directories are not private regular directories'}
        } else {
            if($parts[7] -notin @('regular file','regular empty file') -or $parts[4] -ne '600' -or $parts[5] -ne '1') {throw 'Native file shape/link/mode differs'}
            if($parts[8] -eq 'v15-a/.v15-a.lock' -and $parts[6] -ne '0') {throw 'Initialization lock is not zero length'}
        }
    }
    if($RequireBaseline) {
        if($before -notmatch ($expectedDb+'\s+v15-a/v15-a-synthetic.db') -or $before -notmatch ($expectedReceipt+'\s+v15-a/v15-a-fresh.receipt.json')) {throw 'Existing accepted data drifted. No instrumentation or data modification authorized against unknown contents.'}
    }
    foreach($path in $paths) {
        $r=Step ($Tag+'-export-'+[IO.Path]::GetFileName($path)) @('exec-out','run-as',$main,'cat',$path) -Binary
        $remote=($before -split '\r?\n' | Where-Object {$_ -match ('\s+'+[regex]::Escape($path)+'$')})
        if($remote -notmatch '^([0-9a-fA-F]{64})\s') {throw 'Missing source hash'}
        if((Get-FileHash -LiteralPath $r.path -Algorithm SHA256).Hash.ToLowerInvariant() -ne $Matches[1].ToLowerInvariant()) {throw 'Binary export does not match native bytes'}
    }
    $after=(Step ($Tag+'-hashes-after') (@('shell','run-as',$main,'sha256sum')+$paths)).stdout
    $afterIdentity=(Step ($Tag+'-identities-after') (@('shell','run-as',$main,'stat','-c','%d,%i,%u,%g,%a,%h,%s,%F,%n','.','v15-a')+$paths)).stdout
    if($before -cne $after -or $identities -cne $afterIdentity) {throw 'Data changed during capture; do not continue.'}
}
function Collect-Run([string]$Tag,[string]$Package,[string]$Relative) {
    $r=Step ($Tag+'-tar') @('exec-out','run-as',$Package,'tar','-cf','-',$Relative) -Binary
    if((Get-Item -LiteralPath $r.path).Length -lt 1024) {throw 'Evidence archive absent/truncated'}
    return $r.path
}
function Observe-Owner([string]$Tag) {
    $r=Step ($Tag+'-pid') @('shell','pidof',$main) -AllowedExit @(0,1)
    $pidText=$r.stdout.Trim()
    if($r.exit -eq 1 -and $pidText -eq '') {return}
    if($pidText -notmatch '^[1-9][0-9]*$') {throw 'Unknown/multiple Life OS owner PIDs'}
    $stat=(Step ($Tag+'-stat') @('shell','run-as',$main,'cat',('/proc/'+$pidText+'/stat'))).stdout
    if(-not $stat.StartsWith($pidText+' (')) {throw 'PID changed'}
    $fds=(Step ($Tag+'-fds') @('shell','run-as',$main,'ls','-l',('/proc/'+$pidText+'/fd'))).stdout
    foreach($line in ($fds -split '\r?\n')) {
        if($line -match '\s([0-9]+) -> .*/v15-a/\.v15-a.lock$') {
            $null=Step ($Tag+'-lock-fdinfo-'+$Matches[1]) @('shell','run-as',$main,'cat',('/proc/'+$pidText+'/fdinfo/'+$Matches[1]))
        }
    }
    $confirm=(Step ($Tag+'-confirm-stat') @('shell','run-as',$main,'cat',('/proc/'+$pidText+'/stat'))).stdout
    if(($stat.Substring($stat.LastIndexOf(')')+1).Trim() -split '\s+')[19] -ne ($confirm.Substring($confirm.LastIndexOf(')')+1).Trim() -split '\s+')[19]) {throw 'Owner birth changed during observation'}
    $null=Step ($Tag+'-logcat') @('logcat','-d',('-'+ 'v'),'threadtime',('--pid='+$pidText),'-t','2000')
}
try {
    Save-Json 'RUN_CONTEXT.json' ([ordered]@{base='2e9a9768a6a650b6e718c1df5102a52fed454cea';run=$run;main_apk=$expectedApk;main_updated=$false;test_apks=$artifacts;no_unfinished_draft=$true;scope='B1+B2 API35 ARM64, preserve all prior IDs';platform=$PSVersionTable.PSVersion.ToString()})
    $devices=(Step 'devices' @('devices','-l')).stdout
    $ready=@($devices -split '\r?\n' | Where-Object {$_ -match '^\S+\s+device\s'})
    if($ready.Count -ne 1) {throw 'Need exactly one authorized device; do not kill adb server or change device settings.'}
    $serial=($ready[0] -split '\s+')[0];$control.serial=$serial
    if((Hash-Text $serial) -ne $expectedSerial) {throw 'Not the previously authorized Zenfone 10 serial.'}
    foreach($row in @(@('model','ro.product.model','ASUS_AI2302'),@('api','ro.build.version.sdk','35'),@('abi','ro.product.cpu.abi','arm64-v8a'))) {
        if((Step $row[0] @('shell','getprop',$row[1])).stdout.Trim() -ne $row[2]) {throw "Device $($row[0]) differs"}
    }
    if((Step 'user' @('shell','am','get-current-user')).stdout.Trim() -ne '0') {throw 'Wrong user/profile'}
    $null=Step 'users' @('shell','pm','list','users')
    if((Installed-Hash 'main-before' $main) -ne $expectedApk) {throw 'Main APK differs; no update/clear/uninstall allowed'}
    $null=Step 'main-package-details' @('shell','dumpsys','package',$main)
    if((Step 'main-uid' @('shell','run-as',$main,'id','-u')).stdout.Trim() -ne '10246') {throw 'Main UID differs'}
    if((Step 'main-root' @('shell','run-as',$main,'pwd')).stdout.Trim() -ne '/data/user/0/com.lifeos.review.v15.a') {throw 'Main native root differs'}
    $rootNames=(Step 'main-native-base-names' @('shell','run-as',$main,'ls','-A','.')).stdout -split '\r?\n' | Where-Object {$_ -ne ''}
    foreach($n in $rootNames) {if($n -cnotin @('app_textures','app_webview','cache','code_cache','files','no_backup','shared_prefs','v15-a')) {throw 'Unknown material at main native base. Preserve and stop.'}}
    Capture-Main 'preflight' -RequireBaseline
    Observe-Owner 'before-instrumentation'
    # Verify tar support before installing or starting either test package.
    $null=Step 'tar-capability' @('shell','run-as',$main,'tar','--help')
    foreach($pkg in @($proof,$runner)) {
        $existing=(Step ('conflict-'+$pkg) @('shell','pm','list','packages','--user','0',$pkg)).stdout -split '\r?\n' | Where-Object {$_ -eq ('package:'+$pkg)}
        if($existing) {throw "Test package already exists: $pkg. Preserve; no blind update/uninstall/re-entry."}
    }
    $phase='test_packages_install'
    foreach($entry in @(@($proof,'LifeOS-A-PlatformProof-r5-arm64-0202482b0207.apk'),@($runner,'LifeOS-A-B1B2-Instrumentation-r7-3f09cf0ca447.apk'))) {
        $local=(Resolve-Path -LiteralPath (Join-Path $ApkDirectory $entry[1])).Path
        $install=Step ('install-'+$entry[0]) @('install','-t','--user','0',$local) -Timeout 120000
        if($install.stdout -notmatch '(?m)^Success\s*$') {throw 'Installation result unclear'}
        if((Installed-Hash ('installed-'+$entry[0]) $entry[0]) -ne $artifacts[$entry[1]]) {throw 'Installed test APK bytes mismatch'}
        $null=Step ('package-'+$entry[0]) @('shell','dumpsys','package',$entry[0])
    }
    $phase='native_platform_proof';$platformAttempted=$true
    $native=Step 'platform-instrumentation-once' @('shell','am','instrument','--user','0','-w','-r','-e','run',$run,($runner+'/com.lifeos.review.v15.a.b1b2.runner.PlatformProbe')) -Timeout 600000
    $null=Collect-Run 'platform-evidence' $proof ('files/proofs/'+$run);$platformCollected=$true
    # am instrument exit 0 is not sufficient. Require explicit bundle count + success code.
    $platformPassed=($native.stdout -match 'INSTRUMENTATION_CODE: -1' -and $native.stdout -match 'INSTRUMENTATION_RESULT: cases=15' -and $native.stdout -match 'INSTRUMENTATION_RESULT: not_passed=0')
    if(-not $platformPassed) {Write-Host 'Native proof not passed; retained separately. The original-App UI path remains isolated and will run only if its protected baseline still matches.'}
    Capture-Main 'between-native-ui' -RequireBaseline
    $phase='original_039_ui_instrumentation';$uiAttempted=$true
    $ui=Step 'original-ui-instrumentation-once' @('shell','am','instrument','--user','0','-w','-r','-e','run',$run,($runner+'/com.lifeos.review.v15.a.b1b2.runner.ProductionProbe')) -Timeout 240000
    $null=Collect-Run 'ui-evidence' $main ('files/b1b2-ui/'+$run);$uiCollected=$true
    $uiPassed=($ui.stdout -match 'INSTRUMENTATION_CODE: -1' -and $ui.stdout -match 'INSTRUMENTATION_RESULT: status=PASS')
    if(-not $uiPassed) {throw 'Original UI case failed/unknown. Preserve exact new-ID ledger; do not rerun.'}
    Capture-Main 'after-ui'
    Observe-Owner 'after-ui'
    if((Installed-Hash 'main-after' $main) -ne $expectedApk) {throw 'Original APK changed'}
    $phase='captured_pending_independent_analysis'
    Save-Json 'SUMMARY.json' ([ordered]@{phase=$phase;run=$run;main_apk_unchanged=$true;platform_attempted=$platformAttempted;platform_instrumentation_passed=$platformPassed;ui_attempted=$uiAttempted;ui_instrumentation_passed=$uiPassed;overall_acceptance='pending Cloud raw evidence and protected-row analysis';windows_canonical='not_run';pixel7='not_run';workflow_mutations=0;clear_uninstall_main=0})
} catch {
    $failed = $true
    Save-Json 'STOP.json' ([ordered]@{phase=$phase;error=$_.ToString();run=$run;platform_attempted=$platformAttempted;ui_attempted=$uiAttempted;platform_instrumentation_passed=$platformPassed;ui_instrumentation_passed=$uiPassed;instruction='Preserve app/files/processes. Do not rerun, clear, uninstall, or replay. Return this evidence.'})
    Write-Host $_.ToString()
    if($platformAttempted -and -not $platformCollected) {try {$null=Collect-Run 'failure-platform-evidence' $proof ('files/proofs/'+$run)}catch {Save-Json 'NATIVE_CAPTURE_MISSING.json' @{error=$_.ToString();material='not recreated'}}}
    if($uiAttempted -and -not $uiCollected) {try {$null=Collect-Run 'failure-ui-evidence' $main ('files/b1b2-ui/'+$run)}catch {Save-Json 'UI_CAPTURE_MISSING.json' @{error=$_.ToString();material='not recreated'}}}
    if($platformAttempted) {try {$workerNames=@(1..12 | ForEach-Object {$proof+':worker'+$_});$null=Step 'failure-proof-process' (@('shell','pidof')+$workerNames) -AllowedExit @(0,1)}catch {Save-Json 'WORKER_OBSERVATION_MISSING.json' @{error=$_.ToString()}}}
    if($uiAttempted) {try {Observe-Owner 'failure-main'}catch {Save-Json 'OWNER_OBSERVATION_MISSING.json' @{error=$_.ToString()}}}
} finally {
    $rows=@(Get-ChildItem -LiteralPath $dir -File -Recurse | Sort-Object FullName | ForEach-Object {[ordered]@{path=$_.FullName.Substring($dir.Length+1);bytes=$_.Length;sha256=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}})
    Save-Json 'FILE_HASHES.json' $rows
    $zip=$dir+'.zip'
    Compress-Archive -LiteralPath $dir -DestinationPath $zip -CompressionLevel Optimal
    $zipHash=(Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
    [IO.File]::WriteAllText($zip+'.sha256',($zipHash+'  '+[IO.Path]::GetFileName($zip)+[Environment]::NewLine),$utf8)
    Write-Host ('Evidence ZIP: '+$zip)
    Write-Host ('SHA-256: '+$zipHash)
    Write-Host 'Stop here. Do not rerun. Return ZIP and SUMMARY/STOP.'
}

if($failed) {throw "B1+B2 stopped; return STOP.json and the evidence ZIP. Do not rerun."}
