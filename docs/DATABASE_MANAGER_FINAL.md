# SchemaDock — Dokumen Arsitektur dan Rencana MVP

*Your databases, one workspace.*

**Status:** acuan final perencanaan; keputusan yang membutuhkan spike tetap harus divalidasi.  
**Platform:** Windows, macOS, Linux · **Stack:** Rust + GPUI · **Database pertama:** PostgreSQL · **Model:** local-first

## Bagian I — Rencana MVP dan Keputusan Teknis

### Cara menggunakan dokumen

Bagian I menetapkan cakupan dan keputusan MVP yang lebih spesifik. Bagian II memuat visi, arsitektur, standar pengembangan, dan arah produk jangka panjang. Jika ada perbedaan cakupan atau tahapan, Bagian I berlaku untuk MVP. Keputusan yang ditandai untuk validasi dan angka usulan bukan hasil pengujian.

## 1. Ringkasan rencana MVP

Rencana MVP menerapkan prinsip local-first, pemisahan core/UI, privasi, dan gate spike GPUI dengan cakupan dan keputusan berikut:

1. **MVP = klien PostgreSQL lokal yang read-mostly**: koneksi, explorer, SQL editor, result grid, table viewer (baca). Table editor, SSH, akun, dan sync ditunda, tetapi *pintu masuknya* disiapkan sekarang dengan biaya kecil.
2. **Walking skeleton lebih dulu**: satu jalur tipis connect → query → grid di semua layer sebelum melebarkan fitur.
3. **Model sesi dan operasi yang eksplisit** (siapa memegang koneksi, state machine query, pembatalan, hasil basi). Ini sumber bug terbesar pada database client.
4. **Rincian PostgreSQL yang perlu ditangani sejak awal**: koneksi terikat ke satu database, strategi tipe data, eksekusi multi-statement, indikator transaksi, batas read-only.
5. **Skema SQLite yang sync-ready** tanpa membangun sync: ID stabil, revisi, `deleted_at`, cakupan akun.
6. **Ambang go/no-go spike yang terukur** dan rencana cadangan jika GPUI gagal pada grid/editor.
7. **Register risiko**, **roadmap dengan estimasi kasar**, dan **daftar keputusan yang perlu Anda tentukan**.

Prinsip dan standar arsitektur selengkapnya tercantum pada Bagian II.

## 2. Definisi MVP

### Masuk MVP

| Area | Cakupan |
| --- | --- |
| Koneksi | Form profil, tempel connection string (`postgres://`), tes koneksi, mode TLS eksplisit, label environment (dev/staging/prod) dengan warna, password di OS keychain (opsional) |
| Explorer | Database, schema, tabel, view, materialized view, kolom, index, constraint; pemuatan malas; pencarian cepat; refresh; sembunyikan schema sistem secara default |
| SQL editor | Multi-tab, multiline, undo/redo, syntax highlighting dasar, buka/simpan file `.sql`, jalankan *statement saat ini* atau *seleksi*, batalkan, tampilkan durasi dan status |
| Result grid | Virtualisasi baris dan kolom, seleksi, navigasi keyboard, resize kolom, copy (TSV/CSV/JSON), NULL dibedakan dari string kosong, banner jika hasil terpotong |
| Table viewer | Lihat isi tabel (baca saja), paginasi deterministik, sort sisi server, lihat struktur kolom |
| Keandalan | Cancel, timeout koneksi, reconnect manual, tutup tab saat query berjalan tanpa kebocoran, error bertipe dengan pesan yang bisa ditindaklanjuti |
| Operasional | Log lokal aman, pengaturan dasar, keyboard shortcut dengan command palette, crash log lokal yang diredaksi |

### Tidak masuk MVP, tetapi disiapkan

| Fitur | Disiapkan sekarang lewat |
| --- | --- |
| Table editor | Identifikasi primary key di metadata, pemisahan query internal vs query pengguna |
| SSH tunnel | Abstraksi `Connector` (bagian 5) |
| Akun dan sync | Kolom `id`, `rev`, `updated_at`, `deleted_at`, `scope` pada SQLite (bagian 6) |
| Driver kedua | `Capabilities`, `Dialect`, dan tipe nilai netral di `db-core` |
| Export CSV/JSON file penuh | Pipeline hasil berbasis stream, bukan array di memori |
| Riwayat SQL permanen | Tabel dan pengaturan siap, default mati |

### Sengaja tidak dikerjakan

AI assistant, kolaborasi tim, migration designer, ER diagram, import data, manajemen role/privilege, plugin system, update otomatis, dukungan database selain PostgreSQL.

### Kriteria MVP selesai (skenario penerimaan)

1. Install baru → tambah profil → tes koneksi → simpan → query pertama berjalan, tanpa internet selain jalur ke database.
2. Explorer dengan 5.000 tabel tetap responsif; objek dimuat bertahap.
3. `SELECT` yang menghasilkan jutaan baris berhenti pada batas, menampilkan banner “terpotong”, memori tetap di bawah batas, UI tidak freeze.
4. `pg_sleep(60)` dibatalkan dalam waktu wajar dan sesi tetap dapat dipakai.
5. Tutup tab saat query berjalan: task berhenti, koneksi dilepas, tidak ada hasil lama yang muncul di tab lain.
6. Putus jaringan saat query: error jelas, aksi reconnect, tidak ada state setengah jadi.
7. Restart aplikasi: profil tetap ada; password dibaca dari keychain; bila keychain tidak tersedia, aplikasi meminta password tanpa menyimpannya ke file.
8. Tipe yang belum didukung ditampilkan dengan placeholder eksplisit, bukan kosong.
9. Test otomatis membuktikan password, connection string, dan isi SQL tidak muncul di log default.
10. Smoke test lulus di semua OS yang diumumkan sebagai didukung.

## 3. Keputusan yang dikunci sekarang (ADR ringkas)

Tulis masing-masing sebagai file pendek di `docs/adr/`. Status “validasi” berarti diputuskan arahnya, dikonfirmasi pada spike.

| ID | Keputusan | Alasan | Validasi |
| --- | --- | --- | --- |
| ADR-01 | Satu Tokio runtime milik aplikasi untuk semua I/O database; hasil dikirim ke GPUI lewat channel dan diterapkan ke entity di `cx.spawn` | `tokio-postgres` butuh Tokio; GPUI punya executor sendiri. Kandidat penghubung: crate `gpui_tokio` dari repo Zed | Spike: shutdown bersih, cancel, tidak ada deadlock |
| ADR-02 | `tokio-postgres` dengan protokol extended (`query_raw`, stream), decoder nilai sendiri berbasis byte mentah | Streaming dan batas baris/byte; tidak gagal pada tipe asing karena decoder menerima semua OID | Spike tipe (bagian 5.3) |
| ADR-03 | MVP menjalankan **satu statement per eksekusi** (statement di kursor atau seleksi) | Extended protocol tidak menerima multi-statement. Script penuh menyusul setelah splitter teruji | Uji splitter: dollar-quote, komentar, string |
| ADR-04 | Satu sesi metadata per profil + satu sesi per tab query (lazy, dibatasi) | Menjaga semantik transaksi, temp table, `SET` per tab; tidak ada pool per profil | Uji batas sesi dan cleanup |
| ADR-05 | Metadata dari `pg_catalog`, bukan `information_schema` | Lebih cepat dan mencakup partitioned table, matview, foreign table | Uji pada schema besar |
| ADR-06 | TLS dengan `rustls`; mode `disable`, `require`, `verify-ca`, `verify-full` | Menghindari ketergantungan OpenSSL di packaging Linux; semantik sama dengan libpq | Spike TLS, termasuk `verify-ca` tanpa hostname |
| ADR-07 | SQLite lewat `rusqlite` (bundled) pada thread kerja khusus, WAL, migrasi maju-saja dengan backup sebelum migrasi | Sederhana, tanpa async yang tidak perlu | Uji upgrade dan DB dari versi lebih baru |
| ADR-08 | Credential lewat crate `keyring`; **tidak ada fallback plaintext**. Tanpa keychain, password diminta tiap sesi | Sesuai prinsip privasi; Linux bergantung pada Secret Service | Uji di 3 OS dan saat layanan mati |
| ADR-09 | ID entitas UUIDv7, waktu UTC milidetik (integer), satu library waktu (`time`) | Berurutan, aman untuk sync kelak | — |
| ADR-10 | Semua aksi lewat sistem action GPUI + command palette dari awal | Shortcut dapat dikustomisasi, testable, cocok untuk fitur masa depan | Prototype |
| ADR-11 | Satu proses aplikasi, banyak jendela; instance kedua tidak membuka SQLite yang sama | Menghindari konflik tulis ke store lokal | Uji lock file |
| ADR-12 | Teks UI dipusatkan pada satu modul (bukan string tersebar) | i18n (Indonesia/Inggris) dapat ditambah tanpa refactor besar | — |

