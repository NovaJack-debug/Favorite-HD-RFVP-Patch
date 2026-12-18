param([byte[]]$Bytes,$Gallery)
$renderer=[int]$Gallery.Renderer
$sites=[int[]]$Gallery.Sites
$table=[BitConverter]::ToInt32($Bytes,0)
if([BitConverter]::ToString($Bytes,$renderer,5) -ne '01-0D-10-10-F2'){throw 'Unknown trilogy portrait routine.'}
foreach($site in $sites){
    if($Bytes[$site] -ne 2 -or [BitConverter]::ToInt32($Bytes,$site+1) -ne $renderer -or [BitConverter]::ToString($Bytes,$site-20,4) -ne '0C-00-0C-01'){
        throw 'Unknown trilogy album portrait call.'
    }
}
# Argument five selects the distance for both the body and its expression sheet.
# At each album call it is the signed byte immediately following PushI8.
foreach($site in $sites){$Bytes[$site-19]=1}
return ,$Bytes
