use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Timestamp, civil};
use serde::Serialize;
use serde_json::json;

use crate::actions::stock::{self, StockOutInput};
use crate::models::{Product, ProductStatus, StockMovement, StockMovementType, User};

#[derive(Serialize)]
struct StockProductOption {
    id: u64,
    sku: String,
    name: String,
    unit: String,
    current_stock: i64,
    minimum_stock: i64,
}

#[derive(Serialize)]
struct StockMovementRow {
    id: u64,
    product_id: u64,
    product_sku: String,
    product_name: String,
    product_unit: String,
    quantity: i64,
    stock_before: i64,
    stock_after: i64,
    reference_number: Option<String>,
    notes: Option<String>,
    created_by_name: String,
    created_at: Timestamp,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreStockOut {
    #[validate(required, exists(Product::id))]
    pub product_id: u64,
    #[validate(required, min_value(1))]
    pub quantity: i64,
    #[validate(max_length(100))]
    pub reference_number: Option<String>,
    #[validate(max_length(2000))]
    pub notes: Option<String>,
    #[validate(date)]
    pub transaction_date: Option<civil::Date>,
}

pub async fn create() -> laravel::Result<Page> {
    head::merge(Head::new().title("Stock Out"));

    let products = Product::query()
        .filter(Product::status.eq(ProductStatus::Active))
        .order_by(Product::name)
        .order_by(Product::id)
        .get()
        .await?
        .into_iter()
        .map(|product| StockProductOption {
            id: product.id,
            sku: product.sku,
            name: product.name,
            unit: product.unit,
            current_stock: product.current_stock,
            minimum_stock: product.minimum_stock,
        })
        .collect::<Vec<_>>();

    let recent_movements = StockMovement::query()
        .with((StockMovement::product, StockMovement::creator))
        .filter(StockMovement::kind.eq(StockMovementType::Out))
        .order_by(StockMovement::created_at.desc())
        .order_by(StockMovement::id.desc())
        .limit(10)
        .get()
        .await?
        .into_iter()
        .map(|movement| StockMovementRow {
            id: movement.id,
            product_id: movement.product_id,
            product_sku: movement.product.sku.clone(),
            product_name: movement.product.name.clone(),
            product_unit: movement.product.unit.clone(),
            quantity: movement.quantity,
            stock_before: movement.stock_before,
            stock_after: movement.stock_after,
            reference_number: movement.reference_number,
            notes: movement.notes,
            created_by_name: movement.creator.name.clone(),
            created_at: movement.created_at,
        })
        .collect::<Vec<_>>();

    let default_date = laravel::now().format("%Y-%m-%d");

    Ok(inertia::render(
        "stock/Out",
        props! {
            products,
            recent_movements,
            default_date,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreStockOut>,
) -> laravel::Result<Redirect> {
    let occurred_at = stock::resolve_occurred_at(input.transaction_date)?;

    let movement = stock::record_out(
        &user,
        StockOutInput {
            product_id: input.product_id,
            quantity: input.quantity,
            reference_number: input.reference_number,
            notes: input.notes,
            occurred_at,
        },
    )
    .await?;

    let product = Product::find_or_fail(movement.product_id).await?;

    inertia::flash(
        "toast",
        json!({
            "type": "success",
            "message": format!(
                "Stock out recorded for {} (-{} {}). Remaining stock: {} {}.",
                product.sku,
                movement.quantity,
                product.unit,
                movement.stock_after,
                product.unit
            ),
        }),
    )?;

    Ok(redirect!(create))
}
