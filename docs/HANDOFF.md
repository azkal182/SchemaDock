# Handoff proyek

[Backlog](BACKLOG.md) adalah sumber status task; [dokumen final](DATABASE_MANAGER_FINAL.md) adalah acuan produk dan arsitektur. Periksa Git dan kondisi aktual sebelum melanjutkan.

## Kondisi saat ini

- Nama aplikasi adalah SchemaDock, dengan tagline “Your databases, one workspace.”; package desktop bernama `schemadock-desktop`.
- S0 menghasilkan workspace Rust, toolchain terpin 1.100.1, Cargo.lock, lisensi MIT dan workflow CI Windows. S1 menambahkan spike GPUI 0.3.0 dan Tokio 1.54.2; belum ada koneksi PostgreSQL.
- Windows prioritas; PostgreSQL 14, 15, 16 target pengujian. SQLite dan keychain masih rencana, belum diimplementasikan.
- Sebelum perubahan S0, branch `master` bersih dan memiliki commit `9f08000`; catatan sebelumnya yang menyebut belum ada commit sudah kedaluwarsa.

## Task aktif dan hambatan

- S0 selesai sesuai kriteria backlog; [CI Windows lulus](https://github.com/azkal182/SchemaDock/actions/runs/50585536336) pada commit `4b58cd8`. Rustup awalnya ditolak akses temp dalam sandbox; toolchain terpin berhasil dipasang di luar sandbox dengan izin pengguna.
- S1 selesai sesuai kriteria backlog untuk timer sintetis; [catatan spike](S1_GPUI_RUNTIME_SPIKE.md) memuat bukti dan batasannya. macOS dan Linux belum diuji; S2–S9 belum dimulai.

## Verifikasi terakhir

- Setelah penggantian nama, `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets --offline -- -D warnings`, `cargo test --locked --workspace --offline`, dan `cargo run --locked --offline -p schemadock-desktop` lulus. Test menjalankan 0 test; output run menampilkan nama dan tagline baru.
- Pada Windows dengan toolchain terpin 1.100.1, `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets --offline -- -D warnings`, dan `cargo test --locked --workspace --offline` lulus; test menjalankan 0 test. `cargo +stable run --locked --offline -p database-manager-desktop` lulus pada versi yang sama.
- S1: build debug dan release Windows, klik saat task berjalan, serta penutupan saat task aktif berhasil; fmt, clippy, dan test lulus (0 test). Belum ada pengujian integrasi PostgreSQL atau benchmark.

## Langkah berikutnya

1. Lanjutkan S2 sesuai prioritas pengguna; spike S1 belum membuktikan I/O dan cancellation PostgreSQL.
2. Jangan commit, push, atau rilis tanpa instruksi pengguna.
