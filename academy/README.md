# Nexa Academy

[Indonesia](#indonesia) · [English](#english) · [HTTP](#http)

## Indonesia

Gunakan versi pengembangan yang menampilkan Academy saat menjalankan `nexa learn`. Untuk membuat kelas baru, jalankan `nexa learn start belajar` lalu `cd belajar`. Jika sudah punya folder latihan, buka terminal di dalamnya dan langsung mulai dari sini.

1. Buka 01.nx dan baca komentar. Baris dengan // adalah petunjuk yang tidak dieksekusi.
2. Jalankan `nexa run 01.nx`. Program awal menampilkan 2. Tugas Anda adalah menampilkan jumlah menit dalam 2 jam.
3. Ubah perhitungan menggunakan variabel hours, simpan, lalu jalankan `nexa learn check 1`. Jika hasilnya keliru, periksa input, target, dan hasil aktual. Jangan hanya mencetak 120 karena pemeriksa juga mencoba jumlah jam lain.
4. Jalankan `nexa learn progress`. Lanjutkan ke 02.nx dengan `nexa learn check 2` dan seterusnya. Gunakan `nexa learn lesson 2` untuk membaca kode awal tanpa menimpa pekerjaan Anda.

Enam latihan memeriksa keluaran numerik. Periksa sendiri penggunaan konsep seperti worker dan inheritance. Setiap latihan harus mencetak satu angka per input. Berkas latihan berdiri sendiri tanpa import. Progres tersimpan di folder lokal .nexa-academy-v1. Setelah menyunting jawaban yang lulus, periksa kembali. Perintah progress hanya membaca berkas. Perintah check menjalankan kode, jadi gunakan berkas tepercaya. Tekan Ctrl+C untuk menghentikan perulangan tanpa akhir.

## English

Use the development CLI with Academy listed under `nexa learn`. Create a fresh workspace with `nexa learn start course`, then `cd course`. If you already have the exercise folder, open a terminal inside it.

1. Open 01.nx. Lines starting with // explain the task.
2. Run `nexa run 01.nx`. The initial program prints 2. Convert the supplied hours to minutes.
3. Edit the calculation using hours. Save and run `nexa learn check 1`. Compare the input, expected and actual results. The grader tries multiple inputs, so a fixed answer will fail.
4. Run `nexa learn progress`. Move to 02.nx and use `nexa learn check 2`. Read the original starter with `nexa learn lesson 2` without changing your files.

Each standalone exercise must print one number per input and use no imports. Checks evaluate output. Review your own use of concepts such as inheritance and workers. Progress stays in .nexa-academy-v1 in this folder. Recheck edited answers. The progress command reads files only. The check command executes code, so use trusted files. Interrupt an endless loop with Ctrl+C.

| File | Topic / Topik | Target |
| --- | --- | --- |
| 01.nx | Hours to minutes / Jam ke menit | 120 |
| 02.nx | Loop and sum / Perulangan dan penjumlahan | 10 |
| 03.nx | Discount with inheritance / Diskon dengan pewarisan | 42 |
| 04.nx | Two workers / Dua worker | 25 |
| 05.nx | Gradient descent / Pembaruan bobot | 1.6 |
| 06.nx | Shipping / Ongkos kirim | 41 |

## HTTP

After passing lesson 6, start the local server. Setelah lulus latihan 6, jalankan server lokal.

```sh
nexa serve 06.nx --port 8080
```

In another terminal / Di terminal kedua

```powershell
Invoke-RestMethod http://127.0.0.1:8080/health
Invoke-RestMethod -Method Post -Uri http://127.0.0.1:8080/run -ContentType application/json -Body '{"price":12,"quantity":3}'
```

Linux / macOS

```sh
curl http://127.0.0.1:8080/health
curl -H 'Content-Type: application/json' -d '{"price":12,"quantity":3}' http://127.0.0.1:8080/run
```

Expect / Hasil POST `["41"]`. PowerShell may display 41. Try price 25 and quantity 4 for free shipping. Stop with Ctrl+C.

Coba harga 25 dan jumlah 4 untuk ongkir gratis. Hentikan dengan Ctrl+C.
