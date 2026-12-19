param(
    [Parameter(Mandatory=$true)][string]$Game,
    [Parameter(Mandatory=$true)][string]$ChineseScript,
    [Parameter(Mandatory=$true)][string]$PatchPath
)
# Local integration test. Never run the player or write to the game, real
# launcher's cache, or Documents. The fixtures below are independent copies.
$ErrorActionPreference='Stop'
$launcher=Join-Path (Get-Item -LiteralPath $PatchPath).FullName 'Start-FVP.ps1'
$root=Join-Path ([IO.Path]::GetTempPath()) ('favorite steam '+[guid]::NewGuid().ToString('N'))
$hd=Join-Path $root 'Hoshimemo_HD.hcb'
$sd=Join-Path $root 'Memoria.hcb'
$pack=Join-Path $root 'graph.bin'
$cache=Join-Path $root 'Favorite-HD-Data/Steam-715580'
$source=Join-Path $Game 'Hoshimemo_HD.hcb'
$cnHash=(Get-FileHash -LiteralPath $ChineseScript).Hash
function Assert-SteamFailure([string]$Code,[string]$Mode='auto'){
    try{$null=& $launcher -Game $root -PrepareOnly -Encoding $Mode}
    catch{if($_.Exception.Message.StartsWith("[$Code]")){return};throw}
    throw "Expected $Code"
}
[void][IO.Directory]::CreateDirectory($root)
try{
    [IO.File]::WriteAllBytes($hd,[byte[]]@(0))
    [IO.File]::WriteAllBytes($sd,[byte[]]@(0))
    try{$null=& $launcher -Game $root -SteamSetup;throw 'Expected E214'}
    catch{if(!$_.Exception.Message.StartsWith('[E214]')){throw}}
    Copy-Item -LiteralPath $source -Destination $hd -Force
    Assert-SteamFailure E215
    [IO.File]::Delete($sd)
    Assert-SteamFailure E215 gbk
    $english=& $launcher -Game $root -PrepareOnly
    if($english.Length -ne 8621080){throw 'Incorrect HD layout'}
    if([BitConverter]::ToString($english,629116,12) -ne '02-A4-DD-04-00-00-00-00-00-00-00-0E' -or
       [BitConverter]::ToString($english,4697894,6) -ne '08-02-3D-66-07-00'){
        throw 'Opening should skip credits and preserve the real ending'
    }
    if($english[563705] -ne 4 -or [BitConverter]::ToInt32($english,564216) -ne 563714 -or
       [BitConverter]::ToInt16($english,566725) -ne 250){throw 'Font picker entry or width mismatch'}
    for($i=0;$i -lt 10;$i++){
        $row=563727+13*$i
        $group=563857+9*$i
        if([BitConverter]::ToInt16($english,$row+1) -ne 2535+$i -or
           $english[$row+4] -ne 21+$i -or [BitConverter]::ToInt16($english,$row+6) -ne 986 -or
           [BitConverter]::ToInt32($english,$row+9) -ne 566709 -or
           [BitConverter]::ToInt16($english,$group+1) -ne 2535+$i -or
           [BitConverter]::ToInt16($english,$group+4) -ne 2561){throw "Font picker row $i mismatch"}
    }
    if(Test-Path -LiteralPath $cache){throw 'Unexpected cache'}
    Copy-Item -LiteralPath $ChineseScript -Destination $sd
    [IO.File]::WriteAllBytes($pack,[byte[]]@(0))
    Assert-SteamFailure E216
    $status=& $launcher -Game $root -SteamSetup
    if($status -notmatch '%command%' -or $status -notmatch '已导入官中'){throw 'Setup failed'}
    if((Get-FileHash -LiteralPath "$cache/Memoria.hcb").Hash -ne $cnHash){throw 'Import mismatch'}
    [IO.File]::Delete($pack)
    $mixed=& $launcher -Game $root -PrepareOnly
    [IO.File]::Delete($sd)
    $chinese=& $launcher -Game $root -PrepareOnly -Encoding gbk
    $hash=[Security.Cryptography.SHA256]::Create()
    try{
        $expected=[BitConverter]::ToString($hash.ComputeHash($english))
        foreach($payload in $mixed,$chinese){
            if([BitConverter]::ToString($hash.ComputeHash($payload)) -ne $expected){throw 'HD bytecode changed'}
        }
    }finally{$hash.Dispose()}
    if((Get-FileHash -LiteralPath $hd).Hash -ne (Get-FileHash -LiteralPath $source).Hash){throw 'Modified HD script'}
    Write-Output 'Steam 715580 | SD import, EN, CN, mixed directory, E214/E215/E216 OK'
}finally{
    # Remove only the private fixture files created above.
    foreach($file in $hd,$sd,$pack,"$cache/Memoria.hcb","$cache/Hoshimemo_HD.hcb","$cache/Steam-Launch-Options.txt","$root/Favorite-HD-Data/launch.log"){
        if([IO.File]::Exists($file)){[IO.File]::Delete($file)}
    }
    foreach($dir in $cache,"$root/Favorite-HD-Data",$root){
        if([IO.Directory]::Exists($dir)){[IO.Directory]::Delete($dir,$false)}
    }
}
