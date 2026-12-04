use app::actions::stock::{self, StockOutInput};
use app::models::{Category, Product, ProductStatus, StockMovement, StockMovementType, User};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::Dates;

#[laravel::test]
async fn guests_cannot_access_stock_out_routes(app: Application) {
    app.get("/stock-out").await.assert_redirect_to("/login");
    app.post("/stock-out").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn authenticated_users_can_view_stock_out_with_active_products_and_outgoing_history(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = create!(Category::factory() { name: "Electronics" }).await?;

    let active_product = create!(Product::factory() {
        category: &category,
        sku: "ACT-OUT-001",
        name: "Thermal Label",
        unit: "roll",
        current_stock: 20,
        minimum_stock: 5,
        status: ProductStatus::Active,
    })
    .await?;

    create!(Product::factory() {
        category: &category,
        sku: "INA-OUT-001",
        name: "Obsolete Reader",
        current_stock: 15,
        status: ProductStatus::Inactive,
    })
    .await?;

    create!(StockMovement::factory() {
        product: &active_product,
        creator: &user,
        kind: StockMovementType::In,
        quantity: 25,
        stock_before: 0,
        stock_after: 25,
        reference_number: Some("PO-IN-01".to_owned()),
    })
    .await?;

    create!(StockMovement::factory().outgoing() {
        product: &active_product,
        creator: &user,
        quantity: 5,
        stock_before: 25,
        stock_after: 20,
        reference_number: Some("SO-OUT-01".to_owned()),
    })
    .await?;

    app.get("/stock-out")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("stock/Out")
        .has_count("products", 1)
        .first("products", |row| {
            row.equals("sku", "ACT-OUT-001")
                .equals("current_stock", 20)
                .equals("minimum_stock", 5)
                .etc()
        })
        .has_count("recent_movements", 1)
        .first("recent_movements", |row| {
            row.equals("product_sku", "ACT-OUT-001")
                .equals("quantity", 5)
                .equals("stock_before", 25)
                .equals("stock_after", 20)
                .equals("reference_number", "SO-OUT-01")
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_record_stock_out_down_to_zero(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = create!(Product::factory() {
        sku: "OUT-100",
        name: "Packaging Tape",
        unit: "roll",
        current_stock: 25,
        status: ProductStatus::Active,
    })
    .await?;

    let product_id = product.id.to_string();

    app.post("/stock-out")
        .acting_as(&user)
        .from("/stock-out")
        .form([
            ("product_id", product_id.as_str()),
            ("quantity", "10"),
            ("reference_number", "SO-2026-001"),
            ("notes", "Issued to warehouse packing team"),
        ])
        .await
        .assert_redirect_to("/stock-out");

    app.assert_database_has(
        "products",
        json!({
            "id": product.id,
            "current_stock": 15,
        }),
    )
    .await;

    app.assert_database_has(
        "stock_movements",
        json!({
            "product_id": product.id,
            "created_by": user.id,
            "type": "out",
            "quantity": 10,
            "stock_before": 25,
            "stock_after": 15,
            "reference_number": "SO-2026-001",
            "notes": "Issued to warehouse packing team",
        }),
    )
    .await;

    app.post("/stock-out")
        .acting_as(&user)
        .from("/stock-out")
        .form([
            ("product_id", product_id.as_str()),
            ("quantity", "15"),
            ("reference_number", "SO-2026-002"),
        ])
        .await
        .assert_redirect_to("/stock-out");

    app.assert_database_has(
        "products",
        json!({
            "id": product.id,
            "current_stock": 0,
        }),
    )
    .await;

    app.assert_database_has(
        "stock_movements",
        json!({
            "product_id": product.id,
            "created_by": user.id,
            "type": "out",
            "quantity": 15,
            "stock_before": 15,
            "stock_after": 0,
            "reference_number": "SO-2026-002",
        }),
    )
    .await;

    app.assert_database_count("stock_movements", 2).await;

    Ok(())
}

#[laravel::test]
async fn stock_out_rejects_quantity_exceeding_available_stock(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let low_product = create!(Product::factory() {
        current_stock: 5,
        status: ProductStatus::Active,
    })
    .await?;
    let empty_product = create!(Product::factory() {
        current_stock: 0,
        status: ProductStatus::Active,
    })
    .await?;

    let low_id = low_product.id.to_string();
    let empty_id = empty_product.id.to_string();

    app.post("/stock-out")
        .acting_as(&user)
        .from("/stock-out")
        .form([("product_id", low_id.as_str()), ("quantity", "6")])
        .await
        .assert_redirect_back_with_errors(&["quantity"]);

    app.post("/stock-out")
        .acting_as(&user)
        .from("/stock-out")
        .form([("product_id", empty_id.as_str()), ("quantity", "1")])
        .await
        .assert_redirect_back_with_errors(&["quantity"]);

    app.assert_database_has("products", json!({ "id": low_product.id, "current_stock": 5 }))
        .await;
    app.assert_database_has("products", json!({ "id": empty_product.id, "current_stock": 0 }))
        .await;
    app.assert_database_count("stock_movements", 0).await;

    Ok(())
}

#[laravel::test]
async fn stock_out_preserves_selected_transaction_date(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = create!(Product::factory() {
        current_stock: 15,
        status: ProductStatus::Active,
    })
    .await?;

    let product_id = product.id.to_string();

    app.post("/stock-out")
        .acting_as(&user)
        .from("/stock-out")
        .form([
            ("product_id", product_id.as_str()),
            ("quantity", "4"),
            ("transaction_date", "2026-11-18"),
        ])
        .await
        .assert_redirect_to("/stock-out");

    let movement = StockMovement::query()
        .filter(StockMovement::product_id.eq(product.id))
        .first_or_fail()
        .await?;

    assert_eq!(movement.created_at.format("%Y-%m-%d"), "2026-11-18");
    assert_eq!(movement.stock_before, 15);
    assert_eq!(movement.stock_after, 11);

    Ok(())
}

#[laravel::test]
async fn stock_out_validation_rejects_invalid_inputs_and_inactive_products(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let active = create!(Product::factory() {
        current_stock: 12,
        status: ProductStatus::Active,
    })
    .await?;
    let inactive = create!(Product::factory() {
        current_stock: 10,
        status: ProductStatus::Inactive,
    })
    .await?;

    let active_id = active.id.to_string();
    let inactive_id = inactive.id.to_string();

    app.post("/stock-out")
        .acting_as(&user)
        .from("/stock-out")
        .form([
            ("product_id", active_id.as_str()),
            ("quantity", "0"),
            ("transaction_date", "2026-02-30"),
        ])
        .await
        .assert_redirect_back_with_errors(&["quantity", "transaction_date"]);

    app.post("/stock-out")
        .acting_as(&user)
        .from("/stock-out")
        .form([("product_id", "999999"), ("quantity", "-2")])
        .await
        .assert_redirect_back_with_errors(&["product_id", "quantity"]);

    app.post("/stock-out")
        .acting_as(&user)
        .from("/stock-out")
        .form([("product_id", inactive_id.as_str()), ("quantity", "5")])
        .await
        .assert_redirect_back_with_errors(&["product_id"]);

    app.assert_database_has("products", json!({ "id": active.id, "current_stock": 12 }))
        .await;
    app.assert_database_has("products", json!({ "id": inactive.id, "current_stock": 10 }))
        .await;
    app.assert_database_count("stock_movements", 0).await;

    Ok(())
}

#[laravel::test]
async fn concurrent_stock_out_actions_prevent_overselling_and_negative_stock(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = create!(Product::factory() {
        current_stock: 10,
        status: ProductStatus::Active,
    })
    .await?;

    let (first, second) = tokio::join!(
        stock::record_out(
            &user,
            StockOutInput {
                product_id: product.id,
                quantity: 7,
                reference_number: Some("CONC-OUT-1".to_owned()),
                notes: None,
                occurred_at: laravel::now().timestamp(),
            },
        ),
        stock::record_out(
            &user,
            StockOutInput {
                product_id: product.id,
                quantity: 7,
                reference_number: Some("CONC-OUT-2".to_owned()),
                notes: None,
                occurred_at: laravel::now().timestamp(),
            },
        ),
    );

    let succeeded_count = usize::from(first.is_ok()) + usize::from(second.is_ok());
    assert_eq!(succeeded_count, 1);

    let refreshed = Product::find_or_fail(product.id).await?;
    assert_eq!(refreshed.current_stock, 3);

    let movements = StockMovement::query()
        .filter(StockMovement::product_id.eq(product.id))
        .get()
        .await?;
    assert_eq!(movements.len(), 1);
    assert_eq!(movements[0].stock_before, 10);
    assert_eq!(movements[0].stock_after, 3);

    Ok(())
}
