# Inertia Rust App

Starter aplikasi full-stack ala Laravel berbasis **Rust (Axum)** + **inertia-laravel-rust** + **React 19 + TypeScript + Tailwind CSS v4 + Vite**.

---

## Fitur yang Tersedia

### 1. Routing & Controller (ala Laravel)
- Routing terpusat di `src/routes/web.rs` dengan state terpadu (`AppState`).
- Controller di `src/controllers/` untuk merender komponen React melalui protokol Inertia.js tanpa perlu membangun REST/GraphQL API terpisah.
- Integrasi Vite otomatis (`src/app.rs`):
  - **Development:** HMR via Vite dev server (`VITE_DEV=1` atau saat `public/build/.vite/manifest.json` belum ada).
  - **Production:** membaca `public/build/.vite/manifest.json` dan menyajikan aset dari `/build`.

### 2. Keamanan (Security Headers & CSRF)
- **Security Headers Middleware** (`src/middleware/security_headers.rs`) aktif untuk semua route maupun static asset:
  - `Strict-Transport-Security`
  - `Content-Security-Policy` (ketat di production; otomatis menyesuaikan `VITE_DEV_URL` dan WebSocket HMR saat mode dev)
  - `X-Content-Type-Options: nosniff`
  - `X-Frame-Options: DENY` (+ `frame-ancestors 'none'` di CSP)
  - `Referrer-Policy: strict-origin-when-cross-origin`
  - `Permissions-Policy`
  - `Cross-Origin-Opener-Policy: same-origin`
- **Proteksi CSRF** (`src/middleware/csrf.rs`):
  - Token CSRF dibuat per-session dan dibagikan otomatis ke frontend melalui `handle_inertia_requests` (`props.csrf_token`).
  - Frontend (`resources/js/app.tsx`) otomatis menyertakan header `X-CSRF-TOKEN` pada setiap request Inertia.
  - Request `POST`, `PUT`, `PATCH`, dan `DELETE` tanpa token valid akan ditolak dengan status `403 Forbidden` (perbandingan *constant-time*).

### 3. Konfigurasi Terpusat (`.env` ala Laravel)
- Dikelola oleh `AppConfig::from_env()` di `src/config/mod.rs` menggunakan `dotenvy`.
- Variabel koneksi database dan Redis dipisah per field (`DB_CONNECTION`, `DB_HOST`, `DB_PORT`, `DB_DATABASE`, `DB_USERNAME`, `DB_PASSWORD`, `REDIS_HOST`, `REDIS_PORT`, `REDIS_PASSWORD`, `REDIS_DB`) seperti `.env` Laravel.
- Template tersedia di `.env.example`.

### 4. Database SQLite & Migrasi (`sqlx`)
- Pool koneksi SQLite dikelola di `src/database/mod.rs` (`init_pool`).
- Otomatis membuat direktori database jika belum ada dan menjalankan migrasi dari folder `migrations/` saat startup (`sqlx::migrate!("./migrations")`).

### 5. Cache Redis (Opsional)
- Wrapper `Cache` di `src/cache/mod.rs` (`get`, `set_ex`, `del`, `ping`) berbasis `redis::aio::ConnectionManager`.
- Secara default `CACHE_STORE=none` sehingga aplikasi dapat berjalan langsung tanpa server Redis.
- Jika `CACHE_STORE=redis` dan Redis tersedia, koneksi aktif otomatis; jika tidak tersedia, aplikasi melakukan *graceful fallback* tanpa crash.

### 6. Validasi Request & Error Handling Terstandar
- **Request Validation** (`src/validation.rs`): Extractor `ValidatedJson<T>` berbasis `validator` mengembalikan `422 Unprocessable Entity` dengan format error per field.
- **Error Handling** (`src/error.rs`): Enum `AppError` (`NotFound`, `CsrfMismatch`, `BadRequest`, `Validation`, `Database`, `Internal`) menjaga agar detail error internal/SQL tidak bocor ke client.
- **Halaman 404 Inertia** (`not_found_handler` + `resources/js/Pages/Error.tsx`) untuk route yang tidak ditemukan.

### 7. Health Check & Branding
- Endpoint `GET /health` mengembalikan status aplikasi, koneksi SQLite (`database`), dan status Redis (`redis`: `ok` / `degraded` / `disabled`).
- Favicon SVG perpaduan logo Rust & Laravel di `public/favicon.svg` (disajikan di `/favicon.svg`).

---

## Struktur Direktori

```text
├── migrations/                  # File migrasi SQLite (sqlx)
├── public/
│   ├── favicon.svg              # Favicon Rust + Laravel
│   └── build/                   # Hasil build Vite (production)
├── resources/
│   ├── css/app.css              # Entry CSS (Tailwind CSS v4)
│   └── js/
│       ├── app.tsx              # Entry React + Inertia + auto CSRF header
│       ├── Layouts/AppLayout.tsx
│       └── Pages/               # Halaman React (Home, About, Error)
├── src/
│   ├── cache/mod.rs             # Cache Redis opsional
│   ├── config/mod.rs            # AppConfig (.env ala Laravel)
│   ├── controllers/             # Controller Inertia
│   ├── database/mod.rs          # SQLite pool & auto-migrate
│   ├── middleware/
│   │   ├── csrf.rs              # Validasi token CSRF
│   │   ├── handle_inertia_requests.rs
│   │   └── security_headers.rs  # Security headers middleware
│   ├── routes/web.rs            # Definisi route & /health
│   ├── app.rs                   # Konfigurasi Inertia & Vite tags
│   ├── error.rs                 # AppError & 404 handler
│   ├── state.rs                 # AppState (config, db, cache)
│   ├── validation.rs            # ValidatedJson<T>
│   └── main.rs                  # Entrypoint server Axum
├── .env.example
├── Cargo.toml
└── package.json
```

---

## Cara Menjalankan

### 1. Setup Environment
```bash
cp .env.example .env
npm install
```

### 2. Mode Development (Rust + Vite HMR bersamaan)
```bash
npm run dev:all
```
Buka `http://127.0.0.1:3000`.

### 3. Mode Production
```bash
npm run build
cargo run --release
```

### 4. Menjalankan Unit Test
```bash
cargo test
```
