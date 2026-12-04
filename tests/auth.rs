use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn login_page_renders_for_guests(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login")
        .equals("auth.user", serde_json::Value::Null);
}

#[laravel::test]
async fn authenticated_users_are_redirected_from_login_to_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login").acting_as(&user).await.assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_with_valid_credentials(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        email: "alice@stocklite.test",
        password: "secret-password",
    })
    .await?;

    app.post("/login")
        .form([("email", "Alice@StockLite.test"), ("password", "secret-password")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_cannot_log_in_with_invalid_password(app: Application) -> laravel::Result<()> {
    create!(User::factory() {
        email: "alice@stocklite.test",
        password: "secret-password",
    })
    .await?;

    app.post("/login")
        .form([("email", "alice@stocklite.test"), ("password", "wrong-password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_requires_valid_email_and_password(app: Application) {
    app.post("/login")
        .form([("email", ""), ("password", "")])
        .await
        .assert_invalid(&["email", "password"])
        .assert_guest();
}

#[laravel::test]
async fn login_is_rate_limited_after_five_failed_attempts(app: Application) -> laravel::Result<()> {
    create!(User::factory() {
        email: "ratelimit@stocklite.test",
        password: "secret-password",
    })
    .await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", "ratelimit@stocklite.test"), ("password", "wrong")])
            .await
            .assert_invalid(&["email"]);
    }

    app.post("/login")
        .form([("email", "ratelimit@stocklite.test"), ("password", "wrong")])
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn guests_cannot_access_protected_routes(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
    app.get("/profile").await.assert_redirect_to("/login");
    app.post("/logout").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn authenticated_users_can_view_their_profile(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        name: "Siti Aminah",
        email: "siti@stocklite.test",
    })
    .await?;

    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Profile")
        .has("joinedAt")
        .equals("auth.user.name", "Siti Aminah")
        .equals("auth.user.email", "siti@stocklite.test")
        .missing("auth.user.password");

    Ok(())
}
