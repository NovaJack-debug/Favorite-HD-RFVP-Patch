param(
    [Parameter(Mandatory)][string]$Source,
    [Parameter(Mandatory)][string]$Destination
)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/Import-Pack.ps1"
$path=(Resolve-Path -LiteralPath (Join-Path $Source 'graph.bin')).Path
if((Get-FileHash -LiteralPath $path).Hash -ne '0E67C173860C7B3BABB0FCFF1BD530CCAF23B61D1262FDDA34231B06912DC63A'){
    throw 'Unsupported HD album source'
}
$keys=@('a_top_p1') + @(1..7 | ForEach-Object { "a_mem_cp$_" })
$reader=[IO.BinaryReader]::new([IO.File]::OpenRead($path))
$sha=[Security.Cryptography.SHA256]::Create()
try{
    $index=Get-PackIndex $reader
    $records=foreach($key in $keys){
        if(!$index.ContainsKey($key)){throw "Missing $key"}
        $offset,$length=$index[$key]
        $reader.BaseStream.Position=$offset
        $raw=$reader.ReadBytes($length)
        $hash=[BitConverter]::ToString($sha.ComputeHash($raw)).Replace('-','')
        [pscustomobject]@{Entry=$key;Bytes=$length;SHA256=$hash}
    }
}finally{$reader.Dispose();$sha.Dispose()}
$target=[IO.Path]::GetFullPath($Destination)
Import-LocalPack $path $target $records
Get-FileHash -LiteralPath $target
