"""Render the archived Linux x64 samples for both public site languages."""
import csv
import os
import re
from pathlib import Path
import shutil
from statistics import median

DATA = Path(__file__).resolve().parents[1] / "docs/measurements/linux-031"
JOB = "https://github.com/nexa4-id/nexa-runtime/actions/runs/53122633303/job/164501179778"


def build_benchmark(out):
    version, baseline, sha, job, data = "0.31", "0.30", "e40f71b9eda01493ec1981db65c863e0a95e4db2", JOB, DATA
    if os.getenv("NEXA_BENCHMARK_RUN"):
        run=os.environ["NEXA_BENCHMARK_RUN"]
        sha=os.environ["NEXA_BENCHMARK_SHA"]
        if not re.fullmatch("[0-9a-f]{40}",sha) or not re.fullmatch("[0-9]+",run):
            raise ValueError("Invalid benchmark provenance")
        version, baseline, data = "0.33", "0.31", Path("target/site-benchmark")
        job="https://github.com/nexa4-id/nexa-runtime/actions/runs/"+run
    measures = {}
    for filename, field in (("samples.csv", "ms"), ("memory.csv", "peak_kib")):
        shutil.copyfile(data / filename, out / filename)
        with (data / filename).open(newline="") as source:
            groups = {}
            for row in csv.DictReader(source):
                groups.setdefault(row["engine"], []).append(float(row[field]))
            measures[field] = {k: median(v) for k, v in groups.items()}
    times = measures["ms"]
    gain = 100 * (1 - times["Nexa"] / times["Baseline"])
    labels = {"Nexa": f"Nexa {version}", "Baseline": f"Nexa {baseline}", "Rust": "Rust", "Cpp": "C++", "Go": "Go"}
    for lang in ("en", "id"):
        def tr(en, ind):
            return ind if lang == "id" else en

        def number(value, digits=3):
            return f"{value:.{digits}f}".replace(".", tr(".", ","))

        rows = []
        for key in sorted(labels, key=times.get):
            width = times[key] / max(times.values()) * 100
            rows.append(f'<tr><th scope="row">{labels[key]}</th>'
                        f'<td>{number(times[key])}<div class="meter" style="width:{width:.2f}%"></div></td>'
                        f'<td>{measures["peak_kib"][key]:.0f}</td></tr>')
        home = tr("index.html", "id.html")
        page = tr("benchmark.html", "benchmark-id.html")
        other = tr("benchmark-id.html", "benchmark.html")
        html = f"""<!doctype html>
<html lang="{lang}"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Nexa {version} · Linux x64 benchmark</title><link rel="stylesheet" href="style.css">
<style>
main{{max-width:850px;margin:auto}}table{{border-collapse:collapse;width:100%}}
th,td{{text-align:right;border-bottom:1px solid var(--line);padding:.7rem .2rem}}
th:first-child{{text-align:left}}td:nth-child(2){{width:42%}}
.meter{{height:6px;background:#7a988d;margin:.3rem 0 0 auto;border-radius:4px}}
tbody tr:first-child{{background:var(--mint)}}tbody tr:first-child .meter{{background:var(--ink)}}
</style></head><body>
<header><a class="logo" href="{home}"><img src="icon.png" width="38" height="38" alt="">Nexa</a>
<nav><a href="{home}#download">{tr("Downloads","Unduh")}</a>
<a href="{other}">{tr("Bahasa Indonesia","English")}</a></nav></header>
<main><section><small class="badge">Linux x64 · {version} alpha · {sha[:7]}</small>
<h1>{tr("Ten million integer updates","Sepuluh juta pembaruan integer")}</h1>
<p>{tr("Median time reduction","Penurunan median waktu")}
<strong>{number(gain,2)}%</strong> {tr("compared with Nexa " + baseline + " on the same runner.","dibandingkan Nexa " + baseline + " pada mesin yang sama.")}</p>
<table><thead><tr><th scope="col">{tr("Engine","Bahasa")}</th><th scope="col">Median (ms)</th>
<th scope="col">{tr("Peak RSS","RSS puncak")} (KiB)</th></tr></thead><tbody>{"".join(rows)}</tbody></table>
<p>{tr("Shorter bars mean less time. The last column shows the median peak resident memory from separate runs.",
"Batang lebih pendek berarti waktu lebih singkat. Kolom terakhir menunjukkan median RAM puncak dari pengujian terpisah.")}</p>
<h2>{tr("Method","Metode")}</h2>
<p>{tr("After two warmups we measured 11 fresh processes per engine in rotating order. Startup and output count. Compilation is excluded. Each run must print 535401. The 0.32 x64 optimizer can combine 1024 iterations of this specific recurrence into one modular update. This is a specialized loop benchmark. Other workloads and CPUs may rank differently.",
"Setelah dua pemanasan, kami mengukur 11 proses baru per bahasa dengan urutan bergilir. Waktu mencakup pemuatan dan pencetakan hasil. Kompilasi dikecualikan. Setiap proses harus mencetak 535401. Optimasi x64 versi 0.32 dapat menggabungkan 1024 iterasi pola khusus ini menjadi satu operasi modular. Hasil bisa berbeda pada beban kerja atau CPU lain.")}</p>
<p><a href="samples.csv">{tr("Timings","Waktu")} CSV</a> · <a href="memory.csv">RAM CSV</a> ·
<a href="{job}">GitHub Actions</a> · <a href="https://github.com/nexa4-id/nexa-runtime/blob/{sha}/benchmarks/native_027.py">{tr("Source","Kode sumber")}</a></p>
</section></main></body></html>"""
        (out / page).write_text(html, encoding="utf8")