## 4. Model sesi, operasi, dan state

Bagian ini inti keandalan aplikasi. Putuskan sebelum menulis UI query.

### 4.1 Kepemilikan sesi

```text
Profil (host, port, database, user)
 ├─ MetadataSession   : 1 per profil terhubung, untuk explorer; statement_timeout pendek
 └─ QuerySession      : 1 per tab query/table viewer, dibuat saat eksekusi pertama
```

- Batas awal: maksimum sesi per profil (usulan 6, dapat diatur). Jika terlampaui, tampilkan pesan, jangan diam-diam berbagi sesi.
- Sesi idle ditutup setelah batas waktu (usulan 10 menit) dan dibuka ulang saat dibutuhkan; jika tab sedang berada di dalam transaksi, jangan tutup tanpa peringatan.
- **PostgreSQL mengikat koneksi ke satu database.** Membuka database lain dari explorer berarti sesi baru ke profil turunan (host dan kredensial sama, `dbname` berbeda), bukan `USE`.

### 4.2 State machine eksekusi query

```text
Idle → Connecting → Running → Streaming → Completed
                       │          │        ├→ Truncated   (batas baris/byte tercapai)
                       │          │        └→ Failed
                       └──────────┴→ Cancelling → Cancelled | Failed | SessionUncertain
```

Aturan:

- Setiap eksekusi memiliki `run_id` yang naik monoton per tab. UI hanya menerima event dengan `run_id == run_aktif`; selain itu dibuang. Ini mencegah respons terlambat menimpa hasil baru.
- Satu eksekusi aktif per tab. Tombol Run berubah menjadi Cancel.
- **Protokol cancel**: (1) UI langsung masuk `Cancelling`; (2) kirim `CancelRequest` lewat koneksi terpisah (`CancelToken`, butuh konfigurasi TLS yang sama); (3) tunggu stream berakhir dengan SQLSTATE `57014` → `Cancelled`; (4) bila tidak selesai dalam batas waktu (usulan 5 dtk) → `SessionUncertain`: tutup dan buka ulang sesi, beri tahu pengguna bahwa transaksi, temp table, dan `SET` sesi hilang; (5) cancel yang tiba setelah query selesai adalah no-op.
- Saat batas baris/byte tercapai, berhenti mengonsumsi stream **dan kirim cancel**, karena menjatuhkan stream saja tidak menghentikan server. Perilaku ini harus dibuktikan pada spike.
- Menutup tab = cancel + tutup sesi + tunggu task selesai (dengan batas waktu). Menutup aplikasi menjalankan jalur yang sama untuk semua tab.

### 4.3 Pipeline hasil dan anggaran memori

Driver memancarkan event, bukan array besar:

```rust
// db-core (sketsa; bentuk final ditetapkan setelah spike)
pub enum QueryEvent {
    Columns(Vec<ColumnMeta>),      // nama, OID/tipe, nullable bila diketahui
    Rows(RowBatch),                // dibatasi jumlah baris DAN byte per batch
    Notice(DbNotice),
    Truncated(TruncationReason),   // Rows | Bytes | CellSize
    Complete { tag: CommandTag, rows_affected: Option<u64> },
}                                  // kegagalan = Err pada akhir stream

pub enum CellValue {
    Null,
    Text(Box<str>),
    Truncated { preview: Box<str>, original_bytes: u64 },
    Unsupported { type_name: Box<str> },   // tidak pernah kosong atau tersembunyi
}
```

Batas awal (**usulan, kalibrasi setelah benchmark**):

| Batas | SQL editor | Table viewer |
| --- | --- | --- |
| Baris | 10.000 | 500 per halaman |
| Total byte hasil | 128 MB | 32 MB |
| Byte per sel | 256 KB (sisanya ditandai terpotong) | 256 KB |

Aturan tambahan: copy dari sel terpotong harus memperingatkan, tidak diam-diam menyalin data parsial. Hasil terpotong di editor **tidak bisa dilanjutkan** (melanjutkan butuh portal dalam transaksi yang mengubah semantik); pengguna menaikkan batas atau menulis `LIMIT/OFFSET` sendiri. Tab hanya menyimpan satu hasil aktif; hasil tab tidak aktif dibebaskan sesuai kebijakan cache.

### 4.4 Abstraksi `db-core` yang dibenarkan

Hindari abstraksi spekulatif. Trait `Driver`/`Session` di `db-core` dibenarkan oleh dua hal nyata: (1) **fake driver** agar `app-core` dapat diuji tanpa PostgreSQL, (2) batas kompilasi yang menjaga core bebas dari GPUI. Jangan menambahkan generalisasi lain sampai driver kedua ada. Gunakan `async_trait` atau enum dispatch; satu implementasi konkret cukup di composition root.

## 5. Hal PostgreSQL yang perlu diputuskan lebih awal

### 5.1 Connector dan SSH tunnel

`tokio-postgres` dapat terhubung lewat stream apa pun (`Config::connect_raw`). Definisikan `trait Connector { async fn open(&self, target) -> impl AsyncRead + AsyncWrite }` dengan implementasi TCP untuk MVP. SSH tunnel kelak hanya implementasi `Connector` baru (kandidat library: `russh`, atau memanggil binary `ssh` sistem; diputuskan saat tahap SSH). Dengan begitu `db-postgres` tidak berubah.

### 5.2 Katalog dan explorer

- Daftar database dari `pg_database`; objek dari `pg_class` (`relkind` r, p, v, m, f), kolom dari `pg_attribute`, key dari `pg_constraint`/`pg_index`. Pakai `pg_get_viewdef`, `pg_get_indexdef`, `pg_get_constraintdef` untuk definisi; rekonstruksi DDL tabel penuh ditunda.
- Jumlah baris di explorer memakai estimasi (`reltuples`) dan diberi label estimasi; jangan `COUNT(*)` otomatis.
- Query metadata berjalan di sesi metadata dengan `statement_timeout` pendek dan menangani privilege terbatas (objek yang tidak boleh dilihat tidak membuat explorer gagal total).

### 5.3 Dukungan tipe, bertingkat

| Tingkat | Tipe | Perilaku |
| --- | --- | --- |
| 1 (wajib MVP) | bool, int2/4/8, float4/8, numeric, text/varchar/char, uuid, date, time, timestamp, timestamptz, json/jsonb, bytea | Format penuh dan benar (numeric tidak lewat float) |
| 2 (usahakan MVP) | enum, array dari tipe tingkat 1, interval, inet/cidr, domain | Dari byte biner/teks yang diketahui |
| 3 (setelah MVP) | range, composite, hstore, geometri, ekstensi | Tampilkan `Unsupported { type_name }` dengan hex bila perlu |

