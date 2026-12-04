use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::models::Category;

#[laravel::query]
#[derive(Serialize)]
pub struct CategoryFilters {
    #[default]
    #[validate(max_length(100))]
    pub search: String,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

#[derive(Serialize)]
struct CategoryRow {
    id: u64,
    name: String,
    description: Option<String>,
    products_count: u64,
    created_at: Timestamp,
}

#[laravel::input(fills = Category)]
#[validate(authenticated)]
pub struct StoreCategory {
    #[validate(bail, required, max_length(255), unique(Category::name))]
    pub name: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

#[laravel::input(fills = Category)]
#[validate(authenticated)]
pub struct UpdateCategory {
    #[validate(bail, required, max_length(255), unique(Category::name, ignore = route("category")))]
    pub name: String,
    #[validate(max_length(1000))]
    pub description: Option<String>,
}

pub async fn index(Query(filters): Query<CategoryFilters>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Categories"));

    let search = filters.search.trim().to_owned();

    let categories = Category::query()
        .with_count(Category::products)
        .when(!search.is_empty(), |query| {
            query.filter(Category::name.contains(&search) | Category::description.contains(&search))
        })
        .order_by(Category::name)
        .order_by(Category::id)
        .paginate(10)
        .await?
        .with_query_string()
        .map(|category| CategoryRow {
            id: category.id,
            name: category.name,
            description: category.description,
            products_count: category.products.count(),
            created_at: category.created_at,
        });

    Ok(inertia::render(
        "categories/Index",
        props! {
            categories,
            filters,
        },
    ))
}

pub async fn store(Valid(input): Valid<StoreCategory>) -> laravel::Result<Redirect> {
    create!(Category { ..input }).await?;

    inertia::flash(
        "toast",
        json!({
            "type": "success",
            "message": "Category created successfully.",
        }),
    )?;

    Ok(redirect!(index))
}

pub async fn update(mut category: Category, Valid(input): Valid<UpdateCategory>) -> laravel::Result<Redirect> {
    update!(category { ..input }).await?;

    inertia::flash(
        "toast",
        json!({
            "type": "success",
            "message": "Category updated successfully.",
        }),
    )?;

    Ok(redirect!(index))
}

pub async fn destroy(category: Category) -> laravel::Result<Redirect> {
    if category.products().exists().await? {
        inertia::flash(
            "toast",
            json!({
                "type": "error",
                "message": "Cannot delete category because it is still assigned to one or more products.",
            }),
        )?;

        return Ok(redirect!(index));
    }

    category.delete().await?;

    inertia::flash(
        "toast",
        json!({
            "type": "success",
            "message": "Category deleted successfully.",
        }),
    )?;

    Ok(redirect!(index))
}
