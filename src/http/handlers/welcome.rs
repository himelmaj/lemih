use crate::models::User;
use laravel::auth::{Auth, MustVerifyEmail};
use laravel::prelude::*;

use super::{dashboard, sessions, verification};

pub async fn show(auth: Auth<User>) -> laravel::Result<Redirect> {
    Ok(match auth.user().await? {
        None => redirect!(sessions::create),
        Some(user) if !user.has_verified_email() => redirect!(verification::notice),
        Some(_) => redirect!(dashboard::show),
    })
}
