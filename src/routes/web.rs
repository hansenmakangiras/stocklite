use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    categories, dashboard, products, profile, report_exports, reports, sessions, stock_history, stock_in, stock_out,
};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", dashboard::show);
        route.get("/profile", profile::show);
        route.post("/logout", sessions::destroy);

        route.get("/categories", categories::index);
        route.post("/categories", categories::store);
        route.put("/categories/{category}", categories::update);
        route.delete("/categories/{category}", categories::destroy);

        route.get("/products", products::index);
        route.get("/products/create", products::create);
        route.post("/products", products::store);
        route.get("/products/{product}/edit", products::edit);
        route.put("/products/{product}", products::update);
        route.delete("/products/{product}", products::destroy);

        route.get("/stock-in", stock_in::create);
        route.post("/stock-in", stock_in::store);

        route.get("/stock-out", stock_out::create);
        route.post("/stock-out", stock_out::store);

        route.get("/stock-history", stock_history::index);
        route.get("/reports", reports::index);
        route.get("/reports/export", report_exports::show);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
