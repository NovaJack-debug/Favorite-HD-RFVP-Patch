param([byte[]]$Bytes, [string]$GameName)
# These offsets address original HD opcodes, which the staging step preserves.
$profiles=@{
 WhiteEternity=@(0x415cd,0xa7ab1,0xaaca8)
 AstralAirFinale=@(0x5a85f,0xc5c47,0xc8dee)
 Hoshimemo_HD=@(0x37c4d,0x87d91,0x8b11e)
 HoshimemoEH_HD=@(0x42917,0x8d913,0x90c8a)
 irohika=@(0x2cb4c,0x8143d,0x845dd)
 akaseka=@(0x37bb3,0x81c86,0x84e25)
 iroseka=@(0x23fca,0x70e35,0x73fd5)
}
if(!$profiles.ContainsKey($GameName)){return ,$Bytes}
$exit,$current,$list=$profiles[$GameName]
function Match-Bytes([int]$offset,[byte[]]$pattern){
 if($offset -lt 0 -or $offset+$pattern.Length -gt $Bytes.Length){return $false}
 for($i=0;$i -lt $pattern.Length;$i++){if($Bytes[$offset+$i] -ne $pattern[$i]){return $false}}
 return $true
}
if(!(Match-Bytes $exit @(12,0,3,132,0,4,4)) -or
   !(Match-Bytes $current @(3,115,0,20,3,116,0,20,3,123,0)) -or
   !(Match-Bytes $list @(3,116,0,20,22,1))){throw 'HD script revision does not match the menu/exit adapter.'}
# Restrict layout changes to the current face label and the ten sample rows.
foreach($entry in @(@(($current-180),$current,18),@(($list+32),($list+220),16))){
 $start,$end,$size=$entry
 $sizes=@();$gaps=@()
 for($i=$start;$i -lt $end;$i++){
    if((Match-Bytes $i @(8,3,126,0)) -and $Bytes[$i-2] -eq 12){$sizes+=($i-1)}
    if(Match-Bytes $i @(12,5,3,128,0)){$gaps+=($i+1)}
 }
 if($sizes.Count -ne 1 -or $gaps.Count -ne 1){throw 'Unexpected font picker layout.'}
 $Bytes[$sizes[0]]=$size
 $Bytes[$gaps[0]]=0
}
# The original final fade ends with ThreadExit(0). RFVP closes its window
# only when a context registered with ExitMode(3) has finished.
$table=[BitConverter]::ToInt32($Bytes,0)
[byte[]]$shutdown=12,3,3,17,0,12,0,3,132,0,8,3,132,0,4
$result=New-Object byte[] ($Bytes.Length+$shutdown.Length)
[Array]::Copy($Bytes,$result,$table)
$shutdown.CopyTo($result,$table)
[Array]::Copy($Bytes,$table,$result,$table+$shutdown.Length,$Bytes.Length-$table)
[BitConverter]::GetBytes([int]($table+$shutdown.Length)).CopyTo($result,0)
$result[$exit]=6
[BitConverter]::GetBytes([int]$table).CopyTo($result,$exit+1)
return ,$result

