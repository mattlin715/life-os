[CmdletBinding()]
param([string]$AdbPath='D:\Lin\Project\platform-tools\adb.exe',[string]$ApkDirectory=$PSScriptRoot,[string]$EvidenceParent='D:\Lin\Project',[switch]$NoUnfinishedDraft)
$ErrorActionPreference='Stop'
Set-StrictMode -Version 2
if(-not $NoUnfinishedDraft){throw 'Save or explicitly abandon unfinished drafts first; -NoUnfinishedDraft required. No device command run.'}
$adb=(Resolve-Path -LiteralPath $AdbPath).Path
$utf8=[Text.UTF8Encoding]::new($false)
$main='com.lifeos.review.v15.a';$proof=$main+'.b1b2';$runner=$proof+'.runner'
$expectedApk='14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca'
$expectedDb='c89f88a5cb5be2564ca86f7a847961fd90340da2d9d942967353da5de8d42f3f'
$expectedReceipt='1b9aaba2b45934a1145f9782fd1cb6673a306bfbc49401b71f3abef620fa84c1'
$expectedSerial='c22e1a96317995c13539ea0fa712a46a8dd34d8908ff762123de97e42b89fc8c'
$artifacts=@{
    'LifeOS-Android-A-0.3.10-vc11-arm64-5918e1a4489c.apk'='5918e1a4489c619bb78e93813e7662d94cde49d5a5d843e367dcc31225f5e57c'
    'LifeOS-A-PlatformProof-r8-arm64-19b9e93f9be2.apk'='19b9e93f9be29a68c25c396d6beddc4b0a6143f31ad0e9a4932b5ecca25434de'
    'LifeOS-A-B1B2-Instrumentation-r8-9ce37cb647b5.apk'='9ce37cb647b5cd1b7bd4b97748876cf572be519aebd6f98edfc36cfe24c4db36'
}
$approvedInstallPaths=@{}
foreach($name in $artifacts.Keys){$p=(Resolve-Path -LiteralPath (Join-Path $ApkDirectory $name)).Path;if((Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLowerInvariant() -ne $artifacts[$name]){throw 'Local APK hash differs; no device command run.'};$approvedInstallPaths[$p]=$artifacts[$name]}
$run='b1b2-tail-'+[DateTimeOffset]::UtcNow.ToString('yyyyMMddTHHmmss')+'-'+[Guid]::NewGuid().ToString('N').Substring(0,8)
$dir=Join-Path $EvidenceParent ('life-os-'+$run);if(Test-Path -LiteralPath $dir){throw 'Existing evidence directory'};$null=New-Item -ItemType Directory -Path $dir
$control=@{counter=0;serial=$null};$failed=$false;$phase='preflight';$mainUpdated=$false;$platformAttempted=$false;$uiAttempted=$false;$platformCollected=$false;$uiCollected=$false;$platformPassed=$false;$uiPassed=$false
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
        if (-not (($Command.Count -eq 5 -and $Command[1] -ceq '-r' -and $Command[2] -ceq '--user' -and $Command[3] -ceq '0') -or ($Command.Count -eq 6 -and $Command[1] -ceq '-r' -and $Command[2] -ceq '-t' -and $Command[3] -ceq '--user' -and $Command[4] -ceq '0'))) {
            throw 'Unsupported install command shape.'
        }
        if (-not $ApprovedInstallPaths.ContainsKey($Command[-1])) { throw 'Unapproved local APK path.' }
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
        if ((Get-FileHash -LiteralPath $Command[-1] -Algorithm SHA256).Hash.ToLowerInvariant() -ne $approvedInstallPaths[$Command[-1]]) {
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
function Select-AuthorizedTarget([string]$Listing) {
    # Select identity before readiness: another ready device must never become
    # the fallback for an unauthorized/offline known phone.
    $targetRows=@()
    foreach($line in ($Listing -split '\r?\n')) {
        if($line -match '^(\S+)\s+(\S+)(?:\s|$)') {
            $rowSerial=$Matches[1];$rowState=$Matches[2]
            if((Hash-Text $rowSerial) -ceq $expectedSerial) {
                $targetRows+=([pscustomobject]@{serial=$rowSerial;state=$rowState})
            }
        }
    }
    if($targetRows.Count -ne 1) {
        throw 'Expected exactly one entry for the authorized Zenfone 10; no other device is eligible.'
    }
    if($targetRows[0].state -cne 'device') {
        throw ('Authorized Zenfone 10 is not ready: '+$targetRows[0].state+'. Preserve evidence; confirm USB debugging on that phone only. No device command sent.')
    }
    return $targetRows[0]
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
        $expectedInodes=@{'.'='767033';'v15-a'='896869';'v15-a/.v15-a.lock'='872191';'v15-a/v15-a-synthetic.db'='897004';'v15-a/v15-a-fresh.receipt.json'='509347'}
        if(-not $expectedInodes.ContainsKey($parts[8]) -or $parts[0] -ne '65082' -or $parts[1] -ne $expectedInodes[$parts[8]]) {throw 'Protected native identity changed'}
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
function Freeze-CheckedMain {
    $owner=Step 'pre-stop-main-pid' @('shell','pidof',$main) -AllowedExit @(0,1)
    if($owner.exit -eq 1 -and $owner.stdout.Trim() -eq '') {return}
    $pidText=$owner.stdout.Trim();if($pidText -notmatch '^[1-9][0-9]*$'){throw 'Ambiguous main PID; no stop'}
    $stat=(Step 'pre-stop-main-stat' @('shell','run-as',$main,'cat',('/proc/'+$pidText+'/stat'))).stdout
    $status=(Step 'pre-stop-main-status' @('shell','run-as',$main,'cat',('/proc/'+$pidText+'/status'))).stdout
    if(-not $stat.StartsWith($pidText+' (') -or $status -notmatch '(?m)^Uid:\s+10246\s+10246\s+10246\s+10246\s*$'){throw 'Main PID/UID mismatch; no stop'}
    $confirm=(Step 'pre-stop-main-confirm-stat' @('shell','run-as',$main,'cat',('/proc/'+$pidText+'/stat'))).stdout
    $birth=($stat.Substring($stat.LastIndexOf(')')+1).Trim() -split '\s+')[19]
    $birth2=($confirm.Substring($confirm.LastIndexOf(')')+1).Trim() -split '\s+')[19]
    if(-not $confirm.StartsWith($pidText+' (') -or $birth -ne $birth2){throw 'Main process changed; no stop'}
    Save-Json 'OWNED_MAIN_STOP.json' @{pid=$pidText;birth=$birth;uid=10246;no_unfinished_draft=$true;scope='exact authorized Life OS package only; no clear/uninstall'}
    $null=Step 'stop-checked-main-once' @('shell','am','force-stop','--user','0',$main)
    $after=Step 'main-absent-after-stop' @('shell','pidof',$main) -AllowedExit @(0,1)
    if($after.exit -ne 1 -or $after.stdout.Trim() -ne ''){throw 'Main still running/unknown; do not retry stop'}
}
function Capture-UiHistory {
    $null=Step 'ui-main-exit-info' @('shell','dumpsys','activity','exit-info',$main)
    # Exact main-App UID only; include retained history, never clear log buffers.
    $null=Step 'ui-main-logcat' @('logcat','-d','-b','main','-b','crash','-v','threadtime','--uid=10246')
}

try {
    Save-Json 'RUN_CONTEXT.json' @{source_parent='61ced961e8a377cd5d8735ba75e1a4c320221af9';run=$run;old_main_apk=$expectedApk;new_artifacts=$artifacts;no_unfinished_draft=$true;scope='only R07_RACE plus 3 unrun native cases; new-candidate UI; prior 11 results retained separately';windows_canonical='not_run'}
    $devices=(Step 'devices' @('devices','-l')).stdout
    $target=Select-AuthorizedTarget $devices
    $control.serial=$target.serial
    Save-Json 'AUTHORIZED_TARGET_SELECTION.json' @{serial_sha256=$expectedSerial;state=$target.state;selection='exactly one matching authorized identity; all subsequent commands use -s; unrelated entries untouched'}
    foreach($row in @(@('model','ro.product.model','ASUS_AI2302'),@('api','ro.build.version.sdk','35'),@('abi','ro.product.cpu.abi','arm64-v8a'))){if((Step $row[0] @('shell','getprop',$row[1])).stdout.Trim() -ne $row[2]){throw 'Device differs'}}
    if((Step 'user' @('shell','am','get-current-user')).stdout.Trim() -ne '0'){throw 'Wrong user/profile'}
    $null=Step 'users' @('shell','pm','list','users')
    foreach($x in @(@($main,$expectedApk),@($proof,'0202482b020745aa045e872fa0647bf2ce48ed11d45f2cc74876fc06aea50875'),@($runner,'3f09cf0ca447c9f36beaa06d20238f5c73a29f1e7756ea9e18e7cb2a6a790e9a'))){if((Installed-Hash ('before-'+$x[0]) $x[0]) -ne $x[1]){throw 'Installed source differs; no update/re-entry'}}
    if((Step 'main-uid' @('shell','run-as',$main,'id','-u')).stdout.Trim() -ne '10246'){throw 'Main UID differs'}
    if((Step 'proof-uid' @('shell','run-as',$proof,'id','-u')).stdout.Trim() -ne '10332'){throw 'Proof UID differs'}
    if((Step 'main-root' @('shell','run-as',$main,'pwd')).stdout.Trim() -ne '/data/user/0/com.lifeos.review.v15.a'){throw 'Main native root differs'}
    $rootNames=(Step 'main-base-names' @('shell','run-as',$main,'ls','-A','.')).stdout -split '\r?\n' | Where-Object {$_ -ne ''}
    foreach($n in $rootNames){if($n -cnotin @('app_textures','app_webview','cache','code_cache','files','no_backup','shared_prefs','v15-a')){throw 'Unknown native base material'}}
    # Observe and hash accepted bytes first. Do not open SQLite or resolve receipts.
    Capture-Main 'pre-stop-observation' -RequireBaseline
    $null=Step 'tar-capability' @('shell','run-as',$main,'tar','--help')
    $phase='freeze_main';Freeze-CheckedMain
    Capture-Main 'quiescent-before-update' -RequireBaseline
    $phase='signed_higher_version_updates'
    foreach($entry in @(@($main,'LifeOS-Android-A-0.3.10-vc11-arm64-5918e1a4489c.apk'),@($proof,'LifeOS-A-PlatformProof-r8-arm64-19b9e93f9be2.apk'),@($runner,'LifeOS-A-B1B2-Instrumentation-r8-9ce37cb647b5.apk'))) {
        $local=(Resolve-Path -LiteralPath (Join-Path $ApkDirectory $entry[1])).Path
        $updateCommand=if($entry[0] -ceq $main){@('install','-r','--user','0',$local)}else{@('install','-r','-t','--user','0',$local)}
        $r=Step ('update-'+$entry[0]) $updateCommand -Timeout 120000
        if($r.stdout -notmatch '(?m)^Success\s*$'){throw 'Update outcome unclear; no retry'}
        if($entry[0] -ceq $main){$mainUpdated=$true}
        if((Installed-Hash ('after-update-'+$entry[0]) $entry[0]) -ne $artifacts[$entry[1]]){throw 'Updated APK bytes differ'}
        $null=Step ('details-'+$entry[0]) @('shell','dumpsys','package',$entry[0])
    }
    if((Step 'main-uid-after-update' @('shell','run-as',$main,'id','-u')).stdout.Trim() -ne '10246'){throw 'Main UID changed'}
    if((Step 'proof-uid-after-update' @('shell','run-as',$proof,'id','-u')).stdout.Trim() -ne '10332'){throw 'Proof UID changed'}
    Capture-Main 'after-update-before-start' -RequireBaseline
    $phase='remaining_native_proof';$platformAttempted=$true
    $native=Step 'remaining-native-instrumentation-once' @('shell','am','instrument','--user','0','-w','-r','-e','run',$run,'-e','scope','remaining',($runner+'/com.lifeos.review.v15.a.b1b2.runner.PlatformProbe')) -Timeout 600000
    $null=Collect-Run 'remaining-native-evidence' $proof ('files/proofs/'+$run);$platformCollected=$true
    $platformPassed=($native.stdout -match '(?m)^INSTRUMENTATION_CODE: -1\s*$' -and $native.stdout -match '(?m)^INSTRUMENTATION_RESULT: cases=4\s*$' -and $native.stdout -match '(?m)^INSTRUMENTATION_RESULT: passed=4\s*$' -and $native.stdout -match '(?m)^INSTRUMENTATION_RESULT: not_passed=0\s*$')
    if(-not $platformPassed){Write-Host 'Remaining native proof not passed; keep separate from prior 11 results.'}
    $workers=@(1..12 | ForEach-Object {$proof+':worker'+$_})
    $left=Step 'workers-after-native' (@('shell','pidof')+$workers) -AllowedExit @(0,1)
    if($left.exit -ne 1 -or $left.stdout.Trim() -ne ''){throw 'Unknown live proof worker; preserve, no UI continuation'}
    Capture-Main 'between-native-ui' -RequireBaseline
    $phase='candidate_0310_ui';$uiAttempted=$true
    $ui=Step 'candidate-ui-instrumentation-once' @('shell','am','instrument','--user','0','-w','-r','-e','run',$run,($runner+'/com.lifeos.review.v15.a.b1b2.runner.ProductionProbe')) -Timeout 360000
    $null=Collect-Run 'candidate-ui-evidence' $main ('files/b1b2-ui/'+$run);$uiCollected=$true
    Capture-UiHistory
    $uiPassed=($ui.stdout -match '(?m)^INSTRUMENTATION_CODE: -1\s*$' -and $ui.stdout -match '(?m)^INSTRUMENTATION_RESULT: status=PASS\s*$')
    if(-not $uiPassed){throw 'Candidate UI failed/unknown; preserve checkpoint and new-ID ledger; no retry'}
    Capture-Main 'after-ui'
    if((Installed-Hash 'main-final' $main) -ne '5918e1a4489c619bb78e93813e7662d94cde49d5a5d843e367dcc31225f5e57c'){throw 'Candidate APK drift'}
    $phase='captured_pending_analysis'
    Save-Json 'SUMMARY.json' @{phase=$phase;run=$run;main_updated=$mainUpdated;main_apk='5918e1a4489c619bb78e93813e7662d94cde49d5a5d843e367dcc31225f5e57c';platform_instrumentation_passed=$platformPassed;ui_instrumentation_passed=$uiPassed;native_selected_cases=4;prior_11_cases='retained from original evidence; not rerun';overall_acceptance='pending offline protected-row and raw evidence review';windows_canonical='not_run';pixel7='not_run';workflow_mutations=0;clear_uninstall=0}
} catch {
    $failed=$true
    Save-Json 'STOP.json' @{phase=$phase;error=$_.ToString();run=$run;main_updated=$mainUpdated;platform_attempted=$platformAttempted;ui_attempted=$uiAttempted;platform_passed=$platformPassed;ui_passed=$uiPassed;instruction='Preserve all app/files/processes; do not rerun/clear/uninstall/replay; return ZIP'}
    Write-Host $_.ToString()
    if($platformAttempted -and -not $platformCollected){try{$null=Collect-Run 'failure-native-evidence' $proof ('files/proofs/'+$run)}catch{Save-Json 'NATIVE_CAPTURE_MISSING.json' @{error=$_.ToString()}}}
    if($uiAttempted -and -not $uiCollected){try{$null=Collect-Run 'failure-ui-evidence' $main ('files/b1b2-ui/'+$run)}catch{Save-Json 'UI_CAPTURE_MISSING.json' @{error=$_.ToString()}}}
    if($uiAttempted){try{Capture-UiHistory}catch{Save-Json 'UI_HISTORY_MISSING.json' @{error=$_.ToString()}}}
} finally {
    $rows=@(Get-ChildItem -LiteralPath $dir -File -Recurse | Sort-Object FullName | ForEach-Object {[ordered]@{path=$_.FullName.Substring($dir.Length+1);bytes=$_.Length;sha256=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}})
    Save-Json 'FILE_HASHES.json' $rows
    $zip=$dir+'.zip';Compress-Archive -LiteralPath $dir -DestinationPath $zip -CompressionLevel Optimal
    $digest=(Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant();[IO.File]::WriteAllText($zip+'.sha256',($digest+'  '+[IO.Path]::GetFileName($zip)+[Environment]::NewLine),$utf8)
    Write-Host ('Evidence ZIP: '+$zip);Write-Host ('SHA-256: '+$digest);Write-Host 'Stop; return ZIP and SUMMARY/STOP. Do not rerun.'
}
if($failed){throw 'B1+B2 continuation stopped; return evidence. Do not rerun.'}
