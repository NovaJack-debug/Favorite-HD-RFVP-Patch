param([string]$Source,[string]$Game)
$ErrorActionPreference='Stop'
$data=Join-Path (Split-Path $PSScriptRoot -Parent) 'Data'
[void][IO.Directory]::CreateDirectory($data)
if(!$Game -and [IO.File]::Exists("$data/local.json")){
    $Game=([IO.File]::ReadAllText("$data/local.json")|ConvertFrom-Json).Game
}
if(!$Game){$Game=Read-Host 'Steam 英文 HD 本篇目录'}
if(!$Source){$Source=Read-Host '完整 HD 本篇目录，需含 graph.bin 和 graph_vis1.bin'}
$Game=$Game.Trim().Trim('"')
$Source=$Source.Trim().Trim('"')
& "$PSScriptRoot/Build-Album.ps1" -Source $Source -Destination "$data/AlbumHD.bin"
& "$PSScriptRoot/Build-HD.ps1" -Source $Source -Game $Game -Destination "$data/LocalHD.bin"
Write-Output '已导入高清差量与鉴赏资源。首次使用请运行 Setup.cmd，再运行 Check-HD.cmd。'
