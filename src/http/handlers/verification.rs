use crate::mail::VerifyEmail;
use crate::models::User;
use laravel::auth::{EmailVerification, InvalidVerificationLink, MustVerifyEmail};
use laravel::inertia::{self, props};
use laravel::mail;
use laravel::prelude::*;
use laravel::url::InvalidSignature;

use super::dashboard;

pub(super) async fn send_link(verification: &EmailVerification<User>, user: &User) -> laravel::Result<()> {
    let url = verification.url(user)?;
    mail::to(user).queue(VerifyEmail { url }).await
}

#[laravel::auth::page(verification_notice)]
pub async fn notice(user: Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(dashboard::show, ()).into_response();
    }
    inertia::render("auth/verify-email", props! { email => &user.email }).into_response()
}

pub async fn resend(
    Authenticated(user): Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(dashboard::show, ()));
    }
    send_link(&verification, &user).await?;
    Ok(redirect!(notice).with("status", "Te hemos enviado un nuevo enlace de verificación."))
}

#[laravel::auth::page(verify_email)]
pub async fn verify(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if let Err(error) = verification.verify().await {
        if error.is::<InvalidSignature>() || error.is::<InvalidVerificationLink>() {
            return Ok(redirect!(notice).with("status", "El enlace ha caducado o no es válido. Solicita uno nuevo."));
        }
        return Err(error);
    }
    Ok(Redirect::intended(dashboard::show, ()).with("status", "Tu correo está verificado."))
}
