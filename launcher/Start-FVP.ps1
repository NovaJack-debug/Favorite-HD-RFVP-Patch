param(
    [Parameter(Mandatory=$true,Position=0)][string]$Game,
    [ValidateSet('auto','sjis','gbk','utf8')][string]$Encoding='auto',
    [switch]$OriginalProgress,
    [switch]$SteamEH,
    [switch]$SteamEHBili,
    [switch]$PrepareOnly,
    [switch]$WithRewindPlan,
    [switch]$CheckOnly,
    [switch]$Gui
)
$ErrorActionPreference='Stop'
if($SteamEHBili){$SteamEH=$true}
$logFile=$null
$selected=$null
$adapter=$null
$rewindPlan=$null
$stage='E100'
$hint='检查游戏主目录和读取权限。'
$folder=$Game
$nl=[Environment]::NewLine

function Write-LaunchLog([string]$Message){
    if(!$logFile){return}
    try{[IO.File]::AppendAllText($logFile,("$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') [$PID] $Message"+$nl),[Text.Encoding]::UTF8)}
    catch{ $script:logFile=$null }
}

function Open-LaunchLog([string]$Folder){
    try{
        [void][IO.Directory]::CreateDirectory($Folder)
        $path=Join-Path $Folder 'launch.log'
        [IO.File]::AppendAllText($path,'' ,[Text.Encoding]::UTF8)
        return $path
    }catch{return $null}
}

# Check file names and lengths without opening image/audio data. Ignore unrelated
# files, including the separate patch's original executables.
function Test-EHBiliAssets([string]$Root,[int]$Count){
    $rows=[IO.File]::ReadAllLines("$PSScriptRoot/eh_bili.csv",[Text.Encoding]::UTF8)
    if($rows.Count -ne $Count+1 -or $rows[0] -cne 'Key,Length'){throw '[E301] EH 资源清单不完整，请重新解压常规主包。'}
    $bad=[Collections.Generic.List[string]]::new()
    for($i=1;$i -lt $rows.Count;$i++){
        $key,$size=$rows[$i].Split(',')
        $file=[IO.FileInfo]::new([IO.Path]::Combine($Root,$key))
        if($key -eq 'graph/x嬛巭' -and !$file.Exists){
            $file=[IO.FileInfo]::new([IO.Path]::Combine($Root,'graph/x禁止'))
        }
        if(!$file.Exists -or $file.Length -ne [long]$size){$bad.Add($key)}
    }
    if($bad.Count){
        $sample=($bad | Select-Object -First 4) -join '、'
        throw "[E302] B 站 EH 汉化包有 $($bad.Count) 个资源缺失或大小不符（$sample）。请检查 $Root 下的 graph、graph_vis、graph_vis1 和 voice，避免多套一层文件夹。"
    }
}

