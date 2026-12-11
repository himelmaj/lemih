use crate::models::User;
use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use super::verification;

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required.message("Introduce tu nombre."), max_length(255).message("Usa como máximo 255 caracteres."))]
    name: String,
    #[transform(lowercase)]
    #[validate(required.message("Introduce tu correo."), email.message("Introduce un correo válido."), max_length(255).message("El correo es demasiado largo."), unique(User::email).message("Este correo ya está registrado."))]
    email: String,
    #[validate(required.message("Introduce una contraseña."), password.message("Usa al menos ocho caracteres."), confirmed.message("Las contraseñas no coinciden."), invalid = "Introduce una contraseña válida.")]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("auth/register", ())
}

pub async fn store(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<Registration>,
) -> laravel::Result<Redirect> {
    let user = match create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password
    })
    .await
    {
        Ok(user) => user,
        Err(error) if laravel::db::is_unique_violation(&error) => invalid!(email => "Este correo ya está registrado."),
        Err(error) => return Err(error),
    };
    auth.login(&user).await?;
    if verification::send_link(&verification, &user).await.is_err() {
        tracing::error!(user_id = user.id, "Could not queue registration verification email");
        return Ok(redirect!(verification::notice)
            .with("status", "No se ha podido enviar el correo. Solicita un nuevo enlace."));
    }
    Ok(redirect!(verification::notice))
}
