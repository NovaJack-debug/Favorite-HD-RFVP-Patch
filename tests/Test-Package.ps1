param([Parameter(Mandatory=$true)][string]$Output)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.IO.Compression.FileSystem
$repo=Split-Path $PSScriptRoot -Parent
$version=[IO.File]::ReadAllText("$repo/VERSION").Trim()
$config=[IO.File]::ReadAllText("$repo/features.json") | ConvertFrom-Json
$branch=$config.branch
$directory=(Get-Item -LiteralPath $Output).FullName
$manifest=@(Get-ChildItem -LiteralPath $directory -File -Filter "SHA256*-$version.txt")
$expected=if($branch -eq 'main'){2}else{1}
if($manifest.Count -ne 1){throw '缺少唯一 ZIP 校验表。'}
$rows=[IO.File]::ReadAllLines($manifest[0].FullName)
if($rows.Count -ne $expected -or @(Get-ChildItem -LiteralPath $directory -File -Filter '*.zip').Count -ne $expected){throw 'ZIP 数量异常。'}
function Read-EntryText($Entry){
    $reader=[IO.StreamReader]::new($Entry.Open())
    try{return $reader.ReadToEnd()}finally{$reader.Dispose()}
}
$checked=@{}
foreach($row in $rows){
    if($row -notmatch '^([0-9A-F]{64})  (Favorite-HD-[a-zA-Z0-9.-]+\.zip)$'){throw "无效校验行 $row"}
    $file=$Matches[2];$expectedHash=$Matches[1]
    $zipPath=Join-Path $directory $file
    if($checked[$file] -or (Get-FileHash -LiteralPath $zipPath -Algorithm SHA256).Hash -ne $expectedHash){throw "ZIP 校验错误 $file"}
    $checked[$file]=$true
    $zip=[IO.Compression.ZipFile]::OpenRead($zipPath)
    try{
        $entries=@{}
        foreach($entry in $zip.Entries){
            $name=$entry.FullName.Replace('\','/')
            if($name -match '(^/|:|\.\./|\.hcb$|\.chb$|\.png$|\.log$|\.bak$|\.wmv$|\.pdb$|Favorite-HD-Data|font-cache|rewind-history)' -or $entries.ContainsKey($name)){
                throw "不应分发的内容 $name"
            }
            $entries[$name]=$entry
        }
        if($file -eq "Favorite-HD-Unlock-7-$version.zip" -and $branch -eq 'main'){
            $needed=@('Unlock-HD.cmd','说明.txt','Unlock-HD/Unlock.ps1','Unlock-HD/Game-Scripts.ps1','Unlock-HD/VERSION')
            foreach($p in Get-ChildItem -LiteralPath "$repo/profiles" -Filter '*.json'){
                $needed+="Unlock-HD/profiles/$($p.Name)","Unlock-HD/$($p.BaseName).bin"
            }
            if($entries.Count -ne $needed.Count){throw '解锁包清单不符。'}
        }else{
            $suffix=if($branch -eq 'main'){''}else{"-$branch-reference"}
            if($file -ne "Favorite-HD-RFVP$suffix-$version-Windows-x64.zip"){throw "主包名称错误 $file"}
            $needed=@('Favorite-HD.exe','Start.cmd','Favorite-HD/README.md','Favorite-HD/FVP-Player.exe','Favorite-HD/Start-FVP.ps1','Favorite-HD/files.sha256','Favorite-HD/VERSION','Favorite-HD/features.json')
            if(@($entries.Keys -match '^Favorite-HD/profiles/[^/]+\.json$').Count -ne 7 -or
                $entries.Keys -match '(^|/)(Steam-.*|Start-EH\.ps1|eh_bili\.csv)$' -or
                (Read-EntryText $entries['Favorite-HD/profiles/HoshimemoEH_HD.json']) -match '"Steam\w+"\s*:'){
                throw '七作常规包混入 Steam 组件或作品配置不完整。'
            }
            if((Read-EntryText $entries['Favorite-HD/README.md']) -match '!\[|docs/images/'){throw '离线 README 图片链接未清理。'}
            if((Read-EntryText $entries['Favorite-HD/VERSION']).Trim() -ne $version -or
                (Read-EntryText $entries['Favorite-HD/features.json'] | ConvertFrom-Json).branch -ne $branch){throw '包内版本或分支不符。'}
            foreach($pair in @(@('Sync-Fonts.ps1',$config.fonts),@('Adapt-EHGallery.ps1',$config.gallery),@('Prepare-Rewind.ps1',$config.rewind))){
                if($entries.ContainsKey('Favorite-HD/'+$pair[0]) -ne $pair[1]){throw "组件错误 $($pair[0])"}
            }
            foreach($doc in @($entries.Keys | Where-Object {$_ -like '*.md'})){
                $content=Read-EntryText $entries[$doc]
                foreach($link in [regex]::Matches($content,'\]\(([^)]+)\)')){
                    $path=$link.Groups[1].Value.Split('#')[0]
                    if(!$path -or $path -match '^https?://'){continue}
                    $url=[uri]::new([uri]("https://package.invalid/"+$doc),$path)
                    $target=[uri]::UnescapeDataString($url.AbsolutePath.TrimStart('/')).TrimEnd('/')
                    if(!$entries.ContainsKey($target) -and !@($entries.Keys | Where-Object {$_.StartsWith($target+'/')}).Count){
                        throw "$doc 离线链接失效 $path"
                    }
                }
            }
            $hash=[Security.Cryptography.SHA256]::Create()
            $verified=@{}
            try{
                foreach($line in (Read-EntryText $entries['Favorite-HD/files.sha256']) -split '\r?\n'){
                    if(!$line){continue}
                    if($line -notmatch '^([a-f0-9]{64})  (.+)$'){throw '组件清单格式错误。'}
                    $name='Favorite-HD/'+$Matches[2];$value=$Matches[1]
                    $stream=$entries[$name].Open()
                    try{if([BitConverter]::ToString($hash.ComputeHash($stream)).Replace('-','') -ne $value){throw "校验错误 $name"}}finally{$stream.Dispose()}
                    $verified[$name]=$true
                }
            }finally{$hash.Dispose()}
            foreach($name in $entries.Keys){
                if($name -match '\.bin$'){throw "主包混入资源 $name"}
                if($name -match '^Favorite-HD/(.*\.(exe|ps1|cs|json|nvsg|csv)|VERSION)$' -and !$verified[$name]){throw "未校验 $name"}
            }
        }
        foreach($name in $needed){if(!$entries[$name] -or !$entries[$name].Length){throw "缺少 $name"}}
        Write-Output "$file OK"
    }finally{$zip.Dispose()}
}
