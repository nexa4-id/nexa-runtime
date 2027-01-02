# Nexa 0.32 Public Alpha

## English

### Compiler and memory

The Nexa Core frontend and backend can regenerate themselves in three stages using a trusted matching executable pair. In a fresh source checkout, point the following commands at the extracted target/selfhost directory from a compatible ZIP for your host. Use the full archive, as the MSI contains only the two main executables.

```powershell
./compiler/bootstrap.ps1 -FromPair D:\Nexa\target\selfhost
./compiler/bootstrap.ps1 -Source examples/objects.nx -Output demo.elf -Target linux-arm64
```

```sh
sh compiler/bootstrap.sh --from-pair /opt/nexa/target/selfhost
sh compiler/bootstrap.sh --target windows-x64 --compile examples/objects.nx demo.exe
```

Supported targets are windows-x64, linux-x64, linux-arm64 and macos-arm64. Sign cross-built Mach-O binaries on macOS before execution. Core source is limited to 65,536 bytes. This path uses shell tools and native Core stages. The complete runtime still depends on Rust. The alternative translator still uses C++, and the distribution includes the C11-based nexac launcher.

The x64 backend recognizes counted loops with a distinct counter, x = 3*x + c for c in 0..2 and two conditional subtractions of the same positive modulus k. It checks x is in [0,k), limits k to 2 through 1,073,741,823 and batches 1024 iterations using a single modular reduction. The original checked operations handle outliers and the remaining iterations. Ten compile-time doublings compose the multiplier and offset modulo k. Both coefficients are less than k, so their application fits signed 64 bits. This optimization is specific to this recurrence. It does not measure performance on arbitrary integer loops. The release check requires a Linux x64 median below 12 ms, 11 samples per engine and valid peak memory measurements. Timing includes executable startup, verifies 535401 and compares to 0.31 on the same host.

Dense tensor operations use explicit AVX or NEON lanes and a scalar tail. The generational VM root collector reuses its search buffers, skips unchanged nursery scans and keeps periodic major collections. This is separate from the native cyclic object heap.

### Backend and packages

Start `nexa serve examples/dispatch.nx --workers 2 --instances 2 --port 8080`. Connect a local non-browser WebSocket client to `ws://127.0.0.1:8080/ws/api/restock` and send `{"minimum":8,"stock":2}`. Expect `{"status":200,"output":{"order":6}}`. The /ws endpoint uses run semantics. The /ws/api/... path dispatches POST requests. No Node gateway is required. The server rejects Origin headers, allows 64 connections and limits a text message to 64 KiB. Use only on trusted local machines. TLS and user authentication are outside this example.

Install `nexa install restock@1.0.0` from the updated registry and run `nexa tree`. Use `import "pkg:restock";` and `inventory_reply(2,8)` to build an inventory response. Run `python benchmarks/services_030.py target/release/nexa` from source for HTTP, JSON, inference, SQLite and workers. The concurrent sample is the total duration of 16 requests on two clients. The server memory column records the process lifetime high-water mark on Linux and Windows, not per-request allocation. CLI rows and unsupported platforms leave this column empty.

### Native database clients

The CLI now loads libpq or MariaDB Connector/C 3.x for MySQL directly. On Ubuntu install libpq5 and libmariadb3. On Windows set NEXA_LIBPQ or NEXA_LIBMARIADB to the absolute path of the corresponding trusted 64-bit client DLL. The same overrides accept absolute shared library paths on Unix. Use libmariadb, not libmysqlclient, for field layout compatibility. Set NEXA_DB_USER, NEXA_DB_PASSWORD and NEXA_DB_NAME. NEXA_DB_HOST defaults to 127.0.0.1. Override NEXA_DB_PORT as needed. Remote hosts require verified TLS and a trusted root for libpq or NEXA_DB_CA for MySQL.

```sh
echo '{"sql":"SELECT CAST(%s AS INTEGER) AS n","params":[42]}' | nexa db-native postgres
echo '{"sql":"SELECT CAST(%s AS SIGNED) AS n","params":[42]}' | nexa db-native mysql
```

Use one trusted SQL statement, with %s only at parameter positions, and up to 256 JSON scalar values. Do not place %s inside SQL literals or comments. Each CLI call opens a fresh autocommit connection. The output limit of 1,000 rows and 4 MiB of JSON is checked separately from execution. A write may have committed even if output fails. Use SQL limits to constrain server results. The native CLI does not require Python or ODBC. Older metrics exporters are separate tools.

### Native device computation

```sh
echo '{"a":[[2,3],[-1,1]],"b":[[1,2],[3,4]]}' | nexa gpu cuda
echo '{"a":[[2,3],[-1,1]],"b":[[1,2],[3,4]]}' | nexa gpu opencl
```

Expected rows are [11,16] and [2,2]. These commands launch a single FP32 matrix multiplication using the installed CUDA driver or OpenCL GPU runtime. No CPU fallback is used. The optional library overrides are NEXA_CUDA and NEXA_OPENCL. Each matrix is limited to 1,048,576 elements and the operation to 268,435,456 multiply-adds. This path does not replace Python-based training or ONNX tools.

## Indonesia

Untuk membangun ulang compiler Core, gunakan pasangan frontend dan backend terpercaya dari ZIP platform Anda dengan perintah di atas. Hasil tahap kedua dan ketiga harus identik. Kompilasi silang tersedia untuk empat target. Runtime penuh masih memakai Rust. Jalur compiler lainnya masih menggunakan C++ atau C11.

Jalankan `nexa serve examples/dispatch.nx --workers 2 --instances 2 --port 8080`. Kirim JSON dari klien WebSocket lokal ke `ws://127.0.0.1:8080/ws/api/restock` tanpa gateway Node. Koneksi dengan header Origin ditolak. Contoh hanya untuk lingkungan lokal tepercaya. Gunakan `nexa install restock@1.0.0` untuk memasang paket beserta dependensinya.

Gunakan `nexa db-native postgres` dengan libpq atau `nexa db-native mysql` dengan MariaDB Connector/C 3.x. Keduanya memakai pustaka native tanpa Python dan ODBC. Masukkan kredensial lewat variabel lingkungan pada bagian database. Perintah berjalan dalam mode autocommit. Batasi jumlah baris langsung melalui SQL. Periksa status transaksi sebelum mengulangi operasi tulis yang gagal menghasilkan keluaran.

Perintah `nexa gpu cuda` dan `nexa gpu opencl` menjalankan perkalian matriks FP32 langsung di GPU. Keduanya memerlukan driver yang sesuai. Pengujian benchmark integer menggunakan pola aritmetika khusus yang dapat diringkas menjadi satu operasi modular per 1024 iterasi. Hasil ini tidak mewakili semua program. Pengukuran memori server mencatat puncak sejak server dimulai pada Windows dan Linux.