try {
    $source=Get-Item -LiteralPath $Game -Force
    if(!$source.PSIsContainer){throw '[E100] 请选择游戏所在的文件夹。'}
    $folder=$source.FullName
    $data=Join-Path $folder 'Favorite-HD-Data'
    if(!$PrepareOnly){
        $logFile=Open-LaunchLog $data
        if(!$logFile){$logFile=Open-LaunchLog (Join-Path ([IO.Path]::GetTempPath()) 'Favorite-HD')}
    }
    $stage='E301';$hint='请完整解压主补丁，检查 Favorite-HD 中的启动脚本。'
    foreach($name in 'Check-Startup.ps1','Game-Scripts.ps1'){
        $helper=Join-Path $PSScriptRoot $name
        if(![IO.File]::Exists($helper)){throw "[E301] 缺少 $name。$hint"}
        . $helper
    }
    $files=@('VERSION','features.json','Start-FVP.ps1','Check-Startup.ps1','Game-Scripts.ps1','Adapt-HD.ps1')
    if($SteamEH){$files+='profiles/Hoshimemo_HD.json','profiles/HoshimemoEH_HD.json'}
    else{$files+=@(Get-ChildItem -LiteralPath (Join-Path $PSScriptRoot 'profiles') -File -Filter '*.json' | ForEach-Object {'profiles/'+$_.Name})}
    Test-FavoriteFiles $PSScriptRoot $files
    $version=[IO.File]::ReadAllText((Join-Path $PSScriptRoot 'VERSION')).Trim()
    $features=[IO.File]::ReadAllText((Join-Path $PSScriptRoot 'features.json')) | ConvertFrom-Json
    Write-LaunchLog "Favorite HD $version | $($features.branch) | $folder | $Encoding | PowerShell $($PSVersionTable.PSVersion)"
    $stage='E100';$hint='无法检查游戏目录，请确认安装位置和读取权限。'
    if($SteamEH -and ($features.branch -ne 'main' -or !(Test-Path -LiteralPath "$PSScriptRoot/Start-EH.ps1"))){throw '[E214] Steam EH 请使用 Memoria-Steam 合包。'}
    # Steam translations use the main script name. An explicit side-by-side
    # launch reads the translation separately and keeps the Steam root as base.
    $selected=Get-FavoriteGame $folder
    $id=$selected.Id
    $ehEnglish=$false
    $ehChinese=$false
    $ehPatched=$false
    $ehBytes=$null
    $ehBili=$false
    $scriptRoot=$folder
    if($SteamEH -and $id -eq 'HoshimemoEH_HD' -and $selected.HasJP -and $selected.SteamEnglish){
        $eh=$selected.SteamEnglish
        $translation=$selected.SteamChinese
        $bili=$selected.SteamBili
        if($SteamEHBili){
            $baseHash=(Get-FileHash -LiteralPath (Join-Path $folder $selected.JP)).Hash
            if($baseHash -notin $eh.SHA256,$selected.SteamEnglishPatched.SHA256,$translation.SHA256,$translation.OptionalSHA256,$bili.SHA256){
                throw '[E214] 请将 --steam-eh-bili 指向 Steam EH 版游戏，保留英文原版或已支持的 Steam 脚本。'
            }
            $scriptRoot=Join-Path (Split-Path $PSScriptRoot -Parent) 'EH-Bili'
            if(![IO.File]::Exists((Join-Path $scriptRoot $selected.JP))){
                throw "[E302] 未找到 $scriptRoot/$($selected.JP)。请把 B 站补丁内与该 HCB 同级的四个资源目录及 HCB 放入 EH-Bili。"
            }
        }
        $stage='E206';$hint='无法读取 EH 脚本，请检查文件占用和权限。'
        $ehPath=Join-Path $scriptRoot $selected.JP
        $ehBytes=[IO.File]::ReadAllBytes($ehPath)
        $sha=[Security.Cryptography.SHA256]::Create()
        try{$digest=[BitConverter]::ToString($sha.ComputeHash($ehBytes)).Replace('-','')}finally{$sha.Dispose()}
        $ehPatched=$digest -eq $selected.SteamEnglishPatched.SHA256
        if($ehPatched){$eh=$selected.SteamEnglishPatched}
        $ehEnglish=$digest -eq $eh.SHA256
        $ehBili=$digest -eq $bili.SHA256
        $ehChinese=$ehBili -or $digest -in $translation.SHA256,$translation.OptionalSHA256
        if(!$ehChinese -and !$ehEnglish -and $features.rewind){
            foreach($variant in $translation,$bili){
                if(!$variant.Size -or $ehBytes.Length -le $variant.Size -or $ehBytes.Length -gt ($variant.Size+65536)){continue}
                Test-FavoriteFiles $PSScriptRoot @('FVP-Player.exe','Prepare-Rewind.ps1','Legacy-Rewind.json')
                $probe=& "$PSScriptRoot/Prepare-Rewind.ps1" $ehBytes -ScriptPath $ehPath -PlanOnly -Project:($PrepareOnly -and !$WithRewindPlan)
                if($probe.Original -eq $variant.SHA256){
                    $ehBili=$probe.Original -eq $bili.SHA256
                    $ehChinese=$true
                    $rewindPlan=$probe
                    break
                }
            }
        }
    }
    if($SteamEHBili -and !$ehBili){throw '[E214] EH-Bili 中的 HCB 与已验证的 B 站补丁不匹配，请使用该包原件。'}
    $steamEdition=$ehEnglish -or $ehChinese
    if($SteamEH -and !$steamEdition){
        throw '[E214] 未识别的 Steam EH 脚本。支持英文版构建 18442878、对应官方补丁版、0.1.1 汉化和 B 站独立汉化包。'
    }
    if(!$steamEdition -and $Encoding -ne 'auto'){
        $selected=Get-FavoriteGame $folder $Encoding
    }
    if($ehChinese){
        if($Encoding -notin 'auto','gbk' -or $OriginalProgress){
            throw '[E214] Steam EH 汉化请使用自动或 GBK 模式和独立 RFVP 存档。'
        }
        $eh=if($ehBili){$bili}else{$translation}
        $selected.Menu=$translation.Menu
        $Encoding='gbk'
        $saveName=if($ehBili){'Steam-2138000-Bili'}else{'Steam-2138000-CN'}
        $data=Join-Path $data $saveName
        if($ehBili){Write-LaunchLog "EH loose assets | $scriptRoot"}
        Write-LaunchLog "Steam 2138000 | Chinese $($eh.Build) | RFVP rewind | $data"
    }elseif($ehEnglish){
        if($Encoding -notin 'auto','sjis' -or $OriginalProgress){
            throw '[E214] 当前是 Steam EH 英文脚本，请使用自动模式和独立 RFVP 存档。'
        }
        $selected.First=$eh.First
        $selected.Menu=$eh.Menu
        $selected.Gallery=$eh.Gallery
        $Encoding='sjis' # English dialogue, Shift-JIS resource identifiers
        $saveName=if($ehPatched){'Steam-2138000-Patched'}else{'Steam-2138000'}
        $data=Join-Path $data $saveName
        Write-LaunchLog "Steam 2138000 | English HD | build $($eh.Build) | $data"
    }
    $auto=$Encoding -eq 'auto'
    if($auto){$Encoding=if($selected.HasCN){'gbk'}else{'sjis'}}
    $scriptName=if($Encoding -eq 'gbk' -and !$ehChinese){$selected.CN}else{$selected.JP}
    $notice=$null
    if(!$selected.HasJP){
        $notice="未找到原版 $($selected.JP)，将直接使用汉化脚本 $scriptName。日文模式需要恢复原版脚本。"
    }elseif($auto -and !$selected.HasCN){
        $notice="未找到汉化脚本 $($selected.CN)，将启动日文版 $scriptName。如需中文，请安装本作对应的汉化补丁。"
    }
    if($steamEdition){
        Write-LaunchLog "$id | $scriptName | $Encoding | Steam 汉化=$ehChinese"
    }else{
        Write-LaunchLog "$id | $scriptName | $Encoding | 原版=$($selected.HasJP) 汉化=$($selected.HasCN)"
    }
    if($notice){Write-LaunchLog $notice}
    $files=@()
    if($ehBili){$files+='eh_bili.csv'}
    if($features.gallery -and $selected.Gallery.Kind -ne 'Native'){
        $adapter="Adapt-$($selected.Gallery.Kind)Gallery.ps1"
        $files+=$adapter
        if($selected.Gallery.Kind -eq 'EH'){$files+='eh-gallery-marker.nvsg'}
    }
    $probeRewind=$features.rewind -and !$ehEnglish
    if($probeRewind){$files+='Prepare-Rewind.ps1','Legacy-Rewind.json','FVP-Player.exe'}
    if($OriginalProgress){$files+='Import-Progress.ps1'}
    if(!$PrepareOnly){
        if(!$probeRewind){$files+='FVP-Player.exe'}
        if($features.fonts){$files+='Sync-Fonts.ps1','SystemFonts.cs'}
    }
    $stage='E301';$hint='请检查补丁文件是否完整并可读取。'
    Test-FavoriteFiles $PSScriptRoot $files
    $stage='E206';$hint="无法读取 $scriptName，请检查读取权限及文件占用。"
    if($steamEdition){
        $bytes=$ehBytes
    }else{
        $bytes=[IO.File]::ReadAllBytes((Join-Path $folder $scriptName))
    }
    $layout=Read-FavoriteLayout $bytes $selected $scriptName
    Write-LaunchLog "脚本长度=$($bytes.Length) 调用表=$($layout.Table) 追加数据=$($bytes.Length-$layout.End)"
    if($probeRewind){
        $stage='E207';$hint='回跳兼容检查失败。请检查脚本及配套播放器。'
        if(!$rewindPlan){
            $rewindPlan=& "$PSScriptRoot/Prepare-Rewind.ps1" $bytes -ScriptPath (Join-Path $scriptRoot $scriptName) -PlanOnly -Project:($PrepareOnly -and !$WithRewindPlan)
        }
        if($rewindPlan.Ignored){Write-LaunchLog '已忽略损坏或版本不符的回跳说明文件。'}
        elseif($rewindPlan.Verified){Write-LaunchLog '已核验脚本旁的回跳兼容说明。'}
        Write-LaunchLog "rewind compatibility | $($rewindPlan.Strategy)"
        $bytes=$rewindPlan.Bytes
        if($PrepareOnly -and !$WithRewindPlan -and $rewindPlan.Strategy -ne 'plain'){
            $layout=Read-FavoriteLayout $bytes $selected $scriptName
        }
    }
    if($Encoding -eq 'gbk'){
        if($ehChinese){
            $clean=if($rewindPlan){$rewindPlan.Original}else{
                $sha=[Security.Cryptography.SHA256]::Create()
                try{[BitConverter]::ToString($sha.ComputeHash($bytes)).Replace('-','')}finally{$sha.Dispose()}
            }
            if($clean -ne $eh.SHA256){throw "[E207] Steam EH 汉化普通版校验不符，请使用 $($eh.Build) 同版本汉化包主目录中的 HCB。"}
            $bytes=Expand-FavoriteTranslation $bytes $layout $selected
        }elseif($selected.HasJP){
            $stage='E206';$hint="无法读取原版 $($selected.JP)，请检查文件是否完整并可读取。"
            $original=[IO.File]::ReadAllBytes((Join-Path $folder $selected.JP))
            $native=Read-FavoriteLayout $original $selected $selected.JP
            # Preserve the original 1.10 relocation rules when both files exist.
            if($native.Table -eq $layout.Table -and $native.End -eq $original.Length -and $bytes.Length -gt $original.Length){
                $bytes=Expand-FavoriteTranslation $bytes $native $selected
            }elseif($layout.End -lt $bytes.Length -and $selected.CN.StartsWith('.')){
                throw "[E208] $scriptName 与 $($selected.JP) 的调用表位置或长度不匹配。请恢复同一 HD 版本的原版与汉化脚本。"
            }
        }else{
            $bytes=Expand-FavoriteTranslation $bytes $layout $selected
        }
    }
    $stage='E210';$hint="脚本 $scriptName 与菜单、字体或退出流程不兼容。请使用对应的 HD 版本并检查其他脚本补丁。"
    if($steamEdition -and $features.fonts){
        # RFVP's default system face is -1. Clamp the first list page before
        # the original scroll logic, keeping all external jump targets intact.
        $pc=[int]$selected.Menu.FontPage
        $widthSite=[int]$selected.Menu.FontWidth
        $signature=if($ehChinese){'0F-AB-05-10-00-1B-0C-0A-27-07'}else{'0F-AE-05-10-00-1B-0C-0A-27-07'}
        if([BitConverter]::ToString($bytes,$pc,10) -ne $signature -or
           [BitConverter]::ToString($bytes,$widthSite,5) -ne '0B-B4-00-0C-18'){
            throw '[E210] Steam EH 字体列表指令不匹配。'
        }
        [Array]::Copy($bytes,$pc,$bytes,($pc+10),45)
        ([byte[]]@(16,0,12,255,36,7)).CopyTo($bytes,$pc)
        [BitConverter]::GetBytes([int]($pc+58)).CopyTo($bytes,($pc+6))
        [BitConverter]::GetBytes([int]($pc+38)).CopyTo($bytes,($pc+20))
        [BitConverter]::GetBytes([int]($pc+43)).CopyTo($bytes,($pc+34))
        $bytes[$pc+55]=4
        [Array]::Clear($bytes,($pc+56),2)
        $bytes[$widthSite+1]=250
    }
    $bytes=& (Join-Path $PSScriptRoot 'Adapt-HD.ps1') $bytes $selected.Menu $features.fonts
    if($adapter){
        $stage='E211';$hint="脚本 $scriptName 的立绘鉴赏指令不兼容。请核对游戏与汉化版本。"
        $bytes=& (Join-Path $PSScriptRoot $adapter) $bytes $selected.Gallery
    }
    if($ehBili){
        $stage='E302';$hint='请检查 B 站 EH 汉化包的独立文件夹。'
        Test-EHBiliAssets $scriptRoot $bili.Files
    }elseif($ehPatched -or $ehChinese){
        # Check the active files, not the installer's staging/backup folders.
        $required=@{}
        foreach($asset in $selected.SteamEnglishPatched.Assets.PSObject.Properties){$required[$asset.Name]=$asset.Value}
        if($ehChinese){
            foreach($asset in $eh.Assets.PSObject.Properties){$required[$asset.Name]=$asset.Value}
        }
        $bad=@(foreach($asset in $required.Keys){
            $path=Join-Path $folder $asset
            if(![IO.File]::Exists($path) -or (Get-Item -LiteralPath $path).Length -ne $required[$asset]){$asset}
        })
        if($bad.Count){
            if($ehChinese){throw "[E302] Steam EH 汉化所需资源缺失或大小不符：$($bad -join '、')。请先完整安装官方补丁，再覆盖 0.1.1 汉化。"}
            throw "[E302] Steam EH 官方补丁安装不完整，以下文件缺失或大小不符：$($bad -join '、')。请核对安装目录并重新完整安装同版官方补丁。"
        }
    }
    if(!$PrepareOnly){
        $stage='E302';$hint='请检查游戏资源目录是否完整且可读。'
        Test-FavoriteAssets $folder $selected.Packs
        if($steamEdition){
            $baseAssets=@('HoshimemoEH_HD.exe','graph/title_start','graph/opt_sheet1','graph/opt_parts','graph/a_top_p1','movie/01.wmv')
            # The added loose folders only supplement these three Steam packs.
            if($ehBili){$baseAssets+='graph_vis.bin','graph_vis1.bin','voice.bin'}
            foreach($asset in $baseAssets){
                $path=Join-Path $folder $asset
                if(![IO.File]::Exists($path) -or !(Get-Item -LiteralPath $path).Length){
                    throw "[E302] Steam EH 资源缺失或为空：$asset。请在 Steam 中验证游戏文件完整性。"
                }
            }
        }
        foreach($dir in $data,"$data/save"){Test-FavoriteDirectory $dir}
        if($features.rewind){Test-FavoriteDirectory "$data/rewind-history"}
        if($features.fonts){Test-FavoriteDirectory "$PSScriptRoot/font-cache"}
        if($notice){
            Write-Warning $notice
            $modePath=Join-Path $data 'startup-notice.txt'
            if($Gui -and (![IO.File]::Exists($modePath) -or [IO.File]::ReadAllText($modePath) -ne $notice)){
                Add-Type -AssemblyName System.Windows.Forms
                [void][Windows.Forms.MessageBox]::Show($notice,'Favorite HD RFVP Patch','OK','Information')
                [IO.File]::WriteAllText($modePath,$notice)
            }
        }
        Write-LaunchLog "启动检查通过 | 适配后长度=$($bytes.Length)"
        if($CheckOnly){
            if($ehChinese){Write-Output "Steam 2138000 | Chinese $($eh.Build) | RFVP rewind | $data"}
            elseif($ehEnglish){Write-Output "Steam 2138000 | English HD | build $($eh.Build) | $data"}
            else{Write-Output "检查通过：$($selected.Title) | $scriptName | $Encoding | 日志 $logFile"}
            return
        }
    }
    if($OriginalProgress -and !(Test-Path -LiteralPath (Join-Path $data 'save/rfvp_global.bin'))){
        $stage='E402';$hint='无法导入原版进度。请检查 save/save.bin 的版本、文件完整性和存档写入权限。'
        & (Join-Path $PSScriptRoot 'Import-Progress.ps1') $folder $data $bytes
    }
    if($PrepareOnly){
        if($WithRewindPlan){return [pscustomobject]@{Bytes=$bytes;Plan=$rewindPlan.Wire;Strategy=$rewindPlan.Strategy}}
        return ,$bytes
    }

    $player=Join-Path $PSScriptRoot 'FVP-Player.exe'
    $start=New-Object Diagnostics.ProcessStartInfo
    $start.FileName=$player
    $start.WorkingDirectory=$folder
    $start.UseShellExecute=$false
    $start.RedirectStandardInput=$true
    $start.Arguments='--project-dir "'+$folder+'" --nls '+$Encoding+' --system-font --text-hidpi true'
    $start.EnvironmentVariables['FAVORITE_HD_DIRECT']='1'
    $start.EnvironmentVariables.Remove('FAVORITE_HD_REWIND_PLAN')
    if($rewindPlan.Wire){$start.EnvironmentVariables['FAVORITE_HD_REWIND_PLAN']=$rewindPlan.Wire}
    $start.EnvironmentVariables.Remove('FAVORITE_HD_UI_CN')
    $start.EnvironmentVariables.Remove('FAVORITE_HD_STEAM_EH')
    $start.EnvironmentVariables.Remove('FAVORITE_HD_EH_PATCH')
    $start.EnvironmentVariables.Remove('FAVORITE_HD_STEAM_PORT')
    if($steamEdition){
        foreach($key in 'FAVORITE_HD_STEAM_SAVE','FAVORITE_HD_MEMORIA_CN','FAVORITE_HD_LANGUAGE_FILE','FAVORITE_HD_ENGLISH','FAVORITE_MEMORIA_OVERLAY','FAVORITE_MEMORIA_KEYS','FAVORITE_MEMORIA_BASE','FAVORITE_MEMORIA_EN','FAVORITE_MEMORIA_INDEX'){
            $start.EnvironmentVariables.Remove($key)
        }
        $start.EnvironmentVariables['FAVORITE_HD_STEAM_EH']=if($ehBili){'bili'}elseif($ehChinese){'cn'}elseif($ehPatched){'patched'}else{'1'}
        if($SteamEHBili){$start.EnvironmentVariables['FAVORITE_HD_EH_PATCH']=$scriptRoot}
    }
    if($features.branch -eq 'main' -and !$steamEdition -and $Encoding -eq 'gbk' -and $id -in 'Hoshimemo_HD','HoshimemoEH_HD','iroseka','irohika','akaseka'){
        $start.EnvironmentVariables['FAVORITE_HD_UI_CN']=$id
    }
    if($logFile){$start.EnvironmentVariables['FAVORITE_HD_LOG']=$logFile}
    if($features.gallery -and $id -eq 'AstralAirFinale'){
        $start.EnvironmentVariables['FAVORITE_HD_FINALE']='1'
        $start.EnvironmentVariables.Remove('FAVORITE_HD_PORTRAITS')
        $main=$env:FAVORITE_HD_MAIN_DIR
        if(!$main -and $source.Parent){
            $matchesMain=@(Get-ChildItem -LiteralPath $source.Parent.FullName -Directory -ErrorAction SilentlyContinue |
                Where-Object { Test-FavoriteMain $_.FullName })
            if($matchesMain.Count -eq 1){$main=$matchesMain[0].FullName}
        }
        if($main -and (Test-FavoriteMain $main)){
            $start.EnvironmentVariables['FAVORITE_HD_PORTRAITS']=(Get-Item -LiteralPath $main).FullName
            Write-LaunchLog 'Finale 已指定本篇立绘资源。'
        }else{Write-LaunchLog 'Finale 未找到唯一本篇目录，将使用本地立绘。'}
    }
    $originalExe=Join-Path $folder $selected.Exe
    if($features.icons -and [IO.File]::Exists($originalExe)){$start.EnvironmentVariables['FAVORITE_HD_ICON']=$originalExe}
    if($features.gallery -and $selected.Gallery.Kind -eq 'EH'){
        $start.EnvironmentVariables['FAVORITE_HD_EH_MARKER']=Join-Path $PSScriptRoot 'eh-gallery-marker.nvsg'
    }
    if($features.fonts){
        $stage='E403';$hint='系统字体初始化失败。请检查 SystemFonts.cs 和 Favorite-HD/font-cache 写入权限。'
        $start.EnvironmentVariables['FAVORITE_HD_FONTS']=& (Join-Path $PSScriptRoot 'Sync-Fonts.ps1')
    }
    $stage='E501';$hint='无法启动 FVP-Player.exe。请检查安全软件隔离区和系统版本，重新解压 Windows x64 主补丁。'
    $process=[Diagnostics.Process]::Start($start)
    try {
        Write-LaunchLog "播放器 PID=$($process.Id)"
        $stage='E502';$hint='向播放器传入脚本失败。请确认启动器与播放器为同一版本，并检查日志。'
        $pipe=$process.StandardInput.BaseStream
        try{$pipe.Write($bytes,0,$bytes.Length)}finally{$pipe.Close()}
        $stage='E503';$hint='播放器异常退出。请检查资源包和显卡驱动，并在反馈时附上本次日志。'
        $process.WaitForExit()
        Write-LaunchLog "播放器退出码=$($process.ExitCode)"
        if($process.ExitCode -ne 0){throw "[E503] 播放器异常退出（退出码 $($process.ExitCode)）。请检查资源包和显卡驱动，并在反馈时附上本次日志。"}
    }finally{$process.Dispose()}
}catch{
    $detail=$_.Exception.Message
    $reason=if($detail -match '^\[E\d{3}\]'){$detail}else{"[$stage] $hint"}
    if(!$logFile -and !$PrepareOnly){$logFile=Open-LaunchLog (Join-Path ([IO.Path]::GetTempPath()) 'Favorite-HD')}
    Write-LaunchLog "$reason | $detail | $($_.InvocationInfo.ScriptName):$($_.InvocationInfo.ScriptLineNumber)"
    $message=$reason+$nl+"游戏目录：$folder"
    if($selected){$message+=$nl+"作品：$($selected.Title)　脚本：$scriptName"}
    if($logFile){$message+=$nl+"诊断日志：$logFile"}
    if($Gui){
        $output=[Text.Encoding]::UTF8.GetBytes($message)
        [Console]::OpenStandardError().Write($output,0,$output.Length)
        exit 1
    }
    throw $message
}
