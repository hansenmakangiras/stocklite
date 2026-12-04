use app::actions::stock::{self, StockInInput};
use app::models::{Category, Product, ProductStatus, StockMovement, StockMovementType, User};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::Dates;

#[laravel::test]
async fn guests_cannot_access_stock_in_routes(app: Application) {
    app.get("/stock-in").await.assert_redirect_to("/login");
    app.post("/stock-in").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn authenticated_users_can_view_stock_in_with_active_products_only(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = create!(Category::factory() { name: "Electronics" }).await?;

    let active_product = create!(Product::factory() {
        category: &category,
        sku: "ACT-001",
        name: "Active Scanner",
        unit: "pcs",
        current_stock: 12,
        status: ProductStatus::Active,
    })
    .await?;

    create!(Product::factory() {
        category: &category,
        sku: "INA-001",
        name: "Retired Printer",
        status: ProductStatus::Inactive,
    })
    .await?;

    create!(StockMovement::factory() {
        product: &active_product,
        creator: &user,
        kind: StockMovementType::In,
        quantity: 12,
        stock_before: 0,
        stock_after: 12,
        reference_number: Some("PO-INIT-01".to_owned()),
    })
    .await?;

    app.get("/stock-in")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("stock/In")
        .has_count("products", 1)
        .first("products", |row| {
            row.equals("sku", "ACT-001").equals("current_stock", 12).etc()
        })
        .has_count("recent_movements", 1)
        .first("recent_movements", |row| {
            row.equals("product_sku", "ACT-001")
                .equals("quantity", 12)
                .equals("stock_before", 0)
                .equals("stock_after", 12)
                .equals("reference_number", "PO-INIT-01")
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_record_stock_in_and_accumulate_balances(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = create!(Product::factory() {
        sku: "ITEM-100",
        name: "USB Cable",
        unit: "pcs",
        current_stock: 0,
        status: ProductStatus::Active,
    })
    .await?;

    let product_id = product.id.to_string();

    app.post("/stock-in")
        .acting_as(&user)
        .from("/stock-in")
        .form([
            ("product_id", product_id.as_str()),
            ("quantity", "10"),
            ("reference_number", "PO-2026-001"),
            ("notes", "Initial delivery batch"),
        ])
        .await
        .assert_redirect_to("/stock-in");

    app.assert_database_has(
        "products",
        json!({
            "id": product.id,
            "current_stock": 10,
        }),
    )
    .await;

    app.assert_database_has(
        "stock_movements",
        json!({
            "product_id": product.id,
            "created_by": user.id,
            "type": "in",
            "quantity": 10,
            "stock_before": 0,
            "stock_after": 10,
            "reference_number": "PO-2026-001",
            "notes": "Initial delivery batch",
        }),
    )
    .await;

    app.post("/stock-in")
        .acting_as(&user)
        .from("/stock-in")
        .form([
            ("product_id", product_id.as_str()),
            ("quantity", "15"),
            ("reference_number", "PO-2026-002"),
        ])
        .await
        .assert_redirect_to("/stock-in");

    app.assert_database_has(
        "products",
        json!({
            "id": product.id,
            "current_stock": 25,
        }),
    )
    .await;

    app.assert_database_has(
        "stock_movements",
        json!({
            "product_id": product.id,
            "created_by": user.id,
            "type": "in",
            "quantity": 15,
            "stock_before": 10,
            "stock_after": 25,
            "reference_number": "PO-2026-002",
        }),
    )
    .await;

    app.assert_database_count("stock_movements", 2).await;

    Ok(())
}

#[laravel::test]
async fn stock_in_preserves_selected_transaction_date(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = create!(Product::factory() {
        current_stock: 5,
        status: ProductStatus::Active,
    })
    .await?;

    let product_id = product.id.to_string();

    app.post("/stock-in")
        .acting_as(&user)
        .from("/stock-in")
        .form([
            ("product_id", product_id.as_str()),
            ("quantity", "7"),
            ("transaction_date", "2026-11-15"),
        ])
        .await
        .assert_redirect_to("/stock-in");

    let movement = StockMovement::query()
        .filter(StockMovement::product_id.eq(product.id))
        .first_or_fail()
        .await?;

    assert_eq!(movement.created_at.format("%Y-%m-%d"), "2026-11-15");
    assert_eq!(movement.stock_before, 5);
    assert_eq!(movement.stock_after, 12);

    Ok(())
}

#[laravel::test]
async fn stock_in_validation_rejects_invalid_inputs_and_inactive_products(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let active = create!(Product::factory() {
        current_stock: 5,
        status: ProductStatus::Active,
    })
    .await?;
    let inactive = create!(Product::factory() {
        current_stock: 4,
        status: ProductStatus::Inactive,
    })
    .await?;

    let active_id = active.id.to_string();
    let inactive_id = inactive.id.to_string();

    app.post("/stock-in")
        .acting_as(&user)
        .from("/stock-in")
        .form([
            ("product_id", active_id.as_str()),
            ("quantity", "0"),
            ("transaction_date", "2026-02-30"),
        ])
        .await
        .assert_redirect_back_with_errors(&["quantity", "transaction_date"]);

    app.post("/stock-in")
        .acting_as(&user)
        .from("/stock-in")
        .form([("product_id", "999999"), ("quantity", "-3")])
        .await
        .assert_redirect_back_with_errors(&["product_id", "quantity"]);

    app.post("/stock-in")
        .acting_as(&user)
        .from("/stock-in")
        .form([("product_id", inactive_id.as_str()), ("quantity", "10")])
        .await
        .assert_redirect_back_with_errors(&["product_id"]);

    app.assert_database_has("products", json!({ "id": active.id, "current_stock": 5 }))
        .await;
    app.assert_database_has("products", json!({ "id": inactive.id, "current_stock": 4 }))
        .await;
    app.assert_database_count("stock_movements", 0).await;

    Ok(())
}

#[laravel::test]
async fn concurrent_stock_in_actions_preserve_consistent_ledger_totals(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = create!(Product::factory() {
        current_stock: 0,
        status: ProductStatus::Active,
    })
    .await?;

    let (first, second) = tokio::join!(
        stock::record_in(
            &user,
            StockInInput {
                product_id: product.id,
                quantity: 5,
                reference_number: Some("CONC-1".to_owned()),
                notes: None,
                occurred_at: laravel::now().timestamp(),
            },
        ),
        stock::record_in(
            &user,
            StockInInput {
                product_id: product.id,
                quantity: 3,
                reference_number: Some("CONC-2".to_owned()),
                notes: None,
                occurred_at: laravel::now().timestamp(),
            },
        ),
    );

    let first = first?;
    let second = second?;

    let refreshed = Product::find_or_fail(product.id).await?;
    assert_eq!(refreshed.current_stock, 8);
    assert_eq!(first.stock_after - first.stock_before, 5);
    assert_eq!(second.stock_after - second.stock_before, 3);

    let mut movements = StockMovement::query()
        .filter(StockMovement::product_id.eq(product.id))
        .order_by(StockMovement::id)
        .get()
        .await?;

    assert_eq!(movements.len(), 2);
    let second_logged = movements.pop().unwrap();
    let first_logged = movements.pop().unwrap();
    assert_eq!(first_logged.stock_before, 0);
    assert_eq!(first_logged.stock_after, second_logged.stock_before);
    assert_eq!(second_logged.stock_after, 8);

    Ok(())
}
