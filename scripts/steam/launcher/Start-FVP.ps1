param(
    [Parameter(Mandatory=$true,Position=0)][string]$Game,
    [ValidateSet('auto','sjis','gbk','utf8')][string]$Encoding='auto',
    [switch]$OriginalProgress,
    [switch]$PrepareOnly,
    [switch]$WithRewindPlan,
    [switch]$CheckOnly,
    [switch]$SteamEH,
    [switch]$SteamEHBili,
    [switch]$SteamSetup,
    [switch]$SteamPort,
    [string]$ImportSteamCN,
    [string]$ImportSteamHD,
    [switch]$Gui
)
$ErrorActionPreference='Stop'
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

try {
    $source=Get-Item -LiteralPath $Game -Force
    if(!$source.PSIsContainer){throw '[E100] 请选择游戏所在的文件夹。'}
    $folder=$source.FullName
    # Both games share one verified player. Route EH before opening the base
    # game's cache, reading its language preference or importing a script.
    $hasEH=[IO.File]::Exists((Join-Path $folder 'HoshimemoEH_HD.hcb'))
    $hasBase=[IO.File]::Exists((Join-Path $folder 'Hoshimemo_HD.hcb'))
    if($SteamEH -or $SteamEHBili -or ($hasEH -and !$hasBase)){
        if(!$hasEH -or $SteamSetup -or $SteamPort -or $ImportSteamCN -or $ImportSteamHD){
            throw '[E214] Steam-Setup.cmd 和 --steam-port 仅适用于本篇。Eternal Heart 请使用 Steam-EH.cmd 显示的启动选项。'
        }
        . (Join-Path $PSScriptRoot 'Check-Startup.ps1')
        Test-FavoriteFiles $PSScriptRoot @('Start-FVP.ps1','Start-EH.ps1')
        $ehArgs=@{Game=$folder;Encoding=$Encoding;SteamEH=$true;SteamEHBili=$SteamEHBili;Gui=$Gui;
                  PrepareOnly=$PrepareOnly;WithRewindPlan=$WithRewindPlan;CheckOnly=$CheckOnly;OriginalProgress=$OriginalProgress}
        & (Join-Path $PSScriptRoot 'Start-EH.ps1') @ehArgs
        return
    }
    if(!$hasBase){throw '[E214] 请用 Steam-Setup.cmd 设置本篇，或用 Steam-EH.cmd 查看 Eternal Heart 的启动选项。'}
    $data=Join-Path $folder 'Favorite-HD-Data'
    # In a standalone Steam installation keep the imported script and launch
    # preferences next to the launcher. Do not copy them into the game depot.
    if(([IO.File]::Exists((Join-Path $folder 'Memoria.exe')) -or [IO.File]::Exists((Join-Path $folder 'HoshiMemo_HD.exe'))) -and [IO.File]::Exists((Join-Path $folder 'Hoshimemo_HD.hcb'))){
        $data=Join-Path (Split-Path $PSScriptRoot -Parent) 'Favorite-HD-Data'
    }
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
    $files+='profiles/Hoshimemo_HD.json','profiles/HoshimemoEH_HD.json'
    Test-FavoriteFiles $PSScriptRoot $files
    $version=[IO.File]::ReadAllText((Join-Path $PSScriptRoot 'VERSION')).Trim()
    $features=[IO.File]::ReadAllText((Join-Path $PSScriptRoot 'features.json')) | ConvertFrom-Json
    Write-LaunchLog "Favorite HD $version | $($features.branch) | $folder | $Encoding | PowerShell $($PSVersionTable.PSVersion)"
    $stage='E100';$hint='无法检查游戏目录，请确认安装位置和读取权限。'
    $steamInfo=$null
    if($SteamPort -and ($SteamSetup -or $ImportSteamCN -or $ImportSteamHD -or $Encoding -notin 'auto','gbk')){
        throw '[E214] --steam-port 仅用于直接启动本篇 HD Port 中文脚本，请勿与导入或英文模式合用。'
    }
    if($features.branch -eq 'main' -and [IO.File]::Exists((Join-Path $folder 'Hoshimemo_HD.hcb'))){
        Test-FavoriteFiles $PSScriptRoot @('Steam-Memoria.ps1','Memoria-Compat.ps1','Memoria-Assets.ps1','Memoria-Assets.csv')
        . (Join-Path $PSScriptRoot 'Memoria-Compat.ps1')
        . (Join-Path $PSScriptRoot 'Steam-Memoria.ps1')
        if($SteamSetup -and $Gui -and !$ImportSteamCN -and
           ![IO.File]::Exists((Join-Path $folder 'Memoria.hcb')) -and
           ![IO.File]::Exists((Join-Path $data 'Steam-715580/Memoria.hcb'))){
            Add-Type -AssemblyName System.Windows.Forms
            $picker=New-Object Windows.Forms.OpenFileDialog
            try{
                $picker.Title='请选择 Steam 简中 Memoria.hcb，取消则跳过导入'
                $picker.Filter='Steam 简中脚本|Memoria.hcb'
                if($picker.ShowDialog() -eq 'OK'){$ImportSteamCN=$picker.FileName}
            }finally{$picker.Dispose()}
        }
        $steamInfo=Get-MemoriaSteam $folder $data $PSScriptRoot $ImportSteamCN $Encoding ([bool]$PrepareOnly) ([bool]$SteamSetup) $ImportSteamHD ([bool]$Gui) ([bool]$SteamPort)
    }
    $directPort=$steamInfo -and $steamInfo.DirectPort
    if($steamInfo){
        if($OriginalProgress){throw '[E402] Steam 存档与日版不同，不能直接导入原版进度。'}
        if($SteamSetup -or ($steamInfo.SD -and !$CheckOnly -and !$PrepareOnly)){
            Show-MemoriaSetup $steamInfo ([bool]$Gui)
            return
        }
        if($steamInfo.SD){throw '[E216] 已识别 Steam 简中资源，请先导入官中并切换至英语获取高清资源。'}
        $selected=Get-FavoriteGame $folder 'sjis' -SteamMemoria -KnownPort:$steamInfo.Base.Port
        if($directPort){
            $selected.CN='scn.hcb'
            $selected.HasCN=$true
            $Encoding='gbk'
            $display='HD Port 0.1.2 | RFVP rewind'
        }else{
            $selected.First=1613
            $selected.Menu=[pscustomobject]@{Exit=228021;Current=553489;List=566612}
            $Encoding='sjis'
            $display=if($steamInfo.English){'English'}else{'简体中文'}
        }
        Write-LaunchLog "Steam 715580 | $display | 存档 $($steamInfo.Save)"
    }else{
        if($SteamPort -or $SteamSetup -or $ImportSteamCN -or $ImportSteamHD){throw '[E214] 请选择 Steam 版星空的记忆本篇目录。'}
        $selected=Get-FavoriteGame $folder $Encoding
    }
    $id=$selected.Id
    $auto=$Encoding -eq 'auto'
    if($auto){$Encoding=if($selected.HasCN){'gbk'}else{'sjis'}}
    $scriptName=if($Encoding -eq 'gbk'){$selected.CN}else{$selected.JP}
    $notice=$null
    if(!$selected.HasJP){
        $notice="未找到原版 $($selected.JP)，将直接使用汉化脚本 $scriptName。日文模式需要恢复原版脚本。"
    }elseif($auto -and !$selected.HasCN){
        $notice="未找到汉化脚本 $($selected.CN)，将启动日文版 $scriptName。如需中文，请安装本作对应的汉化补丁。"
    }
    Write-LaunchLog "$id | $scriptName | $Encoding | 原版=$($selected.HasJP) 汉化=$($selected.HasCN)"
    if($notice){Write-LaunchLog $notice}
    $files=@()
    if($features.gallery -and $selected.Gallery.Kind -ne 'Native'){
        $adapter="Adapt-$($selected.Gallery.Kind)Gallery.ps1"
        $files+=$adapter
        if($selected.Gallery.Kind -eq 'EH'){$files+='eh-gallery-marker.nvsg'}
    }
    $probeRewind=$features.rewind -and (!$steamInfo -or $directPort)
    if($probeRewind){$files+='Prepare-Rewind.ps1','Legacy-Rewind.json','FVP-Player.exe'}
    if($OriginalProgress){$files+='Import-Progress.ps1'}
    if(!$PrepareOnly){
        if(!$probeRewind){$files+='FVP-Player.exe'}
        if($features.fonts){$files+='Sync-Fonts.ps1','SystemFonts.cs'}
    }
    $stage='E301';$hint='请检查补丁文件是否完整并可读取。'
    Test-FavoriteFiles $PSScriptRoot $files
    $stage='E206';$hint="无法读取 $scriptName，请检查读取权限及文件占用。"
    $scriptPath=if($steamInfo){$steamInfo.Base.HD}else{Join-Path $folder $scriptName}
    $bytes=[IO.File]::ReadAllBytes($scriptPath)
    $layout=Read-FavoriteLayout $bytes $selected $scriptName
    if($steamInfo -and !$directPort){Repair-MemoriaScript $bytes}
    Write-LaunchLog "脚本长度=$($bytes.Length) 调用表=$($layout.Table) 追加数据=$($bytes.Length-$layout.End)"
    if($probeRewind){
        $stage='E207';$hint='回跳兼容检查失败。请检查脚本及配套播放器。'
        if(!$rewindPlan){
            $rewindPlan=& "$PSScriptRoot/Prepare-Rewind.ps1" $bytes -ScriptPath $scriptPath -PlanOnly -Project:($PrepareOnly -and !$WithRewindPlan)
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
        if($directPort){
            $clean=if($rewindPlan){$rewindPlan.Original}else{
                $sha=[Security.Cryptography.SHA256]::Create()
                try{[BitConverter]::ToString($sha.ComputeHash($bytes)).Replace('-','')}finally{$sha.Dispose()}
            }
            if($clean -ne $memoriaPortClean){throw '[E207] HD Port 0.1.2 普通版校验不符，请检查 scn.hcb 和回跳兼容配置。'}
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
    $bytes=& (Join-Path $PSScriptRoot 'Adapt-HD.ps1') $bytes $selected.Menu $features.fonts
    if($adapter){
        $stage='E211';$hint="脚本 $scriptName 的立绘鉴赏指令不兼容。请核对游戏与汉化版本。"
        $bytes=& (Join-Path $PSScriptRoot $adapter) $bytes $selected.Gallery
    }
    if(!$PrepareOnly){
        $stage='E302';$hint='请检查游戏资源目录是否完整且可读。'
        Test-FavoriteAssets $folder $selected.Packs
        if($steamInfo){
            if(!$CheckOnly){Test-FavoriteDirectory (Join-Path $steamInfo.Save 'save')}
            if($CheckOnly){Write-Output "Steam 715580 | $display | $($steamInfo.Command) | $($steamInfo.Save) $($steamInfo.Base.Note)"}
        }
        Test-FavoriteDirectory $data
        if(!$steamInfo){Test-FavoriteDirectory "$data/save"}
        if($directPort){Test-FavoriteDirectory "$($steamInfo.Save)/rewind-history"}
        elseif($features.rewind -and (!$steamInfo -or !$CheckOnly)){Test-FavoriteDirectory "$folder/Favorite-HD-Data/rewind-history"}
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
        if($CheckOnly){Write-Output "检查通过：$($selected.Title) | $scriptName | $Encoding | 日志 $logFile";return}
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
    foreach($key in 'FAVORITE_HD_MEMORIA_CN','FAVORITE_HD_LANGUAGE_FILE','FAVORITE_HD_ENGLISH','FAVORITE_HD_STEAM_SAVE','FAVORITE_MEMORIA_EN','FAVORITE_MEMORIA_OVERLAY','FAVORITE_MEMORIA_INDEX','FAVORITE_MEMORIA_BASE','FAVORITE_MEMORIA_KEYS'){
        $start.EnvironmentVariables.Remove($key)
    }
    foreach($key in 'FAVORITE_HD_STEAM_PORT','FAVORITE_HD_STEAM_EH','FAVORITE_HD_UI_CN'){$start.EnvironmentVariables.Remove($key)}
    if($directPort){
        $start.EnvironmentVariables['FAVORITE_HD_STEAM_PORT']='1'
        $start.EnvironmentVariables['FAVORITE_HD_STEAM_SAVE']=$steamInfo.Save
    }elseif($steamInfo){
        Set-MemoriaAssets $start $steamInfo.Base
        $start.EnvironmentVariables['FAVORITE_HD_STEAM_SAVE']=$steamInfo.Save
        if($steamInfo.Chinese){
            $start.EnvironmentVariables['FAVORITE_HD_MEMORIA_CN']=$steamInfo.Chinese
            $start.EnvironmentVariables['FAVORITE_HD_LANGUAGE_FILE']=$steamInfo.Preference
            if($steamInfo.English){$start.EnvironmentVariables['FAVORITE_HD_ENGLISH']='1'}
        }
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
