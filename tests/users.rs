use app::models::User;
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_default_seeder_creates_the_demo_user_in_testing(app: Application) {
    app.seed(seeders::database).await;

    app.assert_database_has("users", json!({ "email": "test@example.com" }))
        .await;
}

#[laravel::test]
async fn serialized_users_omit_credentials(_app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    user.remember_token = Some("dummy-token".into());

    let data = serde_json::to_value(&user)?;
    assert_eq!(data["id"], user.id);
    assert!(data.get("password").is_none());
    assert!(data.get("remember_token").is_none());

    Ok(())
}
