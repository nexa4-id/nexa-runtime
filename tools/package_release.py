"""Package a release binary, examples, catalog and VS Code extension."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import xml.etree.ElementTree as ET
from zipfile import ZipFile, ZIP_DEFLATED

root = Path(__file__).resolve().parents[1]
editor = root / "editors/vscode"


def vsix(dest):
    package = json.loads((editor / "package.json").read_text(encoding="utf8"))
    manifest = f"""<PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011">
<Metadata>
<Identity Language="en-US" Id="{package['name']}" Version="{package['version']}" Publisher="{package['publisher']}"/>
<DisplayName>{package['displayName']}</DisplayName>
<Description xml:space="preserve">{package['description']}</Description>
<Categories>Programming Languages,Formatters</Categories>
<Icon>extension/{package['icon']}</Icon>
<Properties>
<Property Id="Microsoft.VisualStudio.Code.Engine" Value="{package['engines']['vscode']}"/>
<Property Id="Microsoft.VisualStudio.Code.ExtensionKind" Value="workspace"/>
<Property Id="Microsoft.VisualStudio.Code.PreRelease" Value="true"/>
</Properties></Metadata>
<Installation><InstallationTarget Id="Microsoft.VisualStudio.Code"/></Installation>
<Dependencies/><Assets>
<Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true"/>
<Asset Type="Microsoft.VisualStudio.Services.Content.Details" Path="extension/README.md" Addressable="true"/>
<Asset Type="Microsoft.VisualStudio.Services.Icons.Default" Path="extension/{package['icon']}" Addressable="true"/>
</Assets></PackageManifest>"""
    types = """<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="js" ContentType="application/javascript"/>
<Default Extension="json" ContentType="application/json"/>
<Default Extension="md" ContentType="text/markdown"/>
<Default Extension="png" ContentType="image/png"/>
<Default Extension="vsixmanifest" ContentType="text/xml"/>
</Types>"""
    with ZipFile(dest, "w", ZIP_DEFLATED) as archive:
        archive.write(root / "LICENSE", "extension/LICENSE.md")
        archive.write(editor / package["icon"], "extension/" + package["icon"])
        for name, xml in [("extension.vsixmanifest", manifest), ("[Content_Types].xml", types)]:
            ET.fromstring(xml)
            archive.writestr(name, xml)
        for name in ["client.js", "extension.js", "README.md", "language.json", "syntax.json", "package.json"]:
            if name.endswith(".json"):
                json.loads((editor / name).read_text(encoding="utf8"))
            archive.write(editor / name, "extension/" + name)


def verify(path):
    with ZipFile(path) as archive:
        if archive.testzip():
            raise ValueError(f"Corrupt archive {path}")
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    Path(str(path) + ".sha256").write_text(f"{digest}  {path.name}\n", encoding="ascii")
    print(path, digest)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="Output ZIP path")
    parser.add_argument("--vsix", type=Path, required=True)
    args = parser.parse_args()
    name = "nexa.exe" if os.name == "nt" else "nexa"
    binary = root / "target/release" / name
    if not binary.is_file():
        parser.error("Run cargo build --release first")
    vsix(args.vsix)
    verify(args.vsix)
    with ZipFile(args.output, "w", ZIP_DEFLATED) as archive:
        archive.write(binary, name)
        suffix = binary.suffix
        archive.write(root / "target/c11" / ("nexac" + suffix), "nexac" + suffix)
        for tool in ("frontend", "backend"):
            path = "target/selfhost/" + tool + suffix
            archive.write(root / path, path)
        for path in ("academy/README.md", "site/starter/README.md", "benchmarks/numeric_vm.py",
                     "benchmarks/engines.py", "benchmarks/queued_results.py",
                     "docs/measurements/windows-memory-028.csv", "docs/measurements/windows-native-028.csv",
                     "docs/measurements/linux-native-027.csv",
                     "benchmarks/gc_028.py", "docs/measurements/windows-gc-028.csv",
                     "benchmarks/native_027.py", "benchmarks/peak.py", "docs/measurements/windows-native-027.csv",
                     "benchmarks/runtime_026.py", "docs/measurements/windows-runtime-026.csv",
                     "docs/measurements/windows-engines-026.csv",
                     "docs/measurements/windows-calls-026.csv",
                     "docs/measurements/windows-queued-results.csv",
                     "docs/measurements/windows-engines-025.csv",
                     "docs/measurements/windows-x64-numeric-vm.csv"):
            archive.write(root / path, path)
        archive.write(args.vsix, args.vsix.name)
        for pattern in ["benchmarks/services_030.py", "benchmarks/check_029.py", "docs/measurements/*-029/*.csv", "docs/measurements/linux-031/*.csv", "LICENSE", "CONTRIBUTING.md", "README.md", "docs/**/*.md", "examples/**/*", "catalog/dist/*", "tools/install.py", "tools/cluster.py", "tools/accelerate.py", "compiler/*.nx", "compiler/*.ir", "compiler/c11/*.c", "compiler/c11/*.h", "compiler/c11/*.py", "compiler/c11/*.nx", "compiler/x64/*.asm", "compiler/x64/*.py", "compiler/arm64/*.py", "compiler/selfhost.py", "compiler/bootstrap.ps1", "compiler/bootstrap.sh", "compiler/native/*.nx", "compiler/native/*.py", "compiler/native/*.cpp", "compiler/native/*.hpp", "compiler/native/README.md", "tools/wasm.cjs", "tools/export_metrics.py", "tools/reference.py", "tools/gateway/*.cjs", "tools/gateway/*.json", "start-catalog.cmd"]:
            for path in sorted(root.glob(pattern)):
                if path.is_file() and not path.is_symlink():
                    archive.write(path, path.relative_to(root))
    verify(args.output)


if __name__ == "__main__":
    main()
