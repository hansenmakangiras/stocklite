# Development Log — StockLite

## PHASE 0 — Environment & Project Setup (Selesai)

### Tujuan
Memastikan toolchain Rust, Node.js, Laravel CLI, dan MySQL siap digunakan, memeriksa struktur starter `laravel-rust v0.2.0`, mengonfigurasi koneksi MySQL, menjalankan migrasi awal, dan memverifikasi bahwa aplikasi bawaan serta automated tests berjalan dengan baik.

### File yang Dibuat atau Dimodifikasi
- `Cargo.toml` — Mengubah feature `laravel-rust` dari `database-postgres` menjadi `database-mysql`.
- `src/config/database.rs` — Mengubah fallback default connection dari `postgres` ke `mysql://root@127.0.0.1/stocklite`.
- `.env` — Mengatur `APP_NAME=StockLite`, `DB_CONNECTION=mysql`, dan `DATABASE_URL=mysql://root:BlackID85@127.0.0.1/stocklite`.
- `.env.example` — Menyesuaikan template default ke `APP_NAME=StockLite` dan `DB_CONNECTION=mysql`.
- `README.md`, `PROJECT_OVERVIEW.md`, `DATABASE_DESIGN.md`, `DEVELOPMENT_LOG.md` — Dokumentasi awal proyek.

### Konsep yang Dipelajari
1. **Cargo Features untuk Driver Database:** Pada `laravel-rust`, driver database diaktifkan pada waktu kompilasi melalui feature flags (`database-mysql`, `database-postgres`, `database-sqlite`), bukan hanya lewat runtime config.
2. **Library Crate `app` (`[lib] name = "app"`):** Meskipun nama package di `Cargo.toml` adalah `stocklite`, nama library crate tetap `app` agar integration tests di `tests/` dan binary `src/main.rs` dapat mengimpor konfigurasi melalui `app::*`.
3. **Konfigurasi Bertahap (`Application::configure()`):** `src/app.rs` menyusun builder (migrations, schema, auth guard, routes, middleware) dan `src/main.rs` menjalankannya. `src/testing.rs` memakai builder yang sama dengan tambahan `.for_testing(...)` dan `.refresh_database()`.
4. **Testing Paralel di MySQL (`refresh_database`):** Setiap test mendapatkan salinan database bernomor yang terisolasi dan setiap perubahan dibungkus transaksi yang di-rollback setelah test selesai.

### Command yang Dijalankan
- `rustc --version`, `cargo --version`, `laravel --version`, `node --version`, `npm --version`, `git --version`
- `mysql.exe -u root -p... -e "CREATE DATABASE IF NOT EXISTS stocklite ..."`
- `rtk cargo check` & `rtk cargo clippy --all-targets`
- `rtk cargo fmt`
- `laravel migrate --no-interaction`
- `laravel route:list`
- `rtk npm run types:check`, `rtk npm run check`, `rtk npm run build`
- `rtk cargo test`
- Verifikasi server HTTP lokal pada `http://127.0.0.1:8000` (`/up`, `/api/version`, `/`).

### Hasil Testing & Verifikasi
- `cargo check`: Berhasil (`75 crates compiled`).
- `cargo clippy --all-targets`: `No issues found`.
- `cargo fmt --check`: Rapi setelah dijalankan `cargo fmt`.
- `laravel migrate`: 3 migrations bawaan (`users`+`sessions`, `cache`, `jobs`) berhasil diterapkan ke MySQL `stocklite`.
- `cargo test`: `2 passed (5 suites, 0.53s)` (`the_welcome_page_renders`, `the_api_reports_laravels_version`).
- `npm run types:check` & `npm run check`: Lulus tanpa warning/error.
- `npm run build`: Berhasil membangun aset ke `public/build/`.
- Runtime HTTP check: `GET /up -> 200`, `GET /api/version -> 200`, `GET / -> 200`.

### Masalah yang Ditemukan & Solusi
1. **`mysql` CLI tidak ada di PATH Windows:** Binary ditemukan di instalasi Laragon (`C:\laragon\bin\mysql\mysql-8.4.8-winx64\bin\mysql.exe`) sehingga dieksekusi langsung dengan path lengkap.
2. **Driver starter default memakai PostgreSQL:** Starter project menggunakan `database-postgres`. Diubah ke `database-mysql` di `Cargo.toml` dan diperbarui di `src/config/database.rs` serta `.env`.

### Fase Berikutnya
**PHASE 1 — Vue + Inertia Integration** (migrasi frontend starter dari React ke Vue 3 + TypeScript + `@inertiajs/vue3`, penyesuaian `vite.config.ts`, `resources/views/app.html`, `AppLayout`, `Sidebar`, dan halaman `Dashboard` statis).

---

## PHASE 1 — Vue + Inertia Integration (Selesai)

### Tujuan
Memigrasikan frontend starter dari React ke Vue 3 + TypeScript + `@inertiajs/vue3` (v3), menyesuaikan konfigurasi Vite Plus & root view `app.html`, membangun komponen layout (`AppLayout`, `Sidebar`, `Header`, `StatCard`), dan menghubungkan backend Laravel Rust ke halaman `Dashboard.vue` statis serta `Error.vue`.

