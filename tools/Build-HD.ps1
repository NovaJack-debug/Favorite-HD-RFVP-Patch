param(
    [Parameter(Mandatory=$true)][string]$Upstream,
    [Parameter(Mandatory=$true)][string]$Output,
    [switch]$Test,
    [string]$Python='python'
)
$ErrorActionPreference='Stop'
$repo=Split-Path $PSScriptRoot -Parent
$rev=[IO.File]::ReadAllText("$repo/UPSTREAM").Trim()
$source=Get-Item -LiteralPath $Upstream
$destination=$ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Output)
if($rev -notmatch '^[a-f0-9]{40}$'){throw 'UPSTREAM 需要完整提交号。'}
$features=[IO.File]::ReadAllText("$repo/features.json") | ConvertFrom-Json
if($source.PSIsContainer){
    $head=git -C $source.FullName rev-parse HEAD
    if($LASTEXITCODE -or $head -ne $rev){throw "需要 RFVP 提交 $rev"}
    $changed=git -C $source.FullName status --porcelain
    if($LASTEXITCODE -or $changed){throw '请提供干净的 RFVP 基线。'}
}else{
    $expected=[IO.File]::ReadAllText("$repo/tools/upstream.sha256").Trim()
    if($expected -ne ((Get-FileHash -LiteralPath $source.FullName -Algorithm SHA256).Hash+"  rfvp-$rev.zip")){
        throw '离线基线 ZIP 校验不符，请使用固定提交的 Git 副本。'
    }
}
$work=Join-Path ([IO.Path]::GetTempPath()) ('favorite-engine-'+[guid]::NewGuid().ToString('N'))
$tree=Join-Path $work 'source'
[void][IO.Directory]::CreateDirectory($tree)
$oldFlags=$env:CARGO_ENCODED_RUSTFLAGS
$oldStack=$env:RUST_MIN_STACK
try{
    if($source.PSIsContainer){
        git -C $source.FullName archive --format=tar "--output=$work/base.tar" $rev
        if($LASTEXITCODE){throw 'git archive 失败。'}
        tar -xf "$work/base.tar" -C $tree
    }else{tar -xf $source.FullName -C $tree --strip-components 1}
    if($LASTEXITCODE){throw '解压基线失败。'}
    Copy-Item -Path "$repo/engine/*" -Destination $tree -Recurse -Force
    if($features.fonts){
        $fonts=Join-Path $tree 'crates/rfvp/src/subsystem/resources/fonts'
        & $Python "$repo/tools/fix-fonts.py" --source $fonts "$work/fonts"
        if($LASTEXITCODE){throw '字体修复失败。请检查 Python 和 fontTools。'}
        Copy-Item -Path "$work/fonts/*" -Destination $fonts -Force
    }
    Push-Location $tree
    try{
        $target='x86_64-pc-windows-gnu'
        $common=@('--locked','--release','-p','rfvp','--target',$target)
        if(!$env:RUSTFLAGS -and !$oldFlags){
            $cargoHome=if($env:CARGO_HOME){$env:CARGO_HOME}else{Join-Path $HOME '.cargo'}
            # GUIDs in RUSTFLAGS invalidate every Cargo fingerprint on the next runner.
            $mapRoot=$tree
            if($env:GITHUB_ACTIONS -eq 'true'){
                $mapRoot=[IO.Path]::GetTempPath().TrimEnd('\')
            }
            $env:CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$mapRoot=rfvp"+[char]31+"--remap-path-prefix=$cargoHome=cargo"
            # Generated bindings can embed OUT_DIR even when sources are remapped.
            if($env:CARGO_TARGET_DIR -and [IO.Path]::IsPathRooted($env:CARGO_TARGET_DIR)){
                $env:CARGO_ENCODED_RUSTFLAGS+=[char]31+"--remap-path-prefix=$env:CARGO_TARGET_DIR=target"+[char]31+"--remap-path-prefix=$([IO.Path]::GetFullPath($env:CARGO_TARGET_DIR))=target"
            }
        }
        if($Test){
            $env:RUST_MIN_STACK='33554432'
            Write-Host "Testing VM with in-memory audio"
            cargo test @common --lib -- 'vm_runner::tests' 'hd_rewind::' 'memoria_extra::bili_overlay_priority' 'steam_ui::' 'interface_tab::' --test-threads=1 --nocapture
            if($LASTEXITCODE){throw 'VM 回归测试失败。'}
        }
        Write-Host "Building Windows player with desktop audio"
        cargo build @common --bin rfvp
        if($LASTEXITCODE){throw '播放器构建失败。'}
        $targetDir=if($env:CARGO_TARGET_DIR){$env:CARGO_TARGET_DIR}else{'target'}
        $player=(Get-Item -LiteralPath "$targetDir/$target/release/rfvp.exe").FullName
    }finally{Pop-Location}
    & "$PSScriptRoot/Package-HD.ps1" -Player $player -Output $destination
    & "$repo/tests/Test-Package.ps1" -Output $destination
}finally{
    $env:CARGO_ENCODED_RUSTFLAGS=$oldFlags
    $env:RUST_MIN_STACK=$oldStack
    $resolved=(Resolve-Path -LiteralPath $work).Path
    if($resolved -eq [IO.Path]::GetFullPath($work) -and
       [IO.Path]::GetDirectoryName($resolved) -eq [IO.Path]::GetTempPath().TrimEnd('\') -and
       [IO.Path]::GetFileName($resolved) -match '^favorite-engine-[0-9a-f]{32}$'){
        Remove-Item -LiteralPath $resolved -Recurse -Force
    }
}
