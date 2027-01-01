"""Read the cabinet directly from a built MSI and compare it to the released ZIP."""
import ctypes as c
import hashlib
from pathlib import Path
import subprocess
import sys
import uuid
from zipfile import ZipFile

msi = c.WinDLL("msi")
package, archive = (Path(arg).resolve() for arg in sys.argv[1:])
work = package.parent / ("inspect-" + uuid.uuid4().hex)
work.mkdir()
db, view, record = c.c_uint(), c.c_uint(), c.c_uint()


def check(rc):
    if rc:
        raise RuntimeError("Windows Installer error " + str(rc))


try:
    check(msi.MsiOpenDatabaseW(str(package), None, c.byref(db)))
    sql = "SELECT `Data` FROM `_Streams` WHERE `Name`='runtime.cab'"
    check(msi.MsiDatabaseOpenViewW(db, sql, c.byref(view)))
    check(msi.MsiViewExecute(view, 0))
    check(msi.MsiViewFetch(view, c.byref(record)))
    buf = c.create_string_buffer(65536)
    with (work / "runtime.cab").open("wb") as output:
        while True:
            length = c.c_uint(len(buf))
            check(msi.MsiRecordReadStream(record, 1, buf, c.byref(length)))
            if not length.value:
                break
            output.write(buf.raw[:length.value])
finally:
    for handle in (record, view, db):
        if handle.value:
            msi.MsiCloseHandle(handle)
subprocess.run(["expand.exe", "runtime.cab", "-F:*", "."], cwd=work, check=True)
with ZipFile(archive) as z:
    entries = [("NexaExe", "nexa.exe"), ("NexaLicense", "LICENSE")]
    if "nexac.exe" in z.namelist():
        entries.append(("NexaCompiler", "nexac.exe"))
    for name, entry in entries:
        data = (work / name).read_bytes()
        if data != z.read(entry):
            raise ValueError(entry + " mismatch")
        print(entry, hashlib.sha256(data).hexdigest())
(work / "NexaExe").rename(work / "nexa.exe")
(work / "hello.nx").write_text("fn main() { print(6 * 7); }")
output = subprocess.check_output([work / "nexa.exe", "run", "hello.nx"], cwd=work, text=True)
if output.strip() != "42":
    raise ValueError(output)
if len(entries) == 3:
    (work / "NexaCompiler").rename(work / "nexac.exe")
    subprocess.run([work / "nexac.exe","hello.nx","-o","hello.exe"],cwd=work,check=True,timeout=30)
    if subprocess.check_output([work / "hello.exe"],cwd=work,text=True,timeout=10).strip() != "42":
        raise ValueError("Native MSI compiler failed")
print("MSI payload matches the release and runs correctly")
