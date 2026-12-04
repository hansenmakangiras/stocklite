use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};

use crate::models::User;

pub async fn show(user: Authenticated<User>) -> Page {
    head::merge(Head::new().title("Profile"));

    inertia::render(
        "Profile",
        props! {
            joinedAt => user.created_at,
        },
    )
}
