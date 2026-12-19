param(
    [Parameter(Mandatory)][string]$Source,
    [Parameter(Mandatory)][string]$Game,
    [Parameter(Mandatory)][string]$Destination
)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/Import-Pack.ps1"
$full=(Resolve-Path -LiteralPath (Join-Path $Source 'graph_vis1.bin')).Path
$base=(Resolve-Path -LiteralPath (Join-Path $Game 'graph_vis1.bin')).Path
if((Get-FileHash -LiteralPath $full).Hash -ne 'FE0406137D91BD6EBB69C849A7EBC86C18F204F0CF0FEDB9F27E0F4BBA63DE70' -or
   (Get-FileHash -LiteralPath $base).Hash -ne '7888AFD280F5E412CB9EE0CD69AFC4885FF7AB2E5A9E1A4188A33AC691819341'){
    throw 'Unsupported HD source or Steam build'
}
$keys=@(Get-Content -LiteralPath "$PSScriptRoot/Index.txt" -Encoding UTF8)
$sd=@(Import-Csv -LiteralPath "$PSScriptRoot/SD.csv")
if($keys.Count -ne 244 -or $sd.Count -ne 244 -or (Compare-Object $keys $sd.Entry)){
    throw 'Incorrect resource manifest'
}
function Get-EntryHash($Reader,$Entry){
    $Reader.BaseStream.Position=$Entry[0]
    $bytes=$Reader.ReadBytes($Entry[1])
    if($bytes.Length -ne $Entry[1] -or $bytes.Length -lt 24 -or
        [Text.Encoding]::ASCII.GetString($bytes,0,4) -cne 'hzc1' -or
        [Text.Encoding]::ASCII.GetString($bytes,12,4) -cne 'NVSG' -or
        [BitConverter]::ToUInt16($bytes,20) -ne 3840 -or [BitConverter]::ToUInt16($bytes,22) -ne 2160){
        throw 'Invalid HD entry'
    }
    return [BitConverter]::ToString($sha.ComputeHash($bytes)).Replace('-','')
}
$sha=[Security.Cryptography.SHA256]::Create()
$src=[IO.BinaryReader]::new([IO.File]::OpenRead($full))
try{
    $all=Get-PackIndex $src
    $steam=[IO.BinaryReader]::new([IO.File]::OpenRead($base))
    try{
        $installed=Get-PackIndex $steam
        $missing=@($all.Keys | Where-Object {!$installed.ContainsKey($_)})
        if($installed.Count -ne 88 -or $all.Count -ne 332 -or (Compare-Object $keys $missing)){
            throw 'Manifest does not match the exact HD difference'
        }
        foreach($key in $installed.Keys){
            if((Get-EntryHash $src $all[$key]) -ne (Get-EntryHash $steam $installed[$key])){
                throw 'Shared resource differs'
            }
        }
    }finally{$steam.Dispose()}
    $records=foreach($key in $keys){
        [pscustomobject]@{Entry=$key;Bytes=$all[$key][1];SHA256=(Get-EntryHash $src $all[$key])}
    }
}finally{$src.Dispose();$sha.Dispose()}
$target=[IO.Path]::GetFullPath($Destination)
Import-LocalPack $full $target $records
[pscustomobject]@{SharedSkipped=$installed.Count;Packed=$records.Count;Bytes=(Get-Item -LiteralPath $target).Length;SHA256=(Get-FileHash -LiteralPath $target).Hash}