Tes harus mencakup tipe tingkat 3 untuk memastikan tidak ada nilai yang hilang diam-diam.

### 5.4 Eksekusi dan transaksi

- **Auto-commit adalah default**. Jika pengguna menjalankan `BEGIN`, sesi tab berada dalam transaksi dan UI harus menampilkannya (badge “dalam transaksi”, peringatan saat menutup tab). Sepengetahuan saya `tokio-postgres` tidak mengekspos status `ReadyForQuery` secara publik; **verifikasi di spike**. Jika tidak ada, lacak lewat command tag dan tandai indikator sebagai “perkiraan”, atau pertimbangkan decoder protokol tingkat lebih rendah.
- **Script multi-statement**: splitter berbasis tokenizer (kandidat: tokenizer `sqlparser` dialek PostgreSQL) yang memahami string, komentar, dan dollar-quote. Aksi “jalankan semua” menjalankan berurutan, berhenti pada error pertama, dan menampilkan hasil per statement. Ditunda setelah MVP inti; ADR-03 mengatur jalan sementara.
- Meta-command `psql` (`\d`, `\copy`) tidak didukung; nyatakan di dokumentasi.

### 5.5 Mode read-only: pagar, bukan keamanan

Toggle read-only per profil mengatur `default_transaction_read_only = on` saat sesi dibuka. Pengguna masih dapat menimpanya lewat SQL, jadi UI harus menyebutnya “pengaman”, dan dokumentasi menyarankan role database read-only untuk jaminan sebenarnya. Konfirmasi untuk statement berisiko pada profil `prod` (misalnya `DELETE`/`UPDATE` tanpa `WHERE`) bersifat heuristik, bukan batas keamanan.

### 5.6 TLS

Default profil baru: `verify-full` untuk host non-loopback. Untuk loopback, `disable` boleh sebagai default dengan catatan yang terlihat. Mode di bawah `verify-full` diberi label konsekuensinya (`require` mengenkripsi tetapi tidak memverifikasi server). Dukung sertifikat CA kustom. Alur cancel harus memakai TLS yang sama.

## 6. Penyimpanan lokal dan kesiapan sync

### 6.1 Konvensi tabel (berlaku untuk semua entitas yang kelak bisa disinkronkan)

| Kolom | Fungsi |
| --- | --- |
| `id` (UUIDv7, teks) | Identitas stabil lintas perangkat |
| `rev` (integer) | Dinaikkan pada tiap perubahan lokal |
| `created_at`, `updated_at` | UTC milidetik; **bukan** dasar penentu konflik |
| `deleted_at` (nullable) | Hapus lunak sekarang; menjadi tombstone saat sync ada |
| `scope` (`local` default) | `local` atau `account` |
| `owner_account_id` (nullable) | Pemisahan akun A/B kelak |

Kolom-kolom ini nyaris tanpa biaya sekarang dan menghindari migrasi yang menyakitkan nanti. **Jangan** membangun tabel outbox, auth-client, atau sync-protocol sebelum tahap sync dimulai. Siapkan `ProfileRepository` sebagai trait di `app-core` agar repository sadar-sync dapat membungkusnya kelak. Pisahkan model internal profil dari DTO yang akan disinkronkan.

### 6.2 Tabel awal

`connection_profiles`, `app_settings` (key-value bertipe), `saved_queries` (bookmark eksplisit), `query_history` (default mati), `schema_meta` (versi migrasi). Draft tab SQL yang belum disimpan dapat berisi data sensitif: pemulihan draft mengikuti pengaturan riwayat, bukan selalu aktif.

### 6.3 Migrasi dan keselamatan data

Migrasi maju-saja dan idempoten; salin file SQLite sebelum migrasi; aplikasi menolak membuka store dari versi yang lebih baru dengan pesan jelas; uji upgrade dari setiap versi rilis sebelumnya.

### 6.4 Default privasi MVP

| Hal | Default |
| --- | --- |
| Riwayat SQL permanen | Mati (riwayat sesi di memori tetap ada) |
| Pemulihan draft editor | Ikut pengaturan riwayat |
| Password | Hanya jika pengguna memilih simpan |
| Telemetri | Tidak ada |
| Log | Lokal, rotasi, tanpa SQL/nilai/parameter |

## 7. Peta ekstensibilitas

| Pertumbuhan | Yang dikerjakan di MVP | Yang dibangun nanti |
| --- | --- | --- |
| Table editor | Metadata key, pemisahan query internal/pengguna, quoting identifier teruji | Staging perubahan, preview SQL, transaksi, deteksi konflik |
| SSH tunnel | `Connector` | Implementasi tunnel, host key store |
| Sync | Konvensi kolom 6.1, repository trait | OIDC, outbox, protokol, UI konflik |
| Driver lain | `Capabilities`, `Dialect` (quote identifier, tokenizer), `CellValue` netral | Implementasi driver, evaluasi ulang kontrak |
| Export | Pipeline stream | Export CSV/JSON penuh ke file |
| Fitur lanjut (AI, snippet, plugin) | Action system + command palette | Sesuai kebutuhan |

Desain table editor yang perlu dicatat sekarang: edit memakai parameter teks dengan cast sisi server (`$1::text::<tipe dari format_type>`) untuk menghindari encoder biner per tipe; konflik dideteksi dengan `UPDATE ... WHERE pk = $n AND kolom = nilai_lama` lalu memeriksa `rows_affected == 1`.

## 8. Keamanan dan privasi: baseline MVP

- Klasifikasi data sesuai tabel pada Bagian II, bagian 8; host, username, nama database, bookmark, dan SQL dianggap sensitif.
- Allowlist field untuk log; tipe pembungkus `Secret<T>` yang `Debug`/`Display`-nya tertutup; test yang memasukkan nilai rahasia palsu lalu memeriksa log, panic report, dan error chain.
- Query internal selalu berparameter; identifier di-quote lewat satu fungsi tunggal yang diuji dengan nama berisi huruf besar, spasi, kutip, dan Unicode.
- Izin file store lokal dibatasi ke pengguna OS; dokumentasikan bahwa aplikasi tidak melindungi dari pengguna lokal dengan akses sah ke akun OS.
- Dependency: `cargo-deny`/`cargo-audit` di CI, `Cargo.lock` dan toolchain terkunci, revision GPUI dipin (tidak memakai branch bergerak).
- Threat model satu halaman di Tahap 0: aset (kredensial, data database, SQL), batas kepercayaan (aplikasi ↔ OS keychain ↔ database ↔ disk), dan ancaman utama (kebocoran log, MITM pada koneksi, file store terbaca proses lain).

## 9. Spike teknis dengan ambang go/no-go

Waktu dibatasi (usulan 2–3 minggu). Ambang di bawah adalah **titik awal**; kalibrasi setelah baseline pertama diukur pada perangkat target, release build.

| Uji | Ambang awal (usulan) |
| --- | --- |
| Scroll grid 100.000 baris × 30 kolom | Tanpa frame drop terlihat; waktu frame di bawah 16 ms pada perangkat target |
| Hasil 10.000 baris × 30 kolom | Puncak memori di bawah batas yang ditetapkan; tidak ada lonjakan setelah tab ditutup |
| Query panjang di background | UI tetap responsif (input tab dan scroll tidak tertahan) |
| Cancel `pg_sleep(60)` | Selesai dalam hitungan detik; sesi pulih atau dibuka ulang dengan pemberitahuan |
| Editor teks 5 MB / 100.000 baris | Mengetik dan scroll tetap lancar; undo/redo benar |
| Teks: Unicode, IME, DPI 100–200% | Render benar pada OS target |
| Tutup tab saat query berjalan | Task dan koneksi dilepas; tidak ada panic |

