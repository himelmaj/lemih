use laravel::config::session::Driver;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, Error, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .booted(async |app| {
            let config = app.config();
            if config.app.env.is_production() {
                if config.app.debug {
                    return Err(Error::msg("Production requires APP_DEBUG=false."));
                }
                if config.session.driver == Driver::Database && !config.session.encrypt {
                    return Err(Error::msg("Production database sessions require SESSION_ENCRYPT=true."));
                }
            }
            Ok(())
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
