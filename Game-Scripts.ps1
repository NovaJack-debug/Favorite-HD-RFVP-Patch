# Shared by the launcher and the optional unlock utility. Windows PowerShell 5.1.
function Get-FavoriteGame {
    param([string]$Root, [string]$Language='auto')
    # The two counts describe the save layout. They identify the game independently of the filename.
    $profiles = @(
        @('Hoshimemo_HD','星空的记忆 HD',1611,1456,'.Hoshimemo_HD.hcb'),
        @('HoshimemoEH_HD','星空的记忆 Eternal Heart HD',1613,1837,'.HoshimemoEH_HD.hcb'),
        @('iroseka','五彩斑斓的世界 HD',1549,1471,'.iroseka.hcb'),
        @('irohika','五彩斑斓的曙光 HD',1661,1536,'.irohika.hcb'),
        @('akaseka','你朱眸里的五彩世界 HD',1690,1978,'.akaseka.hcb'),
        @('WhiteEternity','星辰恋曲的白色永恒 HD',1867,2060,'WhiteEternity-CN.chb'),
        @('AstralAirFinale','星辰恋曲的白色永恒 Finale HD',1935,2813,'AstralAir_FHD_Finale-CN.chb')
    )
    $scripts = @(Get-ChildItem -LiteralPath $Root -File -Force | Where-Object {
        $_.Extension -in '.hcb','.chb' -and !$_.Name.StartsWith('._')
    } | Select-Object -ExpandProperty Name)
    $candidates = @(foreach($p in $profiles) {
        $jp = $p[0]+'.hcb'
        if($jp -in $scripts -or $p[4] -in $scripts) {
            [pscustomobject]@{ Id=$p[0]; Title=$p[1]; First=$p[2]; Count=$p[3]
                JP=$jp; CN=$p[4]; HasJP=($jp -in $scripts); HasCN=($p[4] -in $scripts) }
        }
    })
    if(!$scripts.Count){throw '[E101] 未找到游戏脚本。请将补丁放到游戏主目录，保留原版 HCB 或配套汉化脚本（点号开头的 HCB 或白永的 CN.chb）。'}
    if(!$candidates.Count){throw "[E102] 不支持的脚本名：$($scripts -join '、')。请确认是支持的七作 HD 版，恢复原文件名。"}
    if($candidates.Count -gt 1){throw "[E103] 检测到多部作品：$($scripts -join '、')。请将每部游戏分别放在自己的目录。"}
    $game=$candidates[0]
    $others=@($scripts | Where-Object {$_ -notin $game.JP,$game.CN})
    if($others.Count){throw "[E104] 《$($game.Title)》目录另有脚本：$($others -join '、')。请将备份移到子目录，只保留本作的 $($game.JP) 和／或 $($game.CN)。"}
    if($Language -eq 'sjis' -and !$game.HasJP){throw "[E105] 日文模式需要 $($game.JP)。请恢复原版脚本，或用自动模式启动 $($game.CN)。"}
    if($Language -eq 'gbk' -and !$game.HasCN){throw "[E106] 中文模式需要 $($game.CN)。请安装对应汉化，或用自动模式启动 $($game.JP)。"}
    return $game
}

function Read-FavoriteLayout {
    param([byte[]]$Bytes,$Game,[string]$Name)
    if($Bytes.Length -lt 4){throw "[E201] $Name 为空或文件头不完整。请从原安装包恢复该文件。"}
    $table=[BitConverter]::ToUInt32($Bytes,0)
    if($table -lt 4 -or $table -gt $Bytes.Length-13){throw "[E202] $Name 的脚本表位置异常。请检查文件是否完整、是否为 HD 版。"}
    $entry=[BitConverter]::ToUInt32($Bytes,$table)
    if($entry -lt 4 -or $entry -ge $Bytes.Length -or $Bytes[$table+8] -ne 14 -or
       [BitConverter]::ToUInt16($Bytes,$table+4) -ne $Game.First -or
       [BitConverter]::ToUInt16($Bytes,$table+6) -ne $Game.Count){
        throw "[E203] $Name 与《$($Game.Title)》的 HD 脚本结构不符。请检查游戏版本和汉化是否配套，勿直接改名。"
    }
    # All supported HD scripts share the same 148 syscall descriptors including the terminator.
    # Authenticate only this ABI, not the translated text, title or code.
    $calls=$table+11+$Bytes[$table+10]
    $end=$calls+2012
    if($end -gt $Bytes.Length){throw "[E204] $Name 的系统调用表被截断。请重新解压完整脚本。"}
    $sha=[Security.Cryptography.SHA256]::Create()
    try{$abi=[BitConverter]::ToString($sha.ComputeHash($Bytes,$calls,2012)).Replace('-','')}
    finally{$sha.Dispose()}
    if($abi -ne 'a581002d0cfa36837d78336e9d9a1a0cbb46166939bc1149856896318508c5f9'){
        throw "[E205] $Name 的系统调用表不兼容。请使用本作支持的 HD 版脚本，检查是否混入其他引擎或补丁。"
    }
    return [pscustomobject]@{Table=[int]$table; End=[int]$end}
}

function Expand-FavoriteTranslation {
    param([byte[]]$Bytes,$Layout,$Game)
    if($Layout.End -eq $Bytes.Length){return ,$Bytes}
    # Move the script-visible boundary beyond appended translated code. Keep absolute jumps intact.
    $size=$Layout.End-$Layout.Table
    $newTable=$Bytes.Length+1
    $result=New-Object byte[] ($newTable+$size)
    $Bytes.CopyTo($result,0)
    [Array]::Copy($Bytes,$Layout.Table,$result,$newTable,$size)
    [BitConverter]::GetBytes([int]$newTable).CopyTo($result,0)
    if($Game.CN.StartsWith('.')){
        $title=[Text.Encoding]::GetEncoding(936).GetBytes($Game.Title)
        if($title.Length -lt $result[$newTable+10]){
            [Array]::Clear($result,$newTable+11,$result[$newTable+10])
            $title.CopyTo($result,$newTable+11)
        }
    }
    return ,$result
}
