# Steam 715580. All text comes from the player's own installation.
function Repair-MemoriaScript([byte[]]$Bytes){
    # Build 18442840 inserts PushNil + Call(staff2) between the first
    # and second lines. Keep all instruction addresses and the real ending.
    $intro=629121
    $ending=4697894
    $sequence='08-02-3D-66-07-00'
    if($Bytes.Length -ne 8621065 -or
       [BitConverter]::ToString($Bytes,$intro-5,12) -ne "02-A4-DD-04-00-$sequence-0E" -or
       [BitConverter]::ToString($Bytes,$ending,6) -ne $sequence){
        throw '[E214] Steam 开场或片尾脚本结构不符，已停止适配。'
    }
    [Array]::Clear($Bytes,$intro,6) # Opcode::Nop

    # Build 18442840 still computes Y = 695 + 23 * row and handles ten
    # hitboxes. Its unused font UI then overwrites Y with SD coordinates
    # and creates only seven text primitives at X=64. Reuse the space
    # occupied by those overrides. The sole caller is inside the picker.
    $start=563714
    if([BitConverter]::ToString($Bytes,563705,8) -ne '0C-09-0B-C2-01-17-AD-05' -or
       [BitConverter]::ToString($Bytes,564215,5) -ne '02-4B-9A-08-00' -or
       [BitConverter]::ToString($Bytes,566724,5) -ne '0B-B4-00-0C-18'){
        throw '[E214] Steam 字体列表脚本结构不符，已停止适配。'
    }
    $rows=[Collections.Generic.List[byte]]::new()
    $rows.AddRange([byte[]]$Bytes[563787..563799]) # Init + reset + create controls
    for($i=0;$i -lt 10;$i++){
        # Create text primitive 2535+i using slot 21+i at X=986.
        $rows.AddRange([byte[]]@(11,(231+$i),9,12,(21+$i),11,218,3))
        $rows.AddRange([byte[]]$Bytes[563807..563811]) # Call the HD text setup
    }
    for($i=0;$i -lt 10;$i++){
        $rows.AddRange([byte[]]@(11,(231+$i),9))
        $rows.AddRange([byte[]]$Bytes[563887..563892]) # PrimGroupIn 2561
    }
    if($start+$rows.Count -ne 563947){throw '[E214] Steam 字体列表长度不符。'}
    [Array]::Clear($Bytes,563705,$start-563705)
    $Bytes[563705]=4 # Return before the obsolete Y overrides
    $rows.CopyTo($Bytes,$start)
    [BitConverter]::GetBytes([int]$start).CopyTo($Bytes,564216)
    $Bytes[566725]=250 # Fit names within the 259-pixel highlight.

    # RFVP's built-in faces have negative IDs (-1 is the current face).
    # Open the first page for these, without listing the default twice.
    # Keep the original page calculation for installed fonts. Its scrollbar
    # routine already shows the thumb, so reuse the redundant draw and jump.
    [Array]::Copy($Bytes,563979,$Bytes,563989,45)
    ([byte[]]@(16,0,12,255,36,7)).CopyTo($Bytes,563979) # local 0 > -1
    [BitConverter]::GetBytes([int]564037).CopyTo($Bytes,563985)
    [BitConverter]::GetBytes([int]564017).CopyTo($Bytes,563999)
    [BitConverter]::GetBytes([int]564022).CopyTo($Bytes,564013)
    $Bytes[564034]=4
    [Array]::Clear($Bytes,564035,2)
}

