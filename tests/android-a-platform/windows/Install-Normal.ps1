[CmdletBinding()]
param([string]$AdbPath='D:\Lin\Project\platform-tools\adb.exe',[string]$ApkDirectory=$PSScriptRoot,[string]$EvidenceParent='D:\Lin\Project',[switch]$NoUnfinishedDraft)
$ErrorActionPreference='Stop'
Set-StrictMode -Version 2
if(-not $NoUnfinishedDraft){throw 'Save or explicitly abandon unfinished drafts first; -NoUnfinishedDraft required. No device command run.'}
$adb=(Resolve-Path -LiteralPath $AdbPath).Path
$utf8=[Text.UTF8Encoding]::new($false)
$main='com.lifeos.review.v15.a';$proof=$main+'.b1b2';$runner=$proof+'.runner'
$expectedApk='5ea69528e5d4242c3063bf00d68f0da134cf814efdcd816f630f5be43057d0d6'
$expectedDb='bf33aeab622054ce4f3123335cd0df87693d46a7446c5ef1e682d09c9b9072fc'
$expectedReceipt='1b9aaba2b45934a1145f9782fd1cb6673a306bfbc49401b71f3abef620fa84c1'
$expectedSerial='c22e1a96317995c13539ea0fa712a46a8dd34d8908ff762123de97e42b89fc8c'
$normalName='LifeOS-Android-A-0.3.15-vc16-arm64-659673fb891b.apk'
$artifacts=@{$normalName='659673fb891b8971168f5311dc4df0981bb71893834d120a479f1a3eaf466e83'}
$approvedInstallPaths=@{}
foreach($name in $artifacts.Keys){$p=(Resolve-Path -LiteralPath (Join-Path $ApkDirectory $name)).Path;if((Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLowerInvariant() -ne $artifacts[$name]){throw 'Local APK hash differs; no device command run.'};$approvedInstallPaths[$p]=$artifacts[$name]}
$run='b1b2-normal-'+[DateTimeOffset]::UtcNow.ToString('yyyyMMddTHHmmss')+'-'+[Guid]::NewGuid().ToString('N').Substring(0,8)
$dir=Join-Path $EvidenceParent ('life-os-'+$run);if(Test-Path -LiteralPath $dir){throw 'Existing evidence directory'};$null=New-Item -ItemType Directory -Path $dir
$control=@{counter=0;serial=$null;started=$false};$failed=$false;$phase='preflight';$mainUpdated=$false;$installAttempted=$false;$startAttempted=$false
function Save-Json([string]$Name, $Value) {
    $bytes = $utf8.GetBytes(($Value | ConvertTo-Json -Depth 16))
    $s = [IO.File]::Open((Join-Path $dir $Name), [IO.FileMode]::CreateNew)
    try { $s.Write($bytes,0,$bytes.Length); $s.Flush($true) } finally { $s.Dispose() }
}
# Only this controller's foreground process can own the session. Never start
# the client against the shared server or use "kill-server" as cleanup.
function Set-LifeOsEnvironment([Diagnostics.ProcessStartInfo]$Info) {
    foreach($name in @('ADB_SERVER_SOCKET','ANDROID_ADB_SERVER_ADDRESS','ANDROID_ADB_SERVER_PORT','ANDROID_SERIAL','ADB_TRACE')) {
        $Info.EnvironmentVariables.Remove($name)
    }
    $Info.EnvironmentVariables['ADB_LOCAL_TRANSPORT_MAX_PORT']='5553'
    $Info.EnvironmentVariables['ADB_MDNS_AUTO_CONNECT']='0'
    $Info.EnvironmentVariables['ADB_MDNS']='0'
}
function Confirm-LifeOsServer {
    if(-not $control.started -or $control.server.HasExited -or $control.server.Id -ne $control.owner -or $control.server.StartTime.ToUniversalTime().Ticks -ne $control.birth) {
        throw 'Private ADB owner lost. No fallback or restart.'
    }
}
function Start-LifeOsServer {
    $key=Join-Path $EvidenceParent 'life-os-b1b2-normal-20261218T141330-5a51b79c\002-model.command.json'
    $prior=[IO.File]::ReadAllBytes($key)
    $digest=[Security.Cryptography.SHA256]::Create()
    try { $sum=([BitConverter]::ToString($digest.ComputeHash($prior))).Replace('-','').ToLowerInvariant() } finally { $digest.Dispose() }
    if($sum -cne '1d1cf2f2ad3a9d9f2f1e5e9db909825cf95b42798f788e03ac1a1d168107d84e'){throw 'Prior target record does not match'}
    # Read only the serial as data. No recorded command is evaluated.
    $targetSerial=($utf8.GetString($prior) | ConvertFrom-Json).args[1]
    if($targetSerial -cnotmatch '^[A-Za-z0-9]+$' -or (Hash-Text $targetSerial) -cne $expectedSerial){throw 'Target hash mismatch'}
    $listener=[Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,0)
    try {
        $listener.Start()
        $control.port=$listener.LocalEndpoint.Port
    } finally { $listener.Stop() }
    if($control.port -le 1024 -or $control.port -eq 5037 -or ($control.port -ge 5554 -and $control.port -le 5585)){throw 'Unusable local port'}
    $endpoint='tcp:localhost:'+$control.port
    $child=New-Object Diagnostics.Process
    $control.server=$child
    $child.StartInfo.FileName=$adb
    $child.StartInfo.Arguments='-L '+$endpoint+' --one-device '+$targetSerial+' server nodaemon'
    $child.StartInfo.UseShellExecute=$false
    $child.StartInfo.CreateNoWindow=$true
    $child.StartInfo.RedirectStandardOutput=$true
    $child.StartInfo.RedirectStandardError=$true
    Set-LifeOsEnvironment $child.StartInfo
    Save-Json 'PRIVATE_SERVER.json' @{port=$control.port;serial_sha256=$expectedSerial;args=@('-L',$endpoint,'--one-device','<target>','server','nodaemon');prior_record_sha256=$sum;adb_sha256=(Get-FileHash -LiteralPath $adb -Algorithm SHA256).Hash.ToLowerInvariant()}
    if(-not $child.Start()){throw 'Private server failed to start'}
    $control.started=$true
    $control.owner=$child.Id
    $control.birth=$child.StartTime.ToUniversalTime().Ticks
    $control.outTask=$child.StandardOutput.ReadToEndAsync()
    $control.errTask=$child.StandardError.ReadToEndAsync()
    $listening=$false
    for($i=0;$i -lt 80;$i++){
        Confirm-LifeOsServer
        $bound=@([Net.NetworkInformation.IPGlobalProperties]::GetIPGlobalProperties().GetActiveTcpListeners() | Where-Object {$_.Port -eq $control.port})
        if($bound.Count -gt 0){
            if($bound.Count -ne 1 -or $bound[0].Address.ToString() -ne '127.0.0.1'){throw 'Unexpected listener address'}
            $listening=$true
            break
        }
        Start-Sleep -Milliseconds 125
    }
    if(-not $listening){throw 'No private ADB listener'}
    if([Environment]::OSVersion.Platform -eq [PlatformID]::Win32NT){
        $owners=@(Get-NetTCPConnection -LocalAddress '127.0.0.1' -LocalPort $control.port -State Listen -ErrorAction Stop)
        if($owners.Count -ne 1 -or $owners[0].OwningProcess -ne $control.owner){throw 'Unexpected private listener PID'}
    }
    Confirm-LifeOsServer
    Save-Json 'PRIVATE_OWNER.json' @{pid=$control.owner;birth=$control.birth;port=$control.port;endpoint=$endpoint}
    Start-Sleep -Seconds 3
}
function Close-LifeOsServer {
    if(-not $control.started){return}
    $child=$control.server
    try {
        $ended=$child.HasExited
        if(-not $ended){
            Confirm-LifeOsServer
            # Same process object returned by Start(), no PID lookup, tree or other server.
            $child.Kill()
        }
        if(-not $child.WaitForExit(5000)){throw 'Unable to confirm private process exit'}
        foreach($item in @('out','err')){
            $task=$control[$item+'Task']
            if($null -ne $task -and $task.Wait(2500)){
                [IO.File]::WriteAllText((Join-Path $dir ('server.std'+$item)),$task.GetAwaiter().GetResult(),$utf8)
            }
        }
        Save-Json 'PRIVATE_EXIT.json' @{pid=$control.owner;birth=$control.birth;already_exited=$ended;exit=$child.ExitCode}
        if($ended){throw 'Private server exited early'}
    } finally { $child.Dispose() }
}
function Format-LifeOsAdbArguments {
    param([string[]]$Command,[string]$Serial,[hashtable]$ApprovedInstallPaths)
    if (-not $Command -or $Command.Count -eq 0) { throw 'Empty ADB command.' }
    $isInstall = $Command[0] -ceq 'install'
    if ($isInstall) {
        if ($Command.Count -ne 5 -or $Command[1] -cne '-r' -or $Command[2] -cne '--user' -or $Command[3] -cne '0') {
            throw 'Unsupported install command shape.'
        }
        if (-not $ApprovedInstallPaths.ContainsKey($Command[-1])) { throw 'Unapproved local APK path.' }
    }
    $argv = if ($Serial) { @('-s',$Serial) + $Command } else { $Command }
    Confirm-LifeOsServer
    $argv=@('-H','127.0.0.1','-P',[string]$control.port)+$argv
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
        Set-LifeOsEnvironment $p.StartInfo
        Confirm-LifeOsServer
        $null=$p.Start()
        $ot=$p.StandardOutput.BaseStream.CopyToAsync($o);$et=$p.StandardError.BaseStream.CopyToAsync($e)
        if(-not $p.WaitForExit($Timeout)) { $timedOut=$true;$p.Kill();$p.WaitForExit() }
        $null=$ot.GetAwaiter().GetResult();$null=$et.GetAwaiter().GetResult();$exit=$p.ExitCode
    } catch { $failure=$_.ToString() } finally { $o.Dispose();$e.Dispose();$p.Dispose() }
    Save-Json ($prefix+'.result.json') ([ordered]@{exit=$exit;timed_out=$timedOut;wrapper_error=$failure;finished_utc=[DateTimeOffset]::UtcNow.ToString('o')})
    Write-Host "[$Name] exit=$exit"
    if($timedOut -or $failure -or $AllowedExit -notcontains $exit) { throw "$Name failed/unknown. Preserve evidence; do not retry." }
    Confirm-LifeOsServer
    if([IO.File]::ReadAllText($errPath,$utf8) -match '(?i)daemon not running|daemon started|server version|protocol fault|killing\.\.\.'){throw 'Private ADB transport changed; stop'}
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
    $seen=@{}
    foreach($line in $identityRows) {
        $parts=$line -split ','
        if($parts.Count -ne 9 -or $parts[2] -ne '10246' -or $parts[3] -ne '10246') {throw 'Native owner/identity differs'}
        if($seen.ContainsKey($parts[8])){throw 'Duplicate file identity'}
        $seen[$parts[8]]=$true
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
        if($before -notmatch '(?m)^e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\s+v15-a/\.v15-a\.lock\s*$'){throw 'Unexpected lock bytes'}
        if($before -notmatch ($expectedDb+'\s+v15-a/v15-a-synthetic.db') -or $before -notmatch ($expectedReceipt+'\s+v15-a/v15-a-fresh.receipt.json')) {throw 'Existing accepted data drifted. No instrumentation or data modification authorized against unknown contents.'}
    }
    foreach($path in $paths) {
        $r=Step ($Tag+'-export-'+[IO.Path]::GetFileName($path)) @('exec-out','run-as',$main,'cat',$path) -Binary
        $remote=($before -split '\r?\n' | Where-Object {$_ -match ('\s+'+[regex]::Escape($path)+'$')})
        if(@($remote).Count -ne 1){throw "Ambiguous remote hash"}
        if($remote -notmatch '^([0-9a-fA-F]{64})\s') {throw 'Missing source hash'}
        $shaLocal=(Get-FileHash -LiteralPath $r.path -Algorithm SHA256).Hash.ToLowerInvariant()
        $pin=@{'v15-a/.v15-a.lock'='e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855';'v15-a/v15-a-fresh.receipt.json'=$expectedReceipt;'v15-a/v15-a-synthetic.db'=$expectedDb}
        if($shaLocal -cne $pin[$path] -or $shaLocal -ne $Matches[1].ToLowerInvariant()) {throw 'Binary export does not match native bytes'}
    }
    $after=(Step ($Tag+'-hashes-after') (@('shell','run-as',$main,'sha256sum')+$paths)).stdout
    $afterIdentity=(Step ($Tag+'-identities-after') (@('shell','run-as',$main,'stat','-c','%d,%i,%u,%g,%a,%h,%s,%F,%n','.','v15-a')+$paths)).stdout
    if($before -cne $after -or $identities -cne $afterIdentity) {throw 'Data changed during capture; do not continue.'}
}
function Read-NormalOwner([string]$Tag) {
    $appPid=(Step ($Tag+'-pid') @('shell','pidof',$main)).stdout.Trim()
    if($appPid -notmatch '^[1-9][0-9]*$'){throw 'Ambiguous normal owner'}
    $proc='/proc/'+$appPid
    $stat=(Step ($Tag+'-stat') @('shell','run-as',$main,'cat',($proc+'/stat'))).stdout
    $status=(Step ($Tag+'-status') @('shell','run-as',$main,'cat',($proc+'/status'))).stdout
    if(-not $stat.StartsWith($appPid+' (') -or $status -notmatch '(?m)^Uid:\s+10246\s+10246\s+10246\s+10246\s*$'){throw 'Normal owner mismatch'}
    $birth=($stat.Substring($stat.LastIndexOf(')')+1).Trim() -split '\s+')[19]
    if($birth -notmatch '^[1-9][0-9]*$'){throw 'Missing birth ticks'}
    $fds=(Step ($Tag+'-fds') @('shell','run-as',$main,'ls','-lan',($proc+'/fd'))).stdout
    $found=@()
    foreach($line in ($fds -split '\r?\n')){
        if($line -match '\s(\d+)\s+->\s+(?:/data/user/0|/data/data)/com\.lifeos\.review\.v15\.a/v15-a/\.v15-a\.lock$'){
            $fd=$Matches[1]
            $info=(Step ($Tag+'-fdinfo-'+$fd) @('shell','run-as',$main,'cat',($proc+'/fdinfo/'+$fd))).stdout
            $pattern='(?m)^lock:\s+\d+:\s+FLOCK\s+ADVISORY\s+WRITE\s+'+$appPid+'\s+0*fe:0*3a:872191\s+0\s+EOF\s*$'
            if($info -match $pattern -and $info -match '(?m)^ino:\s*872191\s*$'){$found+=$fd}
        }
    }
    if($found.Count -lt 1){throw 'Original exclusive lock not observed'}
    $stat2=(Step ($Tag+'-confirm') @('shell','run-as',$main,'cat',($proc+'/stat'))).stdout
    $birth2=($stat2.Substring($stat2.LastIndexOf(')')+1).Trim() -split '\s+')[19]
    if(-not $stat2.StartsWith($appPid+' (') -or $birth2 -ne $birth){throw 'Owner changed'}
    return [pscustomobject]@{pid=$appPid;uid=10246;birth_ticks=$birth;original_inode=872191;lock_fds=$found}
}
function Assert-Quiescent([string]$Name){
    $q=Step $Name @('shell','pidof',$main) -AllowedExit @(0,1)
    if($q.exit -ne 1 -or $q.stdout.Trim() -ne '' -or (Get-Item -LiteralPath ($q.path -replace '\.stdout$','.stderr')).Length -ne 0){throw 'Expected absent Life OS process; no automatic stop or restart'}
}
try {
    Save-Json 'RUN_CONTEXT.json' @{source='9404e2e10849efa43314109b9b4255dad3beab5a';apk=$artifacts[$normalName];old_main=$expectedApk;protected_db=$expectedDb;prior_zip='44a10be40af7a05ee9ca2ff1d097045965c3113ec23b1e50a49ebf1cb88d7057';run=$run;prior_exit=255;scope='Verify post-crash bytes before normal update, then one normal start. No instrumentation, mutation replay or removal.'}
    $phase='isolated_adb'
    Start-LifeOsServer
    $phase='preflight'
    $devices=(Step 'devices' @('devices','-l')).stdout
    $target=Select-AuthorizedTarget $devices
    $control.serial=$target.serial
    Save-Json 'AUTHORIZED_TARGET_SELECTION.json' @{serial_sha256=$expectedSerial;state=$target.state;selection='exactly one matching authorized identity; all subsequent commands use -s; unrelated entries untouched'}
    foreach($row in @(@('model','ro.product.model','ASUS_AI2302'),@('api','ro.build.version.sdk','35'),@('abi','ro.product.cpu.abi','arm64-v8a'))){if((Step $row[0] @('shell','getprop',$row[1])).stdout.Trim() -ne $row[2]){throw 'Device differs'}}
    if((Step 'user' @('shell','am','get-current-user')).stdout.Trim() -ne '0'){throw 'Wrong user/profile'}
    $users=(Step 'users' @('shell','pm','list','users')).stdout
    if([regex]::Matches($users,'UserInfo\{').Count -ne 1 -or $users -notmatch 'UserInfo\{0:'){throw 'Unexpected user/profile inventory'}
    foreach($x in @(@($main,$expectedApk),@($proof,'19b9e93f9be29a68c25c396d6beddc4b0a6143f31ad0e9a4932b5ecca25434de'),@($runner,'91c795f3b936a2992cdfb4e76affff4d492d55f60a4d9ecff66ebc618cc1e9d5'))){if((Installed-Hash ('before-'+$x[0]) $x[0]) -ne $x[1]){throw 'Installed source differs; no update/re-entry'}}
    if((Step 'main-uid' @('shell','run-as',$main,'id','-u')).stdout.Trim() -ne '10246'){throw 'Main UID differs'}
    if((Step 'proof-uid' @('shell','run-as',$proof,'id','-u')).stdout.Trim() -ne '10332'){throw 'Proof UID differs'}
    if((Step 'main-root' @('shell','run-as',$main,'pwd')).stdout.Trim() -ne '/data/user/0/com.lifeos.review.v15.a'){throw 'Main native root differs'}
    $rootNames=(Step 'main-base-names' @('shell','run-as',$main,'ls','-A','.')).stdout -split '\r?\n' | Where-Object {$_ -ne ''}
    foreach($n in $rootNames){if($n -cnotin @('app_textures','app_webview','cache','code_cache','files','no_backup','shared_prefs','v15-a')){throw 'Unknown native base material'}}
    $phase='post_crash_preservation'
    Assert-Quiescent 'before-pid'
    Capture-Main 'post-crash' -RequireBaseline
    Assert-Quiescent 'confirm-before-pid'
    if((Step 'confirm-current-user' @('shell','am','get-current-user')).stdout.Trim() -ne '0'){throw 'Profile changed'}
    if((Installed-Hash 'confirm-diagnostic' $main) -cne $expectedApk){throw 'Source changed'}
    $phase='same_signer_update'
    $installAttempted=$true
    $local=(Resolve-Path -LiteralPath (Join-Path $ApkDirectory $normalName)).Path
    $install=Step 'update-normal-once' @('install','-r','--user','0',$local) -Timeout 120000
    if($install.stdout -notmatch '(?m)^Success\s*$'){throw 'Update not confirmed; never retry automatically'}
    if((Installed-Hash 'normal-installed' $main) -cne $artifacts[$normalName]){throw 'Updated APK mismatch'}
    $details=(Step 'normal-package' @('shell','dumpsys','package',$main)).stdout
    if($details -notmatch '(?m)^\s*versionCode=16(?:\s|$)' -or $details -notmatch '(?m)^\s*versionName=0\.3\.15\s*$'){throw 'Unexpected normal version'}
    if((Step 'normal-uid' @('shell','run-as',$main,'id','-u')).stdout.Trim() -ne '10246'){throw 'UID changed'}
    if((Step 'normal-root' @('shell','run-as',$main,'pwd')).stdout.Trim() -ne '/data/user/0/com.lifeos.review.v15.a'){throw 'Root changed'}
    $mainUpdated=$true
    $phase='before_normal_launch'
    Assert-Quiescent 'after-install-pid'
    Capture-Main 'normal-prelaunch' -RequireBaseline
    Assert-Quiescent 'confirm-prelaunch-pid'
    if((Step 'launch-user' @('shell','am','get-current-user')).stdout.Trim() -ne '0'){throw 'Profile changed'}
    $phase='normal_launch'
    $startAttempted=$true
    $launch=Step 'normal-start-once' @('shell','am','start','-W','--user','0','-n',($main+'/.MainActivity')) -Timeout 60000
    if($launch.stdout -notmatch '(?m)^Status:\s*ok\s*$' -or $launch.stdout -match '(?im)^\s*(Error|Warning):'){throw 'Ambiguous launch; no retry'}
    Start-Sleep -Seconds 5
    $first=Read-NormalOwner 'normal-started'
    Capture-Main 'normal-running' -RequireBaseline
    $second=Read-NormalOwner 'normal-confirm'
    if($first.pid -ne $second.pid -or $first.birth_ticks -ne $second.birth_ticks){throw 'Process changed during readback'}
    if((Installed-Hash 'normal-final' $main) -cne $artifacts[$normalName]){throw 'Normal APK drift'}
    $phase='captured_pending_independent_readback'
    Save-Json 'SUMMARY.json' @{phase=$phase;run=$run;main_updated=$mainUpdated;normal_apk=$artifacts[$normalName];db_sha256=$expectedDb;owner_before=$first;owner_after=$second;prior_instrumentation_exit=255;prior_finish='crash retained';manual_ui='pending separate observation';starts=1;instrumentations=0;clear_uninstall=0;workflow_mutations=0;windows_canonical='not_run';pixel7='not_run'}
} catch {
    $failed=$true
    Save-Json 'STOP.json' @{phase=$phase;run=$run;error=$_.ToString();install_attempted=$installAttempted;main_update_verified=$mainUpdated;start_attempted=$startAttempted;instruction='Preserve files. No retries, clears or downgrades.'}
    Write-Host $_.ToString()
    if($startAttempted -and $control.started -and -not $control.server.HasExited){
        try{
            $null=Step 'normal-exit-info' @('shell','dumpsys','activity','exit-info',$main)
            $null=Step 'normal-logcat' @('logcat','-d','-b','main','-b','crash','-v','threadtime','--uid=10246')
        }catch{Save-Json 'MISSING_LOGS.json' @{error=$_.ToString()}}
    }
} finally {
    try { Close-LifeOsServer } catch {
        $failed=$true
        Save-Json 'SERVER_STOP.json' @{error=$_.ToString();instruction='Preserve evidence; do not retry or kill any process'}
        Write-Host $_.ToString()
    }
    $rows=@(Get-ChildItem -LiteralPath $dir -File -Recurse | Sort-Object FullName | ForEach-Object {[ordered]@{path=$_.FullName.Substring($dir.Length+1);bytes=$_.Length;sha256=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}})
    Save-Json 'FILE_HASHES.json' $rows
    $zip=$dir+'.zip';Compress-Archive -LiteralPath $dir -DestinationPath $zip -CompressionLevel Optimal
    $digest=(Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant();[IO.File]::WriteAllText($zip+'.sha256',($digest+'  '+[IO.Path]::GetFileName($zip)+[Environment]::NewLine),$utf8)
    Write-Host ('Evidence ZIP: '+$zip);Write-Host ('SHA-256: '+$digest);Write-Host 'Stop; return ZIP and SUMMARY/STOP. Do not rerun.'
}
if($failed){throw 'Normal update stopped; return evidence. Do not rerun.'}
