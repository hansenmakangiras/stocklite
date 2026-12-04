use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan, civil};
use serde::Serialize;

use crate::models::{Product, StockMovement, StockMovementType};

#[laravel::query]
#[derive(Serialize)]
pub struct StockHistoryFilters {
    #[default]
    #[validate(max_length(100))]
    pub search: String,
    pub product_id: Option<u64>,
    pub movement_type: Option<StockMovementType>,
    pub date_from: Option<civil::Date>,
    pub date_to: Option<civil::Date>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

#[derive(Serialize)]
struct HistoryProductOption {
    id: u64,
    sku: String,
    name: String,
}

#[derive(Serialize)]
struct StockHistoryRow {
    id: u64,
    product_id: u64,
    product_sku: String,
    product_name: String,
    product_unit: String,
    kind: StockMovementType,
    quantity: i64,
    stock_before: i64,
    stock_after: i64,
    reference_number: Option<String>,
    notes: Option<String>,
    created_by_name: String,
    created_at: Timestamp,
}

pub async fn index(Query(filters): Query<StockHistoryFilters>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Stock History"));

    let search = filters.search.trim().to_owned();

    let matching_product_ids = if !search.is_empty() {
        Product::query()
            .filter(Product::name.contains(&search) | Product::sku.contains(&search))
            .get()
            .await?
            .into_iter()
            .map(|product| product.id)
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };

    let from_timestamp = match filters.date_from {
        Some(date) => Some(date.at(0, 0, 0, 0).in_tz("UTC")?.timestamp()),
        None => None,
    };
    let to_exclusive_timestamp = match filters.date_to {
        Some(date) => {
            let next_day = date.checked_add(1.day())?;
            Some(next_day.at(0, 0, 0, 0).in_tz("UTC")?.timestamp())
        }
        None => None,
    };

    let movements = StockMovement::query()
        .with((StockMovement::product, StockMovement::creator))
        .when(!search.is_empty(), |query| {
            let mut condition =
                StockMovement::reference_number.contains(&search) | StockMovement::notes.contains(&search);
            if !matching_product_ids.is_empty() {
                condition |= StockMovement::product_id.is_in(matching_product_ids);
            }
            query.filter(condition)
        })
        .when_some(filters.product_id, |query, product_id| {
            query.filter(StockMovement::product_id.eq(product_id))
        })
        .when_some(filters.movement_type, |query, movement_type| {
            query.filter(StockMovement::kind.eq(movement_type))
        })
        .when_some(from_timestamp, |query, start| {
            query.filter(StockMovement::created_at.ge(start))
        })
        .when_some(to_exclusive_timestamp, |query, end_exclusive| {
            query.filter(StockMovement::created_at.lt(end_exclusive))
        })
        .order_by(StockMovement::created_at.desc())
        .order_by(StockMovement::id.desc())
        .paginate(15)
        .await?
        .with_query_string()
        .map(|movement| StockHistoryRow {
            id: movement.id,
            product_id: movement.product_id,
            product_sku: movement.product.sku.clone(),
            product_name: movement.product.name.clone(),
            product_unit: movement.product.unit.clone(),
            kind: movement.kind,
            quantity: movement.quantity,
            stock_before: movement.stock_before,
            stock_after: movement.stock_after,
            reference_number: movement.reference_number,
            notes: movement.notes,
            created_by_name: movement.creator.name.clone(),
            created_at: movement.created_at,
        });

    let products = Product::query()
        .order_by(Product::name)
        .order_by(Product::id)
        .get()
        .await?
        .into_iter()
        .map(|product| HistoryProductOption {
            id: product.id,
            sku: product.sku,
            name: product.name,
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "stock/History",
        props! {
            movements,
            products,
            filters,
        },
    ))
}
