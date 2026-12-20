---
name: database-manager-gpui
description: Build and measure GPUI desktop interactions, SQL editor, result grid, and Tokio integration for Database Manager.
---

# GPUI dan desktop

Baca `AGENTS.md`, skill vertical slice, dan bagian UI serta spike pada dokumen final. Windows adalah target awal; jangan menganggap OS lain telah diuji. Pin revision GPUI dan `gpui_platform` yang kompatibel setelah divalidasi.

Hubungkan I/O Tokio ke UI melalui mekanisme yang dibuktikan spike; jangan blokir UI thread. Pastikan penutupan tab dan aplikasi membersihkan task. UI hanya menerapkan event dari `run_id` aktif. Pertahankan navigasi keyboard, focus, Unicode, IME, DPI dan aksesibilitas sesuai cakupan perubahan.

Untuk grid, virtualisasi rendering tidak menggantikan batas memori data. Bedakan NULL dari string kosong, tampilkan data terpotong dan tipe tidak didukung, dan jangan menyalin data parsial tanpa peringatan. Untuk editor, jangan mengubah SQL pengguna diam-diam. Pusatkan teks untuk bahasa Indonesia dan Inggris.

Catat perangkat, OS, versi dependency, jenis build dan skenario ketika mengukur performa. Kriteria bagian 9 dokumen final merupakan target awal, bukan bukti bahwa spike lulus.
