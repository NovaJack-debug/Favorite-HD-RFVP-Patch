param([string]$Game,[string]$Script,[string]$Chinese,[string]$HD,[string]$ImportSteamHD,[switch]$SkipBackupPrompt)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/Memoria-Compat.ps1"
$root=Split-Path $PSScriptRoot -Parent
$data=Join-Path $root 'Data'
[void][IO.Directory]::CreateDirectory($data)
function Import-ScriptFile([string]$File,[string]$Name,[string]$Digest){
    $target=Join-Path $data $Name
    if([IO.File]::Exists($target)){
        if((Get-FileHash -LiteralPath $target).Hash -ne $Digest){throw "已有 $Name 版本不符。请先手动备份移走。"}
        return
    }
    if(!$File){$File=Read-Host "请输入 $Name 的来源文件路径"}
    $File=$File.Trim().Trim('"')
    if(!(Test-Path -LiteralPath $File -PathType Leaf)){throw "找不到 $File"}
    $tmp="$target.$([Guid]::NewGuid().ToString('N')).tmp"
    try{
        if($File.EndsWith('.7z',[StringComparison]::OrdinalIgnoreCase) -and $Name -eq 'Story.hcb'){
            $psi=New-Object Diagnostics.ProcessStartInfo
            $psi.FileName="$env:SystemRoot\System32\tar.exe"
            $psi.UseShellExecute=$false
            $psi.CreateNoWindow=$true
            $psi.RedirectStandardOutput=$true
            $psi.Arguments='-xOf "' + [IO.Path]::GetFullPath($File) + '" "*/Hoshimemo_HD.hcb"'
            $out=[IO.File]::Open($tmp,[IO.FileMode]::CreateNew)
            try{
                $p=[Diagnostics.Process]::Start($psi)
                try{
                    $stream=$p.StandardOutput.BaseStream
                    $buffer=[byte[]]::new(65536)
                    while(($n=$stream.Read($buffer,0,$buffer.Length)) -gt 0){
                        if($out.Position+$n -gt 4154226){throw '脚本长度不符'}
                        $out.Write($buffer,0,$n)
                    }
                    $p.WaitForExit()
                    if($p.ExitCode){throw '读取 7z 失败'}
                }finally{$p.StandardOutput.Close();$p.Dispose()}
            }finally{$out.Dispose()}
        }else{
            if((Get-FileHash -LiteralPath $File).Hash -ne $Digest){throw "输入文件版本不匹配 $Name"}
            [IO.File]::Copy($File,$tmp,$false)
        }
        if((Get-FileHash -LiteralPath $tmp).Hash -ne $Digest){throw "不支持的脚本版本 $Name"}
        [IO.File]::Move($tmp,$target)
    }finally{if([IO.File]::Exists($tmp)){[IO.File]::Delete($tmp)}}
}
if(!$Game){$Game=Read-Host 'Steam 本篇目录'}
$Game=[IO.Path]::GetFullPath($Game.Trim().Trim('"'))
if(!(Test-Path -LiteralPath "$Game/Hoshimemo_HD.hcb")){throw '游戏目录错误'}
$hash=(Get-FileHash -LiteralPath "$Game/Hoshimemo_HD.hcb").Hash
$promptMode=if($SkipBackupPrompt){'None'}else{'Console'}
$base=Resolve-MemoriaBase -Game $Game -Cache $data -Hash $hash -Backup $ImportSteamHD -Extra -Prompt $promptMode
if($base.Note){Write-Output $base.Note}
if($base.HD -and $base.Assets.Keys.Count -eq 270){Write-Output '英文原件缓存完整（英文脚本、269 项界面和 1 项 CG 资源）。'}
if(!$Script -and $base.Alternative){$Script="$Game/Hoshimemo_HD.hcb"}
if(!$Chinese){
    foreach($source in @("$Game/Memoria.hcb","$root/../Player/Favorite-HD-Data/Steam-715580/Memoria.hcb","$Game/Favorite-HD-Data/Steam-715580/Memoria.hcb")){
        if([IO.File]::Exists($source)){$Chinese=$source;break}
    }
}
if(!$Script -and ![IO.File]::Exists("$data/Story.hcb")){$Script=Read-Host '请拖入 B 站任一原始 7z 或其中的 Hoshimemo_HD.hcb'}
Import-ScriptFile $Script 'Story.hcb' $memoriaAlternative
Import-ScriptFile $Chinese 'Memoria.hcb' '7757FEA248F482B38285521FF412255A8BD3FEFFFE084DFC9F5FE357AA525343'
$settings=@{Game=$Game}
if([IO.File]::Exists("$root/Start-HD.cmd") -and ![IO.File]::Exists("$data/LocalHD.bin")){
    if(!$HD){$HD=Read-Host '未导入高清包。仅使用 SD 或稍后导入请直接回车，旧版直接挂载可填日版 HD 目录'}
    if($HD){$settings.HD=$HD.Trim().Trim('"')}
}
[IO.File]::WriteAllText("$data/local.json",($settings|ConvertTo-Json),[Text.UTF8Encoding]::new($false))
Write-Output '已完成本地配置。请先使用 Check 命令检查。'