Pilih apa yang dipakai: bangun komponen sendiri, atau evaluasi pustaka komponen GPUI pihak ketiga (kandidat: `gpui-component`, mencakup tabel virtual dan input kode; **verifikasi lisensi, kecocokan versi GPUI, dan kematangannya**). Catat biaya membangun grid dan editor sebagai bagian dari keputusan.

**Rencana cadangan jika gate gagal** (putuskan sebelum spike dimulai agar tidak emosional saat gagal):

1. Kurangi cakupan: editor sederhana (tanpa highlighting), grid tanpa virtualisasi kolom.
2. Pertahankan `app-core`, `db-core`, `db-postgres`, `local-store`, dan `credential-store` apa adanya; hanya lapisan UI yang diganti. Itu alasan pemisahan crate bernilai.
3. Evaluasi UI alternatif (misalnya webview-based atau toolkit Rust lain) dengan memakai core yang sama.

## 10. Roadmap

Estimasi **kasar** untuk satu developer penuh waktu; kalikan 1,5–2× jika paruh waktu. Kalibrasi ulang setelah spike.

| Tahap | Isi | Selesai jika | Estimasi |
| --- | --- | --- | --- |
| M0 Fondasi | ADR 01–12, threat model satu halaman, kerangka repo (`desktop`, `app-core`, `db-core`, `db-postgres`), CI baseline, lisensi dan toolchain terkunci | ADR tertinjau; CI hijau pada commit kosong | 1 minggu |
| M1 Spike | Bagian 9 | Gate go/no-go tercatat | 2–3 minggu |
| M2 Walking skeleton | Profil hardcode → connect → satu query → grid, lewat semua layer, cancel dasar, test integrasi pertama | Skenario 3–5 bagian 2 lulus pada jalur tipis | 2–3 minggu |
| M3 MVP fitur lengkap | `local-store`, `credential-store`, TLS, form profil, explorer, table viewer, editor penuh, copy, pengaturan, logging aman | Semua skenario bagian 2 lulus | 5–7 minggu |
| M4 Hardening dan beta | Uji lintas OS, benchmark regresi, packaging, pemulihan crash, dokumentasi, perbaikan bug dari pemakaian sendiri | Dipakai harian oleh Anda selama minimal dua minggu tanpa kehilangan data | 3–4 minggu |
| v0.2 | Table editor | Tahap 3 pada Bagian II | 4–6 minggu |
| v0.3 | SSH tunnel, script multi-statement, export file | Skenario SSH dan export teruji | 3–5 minggu |
| v0.4+ | Akun dan sync opsional | Tahap 4 pada Bagian II | 8–12 minggu |
| v1.0+ | Evaluasi driver kedua | Kontrak `db-core` ditinjau ulang | — |

Urutan di atas mengikuti prinsip arsitektur pada Bagian II: tuntaskan risiko UI terlebih dulu; sync bukan pengganti penyelesaian risiko grid/editor.

## 11. Pengujian dan CI untuk MVP

Prioritas (dari yang paling berharga):

1. **Integration test PostgreSQL** dengan service container: koneksi dan TLS salah, tipe tingkat 1–3, NULL, hasil besar dan pemotongan, cancel, disconnect, privilege terbatas, identifier khusus, katalog schema besar.
2. **Test state machine eksekusi** memakai fake driver: urutan event acak, cancel pada setiap state, hasil terlambat, tutup tab di tengah stream.
3. **Test privasi**: nilai rahasia palsu tidak muncul di log, error, dan panic report.
4. **Test migrasi SQLite**: upgrade dari tiap versi, store dari versi lebih baru, file korup.
5. **Test unit** untuk validasi form, parser connection string, quoting identifier, formatter nilai, splitter statement.
6. **Smoke test UI** per OS, lalu benchmark regresi terjadwal (bukan tiap commit).

CI minimal: `fmt`, `clippy -D warnings`, `test`, job integrasi terpisah, `cargo-deny`, build ketiga OS. Pin revision GPUI; kenaikan versi GPUI memicu seluruh benchmark.

## 12. Register risiko

| # | Risiko | Dampak | Mitigasi |
| --- | --- | --- | --- |
| R1 | Grid atau editor GPUI tidak memadai | Tinggi | Spike dengan ambang; rencana cadangan; core terpisah dari UI |
| R2 | API GPUI berubah (pre-1.0) | Sedang | Pin revision, upgrade terjadwal, UI tipis di atas `app-core` |
| R3 | Cakupan tipe dan status transaksi pada `tokio-postgres` | Sedang | Decoder byte mentah, tingkat tipe, verifikasi di spike |
| R4 | Keychain Linux tidak tersedia | Sedang | Tanpa fallback plaintext; minta password per sesi; uji tanpa layanan |
| R5 | Cancel dan lifecycle async menimbulkan kebocoran atau deadlock | Tinggi | State machine eksplisit, `run_id`, test dengan fake driver |
| R6 | Scope creep (godaan table editor/sync lebih awal) | Tinggi | Daftar “sengaja tidak dikerjakan”; gate antar tahap |
| R7 | Pengguna mengira label `prod` atau read-only adalah keamanan | Sedang | Bahasa UI jujur; sarankan role read-only |
| R8 | Signing/notarization dan distribusi terlambat dipikirkan | Sedang | Masukkan ke M4; biaya akun developer macOS dan sertifikat Windows direncanakan |

## 13. Keputusan produk

1. **Platform prioritas:** Windows menjadi target utama dan diuji untuk setiap rilis. macOS dan Linux tetap menjadi target arsitektur; jadwal dan tingkat dukungan rilisnya ditentukan setelah pengujian pada platform tersebut.
2. **Pengguna awal:** kebutuhan pribadi. Rilis publik dapat dipertimbangkan setelah aplikasi matang, termasuk packaging, keamanan, dokumentasi, dan pengujian.
3. **Bahasa UI:** dukung banyak bahasa, dengan bahasa Indonesia dan Inggris sebagai dua bahasa awal. Teks UI dipusatkan sesuai ADR-12.
4. **Model distribusi dan lisensi:** open source dengan lisensi MIT. Berkas lisensi perlu ditambahkan saat fondasi repo dibuat.
5. **Versi PostgreSQL minimum dan matriks pengujian:** PostgreSQL 14, 15, dan 16. Kebijakan dukungan untuk versi yang telah mencapai akhir masa dukungan upstream perlu ditetapkan saat rilis.
6. **Spike:** gunakan usulan anggaran 2–3 minggu. Keputusan go/no-go dibuat oleh pemilik proyek berdasarkan hasil pengukuran dan kriteria bagian 9; durasi dan ambang masih perlu dikalibrasi terhadap perangkat target.
7. **Riwayat SQL:** mati secara default; riwayat sesi tetap di memori. Pemulihan draft mengikuti pengaturan riwayat.

## 14. Langkah berikutnya

1. Tambahkan berkas lisensi MIT dan siapkan matriks pengujian PostgreSQL 14, 15, dan 16.
2. Tulis ADR-01 sampai ADR-12 (satu halaman masing-masing; banyak yang sudah terisi dari dokumen ini).
3. Buat kerangka repo minimal dan CI.
4. Mulai spike M1 dengan checklist bagian 9; catat hasil ukur di `docs/adr/` atau `docs/benchmarks/`.

---

# Bagian II — Arsitektur dan Standar Pengembangan

**Status:** acuan arsitektur dan standar pengembangan  
**Platform:** Windows, macOS, Linux  
**Desktop:** Rust + GPUI  
**Database pertama:** PostgreSQL  
**Model produk:** local-first, akun dan sinkronisasi opsional

> Dokumen ini memuat keputusan awal dan standar yang perlu dipenuhi. Detail library yang belum divalidasi melalui prototype ditandai sebagai kandidat, bukan keputusan final. Istilah “production-grade” berarti perilaku, keamanan, operasional, dan pengujiannya dapat dibuktikan; struktur folder saja tidak menjaminnya.