### File yang Dibuat atau Dimodifikasi
- **Dihapus:** `resources/js/app.tsx`, `resources/js/pages/Welcome.tsx`, `resources/js/pages/Error.tsx`, `resources/js/welcome/`, `resources/images/`, `src/http/handlers/welcome.rs`, `tests/welcome.rs`.
- `package.json` — Menghapus paket React/vgpu; memasang `vue`, `@inertiajs/vue3`, `@inertiajs/vite`, `@vitejs/plugin-vue`, `@lucide/vue`, dan `vue-tsc`; mengubah `types:check` ke `vue-tsc --noEmit`.
- `vite.config.ts` — Mengganti plugin React dengan `vue()` dan mengubah entry point ke `resources/js/app.ts`.
- `tsconfig.json` & `resources/js/env.d.ts` — Dukungan TypeScript untuk `.vue` Single File Components.
- `resources/views/app.html` — Menghapus `vite_react_refresh()` dan mengarahkan `vite(...)` ke `resources/js/app.ts` + `.vue`.
- `resources/css/app.css` — Konfigurasi Tailwind CSS v4 untuk tema light StockLite.
- `resources/js/app.ts` — Inisialisasi Inertia v3 Vue adapter (`serverHead: true`).
- `resources/js/types/index.ts` — Shared Inertia props (`AppPageProps`).
- `resources/js/components/Sidebar.vue`, `Header.vue`, `StatCard.vue` & `resources/js/layouts/AppLayout.vue` — Shell layout responsif dengan 8 menu navigasi StockLite.
- `resources/js/pages/Dashboard.vue` & `resources/js/pages/Error.vue` — Halaman Dashboard statis dan halaman Error Inertia.
- `src/http/handlers/dashboard.rs`, `src/http/handlers/mod.rs`, `src/routes/web.rs` — Handler `dashboard::show` dengan `head::merge` dan `inertia::render("Dashboard", ())`.
- `tests/dashboard.rs` — Feature test untuk halaman `Dashboard` dan `Error`.

### Konsep yang Dipelajari
1. **Inertia Request Lifecycle di Laravel Rust:** Route di `src/routes/web.rs` melewati `HandleInertiaRequests`; kunjungan awal mengembalikan HTML `resources/views/app.html` dengan payload halaman tersemat (`{{ inertia }}`), sedangkan navigasi berikutnya via `<Link>` hanya mengirim JSON props (tanpa REST API terpisah).
2. **Root View & Asset Versioning:** `{{ vite("resources/js/app.ts", "resources/js/pages/" ~ page.component ~ ".vue") }}` memuat entry point dan komponen halaman; Laravel otomatis membandingkan `X-Inertia-Version` dengan hash `public/build/manifest.json` dan mengembalikan `409 Conflict` jika versi aset client usang.
3. **Server-Managed Head (`serverHead: true`):** `head::merge(Head::new().title("Dashboard"))` di Rust otomatis membentuk title `Dashboard · StockLite` baik pada HTML awal maupun saat navigasi Inertia client.
4. **Vue 3 Composition API (`<script setup lang="ts">`) & `usePage()`:** Komponen Vue membaca shared props (`name`, `status`) dari backend secara reaktif dan type-safe tanpa boilerplate.

### Command yang Dijalankan
- `npm uninstall ...` & `npm install vue @inertiajs/vue3 @inertiajs/vite @vitejs/plugin-vue @lucide/vue` & `npm install -D vue-tsc`
- `rtk npm run check:fix`, `rtk npm run check`, `rtk npm run types:check`, `rtk npm run build`
- `rtk cargo fmt`, `rtk cargo clippy --all-targets`, `rtk cargo test`, `rtk cargo build`
- Verifikasi HTTP server lokal pada `http://127.0.0.1:8000/`.

### Hasil Testing & Verifikasi
- `npm run types:check` (`vue-tsc --noEmit`): `ok`.
- `npm run check`: `All 17 files are correctly formatted`, `0 warnings/errors`.
- `npm run build`: Berhasil membangun `Dashboard-*.js`, `Error-*.js`, dan `app-*.js` ke `public/build/` (`340ms`).
- `cargo clippy --all-targets`: `No issues found`.
- `cargo test`: `3 passed (5 suites, 0.06s)` (`the_dashboard_page_renders`, `missing_routes_render_the_inertia_error_page`, `the_api_reports_laravels_version`).
- Runtime HTTP check: `GET / -> 200` memuat aset `app-*.js`, komponen `Dashboard`, dan title `Dashboard · StockLite`.

### Masalah yang Ditemukan & Solusi
1. **`lucide-vue-next@1.0.0` deprecated:** Diganti ke `@lucide/vue` sesuai rekomendasi resmi npm.
2. **Test 404 dengan `X-Inertia: true` tanpa versi mengembalikan `409 Conflict`:** Inertia mendeteksi header `X-Inertia` tanpa `X-Inertia-Version` yang cocok dengan manifest Vite. Test diubah ke full-page visit (`app.get("/does-not-exist").await`), di mana `assert_inertia()` memverifikasi payload `Error` pada HTML response.

### Fase Berikutnya
**PHASE 2 — Authentication** (halaman Login Vue, handler login/logout menggunakan authentication bawaan Laravel Rust, proteksi route dengan middleware `Authenticate`, dan shared authenticated user props di `HandleInertiaRequests`).

---

## PHASE 2 — Authentication (Selesai)

### Tujuan
Mengimplementasikan autentikasi berbasis session menggunakan sistem auth bawaan `laravel-rust` (login, logout, proteksi route, rate limiting login, shared authenticated user props, dan halaman profil pengguna).

