use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stock_movements", |table| {
            table.id();
            table.foreign_id("product_id").constrained().restrict_on_delete();
            table
                .foreign_id("created_by")
                .references("users")
                .restrict_on_delete();
            table.enumeration("type", ["in", "out"]);
            table.integer("quantity");
            table.integer("stock_before");
            table.integer("stock_after");
            table.string("reference_number").length(100).nullable();
            table.text("notes").nullable();
            table.timestamp("created_at").use_current();

            table.index(["product_id", "created_at"]);
            table.index(["type", "created_at"]);
            table.index(["created_by"]);
            table.check("stock_movements_quantity_check", col("quantity").gt(0));
            table.check("stock_movements_stock_before_check", col("stock_before").ge(0));
            table.check("stock_movements_stock_after_check", col("stock_after").ge(0));
        })
        .await
}
