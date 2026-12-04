use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Product, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StockMovementType {
    In,
    Out,
}

#[model]
pub struct StockMovement {
    pub id: u64,
    pub product_id: u64,
    pub created_by: u64,
    #[column("type")]
    pub kind: StockMovementType,
    pub quantity: i64,
    pub stock_before: i64,
    pub stock_after: i64,
    pub reference_number: Option<String>,
    pub notes: Option<String>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<User>,
}

#[factory(StockMovement)]
pub struct StockMovementFactory;

impl StockMovementFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<StockMovement> {
        create!(StockMovement {
            product: Product::factory(),
            creator: User::factory(),
            kind: StockMovementType::In,
            quantity: 10,
            stock_before: 0,
            stock_after: 10,
            reference_number: Some(format!("REF-{}", fake.unique().alphanumeric(6).to_uppercase())),
            notes: Some(fake.sentence()),
            created_at: laravel::now(),
        })
    }

    pub fn outgoing(self) -> Self {
        self.state(|movement, _| movement.kind(StockMovementType::Out))
    }
}
