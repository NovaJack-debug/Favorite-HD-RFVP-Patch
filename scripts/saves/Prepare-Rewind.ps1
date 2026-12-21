param([Parameter(Mandatory=$true)][byte[]]$Bytes,[string]$ScriptPath,[switch]$PlanOnly,[switch]$Project)
$ErrorActionPreference='Stop'
# The verified player doubles as a headless bytecode reader. No script is run.
if($Bytes.Length -gt 67108864){throw '[E207] HCB 超过回跳检查的 64 MiB 上限。'}
$start=New-Object Diagnostics.ProcessStartInfo
$start.FileName=Join-Path $PSScriptRoot 'FVP-Player.exe'
$start.Arguments='--rewind-plan'
$start.WorkingDirectory=$PSScriptRoot
$start.UseShellExecute=$false
$start.CreateNoWindow=$true
$start.RedirectStandardInput=$true
$start.RedirectStandardOutput=$true
$start.RedirectStandardError=$true
$start.EnvironmentVariables.Remove('FAVORITE_HD_REWIND_DESCRIPTOR')
$start.EnvironmentVariables.Remove('FAVORITE_HD_REWIND_PLAN')
if($ScriptPath -and [IO.File]::Exists("$ScriptPath.rfvp-rewind.json")){
    $start.EnvironmentVariables['FAVORITE_HD_REWIND_DESCRIPTOR']="$ScriptPath.rfvp-rewind.json"
}
$process=[Diagnostics.Process]::Start($start)
try{
    $out=$process.StandardOutput.ReadToEndAsync()
    $err=$process.StandardError.ReadToEndAsync()
    $pipe=$process.StandardInput.BaseStream
    try{$pipe.Write($Bytes,0,$Bytes.Length)}finally{$pipe.Close()}
    if(!$process.WaitForExit(15000)){$process.Kill();throw '[E207] 回跳结构检查超时。'}
    if($process.ExitCode -ne 0){
        throw "[E207] 无法安全接管回跳，请使用同一汉化版本的普通脚本。原文件和存档未改动。$($err.Result.Trim())"
    }
    $lines=$out.Result.Trim() -split '\r?\n'
    $plan=$lines[0] | ConvertFrom-Json
    if($plan.strategy -notin 'metadata','dynamic','fixed','plain' -or $plan.original -notmatch '^[0-9a-f]{64}$'){
        throw '[E207] 播放器未返回有效的回跳信息，请重新解压同一套补丁。'
    }
}finally{$process.Dispose()}

if($PlanOnly){
    $wire=if($plan.strategy -ne 'plain'){$lines[0]}
    $verified=$start.EnvironmentVariables.ContainsKey('FAVORITE_HD_REWIND_DESCRIPTOR') -and $lines.Count -eq 1
    $info=[pscustomobject]@{Original=$plan.original; Strategy=$plan.strategy; Wire=$wire; Ignored=($lines.Count -gt 1); Verified=$verified; Bytes=$Bytes}
    if(!$Project -or !$wire){return $info}
}
# Diagnostic API only. Compare a logical projection to an unmodified script.
# A normal launch sends the untouched hooks and appended block to the VM.
if($plan.strategy -eq 'plain'){return ,$Bytes}
$size=$Bytes.Length-($plan.end-$plan.start)
$view=New-Object byte[] $size
[Array]::Copy($Bytes,0,$view,0,[int]$plan.start)
if($plan.end -lt $Bytes.Length){
    [Array]::Copy($Bytes,[int]$plan.end,$view,[int]$plan.start,($Bytes.Length-[int]$plan.end))
    [BitConverter]::GetBytes([int]$plan.start).CopyTo($view,0)
}
foreach($edit in $plan.edits){([byte[]]$edit[1]).CopyTo($view,[int]$edit[0])}
if($PlanOnly){$info.Bytes=$view;$info.Wire=$null;return $info}
return ,$view
