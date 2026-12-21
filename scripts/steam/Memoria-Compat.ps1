# These are fingerprints, never scripts to be executed by the launcher.
. (Join-Path $PSScriptRoot 'Memoria-Assets.ps1')
$memoriaStock='9F25D1D2CE06337B08ED3F524A93DDCE61CAD47C59A38723A762071AEE3F872A'
$memoriaAlternative='16B5D4F754B0A341B0445107F1935C87547B0F26339026408C3236C31C52ED95'

$memoriaPortClean='6C9D8C50F2FA59DBFE9180528AA9E21BCCAC163979B99F7F5A8E86F1870FB98E'
function Test-MemoriaPort([string]$Path){
    if(![IO.File]::Exists($Path)){return $false}
    $length=(Get-Item -LiteralPath $Path).Length
    if($length -lt 4787586 -or $length -gt (4787586+65536)){return $false}
    if((Get-FileHash -LiteralPath $Path).Hash -in @(
        $memoriaPortClean,
        '83A7AA84503E07148F0A445C76F88D9B3243332B1E99A9F17BBAC4C0E30F9B56'
    )){return $true}
    if($length -eq 4787586 -or ![IO.File]::Exists("$PSScriptRoot/Prepare-Rewind.ps1")){return $false}
    Test-FavoriteFiles $PSScriptRoot @('FVP-Player.exe','Prepare-Rewind.ps1','Legacy-Rewind.json')
    $probe=& "$PSScriptRoot/Prepare-Rewind.ps1" ([IO.File]::ReadAllBytes($Path)) -ScriptPath $Path -PlanOnly
    return $probe.Original -eq $memoriaPortClean
}

function Resolve-MemoriaBase {
    param([string]$Game,[string]$Cache,[string]$Hash,[string]$Backup,
          [switch]$DryRun,[switch]$Extra,[ValidateSet('None','Window','Console')]$Prompt='None')
    if($Hash -notin $memoriaStock,$memoriaAlternative){throw '[E214] 未识别的 Steam HD 脚本，请检查本篇 Build 18442840。'}
    $name='Hoshimemo_HD.hcb'
    $target=Join-Path $Cache $name
    $installed=Join-Path $Game $name
    $port=Test-MemoriaPort (Join-Path $Game 'scn.hcb')
    $alternative=$Hash -eq $memoriaAlternative
    $sources=@($target,"$installed.bak","$Game/Favorite-HD-Data/Steam-715580/$name")
    if($Extra){$sources+="$Cache/../../Player/Favorite-HD-Data/Steam-715580/$name"}
    $sources=$sources | ForEach-Object {[IO.Path]::GetFullPath($_)} | Select-Object -Unique
    $hd=if(!$alternative){$installed}
    $other=$null
    foreach($file in $sources){
        if(![IO.File]::Exists($file)){continue}
        if((Get-FileHash -LiteralPath $file).Hash -ne $memoriaStock){
            if($file -eq $target){throw "[E217] 英文缓存版本不符，请先备份并移走 $target 再运行设置。"}
            continue
        }
        if(!$hd){$hd=$file}
        if($file -ne $target -and $file -ne "$installed.bak" -and !$other){$other=[IO.Path]::GetDirectoryName($file)}
    }
    $assets=Sync-MemoriaAssets $Game $Cache $other ([bool]$DryRun)
    if(!$Backup -and !$DryRun -and (!$hd -or $assets.MissingVis -or (($alternative -or $port) -and $assets.Missing))){
        if($Prompt -eq 'Window'){
            Add-Type -AssemblyName System.Windows.Forms
            $picker=New-Object Windows.Forms.OpenFileDialog
            try{
                $picker.Title=if(!$hd){'方案一已替换英文脚本，请选择备份的英文原版 Hoshimemo_HD.hcb'}else{'可选：从英文 HD 备份补齐界面和 CG，选择同目录的原版 Hoshimemo_HD.hcb'}
                $picker.Filter='Steam 英文 HD 原件|Hoshimemo_HD.hcb;Hoshimemo_HD.hcb.bak'
                $picker.RestoreDirectory=$true
                if($picker.ShowDialog() -eq 'OK'){$Backup=$picker.FileName}
            }finally{$picker.Dispose()}
        }elseif($Prompt -eq 'Console'){
            $Backup=Read-Host '检测到第三方覆盖。请拖入英文原版 Hoshimemo_HD.hcb 或备份目录以恢复原件，直接回车跳过'
        }
    }
    if($Backup){
        $Backup=[IO.Path]::GetFullPath($Backup.Trim().Trim('"'))
        if([IO.Directory]::Exists($Backup)){$Backup=Join-Path $Backup $name}
        if(![IO.File]::Exists($Backup) -or (Get-FileHash -LiteralPath $Backup).Hash -ne $memoriaStock){
            throw '[E217] 所选文件与英文原版 Hoshimemo_HD.hcb 不符。请使用 Steam 本篇 Build 18442840 的英文备份。'
        }
        $hd=$Backup
        $assets=Sync-MemoriaAssets $Game $Cache ([IO.Path]::GetDirectoryName($Backup)) ([bool]$DryRun)
    }
    if(!$hd -and !$Extra){
        throw '[E217] 方案一已覆盖英文脚本。双击 Steam-Setup.cmd 选择备份的原版 Hoshimemo_HD.hcb。若无备份，先备份第三方改动和存档，用 Steam 验证英文文件，运行设置后再装第三方补丁。'
    }
    if($hd -and !$DryRun -and ![IO.File]::Exists($target)){
        [void][IO.Directory]::CreateDirectory($Cache)
        $tmp="$target.$([guid]::NewGuid().ToString('N')).tmp"
        try{
            [IO.File]::Copy($hd,$tmp,$false)
            if((Get-FileHash -LiteralPath $tmp).Hash -ne $memoriaStock){throw '[E217] 英文脚本复制校验失败。'}
            [IO.File]::Move($tmp,$target)
        }finally{if([IO.File]::Exists($tmp)){[IO.File]::Delete($tmp)}}
    }
    $notes=@()
    if($alternative){$notes+='已识别方案一。'}
    if($port){$notes+='已识别 HD Port 0.1.2。'}
    if(!$hd){$notes+='缺少英文原件，当前仅支持中文。'}
    if(($alternative -or $port -or $assets.AlternativeVis) -and $assets.Missing){$notes+="缺少 $($assets.Missing) 项原版界面文件，部分界面沿用第三方版本，布局和语言切换可能不完整。"}
    if($assets.MissingVis){$notes+='方案一资源缺少 KOMOMO_e02c，请用英文 HD 备份补齐原版资源。'}
    return [pscustomobject]@{HD=$hd;Assets=$assets;Port=$port;Alternative=$alternative;Note=($notes -join ' ')}
}

function Set-MemoriaAssets($Start,$Base){
    foreach($key in 'FAVORITE_MEMORIA_BASE','FAVORITE_MEMORIA_KEYS'){$Start.EnvironmentVariables.Remove($key)}
    if(($Base.Port -or $Base.Alternative -or $Base.Assets.AlternativeVis) -and $Base.Assets.Keys.Count){
        $Start.EnvironmentVariables['FAVORITE_MEMORIA_BASE']=$Base.Assets.Root
        $Start.EnvironmentVariables['FAVORITE_MEMORIA_KEYS']=$Base.Assets.Keys -join ','
    }
}
