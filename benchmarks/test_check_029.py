"""Synthetic fixtures for the Linux release decision. No timing measurements."""
from pathlib import Path
import shutil
import subprocess
import sys
import unittest
import uuid


class ReleaseCheck(unittest.TestCase):
    def setUp(self):
        self.root = Path("target") / uuid.uuid4().hex
        self.root.mkdir(parents=True)
        self.addCleanup(shutil.rmtree, self.root)

    def verify(self, median="19.999999", platform="Linux x86_64", peak=392, result=535401,
               count=11, engines=("Nexa", "Baseline", "Rust", "Cpp", "Go")):
        (self.root / "report.md").write_text(
            f"{platform}, 10 million integer updates, result 535401.\n"
            "Nexa uses standalone nexac with checked arithmetic.\n")
        times = ["sample,engine,ms,result"]
        memory = ["sample,engine,peak_kib,bytes"]
        for engine in engines:
            for i in range(1, count + 1):
                ms = {1: "1", 11: "100"}.get(i, median if engine == "Nexa" else "25")
                times.append(f"{i},{engine},{ms},{result}")
                memory.append(f"{i},{engine},{peak},538")
        (self.root / "samples.csv").write_text("\n".join(times))
        (self.root / "memory.csv").write_text("\n".join(memory))
        return subprocess.run([sys.executable, Path(__file__).with_name("check_029.py"),
                               self.root, "--linux-release"], capture_output=True, text=True)

    def test_below(self):
        p = self.verify()
        self.assertEqual(p.returncode, 0, p.stderr)

    def test_block(self):
        for case in (dict(median="20"), dict(median="20.000001"), dict(median="nan"),
                     dict(platform="Windows AMD64"), dict(peak=0), dict(result=42),
                     dict(count=10), dict(engines=["Nexa", "Baseline"])):
            with self.subTest(**case):
                self.assertNotEqual(self.verify(**case).returncode, 0)


if __name__ == "__main__":
    unittest.main()
