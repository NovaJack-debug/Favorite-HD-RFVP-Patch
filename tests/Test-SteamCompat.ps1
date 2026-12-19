param(
    [Parameter(Mandatory=$true)][string]$Game,
    [Parameter(Mandatory=$true)][string]$ChineseScript,
    [Parameter(Mandatory=$true)][string]$A,
    [Parameter(Mandatory=$true)][string]$B,
    [Parameter(Mandatory=$true)][string]$PatchPath
)
# Game is the stock English HD directory. A and B are the extracted roots
# of 方案一 and EN.HoshiMemo_CN_HD_Port_0.1.2. PatchPath is the packaged
# Favorite-HD folder. No player, Steam client, game EXE or GUI is started.
$ErrorActionPreference='Stop'
$Game=(Get-Item -LiteralPath $Game).FullName
$ChineseScript=(Get-Item -LiteralPath $ChineseScript).FullName
$A=(Get-Item -LiteralPath $A).FullName
$B=(Get-Item -LiteralPath $B).FullName
$PatchPath=(Get-Item -LiteralPath $PatchPath).FullName
$launcher=Join-Path $PatchPath 'Start-FVP.ps1'
. (Join-Path $PatchPath 'Memoria-Assets.ps1')
$temp=(Get-Item -LiteralPath ([IO.Path]::GetTempPath())).FullName
$name='favorite steam compat '+[guid]::NewGuid().ToString('N')
$scratch=Join-Path $temp $name
$hd='Hoshimemo_HD.hcb'
$ui='graph/opt_parts','graph/menu_bg'
$vis='graph_vis/KOMOMO_e02c'
$sha=[Security.Cryptography.SHA256]::Create()

function Copy-Interface([string]$Source,[string]$Folder){
    foreach($key in $ui){[IO.File]::Copy("$Source/$key","$Folder/$key",$true)}
}

function New-SteamFixture([string]$Label,[string]$Source){
    # Deliberately omit Memoria.exe so that this copy gets its own cache.
    $folder=Join-Path $scratch $Label
    [void][IO.Directory]::CreateDirectory("$folder/graph")
    [IO.File]::Copy("$Source/$hd","$folder/$hd")
    [IO.File]::Copy($ChineseScript,"$folder/Memoria.hcb")
    Copy-Interface $Source $folder
    return $folder
}

function Assert-ErrorCode([string]$Folder,[string]$Code,[switch]$Setup){
    try{
        if($Setup){$null=& $launcher -Game $Folder -SteamSetup}
        else{$null=& $launcher -Game $Folder -PrepareOnly}
    }
    catch{if($_.Exception.Message.StartsWith("[$Code]")){return};throw}
    throw "Expected $Code for $Folder"
}

function Get-PreparedDigest([string]$Folder){
    $payload=& $launcher -Game $Folder -PrepareOnly -Encoding gbk
    if($payload.Length -ne 8621080){throw "Unexpected prepared length for $Folder"}
    return [BitConverter]::ToString($sha.ComputeHash([byte[]]$payload))
}

function Assert-Compatible([string]$Folder,[string]$Source){
    if((Get-PreparedDigest $Folder) -ne $baseline){throw "Prepared bytecode changed for $Folder"}
    $cache="$Folder/Favorite-HD-Data/Steam-715580"
    if((Get-FileHash -LiteralPath "$cache/$hd").Hash -ne $stockHash){throw 'HD cache mismatch'}
    if((Get-FileHash -LiteralPath "$Folder/$hd").Hash -ne (Get-FileHash -LiteralPath "$Source/$hd").Hash){
        throw 'The installed script was changed'
    }
}

function Assert-OriginalUI([string]$Folder){
    foreach($key in $ui){
        $copy="$Folder/Favorite-HD-Data/Steam-715580/Original/$key"
        if((Get-FileHash -LiteralPath $copy).Hash -ne (Get-FileHash -LiteralPath "$Game/$key").Hash){
            throw "Wrong cached $key"
        }
    }
}

