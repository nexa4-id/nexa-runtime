param(
    [Parameter(Mandatory=$true)][string]$Archive,
    [Parameter(Mandatory=$true)][string]$Output
)
$ErrorActionPreference = 'Stop'
$Archive = (Resolve-Path -LiteralPath $Archive).Path
$Output = [IO.Path]::GetFullPath($Output)
if ((Test-Path -LiteralPath $Output) -or $Output -notlike '*.msi') { throw 'Choose a fresh .msi path' }
$expected = '3001e21b4ff90dbe7381be750573565be8d8401cb00108975d11ded726b7730a'
if ((Get-FileHash -LiteralPath $Archive -Algorithm SHA256).Hash -ne $expected) { throw 'Unexpected Windows ZIP checksum' }
$work = Join-Path (Split-Path $Output) ("msi-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $work | Out-Null
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [IO.Compression.ZipFile]::OpenRead($Archive)
try {
    foreach ($name in 'nexa.exe','LICENSE') {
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
        'ProductCode|{48F13227-0396-44B5-B74D-65DFA266C213}',
        'UpgradeCode|{F58BD417-A5F4-4825-9334-D095A9D951F0}',
        'ProductLanguage|1033','ProductVersion|0.24.1','Manufacturer|nexa4-id',
        'ProductName|Nexa Runtime 0.24 Public Alpha 1 (x64)',
        'ARPNOMODIFY|1','ARPURLINFOABOUT|https://github.com/nexa4-id/nexa-runtime',
        'INSTALLLEVEL|1'
    )
    Import-NexaTable Directory 'Directory|Directory_Parent|DefaultDir' 's72|S72|l255' Directory @(
        'TARGETDIR||SourceDir','LocalAppDataFolder|TARGETDIR|.',
        'NexaFolder|LocalAppDataFolder|Nexa','AlphaFolder|NexaFolder|alpha024',
        'BinFolder|AlphaFolder|bin'
    )
    Import-NexaTable Component 'Component|ComponentId|Directory_|Attributes|Condition|KeyPath' 's72|S38|s72|i2|S255|S72' Component @(
        'Runtime|{0145C9DC-2856-4686-9D7C-CCC7A953B259}|BinFolder|260||Installed'
    )
    Import-NexaTable Registry 'Registry|Root|Key|Name|Value|Component_' 's72|i2|l255|L255|L0|s72' Registry @(
        'Installed|1|Software\nexa4-id\Nexa\Alpha024|Version|0.24.0-alpha.1|Runtime'
    )
    Import-NexaTable Environment 'Environment|Name|Value|Component_' 's72|l255|L255|s72' Environment @(
        'UserPath|=-PATH|[~];[BinFolder]|Runtime'
    )
    Import-NexaTable Feature 'Feature|Feature_Parent|Title|Description|Display|Level|Directory_|Attributes' 's38|S38|L64|L255|I2|i2|S72|i2' Feature @(
        'Nexa||Nexa|Runtime and license|1|1|BinFolder|0'
    )
    Import-NexaTable FeatureComponents 'Feature_|Component_' 's38|s72' 'Feature_|Component_' @('Nexa|Runtime')
    Import-NexaTable File 'File|Component_|FileName|FileSize|Version|Language|Attributes|Sequence' 's72|s72|l255|i4|S72|S20|I2|i2' File @(
        "NexaExe|Runtime|nexa.exe|$((Get-Item nexa.exe).Length)|||512|1",
        "NexaLicense|Runtime|LICENSE|$((Get-Item LICENSE).Length)|||512|2"
    )
    Import-NexaTable Media 'DiskId|LastSequence|DiskPrompt|Cabinet|VolumeLabel|Source' 'i2|i4|L64|S255|S32|S72' DiskId @('1|2||#runtime.cab||')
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
    $summary.Property(3) = 'Nexa Runtime 0.24 Public Alpha 1'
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
    "$hash  $(Split-Path $Output -Leaf)" | Set-Content -LiteralPath "$Output.sha256" -Encoding Ascii
    Write-Output $Output
} finally { Pop-Location }
