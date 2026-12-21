param([byte[]]$Bytes,$Gallery)
$ErrorActionPreference='Stop'
# Album mode 6 enters here after the shared mode switch has cleared graph 2503.
# Preserve the original setup call, then bind a transparent, unrendered marker.
$entry=[int]$Gallery.Entry
$target=if($Gallery.Target){[int]$Gallery.Target}else{0x8d1d3}
if($entry -ne [int]$Gallery.Signature+18 -or
   [BitConverter]::ToString($Bytes,[int]$Gallery.Signature,19) -ne '01-00-00-0B-C4-09-0E-09-61-5F-6D-61-73-5F-70-31-00-08-02' -or
   [BitConverter]::ToInt32($Bytes,$entry+1) -ne $target){
    throw 'Unsupported EH standing-art mode initializer.'
}
$path=[Text.Encoding]::ASCII.GetBytes("graph/a_bus_s1"+[char]0)
[byte[]]$code=$Bytes[$entry..($entry+4)] + @(11,199,9,14,$path.Length) + $path + @(3,22,0,6) + [BitConverter]::GetBytes([int]($entry+5))
$table=[BitConverter]::ToInt32($Bytes,0)
$result=New-Object byte[] ($Bytes.Length+$code.Length)
[Array]::Copy($Bytes,$result,$table)
$code.CopyTo($result,$table)
[Array]::Copy($Bytes,$table,$result,$table+$code.Length,$Bytes.Length-$table)
[BitConverter]::GetBytes([int]($table+$code.Length)).CopyTo($result,0)
$result[$entry]=6
[BitConverter]::GetBytes([int]$table).CopyTo($result,$entry+1)
return ,$result
