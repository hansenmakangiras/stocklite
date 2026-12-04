use app::models::{Category, Product, StockMovement, StockMovementType, User};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn full_inventory_lifecycle_from_login_to_reports_and_logout(app: Application) -> laravel::Result<()> {
    create!(User::factory() {
        name: "Warehouse Lead",
        email: "lead@stocklite.test",
        password: "password123",
    })
    .await?;

    // 1. Authenticate using real session cookies.
    let login_res = app
        .post("/login")
        .form([("email", "lead@stocklite.test"), ("password", "password123")])
        .await;
    login_res.assert_redirect_to("/");

    // 2. Create a category.
    app.post("/categories")
        .with_cookies_from(&login_res)
        .form([("name", "Fulfillment"), ("description", "Packing & shipping tools")])
        .await
        .assert_redirect_to("/categories");

    let category = Category::query()
        .filter(Category::name.eq("Fulfillment"))
        .first_or_fail()
        .await?;

    // 3. Create a product (attempting to inject current_stock=500 must be ignored -> starts at 0).
    let category_id = category.id.to_string();
    app.post("/products")
        .with_cookies_from(&login_res)
        .form([
            ("category_id", category_id.as_str()),
            ("sku", "ful-001"),
            ("name", "Handheld Tape Gun"),
            ("unit", "pcs"),
            ("minimum_stock", "10"),
            ("current_stock", "500"),
            ("status", "active"),
        ])
        .await
        .assert_redirect_to("/products");

    let product = Product::query()
        .filter(Product::sku.eq("FUL-001"))
        .first_or_fail()
        .await?;
    assert_eq!(product.current_stock, 0);

    // 4. Record Stock In (+25) and Stock Out (-18) leaving 7 (< minimum_stock 10).
    let product_id = product.id.to_string();
    app.post("/stock-in")
        .with_cookies_from(&login_res)
        .form([
            ("product_id", product_id.as_str()),
            ("quantity", "25"),
            ("reference_number", "PO-E2E-01"),
            ("notes", "Vendor receipt"),
        ])
        .await
        .assert_redirect_to("/stock-in");

    app.post("/stock-out")
        .with_cookies_from(&login_res)
        .form([
            ("product_id", product_id.as_str()),
            ("quantity", "18"),
            ("reference_number", "SO-E2E-01"),
            ("notes", "Issued to lane 3"),
        ])
        .await
        .assert_redirect_to("/stock-out");

    // 5. Dashboard shows live aggregated metrics and low-stock alert.
    app.get("/")
        .with_cookies_from(&login_res)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("stats.total_products", 1)
        .equals("stats.total_categories", 1)
        .equals("stats.total_stock_units", 7)
        .equals("stats.low_stock_count", 1)
        .has_count("recent_stock_in", 1)
        .has_count("recent_stock_out", 1);

    // 6. Stock History lists both immutable ledger rows in descending order.
    app.get("/stock-history?search=FUL-001")
        .with_cookies_from(&login_res)
        .await
        .assert_ok()
        .assert_inertia()
        .component("stock/History")
        .equals("movements.total", 2)
        .first("movements.data", |row| {
            row.equals("kind", "out")
                .equals("stock_before", 25)
                .equals("stock_after", 7)
                .equals("created_by_name", "Warehouse Lead")
                .etc()
        });

    // 7. Low Stock Report & CSV Export reflect deficit of 3.
    app.get("/reports?report=low_stock")
        .with_cookies_from(&login_res)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("totals.total_skus", 1)
        .first("product_rows.data", |row| {
            row.equals("sku", "FUL-001").equals("deficit", 3).etc()
        });

    let export_res = app
        .get("/reports/export?report=low_stock")
        .with_cookies_from(&login_res)
        .await;
    export_res.assert_ok();
    assert!(
        export_res
            .text()
            .contains("FUL-001,Handheld Tape Gun,Fulfillment,pcs,7,10,3,active")
    );

    // 8. Category with products and Product with movements cannot be deleted.
    app.delete(format!("/categories/{}", category.id))
        .with_cookies_from(&login_res)
        .await
        .assert_redirect_to("/categories");
    app.assert_model_exists(&category).await;

    app.delete(format!("/products/{}", product.id))
        .with_cookies_from(&login_res)
        .await
        .assert_redirect_to("/products");
    app.assert_model_exists(&product).await;

    // 9. Deactivate product -> subsequent Stock In & Stock Out are rejected.
    app.put(format!("/products/{}", product.id))
        .with_cookies_from(&login_res)
        .form([
            ("category_id", category_id.as_str()),
            ("sku", "FUL-001"),
            ("name", "Handheld Tape Gun"),
            ("unit", "pcs"),
            ("minimum_stock", "10"),
            ("status", "inactive"),
        ])
        .await
        .assert_redirect_to("/products");

    app.post("/stock-in")
        .with_cookies_from(&login_res)
        .from("/stock-in")
        .form([("product_id", product_id.as_str()), ("quantity", "5")])
        .await
        .assert_redirect_back_with_errors(&["product_id"]);

    app.post("/stock-out")
        .with_cookies_from(&login_res)
        .from("/stock-out")
        .form([("product_id", product_id.as_str()), ("quantity", "2")])
        .await
        .assert_redirect_back_with_errors(&["product_id"]);

    // 10. Logout invalidates the session for subsequent requests.
    let logout_res = app.post("/logout").with_cookies_from(&login_res).await;
    logout_res.assert_redirect_to("/login").assert_guest();

    app.get("/")
        .with_cookies_from(&logout_res)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn database_seeder_is_idempotent_and_maintains_consistent_ledger(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    app.seed(app::seeders::database).await;

    let categories_count = Category::query().count().await?;
    let products = Product::query().get().await?;
    let movements = StockMovement::query().get().await?;

    assert_eq!(categories_count, 3);
    assert_eq!(products.len(), 6);
    assert_eq!(movements.len(), 9);

    for product in products {
        let mut net_balance: i64 = 0;
        for movement in movements.iter().filter(|m| m.product_id == product.id) {
            match movement.kind {
                StockMovementType::In => net_balance += movement.quantity,
                StockMovementType::Out => net_balance -= movement.quantity,
            }
        }
        assert_eq!(
            product.current_stock, net_balance,
            "seeded balance mismatch for SKU {}",
            product.sku
        );
    }

    Ok(())
}
