param([ValidateSet('main','origin/main')][string]$Source='main',[switch]$Apply)
$ErrorActionPreference='Stop'
$repo=Split-Path $PSScriptRoot -Parent
Push-Location $repo
try{
    $branch=git branch --show-current
    if($branch -notin 'hd-text','adaptive-text','gallery-zoom','text-rewind','window-icons'){throw '请在专题分支中执行。'}
    $dirty=git status --porcelain --untracked-files=all
    if($LASTEXITCODE -or $dirty){throw '工作区有未提交的改动，已停止。'}
    $rev=git rev-parse --verify "$Source^{commit}"
    if($LASTEXITCODE -or !$rev){throw "无法读取 $Source"}
    $files=[IO.File]::ReadAllLines("$PSScriptRoot/Shared-Files.txt")
    $sourceFiles=@(git ls-tree -r --name-only $rev -- @files)
    if($LASTEXITCODE -or $sourceFiles.Count -ne $files.Count){throw '来源缺少共用文件，未执行覆盖。'}
    foreach($file in $files){
        if($file -notmatch '^[a-zA-Z0-9_.-]+(/[a-zA-Z0-9_.-]+)*$' -or $file.Contains('..')){throw "无效路径 $file"}
        if((Test-Path -LiteralPath $file) -and !(git ls-files -- $file)){throw "路径已有未跟踪文件 $file"}
    }
    $paths=@(git diff --no-renames --name-only HEAD $rev -- @files)
    if($LASTEXITCODE){throw '无法比较分支。'}
    if(!$paths.Count){Write-Output "$branch 已与 $Source 同步。";return}
    git diff --stat HEAD $rev -- @paths
    if(!$Apply){Write-Output '预览完成。核对后加 -Apply 执行。';return}
    git restore "--source=$rev" --worktree -- @paths
    if($LASTEXITCODE){throw '同步失败，请检查 git status。'}
    Write-Output '已更新工作区，请审阅 git diff 和 git status。'
}finally{Pop-Location}
