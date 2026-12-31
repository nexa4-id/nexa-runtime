# Project templates / Template proyek

[English](#english) · [Bahasa Indonesia](#bahasa-indonesia)

## English

Use the development build with `nexa new --list`. The public 0.24 installer predates these commands. If your CLI does not recognize them, check the executable path with `nexa doctor`. Extract the preview ZIP and use its executable as described in the [setup guide](start.md).

The templates and lessons are embedded in the executable. They work offline without a registry, Python or a Rust toolchain. Start in a writable directory.

```sh
nexa new --list
nexa learn parallel
nexa new signals --template parallel
cd signals
nexa check
nexa run --workers 2
```

Expect **7.75**. In main.nx change the right signal from [2.0, 0.5] to [3.0, 0.5]. Run again and expect **12.75**. Each worker computes the sum of squares for one signal.

| Template | Try it |
| --- | --- |
| hello | Run `nexa new demo` to get the default greeting. |
| backend | Calculate an order total over HTTP. See the [local server exercise](#http). |
| ai | Compare the classification loss before and after swapping labels. |
| automation | Convert a batch of labels to lowercase with hyphens. |
| parallel | Calculate the energy of two signals. |

The four application templates include a README, two tests in main.nx and an editable input.json. Run `nexa test` in the generated folder, then compare `nexa run` with `nexa run --input input.json`. The supplied JSON changes the example without editing the code. Passing JSON null uses the default example.

Use `nexa learn NAME` to read the source and exercise without creating files. Choose a fresh directory for each project. Use `nexa init` for an existing folder. The command `nexa update` updates project dependencies.

## Bahasa Indonesia

Gunakan versi pengembangan yang mendukung `nexa new --list`. Installer publik 0.24 belum menyertakan perintah ini. Periksa lokasi program dengan `nexa doctor`. Ekstrak ZIP versi pengembangan lalu ikuti [panduan pengaturan PATH](start-id.md).

Template dan latihan tersedia tanpa internet. Jalankan perintah berikut dari folder kerja yang bisa Anda tulis.

```sh
nexa new --list
nexa learn automation
nexa new pesanan --template automation
cd pesanan
nexa check
nexa run
```

Hasilnya adalah `new-order`, `ready-to-ship`, dan `delivered` pada baris terpisah. Tambahkan teks `" In Transit "` ke dalam daftar di main.nx. Jalankan kembali dan periksa apakah baris terakhir menjadi `in-transit`.

| Template | Latihan |
| --- | --- |
| hello | Jalankan `nexa new halo` untuk membuat proyek sapaan. |
| backend | Hitung total pesanan melalui [server lokal](#http). |
| ai | Ubah label [0,1] menjadi [1,0] lalu bandingkan nilai loss. |
| automation | Rapikan daftar teks dan ganti spasi dengan tanda hubung. |
| parallel | Jalankan `nexa run --workers 2` untuk menghitung energi dua sinyal. Hasilnya 7.75. |

Keempat template aplikasi menyertakan README, dua pengujian dalam main.nx, dan input.json yang bisa diubah. Jalankan `nexa test` dari folder proyek. Bandingkan hasil `nexa run` dengan `nexa run --input input.json`. Nilai JSON null menjalankan contoh bawaan.

Perintah `nexa learn NAMA` menampilkan kode dan latihan berbahasa Inggris tanpa membuat berkas. Gunakan nama folder baru untuk setiap proyek. Untuk folder yang sudah ada, gunakan `nexa init`. Perintah `nexa update` memperbarui dependensi proyek.

## Sample results / Hasil contoh

| Project | `nexa run` | `nexa run --input input.json` |
| --- | --- | --- |
| backend | 36 | 28 |
| ai | 0.126928… | 2.126928… |
| automation | new-order, ready-to-ship, delivered | in-transit, out-for-delivery |
| parallel | 7.75 | 12.75 |

AI also prints gradients. Automation prints one label per line and skips blank labels.

Contoh AI juga mencetak gradien. Contoh otomasi mencetak satu label per baris dan melewati label kosong.

## HTTP

Start in a fresh folder. The sample prints 36 before you start the local server.
Mulai dari folder baru. Contoh mencetak 36 sebelum server lokal dijalankan.

```sh
nexa new shop --template backend
cd shop
nexa run
nexa serve main.nx --port 8080
```

In a second terminal / Di terminal kedua

```powershell
Invoke-RestMethod -Method Post -Uri http://127.0.0.1:8080/run -ContentType application/json -Body '{"price":7,"quantity":4}'
```

Linux / macOS

```sh
curl -H 'Content-Type: application/json' -d '{"price":7,"quantity":4}' http://127.0.0.1:8080/run
```

The HTTP response is `["28"]`. PowerShell may display just 28. Stop with Ctrl+C. This exercise assumes valid numeric fields and is for local use only.

Respons HTTP berupa `["28"]`. PowerShell bisa menampilkan 28 saja. Hentikan dengan Ctrl+C. Contoh lokal ini mengasumsikan masukan angka yang valid.
