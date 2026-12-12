$ErrorActionPreference='Stop'
$folders=@("$env:WINDIR\Fonts","$env:LOCALAPPDATA\Microsoft\Windows\Fonts")
$paths=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
foreach($folder in $folders){
    foreach($file in (Get-ChildItem -LiteralPath $folder -File -ErrorAction SilentlyContinue)){
        if($file.Extension -in '.ttf','.otf','.ttc'){[void]$paths.Add($file.FullName)}
    }
}
foreach($hive in 'HKLM:','HKCU:'){
    $key=Get-Item "$hive\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts" -ErrorAction SilentlyContinue
    if(!$key){continue}
    foreach($name in $key.GetValueNames()){
        $p=$key.GetValue($name)
        if($p -is [string] -and [IO.Path]::IsPathRooted($p) -and [IO.Path]::GetExtension($p) -in '.ttf','.ttc','.otf' -and [IO.File]::Exists($p)){[void]$paths.Add($p)}
    }
}
$cache=Join-Path $PSScriptRoot 'font-cache'
[void][IO.Directory]::CreateDirectory($cache)
$families=@{}
$hash=[Security.Cryptography.SHA256]::Create()
if(!('FvpSystemFace' -as [type])){Add-Type -Path (Join-Path $PSScriptRoot 'SystemFonts.cs')}
foreach($path in ($paths|Sort-Object)){
    $file=Get-Item -LiteralPath $path
    if($file.Length -eq 0){continue}
    $stamp="$path|$($file.Length)|$($file.LastWriteTimeUtc.Ticks)"
    $id=[BitConverter]::ToString($hash.ComputeHash([Text.Encoding]::UTF8.GetBytes($stamp))).Replace('-','').Substring(0,24)
    $index=Join-Path $cache "$id.json"
    if([IO.File]::Exists($index)){$faces=Get-Content -LiteralPath $index -Raw -Encoding UTF8|ConvertFrom-Json}
    else{
        try{$faces=[FvpSystemFace]::Inspect($path)}catch{Write-Warning "无法读取字体 $path";continue}
        $tmp="$index.$PID.tmp"
        ConvertTo-Json -InputObject @($faces) -Compress|Set-Content -LiteralPath $tmp -Encoding utf8
        if(![IO.File]::Exists($index)){try{[IO.File]::Move($tmp,$index)}catch{if(![IO.File]::Exists($index)){throw}}}
        if([IO.File]::Exists($tmp)){[IO.File]::Delete($tmp)}
    }
    foreach($face in $faces){
        $old=$families[$face.Family]
        if(!$old -or $face.Priority -lt $old.Face.Priority){$families[$face.Family]=@{Face=$face;Id=$id}}
    }
}
$files=New-Object 'Collections.Generic.List[string]'
foreach($name in 'simhei.ttf','msyh.ttc','simsun.ttc'){
    $file=Join-Path "$env:WINDIR\Fonts" $name
    if([IO.File]::Exists($file)){$files.Add($file)}
}
foreach($item in ($families.Values | Sort-Object Id, @{Expression={$_.Face.Index}})){
    $face=[FvpSystemFace]$item.Face
    if($face.Index -eq 0){
        if($face.Path -notin $files){$files.Add($face.Path)}
        continue
    }
    $cached=Join-Path $cache "$($item.Id)-$($face.Index).ttf"
    if(![IO.File]::Exists($cached)){
        $tmp="$cached.$PID.tmp"
        try{$face.Export($tmp);try{[IO.File]::Move($tmp,$cached)}catch{if(![IO.File]::Exists($cached)){throw}}}
        finally{if([IO.File]::Exists($tmp)){[IO.File]::Delete($tmp)}}
    }
    $files.Add($cached)
}
$list=[Text.Encoding]::UTF8.GetBytes(($files -join [Environment]::NewLine))
$key=[BitConverter]::ToString($hash.ComputeHash($list)).Replace('-','')
$manifest=Join-Path $cache "$key.txt"
if(![IO.File]::Exists($manifest)){
    $tmp="$manifest.$PID.tmp"
    try {
        [IO.File]::WriteAllBytes($tmp,$list)
        try{[IO.File]::Move($tmp,$manifest)}catch{if(![IO.File]::Exists($manifest)){throw}}
    } finally {if([IO.File]::Exists($tmp)){[IO.File]::Delete($tmp)}}
}
return $manifest
