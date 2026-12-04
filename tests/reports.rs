use app::models::{Category, Product, ProductStatus, StockMovement, StockMovementType, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil;

#[laravel::test]
async fn guests_cannot_access_reports_or_exports(app: Application) {
    app.get("/reports").await.assert_redirect_to("/login");
    app.get("/reports/export").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn reports_render_summary_and_low_stock_with_category_filters(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let electronics = create!(Category::factory() { name: "Electronics" }).await?;
    let packaging = create!(Category::factory() { name: "Packaging" }).await?;

    create!(Product::factory() {
        category: &electronics,
        sku: "ELEC-LOW",
        name: "Handheld Scanner",
        unit: "pcs",
        current_stock: 2,
        minimum_stock: 5,
        status: ProductStatus::Active,
    })
    .await?;

    create!(Product::factory() {
        category: &electronics,
        sku: "ELEC-OK",
        name: "Receipt Printer",
        unit: "pcs",
        current_stock: 20,
        minimum_stock: 5,
        status: ProductStatus::Active,
    })
    .await?;

    create!(Product::factory() {
        category: &packaging,
        sku: "PACK-EDGE",
        name: "Thermal Roll",
        unit: "roll",
        current_stock: 5,
        minimum_stock: 5,
        status: ProductStatus::Active,
    })
    .await?;

    // Default stock summary report.
    app.get("/reports")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("reports/Index")
        .equals("filters.report", "summary")
        .equals("totals.total_skus", 3)
        .equals("totals.total_units", 27)
        .equals("totals.low_stock_skus", 2)
        .has_count("product_rows.data", 3);

    // Filtered by Electronics category.
    app.get(format!("/reports?report=summary&category_id={}", electronics.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("totals.total_skus", 2)
        .equals("totals.total_units", 22)
        .equals("totals.low_stock_skus", 1)
        .has_count("product_rows.data", 2);

    // Low stock report sorted by lowest current_stock first and including exact minimum_stock threshold.
    app.get("/reports?report=low_stock")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filters.report", "low_stock")
        .equals("totals.total_skus", 2)
        .equals("totals.total_units", 7)
        .equals("totals.low_stock_skus", 2)
        .has_count("product_rows.data", 2)
        .first("product_rows.data", |row| {
            row.equals("sku", "ELEC-LOW")
                .equals("deficit", 3)
                .equals("is_low_stock", true)
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn reports_render_stock_in_and_stock_out_with_category_and_date_filters(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        name: "Dewi Lestari",
    })
    .await?;
    let electronics = create!(Category::factory() { name: "Electronics" }).await?;
    let packaging = create!(Category::factory() { name: "Packaging" }).await?;
    let empty_category = create!(Category::factory() { name: "Unused" }).await?;

    let scanner = create!(Product::factory() {
        category: &electronics,
        sku: "ELEC-10",
        name: "Barcode Scanner",
        current_stock: 11,
    })
    .await?;

    let carton = create!(Product::factory() {
        category: &packaging,
        sku: "PACK-10",
        name: "Shipping Carton",
        current_stock: 40,
    })
    .await?;

    let ts_nov_05 = civil::date(2026, 11, 5).at(9, 0, 0, 0).in_tz("UTC")?.timestamp();
    let ts_nov_15 = civil::date(2026, 11, 15).at(16, 0, 0, 0).in_tz("UTC")?.timestamp();

    create!(StockMovement::factory() {
        product: &scanner,
        creator: &user,
        kind: StockMovementType::In,
        quantity: 15,
        stock_before: 0,
        stock_after: 15,
        reference_number: Some("PO-RPT-1".to_owned()),
        created_at: ts_nov_05,
    })
    .await?;

    create!(StockMovement::factory() {
        product: &carton,
        creator: &user,
        kind: StockMovementType::In,
        quantity: 40,
        stock_before: 0,
        stock_after: 40,
        reference_number: Some("PO-RPT-2".to_owned()),
        created_at: ts_nov_15,
    })
    .await?;

    create!(StockMovement::factory().outgoing() {
        product: &scanner,
        creator: &user,
        quantity: 4,
        stock_before: 15,
        stock_after: 11,
        reference_number: Some("SO-RPT-1".to_owned()),
        created_at: ts_nov_15,
    })
    .await?;

    // Stock In report filtered by date range.
    app.get("/reports?report=stock_in&date_from=2026-11-10&date_to=2026-11-20")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filters.report", "stock_in")
        .equals("totals.movement_count", 1)
        .equals("totals.movement_units", 40)
        .has_count("movement_rows.data", 1)
        .first("movement_rows.data", |row| {
            row.equals("product_sku", "PACK-10")
                .equals("category_name", "Packaging")
                .equals("created_by_name", "Dewi Lestari")
                .etc()
        });

    // Stock Out report filtered by Electronics category.
    app.get(format!("/reports?report=stock_out&category_id={}", electronics.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filters.report", "stock_out")
        .equals("totals.movement_count", 1)
        .equals("totals.movement_units", 4)
        .has_count("movement_rows.data", 1)
        .first("movement_rows.data", |row| {
            row.equals("product_sku", "ELEC-10")
                .equals("reference_number", "SO-RPT-1")
                .etc()
        });

    // Category with zero products yields clean zero totals without SQL IN () errors.
    app.get(format!("/reports?report=stock_in&category_id={}", empty_category.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("totals.movement_count", 0)
        .equals("totals.movement_units", 0)
        .has_count("movement_rows.data", 0);

    Ok(())
}

#[laravel::test]
async fn reports_export_streams_rfc4180_csv_for_all_report_kinds(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        name: "Budi Hartono",
    })
    .await?;
    let category = create!(Category::factory() {
        name: r#"Packaging, "Special""#,
    })
    .await?;

    let item = create!(Product::factory() {
        category: &category,
        sku: "CSV-001",
        name: r#"Label, 4"x6""#,
        unit: "roll",
        current_stock: 3,
        minimum_stock: 10,
        status: ProductStatus::Active,
    })
    .await?;

    let healthy_item = create!(Product::factory() {
        category: &category,
        sku: "CSV-002",
        name: "Standard Tape",
        unit: "roll",
        current_stock: 25,
        minimum_stock: 5,
        status: ProductStatus::Active,
    })
    .await?;

    let ts_in = civil::date(2026, 11, 12).at(10, 0, 0, 0).in_tz("UTC")?.timestamp();
    let ts_out = civil::date(2026, 11, 14).at(15, 0, 0, 0).in_tz("UTC")?.timestamp();

    create!(StockMovement::factory() {
        product: &item,
        creator: &user,
        kind: StockMovementType::In,
        quantity: 8,
        stock_before: 0,
        stock_after: 8,
        reference_number: Some("PO-CSV-1".to_owned()),
        notes: Some(r#"Batch, "Alpha""#.to_owned()),
        created_at: ts_in,
    })
    .await?;

    create!(StockMovement::factory().outgoing() {
        product: &item,
        creator: &user,
        quantity: 5,
        stock_before: 8,
        stock_after: 3,
        reference_number: Some("SO-CSV-1".to_owned()),
        notes: Some("Packed orders".to_owned()),
        created_at: ts_out,
    })
    .await?;

    let _ = healthy_item;

    // Summary export with RFC 4180 escaping for commas and double quotes.
    let summary_res = app.get("/reports/export?report=summary").acting_as(&user).await;
    summary_res.assert_ok();
    assert!(
        summary_res
            .header("content-type")
            .unwrap_or_default()
            .contains("text/csv")
    );
    assert!(
        summary_res
            .header("content-disposition")
            .unwrap_or_default()
            .contains("stocklite-stock-summary.csv")
    );
    let summary_csv = summary_res.text();
    assert!(summary_csv.starts_with("sku,name,category,unit,current_stock,minimum_stock,status,stock_health\n"));
    assert!(summary_csv.contains(r#"CSV-001,"Label, 4""x6""","Packaging, ""Special""",roll,3,10,active,low_stock"#));
    assert!(summary_csv.contains("CSV-002,Standard Tape"));

    // Low stock export excludes healthy SKUs and computes deficit.
    let low_stock_res = app.get("/reports/export?report=low_stock").acting_as(&user).await;
    low_stock_res.assert_ok();
    assert!(
        low_stock_res
            .header("content-disposition")
            .unwrap_or_default()
            .contains("stocklite-low-stock.csv")
    );
    let low_stock_csv = low_stock_res.text();
    assert!(low_stock_csv.starts_with("sku,name,category,unit,current_stock,minimum_stock,deficit,status\n"));
    assert!(low_stock_csv.contains(",3,10,7,active"));
    assert!(!low_stock_csv.contains("CSV-002"));

    // Stock In export respects date filter and escapes movement notes.
    let stock_in_res = app
        .get("/reports/export?report=stock_in&date_from=2026-11-12&date_to=2026-11-12")
        .acting_as(&user)
        .await;
    stock_in_res.assert_ok();
    assert!(
        stock_in_res
            .header("content-disposition")
            .unwrap_or_default()
            .contains("stocklite-stock-in-history.csv")
    );
    let stock_in_csv = stock_in_res.text();
    assert!(stock_in_csv.contains("2026-11-12 10:00:00,in,CSV-001"));
    assert!(stock_in_csv.contains(r#""Batch, ""Alpha""""#));
    assert!(!stock_in_csv.contains("SO-CSV-1"));

    // Stock Out export streams outgoing history.
    let stock_out_res = app
        .get(format!("/reports/export?report=stock_out&category_id={}", category.id))
        .acting_as(&user)
        .await;
    stock_out_res.assert_ok();
    assert!(
        stock_out_res
            .header("content-disposition")
            .unwrap_or_default()
            .contains("stocklite-stock-out-history.csv")
    );
    let stock_out_csv = stock_out_res.text();
    assert!(stock_out_csv.contains("2026-11-14 15:00:00,out,CSV-001"));
    assert!(stock_out_csv.contains("SO-CSV-1,Packed orders,Budi Hartono"));

    Ok(())
}
