use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.foreign_id("category_id").constrained().restrict_on_delete();
            table.string("sku").length(100).unique();
            table.string("name");
            table.string("unit").length(50);
            table.integer("current_stock").default(0);
            table.integer("minimum_stock").default(0);
            table.text("description").nullable();
            table.enumeration("status", ["active", "inactive"]).default("active");
            table.timestamps();

            table.index(["name"]);
            table.index(["status"]);
            table.index(["category_id", "status"]);
            table.check("products_current_stock_check", col("current_stock").ge(0));
            table.check("products_minimum_stock_check", col("minimum_stock").ge(0));
        })
        .await
}
