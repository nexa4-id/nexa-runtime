# Program pertama dengan Nexa

[Baca dalam bahasa Inggris](start.md) · [Unduh Nexa 0.33](https://github.com/nexa4-id/nexa-runtime/releases/tag/v0.33.0-alpha.1)

Nexa masih dalam tahap alfa. Gunakan untuk belajar dan menguji program dari sumber tepercaya. Versi ini mendukung Windows x64, Linux x64 dan ARM64, serta macOS Apple Silicon.

## Versi 0.33

Jalankan `nexa doctor` dan `nexac --version` setelah instalasi. Keduanya harus menunjukkan `0.33.0-alpha.1`. Di Windows, gunakan folder `%LOCALAPPDATA%\Nexa\alpha033\bin` jika PowerShell masih menemukan versi lama. Lihat [hasil benchmark dan batas pengujian](release-0.29.md#indonesia).

Lihat [panduan API 0.33](release-0.33.md#indonesia) untuk REST, tensor dan database.

## Unduh dan pasang

Unduh ZIP sesuai sistem operasi bersama berkas bernama sama yang berakhiran `.sha256`. Bandingkan hasil pemeriksaan berikut dengan nilai dalam berkas tersebut. Jika berbeda, jangan jalankan program.

- Windows PowerShell — `Get-FileHash .\nexa-v0.33.0-alpha.1-windows-x64.zip`
- Linux — `sha256sum -c nexa-v0.33.0-alpha.1-linux-x64.zip.sha256` (ubah x64 menjadi arm64 jika diperlukan)
- macOS — `shasum -a 256 nexa-v0.33.0-alpha.1-macos-arm64.zip`

Ekstrak ZIP, buka terminal di folder hasil ekstraksi, lalu jalankan perintah berikut. Pengaturan PATH ini berlaku untuk sesi terminal sekarang.

### Windows PowerShell

```powershell
$env:Path = "$PWD;$env:Path"
nexa doctor
```

### Linux dan macOS

```sh
chmod +x nexa
export PATH="$PWD:$PATH"
nexa doctor
```

Untuk pemasangan per pengguna, jalankan `py -3 tools/install.py` di Windows atau `python3 tools/install.py` di Linux dan macOS. Tambahkan direktori bin yang tercetak ke PATH. Alternatifnya, unduh dan periksa skrip get_nexa.py beserta checksum dari rilis lalu jalankan dengan Python 3.9 atau lebih baru. Pilih satu cara pemasangan agar tidak terjadi konflik.

## Buat proyek

Buka folder kerja yang bisa ditulis, kemudian jalankan perintah berikut dalam sesi yang sama.

```sh
nexa init halo
cd halo
nexa run
```

Proyek bawaan mencetak `HELLO, NEXA!`. Jika folder `halo` sudah ada, gunakan nama baru untuk `init` dan `cd`.

Ganti isi main.nx dengan program berikut dan simpan sebagai UTF-8.

```nx
fn main() {
    let pesan = "Halo, Nexa!";
    print(pesan);
}
```

Jalankan `nexa check main.nx` lalu `nexa run`. Hasilnya adalah **Halo, Nexa!**. Eksekusi dimulai dari main. Kata let membuat variabel lokal, sedangkan print menampilkan nilai.

## Fungsi dan perulangan

Ganti isi main.nx dengan contoh ini.

```nx
fn kuadrat(x) { return x * x; }
fn main() {
    let i = 1;
    while (i <= 3) {
        print(kuadrat(i));
        i = i + 1;
    }
}
```

Jalankan `nexa run`. Hasilnya 1, 4, dan 9 pada baris terpisah. Coba ubah batas 3 menjadi 5.

## Tugas paralel

```nx
fn main() {
    let a = worker.submit { 6 * 5 };
    let b = worker.submit { 3 * 4 };
    print(worker.wait(a) + worker.wait(b));
}
```

Jalankan `nexa run main.nx --workers 2`. Kedua tugas dikirim sebelum hasilnya diambil. Setiap tugas hanya bisa ditunggu sekali. Hasil akhirnya 42.

## Editor dan bantuan

Di VS Code buka Extensions, pilih Install from VSIX dan pilih nexa-language.vsix yang sudah diperiksa. Buka main.nx pada proyek tepercaya. Jika editor tidak menemukan Nexa, isi pengaturan nexa.executable dengan lokasi lengkap berkas program.

- Periksa `nexa doctor` jika PATH bermasalah. Gunakan `where.exe nexa` atau `which nexa` untuk melihat lokasi executable.
- Jalankan `nexa std` untuk melihat fungsi bawaan dan baca [panduan paket](registry.md) untuk mencoba registry lokal.
- [Laporkan masalah](https://github.com/nexa4-id/nexa-runtime/issues) dengan sistem operasi, perintah, program minimal, serta hasil yang diharapkan dan diterima. Hapus token dan data pribadi terlebih dahulu.