### File yang Dibuat atau Dimodifikasi
- `src/http/handlers/sessions.rs` — Handler `create` (`#[laravel::auth::page(login)]`), `store` (validasi `ValidRequest<Login>`, rate limit 5x/menit, `auth.attempt`), dan `destroy` (`auth.logout` + `inertia.clear_history()`).
- `src/http/handlers/dashboard.rs` — Menambahkan `#[laravel::auth::page(home)]` agar `RedirectIfAuthenticated` mengarahkan user yang sudah login ke `/`.
- `src/http/handlers/profile.rs` — Handler `show` dengan extractor `Authenticated<User>` untuk menampilkan informasi akun.
- `src/http/handlers/mod.rs` — Mengekspor modul `profile` dan `sessions`.
- `src/http/middleware/handle_inertia_requests.rs` — Mengaktifkan `encrypt_history(true)` dan membagikan `auth.user` (`AuthUser { id, name, email }`) secara aman tanpa field sensitif.
- `src/routes/web.rs` — Mengelompokkan `/login` di bawah `RedirectIfAuthenticated` dan `/`, `/profile`, `/logout` di bawah `Authenticate`.
- `database/seeders/mod.rs` — Membuat seeder idempoten untuk `Test User` (`test@example.com`).
- `resources/js/types/index.ts` — Menambahkan `AuthUser` dan `auth.user` ke `AppPageProps`.
- `resources/js/layouts/AuthLayout.vue` & `resources/js/components/FormInput.vue` — Layout autentikasi dan komponen input form reusable.
- `resources/js/pages/auth/Login.vue` & `resources/js/pages/Profile.vue` — Halaman Login (`useForm`) dan Profile.
- `resources/js/components/Sidebar.vue`, `Header.vue`, `resources/js/pages/Dashboard.vue` — Mengaktifkan link `/profile`, tombol Sign Out, serta menampilkan nama pengguna aktif.
- `tests/dashboard.rs` & `tests/auth.rs` — Pengujian lengkap akses guest vs authenticated, login valid/invalid, validasi, rate limit, logout, dan profil.

### Konsep yang Dipelajari
1. **Extractor `Auth<User>` vs `Authenticated<User>`:** `Authenticated<User>` hanya cocok untuk route terproteksi dan menjamin handler hanya berjalan jika user sudah login; `Auth<User>` dipakai di handler login/logout atau route publik yang perlu memanggil `attempt()`, `logout()`, atau mengecek `user()`.
2. **Typed Input & `Password` Wrapper (`ValidRequest<Login>`):** Tipe `laravel::hash::Password` mencegah plaintext password masuk ke log, dan `#[transform(lowercase)]` menormalkan email sebelum validasi/pencarian. `ValidRequest<Login>` menggabungkan body yang tervalidasi dengan akses `request.ip()` untuk rate limiting.
3. **Middleware `Authenticate` & `RedirectIfAuthenticated`:** Route yang dibungkus `Authenticate` otomatis mengarahkan guest ke route ber-atribut `#[laravel::auth::page(login)]` sambil menyimpan *intended URL*, sedangkan `RedirectIfAuthenticated` mencegah user yang sudah login membuka `/login` lagi.
4. **Inertia History Encryption & Safe Shared Props:** `AuthUser` membatasi field yang diserialisasi ke frontend (`id`, `name`, `email`), sementara `encrypt_history(true)` + `inertia.clear_history()` mencegah tombol Back browser menampilkan halaman privat setelah logout.

### Command yang Dijalankan
- `rtk npm run check:fix`, `rtk npm run check`, `rtk npm run types:check`, `rtk npm run build`
- `rtk cargo fmt`, `laravel db:seed`, `laravel route:list`
- `rtk cargo clippy --all-targets`, `rtk cargo test`, `rtk cargo build`
- Verifikasi runtime HTTP `GET / -> 302`.

### Hasil Testing & Verifikasi
- `npm run types:check` (`vue-tsc --noEmit`): `ok`.
- `npm run check`: `All 21 files are correctly formatted`, `0 warnings/errors`.
- `npm run build`: Berhasil membangun `Login-*.js`, `Profile-*.js`, `Dashboard-*.js`, `Error-*.js` (`504ms`).
- `cargo clippy --all-targets`: `No issues found`.
- `cargo test`: `13 passed (6 suites, 1.46s)` (seluruh test auth, rate limit, redirect guest, dashboard, profil, dan API).
- `laravel db:seed`: Akun uji `test@example.com` / `password` berhasil dibuat di MySQL `stocklite`.
- Runtime HTTP check: `GET /` tanpa session langsung mengembalikan `302` redirect ke `/login`.

### Masalah yang Ditemukan & Solusi
1. **Pemanggilan factory tanpa override di test:** `create!(User::factory())` memicu compiler error karena makro `create!` mengharapkan blok field `{ ... }`. Diubah menjadi `User::factory().create().await?`.

### Fase Berikutnya
**PHASE 3 — Database & Master Data** (migrations `categories` dan `products`, models & relationships, typed validation, serta CRUD master data Categories dan Products).

---

## PHASE 3 — Database & Master Data (Selesai)

### Tujuan
Membangun skema database `categories` dan `products` di MySQL melalui migrations terpisah, mendefinisikan models beserta relasi (`HasMany` / `BelongsTo`) dan factory, menerapkan typed validation & fill structs (termasuk proteksi `current_stock` dari mass assignment dan proteksi hapus kategori yang masih digunakan), serta membangun komponen UI reusable dan halaman CRUD Vue + Inertia.

