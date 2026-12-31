# Nexa · Two-channel signal energy

[English](#english) · [Bahasa Indonesia](#bahasa-indonesia)

## English

Install [Nexa 0.24 or newer](https://github.com/nexa4-id/nexa-runtime/releases/tag/v0.24.0-alpha.1).
Extract this ZIP and open a terminal in the folder containing main.nx.
The project has no external packages. After installing Nexa, it runs offline.

```sh
nexa doctor
nexa check main.nx --strict
nexa run main.nx --workers 2
```

Expect **7.75**. Each worker squares every sample in one channel and adds
the squares. The left channel contributes 3.5 and the right contributes
4.25. The main function submits both jobs before waiting for their results.
It consumes each handle exactly once.

Try replacing 2.0 in the right channel with 3.0. The total should increase
by 5 to **12.75**. Then try one worker instead of two. The answer stays the
same. This tiny example demonstrates scheduling and arithmetic. Timing it
mostly measures startup and worker overhead.

## Bahasa Indonesia

Pasang [Nexa 0.24 atau lebih baru](https://github.com/nexa4-id/nexa-runtime/releases/tag/v0.24.0-alpha.1).
Ekstrak ZIP ini, lalu buka terminal di folder yang berisi main.nx.
Proyek ini bisa dijalankan tanpa koneksi internet setelah Nexa terpasang.

```sh
nexa doctor
nexa check main.nx --strict
nexa run main.nx --workers 2
```

Hasilnya **7.75**. Setiap worker menjumlahkan kuadrat sampel dari satu
kanal. Kanal kiri menyumbang 3.5 dan kanal kanan 4.25. Fungsi main
mengirim kedua tugas sebelum menunggu hasilnya. Setiap hasil diambil
tepat satu kali.

Coba ganti nilai 2.0 di kanal kanan menjadi 3.0. Totalnya bertambah 5
menjadi **12.75**. Lalu ubah jumlah worker menjadi satu. Hasilnya tetap
sama. Contoh kecil ini memperagakan cara membagi pekerjaan. Waktu eksekusi
terutama dipengaruhi proses memulai program dan mengatur worker.
