param([byte[]]$Bytes,$Menu,[bool]$Fonts)
$exit,$current,$list=[int]$Menu.Exit,[int]$Menu.Current,[int]$Menu.List
function Match-Bytes([int]$offset,[byte[]]$pattern){
 if($offset -lt 0 -or $offset+$pattern.Length -gt $Bytes.Length){return $false}
 for($i=0;$i -lt $pattern.Length;$i++){if($Bytes[$offset+$i] -ne $pattern[$i]){return $false}}
 return $true
}
if(!(Match-Bytes $exit @(12,0,3,132,0,4,4)) -or
   !(Match-Bytes $current @(3,115,0,20,3,116,0,20,3,123,0)) -or
   !(Match-Bytes $list @(3,116,0,20,22,1))){throw 'HD script revision does not match the menu/exit adapter.'}
if($Fonts){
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
