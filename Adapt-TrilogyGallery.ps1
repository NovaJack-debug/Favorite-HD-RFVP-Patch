param([byte[]]$Bytes,[string]$GameName)
# The ten calls per title are the official album's entry and redraw paths.
$profiles=@{
    iroseka=@(0x474ad,0x34507,0x34774,0x347db,0x3486e,0x348fc,0x349fd,0x34a99,0x34b50,0x34c07,0x672ac)
    irohika=@(0x51a17,0x3e6fd,0x3e989,0x3ea0f,0x3eaa2,0x3eb30,0x3ec31,0x3eccd,0x3eda3,0x3ee79,0x778b4)
    akaseka=@(0x56de5,0x43e96,0x4411e,0x441a4,0x44237,0x442c5,0x443c6,0x44462,0x44538,0x4460e,0x78045)
}
if(!$profiles.ContainsKey($GameName)){return ,$Bytes}
$renderer,$sites=$profiles[$GameName]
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