### File yang Dibuat atau Dimodifikasi
- `database/migrations/2026_12_04_143821_create_categories_table.rs` — Tabel `categories` dengan constraint `name` unik.
- `database/migrations/2026_12_04_143830_create_products_table.rs` — Tabel `products` dengan FK `category_id` (`restrict_on_delete`), `sku` unik, `enumeration("status", ["active", "inactive"])`, check constraint `>= 0`, dan index pencarian/filter.
- `src/models/category.rs`, `src/models/product.rs`, `src/models/mod.rs` — Model `Category` (`HasMany<Product>`), `Product` (`BelongsTo<Category>`), enum `ProductStatus`, serta `CategoryFactory` dan `ProductFactory`.
- `src/http/handlers/categories.rs` & `src/http/handlers/products.rs` — Handler CRUD (`index`, `create`, `store`, `edit`, `update`, `destroy`), query filter `#[laravel::query]`, input structs `#[laravel::input(fills = ...)]`, dan flash toast via `inertia::flash`.
- `src/http/handlers/mod.rs` & `src/routes/web.rs` — Pendaftaran rute CRUD terproteksi `Authenticate` untuk `/categories` dan `/products`.
- `resources/js/types/index.ts` — Tipe TypeScript untuk pagination, toast, kategori, dan produk.
- `resources/js/components/` — Komponen reusable baru: `DataTable.vue`, `SearchInput.vue`, `Pagination.vue`, `FormSelect.vue`, `Modal.vue`, `StatusBadge.vue`, `EmptyState.vue`, `LoadingState.vue`, dan `ToastNotification.vue`.
- `resources/js/layouts/AppLayout.vue` & `resources/js/components/Sidebar.vue` — Integrasi `ToastNotification` dan aktivasi menu navigasi `Categories` & `Products`.
- `resources/js/pages/categories/Index.vue`, `resources/js/pages/products/{Index,Create,Edit}.vue` — Halaman manajemen master data dengan loading/empty/error states serta validasi form.
- `tests/categories.rs` & `tests/products.rs` — Feature test lengkap untuk proteksi guest, filter/pencarian, validasi unik & update `ignore`, proteksi `current_stock`, dan larangan hapus kategori yang dipakai produk.
- `DATABASE_DESIGN.md` & `DEVELOPMENT_LOG.md` — Pembaruan skema aktual dan log pengembangan.

### Konsep yang Dipelajari
1. **MySQL Implicit Commit pada Migrations:** Setiap tabel dibuat di file migrasi terpisah karena perintah DDL di MySQL (`CREATE TABLE`) otomatis melakukan commit transaksi.
2. **Relasi `HasMany` / `BelongsTo` Tanpa Lazy Loading:** Laravel Rust mewajibkan eager loading eksplisit seperti `.with(Product::category)` atau agregat `.with_count(Category::products)`, sehingga mencegah masalah query N+1 secara desain.
3. **Fill Struct (`#[laravel::input(fills = Model)]`) untuk Keamanan Data:** Karena `current_stock` tidak dideklarasikan di `StoreProduct` maupun `UpdateProduct`, nilai yang disisipkan dari request liar (`current_stock=999`) otomatis diabaikan sehingga stok awal selalu `0` dan stok eksisting terjaga hingga transaksi Stock In/Out di Phase 4+.
4. **Lenient Query Struct (`#[laravel::query]`) & Deterministic Pagination:** Parameter query string yang salah atau kosong (mis. `?page=0` atau `?status=invalid`) jatuh kembali ke fallback tanpa memecahkan halaman, dipasangkan dengan `order_by` yang memiliki tie-breaker `id` agar urutan halaman selalu stabil.
5. **Validasi Unik Saat Update (`ignore = route("...")`):** Mengabaikan baris milik record yang sedang diedit pada pengecekan `unique(...)`, dan menormalkan `sku` lewat `#[transform(uppercase)]` sebelum validasi maupun penyimpanan.

### Command yang Dijalankan
- `laravel make:migration create_categories_table` & `laravel make:migration create_products_table`
- `laravel migrate`
- `rtk npm run check:fix`, `rtk npm run check`, `rtk npm run types:check`, `rtk npm run build`
- `rtk cargo fmt`, `rtk cargo fmt --check`, `rtk cargo clippy --all-targets`, `rtk cargo test`
- `laravel route:list`
- Inspeksi DDL MySQL (`SHOW CREATE TABLE categories\G SHOW CREATE TABLE products\G`).

### Hasil Testing & Verifikasi
- `laravel migrate`: 2 migrasi (`create_categories_table`, `create_products_table`) berhasil diterapkan ke MySQL `stocklite`.
- `cargo clippy --all-targets`: `No issues found`.
- `cargo fmt --check`: Lulus (exit 0).
- `cargo test`: `25 passed (8 suites, 2.32s)` (`api`, `auth`, `categories`, `dashboard`, `products`, dan unit tests).
- `npm run check`: `All 34 files are correctly formatted`, `0 warnings/errors`.
- `npm run types:check`: `ok`.
- `npm run build`: Berhasil membangun seluruh halaman termasuk `categories/Index`, `products/Index`, `products/Create`, dan `products/Edit`.

### Masalah yang Ditemukan & Solusi
1. **File lock `target\debug\stocklite.exe` di Windows (`os error 5`):** Terjadi ketika `laravel dev` masih menjalankan `stocklite.exe queue:work` di terminal terpisah saat Cargo mencoba me-link ulang binary. Solusinya menghentikan `laravel dev` sementara sebelum `laravel migrate` dan `cargo test`.
2. **Clippy `needless_borrows_for_generic_args` & tipe `.from(&str)`:** Di test, method HTTP `app.get`/`put`/`delete` menerima `String` langsung dari `format!(...)` tanpa `&`, sedangkan `.from(&str)` tetap membutuhkan `&str`.

### Fase Berikutnya
**PHASE 4 — Stock In** (migrasi `stock_movements`, model `StockMovement` + relasi, form & validasi Stock In, database transaction atomik untuk menambah `current_stock` dan mencatat histori pergerakan stok, serta proteksi hapus produk yang sudah memiliki histori transaksi).

