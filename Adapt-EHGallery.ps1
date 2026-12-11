param([byte[]]$Bytes, [string]$Destination)
$ErrorActionPreference='Stop'
# Album mode 6 enters here after the shared mode switch has cleared graph 2503.
# Preserve the original setup call, then bind a transparent, unrendered marker.
$entry=0x83cb8
if([BitConverter]::ToString($Bytes,0x83ca6,23) -ne '01-00-00-0B-C4-09-0E-09-61-5F-6D-61-73-5F-70-31-00-08-02-D3-D1-08-00'){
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
$marker=Join-Path $Destination 'graph/a_bus_s1'
[void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($marker))
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'eh-gallery-marker.nvsg') -Destination $marker -Force
return ,$result
