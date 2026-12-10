use laravel::config::app::Environment;
use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if !allows_demo_user(&laravel::config().app.env) {
        return Ok(());
    }

    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    Ok(())
}

fn allows_demo_user(environment: &Environment) -> bool {
    matches!(environment, Environment::Local | Environment::Testing)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_local_and_testing_allow_the_demo_user() {
        assert!(allows_demo_user(&Environment::Local));
        assert!(allows_demo_user(&Environment::Testing));
        assert!(!allows_demo_user(&Environment::Production));
        assert!(!allows_demo_user(&Environment::Staging));
        assert!(!allows_demo_user(&Environment::Other("preview".into())));
    }
}
