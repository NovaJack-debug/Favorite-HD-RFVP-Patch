param([Parameter(Mandatory=$true)][string]$Game,[Parameter(Mandatory=$true)][string]$PatchPath)
$ErrorActionPreference='Stop'
$repo=(Get-Item -LiteralPath $PatchPath).FullName
. (Join-Path $repo 'Game-Scripts.ps1')
$source=(Get-Item -LiteralPath $Game).FullName
$profileInfo=Get-FavoriteGame $source
if(!$profileInfo.HasJP -or !$profileInfo.HasCN){throw '请指定同时装有原版和汉化脚本的测试目录。'}
$launcher=Join-Path $repo 'Start-FVP.ps1'
$testDir=Join-Path ([IO.Path]::GetTempPath()) ('favorite-script-'+[guid]::NewGuid().ToString('N'))
[void][IO.Directory]::CreateDirectory($testDir)
$translation=Join-Path $testDir $profileInfo.CN
$original=Join-Path $testDir $profileInfo.JP
function Assert-LaunchError([string]$Expected,[string]$Language='auto'){
    try{
        $null=& $launcher -Game $testDir -PrepareOnly -Encoding $Language
        throw "未检测到 $Expected"
    }catch{if(!$_.Exception.Message.StartsWith("[$Expected]")){throw}}
}
function Get-ScriptDigest([string]$Folder,[string]$Language='auto'){
    $bytes=& $launcher -Game $Folder -Encoding $Language -PrepareOnly
    $hash=[Security.Cryptography.SHA256]::Create()
    try{return [BitConverter]::ToString($hash.ComputeHash($bytes))}finally{$hash.Dispose()}
}
try{
    Assert-LaunchError E101
    [IO.File]::WriteAllBytes($translation,[byte[]]@())
    Assert-LaunchError E201
    Assert-LaunchError E105 sjis
    [IO.File]::WriteAllBytes($translation,[byte[]](1,0,0,0))
    Assert-LaunchError E202
    Copy-Item -LiteralPath (Join-Path $source $profileInfo.CN) -Destination $translation -Force
    if((Get-ScriptDigest $testDir) -ne (Get-ScriptDigest $source)){throw '汉化输出存在差异。'}
    Remove-Item -LiteralPath $translation -Force
    Copy-Item -LiteralPath (Join-Path $source $profileInfo.JP) -Destination $original
    Assert-LaunchError E106 gbk
    if((Get-ScriptDigest $testDir) -ne (Get-ScriptDigest $source sjis)){throw '日文输出存在差异。'}
    Write-Output "$($profileInfo.Title) OK"
}finally{
    foreach($file in $original,$translation){
        if([IO.File]::Exists($file)){Remove-Item -LiteralPath $file -Force}
    }
    [IO.Directory]::Delete($testDir,$false)
}
