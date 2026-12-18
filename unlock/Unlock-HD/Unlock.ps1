param([ValidateSet('Install','Restore','Menu')]$Action='Menu')
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot -Parent
$helper=Join-Path $PSScriptRoot 'Game-Scripts.ps1'
if(![IO.File]::Exists($helper)){throw '[E301] 缺少 Unlock-HD/Game-Scripts.ps1，请重新解压完整的 1.11 解锁包。'}
. $helper
$game=Get-FavoriteGame $root
$template=Join-Path $PSScriptRoot ($game.Id+'.bin')
if(!(Test-Path -LiteralPath $template)){throw "[E301] 缺少 $($game.Id).bin，请重新解压完整的解锁包。"}
if(Get-Process FVP-Player -ErrorAction SilentlyContinue | Where-Object Path -eq (Join-Path $root "Favorite-HD/FVP-Player.exe")){throw '请先退出 RFVP 播放器。'}
$b=[IO.File]::ReadAllBytes($template)
$scriptName=if($game.HasJP){$game.JP}else{$game.CN}
$h=[IO.File]::ReadAllBytes((Join-Path $root $scriptName))
$p=(Read-FavoriteLayout $h $game $scriptName).Table
if($b.Length -lt 14 -or [BitConverter]::ToUInt32($h,$p+4) -ne [BitConverter]::ToUInt32($b,2) -or [Text.Encoding]::ASCII.GetString($b,$b.Length-4,4) -ne 'RFVG'){throw '[E404] 解锁模板与当前游戏不匹配，请重新解压配套的解锁包。'}
$d=Join-Path $root 'Favorite-HD-Data/save'
$f=Join-Path $d 'rfvp_global.bin'
$bak=$f+'.before-unlock'
if($Action -eq 'Menu'){
 Write-Host $game.Title '仅替换 RFVP 全局进度（含已读、设置）。手动档和原版存档不变。'
 $Action=switch(Read-Host '1 备份并解锁，2 恢复解锁前进度，其他键退出'){'1'{'Install'}'2'{'Restore'}default{return}}
}
if(!$Action){return}
[void][IO.Directory]::CreateDirectory($d)
if($Action -eq 'Install'){
 if([IO.File]::Exists($bak)){throw '已保留解锁前进度。如需重新安装请先恢复。'}
 $tmp=Join-Path $d ([IO.Path]::GetRandomFileName())
 [IO.File]::WriteAllBytes($tmp,$b)
 try{
 if([IO.File]::Exists($f)){[IO.File]::Replace($tmp,$f,$bak)}
 else{[IO.File]::Open($bak,'CreateNew').Dispose();[IO.File]::Move($tmp,$f)}
 }finally{if([IO.File]::Exists($tmp)){[IO.File]::Delete($tmp)}}
 Write-Host '已安装。请用 Favorite-HD.exe 启动。'
}else{
 if(![IO.File]::Exists($bak)){throw '没有解锁前备份。'}
 $archive=$f+'.unlocked-'+[Guid]::NewGuid().ToString('N')
 if((Get-Item -LiteralPath $bak).Length -eq 0){
 if([IO.File]::Exists($f)){[IO.File]::Move($f,$archive)}
 [IO.File]::Delete($bak)
 }elseif([IO.File]::Exists($f)){[IO.File]::Replace($bak,$f,$archive)}
 else{[IO.File]::Move($bak,$f)}
 Write-Host '已恢复。解锁期间的全局进度另存于 save 下。'
}