## 1. Visi produk dan ruang lingkup

Membangun database manager desktop dengan pengalaman seperti TablePlus: mengelola koneksi, menavigasi schema, menjalankan SQL, melihat dan mengedit data. Arsitektur memungkinkan database lain pada masa depan; implementasi pertama hanya PostgreSQL.

Pengguna **tidak wajib membuat akun atau login**. Fitur inti tersedia tanpa koneksi ke server aplikasi. Login dan sinkronisasi ditawarkan kepada pengguna yang membutuhkan data konfigurasi yang sama di beberapa perangkat.

### Prinsip inti

1. **Local-first:** perubahan dilakukan dan tersimpan secara lokal terlebih dahulu.
2. **Akun opsional:** kegagalan autentikasi atau sinkronisasi tidak menghentikan fitur lokal.
3. **Koneksi langsung:** desktop menghubungi database pengguna secara langsung atau melalui SSH tunnel; backend sinkronisasi tidak meneruskan query.
4. **Pemisahan core dan GPUI:** driver, model, dan aturan aplikasi tidak bergantung pada framework UI.
5. **Efisien untuk data besar:** batasi pengambilan, transfer, rendering, dan cache; jangan memuat seluruh database.
6. **Privasi sejak awal:** tentukan klasifikasi, penyimpanan, retensi, dan redaksi data sebelum logging dan sinkronisasi dibangun.
7. **Portabilitas database bertahap:** jangan mengasumsikan seluruh database memiliki kemampuan yang sama.

Tanpa internet aplikasi tetap dapat digunakan, tetapi PostgreSQL yang diakses harus tetap dapat dijangkau melalui localhost atau jaringan yang tersedia. Tidak ada janji akses offline terhadap isi database remote yang tidak dapat dihubungi.

### Ruang lingkup tahap pertama

- Koneksi PostgreSQL, konfigurasi TLS, dan penyimpanan profil lokal.
- Database explorer: database, schema, tabel, view, dan kolom secara bertahap.
- SQL editor, eksekusi dan pembatalan query, result grid, status dan error.
- Pembatasan hasil, pagination dan virtualisasi.
- Credential opsional di secure storage OS.
- Logging lokal yang aman dan pengujian otomatis.
- Table editor setelah perilaku baca dan eksekusi query stabil.
- SSH tunnel, akun, dan sinkronisasi sebagai tahapan berikutnya sesuai prioritas.

Fitur seperti AI, kolaborasi tim, migration designer kompleks, dan dukungan banyak driver bukan syarat MVP.

## 2. Arsitektur sistem

```mermaid
flowchart TD
    UI["Desktop UI: GPUI"] --> APP["Application core"]
    APP --> DRIVER["PostgreSQL driver"]
    APP --> LOCAL["SQLite lokal"]
    APP --> SECRET["OS secure storage"]
    DRIVER --> DB["PostgreSQL pengguna"]
    LOCAL <--> SYNC["Sync engine opsional"]
    SYNC <--> API["Backend sinkronisasi"]
    API --> META["PostgreSQL metadata"]
    API --> IDP["Identity provider"]
```

PostgreSQL pengguna adalah target yang dikelola oleh desktop. PostgreSQL metadata adalah database backend untuk layanan akun dan sinkronisasi; keduanya berbeda.

### Arah dependency

```text
GPUI desktop ───────────────> app-core ─────────> db-core
                                                        ▲
                                                        │
composition root ─────────────────────────────> db-postgres

desktop ──────────────────────────────────────> local-store
optional sync-client ─────────────────────────> sync-protocol
sync-server ──────────────────────────────────> sync-protocol
```

- `db-core` tidak mengimpor GPUI, SQLite, atau backend sinkronisasi.
- `db-postgres` mengimplementasikan kontrak yang benar-benar diperlukan core, tanpa mengetahui tampilan.
- UI memanggil application service dan tidak membangun SQL atau memegang credential secara sembarangan.
- Composition root menghubungkan implementasi konkret; hindari service locator global tanpa alasan.
- `app-core`, `db-core`, dan `db-postgres` tidak bergantung pada login atau ketersediaan backend.
- Hindari abstraction spekulatif. Pertahankan perbedaan fitur dan perilaku PostgreSQL yang nyata, dan evaluasi ulang saat driver kedua dibuat.

### Alur query dan lifecycle

```text
Aksi pengguna → application service → driver PostgreSQL
             → hasil bertahap/terbatas → state view → virtualized grid
```

- Operasi jaringan dan disk tidak memblokir UI thread. Prototype harus membuktikan integrasi GPUI executor dan Tokio, penyaluran hasil, cancellation, dan shutdown.
- Berikan identitas operasi dan kepemilikan task yang jelas. Respons terlambat tidak boleh menimpa hasil query baru.
- Saat tab ditutup, koneksi putus, atau aplikasi berhenti, selesaikan atau batalkan task secara terkendali.
- Batasi jumlah koneksi aktif, hasil dan cache; ukur sebelum menetapkan nilai default. Jangan membuat connection pool per profil tanpa kebutuhan dan batas yang jelas.
- Untuk operasi yang mempertahankan session, pertimbangkan transaksi, variabel session, temp table, dan urutan query; perpindahan pool tidak boleh diam-diam mengubah semantik.

## 3. Tech stack

| Area | Pilihan awal | Status dan catatan |
| --- | --- | --- |
| Bahasa | Rust stable | Kunci toolchain di `rust-toolchain.toml`; perbarui terjadwal. |
| UI desktop | GPUI dan `gpui_platform` | GPUI pre-1.0; kunci versi/revision yang kompatibel dan upgrade bersama. |
| Async | Tokio dan executor GPUI | Hubungan runtime, cancellation, dan shutdown harus dibuktikan pada prototype. |
| PostgreSQL | `tokio-postgres` | Kandidat utama untuk query dinamis; uji tipe dan perilaku protokol. |
| TLS PostgreSQL | Adapter TLS kompatibel driver | Pilih setelah uji; konfigurasi aman dengan verifikasi sertifikat dan hostname. |
| Local metadata | SQLite | Migration versioned, transaksi, backup/restore dan uji upgrade. |
| Credential | OS secure storage/keychain | Validasi dukungan dan perilaku pada ketiga OS, khususnya Linux. |
| Logging | `tracing`, `tracing-subscriber` | Structured logs; rotasi dan retensi di desktop. |
| Error | `thiserror`, `anyhow` pada boundary jika sesuai | Error domain terstruktur; jangan bocorkan detail sensitif. |
| Serialization | `serde` | Definisikan versi dan kompatibilitas format sync. |
| HTTP | `reqwest` | Untuk sync API; bukan prasyarat client lokal. |
| ID dan waktu | `uuid`, `time` atau `chrono` | Gunakan UTC pada penyimpanan; pilih satu library waktu secara konsisten. |
| Sync API | Rust, Axum, SQLx, PostgreSQL | Tahap opsional setelah fungsi lokal stabil. |
| Login | OIDC dan identity provider matang | Rauthy kandidat sesuai infrastruktur pengguna; perlu validasi kebutuhan aktual. |
| Deployment | Docker Compose + reverse proxy | Cukup untuk awal; Redis/NATS/Kubernetes bukan prasyarat. |

**Risiko GPUI:** pre-1.0, API dapat berubah; komponen grid dan editor serta accessibility perlu diuji khusus. GPUI tidak otomatis lebih cepat atau lebih hemat dari alternatif. Ukur build release pada perangkat target.

**Risiko PostgreSQL:** database client menjalankan query dinamis dan bertemu banyak tipe. Simple query protocol mengembalikan nilai teks; jangan menyamakannya dengan dukungan penuh nilai bertipe, binary, streaming, atau query berparameter. Evaluasi protokol sesuai operasi dan batasi hasil secara eksplisit.

