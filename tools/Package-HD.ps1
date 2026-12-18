param(
    [Parameter(Mandatory=$true)][string]$Player,
    [Parameter(Mandatory=$true)][string]$Output
)
$ErrorActionPreference='Stop'
$version='1.11'
$repo=Split-Path $PSScriptRoot -Parent
$playerPath=(Get-Item -LiteralPath $Player).FullName
$destination=[IO.Path]::GetFullPath($Output)
$stage=Join-Path ([IO.Path]::GetTempPath()) ('favorite-build-'+[guid]::NewGuid().ToString('N'))
$app=Join-Path $stage 'app'
$engine=Join-Path $app 'Favorite-HD'
$unlock=Join-Path $stage 'unlock'
$mainZip=Join-Path $destination "Favorite-HD-RFVP-$version-Windows-x64.zip"
$unlockZip=Join-Path $destination "Favorite-HD-Unlock-7-$version.zip"
if([IO.File]::Exists($mainZip) -or [IO.File]::Exists($unlockZip)){throw '输出包已存在，请使用新目录。'}
Add-Type -AssemblyName System.IO.Compression.FileSystem
foreach($dir in $destination,"$engine/docs","$engine/licenses","$unlock/Unlock-HD"){
    [void][IO.Directory]::CreateDirectory($dir)
}
$launcher=Join-Path $app 'Favorite-HD.exe'
& "$env:WINDIR/Microsoft.NET/Framework64/v4.0.30319/csc.exe" /nologo /target:winexe /codepage:65001 "/out:$launcher" (Join-Path $repo 'tools/Launcher.cs')
if($LASTEXITCODE -ne 0 -or (& $launcher --version | Out-String).Trim() -ne $version){throw '启动器构建或版本检查失败。'}
Copy-Item -LiteralPath "$repo/Start.cmd" -Destination $app
Copy-Item -LiteralPath $playerPath -Destination "$engine/FVP-Player.exe"
foreach($name in 'Start-FVP.ps1','Game-Scripts.ps1','Check-Startup.ps1','Adapt-HD.ps1',
    'Adapt-AstralGallery.ps1','Adapt-EHGallery.ps1','Adapt-TrilogyGallery.ps1','Prepare-Rewind.ps1',
    'Import-Progress.ps1','Sync-Fonts.ps1','SystemFonts.cs','eh-gallery-marker.nvsg','Legacy-Rewind.json'){
    Copy-Item -LiteralPath "$repo/$name" -Destination $engine
}
$lines=Get-ChildItem -LiteralPath $engine -File | Sort-Object Name | ForEach-Object {
    (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash+'  '+$_.Name
}
[IO.File]::WriteAllLines("$engine/files.sha256",[string[]]$lines,[Text.Encoding]::ASCII)
Copy-Item -LiteralPath "$repo/README.md","$repo/使用说明.md","$repo/CHANGELOG.md","$repo/LICENSE" -Destination $engine
Copy-Item -Path "$repo/docs/*.md" -Destination "$engine/docs"
Copy-Item -Path "$repo/licenses/*.txt" -Destination "$engine/licenses"
Copy-Item -LiteralPath "$repo/unlock/Unlock-HD.cmd","$repo/unlock/说明.txt" -Destination $unlock
Copy-Item -LiteralPath "$repo/Game-Scripts.ps1","$repo/unlock/Unlock-HD/Unlock.ps1" -Destination "$unlock/Unlock-HD"
foreach($id in 'Hoshimemo_HD','HoshimemoEH_HD','iroseka','irohika','akaseka','WhiteEternity','AstralAirFinale'){
    Copy-Item -LiteralPath "$repo/unlock/Unlock-HD/$id.bin" -Destination "$unlock/Unlock-HD"
}
[IO.Compression.ZipFile]::CreateFromDirectory($app,$mainZip)
[IO.Compression.ZipFile]::CreateFromDirectory($unlock,$unlockZip)
Get-FileHash -LiteralPath $mainZip,$unlockZip -Algorithm SHA256
# Remove only the staging directory created by this invocation.
$resolved=(Resolve-Path -LiteralPath $stage).Path
if($resolved -eq [IO.Path]::GetFullPath($stage) -and
   [IO.Path]::GetDirectoryName($resolved) -eq [IO.Path]::GetTempPath().TrimEnd('\') -and
   [IO.Path]::GetFileName($resolved) -match '^favorite-build-[0-9a-f]{32}$'){
    Remove-Item -LiteralPath $resolved -Recurse -Force
}
