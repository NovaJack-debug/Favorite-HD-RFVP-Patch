param(
    [ValidateSet('HD','SD')][string]$Mode='HD',
    [string]$Game,[string]$Source,
    [switch]$ImportSD,[switch]$CheckOnly,[switch]$PrepareOnly,[switch]$Unlocked
)
$ErrorActionPreference='Stop'
if($Unlocked -and ($Mode -ne 'HD' -or $ImportSD -or $PrepareOnly)){throw '独立鉴赏档仅用于 HD 模式。'}
$homeDir=Split-Path $PSScriptRoot -Parent
$data=Join-Path $homeDir 'Data'
[void][IO.Directory]::CreateDirectory($data)
. "$PSScriptRoot/Import-Pack.ps1"
function Assert-Asset([string]$Path,[string]$Hash,[string]$Hint){
    if(![IO.File]::Exists($Path) -or (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash -ne $Hash){
        throw "$Hint ($Path)"
    }
}
$configPath="$data/local.json"
$settings=if(Test-Path -LiteralPath $configPath){Get-Content -LiteralPath $configPath -Raw -Encoding UTF8|ConvertFrom-Json}
if(!$Game){$Game=$settings.Game}
if(!$Game){$Game=Read-Host '请输入 Steam 本篇目录'}
$Game=[IO.Path]::GetFullPath($Game.Trim().Trim('"'))
$cache="$data/LocalSD.bin"
$manifest=@(Import-Csv -LiteralPath "$PSScriptRoot/SD.csv")
if($manifest.Count -ne 244 -or (Get-Content "$PSScriptRoot/Index.txt").Count -ne 244){throw '补丁清单有误'}
if($ImportSD){
    if(!$Source){$Source=Join-Path $Game 'graph_vis.bin'}
    $Source=$Source.Trim().Trim('"')
    if([IO.Directory]::Exists($Source)){$Source=Join-Path $Source 'graph_vis.bin'}
    if(![IO.File]::Exists($cache)){
        Assert-Asset $Source '98DC0A10E20224AF8F30049C4F05BAEFE999DE1CDD3307769E56925CF5FE1DE5' '[S01] 请切换为 Steam 简体中文并下载完成，或拖入简中原版 graph_vis.bin。请勿使用英文版或其他覆盖包'
    }
    Import-LocalPack $Source $cache $manifest
    Write-Output '244 项已校验并缓存。接下来请恢复 Steam 英文 HD 版，再运行 Start-SD.cmd。'
    return
}
. "$PSScriptRoot/Memoria-Compat.ps1"
if(![IO.File]::Exists("$Game/Hoshimemo_HD.hcb")){throw '[E01] 缺少 Steam 本篇 Hoshimemo_HD.hcb'}
$hash=(Get-FileHash -LiteralPath "$Game/Hoshimemo_HD.hcb").Hash
$base=Resolve-MemoriaBase -Game $Game -Cache $data -Hash $hash -Extra -DryRun:$PrepareOnly
Assert-Asset "$Game/graph_vis1.bin" '7888AFD280F5E412CB9EE0CD69AFC4885FF7AB2E5A9E1A4188A33AC691819341' '[E02] 需要原版高清资源包'
if(!$base.Assets.AlternativeVis -and (!(Test-Path -LiteralPath "$Game/graph_vis.bin") -or (Get-Item -LiteralPath "$Game/graph_vis.bin").Length -ne 1972841655)){throw '[E03] 请先恢复 Steam 英文 HD 资源。'}
foreach($asset in 'graph','graph_bs','graph_vis2.bin','graph_bg.bin','voice.bin','voice2.bin','se.bin','bgm.bin'){
    if(!(Test-Path -LiteralPath (Join-Path $Game $asset))){throw "缺少 $asset"}
}
if($Mode -eq 'HD'){
    $pack=Join-Path $data 'LocalHD.bin'
    if([IO.File]::Exists($pack)){
        Assert-Asset $pack 'BA13727C144DFE31D741D8A42114074304E604C729D595A5CDDDE63780690454' '[H02] 高清补全包损坏，请从本机备份重新解压 Data/LocalHD.bin'
        Assert-Asset "$PSScriptRoot/Index.txt" '4BFFBFEE3CCEA457A11D863366369C30FE178855BB12D7D03E28145EC03960A8' '[H03] 高清补全清单有误'
        if([IO.File]::Exists("$data/AlbumHD.bin")){
            Assert-Asset "$data/AlbumHD.bin" '291D2A9E6F69176DA481D33C6648CA0FA9B2CEB182E010DFBAAC93590332D13F' '[H05] 鉴赏资源损坏，请重新解压鉴赏修复包'
            $albumInfo=' | AlbumHD.bin (8)'
        }
    }else{
        # Compatibility with the first test kit, which mounted the original pack.
        if(!$Source){$Source=$settings.HD}
        if(!$Source){throw '[H04] 缺少 Data/LocalHD.bin，请恢复本机高清补全包。'}
        $pack=$Source.Trim().Trim('"')
        if([IO.Directory]::Exists($pack)){$pack=Join-Path $pack 'graph_vis1.bin'}
        $pack=[IO.Path]::GetFullPath($pack)
        Assert-Asset $pack 'FE0406137D91BD6EBB69C849A7EBC86C18F204F0CF0FEDB9F27E0F4BBA63DE70' '[H01] 日版 HD 资源缺失或版本不符'
    }
}else{
    if(![IO.File]::Exists($cache)){throw '[S02] 还未导入简中原版，请先运行 Import-SD.cmd。'}
    Test-LocalPack $cache $manifest
    $pack=$cache
}
$scriptFile="$data/Story.hcb"
$cnFile="$data/Memoria.hcb"
Assert-Asset $scriptFile $memoriaAlternative '[E04] 需要所支持的本机中文脚本，见使用说明'
Assert-Asset $cnFile '7757FEA248F482B38285521FF412255A8BD3FEFFFE084DFC9F5FE357AA525343' '[E05] 需要本机 Steam 官中脚本提供设置标签'
$bytes=[IO.File]::ReadAllBytes($scriptFile)
$menu=[pscustomobject]@{Exit=228431;Current=556437;List=569634}
$bytes=& "$PSScriptRoot/Adapt-HD.ps1" $bytes $menu $true
if($bytes.Length -ne 4154241){throw '[E06] 脚本适配失败'}
if($PrepareOnly){return ,$bytes}
$player="$PSScriptRoot/FVP-Player.exe"
Assert-Asset $player ([IO.File]::ReadAllText("$PSScriptRoot/player.sha256").Trim()) '[E07] 播放器校验失败'
$save=[IO.Path]::GetFullPath("$data/Profile-$Mode")
if($Unlocked){
    $save=[IO.Path]::GetFullPath("$data/Profile-HD-Unlocked")
    $template=Join-Path $PSScriptRoot 'Hoshimemo_HD.bin'
    Assert-Asset $template 'CD4D8F5677DFCB32246FEFECAFF4D56A2771B54922EF6ECE9BC4DF914EB7196F' '[U01] 缺少或损坏的星忆 HD 通关模板，请重新解压配套解锁包'
    $table=[BitConverter]::ToInt32($bytes,0)
    function Test-AlbumSave([string]$Path){
        $r=[IO.BinaryReader]::new([IO.File]::OpenRead($Path))
        try{
            if($r.BaseStream.Length -lt 22 -or $r.ReadUInt16() -ne 1 -or
               $r.ReadUInt32() -ne [BitConverter]::ToUInt32($bytes,$table+4) -or
               $r.ReadUInt64() -ne [BitConverter]::ToUInt16($bytes,$table+6)){return $false}
            $r.BaseStream.Position=$r.BaseStream.Length-8
            return ($r.ReadUInt32() -eq ($r.BaseStream.Length-8) -and
                    [Text.Encoding]::ASCII.GetString($r.ReadBytes(4)) -ceq 'RFVG')
        }finally{$r.Dispose()}
    }
    if(!(Test-AlbumSave $template)){throw '[U02] 通关模板与当前脚本不兼容。'}
    $progress=Join-Path $save 'save/rfvp_global.bin'
    if([IO.File]::Exists($progress)){
        if(!(Test-AlbumSave $progress)){throw '[U03] 独立鉴赏档异常，请备份后移走 Profile-HD-Unlocked 再试。'}
    }elseif(!$CheckOnly){
        [void][IO.Directory]::CreateDirectory("$save/save")
        [IO.File]::Copy($template,$progress,$false)
    }
}
$languageFile=Join-Path $save 'language.txt'
$english=$base.HD -and [IO.File]::Exists($languageFile) -and [IO.File]::ReadAllText($languageFile).Trim() -eq 'en'
if($base.Note){Write-Output $base.Note}
if($CheckOnly){
    $lang=if($english){'en'}else{'zh'}
    $display=if($base.HD){"Alt+L ($lang)"}else{'仅中文'}
    Write-Output "$Mode OK | 244 | $([IO.Path]::GetFileName($pack))$albumInfo | $display | $save"
    return
}
[void][IO.Directory]::CreateDirectory("$save/save")
[void][IO.Directory]::CreateDirectory("$save/rewind-history")
$start=New-Object Diagnostics.ProcessStartInfo
$start.FileName=$player
$start.WorkingDirectory=$Game
$start.UseShellExecute=$false
$start.RedirectStandardInput=$true
$start.Arguments='--project-dir "'+$Game+'" --nls gbk --system-font --text-hidpi true'
foreach($key in 'FAVORITE_HD_LANGUAGE_FILE','FAVORITE_HD_ENGLISH','FAVORITE_HD_FINALE','FAVORITE_HD_EH_MARKER','FVP_HCB_ROOT','FAVORITE_MEMORIA_EN','FAVORITE_HD_STEAM_PORT','FAVORITE_HD_STEAM_EH'){
    $start.EnvironmentVariables.Remove($key)
}
$start.EnvironmentVariables['FAVORITE_HD_DIRECT']='1'
$start.EnvironmentVariables.Remove('FAVORITE_HD_REWIND_PLAN')
$start.EnvironmentVariables['FAVORITE_HD_STEAM_SAVE']=$save
Set-MemoriaAssets $start $base
if($base.HD){
    $start.EnvironmentVariables['FAVORITE_HD_LANGUAGE_FILE']=$languageFile
    $start.EnvironmentVariables['FAVORITE_MEMORIA_EN']=$base.HD
}
if($english){
    $start.EnvironmentVariables['FAVORITE_HD_ENGLISH']='1'
}
$start.EnvironmentVariables['FAVORITE_HD_MEMORIA_CN']=$cnFile
$start.EnvironmentVariables['FAVORITE_MEMORIA_OVERLAY']=$pack
$start.EnvironmentVariables['FAVORITE_MEMORIA_INDEX']="$PSScriptRoot/Index.txt"
$start.EnvironmentVariables['FAVORITE_HD_LOG']="$save/player.log"
$start.EnvironmentVariables['FAVORITE_HD_FONTS']=& "$PSScriptRoot/Sync-Fonts.ps1"
$process=[Diagnostics.Process]::Start($start)
try {
    $pipe=$process.StandardInput.BaseStream
    try{$pipe.Write($bytes,0,$bytes.Length)}finally{$pipe.Close()}
    $process.WaitForExit()
    if($process.ExitCode -ne 0){throw "播放器异常退出。日志在 $save/player.log"}
}finally{$process.Dispose()}
