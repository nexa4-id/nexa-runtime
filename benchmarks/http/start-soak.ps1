param(
    [string]$PythonExe = 'python.exe',
    [string]$Binary = 'target\alpha33.exe',
    [string]$OutputDirectory = 'target\soak-033'
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot\..\..").Path
Push-Location $root
try {
    $binaryPath = (Resolve-Path -LiteralPath $Binary).Path
    $out = [IO.Path]::GetFullPath((Join-Path $root $OutputDirectory))
    if (Test-Path -LiteralPath $out) { throw "Choose a fresh output directory. Existing results in $out" }
    $python = (Get-Command $PythonExe).Source
    $arguments = '-B benchmarks\http\soak.py "{0}" --out "{1}"' -f $binaryPath,$out
    $process = Start-Process -FilePath $python -ArgumentList $arguments -WorkingDirectory $root -WindowStyle Hidden -PassThru
    Write-Output "Started monitor $($process.Id). Check $out\status.json"
} finally {
    Pop-Location
}