## 4. Struktur repository

Ini adalah struktur target; buat crate atau direktori ketika dibutuhkan, bukan semuanya sekaligus.

```text
database-manager/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── rustfmt.toml
├── clippy.toml
├── README.md
├── AGENTS.md
├── apps/
│   ├── desktop/
│   │   ├── Cargo.toml
│   │   ├── assets/
│   │   └── src/
│   │       ├── main.rs
│   │       ├── bootstrap.rs
│   │       ├── app.rs
│   │       ├── actions.rs
│   │       ├── theme.rs
│   │       ├── components/
│   │       │   └── data_grid/
│   │       └── features/
│   │           ├── connections/
│   │           ├── explorer/
│   │           ├── query_editor/
│   │           ├── table_viewer/
│   │           ├── account/
│   │           └── sync_status/
│   └── sync-server/
│       ├── Cargo.toml
│       ├── migrations/
│       └── src/
│           ├── main.rs
│           ├── bootstrap.rs
│           ├── config.rs
│           ├── http/
│           ├── auth/
│           ├── connections/
│           ├── devices/
│           └── sync/
├── crates/
│   ├── app-core/          # Use case dan state aplikasi independen UI
│   ├── db-core/           # Model, kemampuan dan kontrak database
│   ├── db-postgres/       # PostgreSQL, TLS, konversi dan metadata
│   ├── local-store/       # SQLite, migrations, repository, outbox
│   ├── credential-store/  # Adapter secure storage sistem operasi
│   ├── auth-client/       # Login dan pengelolaan token opsional
│   ├── sync-protocol/     # DTO dan kontrak versi protokol
│   └── sync-client/       # Sync, retry, konflik dan status
├── tests/
│   ├── fixtures/
│   └── scenarios/
├── scripts/
│   ├── dev/
│   └── ci/
├── docs/
│   └── adr/
└── .github/workflows/
    ├── ci.yml
    ├── integration.yml
    └── release.yml
```

Awal implementasi cukup `desktop`, `app-core`, `db-core`, dan `db-postgres`, kemudian `local-store` dan `credential-store` saat profil perlu disimpan. Server dan sinkronisasi dapat menyusul.

### Contoh struktur fitur

```text
features/connections/
├── mod.rs
├── connection_list.rs
├── connection_form.rs
├── state.rs
├── actions.rs
└── validation.rs
```

Jangan mewajibkan semua file pada fitur kecil. Render dan interaksi berada di UI; aturan aplikasi, akses storage dan database berada di lapisan yang sesuai.

## 5. Aturan kode, file, fungsi, dan error

### Penamaan dan modul

- File, modul, dan fungsi menggunakan `snake_case`; struct, enum, dan trait menggunakan `PascalCase`; constant menggunakan `SCREAMING_SNAKE_CASE`.
- Nama fungsi menyatakan tindakan dan objek, seperti `load_table_columns` dan `cancel_query`.
- Satu file memiliki tanggung jawab utama yang jelas. Hindari file serbaguna `utils.rs` yang terus membesar.
- `main.rs` berisi entry point dan bootstrap; bukan lokasi business logic.
- Private secara default; gunakan `pub(crate)` atau `pub` hanya bila diperlukan.
- Pecah file berdasarkan tanggung jawab dan keterbacaan, bukan semata jumlah baris.
- Dokumentasikan kontrak dan error penting pada API publik.

### Fungsi dan konkurensi

- Satu fungsi memiliki tujuan jelas; pisahkan pure logic dari I/O ketika membantu pemahaman dan test.
- Gunakan tipe bermakna seperti `ConnectionId` dan options struct untuk parameter yang membentuk satu konsep. Hindari banyak parameter boolean yang ambigu.
- Operasi I/O memiliki kebijakan timeout, cancellation, dan cleanup sesuai jenis operasinya.
- Jangan menahan lock saat menunggu I/O. Hindari salinan hasil query besar yang tidak diperlukan.
- Utamakan safe Rust. Setiap `unsafe` harus menjelaskan invariant, alasan, dan menerima review.
- Hindari `unwrap()` dan `expect()` pada jalur runtime yang dapat dipicu input atau kegagalan jaringan. Pengecualian pada test atau invariant bootstrap harus beralasan.
- Jangan mengabaikan hasil operasi tanpa alasan. Gunakan `clone()` bila memang diperlukan; optimasi berdasarkan profiling.

### Error handling

- Gunakan `Result` dan error bertipe untuk kegagalan yang diperkirakan: timeout, autentikasi, TLS, putus koneksi, query invalid, cancellation.
- Pisahkan pesan yang dapat ditindaklanjuti pengguna dari detail diagnostik internal. Jangan mencetak connection string, SQL, credential, atau hasil query secara tidak sengaja.
- Pertahankan penyebab internal dengan mekanisme yang aman dan klasifikasi yang konsisten; jangan ubah seluruh kegagalan menjadi `unknown error`.
- `thiserror` cocok untuk error crate/domain; `anyhow` dapat digunakan di batas aplikasi bila tidak menghilangkan penanganan bertipe yang diperlukan.

## 6. PostgreSQL dan pengelolaan data besar

### Koneksi dan explorer

- Buat koneksi saat diperlukan, bukan untuk setiap profil yang tersimpan.
- Muat schema dan objek bertahap; batasi metadata yang dipertahankan dalam cache dan sediakan refresh.
- Tampilkan informasi environment seperti development dan production sebagai bantuan; label bukan pengganti hak akses database.
- TLS: berikan mode eksplisit dan aman dengan verifikasi sertifikat serta hostname. Jika mengizinkan konfigurasi yang lebih lemah, jelaskan konsekuensinya kepada pengguna.
- SSH tunnel: verifikasi host key, beri informasi saat host key baru/berubah, batasi lifetime tunnel dan uji cleanup pada disconnect. Jangan menganggap keepalive atau enkripsi menggantikan verifikasi identitas server.

### Query internal vs query pengguna

**Query internal** adalah SQL yang dibuat aplikasi untuk metadata atau edit grid. Nilai menggunakan parameter binding. Identifier schema/tabel/kolom harus di-quote sesuai PostgreSQL; parameter nilai tidak dapat menggantikan quoting identifier. Uji nama yang mengandung huruf kapital, spasi, kutip, dan karakter khusus.

**Query SQL editor** sengaja ditulis pengguna. Jangan diam-diam mengubah semantiknya dengan menambahkan `LIMIT` atau membungkus query yang dapat mengubah perilaku. Batasi pengambilan dan memori melalui mekanisme eksekusi yang sesuai, tampilkan jika hasil terpotong, dan bedakan apakah perintah di server sudah selesai atau masih berlangsung. Batalkan dengan mekanisme driver/server yang tepat; tutup resource dan pulihkan status koneksi. Perubahan SQL yang diminta pengguna tetap tanggung jawab transaksi/session yang ditampilkan dengan jelas.

Pemeriksaan kata awal SQL bukan jaminan read-only. Jika fitur read-only ditawarkan, gunakan enforcement yang sesuai pada hak akses dan/atau transaksi database, lalu uji batasannya. Peringatan production adalah bantuan, bukan security boundary.

### Hasil dan grid

