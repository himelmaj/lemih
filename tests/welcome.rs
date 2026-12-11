use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_start_at_login(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn a_missing_web_route_renders_the_error_page(app: Application) {
    app.get("/missing")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("error")
        .equals("error.status", 404);
}