---

## PHASE 4 — Stock In (Selesai)

### Tujuan
Mengimplementasikan pencatatan barang masuk (*Stock In*) secara atomik dan aman terhadap konkurensi menggunakan database transaction dan row locking di MySQL, menyimpan histori pergerakan stok yang bersifat *immutable* (`stock_before`, `stock_after`, `created_by`, `reference_number`, `notes`, `transaction_date`), serta melindungi produk yang sudah memiliki histori transaksi dari penghapusan permanen.

### File yang Dibuat atau Dimodifikasi
- `database/migrations/2026_12_04_145000_create_stock_movements_table.rs` — Tabel `stock_movements` dengan FK `product_id` & `created_by` (`ON DELETE RESTRICT`), enum `type ('in', 'out')`, `CHECK` constraint (`quantity > 0`, `stock_before >= 0`, `stock_after >= 0`), serta composite index.
- `src/models/stock_movement.rs`, `src/models/product.rs`, `src/models/user.rs`, `src/models/mod.rs` — Model `StockMovement`, enum `StockMovementType`, relasi `BelongsTo<Product>` & `BelongsTo<User>` (`created_by`), `HasMany<StockMovement>`, dan `StockMovementFactory`.
- `src/actions/mod.rs`, `src/actions/stock.rs`, `src/lib.rs` — Domain action `actions::stock::record_in` dengan `db::transaction_with_attempts(3, ...)` dan `lock_for_update()`.
- `src/http/handlers/stock_in.rs`, `src/http/handlers/mod.rs`, `src/routes/web.rs` — Handler `create` & `store` untuk `/stock-in`, validasi `StoreStockIn`, filter hanya produk `active`, dan daftar 10 riwayat masuk terbaru.
- `src/http/handlers/products.rs` — Menambahkan `.with_exists(Product::stock_movements)` (`has_movements`) pada daftar produk serta guard di `products::destroy` agar produk yang memiliki histori transaksi tidak dapat dihapus.
- `resources/js/types/index.ts`, `resources/js/components/Sidebar.vue`, `resources/js/pages/products/Index.vue`, `resources/js/pages/products/Create.vue`, `resources/js/pages/stock/In.vue` — Halaman Vue `stock/In.vue` lengkap dengan *Stock Impact Preview* dan tabel transaksi terbaru, aktivasi menu `Stock In` di sidebar, serta peringatan hapus pada `products/Index.vue`.
- `tests/stock_in.rs` & `tests/products.rs` — Pengujian akses guest, tampilan produk aktif saja, akumulasi stok bertahap (`stock_before` → `stock_after`), *backdated* `transaction_date`, penolakan input tidak valid & produk nonaktif, eksekusi konkuren `tokio::join!`, serta proteksi hapus produk yang memiliki histori.
- `DATABASE_DESIGN.md` & `DEVELOPMENT_LOG.md` — Pembaruan dokumentasi skema `stock_movements` dan catatan belajar Phase 4.

### Konsep yang Dipelajari
1. **Pemetaan Nama Kolom SQL (`#[column("type")]`):** Karena `type` adalah reserved keyword di Rust, field pada model `StockMovement` dinamai `kind` namun tetap terikat ke kolom database `type` lewat atribut `#[column("type")]`.
2. **Database Transaction & Pessimistic Row Locking (`lock_for_update`):** `db::transaction_with_attempts(3, ...)` membungkus pengecekan status produk, penguncian baris (`SELECT ... FOR UPDATE`), pembaruan `products.current_stock`, dan insert `stock_movements` ke dalam satu transaksi atomik yang otomatis di-retry bila terjadi deadlock, sehingga mencegah *lost update* saat permintaan berjalan bersamaan.
3. **Domain Action (`src/actions/stock.rs`):** Logika multi-langkah stok dipisahkan ke fungsi async domain yang bersih alih-alih mempergemuk handler HTTP, sehingga mudah dipanggil ulang maupun diuji langsung.
4. **Penanganan Tanggal Kalendar (`civil::Date` → `Timestamp`):** `StoreStockIn` menerima `Option<civil::Date>` untuk form `<input type="date">`, lalu mengonversinya menjadi `Timestamp` UTC sehingga transaksi hari ini tetap presisi sedangkan transaksi mundur (*backdated*) tersimpan sesuai tanggal yang dipilih.
5. **Audit Trail Immutable & Delete Guard:** Tabel `stock_movements` tidak memiliki endpoint `edit`/`update`/`delete`, dan penghapusan produk dengan histori ditolak baik di level aplikasi (`product.stock_movements().exists().await?`) maupun di level MySQL (`ON DELETE RESTRICT`).

### Command yang Dijalankan
- `laravel migrate`
- `rtk cargo fmt`, `rtk cargo fmt --check`, `rtk cargo clippy --all-targets`, `rtk cargo test`
- `rtk npm run check:fix`, `rtk npm run check`, `rtk npm run types:check`, `rtk npm run build`
- `laravel route:list`
- Inspeksi DDL MySQL (`SHOW CREATE TABLE stock_movements\G`).

### Hasil Testing & Verifikasi
- `laravel migrate`: Migrasi `2026_12_04_145000_create_stock_movements_table` berhasil diterapkan ke MySQL `stocklite`.
- `cargo clippy --all-targets`: `No issues found`.
- `cargo fmt --check`: Lulus (exit 0).
- `cargo test`: `32 passed (9 suites, 2.58s)` (mencakup seluruh test sebelumnya + 6 test baru di `tests/stock_in.rs` + 1 test baru di `tests/products.rs`).
- `npm run check`: `All 35 files are correctly formatted`, `0 warnings/errors`.
- `npm run types:check`: `ok`.
- `npm run build`: Berhasil membangun `stock/In` (`In-*.js`) dan seluruh bundel produksi.