if(Test-Path -LiteralPath $scratch){throw 'Unexpected existing fixture directory'}
[void][IO.Directory]::CreateDirectory($scratch)
try{
    $stockHash=(Get-FileHash -LiteralPath "$Game/$hd").Hash
    $warm=New-SteamFixture 'RFVP first' $Game
    $baseline=Get-PreparedDigest $warm
    if(Test-Path -LiteralPath "$warm/Favorite-HD-Data"){throw 'PrepareOnly wrote files'}
    $null=& $launcher -Game $warm -SteamSetup
    Assert-OriginalUI $warm
    [IO.File]::Copy("$B/scn.hcb","$warm/scn.hcb")
    Copy-Interface $B $warm
    $null=& $launcher -Game $warm -SteamSetup
    Assert-Compatible $warm $Game
    Assert-OriginalUI $warm
    [IO.File]::Copy("$A/$hd","$warm/$hd",$true)
    Copy-Interface $A $warm
    Assert-Compatible $warm $A
    $null=& $launcher -Game $warm -SteamSetup
    Assert-OriginalUI $warm
    [IO.File]::Delete("$warm/scn.hcb")
    Assert-Compatible $warm $A
    [IO.File]::WriteAllBytes("$warm/$hd",[byte[]]@(0))
    Assert-ErrorCode $warm E214 -Setup

    $priorA=New-SteamFixture '方案一 first' $A
    Assert-ErrorCode $priorA E217
    $null=& $launcher -Game $priorA -SteamSetup -ImportSteamHD "$Game/$hd"
    Assert-Compatible $priorA $A
    Assert-OriginalUI $priorA
    $bak=New-SteamFixture '方案一 with backup' $A
    [IO.File]::Copy("$Game/$hd","$bak/$hd.bak")
    $null=& $launcher -Game $bak -SteamSetup
    Assert-Compatible $bak $A
    [IO.File]::Delete("$bak/$hd.bak")
    Assert-Compatible $bak $A
    $damaged="$bak/Favorite-HD-Data/Steam-715580/$hd"
    [IO.File]::WriteAllBytes($damaged,[byte[]]@(1))
    Assert-ErrorCode $bak E217
    if((Get-Item -LiteralPath $damaged).Length -ne 1){throw 'Modified script cache was overwritten'}
    $priorB=New-SteamFixture 'Port first' $Game
    Copy-Interface $B $priorB
    foreach($scriptFile in "$B/scn.hcb","$B/可选功能-文本回跳/scn.hcb"){
        [IO.File]::Copy($scriptFile,"$priorB/scn.hcb",$true)
        $null=& $launcher -Game $priorB -SteamSetup
        Assert-Compatible $priorB $Game
        if((Get-FileHash -LiteralPath "$priorB/scn.hcb").Hash -ne (Get-FileHash -LiteralPath $scriptFile).Hash){
            throw 'The installed port script was changed'
        }
    }
    [IO.File]::Copy("$B/scn.hcb","$priorB/other.chb")
    Assert-ErrorCode $priorB E104
    [IO.File]::Delete("$priorB/other.chb")
    [IO.File]::WriteAllBytes("$priorB/scn.hcb",[byte[]]@(0))
    Assert-ErrorCode $priorB E104

    # Direct, read-only inputs avoid making a second copy of the large archives.
    $cache="$scratch/assets"
    $dry=Sync-MemoriaAssets $A $cache '' $true
    if(!$dry.MissingVis -or (Test-Path -LiteralPath $cache)){throw 'Missing asset or dry run not detected'}
    $stock=Sync-MemoriaAssets $Game $cache '' $false
    if($stock.Missing -or $stock.Keys.Count -ne 270 -or $stock.Keys -notcontains $vis){throw 'Incomplete asset cache'}
    $cached=Sync-MemoriaAssets $A $cache '' $false
    if($cached.Missing -or $cached.MissingVis -or $cached.Keys -notcontains $vis){throw 'Lost stock assets after A'}
    $other=Sync-MemoriaAssets $A "$scratch/second cache" $cache $false
    if($other.Keys.Count -ne 270){throw 'Could not import verified assets from another cache'}
    . (Join-Path $PatchPath 'Memoria-Compat.ps1')
    $start=[Diagnostics.ProcessStartInfo]::new()
    $base=Resolve-MemoriaBase -Game $A -Cache "$scratch/extra" -Hash $memoriaAlternative -DryRun -Extra
    if($base.HD -or !$base.Alternative){throw 'Expected the Chinese-only extra profile'}
    $base=Resolve-MemoriaBase -Game $A -Cache $cache -Hash $memoriaAlternative -Backup $Game -Extra
    Set-MemoriaAssets $start $base
    if(!$base.HD -or ($start.EnvironmentVariables['FAVORITE_MEMORIA_KEYS'] -split ',').Count -ne 270){throw 'Missing cache mapping'}
    $stockBase=Resolve-MemoriaBase -Game $Game -Cache $cache -Hash $memoriaStock -DryRun
    Set-MemoriaAssets $start $stockBase
    if($start.EnvironmentVariables['FAVORITE_MEMORIA_KEYS']){throw 'Unexpected overlay for an unmodified install'}
    $key=$ui[0]
    $changed=Join-Path $cached.Root $key
    [IO.File]::WriteAllBytes($changed,[byte[]]@(0))
    $bad=Sync-MemoriaAssets $Game $cache '' $false
    if($bad.Keys -contains $key -or $bad.Missing -ne 1 -or (Get-Item -LiteralPath $changed).Length -ne 1){
        throw 'Modified cached UI accepted or overwritten'
    }
    Write-Output 'Steam compatibility OK | RFVP before/after both patches, optional scn, E104/E214/E217, stock UI and archive recovery'
}finally{
    $sha.Dispose()
    $target=(Get-Item -LiteralPath $scratch).FullName
    if([IO.Path]::GetDirectoryName($target) -eq $temp.TrimEnd('\','/') -and [IO.Path]::GetFileName($target) -ceq $name){
        Remove-Item -LiteralPath $target -Recurse -Force
    }
}
