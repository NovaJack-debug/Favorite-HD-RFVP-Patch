# Steam 715580, build 18442840. The manifest contains only fingerprints.
function Sync-MemoriaAssets([string]$Game,[string]$Cache,[string]$Backup,[bool]$DryRun) {
    $root=[IO.Path]::Combine($Cache,'Original')
    $root=$ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($root)
    $sources=@($Game)
    if($Backup -and $Backup -ne $Game){$sources+=$Backup}
    $keys=[Collections.Generic.List[string]]::new()
    $manifest=Import-Csv -LiteralPath (Join-Path $PSScriptRoot 'Memoria-Assets.csv') -Encoding UTF8
    if($manifest.Count -ne 269){throw '[E301] Memoria-Assets.csv 不完整，请重新解压 Steam 补丁。'}

    # Never hash a whole archive. Check length first, then hash exactly the
    # bytes we will write so replacing the source cannot change the copy.
    function Read-VerifiedAsset([string]$Path,[int]$Length,[string]$Hash,[long]$Size,[long]$Offset=0) {
        if(![IO.File]::Exists($Path)){return}
        $stream=[IO.File]::OpenRead($Path)
        try{
            if($stream.Length -ne $Size){return}
            $stream.Position=$Offset
            $bytes=[IO.BinaryReader]::new($stream).ReadBytes($Length)
            if($bytes.Length -eq $Length -and
               [BitConverter]::ToString($sha.ComputeHash($bytes)).Replace('-','') -eq $Hash){
                return ,$bytes
            }
        }finally{$stream.Dispose()}
    }

    function Sync-Asset([string]$Key,[int]$Length,[string]$Hash,[bool]$Archive) {
        $target=[IO.Path]::Combine($root,$Key)
        # A present but modified cache entry must neither be used nor replaced.
        if([IO.File]::Exists($target)){
            return $null -ne (Read-VerifiedAsset $target $Length $Hash $Length)
        }
        if($DryRun){return $false}
        foreach($source in $sources){
            if($Archive){
                $bin=[IO.Path]::Combine($source,'graph_vis.bin')
                $data=Read-VerifiedAsset $bin $Length $Hash 1972841655 865476606
            }else{
                $data=Read-VerifiedAsset ([IO.Path]::Combine($source,$Key)) $Length $Hash $Length
            }
            if($null -eq $data -and $source -eq $Backup){
                $data=Read-VerifiedAsset ([IO.Path]::Combine($source,'Original',$Key)) $Length $Hash $Length
            }
            if($null -eq $data){continue}
            [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($target))
            $temp=$target+'.'+[Guid]::NewGuid().ToString('N')+'.tmp'
            try{
                [IO.File]::WriteAllBytes($temp,$data)
                [IO.File]::Move($temp,$target)
            }catch [IO.IOException]{
                # A concurrent launch may have finished the same file first.
                if(![IO.File]::Exists($target)){throw}
                return $null -ne (Read-VerifiedAsset $target $Length $Hash $Length)
            }finally{if([IO.File]::Exists($temp)){[IO.File]::Delete($temp)}}
            return $true
        }
        return $false
    }

    $sha=[Security.Cryptography.SHA256]::Create()
    try{
        foreach($item in $manifest){
            if($item.Key -notmatch '^graph/([a-z0-9_]+|x禁止)$' -or $item.SHA256 -notmatch '^[0-9a-f]{64}$' -or
               [int]$item.Length -le 0 -or [int]$item.Length -gt 16777216){
                throw '[E301] Memoria-Assets.csv 格式错误，请重新解压 Steam 补丁。'
            }
            if(Sync-Asset $item.Key $item.Length $item.SHA256 $false){$keys.Add($item.Key)}
        }
        $missing=$manifest.Count-$keys.Count
        # Only the known alternative archive has this particular gap.
        # Fingerprint its complete index, without reading its payload.
        $path=[IO.Path]::Combine($Game,'graph_vis.bin')
        $index='D19C89C8DDB72BC227EF0D284253BAC2C5F6D864DE3C6B8496FEE8350EE6F9CD'
        $alternative=$null -ne (Read-VerifiedAsset $path 7573 $index 1963441165)
        $missingVis=$alternative
        $vis='graph_vis/KOMOMO_e02c'
        if(Sync-Asset $vis 7285604 'BE88D5829D2E7140148471419980B089965A7DE2DFA77ABCA76FDF77EDE3663E' $true){
            $keys.Add($vis)
            $missingVis=$false
        }
    }finally{$sha.Dispose()}
    return [pscustomobject]@{Root=$root;Keys=$keys.ToArray();Missing=$missing;MissingVis=$missingVis;AlternativeVis=$alternative}
}