### Masalah yang Ditemukan & Solusi
1. **Kontensi Linker/PDB Windows saat command Cargo dijalankan paralel:** Menjalankan `laravel route:list` dan `cargo test` secara bersamaan memicu `LINK : fatal error LNK1318` pada PDB bersama. Menjalankan keduanya secara berurutan membuat kompilasi dan seluruh test berjalan mulus.
2. **Pertimbangan Zona Waktu pada `transaction_date`:** Tidak memaksakan rule UTC `today_or_before` karena pengguna di zona waktu `+08:00` (WITA) sudah memasuki tanggal baru saat jam `00:00–07:59` ketika server UTC masih di hari sebelumnya.

### Fase Berikutnya
**PHASE 5 — Stock Out** (domain action `record_out` dengan row locking dan validasi ketersediaan stok agar `current_stock` tidak pernah negatif, handler `/stock-out`, halaman Vue `stock/Out.vue`, serta automated tests termasuk pengujian batas stok dan skenario konkuren).

---

## PHASE 5 — Stock Out (Selesai)

### Tujuan
Mengimplementasikan pencatatan barang keluar (*Stock Out*) secara atomik dengan pengecekan ketersediaan stok pada transaksi database ber-kunci (*pessimistic row locking*), memastikan stok tidak pernah negatif termasuk pada skenario konkuren, serta menyediakan UI Vue + Inertia dengan peringatan stok menipis / tidak cukup.

### File yang Dibuat atau Dimodifikasi
- `src/actions/stock.rs` — Menyatukan logika transaksi atomik di `record_movement`, menambahkan `record_out` (validasi `quantity <= stock_before`, menolak stok tidak cukup dengan `invalid!(quantity => ...)`), dan memindahkan `resolve_occurred_at` agar dipakai bersama oleh Stock In dan Stock Out.
- `src/http/handlers/stock_out.rs`, `src/http/handlers/stock_in.rs`, `src/http/handlers/mod.rs`, `src/routes/web.rs` — Handler `stock_out::{create, store}` (`GET /stock-out`, `POST /stock-out`), berbagi helper `resolve_occurred_at` dari `actions::stock`, serta menyertakan `minimum_stock` pada opsi produk.
- `resources/js/types/index.ts`, `resources/js/components/Sidebar.vue`, `resources/js/pages/stock/Out.vue` — Halaman Vue `stock/Out.vue` dengan *Stock Impact Preview*, indikator batas minimum & stok kurang, tabel 10 transaksi Stock Out terbaru, serta aktivasi menu `Stock Out` di sidebar.
- `tests/stock_out.rs` — 7 feature & concurrency tests (proteksi guest, daftar produk aktif & histori keluar saja, pengurangan hingga tepat `0`, penolakan jika melebihi stok tersedia termasuk stok `0`, `transaction_date`, penolakan input/produk nonaktif, dan `tokio::join!` konkuren mencegah *overselling*).
- `PROJECT_OVERVIEW.md` & `DEVELOPMENT_LOG.md` — Pembaruan status roadmap dan catatan fase.

### Konsep yang Dipelajari
1. **Validasi Stok Atomik dalam Transaksi (`SELECT ... FOR UPDATE`):** Pengecekan apakah `quantity <= current_stock` wajib berada di *dalam* transaksi yang mengunci baris produk (`lock_for_update`), bukan sebelum transaksi dimulai. Jika dua request paralel meminta `7` unit dari stok `10`, transaksi kedua menunggu kunci baris lepas, membaca `stock_before = 3`, lalu gagal dengan error validasi `quantity` tanpa pernah membuat stok negatif.
2. **Menghindari Duplikasi Tanpa Over-Abstraction:** `record_in` dan `record_out` berbagi helper internal `record_movement` dan tipe alias `StockInInput`/`StockOutInput = StockMovementInput`, sehingga alur transaksi dan locking tetap seragam dan mudah dipelihara tanpa lapisan repository/trait tambahan.
3. **Field-Level Error Feedback dari Action ke Inertia:** Memanggil `invalid!(quantity => ...)` di dalam domain action menghasilkan `InvalidInput`, yang oleh Laravel Rust otomatis diubah menjadi redirect back ber-session error pada field `quantity` dan langsung tampil di `form.errors.quantity` pada Vue.

### Command yang Dijalankan
- `rtk npm run check:fix`, `rtk npm run check`, `rtk npm run types:check`, `rtk npm run build`
- `cargo clean -p stocklite` (membersihkan cache PDB/rlib yang sempat stale akibat kontensi linker)
- `rtk cargo fmt --check`, `rtk cargo clippy --all-targets`, `rtk cargo test`
- `laravel route:list`

### Hasil Testing & Verifikasi
- `cargo clippy --all-targets`: `No issues found`.
- `cargo fmt --check`: Lulus (exit 0).
- `cargo test`: `39 passed (10 suites, 3.11s)` (seluruh test lama + 7 test baru di `tests/stock_out.rs`).
- `npm run check`: `All 36 files are correctly formatted`, `0 warnings/errors`.
- `npm run types:check`: `ok`.
- `npm run build`: Berhasil membangun `stock/Out` (`Out-*.js`) dan seluruh bundel produksi.

### Masalah yang Ditemukan & Solusi
1. **Stale crate metadata (`E0460` / `E0462`) setelah benturan paralel sebelumnya:** Dibersihkan dengan `cargo clean -p stocklite`, setelah itu seluruh binary dan 10 test suite terkompilasi bersih.

