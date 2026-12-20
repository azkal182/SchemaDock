# Spike S1 — GPUI dan Tokio

## Lingkungan dan rancangan

- Windows 11 Pro 10.0.26200; perangkat MSI MS-7D20, RAM terdeteksi 34.252.378.112 byte.
- Rust 1.100.1, GPUI dan gpui_platform 0.3.0, Tokio 1.54.2; versi dependency terkunci di Cargo.lock.
- Satu Tokio runtime menjalankan simulasi timer; hasil dikirim lewat oneshot ke task foreground GPUI, yang memperbarui entity. Penutupan jendela terakhir membatalkan dan menunggu worker sebelum shutdown runtime.

## Bukti awal

- Build debug Windows: task 60 detik berjalan; klik mengubah penghitung dari 0 ke 1 ketika status masih running. Menutup jendela saat task aktif menghasilkan `Background operation cancelled` dan `Runtime shutdown complete`; proses exit code 0.
- Build release Windows: `cargo build --release --locked --offline -p schemadock-desktop` lulus; klik mengubah penghitung dari 0 ke 1 saat task berjalan, lalu menutup jendela menghasilkan pesan pembatalan dan shutdown yang sama dengan exit code 0.
- Pada build debug sebelumnya dengan timer 20 detik, status UI berubah menjadi completed dan penutupan menghasilkan `Background operation completed before shutdown`; proses exit code 0.
- `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets --offline -- -D warnings`, dan `cargo test --locked --workspace --offline` lulus; 0 test otomatis.

## Batas bukti

Ini simulasi timer, bukan I/O atau pembatalan PostgreSQL. Belum ada pengukuran latensi, deadlock berulang, resource leak, grid/editor, aksesibilitas, atau pengujian lintas platform. Pengamatan ini bukan benchmark performa; gate grid/editor dan PostgreSQL adalah S2.
