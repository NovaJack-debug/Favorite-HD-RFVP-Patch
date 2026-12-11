param([string]$FontDir)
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
$keep=@{}
foreach($item in $families.Values){
    $face=[FvpSystemFace]$item.Face
    $ext=if($face.Index -gt 0){'.ttf'}else{[IO.Path]::GetExtension($face.Path)}
    $name="zz-fvp-$($item.Id)-$($face.Index)$ext"
    # The three original menu entries keep their filenames for existing saves.
    if($face.Index -eq 0 -and $face.Path -in @("$env:WINDIR\Fonts\msyh.ttc","$env:WINDIR\Fonts\simsun.ttc","$env:WINDIR\Fonts\simhei.ttf")){continue}
    $keep[$name]=$true
    $dest=Join-Path $FontDir $name
    if([IO.File]::Exists($dest)){continue}
    $cached=Join-Path $cache $name
    if(![IO.File]::Exists($cached)){
        $tmp="$cached.$PID.tmp"
        try{$face.Export($tmp);try{[IO.File]::Move($tmp,$cached)}catch{if(![IO.File]::Exists($cached)){throw}}}
        finally{if([IO.File]::Exists($tmp)){[IO.File]::Delete($tmp)}}
    }
    try{New-Item -ItemType HardLink -Path $dest -Target $cached -ErrorAction Stop|Out-Null}
    catch{if(![IO.File]::Exists($dest)){[IO.File]::Copy($cached,$dest)}}
}
foreach($file in (Get-ChildItem -LiteralPath $FontDir -File -Filter 'zz-fvp-*')){
    if($file.Name -match '^zz-fvp-[0-9A-F]{24}-\d+\.(ttf|otf|ttc)$' -and !$keep.ContainsKey($file.Name)){[IO.File]::Delete($file.FullName)}
}
Write-Host "系统字体：$($families.Count) 个字体家族，检查了 $($paths.Count) 个字体文件。"

