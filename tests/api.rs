use laravel::testing::prelude::*;

#[laravel::test]
async fn the_framework_version_endpoint_is_unavailable(app: Application) {
    app.get("/api/version").await.assert_not_found();
}
