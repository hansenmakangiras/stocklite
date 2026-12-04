use laravel::db::{self, col};
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Category, Product, ProductStatus, StockMovement, StockMovementType};

#[derive(Serialize)]
struct DashboardStats {
    total_products: u64,
    active_products: u64,
    total_categories: u64,
    total_stock_units: i64,
    low_stock_count: u64,
}

#[derive(Serialize)]
struct RecentMovementItem {
    id: u64,
    product_sku: String,
    product_name: String,
    product_unit: String,
    quantity: i64,
    stock_before: i64,
    stock_after: i64,
    reference_number: Option<String>,
    created_by_name: String,
    created_at: Timestamp,
}

#[derive(Serialize)]
struct LowStockProductItem {
    id: u64,
    sku: String,
    name: String,
    category_name: String,
    unit: String,
    current_stock: i64,
    minimum_stock: i64,
}

#[laravel::auth::page(home)]
pub async fn show() -> laravel::Result<Page> {
    head::merge(Head::new().title("Dashboard"));

    let total_products = Product::query().count().await?;
    let active_products = Product::query()
        .filter(Product::status.eq(ProductStatus::Active))
        .count()
        .await?;
    let total_categories = Category::query().count().await?;
    let total_stock_units = db::table("products").sum::<i64>("current_stock").await?.unwrap_or(0);
    let low_stock_count = Product::query()
        .filter(col("current_stock").le(col("minimum_stock")))
        .count()
        .await?;

    let stats = DashboardStats {
        total_products,
        active_products,
        total_categories,
        total_stock_units,
        low_stock_count,
    };

    let recent_stock_in = load_recent_movements(StockMovementType::In).await?;
    let recent_stock_out = load_recent_movements(StockMovementType::Out).await?;

    let low_stock_products = Product::query()
        .with(Product::category)
        .filter(col("current_stock").le(col("minimum_stock")))
        .order_by(Product::current_stock)
        .order_by(Product::id)
        .limit(5)
        .get()
        .await?
        .into_iter()
        .map(|product| LowStockProductItem {
            id: product.id,
            sku: product.sku,
            name: product.name,
            category_name: product.category.name.clone(),
            unit: product.unit,
            current_stock: product.current_stock,
            minimum_stock: product.minimum_stock,
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Dashboard",
        props! {
            stats,
            recent_stock_in,
            recent_stock_out,
            low_stock_products,
        },
    ))
}

async fn load_recent_movements(kind: StockMovementType) -> laravel::Result<Vec<RecentMovementItem>> {
    let movements = StockMovement::query()
        .with((StockMovement::product, StockMovement::creator))
        .filter(StockMovement::kind.eq(kind))
        .order_by(StockMovement::created_at.desc())
        .order_by(StockMovement::id.desc())
        .limit(5)
        .get()
        .await?;

    Ok(movements
        .into_iter()
        .map(|movement| RecentMovementItem {
            id: movement.id,
            product_sku: movement.product.sku.clone(),
            product_name: movement.product.name.clone(),
            product_unit: movement.product.unit.clone(),
            quantity: movement.quantity,
            stock_before: movement.stock_before,
            stock_after: movement.stock_after,
            reference_number: movement.reference_number,
            created_by_name: movement.creator.name.clone(),
            created_at: movement.created_at,
        })
        .collect())
}
