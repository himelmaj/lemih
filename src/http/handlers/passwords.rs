use crate::models::User;
use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, invalid};

use super::sessions;

pub mod request {
    use super::*;
    use crate::mail::ResetPassword;
    use laravel::mail;

    #[laravel::input]
    #[validate(anyone)]
    pub struct RequestLink {
        #[transform(lowercase)]
        #[validate(required.message("Introduce tu correo."), email.message("Introduce un correo válido."))]
        email: String,
    }

    pub async fn create() -> Page {
        inertia::render("auth/forgot-password", ())
    }

    pub async fn store(passwords: Passwords<User>, Valid(form): Valid<RequestLink>) -> laravel::Result<Redirect> {
        passwords
            .send_reset_link_with(&form.email, async |user, token| {
                let url = route!(super::edit, token = &token, email = &form.email)?;
                mail::to(&user).queue(ResetPassword { url }).await
            })
            .await?;
        Ok(redirect!(create).with(
            "status",
            "Si el correo está registrado, recibirás un enlace para restablecer tu contraseña.",
        ))
    }
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct NewPassword {
    #[validate(required.message("Falta el enlace de recuperación."))]
    token: String,
    #[transform(lowercase)]
    #[validate(required.message("Introduce tu correo."), email.message("Introduce un correo válido."))]
    email: String,
    #[validate(required.message("Introduce una contraseña."), password.message("Usa al menos ocho caracteres."), confirmed.message("Las contraseñas no coinciden."), invalid = "Introduce una contraseña válida.")]
    password: Password,
}

#[laravel::auth::page(reset_password)]
pub async fn edit(Params(token): Params<String>, Query(link): Query<ResetLink>) -> Page {
    inertia::render("auth/reset-password", props! { token, email => link.email })
}

pub async fn update(passwords: Passwords<User>, Valid(form): Valid<NewPassword>) -> laravel::Result<Redirect> {
    if let Err(error) = passwords.reset(&form.email, &form.token, &form.password).await {
        if error.is::<InvalidInput>() {
            invalid!(email => "El enlace ha caducado o no es válido. Solicita uno nuevo.");
        }
        return Err(error);
    }
    Ok(redirect!(sessions::create).with("status", "Se ha restablecido tu contraseña."))
}
