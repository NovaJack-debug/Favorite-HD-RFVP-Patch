param([byte[]]$Bytes,[string]$GameName)
$games=@{
 WhiteEternity=@(0x70e79,0x55b81,0x55d2c,0x55d94,0x55e28,0x55eb7,0x55fb9,0x56056,0x56111,0x561c9,0x9d769)
 AstralAirFinale=@(0x81e1c,0x6c515,0x6c780,0x6c7e9,0x6c87e,0x6c90e,0x6ca11,0x6caaf,0x6cb6b,0x6cc24,0xbb6e0)
}
if(!$games.ContainsKey($GameName)){return ,$Bytes}
$renderer,$sites=$games[$GameName]
if([BitConverter]::ToString($Bytes,$renderer,5) -ne '01-0E-11-10-F1'){throw 'Unknown AstralAir renderer.'}
foreach($site in $sites){
 if($Bytes[$site] -ne 2 -or [BitConverter]::ToInt32($Bytes,$site+1) -ne $renderer -or
    [BitConverter]::ToString($Bytes,$site-21,4) -ne '0C-00-0C-01'){
    throw 'Unknown AstralAir album call.'
 }
}
# 14 parameters. Argument 5 selects ordinary (1) instead of close-up (0).
foreach($site in $sites){$Bytes[$site-20]=1}
return ,$Bytes
