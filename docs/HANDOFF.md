# Handoff proyek

[Backlog](BACKLOG.md) adalah sumber status task; [dokumen final](DATABASE_MANAGER_FINAL.md) adalah acuan produk dan arsitektur. Periksa Git dan kondisi aktual sebelum melanjutkan.

## Kondisi saat ini

- Nama aplikasi adalah SchemaDock, dengan tagline “Your databases, one workspace.”; package desktop bernama `schemadock-desktop`.
- S0 menghasilkan workspace Rust, crate desktop minimal, toolchain terpin 1.100.1, Cargo.lock, lisensi MIT dan workflow CI Windows. Crate hanya mencetak pesan; belum ada GPUI atau koneksi PostgreSQL.
- Windows prioritas; PostgreSQL 14, 15, 16 target pengujian. SQLite dan keychain masih rencana, belum diimplementasikan.
- Sebelum perubahan S0, branch `master` bersih dan memiliki commit `9f08000`; catatan sebelumnya yang menyebut belum ada commit sudah kedaluwarsa.

## Task aktif dan hambatan

- S0 terblokir pada pembuktian workflow CI di layanan CI. Rustup awalnya ditolak akses temp dalam sandbox; toolchain terpin berhasil dipasang di luar sandbox dengan izin pengguna, dan pemeriksaan kemudian lulus tanpa override.
- Workflow CI disiapkan untuk Windows tetapi belum dijalankan pada layanan CI. macOS dan Linux belum diuji. S1–S9 belum dimulai.

## Verifikasi terakhir

- Setelah penggantian nama, `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets --offline -- -D warnings`, `cargo test --locked --workspace --offline`, dan `cargo run --locked --offline -p schemadock-desktop` lulus. Test menjalankan 0 test; output run menampilkan nama dan tagline baru.
- Pada Windows dengan toolchain terpin 1.100.1, `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets --offline -- -D warnings`, dan `cargo test --locked --workspace --offline` lulus; test menjalankan 0 test. `cargo +stable run --locked --offline -p database-manager-desktop` lulus pada versi yang sama.
- Belum ada pengujian GPUI, integrasi PostgreSQL, atau CI jarak jauh.

## Langkah berikutnya

1. Verifikasi workflow saat layanan CI tersedia; remote origin sudah dikonfigurasi dan push memerlukan instruksi pengguna.
2. Lanjutkan S1 sesuai prioritas pengguna.
3. Jangan commit, push, atau rilis tanpa instruksi pengguna.