### Fase Berikutnya
**PHASE 6 — Dashboard & Reporting** (statistik Dashboard nyata dari MySQL + transaksi masuk/keluar terbaru, halaman `Stock History` dengan pencarian/filter/pagination, halaman `Reports` dengan ringkasan stok, produk stok menipis, histori masuk/keluar, filter tanggal/kategori, dan export CSV).

---

## PHASE 6 — Dashboard & Reporting (Selesai)

### Tujuan
Menghubungkan halaman Dashboard ke statistik nyata dari database MySQL, membangun halaman `Stock History` yang bersifat *immutable* lengkap dengan pencarian, filter produk/jenis/tanggal, serta pagination, dan menyediakan modul `Reports` beserta fitur export CSV standar RFC 4180 untuk seluruh jenis laporan.

### File yang Dibuat atau Dimodifikasi
- `src/http/handlers/dashboard.rs` — Menghitung statistik nyata (`total_products`, `active_products`, `total_categories`, `total_stock_units`, `low_stock_count`), daftar maksimal 5 produk *low stock* (`current_stock <= minimum_stock`), serta 5 transaksi `Recent Stock In` dan `Recent Stock Out` terbaru.
- `src/http/handlers/stock_history.rs` — Handler `index` (`GET /stock-history`) dengan query filter `StockHistoryFilters` (`search`, `product_id`, `movement_type`, `date_from`, `date_to`, `page`), pencarian lintas `reference_number`, `notes`, `Product::name`, & `Product::sku`, rentang tanggal UTC, dan pagination deterministik 15 baris.
- `src/http/handlers/reports.rs` — Handler `index` (`GET /reports`) dengan enum query `ReportKind` (`summary`, `low_stock`, `stock_in`, `stock_out`), agregasi SQL `db::table(...).sum(...)`, eager loading bertingkat (`StockMovement::product.with(Product::category)`), filter relasi `has_where`, serta helper `load_product_rows` dan `load_movement_rows`.
- `src/http/handlers/report_exports.rs` — Handler `show` (`GET /reports/export`) yang mengembalikan `laravel::http::Download::new(filename, csv)` dengan pengutipan CSV RFC 4180 (`csv_cell`).
- `src/http/handlers/mod.rs` & `src/routes/web.rs` — Pendaftaran rute terproteksi `/stock-history`, `/reports`, dan `/reports/export`.
- `resources/js/types/index.ts`, `resources/js/components/Sidebar.vue`, `resources/js/pages/Dashboard.vue`, `resources/js/pages/stock/History.vue`, `resources/js/pages/reports/Index.vue` — Integrasi Dashboard live, tampilan audit *immutable* `Stock History`, dan antarmuka tab `Reports` + tombol download CSV.
- `tests/dashboard.rs`, `tests/stock_history.rs`, `tests/reports.rs` — Pengujian statistik Dashboard nyata, filter/search/pagination `Stock History`, keempat laporan, filter kategori/tanggal, dan verifikasi header + isi CSV RFC 4180.
- `PROJECT_OVERVIEW.md` & `DEVELOPMENT_LOG.md` — Pembaruan status roadmap dan catatan fase.

### Konsep yang Dipelajari
1. **Perbandingan Antar-Kolom & Agregasi SQL di `laravel-rust`:** Kondisi `current_stock <= minimum_stock` diekspresikan dengan `col("current_stock").le(col("minimum_stock"))`, sedangkan total unit stok dihitung langsung di database menggunakan `db::table("products").sum::<i64>("current_stock")` tanpa menarik seluruh baris ke memori.
2. **Eager Loading Bertingkat & Filter Relasi (`has_where`):** `StockMovement::product.with(Product::category)` memuat relasi bersarang secara aman, dan `query.has_where(StockMovement::product, Product::category_id.eq(cid))` memfilter pergerakan stok berdasarkan kategori produk induknya.
3. **Rentang Tanggal UTC dengan Batas Atas Eksklusif (`< next_day`):** Mengonversi `date_to` ke `date_to.checked_add(1.day())` jam `00:00:00 UTC` lalu memakai `.lt(end_exclusive)` memastikan seluruh transaksi hingga `23:59:59` pada tanggal akhir tetap tercakup.
4. **Enum Query Field (`#[derive(Enum)]`):** Enum tanpa field seperti `ReportKind` wajib menurunkan macro `Enum` agar bisa dipakai di dalam `#[laravel::query]` (`Query<ReportFilters>`).
5. **Streaming Download CSV via `laravel::http::Download`:** `Download::new("stocklite-*.csv", csv)` otomatis mengatur header `Content-Type` (`text/csv`) dan `Content-Disposition: attachment`, dipadukan dengan escaping RFC 4180 agar nilai yang mengandung koma, tanda kutip ganda, atau baris baru tetap valid saat dibuka di Excel.

### Command yang Dijalankan
- `rtk npm run check:fix`, `rtk npm run check`, `rtk npm run types:check`, `rtk npm run build`
- `rtk cargo fmt`, `rtk cargo fmt --check`, `rtk cargo clippy --all-targets -j 2`
- `rtk cargo test -j 2`
- `laravel route:list`

