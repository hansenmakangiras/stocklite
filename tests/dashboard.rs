use app::models::{Category, Product, ProductStatus, StockMovement, StockMovementType, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil;

#[laravel::test]
async fn guests_are_redirected_from_dashboard_to_login(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn authenticated_users_can_view_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        name: "Budi Santoso",
        email: "budi@stocklite.test",
    })
    .await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("name", "StockLite")
        .equals("auth.user.name", "Budi Santoso")
        .equals("auth.user.email", "budi@stocklite.test")
        .missing("auth.user.password")
        .equals("stats.total_products", 0)
        .equals("stats.active_products", 0)
        .equals("stats.total_categories", 0)
        .equals("stats.total_stock_units", 0)
        .equals("stats.low_stock_count", 0);

    Ok(())
}

#[laravel::test]
async fn dashboard_displays_real_inventory_statistics_and_recent_movements(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        name: "Andi Wijaya",
        email: "andi@stocklite.test",
    })
    .await?;

    let electronics = create!(Category::factory() { name: "Electronics" }).await?;
    let packaging = create!(Category::factory() { name: "Packaging" }).await?;

    let scanner = create!(Product::factory() {
        category: &electronics,
        sku: "ELEC-001",
        name: "Barcode Scanner",
        unit: "pcs",
        current_stock: 2,
        minimum_stock: 5,
        status: ProductStatus::Active,
    })
    .await?;

    let box_tape = create!(Product::factory() {
        category: &packaging,
        sku: "PACK-001",
        name: "Box Tape",
        unit: "roll",
        current_stock: 5,
        minimum_stock: 5,
        status: ProductStatus::Active,
    })
    .await?;

    let archived_label = create!(Product::factory() {
        category: &packaging,
        sku: "PACK-002",
        name: "Legacy Label",
        unit: "roll",
        current_stock: 15,
        minimum_stock: 4,
        status: ProductStatus::Inactive,
    })
    .await?;

    let ts_earlier = civil::date(2026, 12, 1).at(9, 0, 0, 0).in_tz("UTC")?.timestamp();
    let ts_later = civil::date(2026, 12, 2).at(14, 30, 0, 0).in_tz("UTC")?.timestamp();

    create!(StockMovement::factory() {
        product: &scanner,
        creator: &user,
        kind: StockMovementType::In,
        quantity: 10,
        stock_before: 0,
        stock_after: 10,
        reference_number: Some("PO-DASH-01".to_owned()),
        created_at: ts_earlier,
    })
    .await?;

    create!(StockMovement::factory() {
        product: &archived_label,
        creator: &user,
        kind: StockMovementType::In,
        quantity: 15,
        stock_before: 0,
        stock_after: 15,
        reference_number: Some("PO-DASH-02".to_owned()),
        created_at: ts_later,
    })
    .await?;

    create!(StockMovement::factory().outgoing() {
        product: &scanner,
        creator: &user,
        quantity: 8,
        stock_before: 10,
        stock_after: 2,
        reference_number: Some("SO-DASH-01".to_owned()),
        created_at: ts_later,
    })
    .await?;

    let _ = box_tape;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("stats.total_products", 3)
        .equals("stats.active_products", 2)
        .equals("stats.total_categories", 2)
        .equals("stats.total_stock_units", 22)
        .equals("stats.low_stock_count", 2)
        .has_count("low_stock_products", 2)
        .first("low_stock_products", |row| {
            row.equals("sku", "ELEC-001")
                .equals("category_name", "Electronics")
                .equals("current_stock", 2)
                .equals("minimum_stock", 5)
                .etc()
        })
        .has_count("recent_stock_in", 2)
        .first("recent_stock_in", |row| {
            row.equals("product_sku", "PACK-002")
                .equals("quantity", 15)
                .equals("reference_number", "PO-DASH-02")
                .equals("created_by_name", "Andi Wijaya")
                .etc()
        })
        .has_count("recent_stock_out", 1)
        .first("recent_stock_out", |row| {
            row.equals("product_sku", "ELEC-001")
                .equals("quantity", 8)
                .equals("stock_before", 10)
                .equals("stock_after", 2)
                .equals("reference_number", "SO-DASH-01")
                .equals("created_by_name", "Andi Wijaya")
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn missing_routes_render_the_inertia_error_page(app: Application) {
    app.get("/does-not-exist")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error")
        .equals("error.status", 404);
}
