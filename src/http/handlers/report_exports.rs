use std::fmt::Write as _;

use laravel::http::Download;
use laravel::prelude::*;
use laravel::time::Dates;

use crate::http::handlers::reports::{self, ReportFilters, ReportKind};
use crate::models::{ProductStatus, StockMovementType};

pub async fn show(Query(filters): Query<ReportFilters>) -> laravel::Result<Download> {
    let (filename_slug, csv) = match filters.report {
        ReportKind::Summary => {
            let rows = reports::load_product_rows(filters.category_id, false).await?;
            let mut csv = String::from("sku,name,category,unit,current_stock,minimum_stock,status,stock_health\n");
            for row in rows {
                let status = match row.status {
                    ProductStatus::Active => "active",
                    ProductStatus::Inactive => "inactive",
                };
                let health = if row.is_low_stock { "low_stock" } else { "healthy" };
                let _ = writeln!(
                    csv,
                    "{},{},{},{},{},{},{},{}",
                    csv_cell(&row.sku),
                    csv_cell(&row.name),
                    csv_cell(&row.category_name),
                    csv_cell(&row.unit),
                    row.current_stock,
                    row.minimum_stock,
                    status,
                    health
                );
            }
            ("stock-summary", csv)
        }
        ReportKind::LowStock => {
            let rows = reports::load_product_rows(filters.category_id, true).await?;
            let mut csv = String::from("sku,name,category,unit,current_stock,minimum_stock,deficit,status\n");
            for row in rows {
                let status = match row.status {
                    ProductStatus::Active => "active",
                    ProductStatus::Inactive => "inactive",
                };
                let _ = writeln!(
                    csv,
                    "{},{},{},{},{},{},{},{}",
                    csv_cell(&row.sku),
                    csv_cell(&row.name),
                    csv_cell(&row.category_name),
                    csv_cell(&row.unit),
                    row.current_stock,
                    row.minimum_stock,
                    row.deficit,
                    status
                );
            }
            ("low-stock", csv)
        }
        ReportKind::StockIn | ReportKind::StockOut => {
            let (kind, slug) = if filters.report == ReportKind::StockIn {
                (StockMovementType::In, "stock-in-history")
            } else {
                (StockMovementType::Out, "stock-out-history")
            };
            let rows =
                reports::load_movement_rows(kind, filters.category_id, filters.date_from, filters.date_to).await?;
            let mut csv = String::from(
                "date_utc,type,sku,product_name,category,quantity,unit,stock_before,stock_after,reference_number,notes,recorded_by\n",
            );
            for row in rows {
                let kind_label = match row.kind {
                    StockMovementType::In => "in",
                    StockMovementType::Out => "out",
                };
                let _ = writeln!(
                    csv,
                    "{},{},{},{},{},{},{},{},{},{},{},{}",
                    csv_cell(&row.created_at.format("%Y-%m-%d %H:%M:%S")),
                    kind_label,
                    csv_cell(&row.product_sku),
                    csv_cell(&row.product_name),
                    csv_cell(&row.category_name),
                    row.quantity,
                    csv_cell(&row.product_unit),
                    row.stock_before,
                    row.stock_after,
                    csv_cell(row.reference_number.as_deref().unwrap_or("")),
                    csv_cell(row.notes.as_deref().unwrap_or("")),
                    csv_cell(&row.created_by_name),
                );
            }
            (slug, csv)
        }
    };

    let filename = format!("stocklite-{filename_slug}.csv");
    Ok(Download::new(filename, csv))
}

fn csv_cell(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}
