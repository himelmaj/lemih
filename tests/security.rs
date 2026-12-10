use laravel::config::Env;
use laravel::crypt::{Cipher, Encrypter};
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_subscribe_to_the_demo_channel(app: Application) {
    app.post("/broadcasting/auth")
        .form([("channel_name", "private-example-channel"), ("socket_id", "1.1")])
        .await
        .assert_not_found();
}

async fn boot(environment: &str, debug: bool, driver: &str, encrypt: bool) -> laravel::Result<()> {
    app::configure()
        .replace_env(Env::default())
        .with_env("APP_KEY", Encrypter::generate_key(Cipher::Aes256Cbc))
        .with_env("APP_ENV", environment)
        .with_env("APP_DEBUG", debug.to_string())
        .with_env("SESSION_DRIVER", driver)
        .with_env("SESSION_ENCRYPT", encrypt.to_string())
        .with_env("CACHE_STORE", "memory")
        .create()
        .boot()
        .await
}

#[laravel::test]
async fn production_rejects_debug_pages() {
    let error = boot("production", true, "database", true).await.unwrap_err();
    assert!(format!("{error:#}").contains("APP_DEBUG=false"));
}

#[laravel::test]
async fn production_requires_encrypted_database_sessions() {
    let error = boot("production", false, "database", false).await.unwrap_err();
    assert!(format!("{error:#}").contains("SESSION_ENCRYPT=true"));
}

#[laravel::test]
async fn secure_production_and_local_defaults_can_boot() -> laravel::Result<()> {
    boot("production", false, "database", true).await?;
    boot("production", false, "cookie", false).await?;
    boot("local", true, "database", false).await
}
