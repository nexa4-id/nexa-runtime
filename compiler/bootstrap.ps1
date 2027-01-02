# Use a matching native pair, or supply -Seed path/to/nexac.exe for a fresh checkout.
param([string]$Seed, [string]$Source, [string]$Output, [string]$FromPair, [ValidateSet("windows-x64","linux-x64","linux-arm64","macos-arm64")][string]$Target="windows-x64")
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
    $inputBytes = $utf.GetBytes("$Target`r" + $utf.GetString($ir).TrimEnd([char]10))
    $image = Invoke-NexaStage (Join-Path $Pair 'backend.exe') $inputBytes
    $magic = if ($Target -eq "windows-x64") {"4D-5A"} elseif ($Target -eq "macos-arm64") {"CF-FA-ED-FE"} else {"7F-45-4C-46"}
    if (![BitConverter]::ToString($image,0,($magic.Length+1)/3).StartsWith($magic)) { throw "Invalid image for $Target" }
    $file = [IO.File]::Open($Dest,[IO.FileMode]::CreateNew)
    try { $file.Write($image,0,$image.Length) } finally { $file.Dispose() }
}
if ($Source) {
    if ($FromPair) { $tools=(Resolve-Path -LiteralPath $FromPair -ErrorAction Stop).Path }
    if (!$Output) { throw 'Specify a new file with -Output' }
    Build-NexaCore $tools ([IO.File]::ReadAllText((Resolve-Path $Source),$utf).Replace("`r`n","`n")) ($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Output))
    return
}
if ($Target -ne "windows-x64") { throw "Cross-target output requires -Source" }
$job = Join-Path $tools ([guid]::NewGuid().ToString('N'))
[void][IO.Directory]::CreateDirectory($job)
if ($Seed -and $FromPair) { throw "Select only one compiler seed" }
$previous = if ($FromPair) { (Resolve-Path -LiteralPath $FromPair -ErrorAction Stop).Path } else { $tools }
$names = @('frontend','backend')
try {
    $sources = @{}
    foreach ($name in $names) {
        $src = if ($name -eq 'frontend') {'frontend.nx'} else {'machine.nx'}
        $text = [IO.File]::ReadAllText((Join-Path $PSScriptRoot $src),$utf).Replace("`r`n","`n")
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
