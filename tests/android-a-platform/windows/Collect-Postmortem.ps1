[CmdletBinding()]
param([string]$AdbPath='D:\Lin\Project\platform-tools\adb.exe',[string]$EvidenceParent='D:\Lin\Project')
$ErrorActionPreference='Stop'
Set-StrictMode -Version 2
$adb=(Resolve-Path -LiteralPath $AdbPath).Path
$utf8=[Text.UTF8Encoding]::new($false)
$main='com.lifeos.review.v15.a'
$proof='com.lifeos.review.v15.a.b1b2'
$runner='com.lifeos.review.v15.a.b1b2.runner'
$approvedInstallPaths=@{}
$control=@{counter=0;serial=$null}
$run='b1b2-postmortem-'+[DateTimeOffset]::UtcNow.ToString('yyyyMMddTHHmmss')+'-'+[Guid]::NewGuid().ToString('N').Substring(0,8)
$dir=Join-Path $EvidenceParent ('life-os-'+$run)
if(Test-Path -LiteralPath $dir){throw 'Existing capture; do not overwrite.'}
$null=New-Item -ItemType Directory -Path $dir
$failed=$false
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
    return [pscustomobject]@{stdout=$text;stderr=[IO.File]::ReadAllText($errPath,[Text.Encoding]::UTF8);path=$outPath;exit=$exit}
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

