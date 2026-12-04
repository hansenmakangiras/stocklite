use app::models::{Category, Product, ProductStatus, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_access_product_routes(app: Application) {
    app.get("/products").await.assert_redirect_to("/login");
    app.get("/products/create").await.assert_redirect_to("/login");
    app.post("/products").await.assert_redirect_to("/login");
    app.get("/products/1/edit").await.assert_redirect_to("/login");
    app.put("/products/1").await.assert_redirect_to("/login");
    app.delete("/products/1").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn authenticated_users_can_view_and_filter_products(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let electronics = create!(Category::factory() { name: "Electronics" }).await?;
    let stationery = create!(Category::factory() { name: "Stationery" }).await?;

    create!(Product::factory() {
        category: &electronics,
        sku: "ELEC-001",
        name: "Barcode Scanner",
        minimum_stock: 5,
        current_stock: 2,
        status: ProductStatus::Active,
    })
    .await?;

    create!(Product::factory() {
        category: &stationery,
        sku: "STAT-001",
        name: "Thermal Paper",
        minimum_stock: 10,
        current_stock: 25,
        status: ProductStatus::Inactive,
    })
    .await?;

    app.get("/products")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("products/Index")
        .has_count("products.data", 2)
        .first("products.data", |row| {
            row.equals("sku", "ELEC-001")
                .equals("category_name", "Electronics")
                .equals("is_low_stock", true)
                .etc()
        });

    app.get(format!(
        "/products?search=Thermal&category_id={}&status=inactive",
        stationery.id
    ))
    .acting_as(&user)
    .await
    .assert_ok()
    .assert_inertia()
    .component("products/Index")
    .has_count("products.data", 1)
    .first("products.data", |row| {
        row.equals("sku", "STAT-001").equals("is_low_stock", false).etc()
    });

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_create_product_and_cannot_mass_assign_current_stock(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = create!(Category::factory() { name: "Electronics" }).await?;

    app.get("/products/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("products/Create")
        .has_count("categories", 1);

    let category_id = category.id.to_string();

    app.post("/products")
        .acting_as(&user)
        .form([
            ("category_id", category_id.as_str()),
            ("sku", "elec-100"),
            ("name", "Label Printer"),
            ("unit", "pcs"),
            ("minimum_stock", "3"),
            ("current_stock", "999"),
            ("description", "USB thermal printer"),
            ("status", "active"),
        ])
        .await
        .assert_redirect_to("/products");

    app.assert_database_has(
        "products",
        json!({
            "category_id": category.id,
            "sku": "ELEC-100",
            "name": "Label Printer",
            "unit": "pcs",
            "current_stock": 0,
            "minimum_stock": 3,
            "status": "active",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn product_validation_rejects_duplicate_sku_invalid_category_and_negative_minimum_stock(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = create!(Category::factory() { name: "Hardware" }).await?;
    create!(Product::factory() {
        category: &category,
        sku: "HARD-001",
    })
    .await?;

    let category_id = category.id.to_string();

    app.post("/products")
        .acting_as(&user)
        .from("/products/create")
        .form([
            ("category_id", category_id.as_str()),
            ("sku", "HARD-001"),
            ("name", "Duplicate SKU Item"),
            ("unit", "pcs"),
            ("minimum_stock", "2"),
            ("status", "active"),
        ])
        .await
        .assert_redirect_back_with_errors(&["sku"]);

    app.post("/products")
        .acting_as(&user)
        .from("/products/create")
        .form([
            ("category_id", "999999"),
            ("sku", "HARD-002"),
            ("name", "Invalid Category Item"),
            ("unit", "pcs"),
            ("minimum_stock", "-1"),
            ("status", "active"),
        ])
        .await
        .assert_redirect_back_with_errors(&["category_id", "minimum_stock"]);

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_update_a_product_preserving_current_stock(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = create!(Category::factory() { name: "Peripherals" }).await?;
    let product = create!(Product::factory() {
        category: &category,
        sku: "PER-001",
        name: "Mouse",
        current_stock: 15,
        minimum_stock: 5,
    })
    .await?;
    create!(Product::factory() {
        category: &category,
        sku: "PER-002",
        name: "Keyboard",
    })
    .await?;

    app.get(format!("/products/{}/edit", product.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("products/Edit")
        .equals("product.sku", "PER-001");

    let category_id = category.id.to_string();

    app.put(format!("/products/{}", product.id))
        .acting_as(&user)
        .form([
            ("category_id", category_id.as_str()),
            ("sku", "per-001"),
            ("name", "Wireless Mouse"),
            ("unit", "box"),
            ("minimum_stock", "8"),
            ("current_stock", "500"),
            ("description", "Updated mouse"),
            ("status", "inactive"),
        ])
        .await
        .assert_redirect_to("/products");

    app.assert_database_has(
        "products",
        json!({
            "id": product.id,
            "sku": "PER-001",
            "name": "Wireless Mouse",
            "unit": "box",
            "current_stock": 15,
            "minimum_stock": 8,
            "status": "inactive",
        }),
    )
    .await;

    app.put(format!("/products/{}", product.id))
        .acting_as(&user)
        .from(&format!("/products/{}/edit", product.id))
        .form([
            ("category_id", category_id.as_str()),
            ("sku", "PER-002"),
            ("name", "Wireless Mouse"),
            ("unit", "box"),
            ("minimum_stock", "8"),
            ("status", "active"),
        ])
        .await
        .assert_redirect_back_with_errors(&["sku"]);

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_delete_a_product(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = Product::factory().create().await?;

    app.delete(format!("/products/{}", product.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/products");

    app.assert_model_missing(&product).await;

    Ok(())
}

#[laravel::test]
async fn products_with_stock_movement_history_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = create!(Product::factory() {
        current_stock: 10,
    })
    .await?;

    create!(app::models::StockMovement::factory() {
        product: &product,
        creator: &user,
        quantity: 10,
        stock_before: 0,
        stock_after: 10,
    })
    .await?;

    app.get("/products")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("products/Index")
        .first("products.data", |row| row.equals("has_movements", true).etc());

    app.delete(format!("/products/{}", product.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/products");

    app.assert_model_exists(&product).await;

    Ok(())
}
