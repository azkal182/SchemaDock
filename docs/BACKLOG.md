# Backlog vertical slice

Acuan produk dan kriteria MVP: [dokumen final](DATABASE_MANAGER_FINAL.md). Ini adalah urutan awal yang dapat disesuaikan oleh pengguna dan berdasarkan hasil spike. Status: **Belum dimulai**, **Berjalan**, **Terblokir**, atau **Selesai**. Catat bukti nyata, bukan target yang diasumsikan telah lulus.

| ID | Pekerjaan dan hasil yang dapat ditinjau | Kriteria penerimaan | Status | Bukti / hambatan |
| --- | --- | --- | --- | --- |
| S0 | Fondasi repo minimum: workspace Rust, crate awal, toolchain, lisensi MIT, dan CI dasar | Struktur sesuai kebutuhan spike; pemeriksaan dasar yang tersedia berjalan; batasan platform dicatat | Selesai | Windows: fmt, clippy, dan test (0 test) lulus dengan toolchain terpin 1.100.1; run lulus. [CI Windows lulus](https://github.com/azkal182/SchemaDock/actions/runs/50585536336) untuk commit `4b58cd8`. macOS dan Linux belum diuji. |
| S1 | Spike GPUI dan runtime: jendela Windows responsif selama operasi async, termasuk shutdown | Catat versi, perangkat dan hasil; buktikan respons UI serta cleanup atau catat kegagalan | Selesai | Debug dan release Windows: klik saat timer Tokio aktif mengubah UI; menutup jendela membatalkan task dan proses exit 0. Pengujian dan batasan di [catatan spike](S1_GPUI_RUNTIME_SPIKE.md); belum ada I/O PostgreSQL atau benchmark. |
| S2 | Spike grid/editor dan PostgreSQL: hasil bertahap, query panjang, cancel dan tutup tab | Ukur skenario dan gate pada bagian 9 dokumen final; catat go/no-go dan keterbatasan, termasuk tipe dan TLS yang belum terbukti | Belum dimulai | — |
| S3 | Walking skeleton: konfigurasi sementara → koneksi PostgreSQL → satu query → hasil di UI | Alur melalui lapisan yang relevan; hasil dan error terlihat; cancel dan cleanup dasar diverifikasi dengan PostgreSQL terisolasi | Belum dimulai | — |
| S4 | Profil lokal: buat dan buka profil yang bertahan setelah restart | Metadata tersimpan di SQLite; kredensial tidak tersimpan plaintext; kondisi keychain tidak tersedia ditangani | Belum dimulai | — |
| S5 | Koneksi nyata: tes koneksi, TLS dan pengelolaan sesi tab | Error dapat ditindaklanjuti; mode TLS dan lifecycle diuji sesuai cakupan; hasil lama tidak menimpa run baru | Belum dimulai | — |
| S6 | Explorer: navigasi schema hingga tabel dan kolom | Metadata dimuat bertahap, refresh berfungsi, dan privilege terbatas ditangani | Belum dimulai | — |
| S7 | SQL editor dan result grid | Satu statement/seleksi berjalan; status, cancel, batas baris dan byte, NULL, tipe tidak didukung, dan pemotongan terlihat | Belum dimulai | — |
| S8 | Table viewer baca saja | Isi tabel ditampilkan dengan pagination deterministik, server-side sort, dan struktur kolom | Belum dimulai | — |
| S9 | Hardening dan beta Windows | Skenario penerimaan MVP, privasi, upgrade, packaging, dan pengujian relevan pada PostgreSQL 14/15/16 dibuktikan; kekurangan dicatat | Belum dimulai | — |

S3–S9 adalah tema awal, bukan tugas tunggal yang harus dikerjakan sekaligus. Pecah masing-masing menjadi slice yang lebih kecil sebelum implementasi; tulis dependensi dan kriteria penerimaan spesifik. S0–S2 merupakan prasyarat atau spike yang menghasilkan artefak dan bukti terukur.
