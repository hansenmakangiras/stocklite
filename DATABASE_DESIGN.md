# Database Design — StockLite

Database menggunakan **MySQL** melalui fitur `database-mysql` di `laravel-rust v0.2.0`.

## Tabel Bawaan Framework (Sudah Termigrasi di Phase 0)

- `users` — Pengguna autentikasi (`id`, `name`, `email`, `email_verified_at`, `password`, `remember_token`, `created_at`, `updated_at`)
- `sessions` — Penyimpanan session HTTP (`id`, `user_id`, `ip_address`, `user_agent`, `payload`, `last_activity`)
- `cache`, `cache_locks` — Tabel driver cache database
- `jobs`, `job_batches`, `job_batch_jobs`, `failed_jobs` — Tabel driver queue database
- `migrations` — Pencatatan versi migrasi yang sudah dijalankan

## Tabel Domain StockLite

### `categories` *(Sudah Termigrasi di Phase 3)*
| Kolom | Tipe / Aturan | Keterangan |
| --- | --- | --- |
| `id` | `BIGINT UNSIGNED` PK | Auto-increment (`u64`) |
| `name` | `VARCHAR(255)` NOT NULL UNIQUE | Nama kategori wajib & unik |
| `description` | `TEXT` NULL | Deskripsi opsional |
| `created_at`, `updated_at` | `DATETIME(6)` NULL | Timestamps otomatis `#[model]` |

### `products` *(Sudah Termigrasi di Phase 3)*
| Kolom | Tipe / Aturan | Keterangan |
| --- | --- | --- |
| `id` | `BIGINT UNSIGNED` PK | Auto-increment (`u64`) |
| `category_id` | `BIGINT UNSIGNED` FK -> `categories.id` | `ON DELETE RESTRICT` |
| `sku` | `VARCHAR(100)` NOT NULL UNIQUE | Kode SKU unik (dinormalisasi uppercase) |
| `name` | `VARCHAR(255)` NOT NULL | Nama produk (diindeks) |
| `unit` | `VARCHAR(50)` NOT NULL | Satuan (pcs, box, kg, pack, dll.) |
| `current_stock` | `INT` NOT NULL DEFAULT `0` | Stok saat ini (`CHECK >= 0`, tidak dapat diubah via CRUD produk) |
| `minimum_stock` | `INT` NOT NULL DEFAULT `0` | Ambang batas stok menipis (`CHECK >= 0`) |
| `description` | `TEXT` NULL | Deskripsi opsional |
| `status` | `ENUM('active', 'inactive')` NOT NULL DEFAULT `'active'` | Status aktif/nonaktif |
| `created_at`, `updated_at` | `DATETIME(6)` NULL | Timestamps otomatis `#[model]` |

Index tambahan pada `products`: `products_name_index (name)`, `products_status_index (status)`, dan `products_category_id_status_index (category_id, status)`.

### `stock_movements` *(Sudah Termigrasi di Phase 4)*
| Kolom | Tipe / Aturan | Keterangan |
| --- | --- | --- |
| `id` | `BIGINT UNSIGNED` PK | Auto-increment (`u64`) |
| `product_id` | `BIGINT UNSIGNED` FK -> `products.id` | `ON DELETE RESTRICT` |
| `created_by` | `BIGINT UNSIGNED` FK -> `users.id` | `ON DELETE RESTRICT` (pengguna pencatat transaksi) |
| `type` | `ENUM('in', 'out')` NOT NULL | Jenis pergerakan stok (di Rust dipetakan via `#[column("type")] pub kind: StockMovementType`) |
| `quantity` | `INT` NOT NULL | Jumlah barang (`CHECK (quantity > 0)`) |
| `stock_before` | `INT` NOT NULL | Stok sebelum transaksi (`CHECK (stock_before >= 0)`) |
| `stock_after` | `INT` NOT NULL | Stok sesudah transaksi (`CHECK (stock_after >= 0)`) |
| `reference_number` | `VARCHAR(100)` NULL | Nomor referensi opsional (PO / DO / Invoice) |
| `notes` | `TEXT` NULL | Catatan transaksi opsional |
| `created_at` | `DATETIME(6)` NOT NULL DEFAULT `CURRENT_TIMESTAMP(6)` | Tanggal/waktu pencatatan (mendukung *backdated transaction date*) |

Index tambahan pada `stock_movements`: `stock_movements_product_id_created_at_index (product_id, created_at)`, `stock_movements_type_created_at_index (type, created_at)`, dan `stock_movements_created_by_index (created_by)`.

## Relasi

- `Category` has many `Product` (`Product` belongs to `Category`)
- `Product` has many `StockMovement` (`StockMovement` belongs to `Product`)
- `User` has many `StockMovement` (`StockMovement` belongs to `User` via `created_by`)

> **Catatan MySQL Migrations:** Pada MySQL/MariaDB, pernyataan DDL (`CREATE TABLE`, `ALTER TABLE`) melakukan *implicit commit*. Oleh karena itu, setiap pembuatan tabel baru akan diletakkan pada file migrasi terpisah.