### Hasil Testing & Verifikasi
- `npm run check`: `All 38 files are correctly formatted`, `0 warnings/errors`.
- `npm run types:check`: `ok`.
- `npm run build`: Berhasil membangun `Dashboard-*.js`, `History-*.js`, dan `Index-*.js` ke `public/build/`.
- `cargo clippy --all-targets`: `No issues found`.
- `cargo fmt --check`: Lulus (exit 0).
- `cargo test -j 2`: `47 passed (12 suites, 2.89s)` (mencakup test Dashboard nyata, `tests/stock_history.rs`, dan `tests/reports.rs`).
- `laravel route:list`: Menampilkan seluruh endpoint termasuk `/stock-history`, `/reports`, dan `/reports/export`.

### Masalah yang Ditemukan & Solusi
1. **Batas memori virtual Windows (`os error 1455`) saat kompilasi paralel 12 test suites:** Menjalankan `cargo test` dengan paralelisme penuh sempat gagal melakukan *mmap* `.rlib`/`.rmeta`. Pembatasan job build dengan `cargo test -j 2` menyelesaikan kompilasi dan eksekusi seluruh 12 suite dengan mulus.
2. **Clippy `manual_bits_assign` di `stock_history.rs` & tipe `i8` pada `civil::Date::at`:** Penggabungan kondisi filter dirapikan menjadi `condition |= ...`, dan loop timestamp di test disesuaikan menggunakan `i8`.

### Fase Berikutnya
**PHASE 7 — Testing & Finalization** (audit menyeluruh end-to-end, konsistensi UI/validasi/seeder, pembersihan dokumen & pengecekan final seluruh persyaratan proyek).

---

## PHASE 7 — Testing & Finalization (Selesai)

### Tujuan
Melakukan audit menyeluruh terhadap kode backend, frontend, seeder, dokumentasi, dan alur bisnis end-to-end StockLite, membersihkan sisa kode starter yang tidak terpakai, memastikan database seeder bersifat idempoten serta konsisten dengan buku besar stok, dan memverifikasi seluruh kualitas kode & automated tests lulus tanpa peringatan.

### File yang Dibuat atau Dimodifikasi
- `src/http/middleware/mod.rs` & `src/app.rs` — Menghapus `example_middleware` sisa starter yang tidak terpakai agar pipeline middleware web bersih (`HandleInertiaRequests`).
- `database/seeders/mod.rs` — Mengembangkan `seeders::database` secara idempoten: memastikan akun `test@example.com` tersedia dan mengisi 3 kategori, 6 produk contoh (termasuk stok menipis & produk nonaktif), serta 9 transaksi Stock In/Out melalui domain action `actions::stock::{record_in, record_out}` bila tabel `categories` masih kosong.
- `tests/end_to_end.rs` — Menambahkan 2 integration test menyeluruh:
  1. `full_inventory_lifecycle_from_login_to_reports_and_logout` (simulasi penuh dengan session cookie dari login -> kategori -> produk -> Stock In -> Stock Out -> Dashboard -> Stock History -> Reports & export CSV -> proteksi hapus kategori & produk -> nonaktifkan produk & penolakan transaksi -> logout).
  2. `database_seeder_is_idempotent_and_maintains_consistent_ledger` (menjalankan `app.seed(app::seeders::database)` dua kali berturut-turut dan memverifikasi rekonsiliasi saldo `current_stock == SUM(in) - SUM(out)` pada seluruh produk).
- `README.md`, `PROJECT_OVERVIEW.md`, & `DEVELOPMENT_LOG.md` — Memperbarui instruksi seeder/akun demo dan menandai seluruh fase proyek (`PHASE 0`–`PHASE 7`) selesai.

### Konsep yang Dipelajari
1. **Idempotent Seeder dengan Domain Actions (`app::seeders::database`):** Menggunakan `actions::stock::{record_in, record_out}` langsung di dalam seeder menjamin data demo mengikuti seluruh aturan bisnis (`stock_before`, `stock_after`, `created_by`, dan konsistensi `current_stock`) alih-alih mengisi angka `current_stock` secara manual tanpa riwayat.
2. **Pengujian End-to-End Berbasis Session Cookie (`with_cookies_from`):** Alur lintas halaman diuji menggunakan cookie sesi asli dari `POST /login` hingga `POST /logout`, memastikan proteksi CSRF, sesi autentikasi, dan validasi lintas fitur bekerja serempak.
3. **Verifikasi Rekonsiliasi Ledger:** Menguji bahwa saldo akhir setiap produk selalu sama persis dengan selisih total barang masuk dikurangi total barang keluar di `stock_movements`.

### Command yang Dijalankan
- `rtk npm run check`, `rtk npm run types:check`, `rtk npm run build`
- `rtk cargo fmt`, `rtk cargo fmt --check`, `rtk cargo clippy --all-targets -j 2`
- `rtk cargo test -j 2`
- `laravel db:seed`
- `laravel route:list`

### Hasil Testing & Verifikasi
- `npm run check`: `All 38 files are correctly formatted`, `0 warnings/errors`.
- `npm run types:check`: `ok`.
- `npm run build`: Berhasil membangun seluruh bundel Vue + Tailwind v4 ke `public/build/` (`494ms`).
- `cargo fmt --check`: Lulus (exit 0).
- `cargo clippy --all-targets -j 2`: `No issues found`.
- `cargo test -j 2`: `49 passed (13 suites, 3.15s)` (seluruh unit & feature tests termasuk `tests/end_to_end.rs`).
- `laravel db:seed`: `Database seeded.` dalam `4.7ms` ke MySQL `stocklite`.
- `laravel route:list`: Seluruh endpoint aplikasi terverifikasi bersih.

### Status Proyek
Seluruh fase (**PHASE 0** hingga **PHASE 7**) selesai dan terverifikasi. Aplikasi StockLite siap dijalankan secara lokal dengan `laravel dev` dan dapat login menggunakan akun demo `test@example.com` / `password`.

