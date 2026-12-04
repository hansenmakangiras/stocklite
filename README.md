# StockLite

**StockLite** adalah aplikasi web *Simple Inventory Management System* yang dibangun sebagai proyek pembelajaran bertahap menggunakan **Laravel for Rust (`laravel-rust v0.2.0`)**, **Inertia.js**, **Vue 3**, **TypeScript**, **Tailwind CSS**, dan **MySQL**.

## Tujuan Pembelajaran

- Memahami arsitektur dan *request lifecycle* Laravel for Rust (berbasis Tokio & Axum).
- Mengintegrasikan backend Rust dengan frontend Vue 3 Composition API melalui Inertia.js.
- Mengelola schema database MySQL, migrations, ORM, dan relationships.
- Menerapkan typed validation, error handling, database transaction, dan concurrency control pada pergerakan stok.
- Menulis automated feature & domain tests dengan `#[laravel::test]`.

## Prasyarat

- Rust & Cargo (`>= 1.99`)
- Laravel CLI (`laravel`)
- Node.js (`>= 22.18`) & npm
- MySQL (`8.4+`)

## Menjalankan Aplikasi (Lokal)

1. Salin `.env.example` ke `.env` dan sesuaikan kredensial MySQL (`DB_CONNECTION=mysql`, `DATABASE_URL=...`).
2. Jalankan migrasi dan seeder database (opsional, untuk data awal & akun demo):
   ```powershell
   laravel migrate
   laravel db:seed
   ```
   > Akun demo default: `test@example.com` / `password`
3. Jalankan backend + queue + Vite dev server:
   ```powershell
   laravel dev
   ```
4. Jalankan automated tests & linter:
   ```powershell
   cargo test -j 2
   cargo clippy --all-targets
   cargo fmt --check
   npm run types:check
   npm run check
   ```

## Dokumentasi Terkait

- [PROJECT_OVERVIEW.md](./PROJECT_OVERVIEW.md) — Ruang lingkup fitur, arsitektur, dan rencana fase belajar.
- [DATABASE_DESIGN.md](./DATABASE_DESIGN.md) — Rancangan tabel, relasi, dan aturan integritas data.
- [DEVELOPMENT_LOG.md](./DEVELOPMENT_LOG.md) — Catatan progres, command, hasil tes, dan konsep yang dipelajari per fase.
