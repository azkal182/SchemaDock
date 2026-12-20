# SchemaDock

*Your databases, one workspace.*

Fondasi awal klien database desktop local-first. Crate desktop saat ini menjalankan spike jendela GPUI dan runtime Tokio; PostgreSQL belum diimplementasikan.

Instal Rust melalui rustup. Toolchain dan komponen tercantum di `rust-toolchain.toml`. Dari direktori repo, jalankan:

```text
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo run --locked -p schemadock-desktop
```

Windows adalah platform prioritas; CI Windows telah lulus. Platform lain belum diverifikasi. Rencana dan status pekerjaan ada di `docs/BACKLOG.md`.
