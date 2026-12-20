---
name: database-manager-rust-architecture
description: Develop Rust workspace structure, application services, and dependency boundaries for the Database Manager project.
---

# Rust dan arsitektur

Baca `AGENTS.md`, skill `database-manager-vertical-slice`, dan bagian arsitektur dokumen final yang relevan. Buat crate dan abstraksi hanya jika dibutuhkan slice atau pengujian. Desktop GPUI menghubungi application service; `app-core` dan `db-core` tidak bergantung pada GPUI, storage konkret, atau layanan akun. Composition root memasang implementasi konkret. Kontrak driver dibenarkan oleh isolasi core dan fake driver, bukan generalisasi spekulatif.

Gunakan Rust stable dan pin toolchain serta dependency saat fondasi dibuat. Gunakan error domain bertipe dan pesan yang dapat ditindaklanjuti tanpa rahasia. Hindari `unwrap`/`expect` pada kegagalan runtime yang dapat diperkirakan, lock saat menunggu I/O, dan clone hasil besar yang tidak perlu. Utamakan safe Rust; jelaskan invariant bila `unsafe` diperlukan.

Jalankan pemeriksaan yang relevan dan tersedia (`cargo fmt`, `cargo clippy`, `cargo test`); catat kegagalan atau prasyarat yang belum tersedia di backlog. Jangan membuat klaim integrasi hanya dari unit test.
