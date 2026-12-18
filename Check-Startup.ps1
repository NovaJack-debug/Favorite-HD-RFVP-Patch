# Preflight checks for the Windows desktop package.
function Test-FavoriteFiles {
    param([string]$Folder,[string[]]$Names)
    $bad=@(foreach($file in $Names){
        $path=Join-Path $Folder $file
        if(![IO.File]::Exists($path) -or (Get-Item -LiteralPath $path -Force).Length -eq 0){$file}
    })
    if($bad.Count){throw "[E301] 补丁文件缺失或为空：$($bad -join '、')。请重新完整解压 1.11 主补丁，检查安全软件隔离区。"}
    # Local source builds can run without the distribution manifest.
    $manifest=Join-Path $Folder 'files.sha256'
    if([IO.File]::Exists($manifest)){
        $hashes=@{}
        foreach($line in [IO.File]::ReadAllLines($manifest)){
            if($line -match '^([a-f0-9]{64})  (.+)$'){$hashes[$Matches[2]]=$Matches[1]}
        }
        foreach($file in $Names){
            if(!$hashes.ContainsKey($file) -or
               (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $Folder $file)).Hash -ne $hashes[$file]){
                throw "[E304] $file 与 1.11 主包校验记录不一致。请避免混用多个版本，重新完整解压主补丁并保留 Favorite-HD-Data。"
            }
        }
    }
}

function Test-FavoriteDirectory {
    param([string]$Folder)
    try{
        [void][IO.Directory]::CreateDirectory($Folder)
        $path=Join-Path $Folder ([IO.Path]::GetRandomFileName())
        $stream=[IO.FileStream]::new($path,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,
            [IO.FileShare]::None,4096,[IO.FileOptions]::DeleteOnClose)
        try{$stream.WriteByte(0)}finally{$stream.Dispose()}
    }catch{throw "[E401] 无法写入 $Folder 。请检查目录权限、磁盘空间和文件保护设置，或将游戏放在可写目录。"}
}

function Test-FavoriteAssets {
    param([string]$Root,[string]$Id)
    $packs=@('graph','graph_bg','graph_bs','graph_vis','bgm','bgm2','se','se_env','se_sys','voice')
    if($Id -in 'WhiteEternity','AstralAirFinale'){$packs+='graph_sd','graph_vis2','voice_sv'}
    else{
        $packs+='graph_vis1'
        if($Id -ne 'akaseka'){$packs+='graph_vis2'}
    }
    if($Id -in 'irohika','WhiteEternity'){$packs+='graph_vis3'}
    if($Id -eq 'Hoshimemo_HD'){$packs+='voice2'}
    $missing=@()
    foreach($name in $packs){
        $file=Join-Path $Root "$name.bin"
        if(![IO.File]::Exists($file)){
            # RFVP also supports unpacked resources.
            $loose=Join-Path $Root $name
            if([IO.Directory]::Exists($loose) -and (Get-ChildItem -LiteralPath $loose -File -Force | Select-Object -First 1)){continue}
            $missing+="$name.bin"
            continue
        }
        try{
            $reader=[IO.BinaryReader]::new([IO.File]::OpenRead($file))
            try{
                $count=$reader.ReadUInt32()
                $names=$reader.ReadUInt32()
                $length=$reader.BaseStream.Length
                $end=8L+12L*$count+$names
                if(!$count -or !$names -or $end -gt $length){throw 'index'}
                # The final indexed entry also catches a truncated payload in sequential packs.
                $reader.BaseStream.Position=8L+12L*($count-1)
                $key=$reader.ReadUInt32()
                $offset=[long]$reader.ReadUInt32()
                $size=$reader.ReadUInt32()
                if($key -ge $names -or $offset+$size -gt $length){throw 'entry'}
            }finally{$reader.Dispose()}
        }catch{throw "[E303] 无法读取 $name.bin 或资源索引不完整。请检查文件占用和读取权限，必要时从游戏安装包恢复该文件。"}
    }
    if($missing.Count){throw "[E302] 缺少游戏资源：$($missing -join '、')。请确认补丁位于游戏主目录，并从游戏安装包补齐文件。"}
}

function Test-FavoriteMain([string]$Folder){
    return ([IO.File]::Exists((Join-Path $Folder 'WhiteEternity.hcb')) -or
            [IO.File]::Exists((Join-Path $Folder 'WhiteEternity-CN.chb'))) -and
            [IO.File]::Exists((Join-Path $Folder 'graph_bs.bin'))
}
