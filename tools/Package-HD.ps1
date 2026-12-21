param(
    [Parameter(Mandatory=$true)][string]$Player,
    [Parameter(Mandatory=$true)][string]$Output
)
$ErrorActionPreference='Stop'
$repo=Split-Path $PSScriptRoot -Parent
$version=[IO.File]::ReadAllText("$repo/VERSION").Trim()
if($version -notmatch '^\d+\.\d+(\.\d+)?$'){throw 'VERSION 格式错误。'}
$features=[IO.File]::ReadAllText("$repo/features.json") | ConvertFrom-Json
$branch=$features.branch
if($branch -notin 'main','hd-text','adaptive-text','gallery-zoom','text-rewind','window-icons'){throw '未知分支。'}
$playerPath=(Get-Item -LiteralPath $Player).FullName
$destination=$ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Output)
$stage=Join-Path ([IO.Path]::GetTempPath()) ('favorite-build-'+[guid]::NewGuid().ToString('N'))
$app=Join-Path $stage 'app'
$engine=Join-Path $app 'Favorite-HD'
$unlock=Join-Path $stage 'unlock'
$suffix=if($branch -eq 'main'){''}else{"-$branch-reference"}
$mainZip=Join-Path $destination "Favorite-HD-RFVP$suffix-$version-Windows-x64.zip"
$unlockZip=Join-Path $destination "Favorite-HD-Unlock-7-$version.zip"
$hashFile=Join-Path $destination "SHA256$suffix-$version.txt"
$packages=@($mainZip)
if($branch -eq 'main' -and $features.unlock){$packages+=$unlockZip}
foreach($file in ($packages+@($hashFile))){
    if(Test-Path -LiteralPath $file){throw "文件已存在，请使用新目录。$file"}
}
Add-Type -AssemblyName System.IO.Compression.FileSystem
$utf8=[Text.UTF8Encoding]::new($false)
try{
    foreach($dir in $destination,"$engine/docs","$engine/licenses","$engine/profiles"){
        [void][IO.Directory]::CreateDirectory($dir)
    }
    $launcher=Join-Path $app 'Favorite-HD.exe'
    [IO.File]::WriteAllText("$stage/BuildInfo.cs",('[assembly:System.Reflection.AssemblyInformationalVersion("'+$version+'")] internal static class BuildInfo { public const string Version = "'+$version+'"; }'),$utf8)
    & "$env:WINDIR/Microsoft.NET/Framework64/v4.0.30319/csc.exe" /nologo /target:winexe /codepage:65001 "/out:$launcher" (Join-Path $repo 'launcher\Launcher.cs') (Join-Path $stage 'BuildInfo.cs')
    if($LASTEXITCODE -ne 0 -or (& $launcher --version | Out-String).Trim() -ne $version){throw '启动器构建或版本检查失败。'}
    Copy-Item -LiteralPath "$repo/launcher/Start.cmd" -Destination $app
    Copy-Item -LiteralPath $playerPath -Destination "$engine/FVP-Player.exe"
    $files=@('VERSION','features.json','launcher/Start-FVP.ps1','scripts/diagnostics/Game-Scripts.ps1',
        'scripts/diagnostics/Check-Startup.ps1','scripts/adapters/Adapt-HD.ps1','scripts/saves/Import-Progress.ps1')
    if($features.fonts){$files+='scripts/fonts/Sync-Fonts.ps1','scripts/fonts/SystemFonts.cs'}
    if($features.gallery){
        $files+='scripts/adapters/Adapt-AstralGallery.ps1','scripts/adapters/Adapt-EHGallery.ps1',
            'scripts/adapters/Adapt-TrilogyGallery.ps1','assets/eh-gallery-marker.nvsg'
    }
    if($features.rewind){$files+='scripts/saves/Prepare-Rewind.ps1','scripts/saves/Legacy-Rewind.json'}
    foreach($item in $files){Copy-Item -LiteralPath "$repo/$item" -Destination $engine}
    $profiles=@(Get-ChildItem -LiteralPath "$repo/profiles" -File -Filter '*.json')
    if($profiles.Count -ne 7){throw '作品配置数量错误。'}
    foreach($profileData in $profiles){
        if($profileData.BaseName -eq 'HoshimemoEH_HD'){
            # Keep both regular packages free of Steam-specific profiles.
            $regular=[IO.File]::ReadAllText($profileData.FullName) | ConvertFrom-Json
            foreach($key in @($regular.PSObject.Properties.Name -like 'Steam*')){$regular.PSObject.Properties.Remove($key)}
            [IO.File]::WriteAllText("$engine/profiles/$($profileData.Name)",($regular | ConvertTo-Json -Depth 32),$utf8)
        }else{Copy-Item -LiteralPath $profileData.FullName -Destination "$engine/profiles"}
    }
    # The offline protocol guide links this schema. Include it before hashing JSON files.
    if(Test-Path -LiteralPath "$repo/docs/technical/rewind-v3.md"){
        [void][IO.Directory]::CreateDirectory("$engine/docs/technical")
        Copy-Item -LiteralPath "$repo/docs/technical/rewind-v3.schema.json" -Destination "$engine/docs/technical"
    }
    $lines=Get-ChildItem -LiteralPath $engine -Recurse -File | Sort-Object FullName | ForEach-Object {
        $relative=$_.FullName.Substring($engine.Length+1).Replace('\','/')
        (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash+'  '+$relative
    }
    [IO.File]::WriteAllLines("$engine/files.sha256",[string[]]$lines,[Text.Encoding]::ASCII)

    # Only documentation text and notices belong in the player distribution.
    $readme=[IO.File]::ReadAllText("$repo/README.md")
    $readme=$readme -replace '(?s)<!-- screenshots:start -->.*?<!-- screenshots:end -->','[在线查看实机截图](https://github.com/NovaJack-debug/Favorite-HD-RFVP-Patch#实机对照)'
    if($readme -match '!\['){throw '离线说明仍有图片引用。'}
    [IO.File]::WriteAllText("$engine/README.md",$readme,$utf8)
    if($branch -eq 'main'){
        Copy-Item -LiteralPath "$repo/使用说明.md","$repo/CHANGELOG.md" -Destination $engine
    }
    Copy-Item -LiteralPath "$repo/LICENSE","$repo/UPSTREAM" -Destination $engine
    foreach($folder in 'technical','troubleshooting'){
        [void][IO.Directory]::CreateDirectory("$engine/docs/$folder")
        Copy-Item -Path "$repo/docs/$folder/*.md" -Destination "$engine/docs/$folder"
    }
    Copy-Item -Path "$repo/docs/*.md" -Destination "$engine/docs"
    Copy-Item -Path "$repo/licenses/*.txt" -Destination "$engine/licenses"
    if($packages.Count -eq 2){
        [void][IO.Directory]::CreateDirectory("$unlock/Unlock-HD")
        Copy-Item -LiteralPath "$repo/unlock/Unlock-HD.cmd","$repo/unlock/说明.txt" -Destination $unlock
        Copy-Item -LiteralPath "$engine/Game-Scripts.ps1","$repo/unlock/Unlock-HD/Unlock.ps1","$repo/VERSION" -Destination "$unlock/Unlock-HD"
        Copy-Item -LiteralPath "$engine/profiles" -Destination "$unlock/Unlock-HD" -Recurse
        foreach($profileData in $profiles){
            $id=$profileData.BaseName
            Copy-Item -LiteralPath "$repo/unlock/Unlock-HD/$id.bin" -Destination "$unlock/Unlock-HD"
        }
        [IO.Compression.ZipFile]::CreateFromDirectory($unlock,$unlockZip)
    }
    [IO.Compression.ZipFile]::CreateFromDirectory($app,$mainZip)
    $hashes=Get-FileHash -LiteralPath $packages -Algorithm SHA256
    $lines=$hashes | ForEach-Object {$_.Hash+'  '+[IO.Path]::GetFileName($_.Path)}
    [IO.File]::WriteAllLines($hashFile,[string[]]$lines,[Text.Encoding]::ASCII)
    $hashes
}finally{
    if(Test-Path -LiteralPath $stage){
        $resolved=(Resolve-Path -LiteralPath $stage).Path
        if($resolved -eq [IO.Path]::GetFullPath($stage) -and
           [IO.Path]::GetDirectoryName($resolved) -eq [IO.Path]::GetTempPath().TrimEnd('\') -and
           [IO.Path]::GetFileName($resolved) -match '^favorite-build-[0-9a-f]{32}$'){
            Remove-Item -LiteralPath $resolved -Recurse -Force
        }
    }
}
