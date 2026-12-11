use app::mail::ResetPassword;
use app::models::User;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn resetting_a_password_sends_a_single_use_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let status = "Si el correo está registrado, recibirás un enlace para restablecer tu contraseña.";
    for email in ["desconocido@example.com", user.email.as_str(), user.email.as_str()] {
        app.post("/forgot-password")
            .form([("email", email)])
            .await
            .assert_redirect_to("/forgot-password")
            .assert_session_has("status", status);
    }
    let messages = mail.queued::<ResetPassword>();
    assert_eq!(messages.len(), 1);
    let url = &messages[0].mailable().url;
    let path = url.split_once('?').unwrap().0;
    let token = path.rsplit('/').next().unwrap();
    app.get(url)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/reset-password")
        .equals("token", token)
        .equals("email", &user.email);
    let fields = [
        ("email", user.email.as_str()),
        ("token", token),
        ("password", "nueva-contraseña"),
        ("password_confirmation", "nueva-contraseña"),
    ];
    app.post("/reset-password")
        .form(fields)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    app.post("/reset-password")
        .form(fields)
        .await
        .assert_invalid_messages(&[("email", "no es válido")]);
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_invalid(&["email"]);
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "nueva-contraseña")])
        .await
        .assert_authenticated_as(&user);
    Ok(())
}
