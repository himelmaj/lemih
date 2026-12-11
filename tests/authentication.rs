use app::mail::VerifyEmail;
use app::models::User;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn web_pages_follow_authentication_and_verification_state(app: Application) -> laravel::Result<()> {
    let pending = User::factory().unverified().create().await?;
    let verified = User::factory().create().await?;
    for (url, component) in [
        ("/login", "auth/login"),
        ("/register", "auth/register"),
        ("/forgot-password", "auth/forgot-password"),
    ] {
        app.get(url).await.assert_ok().assert_inertia().component(component);
        app.get(url).acting_as(&verified).await.assert_redirect_to("/dashboard");
    }
    app.get("/dashboard").await.assert_redirect_to("/login");
    app.get("/verify-email").await.assert_redirect_to("/login");
    app.get("/")
        .acting_as(&pending)
        .await
        .assert_redirect_to("/verify-email");
    app.get("/dashboard")
        .acting_as(&pending)
        .await
        .assert_redirect_to("/verify-email");
    app.get("/verify-email")
        .acting_as(&pending)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/verify-email")
        .equals("email", &pending.email);
    app.get("/").acting_as(&verified).await.assert_redirect_to("/dashboard");
    app.get("/dashboard")
        .acting_as(&verified)
        .await
        .assert_ok()
        .assert_inertia()
        .component("dashboard")
        .equals("user", json!({"name": verified.name, "email": verified.email}));
    Ok(())
}

#[laravel::test]
async fn registration_creates_an_unverified_account_and_sends_a_signed_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let fields = [
        ("name", "Ana"),
        ("email", "Ana@example.com"),
        ("password", "mi-contraseña"),
        ("password_confirmation", "mi-contraseña"),
    ];
    let response = app.post("/register").form(fields).await;
    let user = User::query()
        .filter(User::email.eq("ana@example.com"))
        .first()
        .await?
        .expect("usuario registrado");
    response
        .assert_redirect_to("/verify-email")
        .assert_authenticated_as(&user);
    assert!(user.email_verified_at.is_none());
    mail.assert_queued_where::<VerifyEmail>(|email| email.has_to(&user.email));
    app.post("/register").form(fields).await.assert_invalid(&["email"]);
    app.assert_database_count("users", 1).await;

    let messages = mail.queued::<VerifyEmail>();
    let url = &messages[0].mailable().url;
    let another = User::factory().unverified().create().await?;
    app.get(url)
        .acting_as(&another)
        .await
        .assert_redirect_to("/verify-email");
    app.get(url).acting_as(&user).await.assert_redirect_to("/dashboard");
    assert!(User::find(user.id).await?.unwrap().email_verified_at.is_some());
    Ok(())
}

#[laravel::test]
async fn login_remembers_the_user_and_logout_ends_the_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let response = app
        .post("/login")
        .json(json!({"email":user.email.to_uppercase(),"password":"password","remember":true}))
        .await;
    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);
    assert!(User::find(user.id).await?.unwrap().remember_token.is_some());
    let logout = app.post("/logout").with_cookies_from(&response).await;
    logout.assert_guest();
    app.get("/dashboard")
        .with_cookies_from(&logout)
        .await
        .assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn failed_login_attempts_are_limited(app: Application) {
    let fields = [("email", "ana@example.com"), ("password", "incorrecta")];
    for _ in 0..5 {
        app.post("/login")
            .form(fields)
            .await
            .assert_invalid_messages(&[("email", "incorrectos")])
            .assert_guest();
    }
    app.post("/login").form(fields).await.assert_status(429);
}
