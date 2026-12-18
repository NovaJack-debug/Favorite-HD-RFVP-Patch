param([byte[]]$Bytes,$Gallery)
$renderer=[int]$Gallery.Renderer
$sites=[int[]]$Gallery.Sites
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
