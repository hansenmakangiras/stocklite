use laravel::db;
use laravel::model::{create, update};
use laravel::time::{Timestamp, civil};
use laravel::validation::invalid;

use crate::models::{Product, ProductStatus, StockMovement, StockMovementType, User};

pub struct StockMovementInput {
    pub product_id: u64,
    pub quantity: i64,
    pub reference_number: Option<String>,
    pub notes: Option<String>,
    pub occurred_at: Timestamp,
}

pub type StockInInput = StockMovementInput;
pub type StockOutInput = StockMovementInput;

pub fn resolve_occurred_at(transaction_date: Option<civil::Date>) -> laravel::Result<Timestamp> {
    let now = laravel::now();
    let Some(date) = transaction_date else {
        return Ok(now.timestamp());
    };

    if date == now.date() {
        return Ok(now.timestamp());
    }

    let zoned = date.at(now.hour(), now.minute(), now.second(), 0).in_tz("UTC")?;
    Ok(zoned.timestamp())
}

pub async fn record_in(user: &User, input: StockInInput) -> laravel::Result<StockMovement> {
    record_movement(user, StockMovementType::In, input).await
}

pub async fn record_out(user: &User, input: StockOutInput) -> laravel::Result<StockMovement> {
    record_movement(user, StockMovementType::Out, input).await
}

async fn record_movement(
    user: &User,
    kind: StockMovementType,
    input: StockMovementInput,
) -> laravel::Result<StockMovement> {
    if input.quantity <= 0 {
        invalid!(quantity => "Quantity must be greater than zero.");
    }

    let user_id = user.id;
    let product_id = input.product_id;
    let quantity = input.quantity;
    let reference_number = input
        .reference_number
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let notes = input
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let occurred_at = input.occurred_at;

    db::transaction_with_attempts(3, async |_| {
        let locked_id: Option<u64> = db::table("products")
            .filter(db::col("id").eq(product_id))
            .lock_for_update()
            .value("id")
            .await?;

        let Some(locked_id) = locked_id else {
            invalid!(product_id => "Selected product could not be found.");
        };

        let mut product = Product::find_or_fail(locked_id).await?;

        if product.status != ProductStatus::Active {
            invalid!(product_id => "Inactive products cannot be used for stock transactions.");
        }

        let stock_before = product.current_stock;
        let stock_after = match kind {
            StockMovementType::In => {
                let Some(next) = stock_before.checked_add(quantity) else {
                    invalid!(quantity => "Quantity exceeds the maximum supported stock limit.");
                };
                next
            }
            StockMovementType::Out => {
                if quantity > stock_before {
                    invalid!(
                        quantity => format!(
                            "Insufficient stock for {} ({}). Available: {} {}.",
                            product.name,
                            product.sku,
                            stock_before,
                            product.unit
                        )
                    );
                }
                stock_before - quantity
            }
        };

        update!(product {
            current_stock: stock_after,
        })
        .await?;

        let movement = create!(StockMovement {
            product_id: product.id,
            created_by: user_id,
            kind,
            quantity,
            stock_before,
            stock_after,
            reference_number: reference_number.clone(),
            notes: notes.clone(),
            created_at: occurred_at,
        })
        .await?;

        Ok(movement)
    })
    .await
}
