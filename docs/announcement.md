# Nexa 0.24 Public Alpha

## English

**Try Nexa, an open-source programming language for parallel tasks**

Nexa 0.24 Public Alpha is available for Windows x64, Linux x64 and ARM64,
and Apple Silicon Macs. Download the runtime, extract it and run your first
parallel program without installing a Rust toolchain.

Save this as hello.nx and run `nexa run hello.nx --workers 2` with Nexa on PATH.

```nx
fn main() {
    let a = worker.submit { 6 * 5 };
    let b = worker.submit { 3 * 4 };
    print(worker.wait(a) + worker.wait(b));
}
```

The result is 42. Try changing one calculation and tell us what surprised you.
This MIT-licensed alpha is for experimentation. Language features and APIs
may change. Run code you trust.

[Download Nexa](https://github.com/nexa4-id/nexa-runtime/releases/tag/v0.24.0-alpha.1) · [Share feedback](https://github.com/nexa4-id/nexa-runtime/issues)

## Bahasa Indonesia

**Coba Nexa, bahasa pemrograman sumber terbuka untuk tugas paralel**

Nexa 0.24 Public Alpha sudah tersedia untuk Windows x64, Linux x64 dan ARM64,
serta Mac dengan Apple Silicon. Unduh dan ekstrak paketnya untuk menjalankan
program pertama tanpa memasang Rust.

Simpan contoh di atas sebagai hello.nx. Setelah Nexa tersedia di PATH,
jalankan `nexa run hello.nx --workers 2`. Hasilnya 42. Coba ubah salah satu
perhitungan dan ceritakan pengalaman Anda.

Nexa menggunakan lisensi MIT. Versi alfa ini ditujukan untuk eksperimen.
Fitur bahasa dan API masih bisa berubah. Jalankan hanya kode tepercaya.

[Unduh Nexa](https://github.com/nexa4-id/nexa-runtime/releases/tag/v0.24.0-alpha.1) · [Kirim masukan](https://github.com/nexa4-id/nexa-runtime/issues)
