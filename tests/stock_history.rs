use app::models::{Category, Product, ProductStatus, StockMovement, StockMovementType, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil;

#[laravel::test]
async fn guests_cannot_access_stock_history(app: Application) {
    app.get("/stock-history").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn authenticated_users_can_view_and_filter_stock_history(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        name: "Siti Rahma",
        email: "siti@stocklite.test",
    })
    .await?;
    let category = create!(Category::factory() { name: "Warehouse" }).await?;

    let scanner = create!(Product::factory() {
        category: &category,
        sku: "SCN-100",
        name: "Thermal Scanner",
        unit: "pcs",
        current_stock: 14,
        status: ProductStatus::Active,
    })
    .await?;

    let label = create!(Product::factory() {
        category: &category,
        sku: "LBL-200",
        name: "Barcode Label",
        unit: "roll",
        current_stock: 30,
        status: ProductStatus::Active,
    })
    .await?;

    let ts_nov_01 = civil::date(2026, 11, 1).at(8, 0, 0, 0).in_tz("UTC")?.timestamp();
    let ts_nov_10_end = civil::date(2026, 11, 10).at(23, 59, 59, 0).in_tz("UTC")?.timestamp();
    let ts_nov_20 = civil::date(2026, 11, 20).at(10, 15, 0, 0).in_tz("UTC")?.timestamp();

    create!(StockMovement::factory() {
        product: &scanner,
        creator: &user,
        kind: StockMovementType::In,
        quantity: 20,
        stock_before: 0,
        stock_after: 20,
        reference_number: Some("PO-EARLY-01".to_owned()),
        notes: Some("Initial vendor shipment".to_owned()),
        created_at: ts_nov_01,
    })
    .await?;

    create!(StockMovement::factory().outgoing() {
        product: &scanner,
        creator: &user,
        quantity: 6,
        stock_before: 20,
        stock_after: 14,
        reference_number: Some("SO-SPECIAL-02".to_owned()),
        notes: Some("Damaged packaging replacement".to_owned()),
        created_at: ts_nov_10_end,
    })
    .await?;

    create!(StockMovement::factory() {
        product: &label,
        creator: &user,
        kind: StockMovementType::In,
        quantity: 30,
        stock_before: 0,
        stock_after: 30,
        reference_number: Some("PO-LATEST-03".to_owned()),
        notes: Some("Restocked roll supply".to_owned()),
        created_at: ts_nov_20,
    })
    .await?;

    // Default listing is sorted latest-first.
    app.get("/stock-history")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("stock/History")
        .has_count("movements.data", 3)
        .has_count("products", 2)
        .first("movements.data", |row| {
            row.equals("product_sku", "LBL-200")
                .equals("kind", "in")
                .equals("quantity", 30)
                .equals("stock_before", 0)
                .equals("stock_after", 30)
                .equals("created_by_name", "Siti Rahma")
                .equals("reference_number", "PO-LATEST-03")
                .etc()
        });

    // Search matches product SKU, reference number, and notes.
    app.get("/stock-history?search=SCN-100")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("movements.data", 2);

    app.get("/stock-history?search=Damaged")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("movements.data", 1)
        .first("movements.data", |row| {
            row.equals("reference_number", "SO-SPECIAL-02").etc()
        });

    // Filter by product_id + movement_type.
    app.get(format!("/stock-history?product_id={}&movement_type=out", scanner.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("movements.data", 1)
        .first("movements.data", |row| {
            row.equals("kind", "out")
                .equals("stock_before", 20)
                .equals("stock_after", 14)
                .etc()
        });

    // Date range includes 23:59:59 UTC on date_to and excludes outside dates.
    app.get("/stock-history?date_from=2026-11-10&date_to=2026-11-10")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("movements.data", 1)
        .first("movements.data", |row| {
            row.equals("reference_number", "SO-SPECIAL-02").etc()
        });

    Ok(())
}

#[laravel::test]
async fn stock_history_paginates_results_preserving_filters(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = create!(Product::factory() {
        sku: "PAG-001",
        name: "Paginated Item",
        current_stock: 170,
        status: ProductStatus::Active,
    })
    .await?;

    let base_day = civil::date(2026, 11, 1);
    for idx in 0..17_i8 {
        let occurred_at = base_day.at(10, idx, 0, 0).in_tz("UTC")?.timestamp();

        let step = i64::from(idx);
        create!(StockMovement::factory() {
            product: &product,
            creator: &user,
            kind: StockMovementType::In,
            quantity: 10,
            stock_before: step * 10,
            stock_after: (step + 1) * 10,
            reference_number: Some(format!("PO-PAG-{idx:02}")),
            created_at: occurred_at,
        })
        .await?;
    }

    create!(StockMovement::factory().outgoing() {
        product: &product,
        creator: &user,
        quantity: 5,
        stock_before: 170,
        stock_after: 165,
        reference_number: Some("SO-EXCLUDED".to_owned()),
    })
    .await?;

    app.get("/stock-history?movement_type=in")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("movements.total", 17)
        .has_count("movements.data", 15)
        .first("movements.data", |row| {
            row.equals("reference_number", "PO-PAG-16").etc()
        });

    app.get("/stock-history?movement_type=in&page=2")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filters.movement_type", "in")
        .equals("movements.current_page", 2)
        .has_count("movements.data", 2)
        .first("movements.data", |row| {
            row.equals("reference_number", "PO-PAG-01").etc()
        });

    Ok(())
}
