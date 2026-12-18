param([ValidateSet('','origin/')][string]$Prefix='')
$ErrorActionPreference='Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
try{
    $files=[IO.File]::ReadAllLines("$PSScriptRoot/Shared-Files.txt")
    $base=$Prefix+'main'
    $version=git show "$base`:VERSION"
    if($LASTEXITCODE -or !$version){throw '无法读取 main 的 VERSION。'}
    foreach($branch in 'main','hd-text','adaptive-text','gallery-zoom','text-rewind','window-icons'){
        $ref=$Prefix+$branch
        $feature=git show "$ref`:features.json" | Out-String | ConvertFrom-Json
        if($LASTEXITCODE -or $feature.branch -ne $branch){throw "$ref 分支信息错误。"}
        $readme=git show "$ref`:README.md" | Out-String
        if($readme -notmatch '/releases/latest' -or ($branch -ne 'main' -and !$readme.Contains("（$branch）"))){throw "$ref README 错误。"}
        $listed=@(git ls-tree -r --name-only $ref -- @files)
        if($LASTEXITCODE -or $listed.Count -ne $files.Count){throw "$ref 缺少共用文件。"}
        git diff --exit-code --name-only $base $ref -- @files
        if($LASTEXITCODE){throw "$ref 有未同步的共用文件。"}
        Write-Output "$ref $version OK"
    }
}finally{Pop-Location}
