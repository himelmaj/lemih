use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Verifica tu correo", view = "mail.verify-email")]
pub struct VerifyEmail {
    pub url: String,
}

#[derive(Mailable)]
#[mail(subject = "Restablece tu contraseña", view = "mail.reset-password")]
pub struct ResetPassword {
    pub url: String,
}
