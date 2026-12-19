# Build a local FVP pack from verified entries. No image decoding.
function Get-PackIndex([IO.BinaryReader]$Reader){
    $s=$Reader.BaseStream
    $s.Position=0
    $n=$Reader.ReadUInt32()
    $nl=$Reader.ReadUInt32()
    if($n -gt 8192 -or $nl -gt 1048576){throw 'Invalid resource directory'}
    $table=$Reader.ReadBytes([int]$n*12)
    $names=$Reader.ReadBytes([int]$nl)
    if($table.Length -ne $n*12 -or $names.Length -ne $nl){throw 'Incomplete resource directory'}
    $index=@{}
    for($i=0;$i -lt $n;$i++){
        $off=[BitConverter]::ToUInt32($table,12*$i)
        $pos=[BitConverter]::ToUInt32($table,12*$i+4)
        $len=[BitConverter]::ToUInt32($table,12*$i+8)
        $end=[Array]::IndexOf($names,[byte]0,[int]$off)
        if($end -le $off -or $pos -lt $s.Position -or [long]$pos+$len -gt $s.Length){throw 'Invalid resource offsets'}
        $key=[Text.Encoding]::ASCII.GetString($names,[int]$off,($end-$off))
        if($index.ContainsKey($key)){throw 'Duplicate resource key'}
        $index[$key]=@([long]$pos,[int]$len)
    }
    return $index
}

function Test-LocalPack([string]$Path,[array]$Records){
    $reader=[IO.BinaryReader]::new([IO.File]::OpenRead($Path))
    $hash=[Security.Cryptography.SHA256]::Create()
    try{
        $entries=Get-PackIndex $reader
        if($entries.Count -ne $Records.Count){throw 'Incorrect local resource count'}
        foreach($r in $Records){
            $key=$r.Entry
            if(!$entries.ContainsKey($key) -or $entries[$key][1] -ne [int]$r.Bytes){throw 'Local resource size mismatch'}
            $reader.BaseStream.Position=$entries[$key][0]
            $data=$reader.ReadBytes([int]$r.Bytes)
            if([BitConverter]::ToString($hash.ComputeHash($data)).Replace('-','') -ne $r.SHA256){throw 'Local resource digest mismatch'}
        }
    }finally{$reader.Dispose();$hash.Dispose()}
}

function Import-LocalPack([string]$Source,[string]$Target,[array]$Records){
    if([IO.File]::Exists($Target)){Test-LocalPack $Target $Records;return}
    $tmp="$Target.$([guid]::NewGuid().ToString('N')).tmp"
    $inputFile=[IO.BinaryReader]::new([IO.File]::OpenRead($Source))
    try{
        $entries=Get-PackIndex $inputFile
        $names=[Collections.Generic.List[byte]]::new()
        foreach($r in $Records){
            if($r.Entry -notmatch '^[a-zA-Z0-9_]+$' -or !$entries.ContainsKey($r.Entry) -or $entries[$r.Entry][1] -ne [int]$r.Bytes){throw 'Source key/size mismatch'}
            $names.AddRange([Text.Encoding]::ASCII.GetBytes($r.Entry))
            $names.Add(0)
        }
        $writer=[IO.BinaryWriter]::new([IO.File]::Open($tmp,[IO.FileMode]::CreateNew))
        try{
            $writer.Write([int]$Records.Count)
            $writer.Write([int]$names.Count)
            $nameOffset=0
            $offset=8+12*$Records.Count+$names.Count
            foreach($r in $Records){
                $writer.Write([int]$nameOffset)
                $writer.Write([uint32]$offset)
                $writer.Write([int]$r.Bytes)
                $nameOffset+=$r.Entry.Length+1
                $offset+=[int]$r.Bytes
            }
            $writer.Write($names.ToArray())
            foreach($r in $Records){
                $inputFile.BaseStream.Position=$entries[$r.Entry][0]
                $writer.Write($inputFile.ReadBytes([int]$r.Bytes))
            }
        }finally{$writer.Dispose()}
        Test-LocalPack $tmp $Records
        [IO.File]::Move($tmp,$Target)
    }finally{
        $inputFile.Dispose()
        if([IO.File]::Exists($tmp)){[IO.File]::Delete($tmp)}
    }
}
