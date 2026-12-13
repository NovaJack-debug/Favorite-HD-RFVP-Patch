param(
    [Parameter(Mandatory=$true,Position=0)][string]$Game,
    [ValidateSet('auto','sjis','gbk','utf8')][string]$Encoding='auto',
    [switch]$OriginalProgress,
    [switch]$PrepareOnly
)
$ErrorActionPreference='Stop'
$source=Get-Item -LiteralPath $Game -Force
if (!$source.PSIsContainer) { throw 'Select a game directory.' }
$scripts=@(Get-ChildItem -LiteralPath $source.FullName -Force -File -Filter '*.hcb' | Where-Object { !$_.Name.StartsWith('.') })
if ($scripts.Count -ne 1) { throw 'Expected one main HCB script.' }
$scriptFile=$scripts[0]
$translation=Join-Path $source.FullName ('.'+$scriptFile.Name)
$astral=@{WhiteEternity='WhiteEternity-CN.chb';AstralAirFinale='AstralAir_FHD_Finale-CN.chb'}
if($astral.ContainsKey($scriptFile.BaseName)){
    $translation=Join-Path $source.FullName $astral[$scriptFile.BaseName]
}
if ($Encoding -eq 'auto') {
    $Encoding=if(Test-Path -LiteralPath $translation){'gbk'}else{'sjis'}
}
$inputScript=if($Encoding -eq 'gbk' -and (Test-Path -LiteralPath $translation)){$translation}else{$scriptFile.FullName}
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
    $bytes=& (Join-Path $PSScriptRoot 'Adapt-EHGallery.ps1') $bytes
}
$bytes=& (Join-Path $PSScriptRoot 'Adapt-AstralGallery.ps1') $bytes $scriptFile.BaseName
$data=Join-Path $source.FullName 'Favorite-HD-Data'
if($OriginalProgress -and !(Test-Path -LiteralPath (Join-Path $data 'save/rfvp_global.bin'))) {
    & (Join-Path $PSScriptRoot 'Import-Progress.ps1') $source.FullName $data $bytes
}
if($PrepareOnly){return ,$bytes}
$player=Join-Path $PSScriptRoot 'FVP-Player.exe'
$start=New-Object Diagnostics.ProcessStartInfo
$start.FileName=$player
$start.WorkingDirectory=$source.FullName
$start.UseShellExecute=$false
$start.RedirectStandardInput=$true
$start.Arguments='--project-dir "'+$source.FullName+'" --nls '+$Encoding+' --system-font --text-hidpi true'
$start.EnvironmentVariables['FAVORITE_HD_DIRECT']='1'
if($scriptFile.BaseName -eq 'AstralAirFinale'){
    $start.EnvironmentVariables['FAVORITE_HD_FINALE']='1'
    $start.EnvironmentVariables.Remove('FAVORITE_HD_PORTRAITS')
    # An explicit path also works for installations on different drives.
    $main=$env:FAVORITE_HD_MAIN_DIR
    if(!$main -and $source.Parent){
        $matchesMain=@(Get-ChildItem -LiteralPath $source.Parent.FullName -Directory -ErrorAction SilentlyContinue | Where-Object {
            [IO.File]::Exists((Join-Path $_.FullName 'WhiteEternity.hcb')) -and
            [IO.File]::Exists((Join-Path $_.FullName 'graph_bs.bin'))
        })
        if($matchesMain.Count -eq 1){$main=$matchesMain[0].FullName}
    }
    if($main -and [IO.File]::Exists((Join-Path $main 'WhiteEternity.hcb')) -and
        [IO.File]::Exists((Join-Path $main 'graph_bs.bin'))){
        $start.EnvironmentVariables['FAVORITE_HD_PORTRAITS']=(Get-Item -LiteralPath $main).FullName
    }
}
# The trilogy's HCB omits the _HD suffix used by its original executable.
$gameName=$scriptFile.BaseName
if($gameName -in 'iroseka','irohika','akaseka'){$gameName+='_HD'}
if($gameName -eq 'WhiteEternity'){$gameName='WhiteEternity_FHD'}
if($gameName -eq 'AstralAirFinale'){$gameName='AstralAir_FHD_Finale'}
$originalExe=Join-Path $source.FullName ($gameName+'.exe')
if([IO.File]::Exists($originalExe)){
    $start.EnvironmentVariables['FAVORITE_HD_ICON']=$originalExe
}
if($scriptFile.BaseName -eq 'HoshimemoEH_HD'){
    $start.EnvironmentVariables['FAVORITE_HD_EH_MARKER']=Join-Path $PSScriptRoot 'eh-gallery-marker.nvsg'
}
$start.EnvironmentVariables['FAVORITE_HD_FONTS']=& (Join-Path $PSScriptRoot 'Sync-Fonts.ps1')
$process=[Diagnostics.Process]::Start($start)
try {
    $pipe=$process.StandardInput.BaseStream
    $pipe.Write($bytes,0,$bytes.Length)
    $pipe.Close()
    if($process.WaitForExit(800) -and $process.ExitCode -ne 0){throw "Player exited with code $($process.ExitCode)"}
} finally {$process.Dispose()}
