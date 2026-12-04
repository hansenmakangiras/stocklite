use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Category, StockMovement};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ProductStatus {
    Active,
    Inactive,
}

#[model]
pub struct Product {
    pub id: u64,
    pub category_id: u64,
    pub sku: String,
    pub name: String,
    pub unit: String,
    #[default]
    pub current_stock: i64,
    #[default]
    pub minimum_stock: i64,
    pub description: Option<String>,
    #[default]
    pub status: ProductStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[has_many]
    pub stock_movements: HasMany<StockMovement>,
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            category: Category::factory(),
            sku: format!("SKU-{}", fake.unique().alphanumeric(8).to_uppercase()),
            name: fake.words(2),
            unit: *fake.pick(&["pcs", "box", "kg", "pack"]),
            minimum_stock: fake.number(5..=20),
            description: Some(fake.sentence()),
            status: ProductStatus::Active,
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|product, _| product.status(ProductStatus::Inactive))
    }

    pub fn with_stock(self, stock: i64) -> Self {
        self.state(move |product, _| product.current_stock(stock))
    }
}
