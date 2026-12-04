use laravel::db::seeder;
use laravel::model::create;
use laravel::time::ToSpan;

use crate::actions::stock::{self, StockInInput, StockOutInput};
use crate::models::{Category, Product, ProductStatus, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let admin = match User::query().filter(User::email.eq("test@example.com")).first().await? {
        Some(existing) => existing,
        None => {
            create!(User::factory() {
                name: "Test User",
                email: "test@example.com",
            })
            .await?
        }
    };

    if Category::query().count().await? > 0 {
        return Ok(());
    }

    let electronics = create!(Category {
        name: "Electronics",
        description: Some("Barcode scanners, thermal printers, and warehouse hardware".to_owned()),
    })
    .await?;
    let packaging = create!(Category {
        name: "Packaging",
        description: Some("Shipping cartons, packing tapes, and thermal shipping labels".to_owned()),
    })
    .await?;
    let office = create!(Category {
        name: "Office Supplies",
        description: Some("Daily administrative and stationery consumables".to_owned()),
    })
    .await?;

    let scanner = create!(Product {
        category_id: electronics.id,
        sku: "ELEC-001",
        name: "Wireless Barcode Scanner",
        unit: "pcs",
        current_stock: 0,
        minimum_stock: 5,
        description: Some("2D handheld USB & Bluetooth barcode scanner".to_owned()),
        status: ProductStatus::Active,
    })
    .await?;

    let printer = create!(Product {
        category_id: electronics.id,
        sku: "ELEC-002",
        name: "Thermal Receipt Printer",
        unit: "pcs",
        current_stock: 0,
        minimum_stock: 6,
        description: Some("80mm direct thermal printer".to_owned()),
        status: ProductStatus::Active,
    })
    .await?;

    let carton = create!(Product {
        category_id: packaging.id,
        sku: "PACK-001",
        name: "Corrugated Carton Box (Medium)",
        unit: "pcs",
        current_stock: 0,
        minimum_stock: 25,
        description: Some("30x20x15 cm double-wall shipping box".to_owned()),
        status: ProductStatus::Active,
    })
    .await?;

    let label_roll = create!(Product {
        category_id: packaging.id,
        sku: "PACK-002",
        name: "Thermal Shipping Label 100x150",
        unit: "roll",
        current_stock: 0,
        minimum_stock: 10,
        description: Some("500 labels per roll".to_owned()),
        status: ProductStatus::Active,
    })
    .await?;

    let paper = create!(Product {
        category_id: office.id,
        sku: "OFF-001",
        name: "A4 Copy Paper 80gsm",
        unit: "ream",
        current_stock: 0,
        minimum_stock: 15,
        description: Some("500 sheets per ream".to_owned()),
        status: ProductStatus::Active,
    })
    .await?;

    let legacy_cable = create!(Product {
        category_id: electronics.id,
        sku: "ELEC-OLD",
        name: "Serial RS232 Cable",
        unit: "pcs",
        current_stock: 0,
        minimum_stock: 2,
        description: Some("Discontinued legacy connector".to_owned()),
        status: ProductStatus::Inactive,
    })
    .await?;

    let _ = legacy_cable;

    let now = laravel::now();
    let ts_3d_ago = now.checked_sub(3.days())?.timestamp();
    let ts_2d_ago = now.checked_sub(2.days())?.timestamp();
    let ts_1d_ago = now.checked_sub(1.day())?.timestamp();
    let ts_6h_ago = now.checked_sub(6.hours())?.timestamp();
    let ts_2h_ago = now.checked_sub(2.hours())?.timestamp();

    stock::record_in(
        &admin,
        StockInInput {
            product_id: scanner.id,
            quantity: 14,
            reference_number: Some("PO-2026-101".to_owned()),
            notes: Some("Initial hardware delivery".to_owned()),
            occurred_at: ts_3d_ago,
        },
    )
    .await?;

    stock::record_in(
        &admin,
        StockInInput {
            product_id: printer.id,
            quantity: 8,
            reference_number: Some("PO-2026-102".to_owned()),
            notes: Some("Vendor restock batch".to_owned()),
            occurred_at: ts_3d_ago,
        },
    )
    .await?;

    stock::record_in(
        &admin,
        StockInInput {
            product_id: carton.id,
            quantity: 120,
            reference_number: Some("PO-2026-103".to_owned()),
            notes: Some("Warehouse carton pallet".to_owned()),
            occurred_at: ts_2d_ago,
        },
    )
    .await?;

    stock::record_in(
        &admin,
        StockInInput {
            product_id: label_roll.id,
            quantity: 12,
            reference_number: Some("PO-2026-104".to_owned()),
            notes: Some("Label supplier batch".to_owned()),
            occurred_at: ts_2d_ago,
        },
    )
    .await?;

    stock::record_in(
        &admin,
        StockInInput {
            product_id: paper.id,
            quantity: 30,
            reference_number: Some("PO-2026-105".to_owned()),
            notes: Some("Monthly office allocation".to_owned()),
            occurred_at: ts_1d_ago,
        },
    )
    .await?;

    stock::record_out(
        &admin,
        StockOutInput {
            product_id: scanner.id,
            quantity: 2,
            reference_number: Some("SO-2026-201".to_owned()),
            notes: Some("Assigned to packing lane 1 & 2".to_owned()),
            occurred_at: ts_1d_ago,
        },
    )
    .await?;

    // Drops Thermal Receipt Printer to 4 / 6 (low stock)
    stock::record_out(
        &admin,
        StockOutInput {
            product_id: printer.id,
            quantity: 4,
            reference_number: Some("SO-2026-202".to_owned()),
            notes: Some("Issued to fulfillment stations".to_owned()),
            occurred_at: ts_6h_ago,
        },
    )
    .await?;

    stock::record_out(
        &admin,
        StockOutInput {
            product_id: carton.id,
            quantity: 45,
            reference_number: Some("SO-2026-203".to_owned()),
            notes: Some("Daily outbound shipment dispatch".to_owned()),
            occurred_at: ts_2h_ago,
        },
    )
    .await?;

    // Drops Thermal Shipping Label to 7 / 10 (low stock)
    stock::record_out(
        &admin,
        StockOutInput {
            product_id: label_roll.id,
            quantity: 5,
            reference_number: Some("SO-2026-204".to_owned()),
            notes: Some("Fulfillment label replenishment".to_owned()),
            occurred_at: ts_2h_ago,
        },
    )
    .await?;

    Ok(())
}
