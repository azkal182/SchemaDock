---
name: database-manager-security-testing
description: Verify privacy, reliability, and appropriate tests for Database Manager changes and release readiness.
---

# Privasi dan verifikasi

Baca bagian keamanan, pengujian dan penerimaan pada dokumen final. Tentukan risiko dan bukti yang relevan untuk slice; jangan menambah tes yang hanya mengulang implementasi. Pisahkan bukti unit/fake, integrasi PostgreSQL nyata, UI, dan benchmark.

Jangan masukkan password, connection string lengkap, isi SQL, parameter, atau hasil query ke log default, error chain, panic report, atau diagnostik. Gunakan allowlist dan nilai rahasia sintetis pada pengujian redaksi. Jangan gunakan data nyata untuk fixture.

Uji kondisi gagal yang relevan, termasuk cancel, disconnect, hasil basi, batas memori, dan cleanup untuk perubahan lifecycle. Matriks target PostgreSQL adalah 14/15/16 dan Windows prioritas; catat secara spesifik versi dan platform yang teruji, tidak tersedia, atau gagal. CI dan benchmark hanya dianggap lulus berdasarkan hasil aktual.
