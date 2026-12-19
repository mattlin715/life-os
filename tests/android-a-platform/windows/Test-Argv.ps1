[CmdletBinding()]
param([Parameter(Mandatory=$true)][string]$ControllerPath,
      [Parameter(Mandatory=$true)][string]$EchoExecutable,
      [Parameter(Mandatory=$true)][string]$EvidenceDirectory)
$ErrorActionPreference='Stop'
Set-StrictMode -Version 2
$null=New-Item -ItemType Directory -Path $EvidenceDirectory
$utf8=[Text.UTF8Encoding]::new($false)
$adb=(Resolve-Path -LiteralPath $EchoExecutable).Path
$control=@{counter=0;serial='synthetic-device'}
$approvedInstallPaths=@{}
$tokens=$null;$parseErrors=$null
$ast=[Management.Automation.Language.Parser]::ParseFile($ControllerPath,[ref]$tokens,[ref]$parseErrors)
if($parseErrors.Count){throw 'Controller parse failure'}
# Load only the repository's process wrapper and formatter, never its top-level device flow.
foreach($name in @('Save-Json','Format-LifeOsAdbArguments','Step')) {
    $definition=@($ast.FindAll({param($node) $node -is [Management.Automation.Language.FunctionDefinitionAst]},$false) | Where-Object {$_.Name -ceq $name})
    if($definition.Count -eq 1){Invoke-Expression $definition[0].Extent.Text}
    elseif($name -ne 'Format-LifeOsAdbArguments'){throw "Missing isolated function $name"}
}
$driveRoot=Join-Path $EvidenceDirectory 'drive-D'
$null=New-Item -ItemType Directory -Path $driveRoot
if(Get-PSDrive -Name D -ErrorAction SilentlyContinue){throw 'The inert test requires unused synthetic D drive'}
$null=New-PSDrive -Name D -PSProvider FileSystem -Root $driveRoot
$paths=@('D:\Lin\Project\LifeOS-B1B2\proof.apk','D:\Lin\Project\Life OS 測試\runner.apk',(Join-Path $EvidenceDirectory 'unix space/proof.apk'))
foreach($path in $paths){
    $null=New-Item -ItemType Directory -Force -Path (Split-Path -Parent $path)
    Set-Content -LiteralPath $path -Value 'inert local fixture, not an APK' -Encoding UTF8
    $approvedInstallPaths[$path]=(Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
}
$cases=@(
    @{name='windows_absolute';cmd=@('install','-t','--user','0',$paths[0]);allowed=$true},
    @{name='windows_spaces_unicode';cmd=@('install','-t','--user','0',$paths[1]);allowed=$true},
    @{name='unix_spaces';cmd=@('install','-t','--user','0',$paths[2]);allowed=$true},
    @{name='unapproved_windows';cmd=@('install','-t','--user','0','D:\Other\unknown.apk');allowed=$false},
    @{name='remote_backslash';cmd=@('shell','cat',$paths[0]);allowed=$false},
    @{name='wrong_install_flags';cmd=@('install','-r','--user','0',$paths[0]);allowed=$false},
    @{name='wrong_user';cmd=@('install','-t','--user','10',$paths[0]);allowed=$false},
    @{name='remote_metacharacter';cmd=@('shell','cat','x;echo');allowed=$false},
    @{name='normal_remote';cmd=@('shell','run-as','com.lifeos.review.v15.a','pwd');allowed=$true}
)
$quote='D:\Lin\bad"quoted.apk';$newline="D:\Lin\bad`nname.apk"
$approvedInstallPaths[$quote]='0'*64;$approvedInstallPaths[$newline]='0'*64
$cases+=@(@{name='local_quote';cmd=@('install','-t','--user','0',$quote);allowed=$false},@{name='local_newline';cmd=@('install','-t','--user','0',$newline);allowed=$false})
$results=@()
foreach($case in $cases){
    $dir=Join-Path $EvidenceDirectory $case.name;$null=New-Item -ItemType Directory -Path $dir
    $outcome='rejected';$errorText=$null;$exit=$null;$actual=$null;$matches=$false
    try{
        $r=Step $case.name $case.cmd
        $exit=$r.exit;$outcome='dispatched_to_inert_echo'
        $actual=@(ConvertFrom-Json $r.stdout)
        $expected=@('-s','synthetic-device')+$case.cmd
        $matches=($actual.Count -eq $expected.Count)
        if($matches){for($i=0;$i -lt $actual.Count;$i++){if($actual[$i] -cne $expected[$i]){$matches=$false}}}
    }catch{$errorText=$_.ToString()}
    $launchRecords=@(Get-ChildItem -LiteralPath $dir -Filter '*.result.json' -File)
    $dispatched=$launchRecords.Count -gt 0
    $ok=if($case.allowed){$outcome -eq 'dispatched_to_inert_echo' -and $exit -eq 0 -and $matches}else{$outcome -eq 'rejected' -and -not $dispatched}
    $row=[ordered]@{case=$case.name;expected_allowed=$case.allowed;outcome=$outcome;actual_exit=$exit;argv_exact=$matches;error=$errorText;passed=$ok;actual_device_commands=0}
    Save-Json 'ASSERTION.json' $row;$results+=$row
    Write-Host ($case.name+' passed='+$ok+' outcome='+$outcome)
}
# Rehash immediately before dispatch must catch an approved file that changed.
$dir=Join-Path $EvidenceDirectory 'local_bytes_drift';$null=New-Item -ItemType Directory -Path $dir
Add-Content -LiteralPath $paths[0] -Value 'changed synthetic fixture'
$driftRefused=$false;$driftError=$null
try{$null=Step 'local_bytes_drift' @('install','-t','--user','0',$paths[0])}catch{$driftError=$_.ToString();$driftRefused=($driftError -match 'Local APK bytes changed')}
$drift=[ordered]@{case='local_bytes_drift';expected_allowed=$false;passed=$driftRefused;error=$driftError;actual_device_commands=0};Save-Json 'ASSERTION.json' $drift;$results+=$drift
$dir=$EvidenceDirectory
Save-Json 'RESULTS.json' ([ordered]@{scope='Linux PowerShell, Windows-shaped paths through synthetic PSDrive and inert argv echo; not Windows ADB/canonical/device verification';cases=$results;passed=@($results|Where-Object {$_.passed}).Count;total=$results.Count;actual_device_commands=0})
Remove-PSDrive -Name D
if(@($results|Where-Object {-not $_.passed}).Count){exit 1}
