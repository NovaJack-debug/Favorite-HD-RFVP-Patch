param([byte[]]$Bytes)
$sha=[Security.Cryptography.SHA256]::Create()
try {
    $hash=[BitConverter]::ToString($sha.ComputeHash($Bytes)).Replace('-','')
    # Windows PowerShell 5.1 emits the entire JSON array as one pipeline object.
    $profiles=Get-Content -Raw (Join-Path $PSScriptRoot 'Legacy-Rewind.json') | ConvertFrom-Json
    $profile=$profiles | Where-Object { $_.hash -eq $hash } | Select-Object -First 1
    if($profile){
        foreach($edit in $profile.edits){
            $hex=$edit[1]
            for($i=0;$i -lt $hex.Length;$i+=2){$Bytes[[int]$edit[0]+($i/2)]=[Convert]::ToByte($hex.Substring($i,2),16)}
        }
        $clean=[BitConverter]::ToString($sha.ComputeHash($Bytes,0,$profile.size)).Replace('-','')
        if($clean -ne $profile.original){throw 'Legacy text-jump layout failed verification.'}
    }
    return ,$Bytes
} finally {$sha.Dispose()}

