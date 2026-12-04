use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::models::{Category, Product, ProductStatus};

#[laravel::query]
#[derive(Serialize)]
pub struct ProductFilters {
    #[default]
    #[validate(max_length(100))]
    pub search: String,
    pub category_id: Option<u64>,
    pub status: Option<ProductStatus>,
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
struct ProductRow {
    id: u64,
    category_id: u64,
    category_name: String,
    sku: String,
    name: String,
    unit: String,
    current_stock: i64,
    minimum_stock: i64,
    description: Option<String>,
    status: ProductStatus,
    is_low_stock: bool,
    has_movements: bool,
    created_at: Timestamp,
}

#[laravel::input(fills = Product)]
#[validate(authenticated)]
pub struct StoreProduct {
    #[validate(required, exists(Category::id))]
    pub category_id: u64,
    #[transform(uppercase)]
    #[validate(bail, required, max_length(100), unique(Product::sku))]
    pub sku: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(50))]
    pub unit: String,
    #[validate(min_value(0))]
    pub minimum_stock: i64,
    #[validate(max_length(2000))]
    pub description: Option<String>,
    pub status: ProductStatus,
}

#[laravel::input(fills = Product)]
#[validate(authenticated)]
pub struct UpdateProduct {
    #[validate(required, exists(Category::id))]
    pub category_id: u64,
    #[transform(uppercase)]
    #[validate(bail, required, max_length(100), unique(Product::sku, ignore = route("product")))]
    pub sku: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(50))]
    pub unit: String,
    #[validate(min_value(0))]
    pub minimum_stock: i64,
    #[validate(max_length(2000))]
    pub description: Option<String>,
    pub status: ProductStatus,
}

async fn category_options() -> laravel::Result<Vec<CategoryOption>> {
    let categories = Category::query()
        .order_by(Category::name)
        .order_by(Category::id)
        .get()
        .await?;

    Ok(categories
        .into_iter()
        .map(|category| CategoryOption {
            id: category.id,
            name: category.name,
        })
        .collect())
}

pub async fn index(Query(filters): Query<ProductFilters>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Products"));

    let search = filters.search.trim().to_owned();
    let categories = category_options().await?;

    let products = Product::query()
        .with(Product::category)
        .with_exists(Product::stock_movements)
        .when(!search.is_empty(), |query| {
            query.filter(Product::name.contains(&search) | Product::sku.contains(&search))
        })
        .when_some(filters.category_id, |query, category_id| {
            query.filter(Product::category_id.eq(category_id))
        })
        .when_some(filters.status, |query, status| query.filter(Product::status.eq(status)))
        .order_by(Product::name)
        .order_by(Product::id)
        .paginate(10)
        .await?
        .with_query_string()
        .map(|product| {
            let is_low_stock = product.current_stock <= product.minimum_stock;
            let has_movements = product.stock_movements.exists();

            ProductRow {
                id: product.id,
                category_id: product.category_id,
                category_name: product.category.name.clone(),
                sku: product.sku,
                name: product.name,
                unit: product.unit,
                current_stock: product.current_stock,
                minimum_stock: product.minimum_stock,
                description: product.description,
                status: product.status,
                is_low_stock,
                has_movements,
                created_at: product.created_at,
            }
        });

    Ok(inertia::render(
        "products/Index",
        props! {
            products,
            categories,
            filters,
        },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    head::merge(Head::new().title("Create Product"));

    let categories = category_options().await?;

    Ok(inertia::render(
        "products/Create",
        props! {
            categories,
        },
    ))
}

pub async fn store(Valid(input): Valid<StoreProduct>) -> laravel::Result<Redirect> {
    create!(Product { ..input }).await?;

    inertia::flash(
        "toast",
        json!({
            "type": "success",
            "message": "Product created successfully.",
        }),
    )?;

    Ok(redirect!(index))
}

pub async fn edit(product: Product) -> laravel::Result<Page> {
    head::merge(Head::new().title("Edit Product"));

    let categories = category_options().await?;

    Ok(inertia::render(
        "products/Edit",
        props! {
            product,
            categories,
        },
    ))
}

pub async fn update(mut product: Product, Valid(input): Valid<UpdateProduct>) -> laravel::Result<Redirect> {
    update!(product { ..input }).await?;

    inertia::flash(
        "toast",
        json!({
            "type": "success",
            "message": "Product updated successfully.",
        }),
    )?;

    Ok(redirect!(index))
}

pub async fn destroy(product: Product) -> laravel::Result<Redirect> {
    if product.stock_movements().exists().await? {
        inertia::flash(
            "toast",
            json!({
                "type": "error",
                "message": "Cannot delete product because it already has stock movement history. Deactivate it instead.",
            }),
        )?;

        return Ok(redirect!(index));
    }

    product.delete().await?;

    inertia::flash(
        "toast",
        json!({
            "type": "success",
            "message": "Product deleted successfully.",
        }),
    )?;

    Ok(redirect!(index))
}
