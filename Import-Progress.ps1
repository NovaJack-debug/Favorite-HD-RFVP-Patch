param([string]$Source,[string]$Destination,[string]$Hcb)
$ErrorActionPreference='Stop'
$native=[IO.File]::ReadAllBytes((Join-Path $Source 'save/save.bin'))
$code=[IO.File]::ReadAllBytes($Hcb)
$desc=[BitConverter]::ToInt32($code,0)
$first=[BitConverter]::ToUInt16($code,$desc+4)
$count=[BitConverter]::ToUInt16($code,$desc+6)
$settings=8*$count
$flags=$settings+20
$bitmap=$flags+256
$font=$bitmap+1048576
if($native.Length -lt $font+6 -or $font+6+[BitConverter]::ToUInt16($native,$font+4) -ne $native.Length){ throw 'Unsupported native global save layout.' }
$buffer=New-Object IO.MemoryStream
$w=New-Object IO.BinaryWriter($buffer)
$w.Write([uint16]1)
$w.Write($first)
$w.Write($count)
$w.Write([uint64]$count)
for($i=0;$i -lt $count;$i++) {
    $type=$native[8*$i]
    if($type -gt 3){throw 'Unsupported native global variable type.'}
    $w.Write([uint32]$type)
    if($type -ge 2){$w.Write($native,8*$i+4,4)}
}
$w.Write([uint64]256)
for($i=0;$i -lt 256;$i++){ $w.Write([byte]$i);$w.Write($native[$flags+$i]) }
$w.Write([uint64]262144)
$w.Write($native,$bitmap,1048576)
$w.Write($native,$settings+12,8)
$w.Write([uint32]0)
$w.Write([int32]0)
$w.Write([bool]$false)
$w.Write([bool]$false)
# Start on an enumerated face. The official settings menu can subsequently change it.
$w.Write([int32]0)
$family=[Text.Encoding]::UTF8.GetBytes('Microsoft YaHei')
$w.Write([uint64]$family.Length)
$w.Write($family)
$w.Write([uint32]$buffer.Length)
$w.Write([Text.Encoding]::ASCII.GetBytes('RFVG'))
$target=Join-Path $Destination 'save/rfvp_global.bin'
[void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($target))
$out=[IO.File]::Open($target,[IO.FileMode]::CreateNew)
try{$buffer.WriteTo($out)}finally{$out.Dispose();$w.Dispose();$buffer.Dispose()}