- Pisahkan metadata kolom, nilai, `NULL`, command status, jumlah baris terdampak, error, dan status truncated/incomplete.
- Pastikan fallback untuk tipe yang belum didukung tidak merusak atau menyembunyikan nilai secara diam-diam. Uji JSON, timestamp, decimal, array, binary dan custom types.
- Batasi row count **dan byte/memory**, termasuk nilai tunggal yang sangat besar. Jangan memuat seluruh tabel karena ukuran tabel sangat besar.
- Virtualisasi hanya mengurangi elemen UI yang dirender; ia tidak otomatis membatasi data yang sudah dimuat di memori.
- Ambil halaman data dengan urutan deterministik. `OFFSET` dapat mahal atau tidak stabil saat data berubah; pertimbangkan keyset pagination jika key dan kebutuhan mendukungnya.
- Tab memiliki batas cache dan membebaskan resource saat ditutup; tampilkan status hasil bila dibatasi.

### Table editor

- Gunakan primary key atau unique key yang memadai untuk mengidentifikasi baris. Jika tidak aman, nonaktifkan operasi edit dan jelaskan alasannya.
- Tampilkan perubahan sebelum commit dan gunakan transaksi jika beberapa perubahan harus atomik.
- Deteksi konflik perubahan oleh pihak lain; jangan menimpa data diam-diam.
- Uji insert/update/delete, rollback, hak akses terbatas, `NULL`, constraint, generated column, trigger, dan efek error parsial.

## 7. Validasi awal grid dan SQL editor

Prioritas sebelum membangun fitur besar adalah prototype GPUI yang diuji pada Windows sebagai platform utama; macOS dan Linux menyusul sesuai target rilis dan ketersediaan pengujian. Dokumentasikan versi dependency, perangkat, dan build release.

### Kriteria fungsi prototype

1. Buka dan tutup beberapa tab tanpa UI freeze.
2. Jalankan query PostgreSQL di background; tampilkan hasil dan error; batalkan query panjang.
3. Tampilkan grid dengan virtualisasi baris **dan kolom**; seleksi, keyboard navigation, resize, dan copy data.
4. Uji dataset panjang dan lebar, nilai panjang, NULL, serta dukungan Unicode.
5. Uji SQL editor: input multiline, selection, copy-paste, undo/redo, scroll, shortcut, highlighting bila tersedia, dan pemrosesan teks panjang.
6. Uji accessibility dasar, DPI scaling, input method dan text rendering pada sistem target.
7. Tutup tab ketika query masih berjalan dan pastikan task serta resource selesai dengan aman.

### Pengukuran dan keputusan

Ukur startup, waktu hasil pertama, peak RAM, penggunaan CPU, respons scroll dan waktu pembatalan. Catat skenario: ukuran data dalam byte dan baris/kolom, jumlah tab, jaringan, OS dan perangkat. Ukur baseline beberapa kali, lalu tetapkan ambang realistis. Perbaiki bottleneck yang terukur.

**Gate keputusan:** grid dan editor memenuhi skenario dasar, task tidak memblokir UI, memori terkontrol dan perilaku lintas platform bisa diterima. Jika tidak, lakukan spike komponen atau kurangi cakupan MVP; jangan membangun sinkronisasi terlebih dahulu sebagai pengganti penyelesaian risiko utama UI.

## 8. Model local-first dan akun opsional

Pengguna dapat membuat koneksi, membuka database, menjalankan query, dan mengatur aplikasi tanpa login. Metadata dan preferensi disimpan lokal terlebih dahulu. Jika sinkronisasi tersedia, sync engine membaca perubahan dari local store; gangguan server tidak mencegah penggunaan lokal.

### Klasifikasi dan penyimpanan data

| Data | Lokal | Default sinkronisasi |
| --- | --- | --- |
| Profil koneksi: nama, host, port, database, username | SQLite | Opsional; pilih cakupan akun dan persetujuan pengguna |
| Password database | OS keychain jika pengguna memilih menyimpan | Tidak |
| SSH private key dan passphrase | Perangkat/secure storage sesuai implementasi | Tidak |
| Access/refresh token | Secure storage OS | Tidak sebagai data profil biasa |
| Pengaturan aplikasi | SQLite | Dipilih per jenis pengaturan |
| Bookmark SQL | SQLite | Opsional; dapat mengandung data sensitif |
| Riwayat SQL | SQLite hanya sesuai pengaturan pengguna | Tidak secara default |
| Hasil query/isi tabel | Memori; penyimpanan sementara hanya jika dirancang eksplisit | Tidak |
| Log diagnostik | File lokal dengan retensi | Tidak dikirim otomatis; opt-in |

Host, username, nama database, bookmark, dan query tetap dapat menjadi informasi sensitif meskipun bukan password. Atur retensi, penghapusan, izin file dan backup sesuai klasifikasinya. Beri opsi mematikan riwayat dan menghapusnya. Dokumen ini tidak menjanjikan perlindungan dari pengguna lokal yang memiliki akses sah ke sesi/akun OS.

### Login, logout dan cakupan akun

- Login melalui browser sistem dengan OIDC untuk native app; validasi token dilakukan oleh komponen yang sesuai. Tawarkan login hanya untuk fitur akun.
- Setelah login, pengguna memilih tetap lokal, memilih profil tertentu, atau meninjau dan menggabungkan profil. Jangan unggah semua data tanpa pilihan yang jelas.
- Gunakan ID stabil; nama profil yang sama tidak membuktikan duplikat.
- Bedakan data lokal saja, data terkait akun A, dan data terkait akun B. Jangan kirim data akun sebelumnya ke akun baru.
- Logout menghentikan sync dan menawarkan pilihan untuk mempertahankan atau menghapus data lokal terkait akun; jelaskan perlakuan credential dan perubahan yang belum disinkronkan.
- Tandai `localhost`: pada setiap perangkat alamat tersebut mengacu pada perangkat itu sendiri; sediakan penyesuaian lokal bila perlu.

### Sync engine

- Simpan perubahan lokal dan catatan outbox untuk item yang dipilih untuk sync dalam satu transaksi SQLite.
- Perubahan memiliki ID operasi, identitas item, cakupan akun, revisi/versi dan status. Tetapkan batas penyimpanan serta kebijakan retry/backoff.
- Gunakan idempotensi di server untuk retry; jangan percaya jam perangkat untuk memilih pemenang konflik.
- Deteksi konflik dengan revisi server atau concurrency control yang setara. Jika tidak dapat digabung dengan aman, minta keputusan pengguna.
- Gunakan tombstone untuk penghapusan; definisikan retensi dan penanganan perangkat yang offline lebih lama dari retensi agar data tidak muncul kembali.
- Status: lokal saja, menunggu, tersinkron, konflik, gagal; perubahan lokal tetap tersedia saat offline.
- Versioning protokol dan migration diuji untuk klien lama, respons tidak lengkap, reconnect, pengiriman ulang dan kegagalan parsial.
- Siklus penyimpanan credential lintas perangkat adalah desain terpisah; tidak termasuk MVP dan tidak boleh diasumsikan aman tanpa rancangan serta review independen.

## 9. Logging dan penanganan data sensitif

Sebelum implementasi logging atau sync, buat inventaris data dan aliran data: sumber, tujuan, izin, retensi, cara hapus, siapa yang dapat mengakses, dan perilaku saat gagal. Terapkan minimisasi data sejak kode sumber; redaksi pada collector adalah lapisan tambahan, bukan satu-satunya perlindungan.

### Level

| Level | Penggunaan |
| --- | --- |
| ERROR | Operasi gagal dan membutuhkan perhatian atau tidak dapat diselesaikan |
| WARN | Kondisi tidak ideal yang masih dapat ditangani |
| INFO | Event penting seperti koneksi dan sinkronisasi selesai |
| DEBUG | Diagnostik terbatas, hanya ketika diaktifkan |
| TRACE | Detail rinci, hanya untuk troubleshooting terkendali |

Contoh event aman yang perlu ditinjau sebelum diterapkan:

```json
{
  "level": "INFO",
  "event": "database.query.completed",
  "connection_id": "contoh-id-internal",
  "query_id": "contoh-id-operasi",
  "duration_ms": 128,
  "rows_returned": 200,
  "truncated": true,
  "outcome": "success"
}
```

