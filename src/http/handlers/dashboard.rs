use crate::models::User;
use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use serde_json::json;

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render(
        "dashboard",
        props! { user => json!({ "name": user.name, "email": user.email }) },
    )
}
