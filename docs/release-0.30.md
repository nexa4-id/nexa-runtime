# Nexa 0.30 Public Alpha 1

## English

This alpha adds a loopback REST interface, SQLite batches, a database connection
check, a dense layer with ReLU, and a Core build command for Linux and macOS.
The VM now filters task roots by generation, handles sparse pending tasks and
shrinks oversized task tables during major collections. This change affects
task handles only. The general value heap and native collector are unchanged.

### REST and inference

From the extracted ZIP run `nexa serve examples/rest.nx --port 8080 --instances 2 --workers 2`.
From a second terminal send a batch of two input rows.

```sh
curl -H "Content-Type: application/json" -d "[[2,3],[-2,0]]" http://127.0.0.1:8080/api/predict
```

Expect `[[9.0,1.0],[0.0,2.0]]`. The VM evaluates
`std.tensor.dense_relu(inputs, weights, bias)` in CPU FP64 using the existing
vectorized kernel. Each output is the ReLU of a matrix product plus bias.
The optional Python adapter fuses bias and ReLU into its OpenCL FP32 kernel.
Try `python tools/accelerate.py infer --backend gpu < examples/network.json`
from a POSIX shell. Use `auto` for CPU fallback. GPU execution is experimental
and has not been validated on the release host.

Handlers receive method, path, raw query and JSON body via `input()`.
GET, POST, PUT, PATCH and DELETE are routed under `/api/`.
Print exactly one JSON object with integer status 200–599 and a body.
The example also provides `/api/echo` and `/api/health`.
Malformed JSON returns 400, oversized bodies 413, invalid handlers 422,
and a depleted VM pool 503. The body limit is 64 KiB.
Use trusted code only. The service binds to loopback and lacks authentication,
TLS termination and per-request VM execution quotas. Keep it behind an
appropriately configured gateway. The original `POST /run` protocol is unchanged.

### Databases and packages

```sh
nexa db-check sqlite
nexa db demo.db "CREATE TABLE readings(id INTEGER PRIMARY KEY, value INTEGER)"
nexa db-batch demo.db "INSERT INTO readings VALUES(?,?)" "[[1,20],[2,22]]"
nexa db demo.db "SELECT SUM(value) FROM readings"
```

Use a fresh database. The sum is 42. Batch mode accepts 1–10,000 rows of
JSON scalar parameters for one trusted INSERT, UPDATE, DELETE or REPLACE.
An error rolls back the batch. Never take SQL text from a request.

For PostgreSQL or MySQL configure `NEXA_POSTGRES_DSN` or `NEXA_MYSQL_DSN`
and `NEXA_DB_USER`, `NEXA_DB_PASSWORD` in your host environment.
Run `nexa db-check postgres` or `nexa db-check mysql`. This performs
a bound query and checks the returned string and NULL. Both require ODBC
drivers. Windows includes the client adapter. On Unix build the runtime
with `cargo build --locked --release --features odbc` and unixODBC.

Run `nexa install responses@1.0.0` in a configured project with the updated
registry. Import `"pkg:responses"` to use `json_response(status, body)`.
The public catalog is read-only. See the [package guide](registry.md)
for publishing to a registry you operate.

### Compiler and measurements

Use the extracted release ZIP with its matching native stage pair.
On Linux or macOS run
`sh compiler/bootstrap.sh --compile examples/objects.nx demo`.
On Windows use
`./compiler/bootstrap.ps1 -Source examples/objects.nx -Output demo.exe`.
The example prints 50, 42 and 84. These commands use the Nexa Core stages.
Full-language compilation still depends on Rust, and building the initial
standalone seed from source still uses C11.

Run `python benchmarks/services_030.py ./nexa` from the ZIP root
(use `./nexa.exe` on Windows). The script checks each response and measures
11 samples after two warmups. HTTP tests use a persistent loopback connection.
SQLite and worker samples include CLI startup. Results are in
`target/services-030`. The separate integer benchmark retains the 0.28
baseline. Neither test predicts general application throughput.

## Indonesia

Dari folder ZIP, jalankan `nexa serve examples/rest.nx --port 8080`.
Kirim JSON ke `POST /api/predict` dengan contoh curl di atas.
Handler menerima metode, jalur, query mentah, dan isi JSON. Cetak satu
objek berisi `status` dan `body`. Batas permintaan 64 KiB. Gunakan kode
tepercaya dan jangan mengekspos layanan langsung ke internet.

Gunakan `nexa db-check sqlite` untuk memeriksa SQLite. Contoh transaksi
di atas menghasilkan 42 dan membatalkan seluruh batch saat terjadi kesalahan.
PostgreSQL dan MySQL memerlukan driver ODBC. Mode GPU masih eksperimental.
Perintah kompilasi mandiri mendukung subset Core. Compiler bahasa lengkap
masih memerlukan Rust. Lihat [panduan awal](start-id.md) dan
[referensi API](https://nexa4-id.github.io/nexa-runtime/catalog/reference.html).
