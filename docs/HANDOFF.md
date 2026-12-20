# Handoff proyek

Catatan operasional terbaru untuk sesi berikutnya. [Backlog](BACKLOG.md) adalah sumber status task; [dokumen final](DATABASE_MANAGER_FINAL.md) adalah acuan produk dan arsitektur. Periksa kondisi file dan Git sebelum mengambil keputusan karena catatan ini dapat tertinggal.

## Kondisi saat ini

- Proyek masih pada tahap perencanaan dan persiapan workflow agent. Belum ada workspace Rust, kode aplikasi, CI, atau berkas lisensi MIT.
- Dokumen final, backlog, `AGENTS.md`, dan enam skill teknis sudah dibuat. Skill tersedia di `.agents/skills/` dan telah lolos validasi format `quick_validate.py`.
- Windows adalah prioritas; PostgreSQL 14, 15, dan 16 adalah target matriks pengujian. UI direncanakan mendukung bahasa Indonesia dan Inggris, dengan lisensi MIT.
- SQLite direncanakan untuk metadata lokal; password opsional disimpan di keychain OS. Implementasi dan perilakunya belum diuji.

## Task aktif dan hambatan

- Tidak ada slice implementasi yang sedang berjalan. S0–S9 di backlog masih **Belum dimulai**.
- Pada pemeriksaan saat catatan ini dibuat, repo belum memiliki commit dan berkas proyek masih untracked. Periksa ulang `git status` pada sesi berikutnya; jangan mengasumsikan kondisi Git tidak berubah.

## Verifikasi terakhir

- Enam skill lolos validator format `quick_validate.py`. Ini bukan pengujian perilaku agent.
- Belum ada build, pengujian Rust, integrasi PostgreSQL, atau spike GPUI yang dapat dijalankan karena implementasi belum dibuat.

## Langkah berikutnya

1. Ikuti prioritas pengguna terbaru. Jika diminta mulai mengembangkan, pecah S0 menjadi pekerjaan fondasi yang dapat ditinjau, lalu lanjutkan urutan spike dan vertical slice di backlog.
2. Tambahkan berkas lisensi MIT sebagai bagian S0; tentukan pemegang hak cipta berdasarkan informasi yang tersedia atau minta informasi jika diperlukan.
3. Jangan membuat commit, push, atau rilis tanpa instruksi pengguna yang sesuai.
