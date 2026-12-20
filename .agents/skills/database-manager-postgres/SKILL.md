---
name: database-manager-postgres
description: Implement PostgreSQL connections, metadata, query execution, streaming, cancellation, and type handling in Database Manager.
---

# PostgreSQL

Baca bagian sesi dan PostgreSQL pada dokumen final serta skill vertical slice. PostgreSQL 14, 15 dan 16 adalah target matriks pengujian; laporkan versi yang benar-benar diuji. Gunakan server test terisolasi, bukan database produksi.

Pertahankan sesi metadata per profil dan sesi query per tab sesuai desain. Satu eksekusi aktif per tab memakai `run_id`; abaikan event lama. Implementasikan cancel menggunakan mekanisme server dan jalur cleanup yang teruji; ketika status sesi tidak pasti, tutup sesi dan komunikasikan hilangnya state sesi. Perubahan pada transaksi dan hasil terpotong harus terlihat kepada pengguna.

Batasi hasil berdasarkan baris, byte dan ukuran sel; streaming dan virtualisasi masing-masing tidak menjamin batas memori sendiri. Jangan menambahkan LIMIT atau membungkus SQL pengguna secara diam-diam. Tangani NULL, tipe wajib dan fallback eksplisit untuk tipe asing. Parameterisasi nilai pada query internal, dan quote identifier melalui fungsi yang diuji.

TLS, decoder tipe, status transaksi dan perilaku pembatalan adalah keputusan yang membutuhkan validasi; jangan menyatakan dukungan penuh sebelum diuji. Role database read-only adalah batas hak akses; toggle aplikasi hanya pengaman. Gunakan tes integrasi nyata untuk perilaku protokol, TLS, tipe dan cancel.
