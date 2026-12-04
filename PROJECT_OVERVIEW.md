# Project Overview — StockLite

## Deskripsi

**StockLite** adalah aplikasi *Simple Inventory Management System* untuk mengelola master data kategori dan produk, mencatat transaksi barang masuk (*Stock In*) dan barang keluar (*Stock Out*) secara atomik, memantau histori pergerakan stok yang *immutable*, serta menyajikan ringkasan dan laporan stok berbasis data MySQL nyata.

## Arsitektur & Stack Teknologi

| Lapisan | Teknologi | Catatan |
| --- | --- | --- |
| **Backend Framework** | Laravel for Rust (`laravel-rust 0.2.0`) | Dibangun di atas Tokio + Axum; tanpa memisahkan REST API khusus untuk halaman |
| **Frontend** | Vue 3 (Composition API) + TypeScript + Tailwind CSS | Terhubung lewat Inertia v3 (`@inertiajs/vue3`) dengan Single File Components (`.vue`) |
| **Asset Bundler** | Vite Plus (`vite-plus`) & `laravel-vite-plugin` | Dikonfigurasi di `vite.config.ts` |
| **Database** | MySQL 8.4 | Menggunakan fitur `database-mysql` pada `laravel-rust` (SQLx-backed) |
| **Testing** | `#[laravel::test]`, `cargo test`, `cargo clippy`, `cargo fmt` | Isolasi database per test menggunakan `.refresh_database()` |

## Ruang Lingkup Fitur

1. **Authentication** — Login, logout, session guard bawaan Laravel Rust, proteksi route, dan shared user props.
2. **Dashboard** — Statistik total produk, total kategori, total unit stok, produk stok menipis, serta transaksi masuk/keluar terbaru.
3. **Categories (CRUD)** — Nama unik, validasi wajib, dan larangan hapus jika masih dipakai produk.
4. **Products (CRUD)** — SKU unik, kategori valid, stok awal ditetapkan lewat mekanisme transaksi stok, proteksi hapus jika sudah memiliki histori, dan proteksi transaksi untuk produk nonaktif.
5. **Stock In & Stock Out** — Validasi quantity > 0, validasi produk aktif, cek stok cukup pada Stock Out (anti negatif), atomik dalam database transaction dengan row locking, menyimpan `stock_before`, `stock_after`, dan `created_by`.
6. **Stock History** — Tampilan histori *immutable* dengan search, filter produk, filter tipe, filter tanggal, dan pagination.
7. **Reports** — Ringkasan stok, stok menipis, histori masuk/keluar, filter tanggal/kategori, dan export CSV.

## Roadmap Fase Pengerjaan

- **PHASE 0:** Environment & Project Setup *(Selesai)*
- **PHASE 1:** Vue + Inertia Integration *(Selesai)*
- **PHASE 2:** Authentication *(Selesai)*
- **PHASE 3:** Database & Master Data *(Selesai)*
- **PHASE 4:** Stock In *(Selesai)*
- **PHASE 5:** Stock Out *(Selesai)*
- **PHASE 6:** Dashboard & Reporting *(Selesai)*
- **PHASE 7:** Testing & Finalization *(Selesai)*
