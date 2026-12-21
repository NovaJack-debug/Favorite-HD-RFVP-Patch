# Validate the packaged player against an English or translated Steam EH install.
# -PrepareOnly skips logs, font cache, game startup and save creation.
param(
    [Parameter(Mandatory=$true)][string]$Game,
    [Parameter(Mandatory=$true)][string]$PatchPath,
    [switch]$SteamEHBili
)
$ErrorActionPreference='Stop'
$patch=(Get-Item -LiteralPath $PatchPath).FullName
$root=(Get-Item -LiteralPath $Game).FullName
. "$patch/Check-Startup.ps1"
$profile=[IO.File]::ReadAllText("$patch/profiles/HoshimemoEH_HD.json") | ConvertFrom-Json
$info=$profile.SteamEnglish
$base=Join-Path $root $profile.JP
$original=(Get-FileHash -LiteralPath $base).Hash
$path=$base
$mode=@{SteamEH=$true}
if($SteamEHBili){
    $mode=@{SteamEHBili=$true}
    $path=Join-Path (Split-Path $patch -Parent) "EH-Bili/$($profile.JP)"
}
$hash=(Get-FileHash -LiteralPath $path).Hash
if($hash -eq $profile.SteamEnglishPatched.SHA256){$info=$profile.SteamEnglishPatched}
$bili=$hash -eq $profile.SteamBili.SHA256
if($SteamEHBili -and !$bili){throw 'Expected the Bilibili EH script next to the launcher'}
$chinese=$bili -or $hash -in $profile.SteamChinese.SHA256,$profile.SteamChinese.OptionalSHA256
if($chinese){
    $info=$profile.SteamChinese
    if($bili){
        $info=$profile.SteamBili
        $info|Add-Member -NotePropertyName Menu -NotePropertyValue $profile.SteamChinese.Menu
        Test-FavoriteFiles $patch @('eh_bili.csv')
    }
    $info|Add-Member -NotePropertyName Gallery -NotePropertyValue $profile.Gallery
    $entry=268235
}else{
    if($hash -ne $info.SHA256){throw 'Unknown Steam EH script'}
    $entry=267832
}
Test-FavoriteAssets $root $profile.Packs
Test-FavoriteFiles $patch @('FVP-Player.exe','Sync-Fonts.ps1','SystemFonts.cs')
$launcher=Join-Path $patch 'Start-FVP.ps1'
$bytes=& $launcher -Game $root @mode -PrepareOnly
$auto=& $launcher -Game $root -PrepareOnly
$sha=[Security.Cryptography.SHA256]::Create()
try{
    $same=[BitConverter]::ToString($sha.ComputeHash($auto)) -eq [BitConverter]::ToString($sha.ComputeHash($bytes))
    if($same -ne ($original -eq $hash)){
        throw 'Automatic launch did not select the script installed in the Steam directory'
    }
}finally{$sha.Dispose()}
$table=[BitConverter]::ToInt32($bytes,0)
if([BitConverter]::ToInt32($bytes,$table) -ne $entry){throw 'Invalid EH entry point'}
if($chinese){
    $runtime=& $launcher -Game $root @mode -PrepareOnly -WithRewindPlan
    if($hash -eq $info.OptionalSHA256){
        if(!$runtime.Plan -or $runtime.Bytes[347810] -ne 6 -or
           ($runtime.Plan|ConvertFrom-Json).original -ne $info.SHA256){
            throw 'Optional EH script was not delegated to the VM'
        }
    }elseif($runtime.Plan){throw 'Unexpected overlay on ordinary EH script'}
    $clean=& "$patch/Prepare-Rewind.ps1" ([IO.File]::ReadAllBytes($path))
    $sha=[Security.Cryptography.SHA256]::Create()
    try{
        if([BitConverter]::ToString($sha.ComputeHash($clean)).Replace('-','') -ne $info.SHA256){
            throw 'Unexpected EH ordinary script digest'
        }
    }finally{$sha.Dispose()}
    if([BitConverter]::ToString($bytes,347810,5) -ne '08-08-03-1A-00' -or
       [BitConverter]::ToString($bytes,549990,4) -ne '14-0C-02-1F'){
        throw 'RFVP rewind commit or LOG handler missing'
    }
}
foreach($site in $info.Menu.Exit,$info.Gallery.Entry){
    if($bytes[$site] -ne 6 -or [BitConverter]::ToInt32($bytes,($site+1)) -ge $table){throw "Invalid jump at $site"}
}
if($bytes[$info.Menu.FontWidth+1] -ne 250 -or $bytes[$info.Menu.FontPage+55] -ne 4){throw 'EH font picker not patched'}
if((Get-FileHash -LiteralPath $path).Hash -ne $hash){throw 'Original script changed'}
if((Get-FileHash -LiteralPath $base).Hash -ne $original){throw 'Steam base script changed'}
Write-Output "Steam EH $($info.Build) OK"
