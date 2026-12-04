use app::models::{Category, Product, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_access_category_routes(app: Application) {
    app.get("/categories").await.assert_redirect_to("/login");
    app.post("/categories").await.assert_redirect_to("/login");
    app.put("/categories/1").await.assert_redirect_to("/login");
    app.delete("/categories/1").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn authenticated_users_can_view_and_search_categories(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let electronics = create!(Category::factory() { name: "Electronics" }).await?;
    let _office = create!(Category::factory() { name: "Office Supplies" }).await?;
    Product::factory()
        .for_(Product::category, &electronics)
        .count(2)
        .create()
        .await?;

    app.get("/categories")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("categories/Index")
        .has_count("categories.data", 2)
        .first("categories.data", |row| {
            row.equals("name", "Electronics").equals("products_count", 2).etc()
        });

    app.get("/categories?search=Office")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("categories/Index")
        .has_count("categories.data", 1)
        .first("categories.data", |row| row.equals("name", "Office Supplies").etc());

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_create_a_category(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/categories")
        .acting_as(&user)
        .form([("name", "Networking"), ("description", "Routers, switches, and cables")])
        .await
        .assert_redirect_to("/categories");

    app.assert_database_has(
        "categories",
        json!({
            "name": "Networking",
            "description": "Routers, switches, and cables",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn category_name_is_required_and_must_be_unique(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Category::factory() { name: "Hardware" }).await?;

    app.post("/categories")
        .acting_as(&user)
        .from("/categories")
        .form([("name", ""), ("description", "Missing name")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.post("/categories")
        .acting_as(&user)
        .from("/categories")
        .form([("name", "Hardware"), ("description", "Duplicate name")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_update_a_category_keeping_its_own_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = create!(Category::factory() { name: "Peripherals" }).await?;
    create!(Category::factory() { name: "Storage" }).await?;

    app.put(format!("/categories/{}", category.id))
        .acting_as(&user)
        .form([
            ("name", "Peripherals"),
            ("description", "Updated peripheral description"),
        ])
        .await
        .assert_redirect_to("/categories");

    app.assert_database_has(
        "categories",
        json!({
            "id": category.id,
            "name": "Peripherals",
            "description": "Updated peripheral description",
        }),
    )
    .await;

    app.put(format!("/categories/{}", category.id))
        .acting_as(&user)
        .from("/categories")
        .form([("name", "Storage"), ("description", "")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    Ok(())
}

#[laravel::test]
async fn unused_category_can_be_deleted_but_used_category_is_blocked(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let empty_category = create!(Category::factory() { name: "Disposable" }).await?;
    let used_category = create!(Category::factory() { name: "In Use" }).await?;
    Product::factory()
        .for_(Product::category, &used_category)
        .create()
        .await?;

    app.delete(format!("/categories/{}", empty_category.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/categories");

    app.assert_model_missing(&empty_category).await;

    app.delete(format!("/categories/{}", used_category.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/categories");

    app.assert_model_exists(&used_category).await;

    Ok(())
}