try {
    Save-Json 'CONTEXT.json' @{scope='Read-only postmortem only; no install/start/stop/instrument/clear/replay';previous_run='b1b2-20261216T152856-b40cc72e';main_historical_pid=31329;main_uid=10246;proof_historical_pid=30814;proof_uid=10332}
    $devices=(Step 'devices' @('devices','-l')).stdout
    $ready=@($devices -split '\r?\n' | Where-Object {$_ -match '^\S+\s+device\s'})
    if($ready.Count -ne 1){throw 'Need exactly one authorized device.'}
    $control.serial=($ready[0] -split '\s+')[0]
    if((Hash-Text $control.serial) -ne 'c22e1a96317995c13539ea0fa712a46a8dd34d8908ff762123de97e42b89fc8c'){throw 'Wrong authorized device.'}
    if((Step 'user' @('shell','am','get-current-user')).stdout.Trim() -ne '0'){throw 'Wrong user/profile.'}
    if((Step 'api' @('shell','getprop','ro.build.version.sdk')).stdout.Trim() -ne '35'){throw 'Wrong API.'}
    if((Step 'abi' @('shell','getprop','ro.product.cpu.abi')).stdout.Trim() -ne 'arm64-v8a'){throw 'Wrong ABI.'}
    if((Step 'main-uid' @('shell','run-as',$main,'id','-u')).stdout.Trim() -ne '10246'){throw 'Main UID changed.'}
    if((Step 'proof-uid' @('shell','run-as',$proof,'id','-u')).stdout.Trim() -ne '10332'){throw 'Proof UID changed.'}
    if((Installed-Hash 'main' $main) -ne '14fb9fbe8c81b9bf0a47da4ec8482138ed578b53fc8eed61443251f2e02076ca'){throw 'Main APK changed.'}
    if((Installed-Hash 'proof' $proof) -ne '0202482b020745aa045e872fa0647bf2ce48ed11d45f2cc74876fc06aea50875'){throw 'Proof APK changed.'}
    if((Installed-Hash 'runner' $runner) -ne '3f09cf0ca447c9f36beaa06d20238f5c73a29f1e7756ea9e18e7cb2a6a790e9a'){throw 'Runner APK changed.'}
    $null=Step 'device-time' @('shell','date','-u','+%Y-%m-%dT%H:%M:%SZ')
    $null=Step 'main-exit-info' @('shell','dumpsys','activity','exit-info',$main)
    $null=Step 'proof-exit-info' @('shell','dumpsys','activity','exit-info',$proof)
    $helpResult=Step 'logcat-capabilities' @('logcat','--help');$help=$helpResult.stdout+$helpResult.stderr
    if($help -notmatch '--uid' -or $help -notmatch '--pid'){throw 'Required scoped logcat filters unavailable; no broad fallback.'}
    $null=Step 'main-crash-log' @('logcat','-d','-b','main','-b','crash','-v','threadtime','--uid=10246','--pid=31329')
    $null=Step 'race-worker-log' @('logcat','-d','-b','main','-b','crash','-v','threadtime','--uid=10332','--pid=30814')
    $owner=Step 'main-current-pid' @('shell','pidof',$main) -AllowedExit @(0,1)
    $null=Step 'main-current-names' @('shell','run-as',$main,'ls','-A','v15-a')
    $paths=@('v15-a/.v15-a.lock','v15-a/v15-a-synthetic.db','v15-a/v15-a-fresh.receipt.json')
    $before=(Step 'main-current-hashes-before' (@('shell','run-as',$main,'sha256sum')+$paths)).stdout
    $identity=(Step 'main-current-identities-before' (@('shell','run-as',$main,'stat','-c','%d,%i,%u,%g,%a,%h,%s,%F,%n','.','v15-a')+$paths)).stdout
    if($owner.exit -ne 1 -or $owner.stdout.Trim() -ne ''){throw 'Main process already running; logs retained, no quiescent DB export or process stop.'}
    if((Step 'main-native-root' @('shell','run-as',$main,'pwd')).stdout.Trim() -ne '/data/user/0/com.lifeos.review.v15.a'){throw 'Unexpected native root.'}
    $expectedInodes=@{'v15-a/.v15-a.lock'='872191';'v15-a/v15-a-synthetic.db'='897004';'v15-a/v15-a-fresh.receipt.json'='509347'}
    $rows=@($identity -split '\r?\n' | Where-Object {$_ -ne ''})
    if($rows.Count -ne 5){throw 'Incomplete file identities; preserve.'}
    foreach($row in $rows){
        $fields=$row -split ','
        if($fields.Count -ne 9 -or $fields[2] -ne '10246' -or $fields[3] -ne '10246'){throw 'Unknown owner/identity; preserve.'}
        if($fields[8] -in @('.','v15-a')){
            if($fields[7] -ne 'directory' -or $fields[4] -ne '700'){throw 'Unknown private directory; preserve.'}
        }else{
            if(-not $expectedInodes.ContainsKey($fields[8]) -or $fields[0] -ne '65082' -or $fields[1] -ne $expectedInodes[$fields[8]] -or $fields[4] -ne '600' -or $fields[5] -ne '1' -or $fields[7] -notin @('regular file','regular empty file')){throw 'Native file changed identity/shape; preserve.'}
        }
    }
    $names=(Step 'main-names-for-export'  @('shell','run-as',$main,'ls','-A','v15-a')).stdout -split '\r?\n' | Where-Object {$_ -ne ''} | Sort-Object
    if(($names -join ',') -cne '.v15-a.lock,v15-a-fresh.receipt.json,v15-a-synthetic.db'){throw 'Unknown sidecar/material; preserve, do not open or repair.'}
    foreach($path in $paths){
        $r=Step ('current-export-'+[IO.Path]::GetFileName($path)) @('exec-out','run-as',$main,'cat',$path) -Binary
        $line=($before -split '\r?\n' | Where-Object {$_ -match ('\s+'+[regex]::Escape($path)+'$')})
        if($line -notmatch '^([a-fA-F0-9]{64})\s'){throw 'Incomplete native hash.'}
        if((Get-FileHash -LiteralPath $r.path -Algorithm SHA256).Hash.ToLowerInvariant() -ne $Matches[1].ToLowerInvariant()){throw 'Export differs from native bytes.'}
    }
    $after=(Step 'main-current-hashes-after' (@('shell','run-as',$main,'sha256sum')+$paths)).stdout
    $afterIdentity=(Step 'main-current-identities-after' (@('shell','run-as',$main,'stat','-c','%d,%i,%u,%g,%a,%h,%s,%F,%n','.','v15-a')+$paths)).stdout
    $ownerAfter=Step 'main-current-pid-after' @('shell','pidof',$main) -AllowedExit @(0,1)
    if($before -cne $after -or $identity -cne $afterIdentity -or $ownerAfter.exit -ne 1 -or $ownerAfter.stdout.Trim() -ne ''){throw 'Capture drift; preserve, do not claim stable snapshot.'}
    Save-Json 'SUMMARY.json' @{status='readonly_postmortem_captured';device_mutations=0;main_process_absent=$true;native_bytes_stable=$true;current_business_effects='pending offline comparison; no automatic replay';historical_logs='may be incomplete/rotated; absence is not proof of no crash'}
} catch {
    $failed=$true
    Save-Json 'STOP.json' @{error=$_.ToString();device_mutations=0;instruction='Preserve captured evidence and device state. No replay/start/stop/clear/install.'}
    Write-Host $_.ToString()
} finally {
    $rows=@(Get-ChildItem -LiteralPath $dir -File -Recurse | Sort-Object FullName | ForEach-Object {[ordered]@{path=$_.FullName.Substring($dir.Length+1);bytes=$_.Length;sha256=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}})
    Save-Json 'FILE_HASHES.json' $rows
    $zip=$dir+'.zip';Compress-Archive -LiteralPath $dir -DestinationPath $zip -CompressionLevel Optimal
    $digest=(Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
    [IO.File]::WriteAllText($zip+'.sha256',($digest+'  '+[IO.Path]::GetFileName($zip)+[Environment]::NewLine),$utf8)
    Write-Host ('Evidence ZIP: '+$zip);Write-Host ('SHA-256: '+$digest)
}
if($failed){throw 'Read-only capture stopped; return evidence. Do not restart or replay.'}
