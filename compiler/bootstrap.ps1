# Use a matching native pair, or supply -Seed path/to/nexac.exe for a fresh checkout.
param([string]$Seed, [string]$Source, [string]$Output)
$ErrorActionPreference = 'Stop'
$tools = Join-Path (Split-Path $PSScriptRoot) 'target\selfhost'
$utf = [Text.UTF8Encoding]::new($false, $true)
function Invoke-NexaStage([string]$Exe, [byte[]]$Data) {
    $p = [Diagnostics.Process]::new()
    $p.StartInfo.FileName = $Exe
    $p.StartInfo.UseShellExecute = $false
    $p.StartInfo.RedirectStandardInput = $true
    $p.StartInfo.RedirectStandardOutput = $true
    $buffer = [IO.MemoryStream]::new()
    try {
        [void]$p.Start()
        $read = $p.StandardOutput.BaseStream.CopyToAsync($buffer)
        $p.StandardInput.BaseStream.Write($Data,0,$Data.Length)
        $p.StandardInput.Close()
        if (!$p.WaitForExit(240000)) { $p.Kill(); throw "Timeout running $Exe" }
        $read.Wait()
        if ($p.ExitCode -ne 0 -or !$buffer.Length) { throw "Stage failed $Exe" }
        return ,$buffer.ToArray()
    } finally { $p.Dispose(); $buffer.Dispose() }
}
function Build-NexaCore([string]$Pair, [string]$Text, [string]$Dest) {
    $bytes = $utf.GetBytes($Text)
    if ($bytes.Length -gt 65536 -or $Text.Contains([char]0)) { throw 'Invalid Core source' }
    $ir = Invoke-NexaStage (Join-Path $Pair 'frontend.exe') $bytes
    $inputBytes = $utf.GetBytes("windows-x64`r" + $utf.GetString($ir).TrimEnd([char]10))
    $image = Invoke-NexaStage (Join-Path $Pair 'backend.exe') $inputBytes
    if ($image[0] -ne 77 -or $image[1] -ne 90) { throw 'Invalid PE image' }
    $file = [IO.File]::Open($Dest,[IO.FileMode]::CreateNew)
    try { $file.Write($image,0,$image.Length) } finally { $file.Dispose() }
}
if ($Source) {
    if (!$Output) { throw 'Specify a new file with -Output' }
    Build-NexaCore $tools ([IO.File]::ReadAllText((Resolve-Path $Source),$utf).Replace("`r`n","`n")) ($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Output))
    return
}
$job = Join-Path $tools ([guid]::NewGuid().ToString('N'))
[void][IO.Directory]::CreateDirectory($job)
$previous = $tools
$names = @('frontend','backend')
try {
    $sources = @{}
    foreach ($name in $names) {
        $src = if ($name -eq 'frontend') {'frontend.nx'} else {'machine.nx'}
        $text = [IO.File]::ReadAllText((Join-Path $PSScriptRoot $src),$utf).Replace("`r`n","`n")
        if ($name -eq 'backend') {
            $text = $text.Replace('let config=input();','let config=std.text.split(input(),"\r");').Replace('let ir=get(config,1);','let ir=std.text.split(get(config,1),"\n");')
        }
        $sources[$name]=$text
        if ($Seed) {
            $previous=$job
            $path=Join-Path $job "$name.nx"
            [IO.File]::WriteAllText($path,$text,$utf)
            & $Seed $path -o (Join-Path $job "$name.exe")
            if ($LASTEXITCODE) { throw 'Seed failed' }
        }
    }
    foreach ($stage in 1..3) {
        $current=Join-Path $job "$stage"
        [void][IO.Directory]::CreateDirectory($current)
        foreach ($name in $names) {
            $out=Join-Path $current "$name.exe"
            Build-NexaCore $previous $sources[$name] $out
            $digest=(Get-FileHash -LiteralPath $out -Algorithm SHA256).Hash
            Write-Output "Stage $stage $name $digest"
            if ($stage -eq 3 -and $digest -ne (Get-FileHash -LiteralPath (Join-Path $previous "$name.exe") -Algorithm SHA256).Hash) { throw "Mismatch for $name" }
        }
        $previous=$current
    }
    foreach ($name in $names) {
        [IO.File]::Copy((Join-Path $previous "$name.exe"),(Join-Path $tools "$name.exe"),$true)
    }
    Write-Output 'Native bootstrap verified windows-x64'
} finally {
    if ((Split-Path $job) -eq $tools -and (Split-Path $job -Leaf) -match '^[a-f0-9]{32}$') {
        Remove-Item -LiteralPath $job -Recurse -Force
    }
}