function Assert-MemoriaChinese([string]$Path) {
    if(![IO.File]::Exists($Path) -or
       (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash -ne '7757FEA248F482B38285521FF412255A8BD3FEFFFE084DFC9F5FE357AA525343'){
        throw '[E215] 官中脚本缺失或版本不符。请选择 Steam 简中本篇 Build 18442840 的 Memoria.hcb。'
    }
}

function Get-MemoriaSteam([string]$Root,[string]$Data,[string]$Patch,[string]$Import,[string]$Mode,[bool]$DryRun,[bool]$Setup,[string]$Backup,[bool]$Window,[bool]$ForcePort=$false){
    $hd=Join-Path $Root 'Hoshimemo_HD.hcb'
    if(![IO.File]::Exists($hd)){return}
    $hash=(Get-FileHash -LiteralPath $hd -Algorithm SHA256).Hash
    $local=Join-Path $Data 'Steam-715580'
    if($hash -notin $memoriaStock,$memoriaAlternative){
        if([IO.File]::Exists((Join-Path $Root 'Memoria.exe')) -or $Setup -or $Import -or $Backup -or [IO.Directory]::Exists($local)){
            throw '[E214] 未识别的 Steam HD 脚本。当前支持本篇 Build 18442840，请检查版本和其他脚本补丁。'
        }
        return
    }
    $extra=@(Get-ChildItem -LiteralPath $Root -File -Force | Where-Object {
        $_.Extension -in '.hcb','.chb' -and $_.Name -notin 'Hoshimemo_HD.hcb','Memoria.hcb' -and !$_.Name.StartsWith('._')
    })
    foreach($file in $extra){
        if($file.Name -ne 'scn.hcb' -or !(Test-MemoriaPort $file.FullName)){
            throw "[E104] 无法识别额外脚本 $($file.Name)。请备份到子目录。仅兼容 HD Port 0.1.2 的标准版和可选回跳版 scn.hcb。"
        }
    }
    $cn=Join-Path $local 'Memoria.hcb'
    $old=Join-Path $Root 'Memoria.hcb'
    $lang=Join-Path $local 'language.txt'
    $cmd='"'+[IO.Path]::GetFullPath((Join-Path $Patch '../Favorite-HD.exe'))+'"'
    # Keep existing bilingual installs and their save format on the stock VM.
    $portOnly=$extra.Count -eq 1 -and !$Import -and !$Backup -and
        ![IO.File]::Exists($old) -and ![IO.File]::Exists($cn) -and
        ($Mode -eq 'gbk' -or ($Mode -eq 'auto' -and !([IO.File]::Exists($lang) -and [IO.File]::ReadAllText($lang).Trim() -eq 'en')))
    if($ForcePort -or ($portOnly -and !$Setup)){
        if($extra.Count -ne 1){throw '[E104] --steam-port 需要游戏根目录中的 HD Port 0.1.2 普通版或可选回跳版 scn.hcb。'}
        if($hash -ne $memoriaStock){throw '[E214] HD Port 直读需要 Steam 本篇英文 HD 原版。请勿与替换主脚本的方案一混装。'}
        $save=Join-Path $Root 'Favorite-HD-Data/Steam-715580-Port'
        return [pscustomobject]@{DirectPort=$true; Save=$save; Command=($cmd+' --steam-port %command%')
            Base=[pscustomobject]@{Port=$true; HD=$extra[0].FullName}}
    }
    $promptMode=if($Window -and $Setup){'Window'}else{'None'}
    $base=Resolve-MemoriaBase -Game $Root -Cache $local -Hash $hash -Backup $Backup -DryRun:$DryRun -Prompt $promptMode
    if($base.Note){Write-LaunchLog $base.Note}
    $cmd+=' %command%'
    if(!$Import -and [IO.File]::Exists($old)){$Import=$old}
    if($Import){
        Assert-MemoriaChinese $Import
        if(!$DryRun){
            [void][IO.Directory]::CreateDirectory($local)
            if(![IO.File]::Exists($cn)){
                [IO.File]::Copy($Import,$cn,$false)
                Write-LaunchLog '已导入 Steam 官中，保留源文件。'
            }
        }
    }
    if([IO.File]::Exists($cn)){Assert-MemoriaChinese $cn}
    elseif($DryRun -and $Import){$cn=$Import}
    else{$cn=$null}
    if($Mode -eq 'gbk' -and !$cn){throw '[E215] 中文模式需要先导入简中 Memoria.hcb。'}
    if(!$DryRun){
        [void][IO.Directory]::CreateDirectory($local)
        $option=Join-Path $local 'Steam-Launch-Options.txt'
        if(![IO.File]::Exists($option) -or [IO.File]::ReadAllText($option) -cne $cmd){
            [IO.File]::WriteAllText($option,$cmd,[Text.UTF8Encoding]::new($false))
        }
    }
    $english= !$cn -or $Mode -eq 'sjis' -or ($Mode -eq 'auto' -and [IO.File]::Exists($lang) -and [IO.File]::ReadAllText($lang).Trim() -eq 'en')
    $docs=[Environment]::GetFolderPath('MyDocuments')
    if(!$docs -and !$DryRun -and !$Setup){throw '[E401] 找不到 Windows 文档目录，无法定位 Steam 云存档。'}
    $save=if($docs){Join-Path $docs 'FAVORITE/Hoshizora no Memoria/save/RFVP-HD'}
    $sd=[IO.File]::Exists((Join-Path $Root 'graph.bin')) -and [IO.File]::Exists($old)
    return [pscustomobject]@{Chinese=$cn;English=$english;Preference=$lang;Save=$save;Command=$cmd;SD=$sd;Base=$base}
}

function Show-MemoriaSetup($SteamInfo,[bool]$Window){
    $status=if($SteamInfo.Chinese){'已导入官中。Alt+L 可切换后续文本。'}else{'当前仅英文。可导入自己的简中 Memoria.hcb。'}
    if($SteamInfo.Base.Port -and !$SteamInfo.Chinese){$status='检测到 HD Port 0.1.2。未导入官中时可直接使用 scn.hcb 和 RFVP 回跳。'}
    if($SteamInfo.SD){$status+=' 请将 Steam 游戏语言切换为英语，等待下载完成。'}
    elseif($SteamInfo.Base.Assets.Keys.Count -eq 270){
        $status+=[Environment]::NewLine+'英文原件缓存完整（英文脚本、269 项界面和 1 项 CG 资源）。'
    }
    if($SteamInfo.Base.Note){$status+=[Environment]::NewLine+$SteamInfo.Base.Note}
    $note=$status+[Environment]::NewLine+'Steam 游戏属性 → 启动选项'+[Environment]::NewLine+$SteamInfo.Command
    if(!$Window){Write-Output $note;return}
    Add-Type -AssemblyName System.Windows.Forms
    $answer=[Windows.Forms.MessageBox]::Show($note+[Environment]::NewLine+'是否复制启动选项？','Favorite HD · Steam','YesNo')
    if($answer -eq 'Yes'){[Windows.Forms.Clipboard]::SetText($SteamInfo.Command)}
}
