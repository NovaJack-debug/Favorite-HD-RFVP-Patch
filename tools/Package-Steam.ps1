param([Parameter(Mandatory)][string]$Output)
# Build the Steam launcher and the optional local import kit independently.
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.IO.Compression.FileSystem
$repo=Split-Path $PSScriptRoot -Parent
$dir=(Get-Item -LiteralPath $Output).FullName
$v=[IO.File]::ReadAllText("$repo/VERSION").Trim()
$manifest="$dir/SHA256-$v.txt"
$base="$dir/Favorite-HD-RFVP-$v-Windows-x64.zip"
$steam="$dir/Favorite-HD-Memoria-Steam-$v-Windows-x64.zip"
$tools="$dir/Favorite-HD-Memoria-Extra-Tools-$v.zip"
if([IO.File]::Exists($steam) -or [IO.File]::Exists($tools)){throw 'Use an empty output after Package-HD'}
$sums=[IO.File]::ReadAllLines($manifest)
if($sums -notcontains ((Get-FileHash -LiteralPath $base).Hash+'  '+[IO.Path]::GetFileName($base))){throw 'Invalid base package'}
$stage=Join-Path ([IO.Path]::GetTempPath()) ('memoria-release-'+[guid]::NewGuid().ToString('N'))
$app="$stage/steam"
$engine="$app/Favorite-HD"
$kit="$stage/extra"
$rt="$kit/Runtime"
$src="$repo/scripts/steam"
$extra="$src/extra"
$ascii=[Text.Encoding]::ASCII
try{
    [IO.Compression.ZipFile]::ExtractToDirectory($base,$app)
    [void][IO.Directory]::CreateDirectory($rt)
    $info="[assembly:System.Reflection.AssemblyInformationalVersion(`"$v`")] internal static class BuildInfo { public const string Version = `"$v`"; }"
    [IO.File]::WriteAllText("$stage/BuildInfo.cs",$info,$ascii)
    $launcher=Join-Path $app 'Favorite-HD.exe'
    & "$env:WINDIR/Microsoft.NET/Framework64/v4.0.30319/csc.exe" /nologo /target:winexe /codepage:65001 "/out:$launcher" (Join-Path $repo 'scripts\steam\launcher\Launcher.cs') (Join-Path $stage 'BuildInfo.cs')
    if($LASTEXITCODE -ne 0 -or (& "$app/Favorite-HD.exe" --version|Out-String).Trim() -ne $v){throw 'Steam launcher version mismatch'}
    Copy-Item -LiteralPath "$src/launcher/Start.cmd","$src/launcher/Steam-Setup.cmd" -Destination $app
    Copy-Item -LiteralPath "$src/launcher/Start-FVP.ps1","$src/launcher/Game-Scripts.ps1","$src/Steam-Memoria.ps1" -Destination $engine
    $shared=@('Memoria-Compat.ps1','Memoria-Assets.ps1','Memoria-Assets.csv')
    foreach($file in $shared){
        Copy-Item -LiteralPath "$src/$file" -Destination $engine
        Copy-Item -LiteralPath "$src/$file" -Destination $rt
    }
    [IO.File]::WriteAllText("$app/Steam.md",[IO.File]::ReadAllText("$repo/docs/steam.md").Replace('](technical/','](Favorite-HD/docs/technical/'))
    $lines=Get-ChildItem $engine -File -Recurse | Sort-Object FullName | ForEach-Object {
        $name=[IO.Path]::GetRelativePath($engine,$_.FullName).Replace('\','/')
        if($name -match '^(VERSION|features\.json|Memoria-Assets\.csv|profiles/.+\.json|[^/]+\.(exe|ps1|cs|json|nvsg))$'){
            (Get-FileHash -LiteralPath $_.FullName).Hash+'  '+$name
        }
    }
    [IO.File]::WriteAllLines("$engine/files.sha256",[string[]]$lines,$ascii)
    foreach($name in 'Setup.cmd','Check-HD.cmd','Start-HD.cmd','Check-SD.cmd','Start-SD.cmd','Import-HD.cmd','Import-SD.cmd','Start-HD-Unlocked.cmd','Check-HD-Unlocked.cmd','使用说明.md'){
        Copy-Item -LiteralPath "$extra/$name" -Destination $kit
    }
    foreach($name in 'Start-Extra.ps1','Setup-Extra.ps1','Build-HD.ps1','Build-Album.ps1','Import-HD.ps1','Import-Pack.ps1','Index.txt','SD.csv'){
        Copy-Item -LiteralPath "$extra/$name" -Destination $rt
    }
    foreach($name in 'Adapt-HD.ps1','FVP-Player.exe','Sync-Fonts.ps1','SystemFonts.cs','VERSION','LICENSE','UPSTREAM','licenses'){
        Copy-Item -LiteralPath "$engine/$name" -Destination $rt -Recurse
    }
    Copy-Item -LiteralPath "$repo/unlock/Unlock-HD/Hoshimemo_HD.bin" -Destination $rt
    [IO.File]::WriteAllText("$rt/player.sha256",(Get-FileHash "$rt/FVP-Player.exe").Hash,$ascii)
    [IO.Compression.ZipFile]::CreateFromDirectory($app,$steam)
    [IO.Compression.ZipFile]::CreateFromDirectory($kit,$tools)
    foreach($path in $steam,$tools){
        $archive=[IO.Compression.ZipFile]::OpenRead($path)
        try{
            $names=@($archive.Entries|ForEach-Object {$_.FullName.Replace('\','/')})
            $prefix=if($path -eq $steam){'Favorite-HD'}else{'Runtime'}
            foreach($file in $shared){if($names -notcontains "$prefix/$file"){throw "Missing $file"}}
            if($names -match '(^|/)(Data|Favorite-HD-Data|save|font-cache)/|\.(hcb|chb|log|bak|pdb|png)$'){throw 'Private content in package'}
            if($path -eq $steam){
                if($names -match '^Runtime/|\.bin$' -or $names -notcontains 'Favorite-HD/Steam-Memoria.ps1' -or $names -notcontains 'Steam-Setup.cmd'){throw 'Invalid Steam package'}
            }elseif($names -match '^Favorite-HD/' -or @($names -match '\.bin$').Count -ne 1 -or $names -notcontains 'Runtime/Hoshimemo_HD.bin'){throw 'Invalid tools package'}
        }finally{$archive.Dispose()}
        $sums+=((Get-FileHash -LiteralPath $path).Hash+'  '+[IO.Path]::GetFileName($path))
        Write-Output "$path OK"
    }
    [IO.File]::WriteAllLines($manifest,[string[]]$sums,$ascii)
}finally{
    if([IO.Directory]::Exists($stage) -and [IO.Path]::GetDirectoryName($stage) -eq [IO.Path]::GetTempPath().TrimEnd('\') -and [IO.Path]::GetFileName($stage) -match '^memoria-release-[0-9a-f]{32}$'){
        Remove-Item -LiteralPath $stage -Recurse -Force
    }
}
