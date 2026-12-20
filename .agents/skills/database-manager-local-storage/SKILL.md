---
name: database-manager-local-storage
description: Implement local-first SQLite persistence, migrations, and OS credential storage for Database Manager.
---

# Local-first dan storage

Baca bagian local-first, penyimpanan dan privasi pada dokumen final serta skill vertical slice. SQLite menyimpan metadata dan pengaturan lokal; database target PostgreSQL tetap terpisah. Aplikasi inti tidak boleh mensyaratkan login atau backend sync.

Password hanya disimpan secara opsional di keychain OS; jika tidak tersedia, minta password tiap sesi tanpa fallback plaintext. Riwayat SQL permanen mati secara default; draft mengikuti pengaturannya. Hindari menyimpan hasil query kecuali desain dan instruksi secara eksplisit mengizinkan.

Gunakan konvensi identitas dan metadata sync-ready yang dijelaskan dokumen tanpa membangun protokol sync. Migrasi SQLite maju-saja, dengan backup sebelum migrasi dan penolakan versi store yang lebih baru. Uji upgrade, kegagalan migrasi, dan perilaku keychain yang relevan; catat platform yang benar-benar diuji.
