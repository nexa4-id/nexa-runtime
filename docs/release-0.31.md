# Nexa 0.31 Public Alpha 1

## English

The Core frontend and machine-code generator now share the same input format across the VM, C11 seed and native bootstrap. A previous native seed can rebuild Core without editing Nexa sources. The full language still uses the Rust runtime and some native features require C++. Check the three stage hashes with `sh compiler/bootstrap.sh --seed target/c11/nexac` or `./compiler/bootstrap.ps1 -Seed target/c11/nexac.exe` in a source checkout.

### Backend, inference and automation

Run `nexa serve examples/dispatch.nx --workers 2 --port 8080`. Send a JSON POST to `/api/score` with `[[3,2],[1,7]]` for a demonstration of dense ReLU inference with fixed weights. The expected result is `[[4],[0]]`. POST `{"stock":2,"minimum":8}` to `/api/restock` to get `{"order":6}`. Run `python examples/restock.py < examples/stock.csv` in a POSIX shell, or `Get-Content examples/stock.csv | python examples/restock.py` in PowerShell. This prints a purchase plan without submitting orders.

The server adds a process-local request ID and disables caching. To enable local WebSocket forwarding, run `npm ci --prefix tools/gateway`, then `node tools/gateway/server.cjs 8090 8080` with Node 22.13+ or 24. Connect to `ws://127.0.0.1:8090/ws/api/restock` and send the same JSON. Each connection selects one POST route. The gateway wraps successful responses in status and output fields. These examples lack authentication and are intended for local use.

### Databases

Set NEXA_PYTHON to the Python executable of a virtual environment with `python -m pip install "psycopg[binary]>=3.2,<4" "mysql-connector-python>=9.2,<10"`. The CLI uses an isolated Python process with native client libraries. ODBC and DSNs are optional for these commands. Supply NEXA_DB_NAME, NEXA_DB_USER and NEXA_DB_PASSWORD through the environment. The default host is 127.0.0.1. Set NEXA_DB_HOST and NEXA_DB_PORT to override it. Remote connections require verified TLS with the PostgreSQL root certificate or NEXA_DB_CA for MySQL.

```sh
echo '{"sql":"SELECT CAST(%s AS INTEGER) AS n","params":[42]}' | nexa db-native postgres
echo '{"sql":"SELECT CAST(%s AS SIGNED) AS n","params":[42]}' | nexa db-native mysql
```

Use trusted SQL and bind values with %s. One request opens one connection and commits on success. Results use columns and rows, or affected for writes. Limit queries to 1,000 rows and 4 MiB of encoded output. No connection pooling is provided.

### GPU and packages

Install a CuPy build matching your CUDA installation. Run `python tools/accelerate.py cuda` with JSON stdin `{"a":[[2]],"b":[[3]]}`, or select `--backend cuda` with infer or train. Explicit CUDA requests fail if unavailable. Auto uses OpenCL with CPU fallback. Run the optional tests with NEXA_TEST_CUDA=1 or NEXA_TEST_OPENCL=1 and `python tools/test_accelerate.py`.

Install `nexa install inventory@1.0.0` against the updated registry and import `"pkg:inventory"` for `reorder(stock, minimum)`. Run `nexa tree` to check and display the locked registry graph. Local dependencies appear as direct entries.

### Performance

The x64 backend uses immediate comparisons and checked in-place increments for register-resident loop counters. The goal is under 12 ms on Linux x64 for the existing 10 million updates, result 535401. The release workflow reports the goal separately from the existing 20 ms regression limit. Compare against 0.30 on the same runner and inspect both timing and peak memory samples. The older website benchmark describes 0.29.

## Indonesia

Compiler Core dapat dibangun ulang dari seed native dengan tiga tahap yang menghasilkan hash identik. Runtime lengkap masih menggunakan Rust. Sejumlah fitur native masih membutuhkan C++.

Jalankan `nexa serve examples/dispatch.nx --workers 2 --port 8080`. Kirim POST JSON ke `/api/score` untuk inferensi dengan bobot tetap atau `/api/restock` untuk perencanaan stok. Di PowerShell gunakan `Get-Content examples/stock.csv | python examples/restock.py`. Hasilnya berupa rencana pembelian untuk barang A dan C. WebSocket lokal memakai gateway Node terpisah. Jangan membuka contoh tanpa autentikasi ini ke internet.

Untuk PostgreSQL dan MySQL, pasang dependensi Python pada bagian Databases di atas. Jalankan `nexa db-native postgres` atau `nexa db-native mysql` dengan JSON dari stdin. Simpan kredensial di variabel lingkungan. Gunakan parameter untuk nilai masukan. Perintah ini memakai pustaka native tanpa ODBC melalui proses Python.

CUDA memerlukan CuPy dan perangkat yang sesuai. Mode auto menggunakan OpenCL lalu CPU bila perlu. Gunakan `nexa tree` untuk memeriksa dependensi dan `nexa install inventory@1.0.0` untuk mencoba pustaka stok. Target di bawah 12 ms perlu dibuktikan pada runner Linux x64. Lihat laporan pengukuran rilis untuk waktu dan memori.
