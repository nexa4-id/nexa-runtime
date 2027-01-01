# Nexa 0.29 Public Alpha 1

## English

The x64 native compiler now combines eligible multiply-add operations and
paired conditional subtractions. It checks signed overflow before storing
the result. Run `nexac --version` to identify the standalone compiler.

The [Linux x64 run](https://github.com/nexa4-id/nexa-runtime/actions/runs/53109569195/job/164460265946)
measured a median of 14.015 ms for the candidate and 22.360 ms for 0.28.
Both recorded 392 KiB median peak RSS. This comparison covers one integer
loop with ten million updates, including process startup and output.
The candidate measurements precede release packaging. ARM64 uses a different backend.

[Windows, Linux and macOS setup](https://github.com/nexa4-id/nexa-runtime/blob/v0.29.0-alpha.1/docs/start.md)
· [Benchmark data](https://nexa4-id.github.io/nexa-runtime/benchmark.html)

Verify each download against its matching SHA-256 file. The Windows MSI
is unsigned. The VSIX can be installed from the VS Code Extensions menu.
This alpha is intended for testing trusted programs.

## Indonesia

Compiler native x64 menggabungkan operasi kali dan tambah serta dua
pengurangan bersyarat yang memenuhi syarat. Compiler tetap memeriksa
overflow integer bertanda. Gunakan `nexac --version` untuk melihat versinya.

Pada satu perulangan integer dengan sepuluh juta pembaruan di Linux x64,
median waktu kandidat turun dari 22,360 ms menjadi 14,015 ms. Median
penggunaan RAM puncak tetap 392 KiB. Pengukuran mencakup waktu memulai proses
dan mencetak hasil. Angka ini berasal dari kandidat sebelum pengemasan rilis.
Backend ARM64 berbeda.

[Panduan instalasi](https://github.com/nexa4-id/nexa-runtime/blob/v0.29.0-alpha.1/docs/start-id.md)
· [Data benchmark](https://nexa4-id.github.io/nexa-runtime/benchmark-id.html)

Cocokkan setiap unduhan dengan berkas SHA-256 pendamping. MSI Windows belum
ditandatangani. Pasang VSIX melalui menu Extensions di VS Code. Gunakan
versi alfa ini untuk menguji program dari sumber tepercaya.
