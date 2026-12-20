# Panduan AI agent

Dokumen produk dan arsitektur yang menjadi acuan adalah [DATABASE_MANAGER_FINAL.md](docs/DATABASE_MANAGER_FINAL.md). Baca bagian yang relevan sebelum mengubah implementasi. Ikuti instruksi pengguna terbaru jika ada perubahan keputusan; jangan menganggap pilihan yang masih perlu spike sudah tervalidasi.

Untuk pekerjaan implementasi, baca dan ikuti [skill vertical slice](.agents/skills/database-manager-vertical-slice/SKILL.md). Baca juga skill yang relevan: [Rust dan arsitektur](.agents/skills/database-manager-rust-architecture/SKILL.md), [GPUI](.agents/skills/database-manager-gpui/SKILL.md), [PostgreSQL](.agents/skills/database-manager-postgres/SKILL.md), [penyimpanan lokal](.agents/skills/database-manager-local-storage/SKILL.md), dan [privasi serta pengujian](.agents/skills/database-manager-security-testing/SKILL.md). Kerjakan satu slice yang menghasilkan perilaku yang dapat dibuktikan melalui lapisan terkait; hindari menyelesaikan semua lapisan secara terpisah sebelum ada alur yang dapat dicoba. Pekerjaan fondasi atau spike yang memang menjadi prasyarat boleh berdiri sendiri dengan bukti hasil yang jelas.

Gunakan [backlog](docs/BACKLOG.md) untuk memilih dan melacak pekerjaan. Perbarui status, bukti verifikasi, serta hambatan saat memulai dan menyelesaikan pekerjaan yang relevan. Jangan menandai selesai jika kriteria penerimaan belum terbukti; catat pengujian yang belum dapat dijalankan dan alasannya. Perubahan kecil yang tidak terkait backlog tidak perlu membuat task baru.

## Handoff antar-sesi

- Pada awal setiap sesi yang berkaitan dengan proyek, baca [handoff](docs/HANDOFF.md) dan backlog, lalu periksa keadaan aktual repo dan `git status` sebelum menyimpulkan apa yang sudah dikerjakan atau melanjutkan task. Bila catatan berbeda dari kondisi repo, selidiki dan perbaiki catatan berdasarkan bukti; jangan menimpa perubahan pengguna.
- Saat memulai pekerjaan, catat task aktif dan statusnya di backlog jika relevan. Sebelum mengakhiri sesi yang mengubah proyek, perbarui handoff dengan hasil, pekerjaan yang masih berjalan, bukti pengujian, hambatan, dan langkah berikutnya. Sinkronkan status task terkait di backlog. Jawaban informasional tanpa perubahan proyek tidak perlu menulis ulang berkas.
- Catat hanya fakta yang dapat dibuktikan, termasuk pemeriksaan yang gagal atau belum dijalankan. Jangan menyalin password, connection string, SQL pengguna, data hasil query, atau rahasia lain ke catatan. Instruksi pengguna terbaru tetap menentukan prioritas.

Windows adalah platform prioritas; PostgreSQL 14, 15, dan 16 merupakan matriks pengujian yang ditargetkan. Aplikasi local-first tanpa akun wajib; SQLite menyimpan metadata lokal, sedangkan password hanya boleh disimpan secara opsional di keychain OS. Jangan memasukkan data rahasia, SQL pengguna, atau hasil query ke log default. Fitur di luar MVP tidak boleh diam-diam memperluas scope.

Jaga perubahan pengguna yang ada. Jangan melakukan commit, push, rilis, atau perubahan destruktif tanpa instruksi yang sesuai. Laporkan hasil yang benar-benar dicapai, pengujian, risiko, dan keputusan atau hambatan yang membutuhkan perhatian pengguna.
