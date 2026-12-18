$ErrorActionPreference='Stop'
$repo=Split-Path $PSScriptRoot -Parent
$features=[IO.File]::ReadAllText("$repo/features.json") | ConvertFrom-Json
$branch=$features.branch
if($branch -notin 'main','hd-text','adaptive-text','gallery-zoom','text-rewind','window-icons'){throw '未知分支。'}
$version=[IO.File]::ReadAllText("$repo/VERSION").Trim()
if($version -notmatch '^\d+\.\d+(\.\d+)?$'){throw '版本格式错误。'}
$readme=[IO.File]::ReadAllText("$repo/README.md")
if($readme -notmatch '/releases/latest' -or $readme -match 'Favorite-HD-RFVP-Patch/releases/tag/'){throw '下载地址未指向最新版本。'}
if($branch -eq 'main'){
    if(![IO.File]::ReadAllText("$repo/CHANGELOG.md").Contains("## $version ")){throw '更新日志版本不符。'}
    if([regex]::Matches($readme,'!\[').Count -lt 1){throw '主线缺少实机对照。'}
}elseif(!$readme.Contains("（$branch）") -or $readme.Contains('![')){throw '专题分支说明错误。'}
foreach($item in [IO.File]::ReadAllLines("$repo/tools/Shared-Files.txt")){
    if(![IO.File]::Exists("$repo/$item")){throw "缺少 $item"}
}
foreach($kind in 'bug','feature'){
    $template=[IO.File]::ReadAllText("$repo/.github/ISSUE_TEMPLATE/$kind.md")
    if($template -notmatch '(?s)^---\r?\nname: [^\r\n]+\r?\nabout: [^\r\n]+\r?\n.*?\r?\n---\r?\n' -or
        !$readme.Contains("/issues/new?template=$kind.md")){throw "Issue 模板或入口错误 $kind"}
}
$src='engine/crates/rfvp/src'
$checks=@(
    @('fonts','scripts/fonts/Sync-Fonts.ps1',@('main','adaptive-text','hd-text')),
    @('icons',"$src/game_icon.rs",@('main','window-icons')),
    @('gallery',"$src/rendering/portrait_view.rs",@('main','gallery-zoom')),
    @('rewind',"$src/rewind.rs",@('main','text-rewind')),
    @('unlock','unlock/Unlock-HD/Unlock.ps1',@('main'))
)
foreach($item in $checks){
    $key=$item[0];$expected=$branch -in $item[2]
    if($features.$key -ne $expected -or [IO.File]::Exists("$repo/$($item[1])") -ne $expected){throw "分支组件错误 $key"}
}
$profiles=@(Get-ChildItem -LiteralPath "$repo/profiles" -File -Filter '*.json')
if($profiles.Count -ne 7){throw '需要七作配置。'}
$names=@{}
foreach($file in $profiles){
    $p=[IO.File]::ReadAllText($file.FullName) | ConvertFrom-Json
    if($p.Id -cne $file.BaseName -or $p.JP -ne ($p.Id+'.hcb') -or !$p.Title -or !$p.CN -or !$p.Exe -or
       !$p.First -or !$p.Count -or !$p.Menu.Exit -or !$p.Menu.Current -or !$p.Menu.List -or !$p.Packs.Count -or
       $p.Gallery.Kind -notin 'Trilogy','Astral','EH','Native'){throw "配置错误 $file"}
    if($p.Gallery.Kind -in 'Trilogy','Astral' -and (!$p.Gallery.Renderer -or $p.Gallery.Sites.Count -ne 10)){throw "鉴赏参数错误 $file"}
    if($p.Gallery.Kind -eq 'EH' -and (!$p.Gallery.Entry -or !$p.Gallery.Signature)){throw 'EH 入口错误。'}
    foreach($name in $p.JP,$p.CN){
        if($names[$name] -or [IO.Path]::GetFileName($name) -ne $name){throw "脚本名冲突 $name"}
        $names[$name]=$true
    }
}
$files=@(Get-ChildItem -LiteralPath $repo -File -Filter '*.md')
$files+=Get-ChildItem -LiteralPath "$repo/docs" -Recurse -File -Filter '*.md'
foreach($file in $files){
    $content=[IO.File]::ReadAllText($file.FullName)
    foreach($link in [regex]::Matches($content,'\]\(([^)]+)\)')){
        $path=$link.Groups[1].Value.Split('#')[0]
        if(!$path -or $path -match '^https?://'){continue}
        $target=Join-Path $file.DirectoryName $path
        if(!(Test-Path -LiteralPath $target)){throw "$($file.Name) 链接失效 $path"}
    }
}
foreach($folder in 'launcher','scripts','tools','tests','unlock'){
    if(!(Test-Path -LiteralPath "$repo/$folder")){continue}
    foreach($file in Get-ChildItem -LiteralPath "$repo/$folder" -Recurse -File -Filter '*.ps1'){
        $errors=$null
        $null=[Management.Automation.Language.Parser]::ParseFile($file.FullName,[ref]$null,[ref]$errors)
        if($errors){throw "$file $($errors.Message)"}
    }
}
Write-Output "$branch $version OK"
