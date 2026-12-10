use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("welcome")
        .missing("laravelVersion");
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
