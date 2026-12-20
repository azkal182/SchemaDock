---
name: database-manager-vertical-slice
description: Implement and verify end-to-end vertical slices in the Database Manager Rust and GPUI repository, including PostgreSQL lifecycle and local-first constraints.
---

# Database Manager: vertical slice

Gunakan untuk implementasi fitur, spike, atau perbaikan dalam repo ini. Baca `AGENTS.md`, bagian relevan `docs/DATABASE_MANAGER_FINAL.md`, dan `docs/BACKLOG.md` sebelum memilih pekerjaan. Instruksi pengguna terbaru mengendalikan prioritas dan scope.

## Alur kerja

1. Pilih slice terkecil yang menghasilkan perilaku atau bukti teknis yang bisa ditinjau. Jelaskan pemicu, hasil yang terlihat, batas scope, dependensi, dan kriteria penerimaan di backlog. Jika prasyarat menghalangi alur ujung ke ujung, buat task fondasi atau spike yang menghasilkan bukti terukur, bukan arsitektur spekulatif.
2. Periksa kode dan status repo; pertahankan perubahan yang sudah ada. Tandai task berjalan dan sampaikan hasil yang akan dikerjakan kepada pengguna.
3. Bangun jalur tipis melalui lapisan yang benar-benar diperlukan: UI/action → application core → kontrak database → implementasi PostgreSQL atau store. Buat hanya komponen yang dibutuhkan slice; UI tidak mengakses driver atau credential secara sembarangan, dan core tidak bergantung pada GPUI. Fake boleh dipakai untuk test; jangan menyajikannya sebagai bukti integrasi PostgreSQL.
4. Verifikasi perilaku dan kondisi gagal yang relevan. Gunakan test unit atau fake untuk logika dan lifecycle; gunakan PostgreSQL terisolasi untuk perilaku protokol, koneksi, tipe, dan cancel yang membutuhkan server nyata. Uji matriks 14/15/16 saat lingkungan tersedia; catat versi yang benar-benar diuji. Untuk UI atau performa, catat platform, skenario, build, dan hasil pengukuran aktual. Jangan mengklaim target terpenuhi hanya dari kompilasi.
5. Perbarui backlog dengan status, bukti perintah dan hasil, keterbatasan, serta langkah berikutnya. Laporkan perubahan, cara verifikasi, dan risiko. Jika lingkungan atau keputusan menghalangi, lanjutkan pekerjaan independen yang sah dan tandai yang terblokir secara spesifik.

## Invarian teknis

- Query dan I/O tidak memblokir UI. Setiap operasi query memiliki kepemilikan task, identitas eksekusi, pembatalan dan cleanup yang sesuai; hasil lama tidak boleh menimpa eksekusi baru.
- Jangan mengubah SQL pengguna secara diam-diam. Batasi hasil berdasarkan baris dan byte, bedakan NULL dan nilai kosong, dan tampilkan pemotongan atau tipe yang belum didukung secara eksplisit sesuai scope slice.
- Gunakan parameter untuk nilai pada query internal dan quoting identifier PostgreSQL yang diuji. Label environment dan mode read-only adalah bantuan, bukan batas keamanan.
- Profil dan metadata lokal menggunakan SQLite; password opsional hanya di keychain. Jangan log password, connection string lengkap, SQL, parameter, atau hasil query. Pastikan error dan diagnostik tidak membocorkan data tersebut.
- Pin dependency dan toolchain saat fondasi dibuat. Gunakan hasil spike untuk mengonfirmasi GPUI/Tokio, TLS, decoder tipe, dan cancellation; jangan menyatakan usulan performa sebagai hasil benchmark.
- Jangan membangun table editor, SSH, sinkronisasi, atau driver lain sebagai bagian dari MVP tanpa instruksi pengguna.

## Selesai

Sebuah slice selesai jika perilaku dan kriteria penerimaan yang disepakati terbukti, pemeriksaan yang sesuai lulus, dan backlog mencatat bukti serta batasannya. Jika pemeriksaan tidak tersedia atau gagal, laporkan status sebenarnya dan jangan menandai selesai.
