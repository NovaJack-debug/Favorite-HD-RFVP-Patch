param(
    [Parameter(Mandatory=$true,Position=0)][string]$Game,
    [ValidateSet('auto','sjis','gbk','utf8')][string]$Encoding='auto',
    [switch]$OriginalProgress,
    [switch]$PrepareOnly
)
$ErrorActionPreference='Stop'
$source=Get-Item -LiteralPath $Game
if (!$source.PSIsContainer) { throw 'Select a game directory.' }
$scripts=@(Get-ChildItem -LiteralPath $source.FullName -File -Filter '*.hcb' | Where-Object { !$_.Name.StartsWith('.') })
if ($scripts.Count -ne 1) { throw 'Expected one main HCB script.' }
$scriptFile=$scripts[0]
$translation=Join-Path $source.FullName ('.'+$scriptFile.Name)
if ($Encoding -eq 'auto') {
    $Encoding=if(Test-Path -LiteralPath $translation){'gbk'}else{'sjis'}
}
$inputScript=if($Encoding -eq 'gbk' -and (Test-Path -LiteralPath $translation)){$translation}else{$scriptFile.FullName}
$sha=[Security.Cryptography.SHA256]::Create()
$key=[BitConverter]::ToString($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($source.FullName.ToUpperInvariant()))).Replace('-','').Substring(0,12)
$dest=Join-Path $PSScriptRoot "games/$($scriptFile.BaseName)-$key-$Encoding"
[void][IO.Directory]::CreateDirectory($dest)
$baseCopy=$dest
if($OriginalProgress) {
    $dest=$baseCopy+'-original-progress'
    [void][IO.Directory]::CreateDirectory($dest)
}
function Copy-Asset($file,$target) {
    if (Test-Path -LiteralPath $target) {
        $existing=Get-Item -LiteralPath $target
        if ($existing.Length -eq $file.Length -and $existing.LastWriteTimeUtc -eq $file.LastWriteTimeUtc) { return }
    }
    if ($OriginalProgress -and !(Test-Path -LiteralPath $target)) {
        $cached=Join-Path $baseCopy ($target.Substring($dest.Length+1))
        if (Test-Path -LiteralPath $cached -PathType Leaf) {
            $asset=Get-Item -LiteralPath $cached
            if($asset.Length -eq $file.Length -and $asset.LastWriteTimeUtc -eq $file.LastWriteTimeUtc) {
                New-Item -ItemType HardLink -Path $target -Target $cached | Out-Null
                return
            }
        }
    }
    if(Test-Path -LiteralPath $target){[IO.File]::Delete($target)}
    # The engine opens these game archives and movies only for reading.
    # Always unlink an old destination before replacing it.
    if ($scriptFile.BaseName -in 'irohika','akaseka' -and
        $file.Extension -in '.bin','.wmv','.mpg','.mpeg','.mp4' -and
        $file.FullName.StartsWith($source.FullName+'\',[StringComparison]::OrdinalIgnoreCase) -and
        [IO.Path]::GetPathRoot($file.FullName) -eq [IO.Path]::GetPathRoot($target)) {
        try { New-Item -ItemType HardLink -Path $target -Target $file.FullName -ErrorAction Stop | Out-Null; return }
        catch { Write-Verbose "Hard link unavailable for $target" }
    }
    Copy-Item -LiteralPath $file.FullName -Destination $target
}
Get-ChildItem -LiteralPath $source.FullName -File | Where-Object Extension -in '.bin','.ani' | ForEach-Object {
    Copy-Asset $_ (Join-Path $dest $_.Name)
}
foreach ($folder in 'movie','graph','graph_bs','graph_bg','graph_vis','font','voice','se','bgm','static') {
    $assets=Join-Path $source.FullName $folder
    if (Test-Path -LiteralPath $assets -PathType Container) {
        foreach ($file in (Get-ChildItem -LiteralPath $assets -File -Recurse)) {
            $target=Join-Path $dest ($file.FullName.Substring($source.FullName.Length+1))
            [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($target))
            Copy-Asset $file $target
        }
    }
}
# TextFontCount enumerates the project font directory. OS fallback fonts alone
# cannot appear in the script's font picker.
$fontDir=Join-Path $dest 'font'
[void][IO.Directory]::CreateDirectory($fontDir)
foreach($name in 'simhei.ttf','msyh.ttc','simsun.ttc') {
    $face=Join-Path ($env:WINDIR+'\Fonts') $name
    if(Test-Path -LiteralPath $face) {
        Copy-Asset (Get-Item -LiteralPath $face) (Join-Path $fontDir ("00-system-"+$name))
    }
}
& (Join-Path $PSScriptRoot 'Sync-Fonts.ps1') $fontDir
$scriptTarget=Join-Path $dest $scriptFile.Name
# Native Chinese loaders allow translated jump targets beyond the syscall table.
# RFVP uses the table offset as its bytecode limit. Preserve all absolute addresses.
$bytes=[IO.File]::ReadAllBytes($inputScript)
if ($inputScript -eq $translation) {
    $bytes=& (Join-Path $PSScriptRoot 'Prepare-Rewind.ps1') $bytes
    $original=[IO.File]::ReadAllBytes($scriptFile.FullName)
    $table=[BitConverter]::ToInt32($original,0)
    if ($table -eq [BitConverter]::ToInt32($bytes,0) -and $table -ge 4 -and $original.Length -gt $table+11 -and $bytes.Length -gt $original.Length) {
        $pos=$table+11+$original[$table+10]
        $calls=[BitConverter]::ToUInt16($original,$pos)
        $pos+=2
        for($i=0;$i -lt $calls;$i++) { $pos+=2+$original[$pos+1] }
        if ($pos+2 -eq $original.Length -and [BitConverter]::ToUInt16($original,$pos) -eq 0) {
            $size=$original.Length-$table
            $newTable=$bytes.Length+1
            $expanded=New-Object byte[] ($newTable+$size)
            $bytes.CopyTo($expanded,0)
            $bytes=$expanded
            [Array]::Copy($bytes,$table,$bytes,$newTable,$size)
            [BitConverter]::GetBytes([int]$newTable).CopyTo($bytes,0)
            $labels=@{Hoshimemo_HD='星空的记忆 HD'; HoshimemoEH_HD='星空的记忆 Eternal Heart HD'; iroseka='五彩斑斓的世界 HD'; irohika='五彩斑斓的曙光 HD'; akaseka='你朱眸里的五彩世界 HD'}
            if ($labels.ContainsKey($scriptFile.BaseName)) {
                $title=[Text.Encoding]::GetEncoding(936).GetBytes($labels[$scriptFile.BaseName])
                if($title.Length -lt $bytes[$newTable+10]) {
                    [Array]::Clear($bytes,$newTable+11,$bytes[$newTable+10])
                    $title.CopyTo($bytes,$newTable+11)
                }
            }
        }
    }
}
$bytes=& (Join-Path $PSScriptRoot 'Adapt-HD.ps1') $bytes $scriptFile.BaseName
$bytes=& (Join-Path $PSScriptRoot 'Adapt-TrilogyGallery.ps1') $bytes $scriptFile.BaseName
if($scriptFile.BaseName -eq 'HoshimemoEH_HD'){
    $bytes=& (Join-Path $PSScriptRoot 'Adapt-EHGallery.ps1') $bytes $dest
}
[IO.File]::WriteAllBytes($scriptTarget,$bytes)
if($OriginalProgress -and !(Test-Path -LiteralPath (Join-Path $dest 'save/rfvp_global.bin'))) {
    & (Join-Path $PSScriptRoot 'Import-Progress.ps1') $source.FullName $dest $scriptTarget
}
Write-Output $dest
if (!$PrepareOnly) {
    Start-Process -FilePath (Join-Path $PSScriptRoot 'FVP-Player.exe') -WorkingDirectory $dest -ArgumentList @('--project-dir',('"{0}"' -f $dest),'--nls',$Encoding,'--system-font','--text-hidpi','true')
}





