# Nexa 0.33 Public Alpha 1

## English

Use `nexa doctor` and `nexac --version` to check the installation. See the [quick start](start.md) and [native database and GPU prerequisites](release-0.32.md).

### HTTP

From a checkout run the following on loopback.

```sh
nexa serve benchmarks/http/forecast.nx --port 8080 --workers 1 --instances 4 --connections 10008 --queue 10000
```

POST JSON such as `{"id":1,"cents":100000}` to `/api/forecast`. Inspect `/health/load` for active requests, queue depth, timeouts and byte reservations. A connection can be idle. Four VMs run at most four handlers at once. Set queue depth and timeouts to match your latency budget. Increasing the queue can raise tail latency. See [10k and endurance tests](measurements/tenk-033.md).

### Native worker tasks

```nx
async fn twice(x) { return x * 2; }
fn main() {
    let task = twice(10);
    print(await task + await twice(11));
}
```

Run with `nexa run`. Arguments are evaluated before submission. Each handle can be awaited once. The waiting VM blocks while the worker executes. This alpha does not suspend the VM for asynchronous I/O. The standalone Core compiler does not support this syntax. Keep main synchronous.

### Database pool

Keep `nexa db-pool postgres 4` or `nexa db-pool mysql 4` running as a child process. Configure NEXA_DB_USER, NEXA_DB_PASSWORD and NEXA_DB_NAME as for db-native. A single trusted application owns the process. Write one JSON array per line and read one ordered reply per line.

```json
[{"sql":"SELECT 42"},{"sql":"SELECT 7"}]
```

Each result contains ok and either result or error. Use trusted single statements and scalar params for %s placeholders. Up to 16 workers open connections lazily. Each batch has 1–64 independent requests and at most 65536 bytes including newline. Groups of at most the pool size run concurrently. Do not depend on query execution order or carry transactions between items. Sessions reset between uses. Failed sessions close without retry. A malformed batch ends the process. Track uncertain writes before reconnecting. This CLI pool does not automatically pool SQL from HTTP handlers.

## Indonesia

Ikuti [panduan instalasi](start-id.md) serta [persyaratan driver database dan GPU](release-0.32.md). Jalankan perintah server di atas dari repositori. Pantau antrean dan pemakaian memori melalui `/health/load`. Empat VM menjalankan maksimal empat handler sekaligus meskipun ribuan koneksi terbuka.

Contoh `async fn` menghasilkan 42 melalui `nexa run`. Worker menjalankan fungsi di thread terpisah. VM menunggu ketika mencapai `await`. Fitur ini belum mendukung I/O nonblocking atau compiler Core mandiri.

Pertahankan proses `nexa db-pool postgres 4` atau `nexa db-pool mysql 4` selama aplikasi berjalan. Kirim satu larik JSON per baris. Maksimal 64 kueri independen dan 65536 byte per baris dengan 1–16 koneksi. Hasil mengikuti urutan input. Sesi dibersihkan setelah dipakai. Jangan membagi transaksi antarpermintaan. Perintah yang gagal tidak diulang otomatis. Pool ini terpisah dari handler HTTP.
