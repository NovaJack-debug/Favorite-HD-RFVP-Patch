# Point this test at two local HCBs from the same edition. Only a temporary
# companion is created. The player runs in preflight mode, without starting a game.
param(
    [Parameter(Mandatory=$true)][string]$PatchPath,
    [Parameter(Mandatory=$true)][string]$Original,
    [Parameter(Mandatory=$true)][string]$Patched
)
$ErrorActionPreference='Stop'
$root=(Get-Item -LiteralPath $PatchPath).FullName
. "$root/Check-Startup.ps1"
Test-FavoriteFiles $root @('Prepare-Rewind.ps1','FVP-Player.exe','Legacy-Rewind.json')
$probe="$root/Prepare-Rewind.ps1"
$source=(Get-Item -LiteralPath $Original).FullName
$variant=(Get-Item -LiteralPath $Patched).FullName
$sha=(Get-FileHash -LiteralPath $source).Hash
$raw=[IO.File]::ReadAllBytes($source)
$bytes=[IO.File]::ReadAllBytes($variant)
$hash=(Get-FileHash -LiteralPath $variant).Hash
$plain=& $probe $raw -PlanOnly
if($plain.Strategy -ne 'plain' -or $plain.Wire -or $plain.Original -ne $sha){throw 'Ordinary HCB changed'}
$auto=& $probe $bytes -PlanOnly
if($auto.Strategy -ne 'dynamic' -or $auto.Original -ne $sha){throw 'Dynamic binding mismatch'}
$plan=$auto.Wire|ConvertFrom-Json
if($plan.end-$plan.start -ne $bytes.Length-$raw.Length){throw 'Wrong injected interval'}
$edits=@()
$targets=@()
$proof=[Collections.Generic.List[byte]]::new()
foreach($edit in $plan.edits){
    $pos=[int]$edit[0]
    if($bytes[$pos] -ne 6 -or $auto.Bytes[$pos] -ne 6){throw 'A hook was rewritten'}
    $hex=[BitConverter]::ToString($raw,$pos,$edit[1].Count).Replace('-','')
    $edits+=,@($pos,$hex)
    $targets+=,@($pos,[BitConverter]::ToUInt32($bytes,$pos+1))
    $proof.AddRange([BitConverter]::GetBytes($pos))
    $proof.Add([byte]$edit[1].Count)
    $proof.AddRange([byte[]]$edit[1])
}
$desc=[ordered]@{schema='rfvp-rewind/1';hash=$hash;original=$sha;size=$raw.Length
                 start=$plan.start;length=($plan.end-$plan.start);edits=$edits}
$path=Join-Path ([IO.Path]::GetTempPath()) ("rewind-"+[guid]::NewGuid().ToString('N')+".hcb")
$map="$path.rfvp-rewind.json"
try{
    [IO.File]::WriteAllText($map,($desc|ConvertTo-Json -Compress -Depth 6),[Text.Encoding]::ASCII)
    $meta=& $probe $bytes -ScriptPath $path -PlanOnly
    if($meta.Strategy -ne 'metadata' -or $meta.Original -ne $sha -or $meta.Ignored){throw 'Map not accepted'}
    $desc.schema='rfvp-rewind/2'
    $desc.implementation=@{id='fixture';version='1.06'}
    $desc.targets=$targets
    $hasher=[Security.Cryptography.SHA256]::Create()
    try {
        $desc.native_sha256=[BitConverter]::ToString($hasher.ComputeHash($proof.ToArray())).Replace('-','').ToLowerInvariant()
        $desc.block_sha256=[BitConverter]::ToString($hasher.ComputeHash($bytes,$desc.start,$desc.length)).Replace('-','').ToLowerInvariant()
    }finally{$hasher.Dispose()}
    [IO.File]::WriteAllText($map,($desc|ConvertTo-Json -Compress -Depth 6),[Text.Encoding]::ASCII)
    $v2=& $probe $bytes -ScriptPath $path -PlanOnly
    if($v2.Ignored -or $v2.Wire -cne $meta.Wire){throw 'V2 changed the verified plan'}
    $invalid=@('broken',('x'*16385))
    foreach($key in @('native_sha256','block_sha256','original','schema')){
        $backup=$desc[$key]
        $desc[$key]='0'*64
        $invalid+=($desc|ConvertTo-Json -Compress -Depth 6)
        $desc[$key]=$backup
    }
    $desc.targets[0][1]++
    $invalid+=($desc|ConvertTo-Json -Compress -Depth 6)
    foreach($bad in $invalid){
        [IO.File]::WriteAllText($map,$bad,[Text.Encoding]::ASCII)
        $fallback=& $probe $bytes -ScriptPath $path -PlanOnly
        if(!$fallback.Ignored -or $fallback.Wire -cne $auto.Wire){throw 'Invalid map affected routing'}
    }
    $bad=$bytes.Clone()
    $bad[[int]$plan.edits[0][0]]=0
    try{
        $null=& $probe $bad -PlanOnly
        throw 'Broken hook accepted'
    }catch{if(!$_.Exception.Message.StartsWith('[E207]')){throw}}
    if((Get-FileHash -LiteralPath $variant).Hash -ne $hash -or (Get-FileHash -LiteralPath $source).Hash -ne $sha){
        throw 'On-disk HCB changed'
    }
    Write-Output "Rewind routing OK | $($edits.Count) hooks | plain, dynamic, v1, v2, rejected maps, E207"
}finally{[IO.File]::Delete($map)}
