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
    # Reuse the verified player and both games' common components. Do not
    # inherit other titles' profiles or the regular launcher from the ZIP.
    $source=[IO.Compression.ZipFile]::OpenRead($base)
    try{
        foreach($entry in $source.Entries){
            $name=$entry.FullName.Replace('\','/')
            if(!$name.StartsWith('Favorite-HD/') -or $name.EndsWith('/') -or
                $name -match '^Favorite-HD/(profiles/|files\.sha256$|Start-FVP\.ps1$|Game-Scripts\.ps1$|Adapt-(Astral|Trilogy)Gallery\.ps1$)'){continue}
            $file=[IO.Path]::GetFullPath((Join-Path $app $name))
            if(!$file.StartsWith([IO.Path]::GetFullPath($engine)+[IO.Path]::DirectorySeparatorChar)){throw 'Invalid package path'}
            [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($file))
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,$file)
        }
    }finally{$source.Dispose()}
    [void][IO.Directory]::CreateDirectory("$engine/profiles")
    Copy-Item -LiteralPath "$repo/profiles/Hoshimemo_HD.json","$repo/profiles/HoshimemoEH_HD.json" -Destination "$engine/profiles"
    Copy-Item -LiteralPath "$repo/launcher/Start-FVP.ps1" -Destination "$engine/Start-EH.ps1"
    Copy-Item -LiteralPath "$repo/engine/crates/rfvp/src/utils/eh_bili.csv" -Destination $engine
    $ehInfo=[IO.File]::ReadAllText("$engine/profiles/HoshimemoEH_HD.json") | ConvertFrom-Json
    $keys=@{}
    foreach($item in ([IO.File]::ReadAllText("$engine/eh_bili.csv") | ConvertFrom-Csv)){
        if($keys[$item.Key] -or $item.Key -cnotmatch '^(graph/x嬛巭|(graph|graph_vis|graph_vis1|voice)/[a-zA-Z0-9_]+)$' -or
           $item.Length -notmatch '^[1-9][0-9]*$'){throw "Invalid EH asset entry $($item.Key)"}
        $keys[$item.Key]=$true
    }
    if($keys.Count -ne $ehInfo.SteamBili.Files){throw 'Invalid EH asset count'}
    [void][IO.Directory]::CreateDirectory($rt)
    $info="[assembly:System.Reflection.AssemblyInformationalVersion(`"$v`")] internal static class BuildInfo { public const string Version = `"$v`"; }"
    [IO.File]::WriteAllText("$stage/BuildInfo.cs",$info,$ascii)
    $launcher=Join-Path $app 'Favorite-HD.exe'
    & "$env:WINDIR/Microsoft.NET/Framework64/v4.0.30319/csc.exe" /nologo /target:winexe /codepage:65001 "/out:$launcher" (Join-Path $repo 'scripts\steam\launcher\Launcher.cs') (Join-Path $stage 'BuildInfo.cs')
    if($LASTEXITCODE -ne 0 -or (& "$app/Favorite-HD.exe" --version|Out-String).Trim() -ne $v){throw 'Steam launcher version mismatch'}
    Copy-Item -LiteralPath "$src/launcher/Start.cmd","$src/launcher/Steam-Setup.cmd","$src/launcher/Steam-EH.cmd" -Destination $app
    Copy-Item -LiteralPath "$src/launcher/Start-FVP.ps1","$src/launcher/Game-Scripts.ps1","$src/Steam-Memoria.ps1" -Destination $engine
    $shared=@('Memoria-Compat.ps1','Memoria-Assets.ps1','Memoria-Assets.csv')
    foreach($file in $shared){
        Copy-Item -LiteralPath "$src/$file" -Destination $engine
        Copy-Item -LiteralPath "$src/$file" -Destination $rt
    }
    [IO.File]::WriteAllText("$app/Steam.md",[IO.File]::ReadAllText("$repo/docs/steam.md").Replace('](technical/','](Favorite-HD/docs/technical/').Replace('](../使用说明.md','](Favorite-HD/使用说明.md'))
    $lines=Get-ChildItem $engine -File -Recurse | Sort-Object FullName | ForEach-Object {
        $name=[IO.Path]::GetRelativePath($engine,$_.FullName).Replace('\','/')
        if($name -match '^(VERSION|features\.json|Memoria-Assets\.csv|eh_bili\.csv|profiles/.+\.json|docs/technical/rewind-v3\.schema\.json|[^/]+\.(exe|ps1|cs|json|nvsg))$'){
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
                foreach($file in 'Steam-EH.cmd','Favorite-HD/Start-EH.ps1','Favorite-HD/eh_bili.csv','Favorite-HD/profiles/Hoshimemo_HD.json','Favorite-HD/profiles/HoshimemoEH_HD.json'){
                    if($names -notcontains $file){throw "Incomplete Steam package: $file"}
                }
                if(@($names -match '^Favorite-HD/profiles/.+\.json$').Count -ne 2 -or @($names -match '(^|/)FVP-Player\.exe$').Count -ne 1){throw 'Invalid Steam profile or player count'}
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
