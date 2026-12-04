use laravel::db::{self, col};
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan, civil};
use serde::{Deserialize, Serialize};

use crate::models::{Category, Product, ProductStatus, StockMovement, StockMovementType};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReportKind {
    #[default]
    Summary,
    LowStock,
    StockIn,
    StockOut,
}

#[laravel::query]
#[derive(Serialize)]
pub struct ReportFilters {
    #[default]
    pub report: ReportKind,
    pub category_id: Option<u64>,
    pub date_from: Option<civil::Date>,
    pub date_to: Option<civil::Date>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

#[derive(Serialize)]
struct CategoryOption {
    id: u64,
    name: String,
}

#[derive(Serialize)]
pub(crate) struct ProductReportRow {
    pub id: u64,
    pub sku: String,
    pub name: String,
    pub category_name: String,
    pub unit: String,
    pub current_stock: i64,
    pub minimum_stock: i64,
    pub deficit: i64,
    pub status: ProductStatus,
    pub is_low_stock: bool,
}

#[derive(Serialize)]
pub(crate) struct MovementReportRow {
    pub id: u64,
    pub product_sku: String,
    pub product_name: String,
    pub category_name: String,
    pub product_unit: String,
    pub kind: StockMovementType,
    pub quantity: i64,
    pub stock_before: i64,
    pub stock_after: i64,
    pub reference_number: Option<String>,
    pub notes: Option<String>,
    pub created_by_name: String,
    pub created_at: Timestamp,
}

#[derive(Serialize)]
struct ReportSummaryTotals {
    total_skus: u64,
    total_units: i64,
    low_stock_skus: u64,
    movement_units: i64,
    movement_count: u64,
}

pub async fn index(Query(filters): Query<ReportFilters>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Reports"));

    let categories = Category::query()
        .order_by(Category::name)
        .order_by(Category::id)
        .get()
        .await?
        .into_iter()
        .map(|category| CategoryOption {
            id: category.id,
            name: category.name,
        })
        .collect::<Vec<_>>();

    let (product_rows, movement_rows, totals) = match filters.report {
        ReportKind::Summary | ReportKind::LowStock => {
            let low_stock_only = filters.report == ReportKind::LowStock;

            let paginated = Product::query()
                .with(Product::category)
                .when(low_stock_only, |query| {
                    query.filter(col("current_stock").le(col("minimum_stock")))
                })
                .when_some(filters.category_id, |query, cid| {
                    query.filter(Product::category_id.eq(cid))
                })
                .when(low_stock_only, |query| query.order_by(Product::current_stock))
                .order_by(Product::name)
                .order_by(Product::id)
                .paginate(15)
                .await?
                .with_query_string()
                .map(map_product_row);

            let total_skus = paginated.total();
            let total_units = db::table("products")
                .when(low_stock_only, |query| {
                    query.filter(col("current_stock").le(col("minimum_stock")))
                })
                .when_some(filters.category_id, |query, cid| {
                    query.filter(col("category_id").eq(cid))
                })
                .sum::<i64>("current_stock")
                .await?
                .unwrap_or(0);
            let low_stock_skus = Product::query()
                .filter(col("current_stock").le(col("minimum_stock")))
                .when_some(filters.category_id, |query, cid| {
                    query.filter(Product::category_id.eq(cid))
                })
                .count()
                .await?;

            (
                Some(paginated),
                None,
                ReportSummaryTotals {
                    total_skus,
                    total_units,
                    low_stock_skus,
                    movement_units: 0,
                    movement_count: 0,
                },
            )
        }
        ReportKind::StockIn | ReportKind::StockOut => {
            let kind = if filters.report == ReportKind::StockIn {
                StockMovementType::In
            } else {
                StockMovementType::Out
            };
            let (from_ts, to_exclusive_ts) = date_bounds(filters.date_from, filters.date_to)?;

            let paginated = StockMovement::query()
                .with((StockMovement::product.with(Product::category), StockMovement::creator))
                .filter(StockMovement::kind.eq(kind))
                .when_some(filters.category_id, |query, cid| {
                    query.has_where(StockMovement::product, Product::category_id.eq(cid))
                })
                .when_some(from_ts, |query, start| {
                    query.filter(StockMovement::created_at.ge(start))
                })
                .when_some(to_exclusive_ts, |query, end_exclusive| {
                    query.filter(StockMovement::created_at.lt(end_exclusive))
                })
                .order_by(StockMovement::created_at.desc())
                .order_by(StockMovement::id.desc())
                .paginate(15)
                .await?
                .with_query_string()
                .map(map_movement_row);

            let movement_count = paginated.total();
            let movement_units =
                load_movement_quantity_sum(kind, filters.category_id, from_ts, to_exclusive_ts).await?;

            (
                None,
                Some(paginated),
                ReportSummaryTotals {
                    total_skus: 0,
                    total_units: 0,
                    low_stock_skus: 0,
                    movement_units,
                    movement_count,
                },
            )
        }
    };

    Ok(inertia::render(
        "reports/Index",
        props! {
            categories,
            filters,
            product_rows,
            movement_rows,
            totals,
        },
    ))
}

pub(crate) async fn load_product_rows(
    category_id: Option<u64>,
    low_stock_only: bool,
) -> laravel::Result<Vec<ProductReportRow>> {
    let products = Product::query()
        .with(Product::category)
        .when(low_stock_only, |query| {
            query.filter(col("current_stock").le(col("minimum_stock")))
        })
        .when_some(category_id, |query, cid| query.filter(Product::category_id.eq(cid)))
        .when(low_stock_only, |query| query.order_by(Product::current_stock))
        .order_by(Product::name)
        .order_by(Product::id)
        .get()
        .await?;

    Ok(products.into_iter().map(map_product_row).collect())
}

pub(crate) async fn load_movement_rows(
    kind: StockMovementType,
    category_id: Option<u64>,
    date_from: Option<civil::Date>,
    date_to: Option<civil::Date>,
) -> laravel::Result<Vec<MovementReportRow>> {
    let (from_ts, to_exclusive_ts) = date_bounds(date_from, date_to)?;

    let movements = StockMovement::query()
        .with((StockMovement::product.with(Product::category), StockMovement::creator))
        .filter(StockMovement::kind.eq(kind))
        .when_some(category_id, |query, cid| {
            query.has_where(StockMovement::product, Product::category_id.eq(cid))
        })
        .when_some(from_ts, |query, start| {
            query.filter(StockMovement::created_at.ge(start))
        })
        .when_some(to_exclusive_ts, |query, end_exclusive| {
            query.filter(StockMovement::created_at.lt(end_exclusive))
        })
        .order_by(StockMovement::created_at.desc())
        .order_by(StockMovement::id.desc())
        .get()
        .await?;

    Ok(movements.into_iter().map(map_movement_row).collect())
}

async fn load_movement_quantity_sum(
    kind: StockMovementType,
    category_id: Option<u64>,
    from_ts: Option<Timestamp>,
    to_exclusive_ts: Option<Timestamp>,
) -> laravel::Result<i64> {
    let kind_value = match kind {
        StockMovementType::In => "in",
        StockMovementType::Out => "out",
    };

    let product_ids = if let Some(cid) = category_id {
        let ids = Product::query()
            .filter(Product::category_id.eq(cid))
            .get()
            .await?
            .into_iter()
            .map(|product| product.id)
            .collect::<Vec<_>>();
        if ids.is_empty() {
            return Ok(0);
        }
        Some(ids)
    } else {
        None
    };

    Ok(db::table("stock_movements")
        .filter(col("type").eq(kind_value))
        .when_some(product_ids, |query, ids| query.filter(col("product_id").is_in(ids)))
        .when_some(from_ts, |query, start| query.filter(col("created_at").ge(start)))
        .when_some(to_exclusive_ts, |query, end_exclusive| {
            query.filter(col("created_at").lt(end_exclusive))
        })
        .sum::<i64>("quantity")
        .await?
        .unwrap_or(0))
}

fn date_bounds(
    date_from: Option<civil::Date>,
    date_to: Option<civil::Date>,
) -> laravel::Result<(Option<Timestamp>, Option<Timestamp>)> {
    let from_ts = match date_from {
        Some(date) => Some(date.at(0, 0, 0, 0).in_tz("UTC")?.timestamp()),
        None => None,
    };
    let to_exclusive_ts = match date_to {
        Some(date) => {
            let next_day = date.checked_add(1.day())?;
            Some(next_day.at(0, 0, 0, 0).in_tz("UTC")?.timestamp())
        }
        None => None,
    };

    Ok((from_ts, to_exclusive_ts))
}

fn map_product_row(product: Product) -> ProductReportRow {
    let is_low_stock = product.current_stock <= product.minimum_stock;
    let deficit = (product.minimum_stock - product.current_stock).max(0);

    ProductReportRow {
        id: product.id,
        sku: product.sku,
        name: product.name,
        category_name: product.category.name.clone(),
        unit: product.unit,
        current_stock: product.current_stock,
        minimum_stock: product.minimum_stock,
        deficit,
        status: product.status,
        is_low_stock,
    }
}

fn map_movement_row(movement: StockMovement) -> MovementReportRow {
    MovementReportRow {
        id: movement.id,
        product_sku: movement.product.sku.clone(),
        product_name: movement.product.name.clone(),
        category_name: movement.product.category.name.clone(),
        product_unit: movement.product.unit.clone(),
        kind: movement.kind,
        quantity: movement.quantity,
        stock_before: movement.stock_before,
        stock_after: movement.stock_after,
        reference_number: movement.reference_number,
        notes: movement.notes,
        created_by_name: movement.creator.name.clone(),
        created_at: movement.created_at,
    }
}
