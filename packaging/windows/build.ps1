param(
    [Parameter(Mandatory=$true)][string]$Archive,
    [Parameter(Mandatory=$true)][string]$Output,
    [switch]$Alpha028,
    [switch]$Alpha029,
    [switch]$Alpha030,
    [switch]$Alpha031,
    [switch]$Alpha032,
    [switch]$Alpha033
)
$ErrorActionPreference = 'Stop'
$Archive = (Resolve-Path -LiteralPath $Archive).Path
$Output = [IO.Path]::GetFullPath($Output)
if ((Test-Path -LiteralPath $Output) -or $Output -notlike '*.msi') { throw 'Choose a fresh .msi path' }
$expected = '3001e21b4ff90dbe7381be750573565be8d8401cb00108975d11ded726b7730a'
$payload = @('nexa.exe','LICENSE')
$version = '0.24'
$folder = 'alpha024'
$product = '{48F13227-0396-44B5-B74D-65DFA266C213}'
$component = '{0145C9DC-2856-4686-9D7C-CCC7A953B259}'
if (([int]$Alpha028.IsPresent + [int]$Alpha029.IsPresent + [int]$Alpha030.IsPresent + [int]$Alpha031.IsPresent + [int]$Alpha032.IsPresent + [int]$Alpha033.IsPresent) -gt 1) { throw 'Select only one alpha' }
$withCompiler = $Alpha028 -or $Alpha029 -or $Alpha030 -or $Alpha031 -or $Alpha032 -or $Alpha033
if ($withCompiler) {
    $version = if ($Alpha033) { '0.33' } elseif ($Alpha032) { '0.32' } elseif ($Alpha031) { '0.31' } elseif ($Alpha030) { '0.30' } elseif ($Alpha029) { '0.29' } else { '0.28' }
    $leaf = Split-Path $Archive -Leaf
    $parts = (Get-Content -Raw -LiteralPath "$Archive.sha256").Trim() -split '\s+'
    if ($leaf -ne "nexa-v$($version).0-alpha.1-windows-x64.zip" -or $parts.Count -ne 2 -or $parts[1] -ne $leaf) { throw 'Unexpected alpha archive' }
    $expected = $parts[0]
    $payload += 'nexac.exe'
    $folder = 'alpha028'
    $product = '{14F7CDE9-28B7-42C0-ACEB-40D8E4981028}'
    $component = '{AB43C7A4-911F-46D3-AB63-086188E809C2}'
    if ($Alpha033) {
        $folder = 'alpha033'
        $product = '{40CDF486-0337-4D31-B4A2-9A0AF3B7BE18}'
        $component = '{193C16A0-6EAC-4568-92B6-D0BAC4494E63}'
    } elseif ($Alpha032) {
        $folder = 'alpha032'
        $product = '{7CC59ADE-B448-4398-B129-7DD0854D6988}'
        $component = '{F878D948-42C7-49CA-978D-C61F1585F370}'
    }
    if ($Alpha031) {
        $folder = 'alpha031'
        $product = '{06A91D07-8052-4086-9852-2C6ED35106DC}'
        $component = '{D1593809-385C-41D3-BC47-51D43227B0DB}'
    }
    if ($Alpha030) {
        $folder = 'alpha030'
        $product = '{B1302362-F10B-47B2-A995-6E9F127C33B8}'
        $component = '{6D9770E3-9612-42A3-AE11-4E36F5FC3087}'
    }
    if ($Alpha029) {
        $folder = 'alpha029'
        $product = '{AEB49B50-2651-4291-9BD2-63655431D484}'
        $component = '{4D1EE8E1-5772-4CD7-B289-B100F82DCC63}'
    }
}
if ((Get-FileHash -LiteralPath $Archive -Algorithm SHA256).Hash -ne $expected) { throw 'Unexpected Windows ZIP checksum' }
$work = Join-Path (Split-Path $Output) ("msi-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $work | Out-Null
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [IO.Compression.ZipFile]::OpenRead($Archive)
try {
    foreach ($name in $payload) {
        [IO.Compression.ZipFileExtensions]::ExtractToFile($zip.GetEntry($name), (Join-Path $work $name))
    }
} finally { $zip.Dispose() }
Push-Location $work
try {
    @'
.OPTION EXPLICIT
.Set CabinetNameTemplate=runtime.cab
.Set DiskDirectoryTemplate=.
.Set Cabinet=on
.Set Compress=on
.Set CompressionType=MSZIP
.Set MaxDiskSize=0
nexa.exe NexaExe
LICENSE NexaLicense
'@ | Set-Content -Path runtime.ddf -Encoding Ascii
    if ($withCompiler) { Add-Content -Path runtime.ddf -Encoding Ascii -Value "nexac.exe NexaCompiler" }
    & makecab.exe /F runtime.ddf
    if ($LASTEXITCODE) { throw 'Cabinet build failed' }
    $installer = New-Object -ComObject WindowsInstaller.Installer
    $db = $installer.OpenDatabase((Join-Path $work 'runtime.msi'),3)
    function Import-NexaTable([string]$Name,[string]$Fields,[string]$Types,[string]$Keys,[string[]]$Rows) {
        $lines = @($Fields,$Types,"$Name|$Keys") + $Rows
        ($lines -replace '\|',"`t") | Set-Content "$Name.idt" -Encoding Ascii
        $db.Import($work,"$Name.idt")
    }
    Import-NexaTable Property 'Property|Value' 's72|l0' Property @(
        "ProductCode|$product",
        'UpgradeCode|{F58BD417-A5F4-4825-9334-D095A9D951F0}',
        'ProductLanguage|1033',"ProductVersion|$version.1",'Manufacturer|nexa4-id',
        "ProductName|Nexa Runtime $version Public Alpha 1 (x64)",
        'ARPNOMODIFY|1','ARPURLINFOABOUT|https://github.com/nexa4-id/nexa-runtime',
        'INSTALLLEVEL|1'
    )
    Import-NexaTable Directory 'Directory|Directory_Parent|DefaultDir' 's72|S72|l255' Directory @(
        'TARGETDIR||SourceDir','LocalAppDataFolder|TARGETDIR|.',
        'NexaFolder|LocalAppDataFolder|Nexa',"AlphaFolder|NexaFolder|$folder",
        'BinFolder|AlphaFolder|bin'
    )
    Import-NexaTable Component 'Component|ComponentId|Directory_|Attributes|Condition|KeyPath' 's72|S38|s72|i2|S255|S72' Component @(
        "Runtime|$component|BinFolder|260||Installed"
    )
    Import-NexaTable Registry 'Registry|Root|Key|Name|Value|Component_' 's72|i2|l255|L255|L0|s72' Registry @(
        "Installed|1|Software\nexa4-id\Nexa\$folder|Version|$version.0-alpha.1|Runtime"
    )
    Import-NexaTable Environment 'Environment|Name|Value|Component_' 's72|l255|L255|s72' Environment @(
        'UserPath|=-PATH|[~];[BinFolder]|Runtime'
    )
    Import-NexaTable Feature 'Feature|Feature_Parent|Title|Description|Display|Level|Directory_|Attributes' 's38|S38|L64|L255|I2|i2|S72|i2' Feature @(
        'Nexa||Nexa|Runtime and license|1|1|BinFolder|0'
    )
    Import-NexaTable FeatureComponents 'Feature_|Component_' 's38|s72' 'Feature_|Component_' @('Nexa|Runtime')
    $files = @(
        "NexaExe|Runtime|nexa.exe|$((Get-Item nexa.exe).Length)|||512|1",
        "NexaLicense|Runtime|LICENSE|$((Get-Item LICENSE).Length)|||512|2"
    )
    if ($withCompiler) { $files += "NexaCompiler|Runtime|nexac.exe|$((Get-Item nexac.exe).Length)|||512|3" }
    Import-NexaTable File 'File|Component_|FileName|FileSize|Version|Language|Attributes|Sequence' 's72|s72|l255|i4|S72|S20|I2|i2' File $files
    Import-NexaTable Media 'DiskId|LastSequence|DiskPrompt|Cabinet|VolumeLabel|Source' 'i2|i4|L64|S255|S32|S72' DiskId @("1|$($files.Count)||#runtime.cab||")
    Import-NexaTable LaunchCondition 'Condition|Description' 's255|l255' Condition @(
        'VersionNT64|Requires 64-bit Windows.'
    )
    Import-NexaTable InstallExecuteSequence 'Action|Condition|Sequence' 's72|S255|I2' Action @(
        'LaunchConditions||100','CostInitialize||800','FileCost||900','CostFinalize||1000',
        'InstallValidate||1400','InstallInitialize||1500','ProcessComponents||1600',
        'UnpublishFeatures||1800','RemoveRegistryValues||2600','RemoveEnvironmentStrings||3300',
        'RemoveFiles||3500','RemoveFolders||3600','InstallFiles||4000','WriteRegistryValues||5000',
        'WriteEnvironmentStrings||5200','RegisterUser||6000','RegisterProduct||6100',
        'PublishFeatures||6300','PublishProduct||6400','InstallFinalize||6600'
    )
    Import-NexaTable AdminExecuteSequence 'Action|Condition|Sequence' 's72|S255|I2' Action @(
        'CostInitialize||800','FileCost||900','CostFinalize||1000','InstallValidate||1400',
        'InstallInitialize||1500','InstallAdminPackage||3900','InstallFiles||4000','InstallFinalize||6600'
    )
    $record = $installer.CreateRecord(1)
    $record.SetStream(1,(Join-Path $work 'runtime.cab'))
    $view = $db.OpenView("INSERT INTO ``_Streams`` (``Name``, ``Data``) VALUES ('runtime.cab', ?)")
    $view.Execute($record)
    $view.Close()
    $summary = $db.SummaryInformation(12)
    $summary.Property(2) = 'Installation Database'
    $summary.Property(3) = "Nexa Runtime $version Public Alpha 1"
    $summary.Property(4) = 'nexa4-id'
    $summary.Property(7) = 'x64;1033'
    $summary.Property(9) = [guid]::NewGuid().ToString('B').ToUpperInvariant()
    $summary.Property(14) = 500
    $summary.Property(15) = 10
    $summary.Property(18) = 'Nexa packaging'
    $summary.Persist()
    $db.Commit()
    foreach ($obj in @($summary,$view,$record,$db)) { [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($obj) }
    [IO.File]::Copy((Join-Path $work 'runtime.msi'),$Output,$false)
    $hash = (Get-FileHash -LiteralPath $Output -Algorithm SHA256).Hash.ToLowerInvariant()
    [IO.File]::WriteAllText("$Output.sha256","$hash  $(Split-Path $Output -Leaf)`n",[Text.Encoding]::ASCII)
    Write-Output $Output
} finally { Pop-Location }