Jangan log secara default: password, connection string lengkap, token, cookie, private key, passphrase, isi SQL, nilai parameter, baris hasil, dan informasi pribadi yang tidak dibutuhkan. Host, username, ID dan metadata juga bisa sensitif: gunakan allowlist field, minimisasi dan pembatasan akses. Pastikan `Debug`, error chain, panic report, span instrumentation, crash report, dan export diagnostik tidak membocorkan data. Gunakan redaksi dan test yang memeriksa nilai rahasia tidak muncul.

Desktop: log lokal di direktori OS yang sesuai, rotasi ukuran dan retensi terbatas, ekspor dengan preview, penghapusan oleh pengguna, dan pengiriman diagnostik opt-in. Backend: JSON structured log, request ID, status, durasi, error class, pembatasan akses dan retensi. Jangan aktifkan telemetri atau log query pengguna diam-diam.

## 10. Pengujian

### Unit test

Validasi konfigurasi; konversi nilai; state dan seleksi grid; editability; aturan konflik; sanitasi error; redaksi rahasia; retry dan perhitungan status. Uji perilaku, bukan detail implementasi yang mudah berubah. Contoh nama: `connection_form_rejects_empty_host`.

### Integration test PostgreSQL

Gunakan instance PostgreSQL sungguhan yang terisolasi, misalnya service container CI, dan data sintetis. Uji koneksi sukses/gagal, TLS dan sertifikat salah, metadata, query dinamis, identifier khusus, tipe umum dan tipe belum didukung, NULL, binary, tabel tanpa key, privilege terbatas, timeout, cancellation, disconnect, transaksi commit/rollback, hasil besar, dan pembatasan hasil. Jangan gunakan database production sebagai target test yang memodifikasi data.

### UI dan platform

Uji alur koneksi, tab, query, pembatalan, edit, konfirmasi, focus, shortcut, copy-paste, error dan penutupan saat operasi aktif. Gunakan contoh dan fasilitas testing GPUI sesuai versi yang dipilih, ditambah smoke test pada platform nyata. Periksa accessibility, skala DPI, input method, screen reader dan navigasi keyboard secara bertahap.

### Local-first dan sync

- Startup pertama tanpa internet/login; koneksi lokal tetap dapat digunakan dan tersimpan setelah restart.
- Backend mati atau token kedaluwarsa tidak memblokir fitur lokal.
- Login setelah data lokal tersedia; pilihan impor dan duplikat berfungsi.
- Logout dengan simpan/hapus data; perpindahan akun tidak membocorkan data.
- Dua perangkat offline mengubah item yang sama; konflik tidak hilang diam-diam.
- Penghapusan, tombstone, perangkat lama, retry, request duplikat, partial failure dan crash saat transaksi.
- Isolasi user A/B di API; perubahan schema serta kompatibilitas versi dan uji upgrade.

### Performance dan reliability

Ukuran skenario ditentukan secara eksplisit: banyak objek schema, hasil besar, banyak tab, data lebar, scroll dan cancellation. Catat waktu hasil pertama, puncak RAM, UI responsiveness, waktu cleanup dan beban database. Jalankan pada release build perangkat target. Gunakan coverage untuk menemukan area yang belum teruji, bukan sebagai jaminan mutu; prioritaskan keamanan dan operasi yang mengubah data.

## 11. CI, release, dan operasional

Baseline CI, disesuaikan feature flags dan dependensi platform:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

- Integration tests PostgreSQL pada job terpisah dengan service yang terisolasi.
- Build dan smoke test Windows, macOS, Linux; uji fitur platform dan dependency sistem secara aktual.
- Dependency advisory dan license check, secret scanning, serta lockfile dan toolchain terkunci.
- Review migration dan API, upgrade dari versi lokal sebelumnya, serta rollback/restore yang realistis.
- Release build, signing/notarization sesuai OS dan distribusi, serta rencana update aman sebelum rilis publik.
- Backend: konfigurasi melalui environment/secret manager, health check yang tidak membocorkan rahasia, backup metadata dan uji restore. Terapkan least privilege dan batas request.
- Versi GPUI dan `gpui_platform` dinaikkan bersamaan; setiap upgrade menjalani test UI, platform, dan benchmark regresi. Jangan mengandalkan branch bergerak untuk release yang dapat direproduksi.

## 12. Tahapan dan kriteria selesai

### Tahap 0 — keputusan keamanan dan rancangan

Klasifikasikan data; tentukan default riwayat, credential, log dan sync; tulis threat model awal, batas kepercayaan, dan alur penghapusan. Putuskan kebijakan TLS, SSH host key, dan penanganan data sensitif sebelum membuat logging/sync.

**Selesai jika:** default privasi dan alur data dapat ditinjau serta diuji.

### Tahap 1 — spike teknis GPUI

Pisahkan core dan UI, sambungkan PostgreSQL, uji grid/editor, lifecycle async, cancellation, sistem target dan baseline performa.

**Selesai jika:** kriteria dan pengukuran pada bagian 7 terpenuhi atau risiko yang tersisa tercatat beserta keputusan.

### Tahap 2 — PostgreSQL client lokal

Profil lokal, secure storage, TLS, explorer bertahap, SQL editor, result grid, error dan logging yang aman. Tidak perlu akun.

**Selesai jika:** pengguna dapat memakai aplikasi tanpa backend dan integration test inti lulus.

### Tahap 3 — table editor dan keandalan

Operasi tulis dengan identitas baris, transaksi, konfirmasi, konflik, query cancellation, keterbatasan resource, dan test kerusakan jaringan.

**Selesai jika:** perilaku perubahan dan error dapat diprediksi serta diuji pada database terisolasi.

### Tahap 4 — SSH, akun dan sync opsional

SSH tunnel sesuai kebutuhan; OIDC, backend metadata, outbox, kontrol konflik, pilihan data, offline, pemisahan akun, logout dan retry.

**Selesai jika:** server gagal tidak menghalangi operasi lokal dan skenario sinkronisasi penting lulus.

### Tahap 5 — rilis dan driver berikutnya

Uji lintas platform, aksesibilitas, packaging, distribusi, operasional, update dan backup. Tambah MySQL atau SQLite setelah perilaku PostgreSQL stabil; evaluasi kontrak `db-core` berdasarkan kebutuhan nyata.

## 13. Keputusan terbuka yang harus divalidasi

1. Komponen grid/editor GPUI yang dipakai dan biaya membangunnya.
2. Integrasi runtime GPUI dan Tokio serta perilaku shutdown/cancellation.
3. TLS adapter, protokol query dan dukungan tipe PostgreSQL yang diperlukan.
4. Dukungan keychain di desktop Linux dan perilaku ketika layanan keychain tidak tersedia.
5. Mekanisme SSH lintas platform dan verifikasi host key.
6. Default retensi riwayat/log, batas byte hasil dan kinerja berdasarkan benchmark.
7. Cakupan sync per item, strategi konflik dan UX login/logout.
8. Matriks versi PostgreSQL dan OS yang akan didukung pada rilis pertama.

## 14. Referensi primer

- GPUI, status pre-1.0, platform, contoh dan dokumentasi: https://github.com/zed-industries/gpui
- Contoh pengujian dan komponen GPUI: https://github.com/zed-industries/zed/tree/main/crates/gpui/examples
- `tokio-postgres` dan API klien: https://docs.rs/tokio-postgres/latest/tokio_postgres/ dan https://docs.rs/tokio-postgres/latest/tokio_postgres/struct.Client.html
- Cargo workspace: https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html
- Clippy: https://doc.rust-lang.org/clippy/usage.html
- Penanganan data sensitif pada telemetry: https://opentelemetry.io/docs/security/handling-sensitive-data/
